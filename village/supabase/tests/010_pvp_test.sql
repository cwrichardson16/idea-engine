-- MULTIPLAYER-SPEC section 6 (SQL), slice S1a: migration 010_pvp.sql.
-- LOCAL DATABASE ONLY. It creates and deletes auth users and commits, so the
-- races can run on two real connections (dblink, which needs the local
-- superuser supabase_admin). Run inside the local Supabase db container:
--   docker exec -i supabase_db_<project> psql -U supabase_admin -d postgres -X -q -f - < village/supabase/tests/010_pvp_test.sql
-- Needs the pgtap and dblink extensions (both ship with supabase/postgres).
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
create extension if not exists dblink with schema extensions;
set search_path = public, extensions;

drop schema if exists pvp_t cascade;
create schema pvp_t;

-- Test players (fixed ids; deleted at start and end).
create function pvp_t.id(n text) returns uuid language sql immutable as $$
  select (case n when 'A' then 'aaaaaaaa' when 'A2' then 'aaaaaaa2' when 'A3' then 'aaaaaaa3'
                 when 'D' then 'dddddddd' when 'D2' then 'ddddddd2' when 'B' then 'bbbbbbbb' end
          || '-0000-4000-8000-000000000001')::uuid $$;
create function pvp_t.claims(uid uuid) returns text language sql immutable as $$
  select json_build_object('sub', uid, 'role', 'authenticated', 'iat', extract(epoch from now())::bigint)::text $$;
-- Runs `q` as player `uid` (role authenticated, auth.uid() = uid); errors come back as 'ERROR: ...'.
create function pvp_t.call(uid uuid, q text) returns text language plpgsql as $$
declare res text;
begin
  perform set_config('request.jwt.claims', pvp_t.claims(uid), true);
  perform set_config('role', 'authenticated', true);
  begin
    execute q into res;
  exception when others then
    res := 'ERROR: ' || sqlerrm;
  end;
  perform set_config('role', 'postgres', true);
  return res;
end $$;
create function pvp_t.j(uid uuid, q text) returns jsonb language sql as $$ select pvp_t.call(uid, q)::jsonb $$;
-- A Keep 3 village: Keep, Treasury, Granary, Mint (1,000 banked), Ballista; a wall; a Powder Keg (id 77).
create function pvp_t.snap(keep int default 3, gold int default 30000, grain int default 30000) returns jsonb language sql as $$
  select jsonb_build_object('v', 1, 'keep', keep, 'gold', gold, 'grain', grain,
    'plan', jsonb_build_array(jsonb_build_array('townhall', keep, 20, 20, 0, 0), jsonb_build_array('goldstorage', 1, 10, 10, 0, 0),
                              jsonb_build_array('elixirstorage', 1, 30, 10, 0, 0), jsonb_build_array('goldmine', 1, 10, 30, 1000, 0),
                              jsonb_build_array('cannon', 1, 15, 15, 0, 0)),
    'walls', '[[1, 19, 19]]'::jsonb, 'traps', '[["powderkeg", 1, 25, 25, 77]]'::jsonb,
    'levels', '{"troops": {"fighter": 1, "archer": 1}}'::jsonb) $$;
create function pvp_t.put(uid uuid, snap jsonb) returns jsonb language sql as $$
  select pvp_t.j(uid, format('select public.put_save(p_text => %L, p_contract => 17, p_base => coalesce((select version from public.saves where player_id = %L), 0), p_snapshot => %L::jsonb)::text',
    'village', uid, snap)) $$;
-- Every test player matchable, nothing open, no shields, no trophies.
create function pvp_t.reset() returns void language sql as $$
  delete from public.events where player_id in (select pvp_t.id(n) from unnest(array['A','A2','A3','D','D2','B']) n);
  delete from public.raids where attacker in (select pvp_t.id(n) from unnest(array['A','A2','A3','D','D2','B']) n);
  update public.players set trophies = 0, shield_until = null, pvp_on = true, last_seen = now() - interval '10 minutes'
    where id in (select pvp_t.id(n) from unnest(array['A','A2','A3','D','D2','B']) n);
$$;
-- Only these defenders can be matched.
create function pvp_t.only(names text[]) returns void language sql as $$
  update public.players set pvp_on = (id in (select pvp_t.id(n) from unnest(names) n))
    where id in (select pvp_t.id(n) from unnest(array['A','A2','A3','D','D2','B']) n);
$$;
create function pvp_t.find(who text) returns jsonb language sql as $$ select pvp_t.j(pvp_t.id(who), 'select public.find_match()::text') $$;
create function pvp_t.open_raid(who text) returns uuid language sql as $$
  select id from public.raids where attacker = pvp_t.id(who) and status in ('scouting', 'fighting') $$;
-- Begin the open raid and pretend the fight started 3 minutes ago (the clock check).
create function pvp_t.go(who text) returns jsonb language plpgsql as $$
declare res jsonb;
begin
  res := pvp_t.j(pvp_t.id(who), format('select public.begin_raid(%L)::text', pvp_t.open_raid(who)));
  update public.raids set fight_at = now() - interval '3 minutes' where id = pvp_t.open_raid(who);
  return res;
