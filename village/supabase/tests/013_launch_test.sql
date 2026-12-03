-- The PvP launch (013_bots.sql, section "PvP launch"; village/PVP-LAUNCH.md):
-- D4 the one-time launch shield and the new-village shield, D7 the server
-- replay (raid_referee_input / finish_raid_referee, the referee switch), the
-- claw-back, and the bots' weekly Keep promotion.
-- LOCAL DATABASE ONLY (creates and deletes auth users, commits). Run in the
-- local Supabase db container after migrations 001-011 + 013 (012 not needed),
-- BEFORE 013_bots_test.sql / 010_pvp_test.sql (it starts from "not launched"):
--   docker exec -i supabase_db_<project> psql -U supabase_admin -d postgres -X -q -f - < village/supabase/tests/013_launch_test.sql
\set QUIET on
\pset format unaligned
\pset tuples_only on
\set ON_ERROR_STOP off
set client_min_messages = warning;

do $$ begin
  if exists (select 1 from public.players where id::text not like '%-4000-8000-0000000000__') then
    raise exception 'refusing to run: this database has real players (local test database only)';
  end if;
end $$;

create extension if not exists pgtap with schema extensions;
set search_path = public, extensions;

drop schema if exists launch_t cascade;
create schema launch_t;

create function launch_t.names() returns text[] language sql immutable as $$
  select array['A','A2','D','E1','E2','E3','N1'] $$;
create function launch_t.id(n text) returns uuid language sql immutable as $$
  select (lpad(to_hex(array_position(launch_t.names(), n)), 8, 'c') || '-0000-4000-8000-0000000000' || lpad(array_position(launch_t.names(), n)::text, 2, '0'))::uuid $$;
create function launch_t.call(uid uuid, q text) returns text language plpgsql as $$
declare res text; was text := current_user;
begin
  perform set_config('request.jwt.claims', json_build_object('sub', uid, 'role', 'authenticated')::text, true);
  perform set_config('role', 'authenticated', true);
  begin
    execute q into res;
  exception when others then
    res := 'ERROR: ' || sqlerrm;
  end;
  perform set_config('role', was, true);
  return res;
end $$;
create function launch_t.j(uid uuid, q text) returns jsonb language sql as $$ select launch_t.call(uid, q)::jsonb $$;
create function launch_t.snap(keep int default 3, gold int default 30000, grain int default 30000) returns jsonb language sql as $$
  select jsonb_build_object('v', 1, 'keep', keep, 'gold', gold, 'grain', grain,
    'plan', jsonb_build_array(jsonb_build_array('townhall', keep, 20, 20, 0, 0), jsonb_build_array('goldstorage', 1, 10, 10, 0, 0),
                              jsonb_build_array('elixirstorage', 1, 30, 10, 0, 0), jsonb_build_array('cannon', 1, 15, 15, 0, 0)),
    'walls', '[]'::jsonb, 'traps', jsonb_build_array(jsonb_build_array('powderkeg', 1, 25, 25, 77)),
    'levels', '{"troops": {"fighter": 1, "archer": 1}}'::jsonb) $$;
create function launch_t.put(n text, snap jsonb) returns jsonb language sql as $$
  select launch_t.j(launch_t.id(n), format('select public.put_save(p_text => %L, p_contract => 18, p_base => coalesce((select version from public.saves where player_id = %L), 0), p_snapshot => %L::jsonb)::text',
    'village', launch_t.id(n), snap)) $$;
create function launch_t.find(who text) returns jsonb language sql as $$ select launch_t.j(launch_t.id(who), 'select public.find_match()::text') $$;
create function launch_t.open_raid(who text) returns uuid language sql as $$
  select id from public.raids where attacker = launch_t.id(who) and status in ('scouting', 'fighting') $$;
create function launch_t.go(who text) returns jsonb language plpgsql as $$
declare res jsonb;
begin
  res := launch_t.j(launch_t.id(who), format('select public.begin_raid(%L)::text', launch_t.open_raid(who)));
  update public.raids set fight_at = now() - interval '3 minutes' where id = launch_t.open_raid(who);
  return res;
