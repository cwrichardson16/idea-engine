-- Study limits and easy Anki linking (owner decision 2026-12-02 18:30, ROADMAP "study limits and Anki linking").
-- Additive only: new columns with defaults, three new tables, one new function. The old anki_pair stays
-- (the function deployed before this migration keeps calling it); the new `anki` function calls anki_pair_v2.
-- Apply this BEFORE deploying the new `anki` function.

-- Pro: 180 counted minutes a day instead of 90. Nothing sets it yet (no purchases); free is the default.
alter table public.anki_links add column if not exists pro boolean not null default false;
-- The add-on's collection hash at the last pairing (info) and where counting starts: the start of the
-- link day on a player's first link, else the pairing time (null on links made before this migration = paired_ms).
alter table public.anki_links add column if not exists coll text;
alter table public.anki_links add column if not exists count_from_ms bigint;

-- Every (collection, player) pair ever linked; never deleted on re-pair. A collection that any other
-- player ever linked never gets the link-day window again (no double claim of the same day).
create table if not exists public.anki_colls (
  coll text not null check (coll ~ '^[0-9a-f]{64}$'),
  player_id uuid not null references public.players (id) on delete cascade,
  first_ms bigint not null,
  primary key (coll, player_id)
);
alter table public.anki_colls enable row level security;

-- The server also refuses link-day rows another player's ledger already holds: the same revlog row, matched on
-- its id (ms) AND its answer time, ease, type and interval, so two players who merely answered in the same
-- millisecond never block each other. This index serves that lookup by id.
create index if not exists anki_reviews_id on public.anki_reviews (id);

-- Every link-day row (revlog id from before pairing) a player was credited for, with the collection hash
-- it came from and the row's fingerprint. Never deleted on re-pair (unlike anki_reviews), so a re-pair can't
-- free those rows for a second account; the check ignores the hash, so a different (edited) hash doesn't help.
-- Unique per player: one row per (player, revlog id). Other players may hold the same id (a coincidence).
create table if not exists public.anki_claims (
  player_id uuid not null references public.players (id) on delete cascade,
  id bigint not null,                  -- the revlog id (ms)
  coll text not null check (coll = '' or coll ~ '^[0-9a-f]{64}$'),
  type smallint not null,
  ease smallint not null,
  time_ms int not null,
  ivl int not null,
  claimed_ms bigint not null,
  primary key (player_id, id)
);
create index if not exists anki_claims_id on public.anki_claims (id);
alter table public.anki_claims enable row level security;

-- QR linking: a one-time token shown in Anki (5 minutes), claimed by the phone's signed-in game,
-- then collected once by the add-on's poll secret. Only hashes are stored.
create table if not exists public.anki_qr (
  id uuid primary key default gen_random_uuid(),
  token_hash text not null unique,
  poll_hash text not null unique,
  who text not null,                   -- rate-limit address of the add-on that asked
  created_ms bigint not null,
  expires_ms bigint not null,
  player_id uuid references public.players (id) on delete cascade,  -- set once, by the claiming game
  claimed_ms bigint
);
create index if not exists anki_qr_who on public.anki_qr (who, created_ms);
create index if not exists anki_qr_expires on public.anki_qr (expires_ms);
alter table public.anki_qr enable row level security;

-- Pairing v2: as anki_pair (007), plus the link-day window. count_from_ms = p_day_start only when this
-- player has never linked before AND no other player ever linked this collection; else p_now.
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

revoke all on function public.anki_pair_v2(uuid, text, text, bigint, int, int, int, jsonb, jsonb, jsonb, text, bigint)
  from public, anon, authenticated;
grant execute on function public.anki_pair_v2(uuid, text, text, bigint, int, int, int, jsonb, jsonb, jsonb, text, bigint)
  to service_role;
