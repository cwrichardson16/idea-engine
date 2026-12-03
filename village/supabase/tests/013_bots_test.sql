-- Bot villages (013_bots.sql; MULTIPLAYER-SPEC D2, slice S6).
-- LOCAL DATABASE ONLY (creates and deletes auth users, commits). Run in the
-- local Supabase db container, after migrations 001-011 (012 not needed) + 013:
--   docker exec -i supabase_db_<project> psql -U supabase_admin -d postgres -X -q -f - < village/supabase/tests/013_bots_test.sql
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

drop schema if exists bots_t cascade;
create schema bots_t;

-- No real-user data in the migration: before this test adds anyone, the
-- database (fresh, migrations only) has no users, players, saves or events.
create table bots_t.before as
  select (select count(*) from auth.users) as users, (select count(*) from public.players) as players,
         (select count(*) from public.saves) as saves, (select count(*) from public.events) as events,
         (select count(*) from public.raids) as raids, (select count(*) from public.bases) as bases;

create function bots_t.names() returns text[] language sql immutable as $$
  select array['A','A2','R1','R2','R3','P0','P1','P2','P3','P4','P5','P6','P7','P8','P9'] $$;
create function bots_t.id(n text) returns uuid language sql immutable as $$
  select (lpad(to_hex(array_position(bots_t.names(), n)), 8, 'b') || '-0000-4000-8000-0000000000' || lpad(array_position(bots_t.names(), n)::text, 2, '0'))::uuid $$;
create function bots_t.claims(uid uuid) returns text language sql immutable as $$
  select json_build_object('sub', uid, 'role', 'authenticated', 'iat', extract(epoch from now())::bigint)::text $$;
create function bots_t.call(uid uuid, q text) returns text language plpgsql as $$
declare res text; was text := current_user;
begin
  perform set_config('request.jwt.claims', bots_t.claims(uid), true);
  perform set_config('role', 'authenticated', true);
  begin
    execute q into res;
  exception when others then
    res := 'ERROR: ' || sqlerrm;
  end;
  -- Back to the caller (inside a DO block the role would otherwise stick).
  perform set_config('role', was, true);
  return res;
end $$;
create function bots_t.j(uid uuid, q text) returns jsonb language sql as $$ select bots_t.call(uid, q)::jsonb $$;
create function bots_t.snap(keep int default 3, gold int default 30000, grain int default 30000) returns jsonb language sql as $$
  select jsonb_build_object('v', 1, 'keep', keep, 'gold', gold, 'grain', grain,
    'plan', jsonb_build_array(jsonb_build_array('townhall', keep, 20, 20, 0, 0), jsonb_build_array('goldstorage', 1, 10, 10, 0, 0),
                              jsonb_build_array('elixirstorage', 1, 30, 10, 0, 0), jsonb_build_array('cannon', 1, 15, 15, 0, 0)),
    'walls', '[]'::jsonb, 'traps', '[]'::jsonb, 'levels', '{"troops": {"fighter": 1, "archer": 1}}'::jsonb) $$;
create function bots_t.put(n text, snap jsonb) returns jsonb language sql as $$
  select bots_t.j(bots_t.id(n), format('select public.put_save(p_text => %L, p_contract => 17, p_base => coalesce((select version from public.saves where player_id = %L), 0), p_snapshot => %L::jsonb)::text',
    'village', bots_t.id(n), snap)) $$;
-- Nothing open, no shields, no trophies; real players pvp_on only if named; every bot fresh and active.
create function bots_t.reset(reals text[] default '{}') returns void language sql as $$
  delete from public.events where player_id in (select bots_t.id(n) from unnest(bots_t.names()) n);
  delete from public.raids where attacker in (select bots_t.id(n) from unnest(bots_t.names()) n);
  update public.players set trophies = 0, shield_until = null, last_seen = now() - interval '10 minutes',
    pvp_on = (id in (select bots_t.id(n) from unnest(reals) n))
    where id in (select bots_t.id(n) from unnest(bots_t.names()) n);
  update public.bot_state set debt_gold = 0, debt_grain = 0, as_of = now(), shield_until = null, born = now();
  update public.bots set active = true;
