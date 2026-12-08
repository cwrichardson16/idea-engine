-- Rolls 022_defense_log.sql back to 021: the log and Revenge functions and the
-- once-per-raid index go. Nothing else changed in 022 (raids' def_seen marks set by
-- defense_log stay; get_state's badge simply counts fewer unseen defenses).
drop function if exists public.revenge(uuid);
drop function if exists public.defense_log();
drop function if exists public.revenge_state(public.raids, uuid);
drop index if exists public.raids_one_revenge;