end $$;
-- A full 3-star raid on the test village: 20 Spearmen dropped next to it, everything destroyed.
create function pvp_t.full() returns jsonb language sql as $$
  select jsonb_build_object('stars', 3, 'percent', 100, 'steps', 3000,
    'destroyed', '[0,1,2,3,4]'::jsonb,
    'loot', '[[0, 3000, 3000], [1, 3000, 0], [2, 0, 3000], [3, 500, 0]]'::jsonb,
    'sprung', '[6]'::jsonb,
    'drops', (select jsonb_agg(jsonb_build_object('at', 10 * i, 'troop', 'fighter', 'x', 18, 'z', 18)) from generate_series(0, 19) i))
$$;
create function pvp_t.finish(who text, result jsonb) returns jsonb language sql as $$
  select pvp_t.j(pvp_t.id(who), format('select public.finish_raid(%L, %L::jsonb)::text', pvp_t.open_raid(who), result)) $$;
create function pvp_t.conn() returns text language sql as $$
  select 'dbname=postgres user=supabase_admin host=127.0.0.1 port=5432' $$;
create function pvp_t.as_on(c text, uid uuid) returns void language plpgsql as $$
begin
  perform dblink_exec(c, 'begin');
  perform dblink_exec(c, format('set local "request.jwt.claims" = %L', pvp_t.claims(uid)));
  perform dblink_exec(c, 'set local role authenticated');
end $$;

delete from auth.users where id in (select pvp_t.id(n) from unnest(array['A','A2','A3','D','D2','B']) n);
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
  select pvp_t.id(n), '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', lower(n) || '@pvp.test', '',
         '{}', '{}', now(), now()
  from unnest(array['A','A2','A3','D','D2','B']) n;

select no_plan();

-- ===== put_save + p_snapshot (2.2) =====
select is(pvp_t.put(pvp_t.id(n), pvp_t.snap()) ->> 'base', 'ok', 'put_save stores the base of ' || n)
  from unnest(array['A','A2','A3','D','D2']) n;
select is(pvp_t.j(pvp_t.id('B'), 'select public.put_save(''starter'', 17, 0)::text') ->> 'ok', 'true', 'old 3-arg put_save still works (no base)');
select is((select keep from public.players where id = pvp_t.id('D')), 3, 'players.keep set from the base');
select is((select save_version from public.bases where player_id = pvp_t.id('D')), 1, 'base matches the save version');
select is(pvp_t.put(pvp_t.id('D2'), pvp_t.snap(9)) ->> 'base', 'refused: keep', 'Keep 9 snapshot refused');
select is(pvp_t.put(pvp_t.id('D2'), pvp_t.snap(3, 999999999)) ->> 'base', 'refused: storage', 'Gold over the Keep''s storage cap refused');
select is(pvp_t.put(pvp_t.id('D2'), jsonb_set(pvp_t.snap(), '{plan,4,2}', '43')) ->> 'base', 'refused: plan', 'building off the 44 grid refused');
select is(pvp_t.put(pvp_t.id('D2'), jsonb_set(pvp_t.snap(), '{plan,3,4}', '50000')) ->> 'base', 'refused: mint', 'Mint holding more than it can refused');
select is(pvp_t.put(pvp_t.id('D2'), jsonb_set(pvp_t.snap(), '{plan}', (pvp_t.snap() -> 'plan') || '[["cannon",1,1,1,0,0],["cannon",1,5,1,0,0]]')) ->> 'base',
          'refused: count', 'three Ballistas at Keep 3 refused (Clash allows 2)');
select is(pvp_t.put(pvp_t.id('D2'), jsonb_set(pvp_t.snap(), '{levels,troops,wizard}', '9')) ->> 'base', 'refused: levels', 'unknown troop level refused');
select is(pvp_t.put(pvp_t.id('D2'), '"junk"'::jsonb) ->> 'base', 'refused: shape', 'junk snapshot refused');
select is(pvp_t.put(pvp_t.id('D2'), '"junk"'::jsonb) ->> 'ok', 'true', 'the save is still accepted with a bad snapshot');
select is((select count(*)::int from public.bases where player_id = pvp_t.id('D2')), 0, 'a refused snapshot leaves the player unmatchable');
select is(pvp_t.put(pvp_t.id('D2'), pvp_t.snap()) ->> 'base', 'ok', 'a good snapshot again');

-- ===== Rules (1.3, 1.6, 1.7) =====
select is((select array[win, lose] from public.pvp_offer(0, 0)), array[22, 7], 'offer at equal trophies: 22 / 7');
select is((select array[win, lose] from public.pvp_offer(0, 600)), array[43, 1], 'offer, defender 600 higher: 43 / 1');
select is((select array[win, lose] from public.pvp_offer(600, 0)), array[1, 13], 'offer, defender 600 lower: 1 / 13');
select is((select array[win, lose] from public.pvp_offer(0, 5000)), array[43, 1], 'gap clamped to 600');
select is(array[public.pvp_star_gain(1, 22), public.pvp_star_gain(1, 30), public.pvp_star_gain(2, 22), public.pvp_star_gain(3, 22), public.pvp_star_gain(2, 43)],
          array[1, 2, 7, 22, 14], 'stars to trophies: 1 (2 if offer>=30), a third, all');
