-- Rolls 025_bot_layouts.sql back: every bot's plan, walls and traps return to the copy saved in
-- public.bots_layout_backup_20261210 (013's seed), then the backup table goes. Run as one
-- transaction; it refuses unless the backup holds all 120 bots.

do $$
begin
  if (select count(*) from public.bots_layout_backup_20261210) <> 120
     or exists (select 1 from public.bots b full join public.bots_layout_backup_20261210 k using (id) where b.id is null or k.id is null) then
    raise exception '025 rollback: the backup does not hold one row per bot; nothing changed';
  end if;
end;
$$;

update public.bots b set plan = k.plan, walls = k.walls, traps = k.traps
  from public.bots_layout_backup_20261210 k where k.id = b.id;

drop table public.bots_layout_backup_20261210;