$$;
create function bots_t.find(who text) returns jsonb language sql as $$ select bots_t.j(bots_t.id(who), 'select public.find_match()::text') $$;
create function bots_t.open_raid(who text) returns uuid language sql as $$
  select id from public.raids where attacker = bots_t.id(who) and status in ('scouting', 'fighting') $$;
create function bots_t.open_bot(who text) returns int language sql as $$
  select bot from public.raids where attacker = bots_t.id(who) and status in ('scouting', 'fighting') $$;
create function bots_t.go(who text) returns jsonb language plpgsql as $$
declare res jsonb;
begin
  res := bots_t.j(bots_t.id(who), format('select public.begin_raid(%L)::text', bots_t.open_raid(who)));
  update public.raids set fight_at = now() - interval '3 minutes' where id = bots_t.open_raid(who);
  return res;
end $$;
-- A raid result claiming every building of the open raid's plan, with 20
-- Spearmen dropped on each and every allotment claimed.
create function bots_t.all_of(who text) returns jsonb language sql as $$
  with p as (select e, (i - 1)::int as idx from public.raids r, jsonb_array_elements(r.plan) with ordinality t(e, i)
             where r.id = bots_t.open_raid(who) and e ->> 'kind' not in ('wall', 'powderkeg', 'snare', 'greatkeg', 'skykeg'))
  select jsonb_build_object('stars', 3, 'percent', 100, 'steps', 5000,
    'destroyed', (select jsonb_agg(idx) from p),
    'loot', (select jsonb_agg(jsonb_build_array(idx, (e ->> 'gold')::int, (e ->> 'grain')::int)) from p),
    'sprung', '[]'::jsonb,
    'drops', (select jsonb_agg(jsonb_build_object('at', 10, 'troop', 'fighter', 'x', least((e ->> 'x')::int + 1, 43), 'z', least((e ->> 'z')::int + 1, 43)))
              from p, generate_series(1, 2)))
$$;
create function bots_t.finish(who text, result jsonb) returns jsonb language sql as $$
  select bots_t.j(bots_t.id(who), format('select public.finish_raid(%L, %L::jsonb)::text', bots_t.open_raid(who), result)) $$;
