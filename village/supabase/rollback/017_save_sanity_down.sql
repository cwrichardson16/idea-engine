-- Rollback of 017_save_sanity.sql (NOT a migration: never put this in migrations/).
-- put_save goes back to 010's (no checks, no flags, no history); the jobs stop; the
-- save_flags and save_history tables are dropped WITH their rows (copy out any set-aside
-- save you still need first: BACKUPS.md "Save checks"). Player saves are not touched.
-- One transaction: all or nothing. Checked locally by tests/017_save_sanity_check.sh.
begin;
do $$ begin
  if exists (select 1 from cron.job where jobname = 'save-flags-digest') then
    perform cron.unschedule('save-flags-digest');
  end if;
  if exists (select 1 from cron.job where jobname = 'save-flags-retention') then
    perform cron.unschedule('save-flags-retention');
  end if;
end $$;
create or replace function public.put_save(p_text text, p_contract int, p_base int, p_event_ids bigint[] default '{}', p_tz int default null,
                                p_snapshot jsonb default null)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := auth.uid();
  cur int;
  bad text;
  base_state text := null;
begin
  if me is null then
    raise exception 'not signed in';
  end if;
  -- A village moved by a restore code: sign-ins from before the move can't save.
  if exists (select 1 from public.players p where p.id = me and p.moved_at is not null
             and to_timestamp((auth.jwt() ->> 'iat')::double precision) < date_trunc('second', p.moved_at)) then
    raise exception 'village moved to another device' using errcode = '42501';
  end if;
  insert into public.players (id) values (me) on conflict (id) do nothing;
  perform public.log_visit(me, p_tz);
  select version into cur from public.saves where player_id = me for update;
  if cur is null then
    if p_base <> 0 then
      return jsonb_build_object('ok', false, 'conflict', true, 'version', 0);
    end if;
    insert into public.saves (player_id, contract, text, version) values (me, p_contract, p_text, 1);
    cur := 0;
  elsif cur <> p_base then
    return (select jsonb_build_object('ok', false, 'conflict', true, 'version', s.version, 'text', s.text)
            from public.saves s where s.player_id = me);
  else
    update public.saves set text = p_text, contract = p_contract, version = cur + 1, updated_at = now()
      where player_id = me;
  end if;
  update public.events set applied = true where player_id = me and id = any (p_event_ids);
  update public.players set last_seen = now() where id = me;
  if p_snapshot is not null then
    bad := public.pvp_check_snapshot(p_snapshot);
    if bad is null then
      insert into public.bases (player_id, save_version, keep, plan, walls, traps, levels, gold, grain, updated_at)
        values (me, cur + 1, (p_snapshot ->> 'keep')::int, p_snapshot -> 'plan', coalesce(p_snapshot -> 'walls', '[]'),
                coalesce(p_snapshot -> 'traps', '[]'), coalesce(p_snapshot -> 'levels', '{}'),
                (p_snapshot ->> 'gold')::bigint, (p_snapshot ->> 'grain')::bigint, now())
        on conflict (player_id) do update set save_version = excluded.save_version, keep = excluded.keep, plan = excluded.plan,
          walls = excluded.walls, traps = excluded.traps, levels = excluded.levels, gold = excluded.gold,
          grain = excluded.grain, updated_at = now();
      update public.players set keep = (p_snapshot ->> 'keep')::int where id = me;
      base_state := 'ok';
    else
      delete from public.bases where player_id = me;
      base_state := 'refused: ' || bad;
    end if;
  end if;
  return jsonb_build_object('ok', true, 'version', cur + 1) || coalesce(jsonb_build_object('base', base_state), '{}');
end;
$$;
revoke all on function public.put_save(text, int, int, bigint[], int, jsonb) from public, anon;
grant execute on function public.put_save(text, int, int, bigint[], int, jsonb) to authenticated;
drop function public.save_history_restore(uuid, bigint);
drop function public.save_flag(uuid, text, boolean, jsonb, int);
drop function public.save_flags_of(jsonb);
drop function public.save_parse(text);
drop function public.save_contract_max();
drop table public.save_history;
drop table public.save_flags;
drop table public.save_hero_caps;
drop table public.save_keeps;
drop table public.save_limits;
drop table public.save_kinds;
commit;
