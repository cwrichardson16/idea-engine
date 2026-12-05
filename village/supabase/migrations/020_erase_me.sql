-- "Erase my data" (ROADMAP step 11, village/ship-kit/PRIVACY.md). NOT APPLIED to production
-- by this change. One function, public.erase_me('ERASE'): the signed-in player deletes every
-- row of theirs in every table that holds player data, then their sign-in (auth.users).
--  * Only yourself: the player is auth.uid(); there is no argument naming anyone else.
--    anon and public can't call it (no grant); a call without a signed-in player is refused.
--  * The word: p_confirm must be exactly 'ERASE' (the client's typed confirm), so a stray
--    call erases nothing.
--  * A sign-in from before a restore code moved the village away (players.moved_at, 003)
--    can't erase the village it no longer holds.
--  * Raids (the one table shared between two players):
--      - raids not finished (scouting, fighting, void) that involve the player: deleted;
--      - finished raids against a bot, or whose other player already erased (nobody
--        left to keep them for): deleted;
--      - finished raids with another player: KEPT for the other player, with the erased
--        player's side blanked: attacker or defender set to null, and their part of the
--        row emptied (as attacker: drops and army levels; as defender: the base plan).
--        The other player's stars, loot, trophies and their events (events.raid_id) stay,
--        so a loot or loss they haven't collected yet still lands once.
--    raids.attacker becomes nullable for this (only erase_me ever writes a null there;
--    every reader matches attacker = <a player>, which a null never equals), and the
--    "a defender or a bot, never both" check also allows neither on a finished raid
--    (an erased defender); a raid still being played keeps exactly one of the two.
--  * Backups: the player's rows in backup.rows (016's daily snapshots) go too, so a later
--    restore can't bring them back.
--  * Not touched: tables of rules and bots (bots, bot_state, bot_weeks, the stat and limit
--    tables, anki_config, pvp_*), restore_attempts and anki_qr.who (an IP's try counter,
--    no player id), and copies outside the database (feedback e-mails already sent).
-- Returns {ok: true, erased: {<table>: rows, ...}, raids_kept: n, auth_user: true|false}
-- or {ok: false, reason: 'confirm'}.
-- Rollback: rollback/020_erase_me_down.sql. Checked by tests/020_erase_check.sh.
-- Needs 001-019 (every table it names).

alter table public.raids alter column attacker drop not null;
alter table public.raids drop constraint raids_defender_or_bot;
alter table public.raids add constraint raids_defender_or_bot
  check ((defender is null) <> (bot is null) or (defender is null and bot is null and status = 'done'));

create function public.erase_me(p_confirm text)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := auth.uid();
  erased jsonb := '{}'::jsonb;
  t record;
  n int;
  kept int := 0;
  auth_gone boolean := false;
begin
  if me is null or coalesce(auth.role(), '') <> 'authenticated' then
    raise exception 'not signed in' using errcode = '42501';
  end if;
  if p_confirm is distinct from 'ERASE' then
    return jsonb_build_object('ok', false, 'reason', 'confirm');
  end if;
  -- A village moved by a restore code: sign-ins from before the move can't erase it.
  if exists (select 1 from public.players p where p.id = me and p.moved_at is not null
             and to_timestamp((auth.jwt() ->> 'iat')::double precision) < date_trunc('second', p.moved_at)) then
    raise exception 'village moved to another device' using errcode = '42501';
  end if;
  -- One erase at a time per player. Locks in the raids' order (010: the raid row, then
  -- the players rows), so a raid being scored right now is waited out, never deadlocked.
  perform pg_advisory_xact_lock(hashtext('erase_me:' || me::text));
  perform 1 from public.raids r where r.attacker = me or r.defender = me order by r.id for update;
  perform 1 from public.players where id = me for update;

  -- Raids: unfinished or bot-only ones go, and so do finished ones whose other player
  -- already erased (nobody left to keep them for); finished ones with another player
  -- keep their side.
  delete from public.raids r where (r.attacker = me or r.defender = me) and r.status <> 'done';
  get diagnostics n = row_count;
  erased := jsonb_build_object('raids', n);
  delete from public.raids r where (r.attacker = me and r.defender is null) or (r.defender = me and r.attacker is null);
  get diagnostics n = row_count;
  erased := jsonb_build_object('raids', (erased ->> 'raids')::int + n);
  update public.raids r set attacker = null, drops = null, att_levels = '{}'::jsonb
    where r.attacker = me and r.defender is not null;
  get diagnostics n = row_count;
  kept := kept + n;
  update public.raids r set defender = null, plan = '[]'::jsonb
    where r.defender = me;
  get diagnostics n = row_count;
  kept := kept + n;

  delete from public.friends f where f.asker = me or f.asked = me;
  get diagnostics n = row_count;
  erased := erased || jsonb_build_object('friends', n);

  -- A daily backup being taken right now could copy these rows after they're deleted
  -- from backup.rows: wait for it (016 backup.take holds this lock), and a later one
  -- waits for this erase.
  perform pg_advisory_xact_lock(hashtextextended('backup.take', 0));
  -- Every other table keyed by the player's id (children before public.players).
  for t in select * from (values
      ('public', 'friend_codes', 'player_id'), ('public', 'friend_tries', 'player_id'),
      ('public', 'anki_batches', 'player_id'), ('public', 'anki_budget', 'player_id'),
      ('public', 'anki_cards', 'player_id'), ('public', 'anki_claims', 'player_id'),
      ('public', 'anki_codes', 'player_id'), ('public', 'anki_colls', 'player_id'),
      ('public', 'anki_days', 'player_id'), ('public', 'anki_due', 'player_id'),
      ('public', 'anki_qr', 'player_id'), ('public', 'anki_reviews', 'player_id'),
      ('public', 'anki_week_chests', 'player_id'), ('public', 'anki_devices', 'player_id'),
      ('public', 'anki_links', 'player_id'), ('public', 'restore_codes', 'player_id'),
      ('public', 'save_flags', 'player_id'), ('public', 'save_history', 'player_id'),
      ('public', 'saves', 'player_id'), ('public', 'bases', 'player_id'),
      ('public', 'events', 'player_id'), ('public', 'visits', 'player_id'),
      ('public', 'survey', 'player_id'), ('public', 'bug_reports', 'player_id'),
      ('backup', 'rows', 'player_id'), ('public', 'players', 'id')) v(s, tbl, col)
  loop
    execute format('delete from %I.%I where %I = $1', t.s, t.tbl, t.col) using me;
    get diagnostics n = row_count;
    erased := erased || jsonb_build_object(case when t.s = 'public' then t.tbl else t.s || '.' || t.tbl end, n);
  end loop;

  -- The sign-in itself (and with it auth's sessions, identities and refresh tokens).
  -- A role without the right keeps the account but nothing in it (the client signs out).
  begin
    delete from auth.users u where u.id = me;
    get diagnostics n = row_count;
    auth_gone := n = 1;
  exception when insufficient_privilege then
    auth_gone := false;
  end;

  return jsonb_build_object('ok', true, 'erased', erased, 'raids_kept', kept, 'auth_user', auth_gone);
end;
$$;

revoke all on function public.erase_me(text) from public, anon;
grant execute on function public.erase_me(text) to authenticated;