end $$;
-- Nothing open, no shields, no trophies; only the named real players matchable.
create function launch_t.reset(reals text[] default '{}') returns void language sql as $$
  delete from public.events where player_id in (select launch_t.id(n) from unnest(launch_t.names()) n);
  delete from public.raids where attacker in (select launch_t.id(n) from unnest(launch_t.names()) n);
  update public.players set trophies = 0, shield_until = null, last_seen = now() - interval '10 minutes',
    pvp_on = (id in (select launch_t.id(n) from unnest(reals) n))
    where id in (select launch_t.id(n) from unnest(launch_t.names()) n);
  update public.bot_state set debt_gold = 0, debt_grain = 0, as_of = now(), shield_until = null, born = now();
  update public.bots set active = true;
$$;
-- A client result for the open raid: two Spearmen at tick 10 next to each
-- scoring building, claiming `dest` (plan indexes) and their whole allotments.
create function launch_t.claim(who text, dest int[], stars int, pct int) returns jsonb language sql as $$
  with p as (select e, (i - 1)::int as idx from public.raids r, jsonb_array_elements(r.plan) with ordinality t(e, i)
             where r.id = launch_t.open_raid(who) and e ->> 'kind' not in ('wall', 'bomb', 'powderkeg', 'snare', 'greatkeg', 'skykeg'))
  select jsonb_build_object('stars', stars, 'percent', pct, 'steps', 5000,
    'destroyed', to_jsonb(dest),
    'loot', coalesce((select jsonb_agg(jsonb_build_array(idx, (e ->> 'gold')::int, (e ->> 'grain')::int)) from p where idx = any (dest)), '[]'),
    'sprung', '[]'::jsonb,
    'drops', (select jsonb_agg(jsonb_build_object('at', 10, 'troop', 'fighter', 'x', least((e ->> 'x')::int + 1, 43), 'z', least((e ->> 'z')::int + 1, 43)))
              from p, generate_series(1, 2)))
$$;
create function launch_t.plan(who text) returns jsonb language sql as $$
  select plan from public.raids where id = launch_t.open_raid(who) $$;

delete from public.pvp_launch;
delete from public.bot_weeks;
update public.pvp_settings set referee_required = true;
delete from auth.users where id in (select launch_t.id(n) from unnest(launch_t.names()) n);
-- Existing players (before the launch): E1 no shield, E2 a short one, E3 a long one.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
  select launch_t.id(n), '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', lower(n) || '@launch.test', '',
         '{}', '{}', now(), now()
  from unnest(array['A','A2','D','E1','E2','E3']) n;
insert into public.players (id) select launch_t.id(n) from unnest(array['A','A2','D','E1','E2','E3']) n;
create temp table names_before as select id, name, keep, trophies, plan, walls, traps from public.bots;

select no_plan();

-- ===== D4: before the launch nobody raids =====
select launch_t.put(n, launch_t.snap()) from unnest(array['A','A2','D']) n;
select launch_t.reset(array['D']);
select is(launch_t.find('A') ->> 'reason', 'soon', 'before the launch step: find_match says soon');
select is((select count(*)::int from public.raids where attacker = launch_t.id('A')), 0, '(no raid row)');
select is((select shield_until from public.players where id = launch_t.id('A')), null, '(and it does not end anyone''s shield)');

