-- Rollback of 010_pvp.sql (NOT a migration: never put this in migrations/).
-- Puts the schema back exactly as 009 left it: get_state and put_save as in
-- 009_visits_playtest.sql, anki_commit as in 007_anki_ledger.sql, then drops
-- everything 010 added. Saves, events, visits and Anki data are kept; raid
-- events (loot_*/lost_*/trap) stay as plain rows that old clients ignore,
-- their raid_id column goes. One transaction: all or nothing.
-- Checked locally by tests/010_pvp_rollback_check.sh (schema dump after
-- rollback == schema dump before 010).
begin;

-- 1. The old RPCs, so old clients keep working.
drop function public.get_state(int);
create function public.get_state(p_tz int default null)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := auth.uid();
begin
  if me is null then
    raise exception 'not signed in';
  end if;
  insert into public.players (id) values (me) on conflict (id) do nothing;
  perform public.log_visit(me, p_tz);
  return jsonb_build_object(
    'save', (select jsonb_build_object('version', s.version, 'text', s.text, 'contract', s.contract)
             from public.saves s where s.player_id = me),
    'events', coalesce((select jsonb_agg(jsonb_build_object('id', e.id, 'kind', e.kind, 'n', e.n, 'day', e.day) order by e.id)
                        from public.events e where e.player_id = me and not e.applied), '[]'::jsonb)
  );
end;
$$;

drop function public.put_save(text, int, int, bigint[], int, jsonb);
create function public.put_save(p_text text, p_contract int, p_base int, p_event_ids bigint[] default '{}', p_tz int default null)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := auth.uid();
  cur int;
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
  return jsonb_build_object('ok', true, 'version', cur + 1);
end;
$$;

revoke all on function public.get_state(int) from public, anon;
revoke all on function public.put_save(text, int, int, bigint[], int) from public, anon;
grant execute on function public.get_state(int) to authenticated;
grant execute on function public.put_save(text, int, int, bigint[], int) to authenticated;

-- 2. anki_commit without the event lock (007).
create or replace function public.anki_commit(p_player uuid, p_version int, p jsonb)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  cur int;
  ev jsonb;
