-- 026: Drop strip (owner 12-10). A raid's battlefield runs 3 tiles past the 44-tile plot on all
-- four sides (logic/src/battle.rs STRIP, on_field): troops and spells may land on tiles -3..46.
-- pvp_judge (010) refused drops outside 0..43 as 'bad_drop' and left them out of the drops the
-- referee replays, so a strip drop would be lost on the server. This replaces pvp_judge with 010's
-- body, word for word, except that one bound (and its comment). Nothing else changes: no table,
-- no data, no other function. Apply BEFORE the client with the strip ships (an older client never
-- sends a strip drop, so this is safe to apply first). Run it as one transaction.
-- Rollback: rollback/026_drop_strip_down.sql (010's pvp_judge again).

create or replace function public.pvp_judge(p_raid uuid, p jsonb)
returns jsonb
language plpgsql
set search_path = ''
as $$
declare
  r public.raids;
  army public.pvp_keep_army;
  kr public.pvp_keeps;
  flags text[] := '{}';
  d jsonb;
  drops jsonb := '[]';
  ts public.troop_stats;
  ss public.spell_stats;
  lv int;
  at int;
  dx int;
  dz int;
  housing int := 0;
  space int := 0;
  first_at int;
  last_at int;
  max_end int;
  steps int;
  allowed int;
  budget numeric;
  spent numeric := 0;
  c record;
  destroyed int[] := '{}';
  gold bigint := 0;
  grain bigint := 0;
  n_scoring int;
  pct int;
  stars int;
  earned_g bigint;
  earned_r bigint;
  sprung int[];
  claimed_d int[];
  loot jsonb;
begin
  select * into r from public.raids where id = p_raid;
  select * into army from public.pvp_keep_army where keep = r.att_keep;
  select * into kr from public.pvp_keeps where keep = r.att_keep;

  -- Drops: legal kinds and levels, inside the battlefield (026: the 44-tile plot and the 3-tile
  -- drop strip round it, -3..46) and the clock, within housing.
  for d in select x from jsonb_array_elements(case when jsonb_typeof(p -> 'drops') = 'array' then p -> 'drops' else '[]' end) x loop
    begin
      at := (d ->> 'at')::int;
      if at is null or at < 0 or at > 6300 then
        flags := array_append(flags, 'bad_drop');
        continue;
      end if;
      if d ? 'surrender' then
        drops := drops || jsonb_build_array(jsonb_build_object('at', at, 'surrender', true));
        continue;
      end if;
      dx := (d ->> 'x')::int;
      dz := (d ->> 'z')::int;
      if dx is null or dz is null or dx not between -3 and 46 or dz not between -3 and 46 then
        flags := array_append(flags, 'bad_drop');
        continue;
      end if;
      if d ? 'troop' then
        lv := (r.att_levels -> 'troops' ->> (d ->> 'troop'))::int;
        select * into ts from public.troop_stats t where t.troop = d ->> 'troop' and t.level = lv;
        if not found then
          flags := array_append(flags, 'bad_drop');
          continue;
        end if;
        if housing + ts.housing > army.housing then
          flags := array_append(flags, 'housing');
          continue;
        end if;
        housing := housing + ts.housing;
        drops := drops || jsonb_build_array(jsonb_build_object('at', at, 'troop', d ->> 'troop', 'x', dx, 'z', dz));
      elsif d ? 'spell' then
        lv := (r.att_levels -> 'spells' ->> (d ->> 'spell'))::int;
        select * into ss from public.spell_stats s where s.spell = d ->> 'spell' and s.level = lv;
        if not found then
          flags := array_append(flags, 'bad_drop');
          continue;
        end if;
        if space + ss.housing > army.spell_space then
          flags := array_append(flags, 'spells');
          continue;
        end if;
        space := space + ss.housing;
        drops := drops || jsonb_build_array(jsonb_build_object('at', at, 'spell', d ->> 'spell', 'x', dx, 'z', dz));
      else
        flags := array_append(flags, 'bad_drop');
      end if;
    exception when others then
      flags := array_append(flags, 'bad_drop');
    end;
  end loop;
  select coalesce(jsonb_agg(x order by (x ->> 'at')::int, i), '[]') into drops
    from jsonb_array_elements(drops) with ordinality as t(x, i);

  begin
    select array_agg(distinct v::int) into claimed_d from jsonb_array_elements_text(coalesce(p -> 'destroyed', '[]')) v;
    loot := case when jsonb_typeof(p -> 'loot') = 'array' then p -> 'loot' else '[]' end;
    select array_agg(distinct v::int) into sprung from jsonb_array_elements_text(coalesce(p -> 'sprung', '[]')) v;
    steps := (p ->> 'steps')::int;
  exception when others then
    flags := array_append(flags, 'bad_result');
    claimed_d := '{}';
    loot := '[]';
    sprung := '{}';
    steps := null;
  end;
  claimed_d := coalesce(claimed_d, '{}');

  select min((x ->> 'at')::int), max((x ->> 'at')::int) into first_at, last_at
    from jsonb_array_elements(drops) x where not x ? 'surrender';

  -- Sprung traps: plan indexes of traps, sent on as their building ids.
  select coalesce(array_agg(distinct (e ->> 'id')::int), '{}') into sprung
    from jsonb_array_elements(r.plan) with ordinality as t(e, i)
    where (i - 1)::int = any (coalesce(sprung, '{}')) and e ? 'id' and first_at is not null;

  n_scoring := (select count(*) from jsonb_array_elements(r.plan) e join public.pvp_kinds k on k.kind = e ->> 'kind' where k.scores);

  if first_at is null then
    if cardinality(claimed_d) > 0 or jsonb_array_length(loot) > 0 then
      flags := array_append(flags, 'no_drops');
    end if;
  else
    -- The clock: 30 s scouting, then 3:00 from the first drop.
    max_end := least(first_at, 900) + 5400;
    if steps is null or steps > max_end then
      if steps is not null then flags := array_append(flags, 'steps'); end if;
      steps := max_end;
    end if;
    steps := greatest(steps, last_at);
    if r.fight_at is not null then
      allowed := first_at + ceil(extract(epoch from now() - r.fight_at) * 30)::int + 300;
    else
      allowed := ceil(extract(epoch from now() - r.started_at) * 30)::int + 300;
    end if;
    if steps > allowed then
      flags := array_append(flags, 'clock');
      steps := allowed;
    end if;

    -- The army's damage, generously: every troop hits from its drop to the end.
    select coalesce(sum(t.dps_tenths::numeric * t.mult * greatest(steps - (x ->> 'at')::int, 0) / 30), 0) into budget
      from jsonb_array_elements(drops) x
      join public.troop_stats t on t.troop = x ->> 'troop' and t.level = (r.att_levels -> 'troops' ->> (x ->> 'troop'))::int;

    -- Each claimed target: clamped loot, hit points it needs, reach.
    for c in
      with tg as (
        select (i - 1)::int as idx, e ->> 'kind' as kind, (e ->> 'x')::int as x, (e ->> 'z')::int as z,
               (e ->> 'gold')::bigint as ag, (e ->> 'grain')::bigint as ar, k.size, h.hp
        from jsonb_array_elements(r.plan) with ordinality as t(e, i)
        join public.pvp_kinds k on k.kind = e ->> 'kind' and k.scores
        join public.building_hp h on h.kind = e ->> 'kind' and h.level = (e ->> 'level')::int
      ),
      cl as (
        select (l ->> 0)::int as idx, max(greatest((l ->> 1)::bigint, 0)) as g, max(greatest((l ->> 2)::bigint, 0)) as gr
        from jsonb_array_elements(loot) l
        where jsonb_typeof(l) = 'array' and jsonb_array_length(l) = 3
        group by 1
      ),
      lim as (
        select tg.*, tg.idx = any (claimed_d) as dest, coalesce(cl.g, 0) as want_g, coalesce(cl.gr, 0) as want_r,
               case when tg.idx = any (claimed_d) then tg.ag when tg.kind = 'townhall' then 0 else tg.ag * (tg.hp - 1) / tg.hp end as max_g,
               case when tg.idx = any (claimed_d) then tg.ar when tg.kind = 'townhall' then 0 else tg.ar * (tg.hp - 1) / tg.hp end as max_r
        from tg left join cl on cl.idx = tg.idx
      ),
      cut as (
        select lim.*, least(want_g, max_g) as cg, least(want_r, max_r) as cr from lim
      ),
      need as (
        select cut.*,
               case when dest then hp::numeric
                    else ceil(hp * greatest(case when ag > 0 then cg::numeric / ag else 0 end, case when ar > 0 then cr::numeric / ar else 0 end)) end as hp_need,
               -- distance from a drop's tile centre to this footprint, milli-tiles
               (select coalesce(sum(s.damage_tenths), 0)
                  from jsonb_array_elements(drops) as dr(v)
                  join public.spell_stats s on s.spell = dr.v ->> 'spell' and s.level = (r.att_levels -> 'spells' ->> (dr.v ->> 'spell'))::int
                  where sqrt(power(greatest(cut.x * 1000 - ((dr.v ->> 'x')::int * 1000 + 500), 0, ((dr.v ->> 'x')::int * 1000 + 500) - (cut.x + cut.size) * 1000), 2)
                           + power(greatest(cut.z * 1000 - ((dr.v ->> 'z')::int * 1000 + 500), 0, ((dr.v ->> 'z')::int * 1000 + 500) - (cut.z + cut.size) * 1000), 2))
                        <= s.radius_milli) as spell_dmg,
               exists (
                  select 1 from jsonb_array_elements(drops) as dr(v)
                  join public.troop_stats t on t.troop = dr.v ->> 'troop' and t.level = (r.att_levels -> 'troops' ->> (dr.v ->> 'troop'))::int
                  where (dr.v ->> 'at')::int + ceil(greatest(sqrt(
                            power(greatest(cut.x * 1000 - ((dr.v ->> 'x')::int * 1000 + 500), 0, ((dr.v ->> 'x')::int * 1000 + 500) - (cut.x + cut.size) * 1000), 2)
                          + power(greatest(cut.z * 1000 - ((dr.v ->> 'z')::int * 1000 + 500), 0, ((dr.v ->> 'z')::int * 1000 + 500) - (cut.z + cut.size) * 1000), 2))
                          - t.reach_milli, 0) / greatest(t.speed_milli, 1)) <= steps) as walked
        from cut
      )
      select idx, kind, dest, cg, cr, want_g > max_g or want_r > max_r as over, hp_need, spell_dmg, walked,
             greatest(hp_need - spell_dmg, 0) as troop_need
      from need
      where dest or cg > 0 or cr > 0 or want_g > 0 or want_r > 0
      order by greatest(hp_need - spell_dmg, 0), idx
    loop
      if c.over then
        flags := array_append(flags, 'loot');
      end if;
      if c.troop_need > 0 and not c.walked then
        flags := array_append(flags, 'reach');
        continue;
      end if;
      if spent + c.troop_need > budget then
        flags := array_append(flags, 'afford');
        continue;
      end if;
      spent := spent + c.troop_need;
      if c.dest then
        destroyed := destroyed || c.idx;
      end if;
      gold := gold + c.cg;
      grain := grain + c.cr;
    end loop;
    if exists (select 1 from unnest(claimed_d) v
               where not exists (select 1 from jsonb_array_elements(r.plan) with ordinality as t(e, i)
                                 join public.pvp_kinds k on k.kind = e ->> 'kind' and k.scores where (i - 1)::int = v)) then
      flags := array_append(flags, 'bad_index');
    end if;
  end if;

  select coalesce(array_agg(v order by v), '{}') into destroyed from unnest(destroyed) v;
  pct := case when n_scoring = 0 then 0 else ceil(cardinality(destroyed) * 100.0 / n_scoring)::int end;
  stars := (pct >= 50)::int
         + (exists (select 1 from jsonb_array_elements(r.plan) with ordinality as t(e, i)
                    where e ->> 'kind' = 'townhall' and (i - 1)::int = any (destroyed)))::int
         + (cardinality(destroyed) = n_scoring and n_scoring > 0)::int;
  if (p ->> 'stars') is distinct from stars::text then
    flags := array_append(flags, 'stars');
  end if;
  if (p ->> 'percent') is distinct from pct::text then
    flags := array_append(flags, 'percent');
  end if;

  -- Daily cap: 3 x the per-raid cap of the attacker's Keep, per resource, rolling 24 h.
  select coalesce(sum(x.gold), 0), coalesce(sum(x.grain), 0) into earned_g, earned_r
    from public.raids x where x.attacker = r.attacker and x.status = 'done' and x.ended_at > now() - interval '24 hours';
  if gold > greatest(3 * kr.loot_cap - earned_g, 0) or grain > greatest(3 * kr.loot_cap - earned_r, 0) then
    flags := array_append(flags, 'daily');
    gold := least(gold, greatest(3 * kr.loot_cap - earned_g, 0));
    grain := least(grain, greatest(3 * kr.loot_cap - earned_r, 0));
  end if;

  select coalesce(array_agg(distinct f order by f), '{}') into flags from unnest(flags) f;
  return jsonb_build_object('stars', stars, 'percent', pct, 'gold', gold, 'grain', grain,
    'destroyed', to_jsonb(destroyed), 'sprung', to_jsonb(coalesce(sprung, '{}')), 'drops', drops, 'flags', to_jsonb(flags));
end;
$$;

revoke all on function public.pvp_judge(uuid, jsonb) from public, anon, authenticated;