select is(array(select public.pvp_shield_hours(p) from unnest(array[29, 30, 59, 60, 89, 90, 100]) p), array[0, 12, 12, 14, 14, 16, 16], 'shield hours at 29/30/59/60/89/90/100%');
select is(array(select public.pvp_keep_mult(d) from generate_series(-5, 5) d), array[5, 5, 25, 50, 80, 100, 120, 150, 175, 200, 200], 'Keep difference multiplier');
select is(array[public.pvp_round_cap(250), public.pvp_round_cap(850), public.pvp_round_cap(10000), public.pvp_round_cap(66666.7), public.pvp_round_cap(56)],
          array[300, 900, 10000, 70000, 56]::bigint[], 'cap share rounding (1.1 B)');

-- ===== Loot allotment (1.1-1.3) =====
select is(array(select (e ->> 'gold')::int from jsonb_array_elements(public.pvp_raid_plan(pvp_t.id('D'), 3)) e),
          array[3000, 3000, 0, 500, 0, 0, 0], 'Gold per target, same Keep: 20% of 15,000 per holder, half the Mint');
select is(array(select (e ->> 'grain')::int from jsonb_array_elements(public.pvp_raid_plan(pvp_t.id('D'), 3)) e),
          array[3000, 0, 3000, 0, 0, 0, 0], 'Grain per target, same Keep');
select is(array(select (e ->> 'gold')::int from jsonb_array_elements(public.pvp_raid_plan(pvp_t.id('D'), 1)) e),
          array[4500, 4500, 0, 750, 0, 0, 0], 'attacker 2 Keeps lower: 150%');
select is(array(select (e ->> 'gold')::int from jsonb_array_elements(public.pvp_raid_plan(pvp_t.id('D'), 8)) e),
          array[150, 150, 0, 25, 0, 0, 0], 'attacker 5 Keeps higher: 5%');
select is((public.pvp_raid_plan(pvp_t.id('D'), 3) -> 6 ->> 'id')::int, 77, 'traps carry their building id');
-- Keep 1 village rich enough to hit the cap: 2,500 Gold over 2 holders, cap 500 -> 300 each (rounded), not 250.
update public.bases set keep = 1, gold = 2500, plan = jsonb_set(plan, '{0,1}', '1') where player_id = pvp_t.id('D2');
select is((public.pvp_raid_plan(pvp_t.id('D2'), 1) -> 0 ->> 'gold')::int, 250, 'Keep 1: min(20% of 1,250, round(500/2)) = 250');
update public.bases set gold = 25000 where player_id = pvp_t.id('D2');
select is((public.pvp_raid_plan(pvp_t.id('D2'), 1) -> 0 ->> 'gold')::int, 300, 'Keep 1 capped: the cap share 250 rounds to 300');
select pvp_t.put(pvp_t.id('D2'), pvp_t.snap());

-- ===== Matching filters (1.5) =====
select pvp_t.reset(); select pvp_t.only(array['D']);
update public.players set shield_until = now() + interval '1 hour' where id = pvp_t.id('D');
select is(pvp_t.find('A') ->> 'reason', 'none', 'a shielded village is never matched');
select pvp_t.reset(); select pvp_t.only(array['D']);
update public.players set last_seen = now() - interval '1 minute' where id = pvp_t.id('D');
select is(pvp_t.find('A') ->> 'reason', 'none', 'an online player is never matched');
select pvp_t.reset(); select pvp_t.only(array['D']);
insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until)
  values (pvp_t.id('D'), pvp_t.id('D2'), 'scouting', '[]', 22, 7, 3, 3, now() + interval '1 minute');
select is(pvp_t.find('A') ->> 'reason', 'none', 'a player busy attacking is never matched');
select pvp_t.reset(); select pvp_t.only(array['B']);
select is(pvp_t.find('A') ->> 'reason', 'none', 'a starter account (no base) is never matched');
select is(pvp_t.find('B') ->> 'reason', 'no base', 'a player without a base can''t search');
select pvp_t.reset(); select pvp_t.only(array['D']);
update public.players set last_seen = now() - interval '8 days' where id = pvp_t.id('D');
select is(pvp_t.find('A') ->> 'reason', 'none', 'a village not seen for 7 days is never matched');
select pvp_t.reset(); select pvp_t.only(array['D']);
update public.players set trophies = 700 where id = pvp_t.id('D');
select is(pvp_t.find('A') ->> 'reason', 'none', 'more than 600 trophies apart: no match');
select pvp_t.reset(); select pvp_t.only(array['D']);
update public.players set shield_until = now() + interval '5 hours' where id = pvp_t.id('A');
select is(pvp_t.find('A') ->> 'name', (select display_name from public.players where id = pvp_t.id('D')), 'an eligible village is matched');
select is((select shield_until from public.players where id = pvp_t.id('A')), null, 'searching ends my own shield');
select is((select count(*)::int from public.raids where attacker = pvp_t.id('A') and status = 'scouting' and lease_until > now() + interval '80 seconds'), 1, 'a scouting raid with a 90 s lease');
select is((select search_cost from public.raids where attacker = pvp_t.id('A') and status = 'scouting'), 50, 'Next cost at Keep 3 recorded: 50');
select is(pvp_t.find('A') ->> 'reason', 'none', 'Next with one target: my old raid is voided and the same village is not offered again at once');

