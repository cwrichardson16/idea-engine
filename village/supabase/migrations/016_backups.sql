-- Daily backups of player data (BACKUPS.md is the runbook). The free plan has no
-- Supabase backups and no point-in-time recovery, so the database keeps its own:
--  * backup.snapshots: one row per snapshot (daily, manual, pre-restore).
--  * backup.rows: every row of the player tables at that moment, as jsonb
--    (players, saves, bases, events, anki_links, anki_days). One INSERT ... SELECT,
--    so all six tables come from one consistent moment. jsonb keeps old snapshots
--    readable after a column is added or dropped.
--  * pg_cron 'backup-daily' (10:00 UTC) takes one and deletes snapshots older than
--    14 days; 'backup-health' (16:00 UTC) fails (cron.job_run_details) when the
--    newest daily snapshot is 26 hours old or more. backup.health() says the same.
--  * backup.restore_player(id) / backup.restore_all(): put a snapshot back. Each
--    first takes a 'pre-restore' snapshot, so a restore can itself be undone.
--  * Nobody but the database owner can see any of it: the schema is not exposed
--    by the API, and anon/authenticated/service_role have no usage on it.
-- Size: about 0.8 MB per snapshot today (1,392 players, 177 saves: 0.63 MB of jsonb plus
-- row and index overhead), ~12 MB for the 15 kept; it grows with the player count.
-- Rollback: rollback/016_backups_down.sql (drops the schema WITH the backups).
-- Checked locally by tests/016_backups_check.sh. Needs 001, 007, 010 (and pg_cron, 014).

create extension if not exists pg_cron;

create schema backup;
revoke all on schema backup from public, anon, authenticated, service_role;

create table backup.snapshots (
  id bigint generated always as identity primary key,
  kind text not null default 'daily' check (kind in ('daily', 'manual', 'pre-restore')),
  taken_at timestamptz not null default now(),
  counts jsonb not null default '{}'::jsonb,
  bytes bigint not null default 0
);
create index snapshots_taken on backup.snapshots (kind, taken_at desc);

create table backup.rows (
  snap_id bigint not null references backup.snapshots (id) on delete cascade,
  tbl text not null,
  player_id uuid not null,
  row jsonb not null
);
create index rows_lookup on backup.rows (snap_id, tbl, player_id);

alter table backup.snapshots enable row level security;
alter table backup.rows enable row level security;
revoke all on all tables in schema backup from public, anon, authenticated, service_role;
revoke all on all sequences in schema backup from public, anon, authenticated, service_role;

------------------------------------------------------------------------------
-- Take a snapshot. Returns its id.
create function backup.take(p_kind text default 'manual')
returns bigint
language plpgsql
set search_path = ''
as $$
declare
  sid bigint;
begin
  perform pg_advisory_xact_lock(hashtextextended('backup.take', 0));
  insert into backup.snapshots (kind) values (p_kind) returning id into sid;
  -- One statement: every table is read at the same moment.
  insert into backup.rows (snap_id, tbl, player_id, row)
    select sid, 'players', x.id, to_jsonb(x) from public.players x
    union all select sid, 'saves', x.player_id, to_jsonb(x) from public.saves x
    union all select sid, 'bases', x.player_id, to_jsonb(x) from public.bases x
    union all select sid, 'events', x.player_id, to_jsonb(x) from public.events x
    union all select sid, 'anki_links', x.player_id, to_jsonb(x) from public.anki_links x
    union all select sid, 'anki_days', x.player_id, to_jsonb(x) from public.anki_days x;
  update backup.snapshots s
    set counts = (select jsonb_object_agg(t.tbl, (select count(*) from backup.rows r where r.snap_id = sid and r.tbl = t.tbl))
                  from unnest(array['players', 'saves', 'bases', 'events', 'anki_links', 'anki_days']) as t(tbl)),
        bytes = coalesce((select sum(pg_column_size(r.row)) from backup.rows r where r.snap_id = sid), 0)
    where s.id = sid;
  return sid;
end $$;

-- The daily job: a snapshot, then everything older than 14 days goes.
create function backup.daily()
returns jsonb
language plpgsql
set search_path = ''
as $$
declare
  sid bigint;
  gone int;
begin
  sid := backup.take('daily');
  with d as (delete from backup.snapshots where taken_at < now() - interval '14 days' returning 1)
  select count(*) into gone from d;
  return jsonb_build_object('snapshot', sid, 'deleted', gone);
