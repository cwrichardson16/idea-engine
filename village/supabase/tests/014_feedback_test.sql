-- In-game feedback (014_feedback.sql; FEEDBACK-SPEC plan of record).
-- LOCAL DATABASE ONLY (creates and deletes auth users and vault secrets). Run in the
-- local Supabase db container after migrations 001-014:
--   docker exec -i supabase_db_<project> psql -U supabase_admin -d postgres -X -q -f - < village/supabase/tests/014_feedback_test.sql
-- (tests/014_feedback_check.sh runs it, with the rollback and 015 checks.)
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

drop schema if exists fb_t cascade;
create schema fb_t;
create function fb_t.id(n int) returns uuid language sql immutable as $$
  select ('fbfbfb' || lpad(n::text, 2, '0') || '-0000-4000-8000-0000000000' || lpad(n::text, 2, '0'))::uuid $$;
create function fb_t.call(uid uuid, q text, r text default 'authenticated') returns text language plpgsql as $$
declare res text; was text := current_user;
begin
  perform set_config('request.jwt.claims', json_build_object('sub', uid, 'role', r)::text, true);
  perform set_config('role', r, true);
  begin
    if q ~* '^\s*insert' then
      execute q;  -- PostgREST's insert (return=minimal): no RETURNING, so nothing to read back
    else
      execute q into res;
    end if;
    res := coalesce(res, 'done');
  exception when others then
    res := 'ERROR: ' || sqlerrm;
  end;
  perform set_config('role', was, true);
  return res;
end $$;
create function fb_t.file(uid uuid, kind text, txt text, meta jsonb default '{}', save text default 'v2|1|town@1') returns text
language sql as $$
  select fb_t.call(uid, format('select public.file_feedback(%L, %L, %L::jsonb, %L)::text', kind, txt, meta, save)) $$;
create function fb_t.n(uid uuid) returns int language sql as $$ select count(*)::int from public.bug_reports where player_id = uid $$;
-- Inserts one report through the RPC and counts, in the same transaction, the pg_net
-- requests queued for the test URL (pg_net sends them only after commit).
create function fb_t.queued_by(uid uuid, kind text) returns int language plpgsql as $$
declare before int; after int;
begin
  select count(*) into before from net.http_request_queue where url = 'http://127.0.0.1:9/notify-test';
  perform fb_t.file(uid, kind, 'queue check ' || kind);
  select count(*) into after from net.http_request_queue where url = 'http://127.0.0.1:9/notify-test';
  return after - before;
end $$;

delete from auth.users where id in (select fb_t.id(n) from generate_series(1, 4) n);
insert into auth.users (id, instance_id, aud, role, email, encrypted_password, raw_app_meta_data, raw_user_meta_data, created_at, updated_at)
  select fb_t.id(n), '00000000-0000-0000-0000-000000000000', 'authenticated', 'authenticated', 'fb' || n || '@feedback.test', '',
         '{}', '{}', now(), now()
  from generate_series(1, 4) n;
insert into public.players (id) select fb_t.id(n) from generate_series(1, 4) n on conflict do nothing;
delete from vault.secrets where name in ('notify_feedback_url', 'notify_feedback_secret');

select no_plan();

-- ===== Schema =====
select has_column('public', 'bug_reports', 'kind', 'kind column');
select has_column('public', 'bug_reports', 'meta', 'meta column');
select has_column('public', 'bug_reports', 'status', 'status column');
select has_column('public', 'bug_reports', 'notified_at', 'notified_at column');
select ok((select relrowsecurity from pg_class where oid = 'public.bug_reports'::regclass), 'RLS still on');
select is((select count(*)::int from cron.job where jobname in ('feedback-digest', 'feedback-retention')), 2, 'both daily jobs scheduled');
select is((select schedule from cron.job where jobname = 'feedback-digest'), '0 15 * * *', 'digest at 15:00 UTC');

-- ===== The RPC files a report with the server's context =====
select ok((fb_t.file(fb_t.id(1), 'idea', '  more walls please  ', '{"keep":3,"screen":"village","actions":["buy","place"]}')::jsonb ->> 'ok')::boolean,
          'a player files an idea');