-- ===== Next =====
select pvp_t.reset(); select pvp_t.only(array['D', 'D2']);
select pvp_t.find('A');
create temp table first_raid as select id, defender from public.raids where attacker = pvp_t.id('A') and status = 'scouting';
select ok((pvp_t.find('A') ->> 'ok')::boolean, 'Next finds the other village');
select is((select status from public.raids where id = (select id from first_raid)), 'void', 'Next voids the first raid');
select is((select count(*)::int from public.raids where attacker = pvp_t.id('A') and status = 'scouting'), 1, 'exactly one open raid after Next');
select isnt((select defender from public.raids where attacker = pvp_t.id('A') and status = 'scouting'), (select defender from first_raid), 'the second raid is on the other village');
select is((select defender from public.raids where id = (select id from public.raids where attacker = pvp_t.id('A3') and status = 'scouting')), null, '(A3 has nothing open yet)');
select pvp_t.find('A3');
select is((select defender from public.raids where attacker = pvp_t.id('A3') and status = 'scouting'), (select defender from first_raid), 'the first defender is free again for someone else');
select is(pvp_t.go('A') ->> 'ok', 'true', 'begin_raid at the first drop');
select is((select status from public.raids where attacker = pvp_t.id('A') and status in ('scouting', 'fighting')), 'fighting', 'the raid is fighting');
select matches(pvp_t.call(pvp_t.id('A'), 'select public.find_match()::text'), 'finish your raid first', 'Next after begin_raid is refused');
drop table first_raid;

-- ===== finish_raid: loot exactly once =====
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A');
create temp table r1 as select pvp_t.open_raid('A') as id;
select pvp_t.go('A');
create temp table f1 as select pvp_t.finish('A', pvp_t.full()) as res;
select is((select res ->> 'stars' from f1), '3', 'a full raid: 3 stars');
select is((select res ->> 'percent' from f1), '100', 'a full raid: 100%');
select is((select (res ->> 'gold')::int from f1), 6500, 'loot Gold: the server''s allotment (3,000 + 3,000 + 500)');
select is((select (res ->> 'grain')::int from f1), 6000, 'loot Grain: 3,000 + 3,000');
select is((select res -> 'flags' from f1), '[]'::jsonb, 'an honest raid has no flags');
select is((select (res ->> 'trophies')::int from f1), 22, 'attacker gains the whole offer (22) for 3 stars');
select is((select trophies from public.players where id = pvp_t.id('A')), 22, 'attacker trophies 22');
select is((select trophies from public.players where id = pvp_t.id('D')), 0, 'defender trophies never below 0');
select ok((select shield_until between now() + interval '15 hours 59 minutes' and now() + interval '16 hours 1 minute' from public.players where id = pvp_t.id('D')), 'defender gets a 16 h shield at 100%');
select is(array(select kind || ':' || n from public.events where raid_id = (select id from r1) and player_id = pvp_t.id('A') order by kind),
          array['loot_gold:6500', 'loot_grain:6000'], 'attacker events: loot_gold, loot_grain');
select is(array(select kind || ':' || n from public.events where raid_id = (select id from r1) and player_id = pvp_t.id('D') order by kind, n),
          array['lost_gold:6500', 'lost_grain:6000', 'trap:77'], 'defender events: lost_gold, lost_grain, trap (building id)');
select is(pvp_t.j(pvp_t.id('A'), format('select public.finish_raid(%L, %L::jsonb)::text', (select id from r1), pvp_t.full())) ->> 'repeat', 'true', 'finish_raid twice returns the stored result');
select is((select count(*)::int from public.events where raid_id = (select id from r1)), 5, 'finish_raid twice: still one set of events');
select is((select trophies from public.players where id = pvp_t.id('A')), 22, 'finish_raid twice: trophies once');
create temp table gs as select pvp_t.j(pvp_t.id('D'), 'select public.get_state()::text') as s;
select is((select (s -> 'pvp' ->> 'unseen_defenses')::int from gs), 1, 'get_state: one unseen defence');
select ok((select (s -> 'pvp' ->> 'shield_until') is not null from gs), 'get_state: shield_until');
select is((select (s -> 'pvp' ->> 'trophies')::int from gs), 0, 'get_state: trophies');
select is((select count(*)::int from gs, jsonb_array_elements(s -> 'events') e where e ->> 'raid' = (select id::text from r1)), 3, 'get_state: events carry their raid id');
-- A stale snapshot is never robbed twice: D hasn't applied the loss yet.
update public.players set shield_until = null where id = pvp_t.id('D');
select is(array(select (e ->> 'gold')::int from jsonb_array_elements(public.pvp_raid_plan(pvp_t.id('D'), 3)) e),
          array[2350, 2350, 0, 500, 0, 0, 0], 'unapplied lost_gold comes off the stored Gold first');
update public.events set applied = true where raid_id = (select id from r1) and player_id = pvp_t.id('D');
select is((public.pvp_raid_plan(pvp_t.id('D'), 3) -> 0 ->> 'gold')::int, 3000, 'once applied (and saved) the snapshot alone counts');
update public.events set applied = false where raid_id = (select id from r1);

-- ===== 12 h same-pair rule =====
select pvp_t.only(array['D']);
update public.players set last_seen = now() - interval '10 minutes' where id = pvp_t.id('D');
select is(pvp_t.find('A') ->> 'reason', 'none', 'A raided D: shield cleared by hand, A still never gets D within 12 h');
select is(pvp_t.find('A2') ->> 'ok', 'true', 'someone else can still get D');
select pvp_t.reset(); select pvp_t.only(array['D']);
insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until, ended_at)
  values (pvp_t.id('A'), pvp_t.id('D'), 'done', '[]', 22, 7, 3, 3, now(), now() - interval '13 hours');
