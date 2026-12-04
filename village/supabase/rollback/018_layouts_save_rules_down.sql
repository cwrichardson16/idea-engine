-- Rolls 018_layouts_save_rules.sql back to 017: contract 22's rules, save_parse and
-- save_flags_of as 017 made them, and no save_layout_spots_max(). Saves already stored
-- at contract 23 stay stored (a contract 22 build refuses to read them; roll the game
-- back only together with this).
delete from public.save_limits;
delete from public.save_hero_caps;
delete from public.save_keeps;
delete from public.save_kinds;
-- 017's generated block, as applied:
insert into public.save_kinds (idx, kind, keep_limited) values
  (0, 'townhall', false),
  (1, 'goldmine', false),
  (2, 'collector', false),
  (3, 'goldstorage', false),
  (4, 'elixirstorage', false),
  (5, 'builderhut', false),
  (6, 'barracks', false),
  (7, 'armycamp', false),
  (8, 'cannon', false),
  (9, 'archertower', false),
  (10, 'wall', true),
  (11, 'trebuchet', true),
  (12, 'powderkeg', true),
  (13, 'snare', true),
  (14, 'greatkeg', true),
  (15, 'scholarshall', false),
  (16, 'skyguard', true),
  (17, 'magetower', true),
  (18, 'chapel', false),
  (19, 'skykeg', true),
  (20, 'dragonroost', false);
