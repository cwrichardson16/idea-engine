-- Rollback of 013_bots.sql (NOT a migration: never put this in migrations/).
-- Puts the schema back exactly as 010 (+011/012) left it: find_match,
-- pvp_score, pvp_raid_plan and finish_raid as in 010_pvp.sql (copied verbatim below),
-- then drops everything 013 added. Raids on bots are deleted (their loot
-- events stay with the attackers as plain rows, raid_id set to null).
-- One transaction: all or nothing. Checked locally by tests/013_bots_rollback_check.sh.
begin;

-- 1. 010's functions.
create or replace function public.pvp_raid_plan(p_def uuid, p_att_keep int)
returns jsonb
language plpgsql
stable
set search_path = ''
as $$
declare
  b public.bases;
  k public.pvp_keeps;
  pend_g bigint;
  pend_r bigint;
  stored_g bigint;
  stored_r bigint;
  spill_g bigint;
  spill_r bigint;
  ng int;
  nr int;
  m int;
  e jsonb;
  kind text;
  g bigint;
  r bigint;
  bank bigint;
  take bigint;
  out jsonb := '[]';
begin
  select * into b from public.bases where player_id = p_def;
  if not found then
    return null;
  end if;
  select * into k from public.pvp_keeps where keep = b.keep;
  select coalesce(sum(n) filter (where ev.kind = 'lost_gold'), 0), coalesce(sum(n) filter (where ev.kind = 'lost_grain'), 0)
    into pend_g, pend_r from public.events ev where ev.player_id = p_def and not ev.applied;
  stored_g := greatest(b.gold - pend_g, 0);
  stored_r := greatest(b.grain - pend_r, 0);
  spill_g := greatest(pend_g - b.gold, 0);
  spill_r := greatest(pend_r - b.grain, 0);
  ng := 1 + (select count(*) from jsonb_array_elements(b.plan) x where x ->> 0 = 'goldstorage');
  nr := 1 + (select count(*) from jsonb_array_elements(b.plan) x where x ->> 0 = 'elixirstorage');
  m := public.pvp_keep_mult(b.keep - p_att_keep);
  for e in select x from jsonb_array_elements(b.plan) with ordinality as t(x, i) order by i loop
    kind := e ->> 0;
    g := 0;
    r := 0;
    if kind in ('goldstorage', 'townhall') then
      g := least((stored_g / ng) * k.loot_pct / 100, public.pvp_round_cap(k.loot_cap::numeric / ng));
    end if;
    if kind in ('elixirstorage', 'townhall') then
      r := least((stored_r / nr) * k.loot_pct / 100, public.pvp_round_cap(k.loot_cap::numeric / nr));
    end if;
    if kind = 'goldmine' then
      bank := (e ->> 4)::bigint;
      take := least(bank, spill_g);
      spill_g := spill_g - take;
      g := (bank - take) / 2;
    elsif kind = 'collector' then
      bank := (e ->> 5)::bigint;
      take := least(bank, spill_r);
      spill_r := spill_r - take;
      r := (bank - take) / 2;
    end if;
    out := out || jsonb_build_array(jsonb_build_object('kind', kind, 'level', (e ->> 1)::int, 'x', (e ->> 2)::int,
      'z', (e ->> 3)::int, 'gold', g * m / 100, 'grain', r * m / 100));
  end loop;
  select out || coalesce(jsonb_agg(jsonb_build_object('kind', 'wall', 'level', (w ->> 0)::int, 'x', (w ->> 1)::int,
           'z', (w ->> 2)::int, 'gold', 0, 'grain', 0) order by i), '[]')
    into out from jsonb_array_elements(b.walls) with ordinality as t(w, i);
  select out || coalesce(jsonb_agg(jsonb_build_object('kind', x ->> 0, 'level', (x ->> 1)::int, 'x', (x ->> 2)::int,
           'z', (x ->> 3)::int, 'gold', 0, 'grain', 0, 'id', (x ->> 4)::int) order by i), '[]')
    into out from jsonb_array_elements(b.traps) with ordinality as t(x, i);
  return out;
end;
$$;

create or replace function public.pvp_score(p_raid uuid, p_stars int, p_percent int, p_gold int, p_grain int,
                                 p_destroyed int[], p_sprung int[], p_drops jsonb, p_flags text[], p_judged text)
returns jsonb
language plpgsql
set search_path = ''
as $$
declare
  r public.raids;
  ta int;
  td int;
  gain int;
  dta int;
  dtd int;
  h int;
  res jsonb;