-- Score the open raid directly (the judge is 010's, tested there): stars, %, loot.
create function bots_t.score(who text, stars int, pct int, g int, r int) returns jsonb language sql as $$
  select public.pvp_score(bots_t.open_raid(who), stars, pct, g, r, '{}', '{}', null, '{}', 'client') $$;
create function bots_t.total(plan jsonb, res text) returns bigint language sql immutable as $$
  select coalesce(sum((e ->> res)::bigint), 0) from jsonb_array_elements(plan) e $$;
-- A bot's snapshot as a player's client would send it, with `ups` upgrades.
create function bots_t.bot_snap(b public.bots) returns jsonb language sql as $$
  select jsonb_build_object('v', 1, 'keep', b.keep, 'gold', b.gold, 'grain', b.grain, 'plan', public.bot_plan_now(b.id),
                            'walls', b.walls, 'traps', b.traps) $$;
create function bots_t.only_bot(id int) returns void language sql as $$
  update public.bots set active = (bots.id = only_bot.id) $$;

delete from auth.users where id in (select bots_t.id(n) from unnest(bots_t.names()) n);
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
  select bots_t.id(n), '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', lower(n) || '@bots.test', '',
         '{}', '{}', now(), now()
  from unnest(bots_t.names()) n;

select no_plan();

-- The launch step has run (D4; 013_launch_test.sql tests it) and players
-- finish raids themselves here (the referee's path is 013_launch_test.sql's).
select public.pvp_launch_shield();
update public.pvp_settings set referee_required = false;

-- ===== The seed: no real-user data =====
select is((select array[users, players, saves, events, raids, bases]::bigint[] from bots_t.before), array[0, 0, 0, 0, 0, 0]::bigint[],
          'the migration adds no users, players, saves, events, raids or bases');
select ok(not exists (select 1 from information_schema.columns where table_schema = 'public' and table_name in ('bots', 'bot_state')
                      and data_type = 'uuid'), 'bot tables hold no user ids');
select ok(not exists (select 1 from public.bots where name ~* '(bot|npc|test|fake)'), 'no bot tag in any name');
select ok(not exists (select 1 from public.bots where name !~ '^Resident [1-9][0-9]{3}$'), 'named like players (who can''t rename yet): Resident NNNN');

-- ===== 120 bots, about 15 per Keep, extra at Keep 2-5 =====
select is((select count(*)::int from public.bots), 120, '120 bots');
select is((select count(*)::int from public.bot_state), 120, 'each with its state');
select is(array(select count(*)::int from public.bots group by keep order by keep), array[12, 17, 17, 17, 17, 14, 13, 13], 'per Keep 1-8');
select is((select count(distinct persona)::int from public.bots), 5, 'five player types');
select ok((select bool_and(n between 20 and 28) from (select count(*) n from public.bots group by persona) x), 'about a fifth each');
select is((select count(distinct style)::int from public.bots), 6, 'six layout styles');
select is((select count(distinct name)::int from public.bots), 120, 'names unique');
select ok((select count(distinct trophies) >= 100 from public.bots), 'trophies vary');
select ok((select count(distinct gold) >= 100 from public.bots), 'loot varies');
select ok((select count(distinct plan::text) = 120 from public.bots), 'no two plans alike');

-- ===== Caps: every bot passes the player snapshot check at its Keep, also fully upgraded =====
select bots_t.reset();
select is((select count(*)::int from public.bots b where public.pvp_check_snapshot(bots_t.bot_snap(b)) is not null), 0,
          'every bot obeys a player''s caps (counts, levels, storage, grid)');
select is((select string_agg(b.id || ':' || public.pvp_check_snapshot(bots_t.bot_snap(b)), ',') from public.bots b
           where public.pvp_check_snapshot(bots_t.bot_snap(b)) is not null), null, '(none refused)');
update public.bot_state set born = now() - interval '400 days';
select is((select count(*)::int from public.bots b where public.pvp_check_snapshot(bots_t.bot_snap(b)) is not null), 0,
          'and after every slow upgrade');
select ok((select bool_and((select n.ups from public.bot_now(b.id) n) = jsonb_array_length(b.upgrades)) from public.bots b), 'all upgrades landed after 400 days');
-- Slow upgrades: none on day 0, one every 3 days.
update public.bot_state set born = now();
select is((select sum((select n.ups from public.bot_now(b.id) n))::int from public.bots b), 0, 'no upgrades on day 0');
update public.bot_state set born = now() - interval '7 days';
select ok((select bool_and((select n.ups from public.bot_now(b.id) n) = least(jsonb_array_length(b.upgrades), (7 + b.id % 3) / 3))
           from public.bots b), 'after 7 days: 2 or 3 upgrades each (offset by bot)');
select ok((select bool_and(public.bot_plan_now(b.id) <> b.plan) from public.bots b where jsonb_array_length(b.upgrades) > 0),
          'an upgraded bot''s plan changed');
select ok((select bool_and(public.bot_plan_now(b.id) = b.plan) from public.bots b where b.persona = 'maxed'), 'maxed bots have nothing to upgrade');
update public.bot_state set born = now();

-- ===== Players for the matching tests =====
select is(bots_t.put(n, bots_t.snap(3)) ->> 'base', 'ok', 'base for ' || n) from unnest(bots_t.names()) n;

-- ===== D2: bots only when fewer than 3 real targets =====
select bots_t.reset(array['R1', 'R2', 'R3']);
create temp table d2a as select bots_t.find('A') as res from generate_series(1, 12);
select ok((select bool_and((res ->> 'ok')::boolean) from d2a), 'three real targets: always a match');
select is((select count(*)::int from public.raids where attacker = bots_t.id('A') and bot is not null), 0, 'three real targets: never a bot (12 searches)');
drop table d2a;

select bots_t.reset(array['R1', 'R2']);
create temp table d2b (n int, res jsonb, bot int);
insert into d2b select 1, bots_t.find('A'), bots_t.open_bot('A');
insert into d2b select 2, bots_t.find('A'), bots_t.open_bot('A');
insert into d2b select 3, bots_t.find('A'), bots_t.open_bot('A');
insert into d2b select 4, bots_t.find('A'), bots_t.open_bot('A');
select is((select array_agg(bot is null order by n) from d2b), array[true, true, false, false], 'two real targets: both real ones first, then bots on Next');
select ok((select (select res ->> 'name' from d2b where n = 1) <> (select res ->> 'name' from d2b where n = 2)), 'the two real ones, not the same one twice');
select ok((select (select bot from d2b where n = 3) <> (select bot from d2b where n = 4)), 'Next moves to another bot');
drop table d2b;

select bots_t.reset();
create temp table m as select bots_t.find('A') as res;
select is((select res ->> 'ok' from m), 'true', 'no real targets: a bot is offered');
select is((select array(select jsonb_object_keys(res) order by 1) from m),
          array['cost','gold','grain','keep','name','offer_lose','offer_win','ok','plan','raid','trophies'], 'a bot looks exactly like a player''s match');
select ok((select not (res::text ~* '(persona|maxed|rushed|farmer|half-done|wall-lazy|"bot")') from m), 'no bot tag in the match');
select is((select (res ->> 'keep')::int from m), 3, 'nearest Keep first: a Keep 3 bot for a Keep 3 attacker');
select ok((select bots_t.total(res -> 'plan', 'gold') > 0 and bots_t.total(res -> 'plan', 'grain') > 0 from m), 'with loot to take');
select is((select res -> 'plan' from m), (select r.plan from public.raids r where r.id = bots_t.open_raid('A')), 'the raid holds the plan offered');
select is((select res -> 'plan' from m), (select public.bot_raid_plan(bots_t.open_bot('A'), 3)), 'the plan is the bot''s by the loot rules');
select is((select (res ->> 'name') from m), (select name from public.bots where id = bots_t.open_bot('A')), 'under its own name');
select is((select (res ->> 'trophies')::int from m), (select trophies from public.bots where id = bots_t.open_bot('A')), 'with its trophies');
drop table m;

-- Fair band: Next never leaves my Keep +-1, however often it is pressed.
select is(bots_t.put('A2', bots_t.snap(5)) ->> 'base', 'ok', 'a Keep 5 attacker');
select bots_t.reset();
create temp table band (n int, res jsonb);
do $$ begin for i in 1..12 loop insert into band values (i, bots_t.find('A2')); end loop; end $$;
select ok((select bool_and((res ->> 'ok')::boolean) from band), 'fair band: 12 Next presses at Keep 5 all find a bot');
select is((select array_agg(distinct (res ->> 'keep')::int) filter (where (res ->> 'keep')::int not between 4 and 6) from band), null,
          'fair band: 12 Next presses at Keep 5 never offer a bot outside Keep 4-6');
select ok((select count(distinct res ->> 'name') from band) >= 10, 'fair band: and mostly different bots');
drop table band;
-- A band of three bots (more outside it): Next recycles them, longest-shown first, never widening.
select bots_t.reset();
create temp table three as select id from public.bots where keep = 5 order by id limit 3;
update public.bots set active = (id in (select id from three) or keep not between 4 and 6);
create temp table band (n int, res jsonb, bot int);
-- (One transaction has one now(): each search is aged a second after it, so they have an order.)
do $$ begin for i in 1..9 loop
  insert into band select i, bots_t.find('A2'), bots_t.open_bot('A2');
  update public.raids set started_at = started_at - interval '1 second' where attacker = bots_t.id('A2');
end loop; end $$;
select ok((select bool_and((res ->> 'ok')::boolean) from band), 'band exhausted: Next still finds a bot');
select ok((select bool_and(bot in (select id from three)) from band), 'band exhausted: only the three in-band bots come back, never a wider Keep');
select is((select array_agg(bot order by n) from band where n > 3),
          (select array_agg(b.bot order by b.n) from band b where b.n between 1 and 6),
          'band exhausted: the one shown longest ago comes back first');
drop table band;
drop table three;
-- No active bot within +-1: the nearest Keep that has one, not a random one.
select bots_t.reset();
update public.bots set active = keep in (1, 8);
create temp table far as select bots_t.find('A2') as res;
select is((select (res ->> 'keep')::int from far), 8, 'nothing within +-1: the nearest Keep with bots (8 for a Keep 5, not 1)');
drop table far;
select bots_t.reset();

-- small_pool_has_targets: 10 players all shielded each still have >= 3 targets with loot.
select bots_t.reset(array['P0','P1','P2','P3','P4','P5','P6','P7','P8','P9']);
update public.players set shield_until = now() + interval '3 days' where id in (select bots_t.id('P' || i) from generate_series(0, 9) i);
create temp table sp (who text, k int, ok boolean, loot bigint, bot int);
do $$ declare i int; k int; r jsonb; begin
  for i in 0..9 loop
    for k in 1..3 loop
      r := bots_t.find('P' || i);
      insert into sp values ('P' || i, k, (r ->> 'ok')::boolean, coalesce((r ->> 'gold')::bigint + (r ->> 'grain')::bigint, 0), bots_t.open_bot('P' || i));
    end loop;
  end loop;
end $$;
select ok((select bool_and(ok and loot > 0 and bot is not null) from sp), 'small_pool_has_targets: every search of 10 shielded players finds a bot with loot');
select ok((select bool_and(n >= 3) from (select count(distinct bot) n from sp group by who) x), 'small_pool_has_targets: 3 different targets each');
drop table sp;

-- ===== Bots obey the rules a player's base does =====
select bots_t.reset();
select bots_t.only_bot(40);
update public.bot_state set shield_until = now() + interval '1 hour' where bot = 40;
select is(bots_t.find('A') ->> 'reason', 'none', 'a shielded bot is never offered');
update public.bot_state set shield_until = null where bot = 40;
select is((bots_t.find('A') ->> 'ok'), 'true', 'unshielded: offered');
select is(bots_t.find('A2') ->> 'reason', 'none', 'a bot under attack is not offered to another (one open raid per bot)');
select matches(bots_t.call(bots_t.id('A2'), format($q$select 1 from public.raids$q$)), 'permission denied', '(raids stay server-only)');
-- One open raid per bot, as the last line.
select throws_ok(format($q$insert into public.raids (attacker, bot, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until)
                           values (%L, 40, 'scouting', '[]', 1, 1, 3, 3, now() + interval '1 minute')$q$, bots_t.id('A2')), '23505', null, 'unique open raid per bot');
select throws_ok(format($q$insert into public.raids (attacker, defender, bot, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until)
                           values (%L, %L, 41, 'done', '[]', 1, 1, 3, 3, now())$q$, bots_t.id('A2'), bots_t.id('R1')), '23514', null, 'a raid has a defender or a bot, not both');
select throws_ok(format($q$insert into public.raids (attacker, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until)
                           values (%L, 'done', '[]', 1, 1, 3, 3, now())$q$, bots_t.id('A2')), '23514', null, 'and never neither');

-- A real raid on a bot through begin_raid / finish_raid.
select is(bots_t.go('A') ->> 'ok', 'true', 'begin_raid on a bot');
create temp table before as select (select trophies from public.bots where id = 40) as bt, (select trophies from public.players where id = bots_t.id('A')) as at,
  (select plan from public.raids where id = bots_t.open_raid('A')) as plan, bots_t.open_raid('A') as raid,
  (select count(*) from public.events) as events;
create temp table f1 as select bots_t.finish('A', bots_t.all_of('A')) as res;
select is((select res ->> 'ok' from f1), 'true', 'finish_raid on a bot');
select ok((select (res ->> 'gold')::bigint <= bots_t.total(plan, 'gold') and (res ->> 'grain')::bigint <= bots_t.total(plan, 'grain') from f1, before),
          'loot never more than offered');
select is((select (res ->> 'defender_trophies')::int from f1), 0, 'the bot''s trophies don''t move (D2)');
select is((select trophies from public.bots where id = 40), (select bt from before), '(bots.trophies unchanged)');
select is((select trophies from public.players where id = bots_t.id('A')), (select at + (res ->> 'trophies')::int from before, f1), 'the attacker''s trophies move as usual');
select is((select array_agg(kind || '=' || n order by kind) from public.events e, before where e.raid_id = before.raid),
          (select array_agg(k || '=' || v order by k) from f1, lateral (values ('loot_gold', res ->> 'gold'), ('loot_grain', res ->> 'grain')) x(k, v) where v::int > 0),
          'events: only the attacker''s loot');
select is((select count(*)::int from public.events e, before where e.raid_id = before.raid and e.player_id <> bots_t.id('A')), 0, 'nobody else gets an event');
select is((select array[debt_gold, debt_grain] from public.bot_state where bot = 40), (select array[(res ->> 'gold')::bigint, (res ->> 'grain')::bigint] from f1),
          'the bot owes exactly what was taken');
select ok((select case when (res ->> 'shield_h')::int > 0 then s.shield_until between now() + make_interval(hours => (res ->> 'shield_h')::int) - interval '1 minute'
                                                               and now() + make_interval(hours => (res ->> 'shield_h')::int) + interval '1 minute'
                       else s.shield_until is null end from f1, public.bot_state s where s.bot = 40), 'shield after the raid, by destruction (1.7)');
select ok((select (res ->> 'percent')::int >= 30 from f1), '(the raid destroyed enough for a shield)');
select is(bots_t.find('A2') ->> 'reason', 'none', 'a shielded bot is not offered again');
update public.bot_state set shield_until = null where bot = 40;
select is(bots_t.find('A') ->> 'reason', 'none', '12 h same-pair rule: A can''t raid the same bot again');
select is(bots_t.find('A2') ->> 'ok', 'true', 'another attacker can (shield cleared by hand)');
drop table before, f1;

-- ===== Loot: never out of thin air =====
-- Raid bot 50 over and over (another fresh attacker each time is not needed:
-- score directly; finish_raid's judge is 010's). Every raid's offer is the
-- loot rules on (stock - debt); everything taken adds up to no more than the
-- bot's stock (stores + Mints/Farms); refill only at its Mints' rate, never past the seed.
select bots_t.reset();
select bots_t.only_bot(50);
create temp table drain (n int, offered_g bigint, offered_r bigint, debt_g bigint, debt_r bigint);
do $$ declare i int; r jsonb; begin
  for i in 1..12 loop
    delete from public.raids where attacker = bots_t.id('A') and bot = 50 and status = 'done';
    update public.bot_state set shield_until = null, as_of = now() where bot = 50;
    r := bots_t.find('A');
    perform bots_t.score('A', 3, 100, bots_t.total(r -> 'plan', 'gold')::int, bots_t.total(r -> 'plan', 'grain')::int);
    insert into drain select i, bots_t.total(r -> 'plan', 'gold'), bots_t.total(r -> 'plan', 'grain'), s.debt_gold, s.debt_grain
      from public.bot_state s where s.bot = 50;
  end loop;
end $$;
create temp table stock as select b.gold + (select coalesce(sum((e ->> 4)::bigint), 0) from jsonb_array_elements(b.plan) e) as g,
                                  b.grain + (select coalesce(sum((e ->> 5)::bigint), 0) from jsonb_array_elements(b.plan) e) as r
  from public.bots b where b.id = 50;
select ok((select bool_and(offered_g > 0) from drain where n = 1), 'the first raid offers loot');
select ok((select bool_and(d.offered_g <= p.offered_g and d.offered_r <= p.offered_r) from drain d join drain p on p.n = d.n - 1), 'each raid offers no more than the last (no refill between)');
select is((select array[debt_g, debt_r] from drain where n = 12), (select array[sum(offered_g), sum(offered_r)]::bigint[] from drain), 'the debt is everything taken');
select ok((select sum(offered_g) <= (select g from stock) and sum(offered_r) <= (select r from stock) from drain), '12 raids take no more than the bot''s stock');
-- Refill: exactly its Mints'/Farms' output per hour, capped at the seed.
update public.bot_state set as_of = now() - interval '2 hours' where bot = 50;
select is((select array[n.debt_gold, n.debt_grain] from public.bot_now(50) n),
          (select array[greatest(d.debt_g - 2 * b.refill_gold, 0), greatest(d.debt_r - 2 * b.refill_grain, 0)] from drain d, public.bots b where d.n = 12 and b.id = 50),
          'two hours later: debt down by two hours of its own Mints and Farms');
update public.bot_state set as_of = now() - interval '5000 hours' where bot = 50;
select is((select array[n.debt_gold, n.debt_grain] from public.bot_now(50) n), array[0, 0]::bigint[], 'refilled: never below zero debt');
select is((select array[bots_t.total(public.bot_raid_plan(50, 3), 'gold'), bots_t.total(public.bot_raid_plan(50, 3), 'grain')]),
          (select array[offered_g, offered_r] from drain where n = 1), 'refilled offer equals the first, never more');
drop table drain, stock;
-- A higher-Keep bot (Keep 8 vs a Keep 3 attacker, 200%) still can't pay out more than its stock.
select bots_t.reset();
select bots_t.only_bot(115);
create temp table drain8 (n int, g bigint, r bigint);
do $$ declare i int; r jsonb; begin
  for i in 1..15 loop
    delete from public.raids where attacker = bots_t.id('A') and bot = 115 and status = 'done';
    update public.bot_state set shield_until = null, as_of = now() where bot = 115;
    r := bots_t.find('A');
    perform bots_t.score('A', 3, 100, bots_t.total(r -> 'plan', 'gold')::int, bots_t.total(r -> 'plan', 'grain')::int);
    insert into drain8 values (i, bots_t.total(r -> 'plan', 'gold'), bots_t.total(r -> 'plan', 'grain'));
  end loop;
end $$;
select ok((select sum(g) <= (select b.gold + (select coalesce(sum((e ->> 4)::bigint), 0) from jsonb_array_elements(b.plan) e) from public.bots b where b.id = 115)
            and sum(r) <= (select b.grain + (select coalesce(sum((e ->> 5)::bigint), 0) from jsonb_array_elements(b.plan) e) from public.bots b where b.id = 115)
          from drain8), 'Keep 8 bot at 200%: 15 raids take no more than its stock');
drop table drain8;
-- The attacker's daily cap counts bot raids too.
select bots_t.reset();
insert into public.raids (attacker, bot, status, plan, offer_win, offer_lose, att_keep, def_keep, lease_until, ended_at, gold, grain)
  values (bots_t.id('A'), 99, 'done', '[]', 22, 7, 3, 3, now(), now() - interval '1 hour', 59000, 59500);
select bots_t.find('A'); select bots_t.go('A');
create temp table f8 as select bots_t.finish('A', bots_t.all_of('A')) as res;
select ok((select (res ->> 'gold')::int <= 1000 and (res ->> 'grain')::int <= 500 from f8), 'daily cap: 60,000 per resource per 24 h, bot raids included');
drop table f8;

-- ===== Leases on a bot raid =====
select bots_t.reset();
select bots_t.only_bot(30);
update public.players set trophies = 100 where id = bots_t.id('A');
select bots_t.find('A'); select bots_t.go('A');
update public.raids set lease_until = now() - interval '1 second' where id = bots_t.open_raid('A');
create temp table lr as select (select id from public.raids where attacker = bots_t.id('A') and bot = 30) as id,
  (select offer_lose from public.raids where attacker = bots_t.id('A') and bot = 30) as lose;
select public.settle_expired();
select is((select status || ':' || judged_by from public.raids where id = (select id from lr)), 'done:expired', 'an expired bot raid scores as a loss');
select is((select trophies from public.players where id = bots_t.id('A')), (select 100 - lose from lr), 'the attacker loses the offer');
select is((select array[debt_gold, debt_grain]::bigint[] from public.bot_state where bot = 30), array[0, 0]::bigint[], 'the bot owes nothing');
select is((select shield_until from public.bot_state where bot = 30), null, 'and gets no shield');
drop table lr;

-- ===== Race: two attackers, one bot =====
select bots_t.reset();
select bots_t.only_bot(60);
create temp table race as select bots_t.find('A') as a, bots_t.find('A2') as b;
select is((select ((a ->> 'ok')::boolean)::int + ((b ->> 'ok')::boolean)::int from race), 1, 'one bot, two attackers: one gets it');
drop table race;

-- ===== RLS: the bot tables are server-only =====
select bots_t.reset();
select matches(bots_t.call(bots_t.id('A'), 'select count(*) from public.bots'), 'permission denied', 'players can''t read bots');
select matches(bots_t.call(bots_t.id('A'), 'select count(*) from public.bot_state'), 'permission denied', 'or bot_state');
select matches(bots_t.call(bots_t.id('A'), 'select public.bot_raid_plan(1, 3)::text'), 'permission denied', 'or a bot''s plan outside a raid');
select matches(bots_t.call(bots_t.id('A'), 'select public.pvp_plan_from(1, ''[]'', ''[]'', ''[]'', 0, 0, 0, 0, 1)::text'), 'permission denied', 'or the loot rules');
select matches(bots_t.call(bots_t.id('A'), 'select (public.bot_now(1)).ups::text'), 'permission denied', 'or a bot''s state');
select matches(bots_t.call(bots_t.id('A'), 'update public.bot_state set shield_until = now() returning 1'), 'permission denied', 'players can''t shield a bot');
select ok(not has_table_privilege('anon', 'public.bots', 'select'), 'anon can''t read bots');
select ok(not has_function_privilege('anon', 'public.bot_plan_now(int)', 'execute'), 'anon can''t call bot functions');
select ok(not exists (select 1 from pg_policies where tablename in ('bots', 'bot_state')), 'no policies on the bot tables');
select ok((select bool_and(relrowsecurity) from pg_class where relnamespace = 'public'::regnamespace and relname in ('bots', 'bot_state')), 'RLS on');
select ok(has_function_privilege('authenticated', 'public.find_match(uuid[])', 'execute'), 'find_match still callable by players');
select ok(not has_function_privilege('anon', 'public.find_match(uuid[])', 'execute'), 'and still not by anon');
select ok(not has_function_privilege('authenticated', 'public.pvp_score(uuid, int, int, int, int, int[], int[], jsonb, text[], text)', 'execute'), 'pvp_score still internal');

-- ===== Cleanup =====
update public.pvp_settings set referee_required = true;
select bots_t.reset();
delete from public.raids where bot is not null and attacker is null;
delete from auth.users where id in (select bots_t.id(n) from unnest(bots_t.names()) n);
select is((select count(*)::int from public.players), 0, 'cleanup: no test players left');
select * from finish();
drop schema bots_t cascade;