-- ===== D4: the launch step =====
update public.players set shield_until = null where id = launch_t.id('E1');
update public.players set shield_until = now() + interval '5 hours' where id = launch_t.id('E2');
update public.players set shield_until = now() + interval '10 days' where id = launch_t.id('E3');
select matches(launch_t.call(launch_t.id('A'), 'select public.pvp_launch_shield()::text'), 'permission denied', 'a player can''t run the launch step');
create temp table l1 as select public.pvp_launch_shield() as res;
select is((select res ->> 'already' from l1), 'false', 'the launch step runs once');
select is((select (res ->> 'shield_until')::timestamptz - (res ->> 'launched_at')::timestamptz from l1), interval '3 days', 'shield = launch + 3 days');
select ok((select (res ->> 'players')::int >= 6 from l1), 'every existing player counted');
select is((select shield_until from public.players where id = launch_t.id('E1')), (select (res ->> 'shield_until')::timestamptz from l1), 'no shield before: launch + 3 days');
select is((select shield_until from public.players where id = launch_t.id('E2')), (select (res ->> 'shield_until')::timestamptz from l1), 'a shorter shield: raised to launch + 3 days');
select ok((select shield_until > now() + interval '9 days' from public.players where id = launch_t.id('E3')), 'a longer shield is kept');
select ok((select bool_and(shield_until >= (select (res ->> 'shield_until')::timestamptz from l1)) from public.players), 'nobody at launch is left unshielded');
select is((select launched_at from public.pvp_launch), (select (res ->> 'launched_at')::timestamptz from l1), 'the launch time is recorded');
-- Run again (a retry, or a later deploy): nothing moves.
update public.players set shield_until = null where id = launch_t.id('E1');
create temp table l2 as select public.pvp_launch_shield() as res;
select is((select res ->> 'already' from l2), 'true', 'a second run is a no-op');
select is((select res ->> 'launched_at' from l2), (select res ->> 'launched_at' from l1), 'and reports the first launch time');
select is((select shield_until from public.players where id = launch_t.id('E1')), null, 'a second run gives no new shields');
select is((select count(*)::int from public.pvp_launch), 1, 'one launch row');
-- A new village after the launch: its own 3 days.
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
  values (launch_t.id('N1'), '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', 'n1@launch.test', '', '{}', '{}', now(), now());
select launch_t.j(launch_t.id('N1'), 'select public.get_state()::text');
select ok((select shield_until between now() + interval '3 days' - interval '1 minute' and now() + interval '3 days' + interval '1 minute'
           from public.players where id = launch_t.id('N1')), 'a new village after the launch starts with a 3-day shield');
select is(launch_t.put('N1', launch_t.snap()) ->> 'base', 'ok', '(its base is saved)');
select launch_t.reset(array['N1']);
update public.players set shield_until = now() + interval '3 days' where id = launch_t.id('N1');
update public.bots set active = false;
select is(launch_t.find('A') ->> 'reason', 'none', 'a new village''s shield keeps it out of matches');
update public.bots set active = true;

-- ===== D3: never match a player active in the last 3 minutes =====
select launch_t.reset(array['D']);
update public.bots set active = false;
update public.players set last_seen = now() - interval '2 minutes 50 seconds' where id = launch_t.id('D');
select is(launch_t.find('A') ->> 'reason', 'none', 'D3: active 2:50 ago, not matched');
update public.players set last_seen = now() - interval '3 minutes 10 seconds' where id = launch_t.id('D');
select is(launch_t.find('A') ->> 'name', (select display_name from public.players where id = launch_t.id('D')), 'D3: idle 3:10, matched');
update public.bots set active = true;

-- ===== D7: players can't finish with their own result while the referee is on =====
select launch_t.reset(array['D']);
update public.bots set active = false;
select is(launch_t.find('A') ->> 'ok', 'true', 'a match');
select is(launch_t.go('A') ->> 'ok', 'true', 'begin_raid');
select is(launch_t.j(launch_t.id('A'), format('select public.finish_raid(%L, %L::jsonb)::text', launch_t.open_raid('A'),
          launch_t.claim('A', '{0,1,2,3}', 3, 100))) ->> 'reason', 'referee', 'finish_raid from a player: refused (the referee finishes raids)');
select is((select status from public.raids where id = launch_t.open_raid('A')), 'fighting', '(the raid stays open)');
select matches(launch_t.call(launch_t.id('A'), format('select public.finish_raid_referee(%L, %L, ''{}''::jsonb, null)::text', launch_t.open_raid('A'), launch_t.id('A'))),
               'permission denied', 'a player can''t call the referee''s finish');
