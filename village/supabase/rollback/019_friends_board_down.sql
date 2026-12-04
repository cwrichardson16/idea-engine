-- Rolls 019_friends_board.sql back to 018: the friends functions and tables go, with every
-- friend code, link and try in them (nothing else reads them; saves are untouched).
-- A build with the board then says friends aren't open yet.
drop function if exists public.friends_board();
drop function if exists public.friend_remove(uuid);
drop function if exists public.friend_add(text);
drop function if exists public.friend_accept(uuid);
drop function if exists public.friend_week_minutes(uuid);
drop function if exists public.friend_today(uuid);
drop function if exists public.friend_lock_pair(uuid, uuid);
drop function if exists public.friend_code_of(uuid);
drop function if exists public.friend_limits();
drop table if exists public.friend_tries;
drop table if exists public.friends;
drop table if exists public.friend_codes;
