-- Rolls 020_erase_me.sql back to 019: the erase function goes, raids.attacker is
-- NOT NULL again and every raid has exactly one of defender or bot again. Finished raids
-- an erased player left behind (attacker null, or neither defender nor bot) can't satisfy
-- those, so they are deleted first; the defender's events from them stay
-- (events.raid_id is set null by its foreign key). A build with the Erase button then
-- says erasing isn't open yet (the server answers 404).
drop function if exists public.erase_me(text);
delete from public.raids where attacker is null or (defender is null and bot is null);
alter table public.raids alter column attacker set not null;
alter table public.raids drop constraint raids_defender_or_bot;
alter table public.raids add constraint raids_defender_or_bot check ((defender is null) <> (bot is null));
