# Clash numbers: buildings and economy (Town Hall 1-8)

Owner decision (2026-12-01): "learn everything you can from the Clash wiki, implement those numbers exactly, we'll change them later."
This file is the buildings + economy half of that spec. Troops, defences, traps, combat and PvP are in the other helper's file; they are not repeated here.

How this was made: the Clash of Clans fandom wiki, read through its MediaWiki API (`api.php?action=parse&prop=wikitext|revid`) on 2026-12-01. Every table names its page, the revision id and that revision's date. Numbers only, written out in our own words. Nothing copied from the game's art or text.

Reading the tables
- "TH" = the Town Hall level a row needs. In Clash a building level can run ahead of the Town Hall level (Gold Mine level 8 at TH4). Ours today never lets a building pass the Keep level. See "What changes in our code".
- Times: s / m / h / d. Costs are per level (what reaching that level costs), not cumulative.
- XP column = what that build pays in experience. It is always floor(sqrt(build seconds)) (see section 12).
- TH1-5 are the full spec. TH6-8 follow, with the same columns.

## 0. Names: Clash to Stonehaven

| Clash | Ours | In our game today? |
|---|---|---|
| Town Hall | Keep | yes |
| Builder's Hut / Builder | Mason's Lodge / mason | yes (1 Lodge only) |
| Gold Mine | Mint | yes |
| Elixir Collector | Farm | yes |
| Gold | Gold | yes |
| Elixir | Grain | yes |
| Dark Elixir | (no name yet) | no |
| Gems | Crowns | yes |
| Gold Storage | Treasury | yes |
| Elixir Storage | Granary | yes |
| Barracks | Barracks | yes |
| Army Camp | Muster Ground | yes |
| Laboratory | Scholar's Hall | no (planned Keep 3) |
| Spell Factory | Chapel | yes, Keep 5 (Keep 2-5 pack piece 5; Lightning is our Thunderbolt) |
| Hero Hall | Champion's Hall | no (planned Keep 4) |
| Wall | Wall | no (planned Keep 2) |
| Clan Castle | (no name yet) | no |
| Dark Elixir Drill / Storage | (no name yet) | no |
| Dark Barracks, Dark Spell Factory, Blacksmith, Squad Barracks | (no name yet) | no |
| Obstacles (trees, rocks, Gem Box) | (no name yet) | no |
| Experience level | (none) | no |
| Cannon / Archer Tower / Mortar / Wizard Tower | Ballista / Watchtower / Trebuchet / Mage Tower | in the combat file |

## 1. Town Hall (our Keep)

Source: https://clashofclans.fandom.com/wiki/Town_Hall rev 626898 (2026-11-28). Size 4x4. One allowed. Costs Gold.

| TH | HP | Cost (Gold) | Time | XP | Own storage, each of Gold and Elixir | Max Gold/Elixir incl. storages | Own Dark Elixir | Buildings allowed* | Traps allowed |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 400 | - | - | - | 1,000 | 2,500 | - | 13 | 0 |
| 2 | 800 | 1,000 | 10s | 3 | 2,500 | 8,500 | - | 17 | 0 |
| 3 | 1,600 | 4,000 | 30m | 42 | 10,000 | 100,000 | - | 25 | 2 |
| 4 | 2,000 | 25,000 | 3h | 103 | 50,000 | 500,000 | - | 29 | 4 |
| 5 | 2,400 | 150,000 | 6h | 146 | 100,000 | 1,000,000 | - | 36 | 8 |
| 6 | 2,800 | 500,000 | 12h | 207 | 300,000 | 2,000,000 | - | 42 | 11 |
| 7 | 3,300 | 1,000,000 | 18h | 254 | 500,000 | 4,000,000 | 2,500 (20,000 incl. storage) | 54 | 15 |
| 8 | 3,900 | 2,000,000 | 1d | 293 | 750,000 | 6,000,000 | 5,000 (80,000 incl. storage) | 65 | 23 |

*Includes the Town Hall and all five Builder's Huts; walls and traps not counted.