insert into public.save_limits (idx, keep, max_count, max_level) values
  (0, 1, 1, 8),
  (0, 2, 1, 8),
  (0, 3, 1, 8),
  (0, 4, 1, 8),
  (0, 5, 1, 8),
  (0, 6, 1, 8),
  (0, 7, 1, 8),
  (0, 8, 1, 8),
  (1, 1, 6, 2),
  (1, 2, 6, 4),
  (1, 3, 6, 6),
  (1, 4, 6, 8),
  (1, 5, 6, 10),
  (1, 6, 6, 10),
  (1, 7, 6, 11),
  (1, 8, 6, 12),
  (2, 1, 6, 2),
  (2, 2, 6, 4),
  (2, 3, 6, 6),
  (2, 4, 6, 8),
  (2, 5, 6, 10),
  (2, 6, 6, 10),
  (2, 7, 6, 11),
  (2, 8, 6, 12),
  (3, 1, 3, 1),
  (3, 2, 3, 3),
  (3, 3, 3, 6),
  (3, 4, 3, 8),
  (3, 5, 3, 9),
  (3, 6, 3, 10),
  (3, 7, 3, 11),
  (3, 8, 3, 11),
  (4, 1, 3, 1),
  (4, 2, 3, 3),
  (4, 3, 3, 6),
  (4, 4, 3, 8),
  (4, 5, 3, 9),
  (4, 6, 3, 10),
  (4, 7, 3, 11),
  (4, 8, 3, 11),
  (5, 1, 5, 1),
  (5, 2, 5, 1),
  (5, 3, 5, 1),
  (5, 4, 5, 1),
  (5, 5, 5, 1),
  (5, 6, 5, 1),
  (5, 7, 5, 1),
  (5, 8, 5, 1),
  (6, 1, 1, 3),
  (6, 2, 1, 4),
  (6, 3, 1, 5),
  (6, 4, 1, 6),
  (6, 5, 1, 7),
  (6, 6, 1, 8),
  (6, 7, 1, 9),
  (6, 8, 1, 10),
  (7, 1, 4, 1),
  (7, 2, 4, 2),
  (7, 3, 4, 3),
  (7, 4, 4, 4),
  (7, 5, 4, 5),
  (7, 6, 4, 6),
  (7, 7, 4, 6),
  (7, 8, 4, 6),
  (8, 1, 5, 2),
  (8, 2, 5, 3),
  (8, 3, 5, 4),
  (8, 4, 5, 5),
  (8, 5, 5, 6),
  (8, 6, 5, 7),
  (8, 7, 5, 8),
  (8, 8, 5, 10),
  (9, 1, 5, 1),
  (9, 2, 5, 2),
  (9, 3, 5, 3),
  (9, 4, 5, 4),
  (9, 5, 5, 6),
  (9, 6, 5, 7),
  (9, 7, 5, 8),
  (9, 8, 5, 10),
  (10, 1, 0, 1),
  (10, 2, 25, 2),
  (10, 3, 50, 3),
  (10, 4, 75, 4),
  (10, 5, 100, 5),
  (10, 6, 125, 6),
  (10, 7, 175, 7),
  (10, 8, 225, 8),
  (11, 1, 0, 1),
  (11, 2, 0, 1),
  (11, 3, 1, 1),
  (11, 4, 1, 2),
  (11, 5, 1, 3),
  (11, 6, 2, 4),
  (11, 7, 3, 5),
  (11, 8, 4, 6),
  (12, 1, 0, 1),
  (12, 2, 0, 1),
  (12, 3, 2, 2),
  (12, 4, 2, 2),
  (12, 5, 4, 3),
  (12, 6, 4, 3),
  (12, 7, 6, 4),
  (12, 8, 6, 5),
  (13, 1, 0, 1),
  (13, 2, 0, 1),
  (13, 3, 0, 1),
  (13, 4, 2, 1),
  (13, 5, 2, 1),
  (13, 6, 4, 1),
  (13, 7, 4, 2),
  (13, 8, 6, 3),
  (14, 1, 0, 1),
  (14, 2, 0, 1),
  (14, 3, 0, 1),
  (14, 4, 0, 1),
  (14, 5, 0, 1),
  (14, 6, 1, 2),
  (14, 7, 2, 2),
  (14, 8, 3, 3),
  (15, 1, 1, 1),
  (15, 2, 1, 1),
  (15, 3, 1, 1),
  (15, 4, 1, 2),
  (15, 5, 1, 3),
  (15, 6, 1, 4),
  (15, 7, 1, 5),
  (15, 8, 1, 6),
  (16, 1, 0, 1),
  (16, 2, 0, 1),
  (16, 3, 0, 1),
  (16, 4, 1, 2),
  (16, 5, 1, 3),
  (16, 6, 2, 4),
  (16, 7, 3, 5),
  (16, 8, 3, 6),
  (17, 1, 0, 1),
  (17, 2, 0, 1),
  (17, 3, 0, 1),
  (17, 4, 0, 1),
  (17, 5, 1, 2),
  (17, 6, 2, 3),
  (17, 7, 2, 4),
  (17, 8, 3, 6),
  (18, 1, 1, 1),
  (18, 2, 1, 1),
  (18, 3, 1, 1),
  (18, 4, 1, 1),
  (18, 5, 1, 1),
  (18, 6, 1, 2),
  (18, 7, 1, 3),
  (18, 8, 1, 3),
  (19, 1, 0, 1),
  (19, 2, 0, 1),
  (19, 3, 0, 1),
  (19, 4, 0, 1),
  (19, 5, 2, 2),
  (19, 6, 2, 2),
  (19, 7, 2, 3),
  (19, 8, 4, 3),
  (20, 1, 1, 1),
  (20, 2, 1, 1),
  (20, 3, 1, 1),
  (20, 4, 1, 1),
  (20, 5, 1, 1),
  (20, 6, 1, 1),
  (20, 7, 1, 1),
  (20, 8, 1, 1);
insert into public.save_keeps (keep, gold_cap, grain_cap) values
  (1, 5500, 5500),
  (2, 20500, 20500),
  (3, 145000, 145000),
  (4, 725000, 725000),
  (5, 1450000, 1450000),
  (6, 2850000, 2850000),
  (7, 5750000, 5750000),
  (8, 6000000, 6000000);