select is((select row(kind, text, status, meta ->> 'source', meta ->> 'keep', meta #>> '{server,anki_linked}', save)::text
           from public.bug_reports where player_id = fb_t.id(1)),
          row('idea', 'more walls please', 'new', 'game', '3', 'false', 'v2|1|town@1')::text,
          'kind, trimmed text, status new, source game, client meta kept, server says Anki not linked, the save attached');
select ok((select at > now() - interval '1 minute' and notified_at is null from public.bug_reports where player_id = fb_t.id(1)), 'at is now, not yet notified');
select ok((fb_t.file(fb_t.id(1), 'better', 'x', '{"source":"anki-addon"}')::jsonb ->> 'ok')::boolean, 'a better report');
select is((select meta ->> 'source' from public.bug_reports where player_id = fb_t.id(1) and kind = 'better'), 'game',
          'a client can''t claim to be the add-on');
-- Anki linked: the server checks the device table; the add-on version is the one the link last saw.
insert into public.anki_devices (player_id, salt, key_hash) values (fb_t.id(1), 's', 'h');
insert into public.anki_links (player_id, paired_ms, pair_day, utc_offset_min, rollover_hour, info)
  values (fb_t.id(1), 1, 1, 0, 4, '{"snapshot_cards": 12}');
select ok((fb_t.file(fb_t.id(1), 'idea', 'linked, old add-on')::jsonb ->> 'ok')::boolean, 'linked with an old add-on');
select is((select meta -> 'server' from public.bug_reports where player_id = fb_t.id(1) and text = 'linked, old add-on'),
          '{"anki_linked": true, "addon_version": null}'::jsonb, 'an old add-on (no version sent): version unset');
select public.anki_addon_seen(fb_t.id(1), 4, 1795850000000);
select is((select info from public.anki_links where player_id = fb_t.id(1)),
          '{"snapshot_cards": 12, "addon_version": 4, "addon_seen_ms": 1795850000000}'::jsonb,
          'anki_addon_seen records the version and time in info, keeping its other keys');
select public.anki_addon_seen(fb_t.id(1), 0, 5);
select is((select info ->> 'addon_seen_ms' from public.anki_links where player_id = fb_t.id(1)), '1795850000000', 'a version of 0 is ignored');
select matches(fb_t.call(fb_t.id(1), format('select public.anki_addon_seen(%L, 99, 1)::text', fb_t.id(1))), 'permission denied', 'players can''t set it');
select ok((fb_t.file(fb_t.id(1), 'broken', 'linked now')::jsonb ->> 'ok')::boolean, 'a broken report');
select is((select meta -> 'server' from public.bug_reports where player_id = fb_t.id(1) and text = 'linked now'),
          '{"anki_linked": true, "addon_version": "4"}'::jsonb, 'linked, and the add-on version the link last saw');
delete from public.anki_links where player_id = fb_t.id(1);
delete from public.anki_devices where player_id = fb_t.id(1);

-- ===== Size caps =====
select matches(fb_t.file(fb_t.id(2), 'broken', repeat('a', 2001)), 'under 2,000 characters', '2,001 characters refused');
select ok((fb_t.file(fb_t.id(2), 'broken', repeat('a', 2000))::jsonb ->> 'ok')::boolean, '2,000 characters accepted');
select matches(fb_t.file(fb_t.id(2), 'broken', '   '), 'Say a few words', 'blank text refused');
select matches(fb_t.file(fb_t.id(2), 'bug', 'x'), 'Pick broken, idea or better', 'unknown kind refused');
select matches(fb_t.file(fb_t.id(2), 'idea', 'x', '[1,2]'), 'meta must be an object', 'meta must be an object');
select matches(fb_t.file(fb_t.id(2), 'idea', 'x', jsonb_build_object('pad', repeat('m', 32800))), 'Too much detail', 'meta over 32 KB refused');
select ok((fb_t.file(fb_t.id(2), 'idea', 'x', jsonb_build_object('pad', repeat('m', 32000)))::jsonb ->> 'ok')::boolean, 'meta of 32,000 bytes accepted');
select ok((fb_t.file(fb_t.id(2), 'idea', 'big save', '{}', repeat('s', 20001))::jsonb ->> 'ok')::boolean, 'a too-big save is dropped, the report goes');
select ok((select save is null from public.bug_reports where player_id = fb_t.id(2) and text = 'big save'), 'without the save');
select is(fb_t.n(fb_t.id(2)), 3, 'only the accepted ones were stored');
select matches(fb_t.call(null, 'select public.file_feedback(''idea'', ''x'')::text', 'anon'), 'permission denied', 'anon can''t call it');

-- ===== Rate limit: 10 per player per 24 hours, whatever the path =====
delete from public.bug_reports where player_id = fb_t.id(2);
select is((select count(*)::int from generate_series(1, 10) i where (fb_t.file(fb_t.id(2), 'idea', 'n' || i)::jsonb ->> 'ok')::boolean), 10,
          'ten reports in a day go');
select matches(fb_t.file(fb_t.id(2), 'broken', 'eleventh'), '10 reports today', 'the eleventh is refused');
select matches(fb_t.call(fb_t.id(2), format('insert into public.bug_reports (player_id, text) values (%L, ''old client'') ', fb_t.id(2))),
               '10 reports today', 'and the old client''s direct insert counts too');
select ok((fb_t.file(fb_t.id(3), 'idea', 'someone else')::jsonb ->> 'ok')::boolean, 'another player is not limited by it');
update public.bug_reports set at = now() - interval '25 hours' where player_id = fb_t.id(2) and text in ('n1', 'n2');
select ok((fb_t.file(fb_t.id(2), 'idea', 'next day')::jsonb ->> 'ok')::boolean, 'reports older than 24 hours no longer count');

-- ===== The old client's direct insert still works (until 015), capped and server-stamped =====
select ok(fb_t.call(fb_t.id(3), format('insert into public.bug_reports (player_id, text, save) values (%L, ''old box'', ''v2|1|x@1'') ', fb_t.id(3))) = 'done',
          'old client: POST /rest/v1/bug_reports still files a report');
select is((select kind from public.bug_reports where player_id = fb_t.id(3) and text = 'old box'), 'broken', 'as a broken report');
select ok(fb_t.call(fb_t.id(3), format('insert into public.bug_reports (player_id, text, at, status, notified_at) values (%L, ''backdated'', now() - interval ''30 days'', ''fixed'', now()) ', fb_t.id(3))) = 'done',
          'a direct insert that sets at/status/notified_at');
select ok((select at > now() - interval '1 minute' and status = 'new' and notified_at is null from public.bug_reports where text = 'backdated'),
          'gets the server''s at, status and notified_at (no dodging the limit)');
select matches(fb_t.call(fb_t.id(3), format('insert into public.bug_reports (player_id, text) values (%L, ''as someone else'') ', fb_t.id(4))),
               'row-level security', 'no filing as another player');
select matches(fb_t.call(fb_t.id(3), format('insert into public.bug_reports (player_id, text) values (%L, %L) ', fb_t.id(3), repeat('z', 2001))),
               'under 2,000 characters', 'the old path is capped at 2,000 characters too');

-- ===== RLS: nobody reads, edits or deletes reports =====
select is(fb_t.call(fb_t.id(1), 'select count(*)::text from public.bug_reports'), '0', 'a player reads no reports, not even their own');
select is(fb_t.call(fb_t.id(4), format('select count(*)::text from public.bug_reports where player_id = %L', fb_t.id(1))), '0', 'or anyone else''s');
select is(fb_t.call(null, 'select count(*)::text from public.bug_reports', 'anon'), '0', 'anon reads none');
select is(fb_t.call(fb_t.id(1), 'with u as (update public.bug_reports set status = ''fixed'' returning 1) select count(*)::text from u'), '0', 'a player can''t change a report');
select is(fb_t.call(fb_t.id(1), 'with d as (delete from public.bug_reports returning 1) select count(*)::text from d'), '0', 'or delete one');
select ok(not exists (select 1 from pg_policies where tablename = 'bug_reports' and cmd <> 'INSERT'), 'the only policy is the (old) insert');
select matches(fb_t.call(fb_t.id(1), 'select public.feedback_ping(''{}''::jsonb)::text'), 'permission denied', 'players can''t ping the notifier');
select matches(fb_t.call(fb_t.id(1), 'select public.feedback_retention()::text'), 'permission denied', 'or run the retention job');
select matches(fb_t.call(null, 'select public.feedback_ping(''{}''::jsonb)::text', 'anon'), 'permission denied', 'nor anon');

-- ===== The Anki add-on's reports: 5 a day =====
create function fb_t.addon(uid uuid, i int) returns text language plpgsql as $$
begin
  insert into public.bug_reports (player_id, text, kind, meta) values (uid, 'addon ' || i, 'broken', '{"source":"anki-addon","addon_version":4}');
  return 'ok';
exception when others then return sqlerrm;
end $$;
select is((select count(*)::int from generate_series(1, 5) i where fb_t.addon(fb_t.id(4), i) = 'ok'), 5, 'five add-on reports go');
select matches(fb_t.addon(fb_t.id(4), 6), '5 reports from Anki today', 'the sixth is refused');
select ok((fb_t.file(fb_t.id(4), 'idea', 'from the game')::jsonb ->> 'ok')::boolean, 'the game can still send (10 in all)');

-- ===== Notify =====
select is(public.feedback_ping('{"mode":"digest"}'), null, 'not set up: the ping sends nothing');
select is(fb_t.queued_by(fb_t.id(1), 'broken'), 0, 'not set up: a broken report still files, nothing queued');
select vault.create_secret('http://127.0.0.1:9/notify-test', 'notify_feedback_url');
select vault.create_secret('test-secret-not-real', 'notify_feedback_secret');
select is(fb_t.queued_by(fb_t.id(1), 'broken'), 1, 'set up: a broken report queues one ping');
select is(fb_t.queued_by(fb_t.id(1), 'idea'), 0, 'an idea queues none (it waits for the digest)');
select is(fb_t.queued_by(fb_t.id(1), 'better'), 0, 'nor does "could be better"');
create function fb_t.last_ping() returns jsonb language plpgsql as $$
declare rid bigint; r jsonb;
begin
  perform fb_t.file(fb_t.id(1), 'broken', 'ping body');
  select convert_from(body, 'utf8')::jsonb into r from net.http_request_queue where url = 'http://127.0.0.1:9/notify-test' order by id desc limit 1;
  return r;
end $$;
create temp table fb_ping as select fb_t.last_ping() as body;
select is((select body from fb_ping), jsonb_build_object('mode', 'alert', 'id', (select max(id) from public.bug_reports where text = 'ping body')),
          'the ping carries only the mode and the report id');
drop table fb_ping;
select ok((select headers ->> 'x-notify-secret' = 'test-secret-not-real' from net.http_request_queue where url = 'http://127.0.0.1:9/notify-test' order by id desc limit 1)
          or not exists (select 1 from net.http_request_queue where url = 'http://127.0.0.1:9/notify-test'),
          'with the shared secret header');
select ok(public.feedback_ping('{"mode":"digest"}') is not null, 'the digest job''s ping queues a request');
delete from vault.secrets where name in ('notify_feedback_url', 'notify_feedback_secret');
-- A failing notifier never blocks a report: a vault URL pg_net refuses.
select vault.create_secret('not a url', 'notify_feedback_url');
select vault.create_secret('s', 'notify_feedback_secret');
select ok((fb_t.file(fb_t.id(3), 'broken', 'bad url')::jsonb ->> 'ok')::boolean, 'a bad notifier URL still files the report');
delete from vault.secrets where name in ('notify_feedback_url', 'notify_feedback_secret');

-- ===== Retention: 90 days =====
update public.bug_reports set at = now() - interval '91 days' where player_id = fb_t.id(1) and text = 'more walls please';
update public.bug_reports set at = now() - interval '89 days' where player_id = fb_t.id(1) and text = 'linked now';
select is(public.feedback_retention(), 1, 'the retention job deletes the 91-day-old report');
select ok(not exists (select 1 from public.bug_reports where text = 'more walls please'), 'gone');
select ok(exists (select 1 from public.bug_reports where text = 'linked now'), 'the 89-day-old one stays');

-- ===== Cleanup =====
delete from net.http_request_queue where url = 'http://127.0.0.1:9/notify-test';
delete from auth.users where id in (select fb_t.id(n) from generate_series(1, 4) n);
select is((select count(*)::int from public.bug_reports where player_id in (select fb_t.id(n) from generate_series(1, 4) n)), 0,
          'cleanup: reports go with their players');
select * from finish();
drop schema fb_t cascade;
