# Dragon Roost (buy the Dragon Knight in the Build store) — plan 2026-12-03 ~19:50
Owner ask: DK bought in the store, walks on the base. Plan agent (read 25388de):
- New Kind::Roost appended (index 20), 3x3, max 1, Keep 4+, ~10,000 gold (NOT Lore: Lore is his only levelling currency; 200 Lore = most of L1-4), instant build. Store row via KINDS/price; procedural 3D look like spawn_chapel; icon/card in screens.rs.
- SAVE 21→22 (Roost && version<22 → None; FROZEN v21 entry). Old clients refuse v22 own saves.
- PvP: leave Roost OUT of pvp::snapshot this phase (SQL 010 refuses unknown kinds → would make Keep4+ bases unmatchable). Phase 2: migration adds roost to pvp kinds BEFORE client emits it. Defending heroes later.
- Wander: reuse troop_look/clip (knight model Idle/Walking_A ×HERO_SCALE) + draw_masons time-based motion; stateless hash per 6 s segment → free tile 1-3 from roost; hidden in raids; taps fall through; Roost card has "hero" action → hero panel; heroes_open = has Roost || DK level>0.
- migrate_v22: Keep4+ or DK>0 with no Roost → place via free_spot/any gap; no gap → keep levels, Roost price 0 while DK>0. Recruit requires Roost.
- Tests: save FROZEN/old_saves_decode, buying (gate/one/gold/recruit), heroes no-roost, pvp snapshot excludes roost, wander tiles never under buildings + deterministic.
- Referee SOURCE_HASH changes → rebuild wasm + redeploy raid-check.
