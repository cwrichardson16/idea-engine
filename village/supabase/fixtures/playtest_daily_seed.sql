-- Seeded fake data for proving public.playtest_daily (ROADMAP step 4): 3 fake
-- players x 7 Anki days (20000-20008). Ids start 5eed0000; delete with
-- playtest_daily_unseed.sql. Expected view rows: playtest_daily_expected.json.
insert into auth.users (id, email, aud, role) values
  ('5eed0000-0000-4000-8000-000000000001', 'seed-a@players.grandrounds.invalid', 'authenticated', 'authenticated'),
  ('5eed0000-0000-4000-8000-000000000002', 'seed-b@players.grandrounds.invalid', 'authenticated', 'authenticated'),
  ('5eed0000-0000-4000-8000-000000000003', 'seed-c@players.grandrounds.invalid', 'authenticated', 'authenticated');
insert into public.players (id) values
  ('5eed0000-0000-4000-8000-000000000001'), ('5eed0000-0000-4000-8000-000000000002'), ('5eed0000-0000-4000-8000-000000000003');
-- A: every day 20000-20006; 100 raw reviews / 30 raw min / 25 credited min a day; queue cleared on even days.
-- Baseline: 15 days of 20 min/60 reviews and 15 of 40 min/80 reviews -> medians 30 min, 70 reviews.
insert into public.visits (player_id, day) select '5eed0000-0000-4000-8000-000000000001', d from generate_series(20000, 20006) d;
insert into public.anki_days (player_id, day, raw_reviews, raw_ms, credited_reviews, earned_ms, released_ms, credited_ms, cleared)
  select '5eed0000-0000-4000-8000-000000000001', d, 100, 1800000, 90, 1500000, 1500000, 1500000, d % 2 = 0 from generate_series(20000, 20006) d;
insert into public.anki_links (player_id, paired_ms, pair_day, utc_offset_min, rollover_hour, baseline)
  select '5eed0000-0000-4000-8000-000000000001', 1728000000000, 20000, 0, 4,
         jsonb_object_agg(d::text, case when d < 19985 then '{"reviews":60,"seconds":1200}'::jsonb else '{"reviews":80,"seconds":2400}'::jsonb end)
  from generate_series(19970, 19999) d;
-- B: visits D1 and D2 only (20000, 20001); studied without opening the game on 20003 (10 raw min, 40 reviews, 0 credited); no link.
insert into public.visits (player_id, day) values ('5eed0000-0000-4000-8000-000000000002', 20000), ('5eed0000-0000-4000-8000-000000000002', 20001);
insert into public.anki_days (player_id, day, raw_reviews, raw_ms) values ('5eed0000-0000-4000-8000-000000000002', 20003, 40, 600000);
-- C: first visit 20002 (D1), back on D2 (20003) and D7 (20008); studied 20002: 150 raw reviews / 45 raw min / 40 credited min, cleared.
-- Baseline: 20 zero days and 10 days of 10 min/40 reviews -> medians 0 min, 0 reviews (zero days count).
insert into public.visits (player_id, day) values
  ('5eed0000-0000-4000-8000-000000000003', 20002), ('5eed0000-0000-4000-8000-000000000003', 20003), ('5eed0000-0000-4000-8000-000000000003', 20008);
insert into public.anki_days (player_id, day, raw_reviews, raw_ms, credited_reviews, earned_ms, released_ms, credited_ms, cleared)
  values ('5eed0000-0000-4000-8000-000000000003', 20002, 150, 2700000, 140, 2400000, 2400000, 2400000, true);
insert into public.anki_links (player_id, paired_ms, pair_day, utc_offset_min, rollover_hour, baseline)
  select '5eed0000-0000-4000-8000-000000000003', 1728172800000, 20002, 0, 4,
         jsonb_object_agg(d::text, case when d < 19992 then '{"reviews":0,"seconds":0}'::jsonb else '{"reviews":40,"seconds":600}'::jsonb end)
  from generate_series(19972, 20001) d;
