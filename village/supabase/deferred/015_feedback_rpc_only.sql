-- 015: file_feedback becomes the ONLY way in (FEEDBACK-SPEC plan of record: "drop direct insert").
-- NOT in migrations/ yet on purpose: apply it only after the new client (the lightbulb) is live
-- and old tabs have reloaded (FEEDBACK-LAUNCH.md step 5). An old client after this gets 401/403
-- on "Report a bug" and keeps the report waiting (it treats that as a sign-in problem); it still
-- plays normally. When applying, move this file into migrations/ as 015_feedback_rpc_only.sql.
-- Rollback: rollback/015_feedback_rpc_only_down.sql.
drop policy if exists "file a bug" on public.bug_reports;
revoke insert, update, delete on public.bug_reports from anon, authenticated;