end $$;

------------------------------------------------------------------------------
-- Health: ok when the newest daily snapshot is under 26 hours old.
create function backup.health()
returns jsonb
language sql
stable
set search_path = ''
as $$
  select jsonb_build_object(
    'ok', coalesce(max(taken_at) filter (where kind = 'daily') > now() - interval '26 hours', false),
    'latest_daily', max(taken_at) filter (where kind = 'daily'),
    'age_hours', round((extract(epoch from now() - max(taken_at) filter (where kind = 'daily')) / 3600)::numeric, 1),
    'snapshots', count(*),
    'bytes_on_disk', pg_total_relation_size('backup.rows') + pg_total_relation_size('backup.snapshots'))
  from backup.snapshots
$$;

create function backup.check()
returns jsonb
language plpgsql
set search_path = ''
as $$
declare
  h jsonb := backup.health();
begin
  if not (h ->> 'ok')::boolean then
    raise exception 'backup is stale: %', h;
  end if;
  return h;
end $$;

------------------------------------------------------------------------------
-- Restore. The newest daily/manual snapshot unless one is named.
create function backup.pick(p_snap bigint)
returns bigint
language plpgsql
stable
set search_path = ''
as $$
declare
  sid bigint;
begin
  if p_snap is not null then
    select id into sid from backup.snapshots where id = p_snap;
  else
    select id into sid from backup.snapshots where kind in ('daily', 'manual') order by taken_at desc, id desc limit 1;
  end if;
  if sid is null then
    raise exception 'no such backup (%)', coalesce(p_snap::text, 'none taken yet');
  end if;
  return sid;
end $$;

-- Insert a snapshot row into a public table, naming only the columns the snapshot has,
-- so a column added since (even NOT NULL DEFAULT) takes its default.
create function backup.put_row(p_table text, p_row jsonb)
returns void
language plpgsql
set search_path = ''
as $$
declare
  cols text;
begin
  select string_agg(format('%I', a.attname), ', ' order by a.attnum) into cols
    from pg_attribute a
    where a.attrelid = format('public.%I', p_table)::regclass and a.attnum > 0 and not a.attisdropped
      and a.attgenerated = '' and p_row ? a.attname;
  execute format('insert into public.%1$I (%2$s) select %2$s from jsonb_populate_record(null::public.%1$I, $1)', p_table, cols)
    using p_row;
end $$;

-- One player back to a snapshot:
--  * save: the snapshot's text and contract, version = max(live, snapshot) + 1, so an
--    open game gets a conflict and loads the restored save (logic/src/cloud.rs);
--  * base (PvP copy of the save): the snapshot's;
--  * players: display_name, level, trophies, keep, pvp_on from the snapshot;
--  * events (the reward ledger): each event the snapshot has gets the snapshot's applied
--    flag back, matched by id, because the restored save holds exactly those; an event
--    made after the snapshot is not in that save, so it is set pending and the game
--    grants it once. No reward is lost or granted twice (an undo puts the flags back too);
--  * anki link: put back only if it is gone now, or when p_links is true.
-- Nothing is ever deleted: a save or base the snapshot doesn't have is left as is.
create function backup.restore_player(p_player uuid, p_snap bigint default null,
                                      p_links boolean default false, p_pre boolean default true)
returns jsonb
language plpgsql
set search_path = ''
as $$
declare
  sid bigint := backup.pick(p_snap);
  pre bigint;
  r jsonb;
  s public.saves;
  cur int;
  n_ev int := 0;
  n_re int := 0;
  n_new int := 0;
  did text[] := '{}';
