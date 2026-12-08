-- 023: a refused Revenge leaves my own scout alone (QA wave 3b; verifier T16 on 022).
--
-- 022's revenge() voided my scouting raid (a paid Find a Match look, or an earlier revenge
-- look) BEFORE it checked whether the revenge could go, so a refusal (shield, expired, keep,
-- used, online, busy, ...) still ended my scout, though 022 says "nothing changes". Now:
--   revenge(): the void moves after every check, just before the insert, so only a revenge
--     that goes ahead replaces my scout (as Next does); a refusal changes nothing.
--   revenge_state(): its "busy" test ignores my own scouting raid (I may be scouting the very
--     player I want revenge on, or a first look at this revenge); revenge() voids it before
--     the insert, so the one-open-raid indexes still hold. defense_log() shows the same state.
-- Nothing else changes (same signatures, so 022's grants stay; find_match untouched).
-- Rollback: rollback/023_revenge_keeps_scout_down.sql. Checks: tests/023_revenge_keeps_scout_check.sh.

create or replace function public.revenge_state(r public.raids, p_me uuid)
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
  -- My own scouting raid on them doesn't count: revenge() replaces it when it goes ahead.
  if exists (select 1 from public.raids x where (x.defender = r.attacker or x.attacker = r.attacker)
             and x.status in ('scouting', 'fighting')
             and not (x.attacker = p_me and x.status = 'scouting')) then
    return 'busy';
  end if;
  return 'ok';
end;
$$;

create or replace function public.revenge(p_raid uuid)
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
    -- Only now that it goes ahead does my scouting raid, if any, go (as Next). A refusal
    -- above, or a raced insert below (this block rolls back), leaves it and its Gold as they were.
    update public.raids set status = 'void', ended_at = now() where attacker = me and status = 'scouting';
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
