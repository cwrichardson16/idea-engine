-- The count-based Anki link from 005 (replaced by 007's review ledger). Both tables were empty.
drop function if exists public.credit_day(uuid, int, int, int);
drop table if exists public.day_totals;
drop table if exists public.pairings;