insert into public.save_hero_caps (hero, keep, cap) values
  ('dragonknight', 1, 0),
  ('dragonknight', 2, 0),
  ('dragonknight', 3, 0),
  ('dragonknight', 4, 5),
  ('dragonknight', 5, 10),
  ('dragonknight', 6, 20),
  ('dragonknight', 7, 40),
  ('dragonknight', 8, 60),
  ('plaguedoctor', 1, 0),
  ('plaguedoctor', 2, 0),
  ('plaguedoctor', 3, 0),
  ('plaguedoctor', 4, 0),
  ('plaguedoctor', 5, 0),
  ('plaguedoctor', 6, 0),
  ('plaguedoctor', 7, 0),
  ('plaguedoctor', 8, 0),
  ('huntress', 1, 0),
  ('huntress', 2, 0),
  ('huntress', 3, 0),
  ('huntress', 4, 0),
  ('huntress', 5, 0),
  ('huntress', 6, 0),
  ('huntress', 7, 0),
  ('huntress', 8, 0),
  ('gargoyle', 1, 0),
  ('gargoyle', 2, 0),
  ('gargoyle', 3, 0),
  ('gargoyle', 4, 0),
  ('gargoyle', 5, 0),
  ('gargoyle', 6, 0),
  ('gargoyle', 7, 0),
  ('gargoyle', 8, 0);
create or replace function public.save_contract_max()
returns int
language sql
immutable
set search_path = ''
as $$ select 22 $$;

create or replace function public.save_parse(p_text text)
returns jsonb
language plpgsql
stable
set search_path = ''
as $$
declare
  m text[];
  secs text[];
  n int;
  parts text[];
  head text[];
  f text[];
  w text;
  i int;
  ver numeric := 4;
  kidx int;
  lvl int;
  keep int := null;
  keeps int := 0;
  bs jsonb := '[]'::jsonb;
  heroes jsonb := '{}'::jsonb;
  hl text;
  e text;
  num constant text := '^\+?[0-9]+$';
begin
  if p_text is null or length(p_text) > 32768 then
    return jsonb_build_object('refuse', 'size');
  end if;
  -- `v1|<village ms>|<town>@<wall ms>`: the town is everything up to the last '@'.
  m := regexp_match(p_text, '^v[12]\|\+?[0-9]+\|(.*)@([^@]*)$');
  if m is null or m[2] !~* '^[+-]?(([0-9]+\.?[0-9]*|\.[0-9]+)(e[+-]?[0-9]+)?|inf|infinity|nan)$' then
    return jsonb_build_object('refuse', 'shape');
  end if;
  secs := string_to_array(m[1], '#');
  n := coalesce(array_length(secs, 1), 0);
  if n not in (1, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14) then
    return jsonb_build_object('refuse', 'shape');
  end if;
  if n >= 7 then
    f := string_to_array(secs[7], ',');
    if coalesce(array_length(f, 1), 0) <> 2 or f[1] !~ num or f[2] !~ num then
      return jsonb_build_object('refuse', 'shape');
    end if;
    ver := f[1]::numeric;
    if ver > public.save_contract_max() then
      return jsonb_build_object('refuse', 'contract_newer', 'contract', ver);
    end if;
    if ver < 5 then
      return jsonb_build_object('refuse', 'shape');
    end if;
  end if;
  parts := string_to_array(secs[1], ';');
  head := string_to_array(parts[1], ',');
  if coalesce(array_length(head, 1), 0) <> 5 or exists (select 1 from unnest(head) x where x !~ num) then
    return jsonb_build_object('refuse', 'shape');
  end if;
  for i in 2 .. coalesce(array_length(parts, 1), 1) loop
    f := string_to_array(parts[i], ',');
    if coalesce(array_length(f, 1), 0) <> 9 or exists (select 1 from unnest(f) x where x !~ num) then
      return jsonb_build_object('refuse', 'shape');
    end if;
    kidx := least(f[2]::numeric, 1000000)::int;
    if not exists (select 1 from public.save_kinds k where k.idx = kidx) then
      return jsonb_build_object('refuse', 'shape');
    end if;
    lvl := least(f[3]::numeric, 1000000)::int;
    if kidx = 0 then
      keeps := keeps + 1;
      if keep is null then
        keep := greatest(lvl, 1);
      end if;
    end if;
    bs := bs || jsonb_build_array(jsonb_build_array(kidx, lvl));
  end loop;
  -- Walls (contract 8 on): `id.x.z.level,...`.
  if n >= 8 then
    foreach w in array string_to_array(secs[8], ',') loop
      continue when w = '';
      f := string_to_array(w, '.');
      if coalesce(array_length(f, 1), 0) <> 4 or exists (select 1 from unnest(f) x where x !~ num) then
        return jsonb_build_object('refuse', 'shape');
      end if;
      bs := bs || jsonb_build_array(jsonb_build_array(10, least(f[4]::numeric, 1000000)::int));
    end loop;
  end if;
  if keeps <> 1 then
    return jsonb_build_object('refuse', 'keep_count', 'keeps', keeps);
  end if;
  -- Heroes (contract 19 on): `lore,xp[,cursor];key.level,...`. Read leniently:
  -- anything odd here is decode's business, not a refusal.
  if n >= 13 and position(';' in secs[13]) > 0 then
    hl := split_part(secs[13], ';', 2);
    foreach e in array string_to_array(hl, ',') loop
      if e ~ '^[a-z]+\.[0-9]{1,9}$' then
        heroes := heroes || jsonb_build_object(split_part(e, '.', 1), split_part(e, '.', 2)::int);
      end if;
    end loop;
  end if;
  return jsonb_build_object(
    'contract', ver,
    'gold', head[1]::numeric, 'grain', head[2]::numeric, 'crowns', head[3]::numeric,
    'keep', keep, 'n', jsonb_array_length(bs), 'b', bs, 'heroes', heroes);
