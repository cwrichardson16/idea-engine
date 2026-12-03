-- Anki link v3 (ANTICHEAT.md Design B + "v3: minutes + queue cleared").
-- Replaces the count-based pairings/day_totals/credit_day from 005 (dropped in 008).
-- Every table: RLS on. Only the `anki` edge function (service role) writes;
-- players may read their own day totals (anki_days / raw_daily).
-- Times are epoch milliseconds (bigint) on the server clock; days are the
-- player's Anki day (rollover hour, fixed UTC offset).

-- One-time pairing code shown in the game (10 minutes, single use).
create table public.anki_codes (
  player_id uuid primary key references public.players (id) on delete cascade,
  salt text not null,
  code_hash text not null,
  expires_ms bigint not null
);

-- The player's link: when they paired and their day boundary.
create table public.anki_links (
  player_id uuid primary key references public.players (id) on delete cascade,
  paired_ms bigint not null,
  pair_day int not null,
  utc_offset_min int not null check (utc_offset_min between -840 and 840),
  rollover_hour int not null check (rollover_hour between 0 and 23),
  offset_changed_ms bigint,
  baseline jsonb,                        -- {day: {reviews, seconds}}: analysis only, never credit
  info jsonb not null default '{}',      -- snapshot flags etc. for Conner
  version int not null default 0,        -- bumped by every commit (optimistic lock, batch order)
  streak int not null default 0,         -- last streak sent to the game
  created_at timestamptz not null default now()
);

-- Long-lived device keys (add-on). Key = "<id>.<secret>"; only sha256(salt || secret) is stored.
create table public.anki_devices (
  id uuid primary key default gen_random_uuid(),
  player_id uuid not null references public.players (id) on delete cascade,
  salt text not null,
  key_hash text not null,
  revoked boolean not null default false,
  last_batch_ms bigint not null default 0,  -- real clock, for the per-device rate limit
  created_at timestamptz not null default now()
);
create index anki_devices_player on public.anki_devices (player_id);

-- Cards the server knows (HMAC-hashed ids; never content).
create table public.anki_cards (
  player_id uuid not null references public.players (id) on delete cascade,
  card text not null check (card ~ '^[0-9a-f]{32}$'),
  origin text not null check (origin in ('snapshot', 'new_counted', 'new_uncounted', 'unknown')),
  snap_type smallint,
  snap_queue smallint,
  snap_ivl int,
  snap_due int,          -- absolute Anki day (odue for filtered-deck cards)
  first_day int,         -- Anki day of the card's first row (new-card ledger)
  primary key (player_id, card)
);

-- The review ledger: one row per Anki revlog row, idempotent on (player, revlog id).
create table public.anki_reviews (
  player_id uuid not null references public.players (id) on delete cascade,
  id bigint not null,                 -- revlog id (epoch ms of the answer)
  card text not null check (card ~ '^[0-9a-f]{32}$'),
  type smallint not null,
  ease smallint not null,
  time_ms int not null,
  ivl int not null,
  last_ivl int not null,
  factor int not null default 0,
  day int not null,                   -- the player's Anki day of `id`
  received_ms bigint not null,
  batch int not null,                 -- anki_links.version of the commit that stored it
  credited_ms int not null default 0, -- latest recompute (day totals are authoritative)
  reason text,
  primary key (player_id, id)
);
create index anki_reviews_player_day on public.anki_reviews (player_id, day);

-- Due lists sent by the add-on, per Anki day (only ever added to).
create table public.anki_due (
  player_id uuid not null references public.players (id) on delete cascade,
  day int not null,
  card text not null check (card ~ '^[0-9a-f]{32}$'),
  held boolean not null default false,  -- in a filtered deck with rescheduling off
  primary key (player_id, day, card)
);