select matches(launch_t.call(launch_t.id('A'), format('select public.raid_referee_input(%L, %L, ''{}''::jsonb)::text', launch_t.open_raid('A'), launch_t.id('A'))),
               'permission denied', 'or its input');

-- Phase 1: the referee's input.
create temp table ri as select public.raid_referee_input(launch_t.open_raid('A'), launch_t.id('A'), launch_t.claim('A', '{0,1,2,3}', 3, 100)) as res,
                               launch_t.open_raid('A') as raid, launch_t.plan('A') as plan;
select is((select res -> 'input' -> 'plan' from ri), (select plan from ri), 'input: the raid''s plan as offered');
select is((select res -> 'input' -> 'army' from ri), '{"fighter": 8}'::jsonb, 'input: an army of exactly the troops dropped');
select is((select res -> 'input' -> 'troop_levels' from ri), (select att_levels -> 'troops' from public.raids, ri where id = ri.raid), 'input: the attacker''s levels from the base');
select is((select jsonb_array_length(res -> 'input' -> 'drops') from ri), 8, 'input: the drop log');
select is((select res -> 'input' ->> 'untimed' from ri), 'false', 'input: a timed raid');
select is((select public.raid_referee_input(raid, launch_t.id('A2'), '{}') -> 'final' ->> 'reason' from ri), 'no such raid', 'someone else''s raid: no input');

-- Phase 2: the verdict decides. The client claimed all 4 buildings; the referee says 0 and 1 fell.
create temp table v1 as select public.finish_raid_referee(raid, launch_t.id('A'), launch_t.claim('A', '{0,1,2,3}', 3, 100),
  jsonb_build_object('destroyed_ids', '[0,1]'::jsonb, 'stars', 2, 'percent', 50, 'steps', 3000,
                     'loot', jsonb_build_array(jsonb_build_array(0, (plan -> 0 ->> 'gold')::int, (plan -> 0 ->> 'grain')::int),
                                               jsonb_build_array(1, (plan -> 1 ->> 'gold')::int / 2, 0)),
                     'sprung', '[4]'::jsonb)) as res
  from ri;
select is((select res ->> 'stars' from v1), '2', 'the referee''s stars, not the client''s 3');
select is((select res ->> 'percent' from v1), '50', 'the referee''s %');
select is((select res -> 'destroyed' from v1), '[0, 1]'::jsonb, 'the referee''s destroyed buildings');
select is((select (v1.res ->> 'gold')::int from v1), (select (plan -> 0 ->> 'gold')::int + (plan -> 1 ->> 'gold')::int / 2 from ri), 'the referee''s loot');
select is((select judged_by from public.raids, ri where id = ri.raid), 'referee', 'judged by the referee');
select ok((select 'referee_differs' = any (flags) from public.raids, ri where id = ri.raid), 'the client''s claim differed: flagged');
select is((select sprung from public.raids, ri where id = ri.raid), '{77}'::int[], 'sprung traps sent on as building ids');
select is((select n from public.events e, ri where e.raid_id = ri.raid and kind = 'lost_gold'),
          (select (res ->> 'gold')::int from v1), 'the defender loses the referee''s loot');
select is((select again ->> 'repeat' from (select public.finish_raid_referee(ri.raid, launch_t.id('A'), '{}', null) as again from ri) x), 'true', 'a repeat returns the stored result');
select is((select count(*)::int from public.events e, ri where e.raid_id = ri.raid and kind in ('loot_gold', 'loot_grain')),
          (select ((res ->> 'gold')::int > 0)::int + ((res ->> 'grain')::int > 0)::int from v1), 'loot events once');

-- ===== D7 backup: claw-back =====
create temp table cb as select (res ->> 'raid')::uuid as raid, (res ->> 'gold')::int as gold, (res ->> 'grain')::int as grain,
  (res ->> 'trophies')::int as ta, (res ->> 'defender_trophies')::int as td from v1;