begin
  select * into r from public.raids where id = p_raid;
  perform 1 from public.players where id in (r.attacker, r.defender) order by id for update;
  select trophies into ta from public.players where id = r.attacker;
  select trophies into td from public.players where id = r.defender;
  if p_stars = 0 then
    dta := -least(r.offer_lose, ta);
    dtd := r.offer_lose;
  else
    gain := public.pvp_star_gain(p_stars, r.offer_win);
    dta := gain;
    dtd := -least(gain, td);
  end if;
  update public.players set trophies = trophies + dta where id = r.attacker;
  update public.players set trophies = trophies + dtd where id = r.defender;
  h := public.pvp_shield_hours(p_percent);
  if h > 0 then
    update public.players set shield_until = greatest(coalesce(shield_until, now()), now() + make_interval(hours => h))
      where id = r.defender;
  end if;
  perform public.lock_player_events(least(r.attacker, r.defender));
  perform public.lock_player_events(greatest(r.attacker, r.defender));
  insert into public.events (player_id, kind, n, source, raid_id)
    select v.p, v.k, v.n, 'pvp', r.id
    from (values (r.attacker, 'loot_gold', p_gold), (r.attacker, 'loot_grain', p_grain),
                 (r.defender, 'lost_gold', p_gold), (r.defender, 'lost_grain', p_grain)) v(p, k, n)
    where v.n > 0;
  insert into public.events (player_id, kind, n, source, raid_id)
    select r.defender, 'trap', s, 'pvp', r.id from unnest(coalesce(p_sprung, '{}')) s;
  res := jsonb_build_object('ok', true, 'raid', r.id, 'stars', p_stars, 'percent', p_percent, 'gold', p_gold,
    'grain', p_grain, 'trophies', dta, 'defender_trophies', dtd, 'shield_h', h,
    'destroyed', to_jsonb(coalesce(p_destroyed, '{}')), 'flags', to_jsonb(coalesce(p_flags, '{}')));
  update public.raids set status = 'done', stars = p_stars, percent = p_percent, gold = p_gold, grain = p_grain,
    trophies_att = dta, trophies_def = dtd, shield_h = h, drops = p_drops, sprung = coalesce(p_sprung, '{}'),
    flags = coalesce(p_flags, '{}'), judged_by = p_judged, result = res, ended_at = now()
    where id = r.id;
  return res;
end;
$$;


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
  -- Documented lock order: pvp_lock(me) first, then settle (raids -> players -> events).
  perform public.pvp_lock(me);
  perform public.settle_expired();
  if exists (select 1 from public.raids where attacker = me and status = 'fighting') then
    raise exception 'finish your raid first' using errcode = 'P0001';
  end if;
  update public.raids set status = 'void', ended_at = now()
    where attacker = me and status = 'scouting' returning defender into prev;
  select b.keep, p.trophies into my_keep, my_tr
    from public.players p join public.bases b on b.player_id = p.id where p.id = me;
  if my_keep is null then
    return jsonb_build_object('ok', false, 'reason', 'no base');
  end if;
  update public.players set shield_until = null, last_seen = now() where id = me;
  cost := (select search_cost from public.pvp_keeps where keep = my_keep);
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
  return jsonb_build_object('ok', false, 'reason', 'none', 'cost', cost);
end;
$$;

-- 1b. 010's finish_raid (013 refuses players while the referee is required).
-- The PvP launch (pvp_launch_shield) is not undone: shields already given stay.
create or replace function public.finish_raid(p_raid uuid, p_result jsonb)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := auth.uid();
  r public.raids;
  j jsonb;
begin
  if me is null then
    raise exception 'not signed in';
  end if;
  perform public.pvp_lock(me);
  select * into r from public.raids where id = p_raid and attacker = me for update;
  if not found then
    raise exception 'no such raid' using errcode = 'P0002';
  end if;
  if r.status = 'done' then
    return r.result || jsonb_build_object('repeat', true);
  end if;
  if r.status = 'void' then
    return jsonb_build_object('ok', false, 'reason', 'void');
  end if;
  update public.players set last_seen = now() where id = me;
  if r.lease_until < now() then
    if r.status = 'scouting' then
      update public.raids set status = 'void', ended_at = now() where id = r.id;
      return jsonb_build_object('ok', false, 'reason', 'expired');
    end if;
    return public.pvp_score(r.id, 0, 0, 0, 0, '{}', '{}', null, array['expired'], 'expired');
  end if;
  j := public.pvp_judge(r.id, p_result);
  -- Ended before the first drop: no battle, no penalty.
  if r.status = 'scouting' and not exists (select 1 from jsonb_array_elements(j -> 'drops') x where not x ? 'surrender') then
    update public.raids set status = 'void', ended_at = now() where id = r.id;
    return jsonb_build_object('ok', true, 'void', true);
  end if;
  return public.pvp_score(r.id, (j ->> 'stars')::int, (j ->> 'percent')::int, (j ->> 'gold')::int, (j ->> 'grain')::int,
    array(select jsonb_array_elements_text(j -> 'destroyed')::int), array(select jsonb_array_elements_text(j -> 'sprung')::int),
    j -> 'drops', array(select jsonb_array_elements_text(j -> 'flags')), 'client');
end;
$$;

-- 2. Drop 013's additions.
drop trigger players_new_village_shield on public.players;
drop function public.pvp_new_village_shield();
drop function public.pvp_launch_shield();
drop function public.raid_referee_input(uuid, uuid, jsonb);
drop function public.finish_raid_referee(uuid, uuid, jsonb, jsonb);
drop function public.clawback_raid(uuid);
drop function public.bots_weekly();
alter table public.raids drop column clawed_at;
drop table public.bot_weeks;
drop table public.pvp_settings;
drop table public.pvp_launch;
drop function public.bot_raid_plan(int, int);
drop function public.bot_plan_now(int);
drop function public.bot_now(int);
drop function public.pvp_plan_from(int, jsonb, jsonb, jsonb, bigint, bigint, bigint, bigint, int);
delete from public.raids where bot is not null;
drop index public.raids_bot_ended;
drop index public.raids_one_open_bot;
alter table public.raids drop constraint raids_defender_or_bot;
alter table public.raids alter column defender set not null;
alter table public.raids drop column bot;
drop table public.bot_state;
drop table public.bots;

commit;