select is(pvp_t.find('A') ->> 'ok', 'true', 'after 12 h A can get D again');
drop table r1, f1, gs;

-- ===== Forged results: clamped and flagged =====
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A'); select pvp_t.go('A');
create temp table f2 as select pvp_t.finish('A', jsonb_set(pvp_t.full(), '{drops}', '[{"at": 0, "troop": "fighter", "x": 18, "z": 18}]')) as res;
select ok((select res -> 'flags' ? 'afford' from f2), 'one Spearman can''t afford everything: flagged afford');
select ok((select (res ->> 'percent')::int < 100 from f2), 'one Spearman: less than 100%');
select ok((select (res ->> 'gold')::int < 6500 from f2), 'one Spearman: less Gold than claimed');
select ok((select res -> 'flags' ? 'stars' from f2), 'the client''s stars disagree: flagged');
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A'); select pvp_t.go('A');
create temp table f3 as select pvp_t.finish('A', jsonb_build_object('stars', 2, 'percent', 20, 'steps', 5000, 'destroyed', '[0]'::jsonb,
  'loot', '[[0, 3000, 3000]]'::jsonb, 'drops', '[{"at": 4990, "troop": "fighter", "x": 0, "z": 0}]'::jsonb)) as res;
select ok((select res -> 'flags' ? 'reach' from f3), 'a Spearman dropped in the corner 10 ticks before the end can''t reach the Keep: flagged reach');
select is((select (res ->> 'gold')::int from f3), 0, 'unreachable claim pays nothing');
select is((select (res ->> 'stars')::int from f3), 0, 'unreachable claim: 0 stars');
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A'); select pvp_t.go('A');
create temp table f4 as select pvp_t.finish('A', jsonb_set(pvp_t.full(), '{drops}',
  (pvp_t.full() -> 'drops') || '[{"at": 5, "troop": "wizard", "x": 18, "z": 18}, {"at": 5, "troop": "dragon", "x": 1, "z": 1}, {"at": 5, "troop": "fighter", "x": 99, "z": 1}]'::jsonb
  || (select jsonb_agg(jsonb_build_object('at', 20, 'troop', 'fighter', 'x', 18, 'z', 18)) from generate_series(1, 60)))) as res;
select ok((select res -> 'flags' ? 'bad_drop' from f4), 'a troop locked at Keep 3, an unknown one and one off the map: flagged bad_drop');
select ok((select res -> 'flags' ? 'housing' from f4), '80 Spearmen in 70 housing: flagged housing');
select is((select (res ->> 'stars')::int from f4), 3, 'the legal drops still win');
select is((select jsonb_array_length(drops) from public.raids where id = (select (res ->> 'raid')::uuid from f4)), 70, 'only legal drops are kept (70 housing)');
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A'); select pvp_t.go('A');
create temp table f5 as select pvp_t.finish('A', jsonb_set(pvp_t.full(), '{loot}', '[[0, 900000, 900000], [1, 900000, 0], [4, 5000, 5000]]')) as res;
select ok((select res -> 'flags' ? 'loot' from f5), 'loot over the allotment: flagged loot');
select is((select (res ->> 'gold')::int from f5), 6000, 'loot clamped to the allotment (and the Ballista holds none)');
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A'); select pvp_t.go('A');
update public.raids set fight_at = now() - interval '10 seconds' where id = pvp_t.open_raid('A');
create temp table f6 as select pvp_t.finish('A', pvp_t.full()) as res;
select ok((select res -> 'flags' ? 'clock' from f6), '3000 ticks reported 10 s after begin_raid: flagged clock');
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A'); select pvp_t.go('A');
create temp table f7 as select pvp_t.finish('A', jsonb_set(jsonb_set(pvp_t.full(), '{destroyed}', '[0,1,2]'), '{loot}', '[[3, 500, 0], [4, 0, 0]]')) as res;
select is((select (res ->> 'gold')::int from f7), 499, 'a standing Mint pays at most allotment x (hp-1)/hp');
drop table f2, f3, f4, f5, f6, f7;

-- ===== Daily loot cap =====
select pvp_t.reset(); select pvp_t.only(array['D']);
insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until, ended_at, gold, grain)
  values (pvp_t.id('A'), pvp_t.id('D2'), 'done', '[]', 22, 7, 3, 3, now(), now() - interval '1 hour', 59000, 59500);
select pvp_t.find('A'); select pvp_t.go('A');
create temp table f8 as select pvp_t.finish('A', pvp_t.full()) as res;
select ok((select res -> 'flags' ? 'daily' from f8), 'over 3 x the Keep 3 cap in 24 h: flagged daily');
select is((select array[(res ->> 'gold')::int, (res ->> 'grain')::int] from f8), array[1000, 500], 'daily cap: 60,000 per resource per 24 h');
drop table f8;