What each TH adds (from the page's own count notes):
- TH2: +1 Cannon, +1 Archer Tower, +1 Gold Mine, +1 Elixir Collector
- TH3: +1 Mortar, +1 Gold Mine, +1 Elixir Collector, +1 Gold Storage, +1 Elixir Storage, +1 Army Camp, +1 Laboratory, +1 Clan Castle; 2 Bombs
- TH4: +1 Archer Tower, +1 Air Defense, +1 Gold Mine, +1 Elixir Collector; 2 Spring Traps
- TH5: +1 Cannon, +1 Archer Tower, +1 Wizard Tower, +1 Gold Mine, +1 Elixir Collector, +1 Army Camp, +1 Spell Factory; +2 Bombs, +2 Air Bombs
- TH6: +1 Mortar, +1 Wizard Tower, +1 Air Defense, +1 Air Sweeper, +1 Gold Mine, +1 Elixir Collector; +2 Spring Traps, +1 Giant Bomb
- TH7: +2 Cannons, +1 Archer Tower, +1 Mortar, +1 Air Defense, +2 Hidden Teslas, +1 Dark Elixir Storage, +1 Dark Elixir Drill, +1 Army Camp, +1 Dark Barracks, +1 Hero Hall (the Hero Hall itself is a TH4 building on its own page; see 9)
- TH8: +1 Archer Tower, +1 Mortar, +1 Wizard Tower, +1 Hidden Tesla, +1 Bomb Tower, +1 Gold Storage, +1 Elixir Storage, +1 Dark Elixir Drill, +1 Dark Spell Factory, +1 Blacksmith, +1 Squad Barracks

Town Hall rules
- Upgrade gate: every building the current TH allows must be placed (not maxed). Exceptions: Builder's Huts (gem-bought) and the Clan Castle rebuild. From TH8 on, the Hero Hall must also be at its max level.
- The Town Hall's own Gold/Elixir counts as a storage but can only be looted if the Town Hall is destroyed (section 13).
- Upgrade bonus: reaching TH4, 5 or 6 gives 3 days of boosts on next login (all collectors 2x, troops and spells at the TH's max level, 4x star bonus); TH7-9 give 4 days. A second upgrade during a boost extends it.
- Conflict to know about: the owner's tutorial recording (artifacts/research/clash-tutorial-video.md, 2:12) shows the TH2 confirm window as "Storage 1000 -> 1500". The wiki says 2,500. The wiki number is used here.

## 2. Builders (Builder's Hut = our Mason's Lodge)

Source: https://clashofclans.fandom.com/wiki/Builder%27s_Hut rev 626797 (2026-11-26). Size 2x2. HP 250 at level 1. Not upgradable before TH14.

| Hut | Price | Notes |
|---|---|---|
| 1st | none | already standing at the start |
| 2nd | free | built during the tutorial |
| 3rd | 500 Gems | |
| 4th | 1,000 Gems | |
| 5th | 2,000 Gems | |

- Up to 5 huts are allowed from TH1 on. Each hut holds one builder; every builder lives in a hut (no hut-less builder).
- All five together cost 3,500 Gems; a new player starts with 250.
- Builders are needed for buildings, walls and heroes, not for traps or decorations. Clan Castle rebuild needs no builder.
- Huts never block a Town Hall upgrade.
- Cancelling an upgrade refunds 50% (Obstacles page; obstacle removal refunds 100%).

## 3. Gold Mine (our Mint) and Elixir Collector (our Farm)

Sources: https://clashofclans.fandom.com/wiki/Gold_Mine/Home_Village rev 626636 (2026-11-19); https://clashofclans.fandom.com/wiki/Elixir_Collector/Home_Village rev 626637 (2026-11-19). The two tables are identical. Mine paid in Elixir, Collector paid in Gold. Size 3x3.

Count per TH (each): TH1 1, TH2 2, TH3 3, TH4 4, TH5 5, TH6 6, TH7 6, TH8 6 (7th at TH9).

| Lvl | Per hour | Holds | Fills in | HP | Gem boost cost | Cost | Time | XP | TH |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 200 | 1,000 | 5h | 75 | - | 150 | 5s | 2 | 1 |
| 2 | 400 | 2,000 | 5h | 150 | - | 300 | 15s | 3 | 1 |
| 3 | 600 | 3,000 | 5h | 300 | - | 700 | 1m | 7 | 2 |
| 4 | 800 | 5,000 | 6h 15m | 400 | - | 1,400 | 2m | 10 | 2 |
| 5 | 1,000 | 10,000 | 10h | 500 | 4 | 3,000 | 5m | 17 | 3 |
| 6 | 1,300 | 20,000 | 15h 23m | 550 | 5 | 7,000 | 15m | 30 | 3 |
| 7 | 1,600 | 30,000 | 18h 45m | 600 | 6 | 14,000 | 30m | 42 | 4 |
| 8 | 1,900 | 50,000 | 26h 19m | 660 | 7 | 28,000 | 1h | 60 | 4 |
| 9 | 2,200 | 75,000 | 34h 5m | 720 | 8 | 56,000 | 1h 30m | 73 | 5 |
| 10 | 2,800 | 100,000 | 35h 43m | 780 | 9 | 75,000 | 2h | 84 | 5 |
| 11 | 3,500 | 150,000 | 42h 51m | 860 | 10 | 85,000 | 3h | 103 | 7 |
| 12 | 4,200 | 200,000 | 47h 37m | 960 | 10 | 170,000 | 4h | 120 | 8 |

Highest level by TH: TH1 2, TH2 4, TH3 6, TH4 8, TH5 10, TH6 10, TH7 11, TH8 12.

Boost and collecting rules
- Gem boost: level 5 and up only; doubles that building's rate for 1 day. A Resource Potion doubles all collectors (usable on any level if one collector is level 5+). Upgrading a boosted collector ends its boost.
- Tapping one mine collects from all mines at once (since 2017).
- A collector does not produce while it is being upgraded.
- Attackers can take 50% of what is uncollected (section 13).

## 4. Gold Storage (our Treasury) and Elixir Storage (our Granary)

Sources: https://clashofclans.fandom.com/wiki/Gold_Storage/Home_Village rev 626625 (2026-11-19); https://clashofclans.fandom.com/wiki/Elixir_Storage/Home_Village rev 626675 (2026-11-21). Identical tables. Gold Storage paid in Elixir, Elixir Storage paid in Gold. Size 3x3.

Count per TH (each): TH1 1, TH2 1, TH3-7 2, TH8 3 (4th at TH9).

| Lvl | Holds | HP | Cost | Time | XP | TH |
|---|---|---|---|---|---|---|
| 1 | 1,500 | 150 | 300 | 10s | 3 | 1 |
| 2 | 3,000 | 300 | 750 | 2m | 10 | 2 |
| 3 | 6,000 | 450 | 1,500 | 5m | 17 | 2 |
| 4 | 12,000 | 600 | 3,000 | 15m | 30 | 3 |
| 5 | 25,000 | 800 | 6,000 | 30m | 42 | 3 |
| 6 | 45,000 | 1,000 | 12,000 | 1h | 60 | 3 |
| 7 | 100,000 | 1,250 | 25,000 | 2h | 84 | 4 |
| 8 | 225,000 | 1,500 | 50,000 | 3h | 103 | 4 |
| 9 | 450,000 | 1,700 | 100,000 | 4h | 120 | 5 |
| 10 | 850,000 | 1,900 | 250,000 | 5h | 134 | 6 |
| 11 | 1,750,000 | 2,100 | 500,000 | 6h | 146 | 7 |

Highest level by TH: TH1 1, TH2 3, TH3 6, TH4 8, TH5 9, TH6 10, TH7 11, TH8 11 (level 12 needs TH11).

## 5. Dark Elixir Drill and Dark Elixir Storage (TH7+, not in our game)

Sources: https://clashofclans.fandom.com/wiki/Dark_Elixir_Drill rev 626785 (2026-11-26); https://clashofclans.fandom.com/wiki/Dark_Elixir_Storage rev 626678 (2026-11-21). Both paid in Elixir, size 3x3.

Drill count: TH7 1, TH8 2. Max level TH7-8: 3.

| Drill lvl | Per hour | Holds | Fills in | HP | Gem boost | Cost | Time | XP | TH |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 20 | 160 | 8h | 800 | 7 | 180,000 | 4h | 120 | 7 |
| 2 | 30 | 300 | 10h | 860 | 10 | 270,000 | 6h | 146 | 7 |
| 3 | 45 | 540 | 12h | 920 | 15 | 540,000 | 12h | 207 | 7 |

Storage count: 1 from TH7. Max level TH7 2, TH8 4.

| Storage lvl | Holds | HP | Cost | Time | XP | TH |
|---|---|---|---|---|---|---|
| 1 | 10,000 | 2,000 | 250,000 | 8h | 169 | 7 |
| 2 | 17,500 | 2,200 | 500,000 | 16h | 240 | 7 |
| 3 | 40,000 | 2,400 | 1,000,000 | 1d | 293 | 8 |
| 4 | 75,000 | 2,600 | 1,500,000 | 1d 12h | 360 | 8 |

Attackers can take 75% of a drill's uncollected Dark Elixir.

## 6. Barracks

Source: https://clashofclans.fandom.com/wiki/Barracks rev 626620 (2026-11-19). Paid in Elixir. Size 3x3. One at every TH. Troop training is instant and free since March 2025 ("Clash Anytime"); the Barracks level only unlocks troops.

| Lvl | Unlocks | HP | Cost | Time | XP | TH |
|---|---|---|---|---|---|---|
| 1 | Barbarian | 100 | 100 | 10s | 3 | 1 |
| 2 | Archer | 200 | 500 | 15s | 3 | 1 |
| 3 | Giant | 250 | 2,500 | 2m | 10 | 1 |
| 4 | Goblin | 300 | 5,000 | 30m | 42 | 2 |
| 5 | Wall Breaker | 360 | 20,000 | 2h | 84 | 3 |
| 6 | Balloon | 420 | 120,000 | 4h | 120 | 4 |
| 7 | Wizard | 500 | 270,000 | 6h | 146 | 5 |
| 8 | Healer | 575 | 600,000 | 12h | 207 | 6 |
| 9 | Dragon | 650 | 1,000,000 | 1d | 293 | 7 |
| 10 | P.E.K.K.A | 730 | 1,400,000 | 1d 12h | 360 | 8 |

Highest level by TH: TH1 3, TH2 4, TH3 5, TH4 6, TH5 7, TH6 8, TH7 9, TH8 10. Which of our troops maps to which Clash troop is in the combat file.

## 7. Army Camp (our Muster Ground)

Source: https://clashofclans.fandom.com/wiki/Army_Camp/Home_Village rev 626619 (2026-11-19). Paid in Elixir. Size 4x4.

Count: TH1-2 1, TH3-4 2, TH5-6 3, TH7-8 4.

| Lvl | Housing | HP | Cost | Time | XP | TH |
|---|---|---|---|---|---|---|
| 1 | 20 | 100 | 200 | 1m | 7 | 1 |
| 2 | 30 | 150 | 2,000 | 5m | 17 | 2 |
| 3 | 35 | 200 | 10,000 | 30m | 42 | 3 |
| 4 | 40 | 250 | 100,000 | 2h | 84 | 4 |
| 5 | 45 | 300 | 250,000 | 6h | 146 | 5 |
| 6 | 50 | 330 | 500,000 | 12h | 207 | 6 |

Highest level by TH: 1, 2, 3, 4, 5, 6, 6, 6 (level 7 needs TH9). Total housing at max: TH1 20, TH2 30, TH3 70, TH4 80, TH5 135, TH6 150, TH7 200, TH8 200.

## 8. Laboratory (our Scholar's Hall) and research

Source: https://clashofclans.fandom.com/wiki/Laboratory rev 626315 (2026-11-16). Paid in Elixir. Size 3x3. One from TH3. One research at a time.

| Lvl | HP | Cost | Time | XP | TH |
|---|---|---|---|---|---|
| 1 | 500 | 5,000 | 1m | 7 | 3 |
| 2 | 550 | 25,000 | 30m | 42 | 4 |
| 3 | 600 | 50,000 | 2h | 84 | 5 |
| 4 | 650 | 100,000 | 4h | 120 | 6 |
| 5 | 700 | 200,000 | 8h | 169 | 7 |
| 6 | 750 | 400,000 | 16h | 240 | 8 |

Research reachable by TH8 (Lab 1-6). Each cell = cost / time / Lab level needed. Elixir troops and spells cost Elixir; dark troops and dark spells cost Dark Elixir. Level 1 of every troop needs no research.

| Troop / spell | Lvl 2 | Lvl 3 | Lvl 4 | Lvl 5 |
|---|---|---|---|---|
| Barbarian | 10,000 / 30m / 1 | 50,000 / 1h / 3 | 130,000 / 2h / 5 | 300,000 / 4h / 6 |
| Archer | 20,000 / 1h / 1 | 80,000 / 2h / 3 | 200,000 / 3h / 5 | 500,000 / 8h / 6 |
| Goblin | 45,000 / 2h / 1 | 100,000 / 3h / 3 | 500,000 / 6h / 5 | 700,000 / 12h / 6 |
| Giant | 40,000 / 2h / 2 | 150,000 / 4h / 4 | 400,000 / 6h / 5 | 800,000 / 12h / 6 |
| Wall Breaker | 80,000 / 3h / 2 | 200,000 / 4h / 4 | 450,000 / 12h / 5 | 1,000,000 / 16h / 6 |
| Balloon | 100,000 / 4h / 2 | 400,000 / 6h / 4 | 720,000 / 18h / 5 | 1,300,000 / 1d / 6 |
| Wizard | 120,000 / 4h / 3 | 300,000 / 5h / 4 | 600,000 / 12h / 5 | 1,200,000 / 18h / 6 |
| Healer | 450,000 / 12h / 5 | 900,000 / 1d / 6 | - | - |
| Dragon | 1,000,000 / 18h / 5 | 2,000,000 / 1d 12h / 6 | - | - |
| P.E.K.K.A | 600,000 / 12h / 6 | 1,300,000 / 18h / 6 | - | - |
| Lightning Spell | 50,000 / 2h / 1 | 100,000 / 4h / 2 | 200,000 / 6h / 3 | 600,000 / 1d / 6 |
| Healing Spell | 75,000 / 3h / 2 | 150,000 / 6h / 4 | 300,000 / 12h / 5 | 900,000 / 1d / 6 |
| Rage Spell | 400,000 / 6h / 3 | 800,000 / 12h / 4 | 1,000,000 / 1d / 5 | 2,000,000 / 2d / 6 |
| Jump Spell | 1,000,000 / 1d / 5 | - | - | - |
| Minion (DE) | 1,000 / 6h / 5 | 2,500 / 8h / 6 | 5,000 / 12h / 6 | - |
| Hog Rider (DE) | 2,000 / 10h / 5 | 3,500 / 18h / 6 | 5,000 / 1d / 6 | - |
| Valkyrie (DE) | 3,000 / 8h / 6 | - | - | - |
| Golem (DE) | 4,000 / 16h / 6 | - | - | - |
| Poison Spell (DE) | 5,000 / 6h / 6 | - | - | - |
| Earthquake Spell (DE) | 6,000 / 12h / 6 | - | - | - |

Sources (all fetched 2026-12-01): Barbarian/Home_Village rev 626269 (2026-11-16), Archer 626270 (2026-11-16), Giant 626271 (2026-11-16), Goblin 626272 (2026-11-16), Wall_Breaker 626721 (2026-11-21), Balloon 626276 (2026-11-16), Wizard 626287 (2026-11-16), Healer 626694 (2026-11-21), Dragon 626290 (2026-11-16), P.E.K.K.A 626291 (2026-11-16), Minion 626708 (2026-11-21), Hog_Rider 626681 (2026-11-21), Valkyrie 626712 (2026-11-21), Golem 626676 (2026-11-21), Lightning_Spell/Home_Village 626764 (2026-11-25), Healing_Spell/Home_Village 626762 (2026-11-25), Rage_Spell/Home_Village 626432 (2026-11-17), Jump_Spell/Home_Village 626421 (2026-11-17), Poison_Spell 626766 (2026-11-25), Earthquake_Spell 626760 (2026-11-25). All under https://clashofclans.fandom.com/wiki/. Freeze and Haste need Lab 7+ for any upgrade.

Our draft (PROGRESSION-DRAFT.md, owner decision 2) already says research costs Gold/Grain, not Knowledge.

## 9. Other army buildings

| Building (ours) | Source | Size | Count | Lvl: cost (resource) / time / HP / XP / TH |
|---|---|---|---|---|
| Spell Factory (Chapel) | https://clashofclans.fandom.com/wiki/Spell_Factory rev 626592 (2026-11-19) | 3x3 | 1 from TH5 | L1 Lightning, 2 spell space: 150,000 Elixir / 6h / 425 / 146 / TH5. L2 Healing, 4 space: 300,000 / 12h / 470 / 207 / TH6. L3 Rage, 6 space: 600,000 / 1d / 520 / 293 / TH7. (L4 needs TH9.) |
| Hero Hall (Champion's Hall) | https://clashofclans.fandom.com/wiki/Hero_Hall rev 626892 (2026-11-27) | 4x4 | 1 from TH4 | L1 Barbarian King, 1 slot, hero levels up to 10: 30,000 Elixir / 1h / 800 / 60 / TH4. L2 Archer Queen, hero levels up to 20/10: 1,600,000 / 2d / 1,600 / 415 / TH8. Must be maxed before TH9. |
| Dark Barracks (none) | https://clashofclans.fandom.com/wiki/Dark_Barracks rev 626754 (2026-11-25) | 3x3 | 1 from TH7 | L1 Minion: 200,000 Elixir / 8h / 500 / 169 / TH7. L2 Hog Rider: 600,000 / 1d / 550 / 293 / TH7. L3 Valkyrie: 1,000,000 / 1d 12h / 600 / 360 / TH8. L4 Golem: 1,600,000 / 2d / 650 / 415 / TH8. |
| Dark Spell Factory (none) | https://clashofclans.fandom.com/wiki/Dark_Spell_Factory rev 626593 (2026-11-19) | 3x3 | 1 from TH8 | L1 Poison: 130,000 Elixir / 6h / 600 / 146 / TH8. L2 Earthquake: 260,000 / 12h / 660 / 207 / TH8. |
| Blacksmith (none) | https://clashofclans.fandom.com/wiki/Blacksmith rev 626621 (2026-11-19) | 3x3 | 1 from TH8 | L1: 600,000 Gold / 12h / 700 / 207 / TH8 (hero equipment; ore system). |
| Squad Barracks (none) | https://clashofclans.fandom.com/wiki/Squad_Barracks rev 626880 (2026-11-27) | 3x3 | 1 from TH8 | L1 Barch Squad: 1,700,000 Elixir / 2d / 500 / 415 / TH8. |

## 10. Clan Castle (not in our game)

Source: https://clashofclans.fandom.com/wiki/Clan_Castle rev 626623 (2026-11-19). Size 3x3. One. Paid in Elixir (the table header; older history lines say Gold).

| Lvl | HP | Troop space | Spell space | Lab cap for donated troops | Cost | Time | XP | TH |
|---|---|---|---|---|---|---|---|---|
| 1 (rebuild ruin) | 600 | 10 | - | 5 | 10,000 | none, no builder | - | 3 (2 only with bought resources) |
| 2 | 1,200 | 15 | - | 6 | 50,000 | 2h | 84 | 4 |
| 3 | 1,800 | 20 | - | 7 | 600,000 | 12h | 207 | 6 |
| 4 | 2,600 | 25 | 1 | 8 | 1,200,000 | 1d | 293 | 8 |

- Every village starts with a ruined Castle surrounded by obstacles; it can't be moved while ruined.
- Creating a clan costs 40,000 Gold. Requests every 10 minutes.
- Donating gives 1 XP per housing space of troops, 5 XP per spell space.
- Not required for the TH upgrade gate.

## 11. Walls

Source: https://clashofclans.fandom.com/wiki/Wall/Home_Village rev 626630 (2026-11-19). Size 1x1. Placing a piece is free; upgrades are instant and need no builder (artifacts/research/clash-th-progression.md). Elixir can pay from level 5. Highest wall level = TH level (from TH2).

Pieces per TH: TH2 25, TH3 50, TH4 75, TH5 100, TH6 125, TH7 175, TH8 225 (our PROGRESSION-DRAFT already matches).

| Lvl | HP | Cost per piece (Gold) | Or Elixir | TH |
|---|---|---|---|---|
| 1 | 100 | free | - | 2 |
| 2 | 200 | 1,000 | - | 2 |
| 3 | 400 | 5,000 | - | 3 |
| 4 | 800 | 10,000 | - | 4 |
| 5 | 1,200 | 20,000 | 20,000 | 5 |
| 6 | 1,800 | 30,000 | 30,000 | 6 |
| 7 | 2,400 | 50,000 | 50,000 | 7 |
| 8 | 3,000 | 75,000 | 75,000 | 8 |

## 12. Obstacles, starting state, gems, XP

### Obstacles (not in our game)
Source: https://clashofclans.fandom.com/wiki/Obstacles/Home_Village rev 626945 (2026-11-30). Removal uses a builder, refunds 100% if cancelled. Vegetation costs Elixir, stones cost Gold (removal-cost column; resource per row follows the game's long-standing rule).

| Obstacle | Size | Removal cost | Time | XP | Respawn weight |
|---|---|---|---|---|---|
| Mushroom | 2x2 | 100 | 10s | 3 | 10% |
| Bush | 2x2 | 250 | 10s | 3 | 20% |
| Trunk (two kinds) | 2x2 | 1,000 | 10s | 3 | 10% each |
| Fallen Trunk | 2x2 | 1,000 | 10s | 3 | 20% |
| Small Tree | 2x2 | 2,000 | 10s | 3 | 20% |
| Medium Tree | 3x3 | 7,500 | 15s | 3 | 5% |
| Large Tree | 3x3 | 10,000 | 15s | 3 | 5% |
| Stone (4 small kinds) | 2x2 | 500 | 10s | 3 | never respawn |
| Stone pillar | 2x2 | 10,000 | 15s | 3 | never respawn |
| Large stone | 3x3 | 20,000 | 15s | 3 | never respawn |
| Gem Box | 2x2 | 1,000 Elixir | 30s | 5 | 1%; gives 25 Gems |

- Gems per obstacle follow fixed repeating cycles (average 2 Gems):
  - obstacles the village started with: 3, 0, 1, 2, 0, 1, 1, 0, 0, 3, 1, 0, 2, 2, 0, 0, 3, 0, 1, 0
  - obstacles that grew back: 6, 0, 4, 5, 1, 3, 2, 0, 0, 5, 1, 0, 3, 4, 0, 0, 5, 0, 1, 0
- Vegetation regrows one item every 8 hours. It needs a 1-tile gap around it and stops at 45 obstacles. Only one Gem Box at a time.
- Seasonal obstacles (Clashmas tree and so on): 25,000 to remove, 30s, give 75,000 + 5 XP.

### Starting state
| Item | Clash | Source |
|---|---|---|
| Gold | 750 | owner's tutorial recording (gold 750 -> 500 after the first 250 Cannon); web-coc catalog also says 750 |
| Elixir | 750 | web-coc `reference/townhall/catalog.json` (production-rates.md); not stated on the wiki |
| Gems | 250 | https://clashofclans.fandom.com/wiki/Gems rev 624225 (2026-07-13) |
| Buildings | TH1, 1 Builder's Hut, 1 Gold Mine (already producing), ruined Clan Castle, obstacles | Builder's Hut page; tutorial recording |
| Tutorial builds | Cannon, 2nd Builder's Hut (free), Elixir Collector, Elixir Storage, Gold Storage, Barracks; tutorial "Finish now" costs 1 gem | tutorial recording |
| First loot | Tutorial raid 500 Gold + 500 Elixir; campaign level 1 "Payback" also 500/500 | Single Player Campaign rev 625835 (2026-11-03) |
| Shield | 3 days at the start | https://clashofclans.fandom.com/wiki/Shield rev 622367 (2026-03-29) |

### Single-player campaign loot (an early Gold source)
Source: https://clashofclans.fandom.com/wiki/Single_Player_Campaign rev 625835 (2026-11-03). One-time loot per level (Gold / Elixir, the TH of the goblin base):
1: 500/500 (TH1); 2: 500/500 (1); 3: 1,500/1,500 (2); 4: 2,500/2,500 (3); 5: 3,000/3,000 (3); 6: 4,000/4,000 (3); 7: 5,000/5,000 (4); 8: 8,000/4,000 (4); 9: 8,000/8,000 (4); 10: 8,000/12,000 (4); 11: 10,000/14,000 (4); 12: 20,000/10,000 (5); 13: 14,000/14,000 (5); 14: 20,000/10,000 (5); 15: 16,000/16,000 (5); 16: 17,000/17,000 (5); 17: 16,000/20,000 (5); 18: 24,000/14,000 (5); 19-26 (TH6): 20k/20k, 15k/30k, 24k/24k, 25k/25k, 30k/30k, 35k/35k, 40k/40k, 45k/45k; 27-31 (TH7): 20k/80k, 60k/60k, 70k/70k, 150k/2k, 80k/80k.

### Gems earned in play (TH1-8 reachable)
Source: https://clashofclans.fandom.com/wiki/Achievements rev 624837 (2026-07-27). Each line is (goal: XP, Gems).
- Bigger & Better (TH level): TH3: 10, 5 · TH5: 100, 10 · TH8: 1,000, 20
- Discover New Troops (Barracks level): 2: 10, 5 · 5: 100, 10
- Bigger Coffers (Gold Storage level): 2: 10, 2 · 5: 100, 5 · 10: 1,000, 10
- Nice and Tidy (obstacles removed): 5: 10, 5 · 50: 100, 10 · 500: 1,000, 20
- Empire Builder (Clan Castle level): 1: 10, 5 · 2: 100, 10 · 4: 1,000, 20
- Gold Grab / Elixir Escapade (looted): 20,000: 10, 5 · 1,000,000: 100, 10
- Get those Goblins! (campaign stars): 10: 10, 5 · 50: 100, 10 · 150: 1,000, 20
- Sweet Victory! (trophies): 75: 10, 5 · 750: 100, 10
- Conqueror (wins): 25: 10, 5 · 250: 100, 10
- Unbreakable (defence wins): 10: 10, 5
- Humiliator (Town Halls destroyed): 10: 10, 5 · 100: 100, 10
- Wall Buster: 10: 10, 5 · 100: 100, 10
- Union Buster (huts destroyed): 25: 10, 5
- Mortar Mauler: 25: 10, 5
- Keep Your Account Safe (link account): 100, 50
- Friend in Need (donations): 100: 10, 5 · 5,000: 100, 25
- Gem Box: 25 per box. Obstacles: 0-6 each (cycles above).

### "Finish now" gem cost
Source: https://clashofclans.fandom.com/wiki/MediaWiki:GemCalculators.js rev 611626 (2025-02-10). It is linear between four anchor points: 1 minute = 1 gem, 1 hour = 20, 1 day = 260, 1 week = 1,000. Any time from 1 second to 246 seconds costs 1 gem. Past that, take the segment the time falls in and compute gems = ceil((seconds + 1 - segment start) x (gem step) / (segment length)) + (gems at segment start) - 1. Past a week, the last segment's slope continues.

| Time left | Clash gems | Ours today (1 Crown per 10 s) |
|---|---|---|
| 10s | 1 | 1 |
| 1m | 1 | 6 |
| 5m | 2 | 30 |
| 15m | 5 | 90 |
| 30m | 10 | 180 |
| 1h | 20 | 360 |
| 3h | 40 | 1,080 |
| 6h | 72 | 2,160 |
| 12h | 134 | 4,320 |
| 1d | 260 | 8,640 |
| 7d | 1,000 | 60,480 |

Buying resources with gems, same formula style (https://clashofclans.fandom.com/wiki/Treasure rev 575062, 2021-05-29): anchors 100 = 1, 1,000 = 5, 10,000 = 25, 100,000 = 125, 1,000,000 = 600, 10,000,000 = 3,000 gems (linear between anchors, rounded to nearest; under 100 = 1 gem). Offers: fill 10%, fill half, fill to max.

### Experience
Source: https://clashofclans.fandom.com/wiki/Experience rev 615259 (2025-06-03).
- Every build, upgrade and obstacle pays XP = floor(sqrt(build time in seconds)). Examples: 10s = 3, 1m = 7, 30m = 42, 1h = 60, 3h = 103, 1d = 293.
- XP to the next player level: level 1 -> 2 needs 30; after that each level needs 50 more than the last (level n -> n+1 needs 50 x (n - 1), up to level 200).
- Also: destroying a Town Hall gives XP equal to its level; achievements give the XP listed above. Player level only unlocks decorations.

## 13. Loot and protection (storages, collectors, Town Hall)

Sources: https://clashofclans.fandom.com/wiki/Multiplayer_Battles rev 625177 (2026-09-01); https://clashofclans.fandom.com/wiki/Template:Loot_Availability rev 619110 (2025-11-24); Shield rev 622367 (2026-03-29). Raid mechanics themselves are in the combat file; this is only what a village can lose.

Storages (the Town Hall counts as a storage too, but only gives its share when destroyed):

| Defender TH | % of stored Gold/Elixir that can be stolen | Cap (all storages together) | Stored amount where the cap starts |
|---|---|---|---|
| 1 | 20% | 500 | 2,500 |
| 2 | 20% | 1,700 | 8,500 |
| 3 | 20% | 20,000 | 100,000 |
| 4 | 20% | 100,000 | 500,000 |
| 5-6 | 20% | 200,000 | 1,000,000 |
| 7 | 18% | 360,000 | 2,000,000 |
| 8 | 16% | 480,000 | 3,000,000 |

- Per storage: lootable = the smaller of (its contents x the %) and (its share of the cap). The share is its contents / all stored x cap, rounded (nearest 10,000; or nearest 1,000 / 100 / 1 for small amounts).
- Dark Elixir: 6% of storage, cap 2,000 at TH7, 2,400 at TH8.
- Collectors: 50% of uncollected Gold/Elixir (drills 75% of Dark Elixir), capped only by what they hold. Collectors don't produce during the battle.
- Gold and Elixir are spread evenly over the storages (3 ways at TH3-7, 4 ways at TH8, counting the Town Hall).
- Town Hall level difference (attacker vs defender) scales all of the above: 4+ higher 200%, 3 higher 175%, 2 higher 150%, 1 higher 120%, same 100%, 1 lower 80%, 2 lower 50%, 3 lower 25%, 4+ lower 5%.
- Protection: losing at least 30% of available loot gives the defender an 8-hour Magic Shield. Gem shields: 1, 2 and 7 days. New players start with a 3-day shield.

## 14. Counts per Town Hall, side by side with ours

Clash numbers from the pages above; ours from `village/logic/src/economy.rs` (`max_count`).

| Building | Clash TH1-8 | Ours Keep 1-8 |
|---|---|---|
| Gold Mine / Mint, Elixir Collector / Farm (each) | 1,2,3,4,5,6,6,6 | 1,2,3,4,5,6,6,7 |
| Gold Storage / Treasury, Elixir Storage / Granary (each) | 1,1,2,2,2,2,2,3 | 1,1,2,2,3,3,4,4 |
| Army Camp / Muster Ground | 1,1,2,2,3,3,4,4 | 1,1,2,2,3,3,4,4 |
| Barracks | 1 | 1 |
| Builder's Hut / Mason's Lodge | 5 (1 start + 1 free + 3 gem) | 1 (500 Gold), plus 1 built-in mason |
| Laboratory / Scholar's Hall | 0,0,1,1,1,1,1,1 | none |
| Spell Factory / Chapel | from TH5 | none |
| Hero Hall / Champion's Hall | from TH4 | none |
| Clan Castle | from TH3 | none |
| Dark Elixir Drill | TH7 1, TH8 2 | none |
| Dark Elixir Storage, Dark Barracks | from TH7 | none |
| Walls | 0,25,50,75,100,125,175,225 | none |

Highest level allowed per TH (Clash): Mine/Collector 2,4,6,8,10,10,11,12 · Storages 1,3,6,8,9,10,11,11 · Barracks 3,4,5,6,7,8,9,10 · Army Camp 1,2,3,4,5,6,6,6 · Laboratory -,-,1,2,3,4,5,6 · Spell Factory -,-,-,-,1,2,3,3 · Clan Castle -,-,1,2,2,3,3,4 · Walls -,2,3,4,5,6,7,8. Ours: every building's level is at most the Keep level, max 8.

## What changes in our code

All in `village/logic/src/economy.rs` unless noted. "SAVE" = a number that `valid()`, `decode` or `clamp` reads, so per village/CLAUDE.md it needs a SAVE_CONTRACT bump (6 -> 7), a step in `Town::migrate`, and the v6 frozen string added to `FROZEN` in `logic/tests/save.rs`. "Plain" = no bump.

Constants
- `START_GOLD` 500 -> 750. SAVE (`valid` and `clamp` use it as the cap floor).
- `START_ELIXIR` 750 -> 750. No change.
- `START_GEMS` 50 -> 250. Plain (only `Town::new` reads it).
- `KEEP_TRICKLE_PER_HOUR` 60 -> 0 or removed (Clash has no Town Hall trickle). Plain. But `never_stuck` and the "never stuck" guarantee rely on it, so removing it is a design change, not just a number.
- `GEM_SECONDS` (linear 1 Crown per 10 s) -> the Clash piecewise curve in section 12 (an hour goes from 360 Crowns to 20). It is a function change in `skip_cost`. Plain. `KNOWLEDGE_SECONDS` is ours only; it has no Clash equivalent.
- `MAX_LEVEL` 8 -> per-kind maximums: Mint/Farm 12, Treasury/Granary 11, Barracks 10, Muster Ground 6, Keep 8. SAVE (`max_level` is read by `valid` and `clamp`). Every 8-long table below also has to grow.
- `RATE_PER_HOUR` [250,320,400,500,900,1200,1500,1900] -> [200,400,600,800,1000,1300,1600,1900,2200,2800,3500,4200]. SAVE (the hold is derived from it and `valid` checks `banked_milli` against it).
- `HOLD_HOURS` (10 h at every level) -> replaced by an explicit holds table [1000,2000,3000,5000,10000,20000,30000,50000,75000,100000,150000,200000]. SAVE. Clash holds are 5 h to 47.6 h, so `balance.rs every_mine_and_collector_holds_2_to_12_hours` must change.
- `MINE_COST` [150,300,700,1400,3000,6000,12000,24000] -> [150,300,700,1400,3000,7000,14000,28000,56000,75000,85000,170000]. Plain.
- `STORE_COST` [300,600,1200,3000,8000,20000,50000,100000] -> [300,750,1500,3000,6000,12000,25000,50000,100000,250000,500000]. Plain.
- `STORE_HOLDS` [1500,3000,6000,12000,30000,70000,160000,350000] -> [1500,3000,6000,12000,25000,45000,100000,225000,450000,850000,1750000]. SAVE (caps; `valid` checks gold/grain against `caps()`, and `clamp` trims to them).
- `CHEST_PAY`, `POWER_HOURS_MAX`, `QUEUE_CHEST`: ours only (study rewards). No Clash equivalent. The closest Clash things are the gem boost (2x for 1 day, L5+) and the TH4+ upgrade boost (2x for 3 days).

Tables inside `impl Kind`
- `cost(TownHall)` [0,1000,3000,8000,20000,50000,120000,300000] -> [0,1000,4000,25000,150000,500000,1000000,2000000]. Plain.
- `build_secs(TownHall)` [0,60,600,1800,3600,7200,14400,28800] -> [0,10,1800,10800,21600,43200,64800,86400]. Plain.
- `build_secs` Mint/Farm [10,30,60,300,...] -> [5,15,60,120,300,900,1800,3600,5400,7200,10800,14400]; storages -> [10,120,300,900,1800,3600,7200,10800,14400,18000,21600]. Plain.
- `cost`/`build_secs` Barracks: split from Muster Ground (today they share times). Barracks [100,500,2500,5000,20000,120000,270000,600000,1000000,1400000] Elixir, times [10,15,120,1800,7200,14400,21600,43200,86400,129600]. Muster Ground [200,2000,10000,100000,250000,500000] Elixir, times [60,300,1800,7200,21600,43200]. Plain.
- `cost(BuilderHut)` 500 Gold -> 2nd free, then 500 / 1,000 / 2,000 Crowns (a new price per count, paid in Crowns). Plain. `max_count(BuilderHut)` 1 -> 5. SAVE (`valid` reads `max_count(MAX_LEVEL)`). `builders()` is `1 + huts` today; in Clash every builder needs a hut, so a new village should start with one Lodge standing. Old villages then need a migration step that adds one.
- `holds(TownHall)` [1000,2000,3000,5000,10000,20000,40000,80000] -> [1000,2500,10000,50000,100000,300000,500000,750000]. SAVE.
- `housing(ArmyCamp)` [20,24,28,32,36,40,45,50] -> [20,30,35,40,45,50]. SAVE. It only goes up at every level, so no old army becomes over-housed.
- `max_count` Mint/Farm [1,2,3,4,5,6,6,7] -> [1,2,3,4,5,6,6,6]. Treasury/Granary [1,1,2,2,3,3,4,4] -> [1,1,2,2,2,2,2,3]. SAVE. Both shrink: `valid` only checks `max_count(MAX_LEVEL)`, so a Keep 8 village with 7 Mints or 4 Treasuries would stop being valid. The migration has to remove the extras (and refund them?). That is the owner's call.
- `max_count(ArmyCamp)`, `size()` for every kind: already equal to Clash (Keep and Muster Ground 4x4, Lodge 2x2, the rest 3x3). No change.
- `Troop::barracks_level`: Clash unlocks one troop per Barracks level (table in 6). Plain. Troop numbers belong to the combat file.

Rules
- "No building above the Keep level" (`can_upgrade`, plus the `b.level <= th` checks in `valid` and `clamp`) -> a per-kind, per-level "TH required" table (the TH column in sections 3-8). SAVE (`valid`/`clamp`). This is the biggest change: Clash lets a TH1 village have Mint 2, Barracks 3.
- Keep upgrade gate "every allowed building placed" (`can_upgrade` for the Keep): new check. Plain.
- `Town::new`: Clash starts with the TH, one hut, one Gold Mine, 750/750/250, and no Elixir Collector (the tutorial builds it). Ours starts with Keep + Mint + Farm. Plain, unless START numbers change (see above).

New things Clash has that we don't (each one adds save fields, so it needs a format change and a SAVE bump when it ships): Scholar's Hall + research levels, Walls, Clan Castle, Chapel, Champion's Hall, obstacles with gem cycles and regrowth, player XP and level, achievements, gem resource purchase, shields and loot-protection rules (with PvP). New `Kind`s must go at the end of the enum (economy.rs comment: saves store a kind's position).

Tests that pin today's numbers (from production-rates.md and clash-early-times.md; not re-run for this doc): `sim.rs` production/collect/timer tests (Mint 250/h, 10 s build, 2,500 hold), `balance.rs every_mine_and_collector_holds_2_to_12_hours` and `seven_day_sim` (day-7 Keep 5-7: with Clash Keep costs of 25k/150k/500k/1M/2M that bar would very likely fail), `never_stuck.rs` (trickle, Mint shop cost 150), `save.rs old_saves_decode`.
