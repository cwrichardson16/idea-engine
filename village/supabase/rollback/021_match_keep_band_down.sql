-- Rolls 021_match_keep_band.sql back to 020: find_match is 013's again (real players
-- matched by trophies alone, the Keep only ordering them; bots unchanged). Nothing else
-- changed in 021, so nothing else goes back.
create or replace function public.find_match(p_skip uuid[] default '{}')
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := auth.uid();
  my_keep int;
  my_tr int;
  prev uuid;
  prev_bot int;
  n_real int;
  use_bots boolean;
  c record;
  rid uuid;
  w int;
  l int;
  pl jsonb;
  cost int;
begin
  if me is null then
    raise exception 'not signed in';
  end if;
  -- Launch (D4): nobody raids before the one-time launch step has given
  -- every existing player the 3-day shield (pvp_launch_shield, PVP-LAUNCH.md).
  if not exists (select 1 from public.pvp_launch) then
    return jsonb_build_object('ok', false, 'reason', 'soon', 'cost', 0);
  end if;
  -- Documented lock order: pvp_lock(me) first, then settle (raids -> players -> events).
  perform public.pvp_lock(me);
  perform public.settle_expired();
  -- The bots' weekly Keep promotion, when one is due (cheap when not).
  perform public.bots_weekly();
  if exists (select 1 from public.raids where attacker = me and status = 'fighting') then
    raise exception 'finish your raid first' using errcode = 'P0001';
  end if;
  update public.raids set status = 'void', ended_at = now()
    where attacker = me and status = 'scouting' returning defender, bot into prev, prev_bot;
  select b.keep, p.trophies into my_keep, my_tr
    from public.players p join public.bases b on b.player_id = p.id where p.id = me;
  if my_keep is null then
    return jsonb_build_object('ok', false, 'reason', 'no base');
  end if;
  update public.players set shield_until = null, last_seen = now() where id = me;
  cost := (select search_cost from public.pvp_keeps where keep = my_keep);
  -- D2: the real pool, Next's skips aside.
  select count(*) into n_real
    from public.players p join public.bases b on b.player_id = p.id
    where p.id <> me and p.pvp_on
      and (p.shield_until is null or p.shield_until <= now())
      and p.last_seen < now() - interval '3 minutes' and p.last_seen > now() - interval '7 days'
      and abs(p.trophies - my_tr) <= 600
      and not exists (select 1 from public.raids x where x.defender = p.id and x.status in ('scouting', 'fighting'))
      and not exists (select 1 from public.raids x where x.attacker = p.id and x.status in ('scouting', 'fighting'))
      and not exists (select 1 from public.raids x where x.attacker = me and x.defender = p.id and x.status = 'done'
                      and x.revenge_of is null and x.ended_at > now() - interval '12 hours');
  use_bots := n_real < 3 and exists (select 1 from public.bots where active);
  for c in
    select q.id, q.trophies, q.keep, q.display_name from (
      select p.id, p.trophies, b.keep, p.display_name,
             row_number() over (order by abs(b.keep - my_keep), abs(p.trophies - my_tr)) as rn
      from public.players p join public.bases b on b.player_id = p.id
      where p.id <> me and p.pvp_on
        and not (p.id = any (coalesce(p_skip, '{}'))) and p.id is distinct from prev
        and (p.shield_until is null or p.shield_until <= now())
        and p.last_seen < now() - interval '3 minutes' and p.last_seen > now() - interval '7 days'
        and abs(p.trophies - my_tr) <= 600
        and not exists (select 1 from public.raids x where x.defender = p.id and x.status in ('scouting', 'fighting'))
        and not exists (select 1 from public.raids x where x.attacker = p.id and x.status in ('scouting', 'fighting'))
        and not exists (select 1 from public.raids x where x.attacker = me and x.defender = p.id and x.status = 'done'
                        and x.revenge_of is null and x.ended_at > now() - interval '12 hours')
        -- Small pool: a real village I was shown in the last 10 minutes waits
        -- its turn, so Next moves on to the bots instead of bouncing between 1-2.
        and (not use_bots or not exists (select 1 from public.raids x where x.attacker = me and x.defender = p.id
                                        and x.started_at > now() - interval '10 minutes'))
    ) q
    order by (q.rn > 5), random()
  loop
    perform 1 from public.players where id = c.id for update skip locked;
    if not found then
      continue;
    end if;
    select o.win, o.lose into w, l from public.pvp_offer(my_tr, c.trophies) o;
    pl := public.pvp_raid_plan(c.id, my_keep);
    begin
      insert into public.raids (attacker, defender, status, plan, att_levels, offer_win, offer_lose, att_keep, def_keep,
                                search_cost, lease_until)
        values (me, c.id, 'scouting', pl, public.pvp_att_levels(me, my_keep), w, l, my_keep, c.keep, cost,
                now() + interval '90 seconds')
        returning id into rid;
    exception when unique_violation then
      continue;
    end;
    return jsonb_build_object('ok', true, 'raid', rid, 'name', c.display_name, 'keep', c.keep, 'trophies', c.trophies,
      'plan', pl, 'offer_win', w, 'offer_lose', l, 'cost', cost,
      'gold', (select coalesce(sum((e ->> 'gold')::bigint), 0) from jsonb_array_elements(pl) e),
      'grain', (select coalesce(sum((e ->> 'grain')::bigint), 0) from jsonb_array_elements(pl) e));
  end loop;
  if use_bots then
    -- Bots: only my fair band (my Keep +-1; if no active bot is that close,
    -- the nearest Keep that has one, never wider), unshielded, not under
    -- attack, not raided by me in 12 h. Ones I wasn't shown in the last 10
    -- minutes first (so Next moves on), random among the nearest 5; once the
    -- band is all shown, the one shown to me longest ago comes back.
    for c in
      select q.id, q.trophies, q.keep, q.name from (
        select o.id, o.trophies, o.keep, o.name,
               exists (select 1 from public.raids x where x.attacker = me and x.bot = o.id
                       and x.started_at > now() - interval '10 minutes') as seen,
               (select max(x.started_at) from public.raids x where x.attacker = me and x.bot = o.id) as last_shown,
               row_number() over (order by abs(o.keep - my_keep), abs(o.trophies - my_tr)) as rn
        from public.bots o join public.bot_state s on s.bot = o.id
        where o.active and o.id is distinct from prev_bot
          and abs(o.keep - my_keep) <= greatest(1, (select min(abs(z.keep - my_keep)) from public.bots z where z.active))
          and (s.shield_until is null or s.shield_until <= now())
          and not exists (select 1 from public.raids x where x.bot = o.id and x.status in ('scouting', 'fighting'))
          and not exists (select 1 from public.raids x where x.attacker = me and x.bot = o.id and x.status = 'done'
                          and x.ended_at > now() - interval '12 hours')
      ) q
      order by q.seen, case when q.seen then q.last_shown end nulls first, (q.rn > 5), random()
    loop
      perform 1 from public.bot_state where bot = c.id for update skip locked;
      if not found then
        continue;
      end if;
      select o.win, o.lose into w, l from public.pvp_offer(my_tr, c.trophies) o;
      pl := public.bot_raid_plan(c.id, my_keep);
      begin
        insert into public.raids (attacker, bot, status, plan, att_levels, offer_win, offer_lose, att_keep, def_keep,
                                  search_cost, lease_until)
          values (me, c.id, 'scouting', pl, public.pvp_att_levels(me, my_keep), w, l, my_keep, c.keep, cost,
                  now() + interval '90 seconds')
          returning id into rid;
      exception when unique_violation then
        continue;
      end;
      return jsonb_build_object('ok', true, 'raid', rid, 'name', c.name, 'keep', c.keep, 'trophies', c.trophies,
        'plan', pl, 'offer_win', w, 'offer_lose', l, 'cost', cost,
        'gold', (select coalesce(sum((e ->> 'gold')::bigint), 0) from jsonb_array_elements(pl) e),
        'grain', (select coalesce(sum((e ->> 'grain')::bigint), 0) from jsonb_array_elements(pl) e));
    end loop;
  end if;
  return jsonb_build_object('ok', false, 'reason', 'none', 'cost', cost);
end;
$$;
