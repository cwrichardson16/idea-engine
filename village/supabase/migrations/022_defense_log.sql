-- 022: the defense log and Revenge (QA wave 3, F-02; MULTIPLAYER-SPEC 1.8 and 2.3).
--
-- defense_log(): my last 20 finished defenses (who attacked, when, stars, %, the loot they
--   took, the trophies I lost or gained, and whether Revenge is open), and marks them seen
--   (get_state's unseen_defenses, the log button's badge).
-- revenge(p_raid): attack the attacker of one of MY defenses, against their current base,
--   with the normal loot and trophy rules (pvp_score), as find_match does for a stranger.
--   Clash's classic rules: within 12 hours of the attack's end, never on a raid that was
--   itself a revenge, blocked while the target is shielded, online, under attack or
--   attacking (the reason is returned, nothing changes). Once per raid: a revenge that
--   reached its first drop (fighting) or ended (done) uses it up for good; one ended
--   before the first drop (void: End, or the 90 s scout ran out) can be tried again, up to
--   3 looks in all. A unique index makes "once" hold under races too.
--   The 021 Keep band holds: the target's Keep is within 2 of mine, as find_match's widest
--   band. Revenge costs no Gold (Clash), ends my own shield (attacking does) only when it
--   goes ahead, and never touches find_match, whose 12-hour same-pair rule already
--   exempts revenge raids (010).
--
-- Privacy: raids keeps RLS on with no policies and no table grants (010), so a player
-- reads raids only through these SECURITY DEFINER functions, which return only raids
-- where the caller is the defender (never the plan, the drops or the attacker's events).
-- Rollback: rollback/022_defense_log_down.sql. Checks: tests/022_defense_log_check.sh.

-- Once per raid: at most one revenge that isn't void.
create unique index raids_one_revenge on public.raids (revenge_of)
  where revenge_of is not null and status <> 'void';

-- Why revenge on raid r (a done raid I defended) can't go now, or 'ok'. Internal: the
-- caller has checked r.defender is the player and holds its locks.
create function public.revenge_state(r public.raids, p_me uuid)
returns text
language plpgsql
stable
set search_path = ''
as $$
declare
  t public.players;
  their_keep int;
  my_keep int;
begin
  if r.revenge_of is not null then
    return 'revenge';
  end if;
  if r.attacker is null or r.bot is not null then
    return 'gone';
  end if;
  if exists (select 1 from public.raids x where x.revenge_of = r.id and x.status in ('fighting', 'done')) then
    return 'used';
  end if;
  if r.ended_at is null or r.ended_at <= now() - interval '12 hours' then
    return 'expired';
  end if;
  if (select count(*) from public.raids x where x.revenge_of = r.id) >= 3 then
    return 'used';
  end if;
  if not exists (select 1 from public.pvp_launch) then
    return 'soon';
  end if;
  select * into t from public.players where id = r.attacker;
  select b.keep into their_keep from public.bases b where b.player_id = r.attacker;
  if not found or t.id is null or their_keep is null then
    return 'gone';
  end if;
  if not t.pvp_on then
    return 'off';
  end if;
  select b.keep into my_keep from public.bases b where b.player_id = p_me;
  if my_keep is null then
    return 'no base';
  end if;
  if abs(their_keep - my_keep) > 2 then
    return 'keep';
  end if;
  if t.shield_until is not null and t.shield_until > now() then
    return 'shield';
  end if;
  if t.last_seen is not null and t.last_seen >= now() - interval '3 minutes' then
    return 'online';
  end if;
  if exists (select 1 from public.raids x where (x.defender = r.attacker or x.attacker = r.attacker)
             and x.status in ('scouting', 'fighting')) then
    return 'busy';
  end if;
  return 'ok';
end;
$$;

create function public.defense_log()
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := auth.uid();
  rows jsonb;
begin
  if me is null then
    raise exception 'not signed in' using errcode = '42501';
  end if;
  select coalesce(jsonb_agg(jsonb_build_object(
           'raid', q.id,
           'name', q.display_name,
           'keep', q.att_keep,
           'at', q.ended_at,
           'stars', coalesce(q.stars, 0),
           'percent', coalesce(q.percent, 0),
           'gold', q.gold,
           'grain', q.grain,
           'trophies', coalesce(q.trophies_def, 0),
           'revenge', public.revenge_state(q.r, me),
           'until', q.ended_at + interval '12 hours',
           'seen', q.def_seen) order by q.ended_at desc, q.id), '[]'::jsonb)
    into rows
    from (select x.id, x.att_keep, x.ended_at, x.stars, x.percent, x.gold, x.grain, x.trophies_def, x.def_seen,
                 p.display_name, x as r
            from public.raids x left join public.players p on p.id = x.attacker
           where x.defender = me and x.status = 'done'
           order by x.ended_at desc, x.id
           limit 20) q;
  update public.raids set def_seen = true where defender = me and status = 'done' and not def_seen;
  return jsonb_build_object('ok', true, 'rows', rows);
end;
$$;

create function public.revenge(p_raid uuid)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := auth.uid();
  r public.raids;
  st text;
  my_keep int;
  my_tr int;
  t record;
  rid uuid;
  w int;
  l int;
  pl jsonb;
  cn text;
begin
  if me is null then
    raise exception 'not signed in' using errcode = '42501';
  end if;
  -- find_match's lock order: pvp_lock(me), then settle (raids -> players -> events).
  perform public.pvp_lock(me);
  perform public.settle_expired();
  if exists (select 1 from public.raids where attacker = me and status = 'fighting') then
    raise exception 'finish your raid first' using errcode = 'P0001';
  end if;
  -- Only a finished raid on me (never another player's, never a bot raid).
  select * into r from public.raids where id = p_raid and defender = me and status = 'done';
  if not found then
    return jsonb_build_object('ok', false, 'reason', 'none', 'cost', 0);
  end if;
  -- My scouting raid, if any, goes first (as Next): a look at this revenge ended so.
  update public.raids set status = 'void', ended_at = now() where attacker = me and status = 'scouting';
  -- The target, locked as find_match locks a candidate; someone else holding it is busy.
  perform 1 from public.players where id = r.attacker for update skip locked;
  if r.attacker is not null and not found then
    return jsonb_build_object('ok', false, 'reason', 'busy', 'cost', 0);
  end if;
  st := public.revenge_state(r, me);
  if st <> 'ok' then
    return jsonb_build_object('ok', false, 'reason', st, 'cost', 0);
  end if;
  select b.keep, p.trophies into my_keep, my_tr
    from public.players p join public.bases b on b.player_id = p.id where p.id = me;
  select p.id, p.trophies, b.keep, p.display_name into t
    from public.players p join public.bases b on b.player_id = p.id where p.id = r.attacker;
  select o.win, o.lose into w, l from public.pvp_offer(my_tr, t.trophies) o;
  pl := public.pvp_raid_plan(t.id, my_keep);
  begin
    insert into public.raids (attacker, defender, revenge_of, status, plan, att_levels, offer_win, offer_lose, att_keep,
                              def_keep, search_cost, lease_until)
      values (me, t.id, r.id, 'scouting', pl, public.pvp_att_levels(me, my_keep), w, l, my_keep, t.keep, 0,
              now() + interval '90 seconds')
      returning id into rid;
  exception when unique_violation then
    get stacked diagnostics cn = constraint_name;
    return jsonb_build_object('ok', false, 'reason', case when cn = 'raids_one_revenge' then 'used' else 'busy' end,
                              'cost', 0);
  end;
  -- Attacking ends my shield (as find_match), only now that the revenge goes ahead.
  update public.players set shield_until = null, last_seen = now() where id = me;
  return jsonb_build_object('ok', true, 'raid', rid, 'revenge', true, 'name', t.display_name, 'keep', t.keep,
    'trophies', t.trophies, 'plan', pl, 'offer_win', w, 'offer_lose', l, 'cost', 0,
    'gold', (select coalesce(sum((e ->> 'gold')::bigint), 0) from jsonb_array_elements(pl) e),
    'grain', (select coalesce(sum((e ->> 'grain')::bigint), 0) from jsonb_array_elements(pl) e));
end;
$$;

revoke all on function public.revenge_state(public.raids, uuid) from public, anon, authenticated;
revoke all on function public.defense_log() from public, anon;
revoke all on function public.revenge(uuid) from public, anon;
grant execute on function public.defense_log() to authenticated;
grant execute on function public.revenge(uuid) to authenticated;