update public.players set trophies = 500 where id in (launch_t.id('A'), launch_t.id('D'));
select matches(launch_t.call(launch_t.id('A'), format('select public.clawback_raid(%L)::text', (select raid from cb))), 'permission denied', 'a player can''t claw back');
create temp table c1 as select public.clawback_raid((select raid from cb)) as res;
select is((select res ->> 'ok' from c1), 'true', 'clawback_raid on a done raid');
select is((select array_agg(kind || '=' || n order by kind) from public.events e, cb where e.raid_id = cb.raid and source = 'clawback' and player_id = launch_t.id('A')),
          (select array_agg(k || '=' || v order by k) from cb, lateral (values ('clawback_gold', gold), ('clawback_grain', grain)) x(k, v) where v > 0),
          'the attacker gets clawback events for the loot');
select is((select array_agg(kind || '=' || n order by kind) from public.events e, cb where e.raid_id = cb.raid and source = 'clawback' and player_id = launch_t.id('D')),
          (select array_agg(k || '=' || v order by k) from cb, lateral (values ('refund_gold', gold), ('refund_grain', grain)) x(k, v) where v > 0),
          'the defender gets it refunded');
select is((select trophies from public.players where id = launch_t.id('A')), (select 500 - ta from cb), 'the attacker''s trophy gain reversed');
select is((select trophies from public.players where id = launch_t.id('D')), (select 500 - td from cb), 'the defender''s trophy loss reversed');
select ok((select clawed_at is not null and 'clawback' = any (flags) from public.raids, cb where id = cb.raid), 'marked clawed back');
create temp table c2 as select public.clawback_raid((select raid from cb)) as res;
select is((select res ->> 'already' from c2), 'true', 'a second claw-back is a no-op');
select is((select count(*)::int from public.events e, cb where e.raid_id = cb.raid and source = 'clawback'),
          (select count(*)::int from cb, lateral (values (gold), (grain), (gold), (grain)) x(v) where v > 0), 'no extra events');
-- A forged verdict can't pass a holder's allotment (the loot cap stays as the backup).
select launch_t.reset(array['D']);
update public.bots set active = false;
select is(launch_t.find('A') ->> 'ok', 'true', 'another match');
select launch_t.go('A');
create temp table p2 as select launch_t.plan('A') as plan;
create temp table v2 as select public.finish_raid_referee(launch_t.open_raid('A'), launch_t.id('A'), launch_t.claim('A', '{1}', 0, 25),
  jsonb_build_object('destroyed_ids', '[1]'::jsonb, 'stars', 0, 'percent', 25, 'steps', 3000,
                     'loot', '[[1, 999999, 999999], [-1, 5, 5], [99, 5, 5]]'::jsonb, 'sprung', '[]'::jsonb)) as res;
select is((select (res ->> 'gold')::int from v2), (select (plan -> 1 ->> 'gold')::int from p2), 'loot clamped to the holder''s allotment');
select ok((select 'loot' = any (flags) from public.raids where id = (select (res ->> 'raid')::uuid from v2)), 'and flagged');

-- No verdict (the replay failed): the client's result under 010's limits, flagged.
select launch_t.reset(array['D']);
update public.bots set active = false;
select is(launch_t.find('A') ->> 'ok', 'true', 'a third match');
select launch_t.go('A');
create temp table v3 as select public.finish_raid_referee(launch_t.open_raid('A'), launch_t.id('A'), launch_t.claim('A', '{0,1,2,3}', 3, 100),
  '{"error": "boom"}'::jsonb) as res;
select ok((select 'no_referee' = any (flags) and judged_by = 'client' from public.raids where id = (select (res ->> 'raid')::uuid from v3)), 'no verdict: judged as the client''s, flagged no_referee');
select ok((select (res ->> 'gold')::int <= 3 * (select loot_cap from public.pvp_keeps where keep = 3) from v3), 'and under the daily cap');

-- The daily cap holds on the referee's path too.
select launch_t.reset(array['D']);
update public.bots set active = false;
insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until, gold, grain, ended_at)
  values (launch_t.id('A'), launch_t.id('E1'), 'done', '[]', 1, 1, 3, 3, now(), 3 * (select loot_cap from public.pvp_keeps where keep = 3),
          3 * (select loot_cap from public.pvp_keeps where keep = 3), now());
