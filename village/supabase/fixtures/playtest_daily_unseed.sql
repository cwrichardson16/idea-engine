-- Removes playtest_daily_seed.sql's fake players (every row cascades from auth.users).
delete from auth.users where id::text like '5eed0000-%';
