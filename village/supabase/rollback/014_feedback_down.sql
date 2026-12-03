-- Rollback of 014_feedback.sql (NOT a migration: never put this in migrations/).
-- Puts bug_reports back as 001 + 004 left it: the jobs, triggers and functions go,
-- and so do the new columns, WITH THEIR DATA (kind, meta, status, notified_at).
-- Reports, their text and saves stay. Export first if the metadata matters
-- (FEEDBACK-LAUNCH.md, Rollback). If 015 was applied, this puts the old
-- "file a bug" insert policy back too. pg_net and pg_cron stay installed.
-- One transaction: all or nothing. Checked locally by tests/014_feedback_check.sh.
begin;

do $$ begin
  if exists (select 1 from cron.job where jobname = 'feedback-digest') then
    perform cron.unschedule('feedback-digest');
  end if;
  if exists (select 1 from cron.job where jobname = 'feedback-retention') then
    perform cron.unschedule('feedback-retention');
  end if;
end $$;

drop trigger if exists bug_reports_notify on public.bug_reports;
drop trigger if exists bug_reports_guard on public.bug_reports;
drop function if exists public.anki_addon_seen(uuid, int, bigint);
drop function if exists public.file_feedback(text, text, jsonb, text);
drop function if exists public.feedback_retention();
drop function if exists public.bug_reports_notify();
drop function if exists public.feedback_ping(jsonb);
drop function if exists public.bug_reports_guard();
drop index if exists public.bug_reports_unsent;
drop index if exists public.bug_reports_player_at;
alter table public.bug_reports
  drop column if exists notified_at,
  drop column if exists status,
  drop column if exists meta,
  drop column if exists kind;

-- 015 removed the old client's direct insert: put it back exactly as 001 made it.
grant insert, update, delete on public.bug_reports to anon, authenticated;
drop policy if exists "file a bug" on public.bug_reports;
create policy "file a bug" on public.bug_reports for insert to authenticated with check (player_id = (select auth.uid()));

commit;