select is(launch_t.find('A') ->> 'ok', 'true', 'a fourth match');
select launch_t.go('A');
create temp table v4 as select public.finish_raid_referee(launch_t.open_raid('A'), launch_t.id('A'), launch_t.claim('A', '{0}', 0, 25),
  jsonb_build_object('destroyed_ids', '[0]'::jsonb, 'stars', 0, 'percent', 25, 'steps', 3000,
                     'loot', jsonb_build_array(jsonb_build_array(0, 100, 100)), 'sprung', '[]'::jsonb)) as res;
select is((select array[(res ->> 'gold')::int, (res ->> 'grain')::int] from v4), array[0, 0], 'daily cap reached: no more loot');
select ok((select 'daily' = any (flags) from public.raids where id = (select (res ->> 'raid')::uuid from v4)), 'flagged daily');

-- The switch off (the function's rollback lever): players finish as in 010.
select launch_t.reset(array['D']);
update public.bots set active = false;
update public.pvp_settings set referee_required = false;
select is(launch_t.find('A') ->> 'ok', 'true', 'a fifth match');
select launch_t.go('A');
select is(launch_t.j(launch_t.id('A'), format('select public.finish_raid(%L, %L::jsonb)::text', launch_t.open_raid('A'),
          launch_t.claim('A', '{1}', 0, 25))) ->> 'ok', 'true', 'referee switched off: finish_raid works for players again');
update public.pvp_settings set referee_required = true;

-- On a bot: its debt shrinks instead.
select launch_t.reset();
update public.bots set active = (id = 40);
select is(launch_t.find('A') ->> 'ok', 'true', 'a bot match');
select launch_t.go('A');
create temp table bb as select public.finish_raid_referee(launch_t.open_raid('A'), launch_t.id('A'), launch_t.claim('A', '{0}', 0, 10),
  jsonb_build_object('destroyed_ids', '[]'::jsonb, 'stars', 0, 'percent', 0, 'steps', 3000,
                     'loot', (select jsonb_build_array(jsonb_build_array((i - 1)::int, (e ->> 'gold')::int / 2, 0)) from jsonb_array_elements(launch_t.plan('A')) with ordinality t(e, i)
                              where (e ->> 'gold')::int > 1 and e ->> 'kind' <> 'townhall' order by i limit 1), 'sprung', '[]'::jsonb)) as res;
select ok((select debt_gold > 0 from public.bot_state where bot = 40), 'the bot owes what was taken');
select is((public.clawback_raid((select (res ->> 'raid')::uuid from bb)) ->> 'ok'), 'true', 'claw back a bot raid');
select is((select debt_gold from public.bot_state where bot = 40), 0::bigint, 'the bot''s debt is forgiven');
select is((select count(*)::int from public.events where raid_id = (select (res ->> 'raid')::uuid from bb) and kind like 'refund%'), 0, 'no refund events for a bot');

-- ===== The bots' weekly Keep promotion =====
select launch_t.reset();
select is(public.bots_weekly(), 0, 'launch week: no promotion yet');
create temp table keeps_before as select keep, count(*) n from public.bots group by keep;
update public.pvp_launch set launched_at = now() - interval '8 days';
select is(public.bots_weekly(), 1, 'a week after the launch: one promotion');
select is(public.bots_weekly(), 0, 'once per week');
select is((select from_keep from public.bot_weeks where week = 1), 1, 'week 1: Keep 1 to Keep 2');
select is((select keep from public.bots where name = (select promoted from public.bot_weeks where week = 1)), 2, 'the promoted name now lives at Keep 2');
select is((select keep from public.bots where id = (select to_bot from public.bot_weeks where week = 1)), 2, '(in a Keep 2 village)');
select is((select name from public.bots where id = (select from_bot from public.bot_weeks where week = 1)), (select fresh from public.bot_weeks where week = 1),
          'a fresh bot holds the Keep 1 village it left');
select ok((select fresh ~ '^Resident [1-9][0-9]{3}$' and fresh <> promoted from public.bot_weeks where week = 1), 'the fresh bot is named like a player');
select is((select trophies from public.bots where id = (select from_bot from public.bot_weeks where week = 1)),
          (select min(trophies) from public.bots where keep = 1), 'the fresh bot starts low: the Keep''s fewest trophies');
select ok((select trophies from public.bots where id = (select to_bot from public.bot_weeks where week = 1))
          > (select min(trophies) from public.bots where keep = 2), 'the promoted bot isn''t the next one replaced at Keep 2');
select is((select count(*)::int from public.bots where name = (select retired from public.bot_weeks where week = 1)), 0, 'the replaced Keep 2 name retires');
select is((select debt_gold + debt_grain from public.bot_state where bot = (select from_bot from public.bot_weeks where week = 1)), 0::bigint, 'the fresh bot owes nothing');
select is((select (public.bot_now(from_bot)).ups from public.bot_weeks where week = 1), 0, 'and its slow upgrades start over');
select is((select array_agg(keep || ':' || n order by keep) from (select keep, count(*) n from public.bots group by keep) x),
          (select array_agg(keep || ':' || n order by keep) from keeps_before), 'the per-Keep spread is unchanged');
select is((select count(distinct name)::int from public.bots), (select count(*)::int from public.bots), 'bot names stay unique');
select ok(not exists (select 1 from public.bots b join names_before n using (id) where (b.plan, b.walls, b.traps) is distinct from (n.plan, n.walls, n.traps)), '(layouts untouched)');
update public.pvp_launch set launched_at = now() - interval '22 days';
select is(public.bots_weekly(), 2, 'missed weeks catch up');
select is((select array_agg(from_keep order by week) from public.bot_weeks), array[1, 2, 3], 'Keep 1, 2, 3 in turn');
update public.pvp_launch set launched_at = now() - interval '50 days';
select is(launch_t.find('A') ->> 'ok', 'true', 'find_match runs the due weeks');
select is((select max(week) from public.bot_weeks), 7, 'up to the current week');
select is((select from_keep from public.bot_weeks where week = 7), 7, 'week 7: Keep 7 to Keep 8');
select is((select array_agg(keep || ':' || n order by keep) from (select keep, count(*) n from public.bots group by keep) x),
          (select array_agg(keep || ':' || n order by keep) from keeps_before), 'still the same spread after 7 weeks');
select ok(not exists (select 1 from public.bots b join names_before n using (id) where b.keep <> n.keep), 'no village changed Keep');
select matches(launch_t.call(launch_t.id('A'), 'select public.bots_weekly()::text'), 'permission denied', 'players can''t run the promotion');

-- ===== RLS on the new tables =====
select matches(launch_t.call(launch_t.id('A'), 'select count(*) from public.pvp_launch'), 'permission denied', 'players can''t read the launch row');
select matches(launch_t.call(launch_t.id('A'), 'update public.pvp_settings set referee_required = false returning 1'), 'permission denied', 'or switch the referee off');
select matches(launch_t.call(launch_t.id('A'), 'select count(*) from public.bot_weeks'), 'permission denied', 'or read the promotions');
select ok((select bool_and(relrowsecurity) from pg_class where relnamespace = 'public'::regnamespace and relname in ('pvp_launch', 'pvp_settings', 'bot_weeks')), 'RLS on');
select ok(has_function_privilege('authenticated', 'public.finish_raid(uuid, jsonb)', 'execute'), 'finish_raid keeps its grant (it answers "referee")');

-- ===== Cleanup: names and debts back as generated; the launch row stays =====
select launch_t.reset();
update public.bots b set name = n.name, trophies = n.trophies from names_before n where n.id = b.id;
delete from public.bot_weeks;
update public.pvp_launch set launched_at = now();
delete from public.raids where attacker in (select launch_t.id(n) from unnest(launch_t.names()) n);
delete from auth.users where id in (select launch_t.id(n) from unnest(launch_t.names()) n);
select is((select count(*)::int from public.players), 0, 'cleanup: no test players left');
select * from finish();
drop schema launch_t cascade;