-- ===== Leases (settle_expired) =====
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A');
create temp table r2 as select pvp_t.open_raid('A') as id;
update public.raids set lease_until = now() - interval '1 second' where id = (select id from r2);
select pvp_t.j(pvp_t.id('A2'), 'select public.get_state()::text');
select is((select status from public.raids where id = (select id from r2)), 'void', 'scouting past its lease: void (settled by anyone''s get_state)');
select is(pvp_t.j(pvp_t.id('A'), format('select public.finish_raid(%L, %L::jsonb)::text', (select id from r2), pvp_t.full())) ->> 'reason', 'void', 'finish on a void raid changes nothing');
select is(pvp_t.j(pvp_t.id('A'), format('select public.begin_raid(%L)::text', (select id from r2))) ->> 'reason', 'void', 'begin on a void raid is refused');
select pvp_t.reset(); select pvp_t.only(array['D']);
update public.players set trophies = 100 where id = pvp_t.id('A');
select pvp_t.find('A'); select pvp_t.go('A');
delete from r2; insert into r2 select pvp_t.open_raid('A');
update public.raids set lease_until = now() - interval '1 second' where id = (select id from r2);
select pvp_t.j(pvp_t.id('A2'), 'select public.get_state()::text');
select is((select status || ':' || stars || ':' || judged_by from public.raids where id = (select id from r2)), 'done:0:expired', 'fighting past its lease: a 0-star loss');
select is((select trophies from public.players where id = pvp_t.id('A')), 92, 'attacker loses the lose offer (8 at 100 trophies above)');
select is((select trophies from public.players where id = pvp_t.id('D')), 8, 'defender gains it');
select is((select count(*)::int from public.events where raid_id = (select id from r2)), 0, 'an expired raid moves no loot');
select is(pvp_t.j(pvp_t.id('A'), format('select public.finish_raid(%L, %L::jsonb)::text', (select id from r2), pvp_t.full())) ->> 'repeat', 'true', 'a late finish gets the settled result, not a new one');
select is((select trophies from public.players where id = pvp_t.id('A')), 92, 'a late finish changes nothing');
-- Late finish before anyone settled it.
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A'); select pvp_t.go('A');
delete from r2; insert into r2 select pvp_t.open_raid('A');
update public.raids set lease_until = now() - interval '1 second' where id = (select id from r2);
select is(pvp_t.j(pvp_t.id('A'), format('select public.finish_raid(%L, %L::jsonb)::text', (select id from r2), pvp_t.full())) ->> 'stars', '0', 'a finish after the lease scores as expired');
-- Ending before the first drop: no penalty.
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A');
select is(pvp_t.finish('A', '{"drops": []}') ->> 'void', 'true', 'End before the first drop: void, no penalty');
select is((select trophies from public.players where id = pvp_t.id('A')), 0, 'no trophies lost for End while scouting');
drop table r2;

-- ===== Race: two find_match on one defender =====
select pvp_t.reset(); select pvp_t.only(array['D']);
select dblink_connect('c1', pvp_t.conn());
select dblink_connect('c2', pvp_t.conn());
select pvp_t.as_on('c1', pvp_t.id('A'));
select pvp_t.as_on('c2', pvp_t.id('A2'));
create temp table race1 as
  select (select r from dblink('c1', 'select public.find_match()::text') as t(r text))::jsonb as a,
         (select r from dblink('c2', 'select public.find_match()::text') as t(r text))::jsonb as b;
select dblink_exec('c1', 'commit'); select dblink_exec('c2', 'commit');
select ok((select (a ->> 'ok')::boolean from race1), 'race: the first search (transaction still open) gets D');
select is((select b ->> 'reason' from race1), 'none', 'race: the second search skips the locked D and finds none');
select is((select count(*)::int from public.raids where defender = pvp_t.id('D') and status in ('scouting', 'fighting')), 1, 'race: exactly one open raid on D');
-- Same race, two defenders: the second gets the next candidate.
select pvp_t.reset(); select pvp_t.only(array['D', 'D2']);
select pvp_t.as_on('c1', pvp_t.id('A'));
select pvp_t.as_on('c2', pvp_t.id('A2'));
create temp table race2 as
  select (select r from dblink('c1', 'select public.find_match()::text') as t(r text))::jsonb as a,
         (select r from dblink('c2', 'select public.find_match()::text') as t(r text))::jsonb as b;
select dblink_exec('c1', 'commit'); select dblink_exec('c2', 'commit');
select ok((select (a ->> 'ok')::boolean and (b ->> 'ok')::boolean from race2), 'race, two defenders: both searches succeed');
select is((select count(distinct defender)::int from public.raids where status = 'scouting' and attacker in (pvp_t.id('A'), pvp_t.id('A2'))), 2, 'race: each got a different defender');
-- Unique index as the last line: a committed raid on D makes a second insert fail.
select throws_ok(format($q$insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until)
  values (%L, %L, 'scouting', '[]', 1, 1, 3, 3, now() + interval '1 minute')$q$, pvp_t.id('A3'), (select defender from public.raids where attacker = pvp_t.id('A') and status = 'scouting')),
  '23505', null, 'one open raid per defender (unique index)');

-- ===== Race: two finishes =====
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A'); select pvp_t.go('A');
create temp table r3 as select pvp_t.open_raid('A') as id;
select pvp_t.as_on('c1', pvp_t.id('A'));
select pvp_t.as_on('c2', pvp_t.id('A'));
create temp table race3 (a jsonb, b jsonb, busy int);
insert into race3 (a) select (select r from dblink('c1', format('select public.finish_raid(%L, %L::jsonb)::text', (select id from r3), pvp_t.full())) as t(r text))::jsonb;
select dblink_send_query('c2', format('select public.finish_raid(%L, %L::jsonb)::text', (select id from r3), pvp_t.full()));
select pg_sleep(0.5);
update race3 set busy = dblink_is_busy('c2');
select dblink_exec('c1', 'commit');
update race3 set b = (select r from dblink_get_result('c2') as t(r text))::jsonb;
select * from dblink_get_result('c2') as t(r text);
select dblink_exec('c2', 'commit');
select is((select busy from race3), 1, 'race: the second finish waits while the first is open');
select is((select a ->> 'stars' from race3), '3', 'race: the first finish scores the raid');
select is((select b ->> 'repeat' from race3), 'true', 'race: the second finish gets the stored result');
select is((select count(*)::int from public.events where raid_id = (select id from r3)), 5, 'race: one set of events');
select is((select trophies from public.players where id = pvp_t.id('A')), 22, 'race: trophies once');

