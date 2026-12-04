-- Rollback of 016_backups.sql (NOT a migration: never put this in migrations/).
-- Stops both jobs and drops the backup schema WITH every snapshot in it. Export
-- first if any snapshot matters (BACKUPS.md). Player tables are not touched.
-- One transaction: all or nothing. Checked locally by tests/016_backups_check.sh.
begin;
do $$ begin
  if exists (select 1 from cron.job where jobname = 'backup-daily') then
    perform cron.unschedule('backup-daily');
  end if;
  if exists (select 1 from cron.job where jobname = 'backup-health') then
    perform cron.unschedule('backup-health');
  end if;
end $$;
drop schema if exists backup cascade;
commit;
