-- Friends and the friends leaderboard (village/FRIENDS-BOARD.md).
-- NOT APPLIED to production by this change. Additive only: three new tables and five
-- functions. No change to put_save, get_state or the save contract: friends live in their
-- own tables, never in the save. A build with the board talks to a server without this
-- migration safely (the board says friends aren't open yet).
--  * A short friend code per player (6 letters and digits, no 0/O/1/I/L), made on first ask.
--  * Add by code: a request the other player accepts (or declines). If they had already
--    asked you, adding their code makes you friends at once.
--  * Only friends see each other's numbers (trophies, Keep level, study minutes). A pending
--    request shows a name only. Every table has RLS on and no policies: only these
--    security-definer functions read or write them.
--  * Rate limits: 10 code tries an hour and 20 wrong codes a day per player (a 6-character
--    code has 887 million values); 50 friends and pending asks per player, 30 asks waiting
--    on any one player.
--  * Study this week: counted (credited) Anki minutes over each friend's last 7 Anki days
--    (anki_days, their own day boundary), the minutes the game already pays for.
-- Rollback: rollback/019_friends_board_down.sql. Checked by tests/019_friends_check.sh.
-- Needs 010 (players.trophies, players.keep) and 007 (anki_days, anki_links).

create table public.friend_codes (
  player_id uuid primary key references public.players (id) on delete cascade,
  code text not null unique check (code ~ '^[ABCDEFGHJKMNPQRSTUVWXYZ23456789]{6}$'),
  created_at timestamptz not null default now()
);

-- One row per pair: `asker` sent the request; accepted_at is set once `asked` accepts.
create table public.friends (
  asker uuid not null references public.players (id) on delete cascade,
  asked uuid not null references public.players (id) on delete cascade,
  accepted_at timestamptz,
  created_at timestamptz not null default now(),
  primary key (asker, asked),
  check (asker <> asked)
);
create unique index friends_one_pair on public.friends (least(asker, asked), greatest(asker, asked));
create index friends_asked on public.friends (asked);

-- Every code typed (the rate limit).
create table public.friend_tries (
  id bigint generated always as identity primary key,
  player_id uuid not null references public.players (id) on delete cascade,
  ok boolean not null,
  at timestamptz not null default now()
);
create index friend_tries_player_at on public.friend_tries (player_id, at);

alter table public.friend_codes enable row level security;
alter table public.friends enable row level security;
alter table public.friend_tries enable row level security;
revoke all on public.friend_codes, public.friends, public.friend_tries from anon, authenticated;

-- The limits, in one place (the check script reads them).
create function public.friend_limits()
returns jsonb
language sql
immutable
set search_path = ''
as $$
  select jsonb_build_object('tries_hour', 10, 'wrong_day', 20, 'friends', 50, 'waiting', 30)
$$;

-- This player's code, made on first ask. Internal: friends_board and friend_add call it.
create function public.friend_code_of(p_player uuid)
returns text
language plpgsql
security definer
set search_path = ''
as $$
declare
  abc constant text := 'ABCDEFGHJKMNPQRSTUVWXYZ23456789';
  c text;
  b bytea;
begin
  select f.code into c from public.friend_codes f where f.player_id = p_player;
  if c is not null then
    return c;
  end if;
  loop
    b := uuid_send(gen_random_uuid());
    c := '';
    for i in 0..5 loop
      c := c || substr(abc, 1 + get_byte(b, i) % 31, 1);
    end loop;
    begin
      insert into public.friend_codes (player_id, code) values (p_player, c);
      return c;
    exception when unique_violation then
      -- Another request made this player's code first: use it; else the code was taken, try again.
      select f.code into c from public.friend_codes f where f.player_id = p_player;
      if c is not null then
        return c;
      end if;
    end;
  end loop;
end;
$$;

-- Locks two players' friend lists for this transaction, lower id first (no deadlock).
-- Internal: friend_add and friend_accept take it before reading links or counting caps.
create function public.friend_lock_pair(p_a uuid, p_b uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform pg_advisory_xact_lock(hashtext('friend_cap:' || least(p_a, p_b)::text));
  perform pg_advisory_xact_lock(hashtext('friend_cap:' || greatest(p_a, p_b)::text));
end;
$$;

-- A player's Anki day now (their link's offset and rollover; else UTC with a 4 am rollover).
create function public.friend_today(p_player uuid)
returns int
language sql
stable
security definer
set search_path = ''
as $$
  select floor((extract(epoch from now()) + coalesce(l.utc_offset_min, 0) * 60 - coalesce(l.rollover_hour, 4) * 3600) / 86400)::int
  from (select 1) one
  left join public.anki_links l on l.player_id = p_player
$$;

-- Counted study minutes over a player's last 7 Anki days (today included).
create function public.friend_week_minutes(p_player uuid)
returns int
language sql
stable
security definer
set search_path = ''
as $$
  select (coalesce(sum(d.credited_ms), 0) / 60000)::int
  from public.anki_days d
  where d.player_id = p_player
    and d.day between public.friend_today(p_player) - 6 and public.friend_today(p_player)
$$;

-- Add a friend by their code. Returns {ok, state: asked|friends, name} or {ok: false, reason}:
-- slow (rate limit), unknown (no such code), self, full (your list), their_full.
create function public.friend_add(p_code text)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := auth.uid();
  lim jsonb := public.friend_limits();
  want text := upper(regexp_replace(coalesce(p_code, ''), '[^A-Za-z0-9]', '', 'g'));
  them uuid;
  them_name text;
  link public.friends;
begin
  if me is null then
    raise exception 'not signed in';
  end if;
  insert into public.players (id) values (me) on conflict (id) do nothing;
  -- One caller at a time per player, so the limits can't be raced.
  perform pg_advisory_xact_lock(hashtext('friend_add:' || me::text));
  if (select count(*) from public.friend_tries t where t.player_id = me and t.at > now() - interval '1 hour') >= (lim ->> 'tries_hour')::int
     or (select count(*) from public.friend_tries t where t.player_id = me and not t.ok and t.at > now() - interval '1 day') >= (lim ->> 'wrong_day')::int then
    return jsonb_build_object('ok', false, 'reason', 'slow');
  end if;
  select f.player_id into them from public.friend_codes f where f.code = want and length(want) = 6;
  insert into public.friend_tries (player_id, ok) values (me, them is not null);
  if them is null then
    return jsonb_build_object('ok', false, 'reason', 'unknown');
  end if;
  if them = me then
    return jsonb_build_object('ok', false, 'reason', 'self');
  end if;
  select p.display_name into them_name from public.players p where p.id = them;
  -- Both players' lists, in a fixed order (no deadlock): the link check and the caps can't be raced.
  perform public.friend_lock_pair(me, them);
  select * into link from public.friends f
    where (f.asker = me and f.asked = them) or (f.asker = them and f.asked = me);
  if link.asker is not null then
    if link.accepted_at is not null then
      return jsonb_build_object('ok', true, 'state', 'friends', 'name', them_name);
    end if;
    if link.asker = me then
      return jsonb_build_object('ok', true, 'state', 'asked', 'name', them_name);
    end if;
    -- They had asked me: adding their code accepts.
    return public.friend_accept(them) || jsonb_build_object('name', them_name);
  end if;
  if (select count(*) from public.friends f where f.asker = me or (f.asked = me and f.accepted_at is not null)) >= (lim ->> 'friends')::int then
    return jsonb_build_object('ok', false, 'reason', 'full');
  end if;
  if (select count(*) from public.friends f where (f.asked = them and f.accepted_at is null)) >= (lim ->> 'waiting')::int
     or (select count(*) from public.friends f where (f.asker = them or f.asked = them) and f.accepted_at is not null) >= (lim ->> 'friends')::int then
    return jsonb_build_object('ok', false, 'reason', 'their_full');
  end if;
  insert into public.friends (asker, asked) values (me, them) on conflict do nothing;
  return jsonb_build_object('ok', true, 'state', 'asked', 'name', them_name);
end;
$$;

-- Accept a request `p_from` sent me. {ok, state: friends} or {ok: false, reason: none|full}.
create function public.friend_accept(p_from uuid)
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
  if p_from is null then
    return jsonb_build_object('ok', false, 'reason', 'none');
  end if;
  perform public.friend_lock_pair(me, p_from);
  if not exists (select 1 from public.friends f where f.asker = p_from and f.asked = me and f.accepted_at is null) then
    return jsonb_build_object('ok', false, 'reason', 'none');
  end if;
  if (select count(*) from public.friends f where (f.asker = me or f.asked = me) and f.accepted_at is not null)
       >= (public.friend_limits() ->> 'friends')::int then
    return jsonb_build_object('ok', false, 'reason', 'full');
  end if;
  if (select count(*) from public.friends f where (f.asker = p_from or f.asked = p_from) and f.accepted_at is not null)
       >= (public.friend_limits() ->> 'friends')::int then
    return jsonb_build_object('ok', false, 'reason', 'their_full');
  end if;
  update public.friends set accepted_at = now() where asker = p_from and asked = me and accepted_at is null;
  return jsonb_build_object('ok', true, 'state', 'friends');
end;
$$;

-- Remove a friend, decline their request, or take back mine: whatever links us goes.
create function public.friend_remove(p_other uuid)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  me uuid := auth.uid();
  n int;
begin
  if me is null then
    raise exception 'not signed in';
  end if;
  delete from public.friends f where (f.asker = me and f.asked = p_other) or (f.asker = p_other and f.asked = me);
  get diagnostics n = row_count;
  return jsonb_build_object('ok', true, 'removed', n);
end;
$$;

-- The board: my code, me and my friends with their numbers, and the requests (names only).
-- {code, me, rows: [{id, name, keep, trophies, study}], incoming: [{id, name}], outgoing: [{id, name}]}
create function public.friends_board()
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
  return jsonb_build_object(
    'code', public.friend_code_of(me),
    'me', me,
    'rows', (select coalesce(jsonb_agg(jsonb_build_object(
                 'id', p.id, 'name', p.display_name, 'keep', coalesce(p.keep, 1), 'trophies', p.trophies,
                 'study', public.friend_week_minutes(p.id)) order by p.trophies desc, p.id), '[]'::jsonb)
             from public.players p
             where p.id = me
                or p.id in (select case when f.asker = me then f.asked else f.asker end
                            from public.friends f where (f.asker = me or f.asked = me) and f.accepted_at is not null)),
    'incoming', (select coalesce(jsonb_agg(jsonb_build_object('id', p.id, 'name', p.display_name) order by f.created_at), '[]'::jsonb)
                 from public.friends f join public.players p on p.id = f.asker
                 where f.asked = me and f.accepted_at is null),
    'outgoing', (select coalesce(jsonb_agg(jsonb_build_object('id', p.id, 'name', p.display_name) order by f.created_at), '[]'::jsonb)
                 from public.friends f join public.players p on p.id = f.asked
                 where f.asker = me and f.accepted_at is null)
  );
end;
$$;

revoke all on function public.friend_limits() from public, anon;
revoke all on function public.friend_code_of(uuid) from public, anon, authenticated;
revoke all on function public.friend_today(uuid) from public, anon, authenticated;
revoke all on function public.friend_lock_pair(uuid, uuid) from public, anon, authenticated;
revoke all on function public.friend_week_minutes(uuid) from public, anon, authenticated;
revoke all on function public.friend_add(text) from public, anon;
revoke all on function public.friend_accept(uuid) from public, anon;
revoke all on function public.friend_remove(uuid) from public, anon;
revoke all on function public.friends_board() from public, anon;
grant execute on function public.friend_add(text) to authenticated;
grant execute on function public.friend_accept(uuid) to authenticated;
grant execute on function public.friend_remove(uuid) to authenticated;
grant execute on function public.friends_board() to authenticated;