-- ===== Per-player event lock (finish_raid and anki_commit) =====
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A'); select pvp_t.go('A');
delete from r3; insert into r3 select pvp_t.open_raid('A');
select dblink_exec('c1', 'begin');
select * from dblink('c1', format('select public.lock_player_events(%L)::text', pvp_t.id('D'))) as t(r text);
select pvp_t.as_on('c2', pvp_t.id('A'));
select dblink_send_query('c2', format('select public.finish_raid(%L, %L::jsonb)::text', (select id from r3), pvp_t.full()));
select pg_sleep(0.5);
select is(dblink_is_busy('c2'), 1, 'finish_raid waits for the defender''s event lock');
select dblink_exec('c1', 'commit');
select ok((select (r::jsonb ->> 'stars') = '3' from dblink_get_result('c2') as t(r text)), 'finish_raid goes on once the lock is free');
select * from dblink_get_result('c2') as t(r text);
select dblink_exec('c2', 'commit');
insert into public.anki_links (player_id, paired_ms, pair_day, utc_offset_min, rollover_hour) values (pvp_t.id('D'), 0, 0, 0, 4);
select dblink_exec('c1', 'begin');
select * from dblink('c1', format('select public.lock_player_events(%L)::text', pvp_t.id('D'))) as t(r text);
select dblink_send_query('c2', format($q$select public.anki_commit(%L, 0, '{"events": [["review", 5, 1]]}'::jsonb)::text$q$, pvp_t.id('D')));
select pg_sleep(0.5);
select is(dblink_is_busy('c2'), 1, 'anki_commit waits for the player''s event lock');
select dblink_exec('c1', 'commit');
select ok((select (r::jsonb ->> 'ok') = 'true' from dblink_get_result('c2') as t(r text)), 'anki_commit goes on once the lock is free');
select * from dblink_get_result('c2') as t(r text);
select is((select count(*)::int from public.events where player_id = pvp_t.id('D') and kind = 'review'), 1, 'anki_commit wrote its event');
delete from public.anki_batches where player_id = pvp_t.id('D');
delete from public.anki_links where player_id = pvp_t.id('D');
-- ===== Race: one player, two overlapping searches, an expired raid =====
-- find_match takes pvp_lock(me) before settle_expired (raids -> players -> events),
-- so the second request waits on the first instead of deadlocking.
select pvp_t.reset(); select pvp_t.only(array['D']);
update public.players set trophies = 100 where id = pvp_t.id('A');
select pvp_t.find('A'); select pvp_t.go('A');
delete from r3; insert into r3 select pvp_t.open_raid('A');
update public.raids set lease_until = now() - interval '1 second' where id = (select id from r3);
update public.players set last_seen = now() - interval '10 minutes' where id = pvp_t.id('D');
select pvp_t.only(array['D', 'D2']);  -- D itself is out for 12 h once the expired raid is settled
create temp table race4 (a jsonb, b text, busy int);
select pvp_t.as_on('c1', pvp_t.id('A'));
select pvp_t.as_on('c2', pvp_t.id('A'));
insert into race4 (a) select (select r from dblink('c1', 'select public.find_match()::text') as t(r text))::jsonb;
select dblink_send_query('c2', 'select public.find_match()::text');
select pg_sleep(0.5);
update race4 set busy = dblink_is_busy('c2');
select dblink_exec('c1', 'commit');
update race4 set b = (select r from dblink_get_result('c2', false) as t(r text));
select * from dblink_get_result('c2', false) as t(r text);
select dblink_exec('c2', 'commit');
select is((select busy from race4), 1, 'same player, two searches: the second waits for the first');
select ok((select (a ->> 'ok')::boolean from race4), 'the first search settles the expired raid and finds the other village');
select ok((select b is not null and b not like 'ERROR%' and b::jsonb ? 'ok' from race4), 'the second search finishes without an error (no deadlock)');
select is((select status || ':' || judged_by from public.raids where id = (select id from r3)), 'done:expired', 'the expired raid is settled once');
select is((select trophies from public.players where id = pvp_t.id('A')), 92, 'the attacker loses the lose offer once');
select is((select b::jsonb ->> 'reason' from race4), 'none', 'the second search is a Next: it voids the first raid, and nobody is left');
select is((select count(*)::int from public.raids where attacker = pvp_t.id('A') and status in ('scouting', 'fighting')), 0, 'no stray open raid for A afterwards');
drop table race4;
select dblink_disconnect('c1'); select dblink_disconnect('c2');
drop table r3, race1, race2, race3;

