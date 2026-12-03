-- Rollback of 012_cards_lore_xp.sql (LORE-LAUNCH.md). LOCAL check: tests/mini_lore_launch_sb.sh (the public
-- schema dumps exactly as before 012). One transaction. Puts back anki_commit as 010 left it (with its
-- lock_player_events) and anki_pair_v2 as 011 left it, both copied here verbatim, then drops the four card
-- columns. What it loses: the per-day card counts (cards, prior_cards, paid_cards, paid_card_chests). XP,
-- Lore and card chests already paid stay in events and saves. ONLY before any xp/card_chest event exists:
-- re-applying 012 after this brings paid_cards back as 0 and pays every past day again (LORE-LAUNCH.md).
-- With the columns gone, an `anki` function
-- from this release pays no card rewards (functions/anki/cards_gate.ts), so it may stay deployed.
begin;

-- Roll-forward only once anything was paid: refuse (nothing changes) when a card payout exists.
do $$ begin
  if exists (select 1 from public.events where kind in ('xp', 'card_chest')) then
    raise exception 'refusing the 012 rollback: card rewards were already paid (xp/card_chest events); 012 is roll-forward only (LORE-LAUNCH.md step 1)';
  end if;
end $$;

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

  perform public.lock_player_events(p_player);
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

create or replace function public.anki_pair_v2(p_player uuid, p_salt text, p_key_hash text, p_now bigint, p_day int,
                                    p_offset int, p_rollover int, p_baseline jsonb, p_cards jsonb, p_info jsonb,
                                    p_coll text, p_day_start bigint)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  dev uuid;
  first_link boolean;
  count_from bigint := p_now;
begin
  if p_coll is not null then
    -- Two accounts pairing the same collection at once: one at a time.
    perform pg_advisory_xact_lock(hashtext('anki_coll:' || p_coll));
  end if;
  first_link := not exists (select 1 from public.anki_links where player_id = p_player);
  if first_link and p_coll is not null and p_day_start is not null and p_day_start <= p_now
     and p_now - p_day_start < 86400000
     and not exists (select 1 from public.anki_colls where coll = p_coll and player_id <> p_player) then
    -- At most 12 h before pairing, whatever offset the add-on reported (the function also caps it).
    count_from := greatest(p_day_start, p_now - 43200000);
  end if;
  if p_coll is not null then
    insert into public.anki_colls (coll, player_id, first_ms) values (p_coll, p_player, p_now)
      on conflict (coll, player_id) do nothing;
  end if;

  delete from public.anki_codes where player_id = p_player;
  update public.anki_devices set revoked = true where player_id = p_player;
  insert into public.anki_devices (player_id, salt, key_hash) values (p_player, p_salt, p_key_hash) returning id into dev;
  update public.anki_days set prior_ms = greatest(earned_ms, prior_ms), released_ms = greatest(released_ms, earned_ms)
    where player_id = p_player;
  delete from public.anki_reviews where player_id = p_player;
  delete from public.anki_cards where player_id = p_player;
  delete from public.anki_due where player_id = p_player;
  insert into public.anki_links (player_id, paired_ms, pair_day, utc_offset_min, rollover_hour, baseline, info, coll, count_from_ms)
    values (p_player, p_now, p_day, p_offset, p_rollover, p_baseline, coalesce(p_info, '{}'), p_coll, count_from)
    on conflict (player_id) do update set paired_ms = excluded.paired_ms, pair_day = excluded.pair_day,
      utc_offset_min = excluded.utc_offset_min, rollover_hour = excluded.rollover_hour, offset_changed_ms = null,
      baseline = coalesce(excluded.baseline, public.anki_links.baseline), info = excluded.info,
      coll = coalesce(excluded.coll, public.anki_links.coll), count_from_ms = excluded.count_from_ms,
      version = public.anki_links.version + 1;
  insert into public.anki_cards (player_id, card, origin, snap_type, snap_queue, snap_ivl, snap_due)
    select p_player, x ->> 0, 'snapshot', (x ->> 1)::smallint, (x ->> 2)::smallint, (x ->> 3)::int, (x ->> 4)::int
    from jsonb_array_elements(coalesce(p_cards, '[]')) x
    on conflict (player_id, card) do nothing;
  return jsonb_build_object('device', dev, 'count_from_ms', count_from);
end;
$$;

revoke all on function public.anki_commit(uuid, int, jsonb) from public, anon, authenticated;
grant execute on function public.anki_commit(uuid, int, jsonb) to service_role;
revoke all on function public.anki_pair_v2(uuid, text, text, bigint, int, int, int, jsonb, jsonb, jsonb, text, bigint)
  from public, anon, authenticated;
grant execute on function public.anki_pair_v2(uuid, text, text, bigint, int, int, int, jsonb, jsonb, jsonb, text, bigint)
  to service_role;

alter table public.anki_days drop column if exists prior_cards;
alter table public.anki_days drop column if exists cards;
alter table public.anki_days drop column if exists paid_cards;
alter table public.anki_days drop column if exists paid_card_chests;

commit;