-- Per-day totals (recomputed on every batch; paid_* only ever grow).
create table public.anki_days (
  player_id uuid not null references public.players (id) on delete cascade,
  day int not null,
  raw_reviews int not null default 0,      -- types 0/1/2, >= 1.5 s, credited or not
  raw_ms bigint not null default 0,        -- sum of min(time, 30 s) over the raw rows
  credited_reviews int not null default 0,
  earned_ms bigint not null default 0,     -- after ledger rules, the day cap and the 24 h window
  released_ms bigint not null default 0,   -- earned minus what waits in the backfill queue
  prior_ms bigint not null default 0,      -- credit from an earlier pairing (re-pair keeps it)
  credited_ms bigint not null default 0,   -- what pays: released, halved when flagged
  ramp_min numeric not null default 60,
  flags text[] not null default '{}',      -- pattern flags (each halves the day; they don't stack)
  info text[] not null default '{}',       -- notes for Conner (no effect on credit)
  due_count int not null default 0,
  remaining int not null default 0,
  cleared boolean not null default false,
  frozen boolean not null default false,
  streak int not null default 0,
  paid_knowledge int not null default 0,
  paid_chests int not null default 0,      -- bits 0-3: 10/30/60/90 min tiers, bit 4: queue cleared
  paid_power int not null default 0,
  updated_at timestamptz not null default now(),
  primary key (player_id, day)
);

-- Backfill budget used per arrival day (rows for days older than yesterday).
create table public.anki_budget (
  player_id uuid not null references public.players (id) on delete cascade,
  arrival_day int not null,
  used_ms bigint not null default 0,
  primary key (player_id, arrival_day)
);

-- Day-7 streak chests, keyed by the day the run reached it (never paid twice).
create table public.anki_week_chests (
  player_id uuid not null references public.players (id) on delete cascade,
  day int not null,
  primary key (player_id, day)
);

-- Every batch posted (rate limits, audit).
create table public.anki_batches (
  id bigint generated always as identity primary key,
  player_id uuid not null references public.players (id) on delete cascade,
  device_id uuid references public.anki_devices (id) on delete set null,
  received_ms bigint not null,
  rows int not null default 0,
  accepted int not null default 0,
  duplicates int not null default 0,
  refused int not null default 0,
  info jsonb not null default '{}',
  at timestamptz not null default now()
);
create index anki_batches_player on public.anki_batches (player_id);
create index anki_batches_device on public.anki_batches (device_id);

-- Server-only settings (e.g. the test-mode secret, set only on the test project).
create table public.anki_config (
  key text primary key,
  value text not null
);

alter table public.anki_codes enable row level security;
alter table public.anki_links enable row level security;
alter table public.anki_devices enable row level security;
alter table public.anki_cards enable row level security;
alter table public.anki_reviews enable row level security;
alter table public.anki_due enable row level security;
alter table public.anki_days enable row level security;
alter table public.anki_budget enable row level security;
alter table public.anki_week_chests enable row level security;
alter table public.anki_batches enable row level security;
alter table public.anki_config enable row level security;

create policy "own anki days" on public.anki_days for select to authenticated using (player_id = (select auth.uid()));

-- ROADMAP step 4 measurement shape, read through the player's own RLS.
create view public.raw_daily with (security_invoker = true) as
  select player_id, day, raw_reviews, (raw_ms / 1000)::int as raw_seconds,
         credited_reviews, (credited_ms / 1000)::int as credited_seconds, due_count, cleared
  from public.anki_days;

-- Everything the engine needs for one player, in one round trip.
create function public.anki_load(p_player uuid)
returns jsonb
language sql
stable
security definer
set search_path = ''
as $$
  select jsonb_build_object(
    'link', (select to_jsonb(l) from public.anki_links l where l.player_id = p_player),
    'cards', coalesce((select jsonb_agg(jsonb_build_array(c.card, c.origin, c.snap_type, c.snap_queue, c.snap_ivl, c.snap_due, c.first_day))
                       from public.anki_cards c where c.player_id = p_player), '[]'::jsonb),
    'reviews', coalesce((select jsonb_agg(jsonb_build_array(r.id, r.card, r.type, r.ease, r.time_ms, r.ivl, r.last_ivl, r.factor, r.day, r.received_ms, r.batch, r.credited_ms, r.reason) order by r.id)
                         from public.anki_reviews r where r.player_id = p_player), '[]'::jsonb),
    'due', coalesce((select jsonb_agg(jsonb_build_array(d.day, d.card, d.held))
                     from public.anki_due d where d.player_id = p_player), '[]'::jsonb),
    'days', coalesce((select jsonb_agg(to_jsonb(d) - 'player_id' - 'updated_at')
                      from public.anki_days d where d.player_id = p_player), '[]'::jsonb),
    'budget', coalesce((select jsonb_object_agg(b.arrival_day::text, b.used_ms)
                        from public.anki_budget b where b.player_id = p_player), '{}'::jsonb),
    'weeks', coalesce((select jsonb_agg(w.day) from public.anki_week_chests w where w.player_id = p_player), '[]'::jsonb)
  );
$$;

-- Writes one recompute atomically; refuses if another commit landed first.
create function public.anki_commit(p_player uuid, p_version int, p jsonb)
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

-- Pairing: one-time code already checked by the function. A new pairing revokes
-- every older device key and resets the card ledger (the ramp restarts, the
-- days already credited keep their credit as prior_ms so nothing pays twice).
create function public.anki_pair(p_player uuid, p_salt text, p_key_hash text, p_now bigint, p_day int,
                                 p_offset int, p_rollover int, p_baseline jsonb, p_cards jsonb, p_info jsonb)
returns uuid
language plpgsql
security definer
set search_path = ''
as $$
declare
  dev uuid;
begin
  delete from public.anki_codes where player_id = p_player;
  update public.anki_devices set revoked = true where player_id = p_player;
  insert into public.anki_devices (player_id, salt, key_hash) values (p_player, p_salt, p_key_hash) returning id into dev;
  update public.anki_days set prior_ms = greatest(earned_ms, prior_ms), released_ms = greatest(released_ms, earned_ms)
    where player_id = p_player;
  delete from public.anki_reviews where player_id = p_player;
  delete from public.anki_cards where player_id = p_player;
  delete from public.anki_due where player_id = p_player;
  insert into public.anki_links (player_id, paired_ms, pair_day, utc_offset_min, rollover_hour, baseline, info)
    values (p_player, p_now, p_day, p_offset, p_rollover, p_baseline, coalesce(p_info, '{}'))
    on conflict (player_id) do update set paired_ms = excluded.paired_ms, pair_day = excluded.pair_day,
      utc_offset_min = excluded.utc_offset_min, rollover_hour = excluded.rollover_hour, offset_changed_ms = null,
      baseline = coalesce(excluded.baseline, public.anki_links.baseline), info = excluded.info,
      version = public.anki_links.version + 1;
  insert into public.anki_cards (player_id, card, origin, snap_type, snap_queue, snap_ivl, snap_due)
    select p_player, x ->> 0, 'snapshot', (x ->> 1)::smallint, (x ->> 2)::smallint, (x ->> 3)::int, (x ->> 4)::int
    from jsonb_array_elements(coalesce(p_cards, '[]')) x
    on conflict (player_id, card) do nothing;
  return dev;
end;
$$;

-- Extra snapshot chunks, accepted only before the first review batch.
create function public.anki_snapshot_more(p_player uuid, p_cards jsonb)
returns int
language plpgsql
security definer
set search_path = ''
as $$
declare
  n int;
begin
  if exists (select 1 from public.anki_reviews where player_id = p_player) then
    return -1;
  end if;
  insert into public.anki_cards (player_id, card, origin, snap_type, snap_queue, snap_ivl, snap_due)
    select p_player, x ->> 0, 'snapshot', (x ->> 1)::smallint, (x ->> 2)::smallint, (x ->> 3)::int, (x ->> 4)::int
    from jsonb_array_elements(coalesce(p_cards, '[]')) x
    on conflict (player_id, card) do nothing;
  get diagnostics n = row_count;
  return n;
end;
$$;

revoke all on function public.anki_load(uuid) from public, anon, authenticated;
revoke all on function public.anki_commit(uuid, int, jsonb) from public, anon, authenticated;
revoke all on function public.anki_pair(uuid, text, text, bigint, int, int, int, jsonb, jsonb, jsonb) from public, anon, authenticated;
revoke all on function public.anki_snapshot_more(uuid, jsonb) from public, anon, authenticated;
grant execute on function public.anki_load(uuid) to service_role;
grant execute on function public.anki_commit(uuid, int, jsonb) to service_role;
grant execute on function public.anki_pair(uuid, text, text, bigint, int, int, int, jsonb, jsonb, jsonb) to service_role;
grant execute on function public.anki_snapshot_more(uuid, jsonb) to service_role;
