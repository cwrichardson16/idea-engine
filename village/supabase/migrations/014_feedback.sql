-- In-game feedback, phase 1 (FEEDBACK-SPEC.md, "AFTER PRESSURE TEST — plan of record").
-- Extends bug_reports (001/004) instead of a new table:
--  * kind ('broken' | 'idea' | 'better'; old rows and old clients are 'broken'),
--    meta jsonb (auto-context, at most 32 KB), status, notified_at.
--  * file_feedback(kind, text, meta, save): the new client's one way in. SECURITY
--    DEFINER; 2,000 characters of text, the save as before (004: 20,000).
--  * A guard trigger on EVERY insert (the RPC, the old client's direct insert, the
--    anki function's add-on report): 10 reports per player per rolling 24 hours,
--    5 of them at most from the Anki add-on; 2,000 characters; the server sets
--    `at`, `status` and `notified_at` (a client can't backdate past the limit).
--  * Old live clients still POST /rest/v1/bug_reports (the "file a bug" policy).
--    That policy STAYS in this migration so they keep working (now capped by the
--    guard); deferred/015_feedback_rpc_only.sql drops it, but DO NOT APPLY 015
--    until no pre-feedback client can be open (forced reload by version): an old
--    client loops on sign-in after a 401/403 (FEEDBACK-LAUNCH.md step 6).
--  * Notify: a 'broken' report pings the notify-feedback edge function at once
--    (pg_net); a daily pg_cron job asks it for the digest of everything not yet
--    sent (ideas, "could be better", and any alert that failed). The function's
--    URL and shared secret live in Supabase Vault (notify_feedback_url,
--    notify_feedback_secret); missing either, nothing is sent and inserts still
--    work. A failed ping never blocks an insert.
--  * Retention: a daily pg_cron job deletes reports older than 90 days.
--  * anki_addon_seen: the anki function records the add-on's version and when it
--    was last seen in anki_links.info (addon_version, addon_seen_ms); file_feedback
--    reports it. Unset means the add-on is v3 or older (they send no version).
-- Rollback: rollback/014_feedback_down.sql. Needs 001 + 004 (and 007 for the
-- Anki link check in file_feedback).

create extension if not exists pg_net with schema extensions;
create extension if not exists pg_cron;

------------------------------------------------------------------------------
-- 1. Columns
alter table public.bug_reports
  add column kind text not null default 'broken' constraint bug_reports_kind check (kind in ('broken', 'idea', 'better')),
  add column meta jsonb not null default '{}'::jsonb
    constraint bug_reports_meta check (jsonb_typeof(meta) = 'object' and octet_length(meta::text) <= 32768),
  add column status text not null default 'new' constraint bug_reports_status check (status in ('new', 'seen', 'fixed', 'wontfix')),
  add column notified_at timestamptz;
create index bug_reports_player_at on public.bug_reports (player_id, at);
create index bug_reports_unsent on public.bug_reports (at) where notified_at is null;

------------------------------------------------------------------------------
-- 2. The guard: every insert, whoever makes it.
create function public.bug_reports_guard()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
  n_all int;
  n_addon int;
begin
  new.at := now();
  new.status := 'new';
  new.notified_at := null;
  if new.meta is null then
    new.meta := '{}'::jsonb;
  end if;
  if length(new.text) > 2000 then
    raise exception 'Keep it under 2,000 characters' using errcode = 'P0001';
  end if;
  -- One report at a time per player, so two at once can't both slip under the limit.
  perform pg_advisory_xact_lock(hashtextextended('bug_reports:' || new.player_id::text, 0));
  select count(*), count(*) filter (where meta ->> 'source' = 'anki-addon')
    into n_all, n_addon
    from public.bug_reports
    where player_id = new.player_id and at > now() - interval '24 hours';
  if new.meta ->> 'source' = 'anki-addon' and n_addon >= 5 then
    raise exception 'That''s 5 reports from Anki today. Thank you! Send more tomorrow.' using errcode = 'P0001';
  end if;
  if n_all >= 10 then
    raise exception 'That''s 10 reports today. Thank you! Send more tomorrow.' using errcode = 'P0001';
  end if;
  return new;
end $$;
revoke all on function public.bug_reports_guard() from public, anon, authenticated;
create trigger bug_reports_guard before insert on public.bug_reports
  for each row execute function public.bug_reports_guard();

------------------------------------------------------------------------------
-- 3. The ping to notify-feedback (pg_net posts after the transaction commits;
-- a rolled-back insert sends nothing). Returns the pg_net request id, or null.
create function public.feedback_ping(p_body jsonb)
returns bigint
language plpgsql
security definer
set search_path = ''
as $$
declare
  u text;
  s text;
  rid bigint;
begin
  select decrypted_secret into u from vault.decrypted_secrets where name = 'notify_feedback_url';
  select decrypted_secret into s from vault.decrypted_secrets where name = 'notify_feedback_secret';
  if coalesce(u, '') = '' or coalesce(s, '') = '' then
    raise notice 'feedback notify is not set up (vault notify_feedback_url / notify_feedback_secret)';
    return null;
  end if;
  select net.http_post(
    url := u,
    body := p_body,
    headers := jsonb_build_object('content-type', 'application/json', 'x-notify-secret', s),
    timeout_milliseconds := 10000
  ) into rid;
  return rid;
exception when others then
  raise warning 'feedback notify failed: %', sqlerrm;
  return null;
end $$;
revoke all on function public.feedback_ping(jsonb) from public, anon, authenticated;

create function public.bug_reports_notify()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform public.feedback_ping(jsonb_build_object('mode', 'alert', 'id', new.id));
  return null;
end $$;
revoke all on function public.bug_reports_notify() from public, anon, authenticated;
create trigger bug_reports_notify after insert on public.bug_reports
  for each row when (new.kind = 'broken') execute function public.bug_reports_notify();

------------------------------------------------------------------------------
-- 4. file_feedback: the new client's call.
create function public.file_feedback(p_kind text, p_text text, p_meta jsonb default '{}'::jsonb, p_save text default null)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := auth.uid();
  t text := btrim(coalesce(p_text, ''));
  m jsonb := coalesce(p_meta, '{}'::jsonb);
  linked boolean;
  addon text;
  rid bigint;
begin
  if me is null then
    raise exception 'sign in first' using errcode = '42501';
  end if;
  if p_kind is null or p_kind not in ('broken', 'idea', 'better') then
    raise exception 'Pick broken, idea or better' using errcode = 'P0001';
  end if;
  if t = '' then
    raise exception 'Say a few words first' using errcode = 'P0001';
  end if;
  if length(t) > 2000 then
    raise exception 'Keep it under 2,000 characters' using errcode = 'P0001';
  end if;
  if jsonb_typeof(m) <> 'object' then
    raise exception 'meta must be an object' using errcode = 'P0001';
  end if;
  if p_save is not null and length(p_save) > 20000 then
    p_save := null;  -- 004's cap: a huge save is dropped, the report still goes
  end if;
  -- What the server knows: is Anki linked, and the add-on version it last synced with
  -- (anki_links.info, section 6; null: never seen, i.e. v3 or older, or not linked).
  select exists (select 1 from public.anki_devices d where d.player_id = me and not d.revoked) into linked;
  select l.info ->> 'addon_version' into addon from public.anki_links l where l.player_id = me;
  m := m || jsonb_build_object('source', 'game', 'server', jsonb_build_object('anki_linked', linked, 'addon_version', addon));
  if octet_length(m::text) > 32768 then
    raise exception 'Too much detail attached' using errcode = 'P0001';
  end if;
  insert into public.bug_reports (player_id, text, save, kind, meta)
    values (me, t, nullif(p_save, ''), p_kind, m)
    returning id into rid;
  return jsonb_build_object('ok', true, 'id', rid);
end $$;
revoke all on function public.file_feedback(text, text, jsonb, text) from public, anon;
grant execute on function public.file_feedback(text, text, jsonb, text) to authenticated;

------------------------------------------------------------------------------
-- 5. Retention (90 days) and the daily jobs.
create function public.feedback_retention()
returns int
language sql
security definer
set search_path = ''
as $$
  with gone as (delete from public.bug_reports where at < now() - interval '90 days' returning 1)
  select count(*)::int from gone
$$;
revoke all on function public.feedback_retention() from public, anon, authenticated;

-- 15:00 UTC = 8 am in Utah (MST); retention at 09:30 UTC.
select cron.schedule('feedback-digest', '0 15 * * *', $$select public.feedback_ping('{"mode":"digest"}'::jsonb)$$);
select cron.schedule('feedback-retention', '30 9 * * *', $$select public.feedback_retention()$$);

------------------------------------------------------------------------------
-- 6. Which add-on version a player runs: the anki function records it on every
-- add-on call that carries one (v4+), in anki_links.info (no new column). Old
-- add-ons send none, so an unset addon_version means v3 or older.
create function public.anki_addon_seen(p_player uuid, p_version int, p_ms bigint)
returns void
language sql
security definer
set search_path = ''
as $$
  update public.anki_links
    set info = coalesce(info, '{}'::jsonb) || jsonb_build_object('addon_version', p_version, 'addon_seen_ms', p_ms)
    where player_id = p_player and p_version between 1 and 100000
$$;
revoke all on function public.anki_addon_seen(uuid, int, bigint) from public, anon, authenticated;
