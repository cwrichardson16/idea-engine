-- Step 4C measurement (ROADMAP step 4, GOAL-LOOP finish line 5).
-- visits: one row per player per Anki day the game was open (get_state / put_save).
-- playtest_daily: per player per day, visited + raw vs credited study + baseline medians.
-- The Anki day: the linked add-on's offset and rollover when linked (so it matches
-- anki_days), else the game's UTC offset (p_tz, minutes) with a 4 am rollover.

create table public.visits (
  player_id uuid not null references public.players (id) on delete cascade,
  day int not null,
  at timestamptz not null default now(),
  primary key (player_id, day)
);
alter table public.visits enable row level security;
create policy "own visits" on public.visits for select to authenticated using (player_id = (select auth.uid()));

-- Called only by get_state and put_save (security definer, owner postgres).
create function public.log_visit(p_player uuid, p_tz int)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
  off int := least(greatest(coalesce(p_tz, 0), -840), 840);
  roll int := 4;
begin
  select l.utc_offset_min, l.rollover_hour into off, roll from public.anki_links l where l.player_id = p_player;
  if not found then
    off := least(greatest(coalesce(p_tz, 0), -840), 840);
    roll := 4;
  end if;
  insert into public.visits (player_id, day)
    values (p_player, floor((extract(epoch from now()) + off * 60 - roll * 3600) / 86400)::int)
    on conflict do nothing;
end;
$$;
revoke all on function public.log_visit(uuid, int) from public, anon, authenticated;

drop function public.get_state();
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

drop function public.put_save(text, int, int, bigint[]);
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

-- One row per player per day with a visit or any study. day_n: 1 = the player's
-- first visit (D1/D2/D7 activity). Minutes from anki_days (raw: types 0/1/2,
-- >= 1.5 s, each review capped at 30 s; credited: what paid). Baseline medians
-- over the 30 pre-pairing days the add-on sent (zero days included).
create view public.playtest_daily with (security_invoker = true) as
with days as (
  select player_id, day from public.visits
  union
  select player_id, day from public.anki_days
),
first as (
  select d.player_id, coalesce(min(v.day), min(d.day)) as d0
  from days d left join public.visits v on v.player_id = d.player_id and v.day = d.day
  group by d.player_id
),
base as (
  select l.player_id,
         percentile_cont(0.5) within group (order by (b.v ->> 'seconds')::numeric / 60) as base_min,
         percentile_cont(0.5) within group (order by (b.v ->> 'reviews')::numeric) as base_reviews
  from public.anki_links l, jsonb_each(l.baseline) as b(k, v)
  where jsonb_typeof(l.baseline) = 'object'
  group by l.player_id
)
select d.player_id,
       d.day,
       d.day - f.d0 + 1 as day_n,
       (v.player_id is not null) as visited,
       round(coalesce(a.raw_ms, 0) / 60000.0, 1) as raw_minutes,
       coalesce(a.raw_reviews, 0) as raw_reviews,
       round(coalesce(a.credited_ms, 0) / 60000.0, 1) as credited_minutes,
       coalesce(a.cleared, false) as queue_cleared,
       round(b.base_min::numeric, 1) as baseline_median_minutes,
       b.base_reviews::numeric as baseline_median_reviews
from days d
join first f on f.player_id = d.player_id
left join public.visits v on v.player_id = d.player_id and v.day = d.day
left join public.anki_days a on a.player_id = d.player_id and a.day = d.day
left join base b on b.player_id = d.player_id;

revoke all on public.playtest_daily from public, anon, authenticated;