-- ===== RLS: what player B can't see or do (2.4) =====
select pvp_t.reset(); select pvp_t.only(array['D']);
select pvp_t.find('A');
create temp table r4 as select pvp_t.open_raid('A') as id;
insert into public.events (player_id, kind, n) values (pvp_t.id('A'), 'review', 1);
select is(pvp_t.call(pvp_t.id('B'), format('select count(*) from public.saves where player_id = %L', pvp_t.id('A'))), '0', 'B can''t read A''s save');
select is(pvp_t.call(pvp_t.id('B'), format('select count(*) from public.events where player_id = %L', pvp_t.id('A'))), '0', 'B can''t read A''s events');
select is(pvp_t.call(pvp_t.id('A'), format('select count(*) from public.events where player_id = %L', pvp_t.id('A'))), '1', '(A can read its own events)');
select is(pvp_t.call(pvp_t.id('B'), format('select count(*) from public.players where id = %L', pvp_t.id('A'))), '0', 'B can''t read A''s player row');
select matches(pvp_t.call(pvp_t.id('B'), 'select count(*) from public.raids'), 'permission denied', 'B can''t select raids');
select matches(pvp_t.call(pvp_t.id('A'), 'select count(*) from public.raids'), 'permission denied', 'not even its own raids (RPCs only)');
select matches(pvp_t.call(pvp_t.id('B'), 'select count(*) from public.bases'), 'permission denied', 'B can''t select bases');
select matches(pvp_t.call(pvp_t.id('B'), 'select count(*) from public.troop_stats'), 'permission denied', 'reference tables are server-only');
select matches(pvp_t.call(pvp_t.id('B'), format('insert into public.events (player_id, kind, n) values (%L, %L, 999) returning id', pvp_t.id('B'), 'loot_gold')), 'row-level security|permission denied', 'B can''t insert events');
select is(pvp_t.call(pvp_t.id('B'), format('with u as (update public.players set trophies = 999 where id = %L returning 1) select count(*) from u', pvp_t.id('B'))), '0', 'B can''t update its own trophies');
select is(pvp_t.call(pvp_t.id('B'), format('with u as (update public.events set applied = false where player_id = %L returning 1) select count(*) from u', pvp_t.id('A'))), '0', 'B can''t touch A''s events');
select matches(pvp_t.call(pvp_t.id('B'), format($q$insert into public.raids (attacker, defender, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until) values (%L, %L, 'done', '[]', 1, 1, 1, 1, now()) returning 1$q$, pvp_t.id('B'), pvp_t.id('A'))), 'permission denied', 'B can''t insert raids');
select matches(pvp_t.call(pvp_t.id('B'), format($q$select public.pvp_score(%L, 3, 100, 999, 999, '{}', '{}', null, '{}', 'client')::text$q$, (select id from r4))), 'permission denied', 'B can''t call the scorer');
select matches(pvp_t.call(pvp_t.id('B'), 'select public.settle_expired()::text'), 'permission denied', 'B can''t call settle_expired');
select matches(pvp_t.call(pvp_t.id('B'), format('select public.pvp_raid_plan(%L, 3)::text', pvp_t.id('A'))), 'permission denied', 'B can''t read a plan outside a raid');
select matches(pvp_t.call(pvp_t.id('B'), format('select public.finish_raid(%L, %L::jsonb)::text', (select id from r4), pvp_t.full())), 'no such raid', 'B can''t finish A''s raid');
select matches(pvp_t.call(pvp_t.id('B'), format('select public.begin_raid(%L)::text', (select id from r4))), 'no such raid', 'B can''t begin A''s raid');
select is((select status from public.raids where id = (select id from r4)), 'scouting', 'A''s raid untouched');
select ok(not has_function_privilege('anon', 'public.find_match(uuid[])', 'execute'), 'anon can''t call find_match');
select ok(not has_function_privilege('anon', 'public.finish_raid(uuid, jsonb)', 'execute'), 'anon can''t call finish_raid');
select ok(has_function_privilege('authenticated', 'public.put_save(text, int, int, bigint[], int, jsonb)', 'execute'), 'players can call put_save');
select ok(not exists (select 1 from pg_proc where proname = 'put_save' and pronargs = 5), 'the old 5-argument put_save is gone (no overload)');
select ok(not exists (select 1 from pg_policies where tablename in ('raids', 'bases', 'troop_stats', 'spell_stats', 'building_hp', 'pvp_kinds', 'pvp_kind_limits', 'pvp_keep_army', 'pvp_keeps')), 'no policies on the new tables');
select ok((select bool_and(relrowsecurity) from pg_class where relnamespace = 'public'::regnamespace and relname in ('raids', 'bases', 'troop_stats', 'spell_stats', 'building_hp', 'pvp_kinds', 'pvp_kind_limits', 'pvp_keep_army', 'pvp_keeps')), 'RLS on for every new table');
-- What the attacker does see: name, Keep, trophies and the plan with loot, only for its own raid.
select pvp_t.reset(); select pvp_t.only(array['D']);
create temp table m as select pvp_t.find('A') as res;
select is((select array(select jsonb_object_keys(res) order by 1) from m), array['cost','gold','grain','keep','name','offer_lose','offer_win','ok','plan','raid','trophies'], 'find_match returns name, Keep, trophies, plan, loot and offers only');
select ok((select not (res::text ~ 'village|save|text') from m), 'no save text in the match');
drop table r4, m;

-- ===== Cleanup =====
delete from auth.users where id in (select pvp_t.id(n) from unnest(array['A','A2','A3','D','D2','B']) n);
select is((select count(*)::int from public.players), 0, 'cleanup: no test players left');
select * from finish();
drop schema pvp_t cascade;