exception when others then
  -- A bug here must never cost a player a save: unknown means "read it".
  return jsonb_build_object('unknown', sqlerrm);
end;
$$;

create or replace function public.save_flags_of(f jsonb)
returns jsonb
language plpgsql
stable
set search_path = ''
as $$
declare
  kp int;
  caps public.save_keeps;
  out jsonb := '{}'::jsonb;
  d jsonb;
begin
  if f is null or f ? 'refuse' or f ? 'unknown' then
    return '{}'::jsonb;
  end if;
  kp := least(greatest((f ->> 'keep')::int, 1), 8);
  select * into caps from public.save_keeps k where k.keep = kp;
  if (f ->> 'gold')::numeric > caps.gold_cap then
    out := out || jsonb_build_object('gold_over_cap', jsonb_build_object('gold', (f ->> 'gold')::numeric, 'cap', caps.gold_cap, 'keep', kp));
  end if;
  if (f ->> 'grain')::numeric > caps.grain_cap then
    out := out || jsonb_build_object('grain_over_cap', jsonb_build_object('grain', (f ->> 'grain')::numeric, 'cap', caps.grain_cap, 'keep', kp));
  end if;
  if (f ->> 'crowns')::numeric > 100000 then
    out := out || jsonb_build_object('crowns_high', jsonb_build_object('crowns', (f ->> 'crowns')::numeric));
  end if;
  select jsonb_object_agg(k.kind, x.lv) into d from (
    select (b ->> 0)::int as idx, max((b ->> 1)::int) as lv from jsonb_array_elements(f -> 'b') b group by 1
  ) x
  join public.save_limits l on l.idx = x.idx and l.keep = kp
  join public.save_kinds k on k.idx = x.idx
  where x.lv > l.max_level;
  if d is not null then
    out := out || jsonb_build_object('level_over_max', d || jsonb_build_object('keep', kp));
  end if;
  select jsonb_object_agg(k.kind, x.c) into d from (
    select (b ->> 0)::int as idx, count(*) as c from jsonb_array_elements(f -> 'b') b group by 1
  ) x
  join public.save_limits l on l.idx = x.idx and l.keep = kp
  join public.save_kinds k on k.idx = x.idx
  where x.c > l.max_count;
  if d is not null then
    out := out || jsonb_build_object('count_over_keep', d || jsonb_build_object('keep', kp));
  end if;
  select jsonb_object_agg(h.key, (h.value #>> '{}')::int) into d
  from jsonb_each(coalesce(f -> 'heroes', '{}'::jsonb)) h
  join public.save_hero_caps c on c.hero = h.key and c.keep = kp
  where (h.value #>> '{}')::int > c.cap;
  if d is not null then
    out := out || jsonb_build_object('hero_over_cap', d || jsonb_build_object('keep', kp));
  end if;
  return out;
exception when others then
  return '{}'::jsonb;
end;
$$;

drop function if exists public.save_layout_spots_max();