begin
  select version into cur from public.anki_links where player_id = p_player for update;
  if cur is null or cur <> p_version then
    return jsonb_build_object('ok', false, 'conflict', true);
  end if;
  update public.anki_links set version = cur + 1,
    streak = coalesce((p ->> 'streak')::int, streak),
    utc_offset_min = coalesce((p ->> 'utc_offset_min')::int, utc_offset_min),
    offset_changed_ms = coalesce((p ->> 'offset_changed_ms')::bigint, offset_changed_ms)
    where player_id = p_player;

  insert into public.anki_cards (player_id, card, origin, first_day)
    select p_player, x ->> 0, x ->> 1, (x ->> 2)::int from jsonb_array_elements(coalesce(p -> 'cards', '[]')) x
    on conflict (player_id, card) do nothing;

  insert into public.anki_reviews (player_id, id, card, type, ease, time_ms, ivl, last_ivl, factor, day, received_ms, batch, credited_ms, reason)
    select p_player, (x ->> 0)::bigint, x ->> 1, (x ->> 2)::smallint, (x ->> 3)::smallint, (x ->> 4)::int, (x ->> 5)::int,
           (x ->> 6)::int, (x ->> 7)::int, (x ->> 8)::int, (x ->> 9)::bigint, cur + 1, (x ->> 10)::int, x ->> 11
    from jsonb_array_elements(coalesce(p -> 'reviews', '[]')) x
    on conflict (player_id, id) do nothing;

  update public.anki_reviews r set credited_ms = (x ->> 1)::int, reason = x ->> 2
    from jsonb_array_elements(coalesce(p -> 'status', '[]')) x
    where r.player_id = p_player and r.id = (x ->> 0)::bigint;

  insert into public.anki_due (player_id, day, card, held)
    select p_player, (x ->> 0)::int, x ->> 1, (x ->> 2)::boolean from jsonb_array_elements(coalesce(p -> 'due', '[]')) x
    on conflict (player_id, day, card) do nothing;

  insert into public.anki_days (player_id, day, raw_reviews, raw_ms, credited_reviews, earned_ms, released_ms, prior_ms,
      credited_ms, ramp_min, flags, info, due_count, remaining, cleared, frozen, streak, paid_knowledge, paid_chests, paid_power, updated_at)
    select p_player, (x ->> 'day')::int, (x ->> 'raw_reviews')::int, (x ->> 'raw_ms')::bigint, (x ->> 'credited_reviews')::int,
      (x ->> 'earned_ms')::bigint, (x ->> 'released_ms')::bigint, (x ->> 'prior_ms')::bigint, (x ->> 'credited_ms')::bigint,
      (x ->> 'ramp_min')::numeric,
      array(select jsonb_array_elements_text(x -> 'flags')), array(select jsonb_array_elements_text(x -> 'info')),
      (x ->> 'due_count')::int, (x ->> 'remaining')::int, (x ->> 'cleared')::boolean, (x ->> 'frozen')::boolean,
      (x ->> 'streak')::int, (x ->> 'paid_knowledge')::int, (x ->> 'paid_chests')::int, (x ->> 'paid_power')::int, now()
    from jsonb_array_elements(coalesce(p -> 'days', '[]')) x
    on conflict (player_id, day) do update set
      raw_reviews = excluded.raw_reviews, raw_ms = excluded.raw_ms, credited_reviews = excluded.credited_reviews,
      earned_ms = excluded.earned_ms, released_ms = greatest(public.anki_days.released_ms, excluded.released_ms),
      prior_ms = excluded.prior_ms, credited_ms = excluded.credited_ms, ramp_min = excluded.ramp_min,
      flags = excluded.flags, info = excluded.info, due_count = excluded.due_count, remaining = excluded.remaining,
      cleared = excluded.cleared, frozen = excluded.frozen, streak = excluded.streak,
      paid_knowledge = greatest(public.anki_days.paid_knowledge, excluded.paid_knowledge),
      paid_chests = public.anki_days.paid_chests | excluded.paid_chests,
      paid_power = greatest(public.anki_days.paid_power, excluded.paid_power),
      updated_at = now();

  if p ? 'budget' then
    insert into public.anki_budget (player_id, arrival_day, used_ms)
      values (p_player, (p -> 'budget' ->> 0)::int, (p -> 'budget' ->> 1)::bigint)
      on conflict (player_id, arrival_day) do update set used_ms = excluded.used_ms;
  end if;

  insert into public.anki_week_chests (player_id, day)
    select p_player, x::text::int from jsonb_array_elements(coalesce(p -> 'weeks', '[]')) x
    on conflict do nothing;

  for ev in select * from jsonb_array_elements(coalesce(p -> 'events', '[]')) loop
    insert into public.events (player_id, kind, n, source, day)
      values (p_player, ev ->> 0, (ev ->> 1)::int, 'anki', (ev ->> 2)::int);
  end loop;

  insert into public.anki_batches (player_id, device_id, received_ms, rows, accepted, duplicates, refused, info)
    values (p_player, nullif(p ->> 'device', '')::uuid, coalesce((p ->> 'received_ms')::bigint, 0),
            coalesce((p ->> 'rows')::int, 0), coalesce((p ->> 'accepted')::int, 0), coalesce((p ->> 'duplicates')::int, 0),
            coalesce((p ->> 'refused')::int, 0), coalesce(p -> 'batch_info', '{}'));
  return jsonb_build_object('ok', true, 'version', cur + 1);
end;
$$;

-- 3. 010's functions.
drop function public.find_match(uuid[]);
drop function public.begin_raid(uuid);
drop function public.finish_raid(uuid, jsonb);
drop function public.settle_expired();
drop function public.pvp_judge(uuid, jsonb);
drop function public.pvp_score(uuid, int, int, int, int, int[], int[], jsonb, text[], text);
drop function public.pvp_att_levels(uuid, int);
drop function public.pvp_raid_plan(uuid, int);
drop function public.pvp_check_snapshot(jsonb);
drop function public.pvp_shield_hours(int);
drop function public.pvp_star_gain(int, int);
drop function public.pvp_offer(int, int);
drop function public.pvp_keep_mult(int);
drop function public.pvp_round_cap(numeric);
drop function public.pvp_lock(uuid);
drop function public.lock_player_events(uuid);

-- 4. 010's columns and tables.
drop index public.events_raid;
alter table public.events drop column raid_id;
drop table public.raids;
drop table public.bases;
drop table public.troop_stats;
drop table public.spell_stats;
drop table public.building_hp;
drop table public.pvp_kinds;
drop table public.pvp_kind_limits;
drop table public.pvp_keep_army;
drop table public.pvp_keeps;
alter table public.players
  drop column trophies,
  drop column last_seen,
  drop column keep,
  drop column pvp_on;

commit;
