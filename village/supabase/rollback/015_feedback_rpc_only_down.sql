-- Rollback of 015_feedback_rpc_only.sql: the old client's direct insert again (as 001 made it).
-- The 014 guard still caps it (10 a day, 2,000 characters).
begin;
grant insert, update, delete on public.bug_reports to anon, authenticated;
drop policy if exists "file a bug" on public.bug_reports;
create policy "file a bug" on public.bug_reports for insert to authenticated with check (player_id = (select auth.uid()));
commit;
