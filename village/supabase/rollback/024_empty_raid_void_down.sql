-- Rolls 024_empty_raid_void.sql back: finish_raid_referee returns to 013's body (verbatim from
-- 013_bots.sql; production's md5(prosrc) before 024: 4d5c7a15b70096c2e33276eb40e30f9d).

create or replace function public.finish_raid_referee(p_raid uuid, p_attacker uuid, p_result jsonb, p_ref jsonb)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  r public.raids;
  kr public.pvp_keeps;
  j jsonb;
  flags text[];
  n_scoring int;
  destroyed int[];
  pct int;
  stars int;
  gold bigint := 0;
  grain bigint := 0;
  earned_g bigint;
  earned_r bigint;
  sprung int[];
  claimed int[];
  l jsonb;
  e jsonb;
  idx int;
  g bigint;
  gr bigint;
begin
  if p_attacker is null then
    raise exception 'no attacker';
  end if;
  perform public.pvp_lock(p_attacker);
  select * into r from public.raids where id = p_raid and attacker = p_attacker for update;
  if not found then
    raise exception 'no such raid' using errcode = 'P0002';
  end if;
  if r.status = 'done' then
    return r.result || jsonb_build_object('repeat', true);
  end if;
  if r.status = 'void' then
    return jsonb_build_object('ok', false, 'reason', 'void');
  end if;
  update public.players set last_seen = now() where id = p_attacker;
  if r.lease_until < now() then
    if r.status = 'scouting' then
      update public.raids set status = 'void', ended_at = now() where id = r.id;
      return jsonb_build_object('ok', false, 'reason', 'expired');
    end if;
    return public.pvp_score(r.id, 0, 0, 0, 0, '{}', '{}', null, array['expired'], 'expired');
  end if;
  -- The client's result as 010 judges it: the legal drops and their flags.
  j := public.pvp_judge(r.id, p_result);
  if r.status = 'scouting' and not exists (select 1 from jsonb_array_elements(j -> 'drops') x where not x ? 'surrender') then
    update public.raids set status = 'void', ended_at = now() where id = r.id;
    return jsonb_build_object('ok', true, 'void', true);
  end if;
  if p_ref is null or p_ref ? 'error' or jsonb_typeof(p_ref -> 'destroyed_ids') is distinct from 'array'
     or jsonb_typeof(p_ref -> 'loot') is distinct from 'array' then
    return public.pvp_score(r.id, (j ->> 'stars')::int, (j ->> 'percent')::int, (j ->> 'gold')::int, (j ->> 'grain')::int,
      array(select jsonb_array_elements_text(j -> 'destroyed')::int), array(select jsonb_array_elements_text(j -> 'sprung')::int),
      j -> 'drops', array(select distinct f from unnest(array(select jsonb_array_elements_text(j -> 'flags')) || array['no_referee']) f order by f),
      'client');
  end if;

  -- The verdict. Flags kept from the judge: the ones about the drops and the clock.
  select coalesce(array_agg(f), '{}') into flags from jsonb_array_elements_text(j -> 'flags') f
    where f in ('bad_drop', 'housing', 'spells', 'clock', 'steps', 'bad_result', 'no_drops');
  n_scoring := (select count(*) from jsonb_array_elements(r.plan) x join public.pvp_kinds k on k.kind = x ->> 'kind' where k.scores);
  begin
    select coalesce(array_agg(distinct v::int order by v::int), '{}') into destroyed
      from jsonb_array_elements_text(p_ref -> 'destroyed_ids') v
      where exists (select 1 from jsonb_array_elements(r.plan) with ordinality as t(x, i)
                    join public.pvp_kinds k on k.kind = x ->> 'kind' and k.scores where (i - 1)::int = v::int);
  exception when others then
    destroyed := '{}';
    flags := array_append(flags, 'bad_verdict');
  end;
  pct := case when n_scoring = 0 then 0 else ceil(cardinality(destroyed) * 100.0 / n_scoring)::int end;
  stars := (pct >= 50)::int
         + (exists (select 1 from jsonb_array_elements(r.plan) with ordinality as t(x, i)
                    where x ->> 'kind' = 'townhall' and (i - 1)::int = any (destroyed)))::int
         + (cardinality(destroyed) = n_scoring and n_scoring > 0)::int;
  if (p_ref ->> 'stars') is distinct from stars::text or (p_ref ->> 'percent') is distinct from pct::text then
    flags := array_append(flags, 'referee_mismatch');
  end if;
  -- Loot per holder, never past its allotment (a standing Keep pays nothing).
  for l in select x from jsonb_array_elements(p_ref -> 'loot') x loop
    begin
      idx := (l ->> 0)::int;
      g := greatest(coalesce((l ->> 1)::bigint, 0), 0);
      gr := greatest(coalesce((l ->> 2)::bigint, 0), 0);
      e := r.plan -> idx;
      if e is null or idx < 0 then
        flags := array_append(flags, 'loot');
        continue;
      end if;
      if e ->> 'kind' = 'townhall' and not idx = any (destroyed) then
        g := 0;
        gr := 0;
      end if;
      if g > (e ->> 'gold')::bigint or gr > (e ->> 'grain')::bigint then
        flags := array_append(flags, 'loot');
        g := least(g, (e ->> 'gold')::bigint);
        gr := least(gr, (e ->> 'grain')::bigint);
      end if;
      gold := gold + g;
      grain := grain + gr;
    exception when others then
      flags := array_append(flags, 'loot');
    end;
  end loop;
  -- The attacker's daily cap (as pvp_judge): 3 x the per-raid cap of their Keep, rolling 24 h.
  select * into kr from public.pvp_keeps where keep = r.att_keep;
  select coalesce(sum(x.gold), 0), coalesce(sum(x.grain), 0) into earned_g, earned_r
    from public.raids x where x.attacker = r.attacker and x.status = 'done' and x.ended_at > now() - interval '24 hours';
  if gold > greatest(3 * kr.loot_cap - earned_g, 0) or grain > greatest(3 * kr.loot_cap - earned_r, 0) then
    flags := array_append(flags, 'daily');
    gold := least(gold, greatest(3 * kr.loot_cap - earned_g, 0));
    grain := least(grain, greatest(3 * kr.loot_cap - earned_r, 0));
  end if;
  -- Sprung traps: plan indexes of traps, sent on as their building ids.
  begin
    select coalesce(array_agg(distinct (x ->> 'id')::int), '{}') into sprung
      from jsonb_array_elements(r.plan) with ordinality as t(x, i)
      where x ? 'id' and (i - 1)::int in (select v::int from jsonb_array_elements_text(coalesce(p_ref -> 'sprung', '[]')) v);
  exception when others then
    sprung := '{}';
  end;
  -- What the client said, against the verdict.
  begin
    select coalesce(array_agg(distinct v::int order by v::int), '{}') into claimed
      from jsonb_array_elements_text(coalesce(p_result -> 'destroyed', '[]')) v;
  exception when others then
    claimed := null;
  end;
  if claimed is distinct from destroyed or (p_result ->> 'stars') is distinct from stars::text
     or (p_result ->> 'percent') is distinct from pct::text then
    flags := array_append(flags, 'referee_differs');
  end if;
  select coalesce(array_agg(distinct f order by f), '{}') into flags from unnest(flags) f;
  return public.pvp_score(r.id, stars, pct, gold::int, grain::int, destroyed, sprung, j -> 'drops', flags, 'referee');
end;
$$;