begin
  if not exists (select 1 from backup.rows where snap_id = sid and tbl = 'players' and player_id = p_player) then
    raise exception 'player % is not in backup %', p_player, sid;
  end if;
  perform 1 from public.players where id = p_player for update;
  if not found then
    raise exception 'player % no longer exists (account deleted); nothing restored', p_player;
  end if;
  if p_pre then
    pre := backup.take('pre-restore');
  end if;

  select row into r from backup.rows where snap_id = sid and tbl = 'players' and player_id = p_player;
  update public.players p set
      display_name = coalesce(r ->> 'display_name', p.display_name),
      level = coalesce((r ->> 'level')::int, p.level),
      trophies = coalesce((r ->> 'trophies')::int, p.trophies),
      keep = coalesce((r ->> 'keep')::int, p.keep),
      pvp_on = coalesce((r ->> 'pvp_on')::boolean, p.pvp_on)
    where p.id = p_player;
  did := did || 'players'::text;

  select row into r from backup.rows where snap_id = sid and tbl = 'saves' and player_id = p_player;
  if r is not null then
    s := jsonb_populate_record(null::public.saves, r);
    select version into cur from public.saves where player_id = p_player for update;
    insert into public.saves (player_id, contract, text, version, updated_at)
      values (p_player, s.contract, s.text, greatest(coalesce(cur, 0), s.version) + 1, now())
      on conflict (player_id) do update
        set contract = excluded.contract, text = excluded.text, version = excluded.version, updated_at = excluded.updated_at;
    did := did || 'saves'::text;
  end if;

  select row into r from backup.rows where snap_id = sid and tbl = 'bases' and player_id = p_player;
  if r is not null then
    delete from public.bases where player_id = p_player;
    perform backup.put_row('bases', r);
    did := did || 'bases'::text;
  end if;

  -- Events in the snapshot: its applied flag, by id.
  with f as (
    update public.events e set applied = (b.row ->> 'applied')::boolean
      from backup.rows b
      where b.snap_id = sid and b.tbl = 'events' and b.player_id = p_player
        and e.player_id = p_player and e.id = (b.row ->> 'id')::bigint
        and e.applied is distinct from (b.row ->> 'applied')::boolean
      returning e.applied)
  select count(*) filter (where not f.applied), count(*) filter (where f.applied) into n_ev, n_re from f;
  -- Events made after the snapshot: not in the restored save, so pending.
  update public.events e set applied = false
    where e.player_id = p_player and e.applied
      and not exists (select 1 from backup.rows b
                      where b.snap_id = sid and b.tbl = 'events' and b.player_id = p_player
                        and (b.row ->> 'id')::bigint = e.id);
  get diagnostics n_new = row_count;
  n_ev := n_ev + n_new;

  select row into r from backup.rows where snap_id = sid and tbl = 'anki_links' and player_id = p_player;
  if r is not null and (p_links or not exists (select 1 from public.anki_links where player_id = p_player)) then
    delete from public.anki_links where player_id = p_player;
    perform backup.put_row('anki_links', r);
    did := did || 'anki_links'::text;
  end if;

  return jsonb_build_object('player', p_player, 'from_snapshot', sid, 'undo_snapshot', pre,
                            'restored', to_jsonb(did), 'events_unapplied', n_ev, 'events_reapplied', n_re);
end $$;

-- Every player in the snapshot who still has an account. One transaction: all or nothing.
create function backup.restore_all(p_snap bigint default null, p_links boolean default false)
returns jsonb
language plpgsql
set search_path = ''
as $$
declare
  sid bigint := backup.pick(p_snap);
  pre bigint := backup.take('pre-restore');
  pid uuid;
  n int := 0;
  n_saves int := 0;
  n_ev int := 0;
  n_re int := 0;
  res jsonb;
begin
  for pid in
    select b.player_id from backup.rows b join public.players p on p.id = b.player_id
    where b.snap_id = sid and b.tbl = 'players' order by b.player_id
  loop
    res := backup.restore_player(pid, sid, p_links, false);
    n := n + 1;
    n_saves := n_saves + (case when res -> 'restored' ? 'saves' then 1 else 0 end);
    n_ev := n_ev + (res ->> 'events_unapplied')::int;
    n_re := n_re + (res ->> 'events_reapplied')::int;
  end loop;
  return jsonb_build_object('from_snapshot', sid, 'undo_snapshot', pre, 'players', n, 'saves', n_saves,
    'events_unapplied', n_ev, 'events_reapplied', n_re,
    'skipped_deleted_accounts', (select count(*) from backup.rows b where b.snap_id = sid and b.tbl = 'players'
                                 and not exists (select 1 from public.players p where p.id = b.player_id)));
end $$;

revoke all on all functions in schema backup from public, anon, authenticated, service_role;
-- Whoever applies this (postgres or supabase_admin), postgres runs the jobs and the runbook.
grant usage on schema backup to postgres;
grant all on all tables in schema backup to postgres;
grant execute on all functions in schema backup to postgres;

------------------------------------------------------------------------------
-- 10:00 UTC (after feedback-retention at 09:30); the health check six hours later.
select cron.schedule('backup-daily', '0 10 * * *', $$select backup.daily()$$);
select cron.schedule('backup-health', '0 16 * * *', $$select backup.check()$$);
