-- 015: file_feedback becomes the ONLY way in (FEEDBACK-SPEC plan of record: "drop direct insert").
-- DO NOT APPLY until no pre-feedback client can be open (forced reload by version).
-- The game has no forced reload yet, so that mechanism must ship first (FEEDBACK-LAUNCH.md step 6).
-- Why: after this the old client's direct insert gets 401/403, and the old cloud.rs (2d0eb17,
-- lines 186-191 and 415-423) treats that as a sign-in failure: it re-signs in, re-sends the same
-- report, gets 401/403 again, forever. Each pass resets it to Step::SignIn, so it never reaches the
-- save upload: that player's village stops saving to the cloud. Not "plays on": a stuck client.
-- Until then 014's bug_reports_guard trigger already caps the old path (2,000 characters, 10 a day,
-- server-stamped time and status), so leaving it open is safe.
-- When applying, move this file into migrations/ as 015_feedback_rpc_only.sql.
-- Rollback: rollback/015_feedback_rpc_only_down.sql.
drop policy if exists "file a bug" on public.bug_reports;
revoke insert, update, delete on public.bug_reports from anon, authenticated;
