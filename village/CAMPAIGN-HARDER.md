# Harder single-player camps: Clash's real bases, the caps, and a 42-camp plan

Written 2026-12-01. Read-only research for the game writer; no code was changed.

Owner feedback: the camps feel far too easy and bare ("where are the walls, where are the new different stuff"). Agreed direction: each camp matches its recommended Keep, walls from camp 2, defences near what that Keep allows, traps from camp 4, something new every 2 to 3 camps. Loot and names stay as they are.

**Sources** (all fetched 2026-12-01 through the wiki's API, raw wikitext)
- Town Hall page: https://clashofclans.fandom.com/wiki/Town_Hall (redirects to Town_Hall/Home_Village), revision 626898, 2026-11-28. Tables "Resource Buildings", "Army Buildings and Heroes", "Defensive Buildings and Traps" and the per-TH totals (with the editors' per-level comments).
- Single Player Campaign: https://clashofclans.fandom.com/wiki/Single_Player_Campaign, revision 625835, 2026-11-03 (per-level text, the Goblin Hut / Goblin Hall stats).
- Level screenshots on that page (wiki uploads from 2016, still the current layouts): Goblin Outpost, Cannonball Run, Gold Rush, Gobbotown, Megablaster, Fikova, Gobbo Campus. Looked at directly; they are kept only in the session scratchpad, not in the repo.
- Barracks, Dark Barracks, Spell Factory, Dark Spell Factory, Hero Hall, Squad Barracks pages, as already cited in `village/CLASH-NUMBERS-ECONOMY.md` sections 6 and 9 (revisions 2026-11-19 to 2026-11-27).
- Defence, trap and wall per-level pages, as cited in `village/CLASH-NUMBERS-COMBAT.md` sections 3 to 5.
- Our code: `village/logic/src/economy.rs` (`max_count`, `max_level_at`, the `*_TOP` and `*_COUNT` tables), `village/logic/src/battle.rs` (`CAMPAIGN`, `walls_of`, `level_defs`, `campaign_plan`).
- Our notes: `village/CLASH-CAMPAIGN.md`, `village/artifacts/research/clash-video3.md` (section 5), `clash-gameplay-video2.md`, `our-game-video-2026-12-01.md`.

---

## 1. Clash buildings per Town Hall 1 to 8

### 1a. Every Clash building: how many you may have at each Town Hall

From the Town Hall page's three "Maximum Number" tables. "-" = not available yet.

| Group | Clash building | TH1 | TH2 | TH3 | TH4 | TH5 | TH6 | TH7 | TH8 | First at |
|---|---|---|---|---|---|---|---|---|---|---|
| Core | Town Hall | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | TH1 |
| Core | Builder's Hut | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | TH1 (1 free at start, 1 more free, 3 bought with gems) |
| Resource | Gold Mine | 1 | 2 | 3 | 4 | 5 | 6 | 6 | 6 | TH1 |
| Resource | Elixir Collector | 1 | 2 | 3 | 4 | 5 | 6 | 6 | 6 | TH1 |
| Resource | Gold Storage | 1 | 1 | 2 | 2 | 2 | 2 | 2 | 3 | TH1 |
| Resource | Elixir Storage | 1 | 1 | 2 | 2 | 2 | 2 | 2 | 3 | TH1 |
| Resource | Dark Elixir Drill | - | - | - | - | - | - | 1 | 2 | TH7 |
| Resource | Dark Elixir Storage | - | - | - | - | - | - | 1 | 1 | TH7 |
| Army | Clan Castle | - | 1 (only with bought Elixir) | 1 | 1 | 1 | 1 | 1 | 1 | TH3 (TH2 in rare cases) |
| Army | Army Camp | 1 | 1 | 2 | 2 | 3 | 3 | 4 | 4 | TH1 |
| Army | Barracks | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | TH1 |
| Army | Laboratory | - | - | 1 | 1 | 1 | 1 | 1 | 1 | TH3 |
| Army | Spell Factory | - | - | - | - | 1 | 1 | 1 | 1 | TH5 |
| Army | Hero Hall | - | - | - | 1 | 1 | 1 | 1 | 1 | TH4 (see note) |
| Army | Dark Barracks | - | - | - | - | - | - | 1 | 1 | TH7 |
| Army | Dark Spell Factory | - | - | - | - | - | - | - | 1 | TH8 |
| Army | Squad Barracks | - | - | - | - | - | - | - | 1 | TH8 |
| Army | Blacksmith | - | - | - | - | - | - | - | 1 | TH8 |
| Army | Workshop | - | - | - | - | - | - | - | - | TH12 |
| Army | Pet House | - | - | - | - | - | - | - | - | TH14 |
| Army | Helper Hut | - | - | - | - | - | - | - | - | TH9 |
| Defence | Cannon | 1 | 2 | 2 | 2 | 3 | 3 | 5 | 5 | TH1 |
| Defence | Archer Tower | - | 1 | 1 | 2 | 3 | 3 | 4 | 5 | TH2 |
| Defence | Mortar | - | - | 1 | 1 | 1 | 2 | 3 | 4 | TH3 |
| Defence | Air Defense | - | - | - | 1 | 1 | 2 | 3 | 3 | TH4 |
| Defence | Wizard Tower | - | - | - | - | 1 | 2 | 2 | 3 | TH5 |
| Defence | Air Sweeper | - | - | - | - | - | 1 | 1 | 1 | TH6 |
| Defence | Hidden Tesla | - | - | - | - | - | - | 2 | 3 | TH7 |
| Defence | Bomb Tower | - | - | - | - | - | - | - | 1 | TH8 |
| Walls | Wall pieces | - | 25 | 50 | 75 | 100 | 125 | 175 | 225 | TH2 |
| Trap | Bomb | - | - | 2 | 2 | 4 | 4 | 6 | 6 | TH3 |
| Trap | Spring Trap | - | - | - | 2 | 2 | 4 | 4 | 6 | TH4 |
| Trap | Air Bomb | - | - | - | - | 2 | 2 | 2 | 4 | TH5 |
| Trap | Giant Bomb | - | - | - | - | - | 1 | 2 | 3 | TH6 |
| Trap | Seeking Air Mine | - | - | - | - | - | - | 1 | 2 | TH7 |
| Trap | Skeleton Trap | - | - | - | - | - | - | - | 2 | TH8 |
| Total | Buildings (incl. Town Hall and 5 huts; no walls or traps) | 13 | 17 | 25 | 29 | 36 | 42 | 54 | 65 | |
| Total | Traps | 0 | 0 | 2 | 4 | 8 | 11 | 15 | 23 | |

Note on the Hero Hall: the page's Army Buildings table gives 1 Hero Hall from TH4, and the Hero Hall page (cited in CLASH-NUMBERS-ECONOMY.md section 9) puts the Barbarian King at Hero Hall level 1, TH4. But the editors' per-level comment on the totals lists "+1 Hero Hall" at TH7, and the TH4 total (29) leaves it out. The table is the newer data (heroes moved down in 2025), so this file uses TH4.

### 1b. The same list against ours (counts per Keep 1 to 8 from `economy.rs` `max_count`)

| Clash building | Ours | Our count, Keep 1 to 8 | Same as Clash? | Missing? |
|---|---|---|---|---|
| Town Hall | Keep | 1 each | yes | |
| Builder's Hut | Mason's Lodge | 5 at every Keep (`LODGE_CROWNS`: 2 free, then 500 / 1,000 / 2,000 Crowns) | yes | |
| Gold Mine | Mint | 1, 2, 3, 4, 5, 6, 6, 6 | yes | |
| Elixir Collector | Farm | 1, 2, 3, 4, 5, 6, 6, 6 | yes | |
| Gold Storage | Treasury | 1, 1, 2, 2, 2, 2, 2, 3 | yes | |
| Elixir Storage | Granary | 1, 1, 2, 2, 2, 2, 2, 3 | yes | |
| Dark Elixir Drill | none | 0 | | **missing** (Keep 7: 1, Keep 8: 2) |
| Dark Elixir Storage | none | 0 | | **missing** (Keep 7+: 1) |
| Clan Castle | none | 0 | | **missing** (Keep 3+: 1) |
| Army Camp | Muster Ground | 1, 1, 2, 2, 3, 3, 4, 4 | yes | |
| Barracks | Barracks | 1 each | yes | |
| Laboratory | Scholar's Hall | 0, 0, 1, 1, 1, 1, 1, 1 | yes | |
| Spell Factory | Chapel | 0, 0, 0, 0, 1, 1, 1, 1 | yes (piece 5) | |
| Hero Hall | Champion's Hall (planned name) | 0 | | **missing** (Keep 4+: 1) |
| Dark Barracks | none | 0 | | **missing** (Keep 7+: 1) |
| Dark Spell Factory | none | 0 | | **missing** (Keep 8: 1) |
| Squad Barracks | none | 0 | | **missing** (Keep 8: 1) |
| Blacksmith | none | 0 | | **missing** (Keep 8: 1) |
| Cannon | Ballista | 1, 2, 2, 2, 3, 3, 5, 5 | yes | |
| Archer Tower | Watchtower | 0, 1, 1, 2, 3, 3, 4, 5 | yes | |
| Mortar | Trebuchet | 0, 0, 1, 1, 1, 2, 3, 4 | yes | |
| Air Defense | Skyguard | 0, 0, 0, 1, 1, 2, 3, 3 | yes (piece 3) | |
| Wizard Tower | Mage Tower (placeholder name) | 0, 0, 0, 0, 1, 2, 2, 3 | yes (piece 4) | |
| Air Sweeper | none | 0 | | **missing** (Keep 6+: 1) |
| Hidden Tesla | Arcane Spire (planned name) | 0 | | **missing** (Keep 7: 2, Keep 8: 3) |
| Bomb Tower | Powder Tower (planned name) | 0 | | **missing** (Keep 8: 1) |
| Wall | Wall | 0, 25, 50, 75, 100, 125, 175, 225 | yes | |
| Bomb | Powder Keg | 0, 0, 2, 2, 4, 4, 6, 6 | yes | |
| Spring Trap | Snare | 0, 0, 0, 2, 2, 4, 4, 6 | yes | |
| Giant Bomb | Great Keg | 0, 0, 0, 0, 0, 1, 2, 3 | yes | |
| Air Bomb | Sky Keg (placeholder name) | 0, 0, 0, 0, 2, 2, 2, 4 | yes (piece 5) | |
| Seeking Air Mine | none | 0 | | **missing** (Keep 7: 1, Keep 8: 2) |
| Skeleton Trap | none | 0 | | **missing** (Keep 8: 2) |

Totals side by side (buildings without walls and traps, then traps):

| | K1 | K2 | K3 | K4 | K5 | K6 | K7 | K8 |
|---|---|---|---|---|---|---|---|---|
| Clash buildings | 13 | 17 | 25 | 29 | 36 | 42 | 54 | 65 |
| Our buildings | 13 | 17 | 24 | 27 | 32 | 35 | 40 | 44 |
| Gap | 0 | 0 | 1 | 2 | 4 | 7 | 14 | 21 |
| Clash traps | 0 | 0 | 2 | 4 | 8 | 11 | 15 | 23 |
| Our traps | 0 | 0 | 2 | 4 | 6 | 9 | 12 | 15 |

In plain words: every building type we have already matches Clash's count exactly. What we lack is whole types. Up to Keep 2 we are identical. From Keep 5 the gap grows fast (Keep 8: 21 buildings and 8 traps short), and most of it is defences and army buildings.

### 1c. Troops, spells and heroes unlocked per Town Hall (Clash) and ours

Clash unlocks one troop per Barracks level. The Barracks' top level per TH is 3, 4, 5, 6, 7, 8, 9, 10.

| TH | Barracks troops | Dark Barracks | Squad Barracks | Spells | Heroes |
|---|---|---|---|---|---|
| 1 | Barbarian, Archer, Giant | - | - | - | - |
| 2 | + Goblin | - | - | - | - |
| 3 | + Wall Breaker | - | - | - | - |
| 4 | + Balloon (first flyer) | - | - | - | Barbarian King (Hero Hall 1) |
| 5 | + Wizard | - | - | Lightning | |
| 6 | + Healer (flyer) | - | - | + Healing | |
| 7 | + Dragon (flyer) | Minion (flyer), Hog Rider | - | + Rage | |
| 8 | + P.E.K.K.A | + Valkyrie, Golem | Barch Squad | + Poison, Earthquake (Dark Spell Factory) | Archer Queen (Hero Hall 2) |

Ours: Spearman (Barbarian), Bowman (Archer) and Lancer (Giant), all unlocked by Barracks levels 1 to 3, all reachable at Keep 1. Nothing new unlocks from Keep 2 to Keep 8. Update (Keep 2-5 pack piece 1, 2026-12-02): the Cutpurse (placeholder name; Clash's Goblin) unlocks at Barracks level 4, Keep 2, with the Goblin's stats, research, resource preference and 2x damage to resource buildings. Update (piece 2, 2026-12-02): the Sapper (placeholder name; Clash's Wall Breaker) unlocks at Barracks level 5, Keep 3: it runs for the nearest wall round a building and blows a gap (40x on walls, 2-tile blast), so the 'no wall-breaking troop' note below holds only for Keep 1-2. Update (piece 3, 2026-12-02): the Balloonist (placeholder name; Clash's Balloon) unlocks at Barracks level 6, Keep 4, the first flyer, and the Skyguard (Clash's Air Defense) is built from Keep 4 (1, 1, 2, 3, 3 at Keep 4 to 8); camps 14+ have real Skyguards where Clash has Air Defenses. Update (piece 4, 2026-12-02): the Wizard (Clash's Wizard) unlocks at Barracks level 7, Keep 5 (ranged fireball, 0.3-tile splash on buildings and walls), and the Mage Tower (Clash's Wizard Tower) is built from Keep 5 (1, 2, 2, 3 at Keep 5 to 8); camps 27, 29, 34-36, 38, 40-42 have real Mage Towers where Clash has Wizard Towers (Trebuchets before). We have no spells, no heroes and **no wall-breaking troop** (Clash gives Wall Breakers at TH3). That last point matters for the plan below: harder walls hit us harder than they hit a Clash player.

---

## 2. What Clash's goblin camps actually look like

What the wiki's screenshots and our recording show (clash-video3.md section 5), for levels 3 to 22:

| Level | What is in it |
|---|---|
| 3 Goblin Outpost | Goblin Hall in the middle. A wooden wall ring broken into two C-shaped halves with door gaps (about 30 pieces). 2 Cannons on soil pads, 1 Goblin Hut, 3 torches on their own soil squares, a broken army-camp pen as decor, rocks and pebbles. A tree line marks the arena's edge. The camp is about 12 tiles across in a 40-tile arena. |
| 6 Cannonball Run | A zig-zag wall hugging the Hall tightly (about 40 pieces), not a square. 3 Cannons inside the bends, 4 huts in pairs, about 10 torches, two storages, single pine trees inside the play area. |
| 8 Gold Rush | An outer wooden ring with two side gates, and a stone (level 2) inner wall that splits the middle into two compartments. Storages in the middle, 4 Cannons at the corners, 2 huts, gold bars and a statue as decor. |
| 12 Gobbotown | A big square wooden ring (about 64 pieces) with a short stone segment. Inside: about 20 Goblin Huts packed round the Hall, 4 storages, 6 Cannons at the corners. "Town" is literal: it is mostly huts. |
| 14 Megablaster | A spiral, maze-like wooden wall with stone pieces guarding the level 8 Cannon. Long corridors lead troops round. 4 huts, 2 storages, Air Defense. |
| 21 Fikova | A compact core packed with defences, 4 huts and a few walls, and a ring of about 20 pine trees that forms a hedge maze. Bushes as decor. |
| 22 Gobbo Campus | Stone walls (higher level) make two compartments: one of 8 huts, one of defences. 3 towers stand outside the walls. |

**What makes them feel like real bases** (and what ours lack):

1. **Compact.** The camp is a dense 10 to 16 tile block in the middle of the arena. Ours spreads a 28-tile square ring (rings 7 and 13), leaves a tile of gap round every building, and puts Mints and Farms out at ring 16. That reads as a few objects on an empty field.
2. **Walls are shapes, not squares.** C-shapes with door gaps, zig-zags, a spiral, compartments split by an inner wall. They are rarely one closed square. Mixed wall levels (wooden level 1 with stone level 2 or 3 segments on the important side) show the player where the strong side is.
3. **Lots of filler.** Goblin Huts (2x2, 250 HP, count toward %) make up a big share of the buildings: 1 at level 3, 4 at levels 6 and 14, about 20 at level 12, 8 at level 22. Our filler is Mints, Farms, a Barracks and Muster Grounds at ring 16, which is fine as a count but they sit far away.
4. **Decor everywhere.** Torches on soil pads, rocks, pine trees, bushes, hay, gold bars, a broken army camp. Trees also shape paths (Fikova). They don't count toward %; they just make the place look lived in.
5. **A headline idea per level.** Each level is built round one thing: "the gauntlet", "the gold in the middle", "the big cannon", "the mortar", "the watchtower", "the bait". The level name says it.
6. **Goblin levels ignore player caps** (level 10 has 26 Bombs; level 17 has an Archer Tower level 10). The owner has chosen the opposite for us: stay at or under the Keep's cap. The plan below follows the owner.

---

## 3. Our caps per Keep (what the plan stays inside)

From `economy.rs` (all equal to Clash, section 1). Level = highest level that Keep allows.

| Keep | Ballista | Watchtower | Trebuchet | Walls (pieces, level) | Powder Keg | Snare | Great Keg | Army space (all Muster Grounds maxed) |
|---|---|---|---|---|---|---|---|---|
| 1 | 1 x L2 | - | - | 0 | - | - | - | 20 |
| 2 | 2 x L3 | 1 x L2 | - | 25, L2 | - | - | - | 30 |
| 3 | 2 x L4 | 1 x L3 | 1 x L1 | 50, L3 | 2 x L2 | - | - | 70 |
| 4 | 2 x L5 | 2 x L4 | 1 x L2 | 75, L4 | 2 x L2 | 2 x L1 | - | 80 |
| 5 | 3 x L6 | 3 x L6 | 1 x L3 | 100, L5 | 4 x L3 | 2 x L1 | - | 135 |
| 6 | 3 x L7 | 3 x L7 | 2 x L4 | 125, L6 | 4 x L3 | 4 x L1 | 1 x L2 | 150 |
| 7 | 5 x L8 | 4 x L8 | 3 x L5 | 175, L7 | 6 x L4 | 4 x L2 | 2 x L2 | 200 |
| 8 | 5 x L10 | 5 x L10 | 4 x L6 | 225, L8 | 6 x L5 | 6 x L3 | 3 x L3 | 200 |

Wall hit points per level: 100, 200, 400, 800, 1,200, 1,800, 2,400, 3,000.

**Today's camps against those caps** (wall pieces worked out from `walls_of`: Ring = 60, Gauntlet = 66, Quarters = 80, Double = 168):
- Camps 1 to 14 are below the cap in defences, often far below: camp 3 has 2 Ballista L1 where Keep 2 allows 2 x L3 plus a Watchtower; camp 11 (Keep 4) has 3 Ballista L4 and no Watchtower, Trebuchet or Snare.
- Their walls are level 1 or 2 (100 to 200 HP) and so are paper, even though there are many pieces. Camp 2 (Keep 1, where the cap is 0) already has a 60-piece ring; camps 4 to 11 have 60 to 168 pieces against caps of 50 to 75.
- Traps: only Kegs until camp 13; no Great Keg until the rule takes over at camp 15.
- From camp 15 on, the rule fills in defences at about 75% to 100% of the cap. So the late camps are less bare than the early ones; the early ones are where the complaint bites.

---

## 4. The plan: all 42 camps

### 4a. Wall shapes (named, with piece counts)

The generator's grid: the Keep covers rings 0 to 1, holders sit in rings 2 to 6, defences in rings 8 to 12, filler outside ring 13. A closed square ring at ring r has 4 x (2r + 1) pieces.

| Shape | Pieces | What it is | In code today? |
|---|---|---|---|
| Open | 0 | no walls | yes |
| Keep Pen | 20 | a ring hugging the Keep (ring 2); holders move out to rings 3 to 6 | new |
| Broken Ring | 44 | the ring-7 square with a 4-tile gap in the middle of each side (Clash's level 3 look: walls you can walk round) | new |
| Short Gauntlet | 50 | ring-5 square with a 2-tile gate (42) plus a 4-long walled lane (8); holders packed into rings 2 to 4 | new (a smaller Gauntlet) |
| Ring | 60 | ring-7 square round the Keep and holders | yes |
| Gauntlet | 66 | Ring with a 2-tile gate and a walled lane, Kegs in the lane | yes |
| Halves | 70 | Ring plus two short walls (5 each) on opposite sides that split the defences into two halves | new (Quarters with 2 spokes) |
| Pen and Broken Ring | 64 | Keep Pen inside a Broken Ring | new (combination) |
| Quarters | 80 | Ring plus four short walls | yes |
| Gauntlet and Pen | 86 | Gauntlet with the Keep in its own pen | new (combination) |
| Twin Gates | 92 | Ring with gates on two opposite sides, a lane at each (Clash's level 23 "bottlenecks"), plus Keep Pen | new |
| Quarters and Pen | 100 | Quarters with the Keep in its own pen | new (combination) |
| Crossroads | 84 | Ring with a gate and lane on all four sides (add a Keep Pen for 104) | new |
| Three Layers | 120 | Keep Pen, Ring, four spokes, plus four 5-piece corner brackets outside the defences | new |
| Double | 168 | Ring plus a ring-13 square round the defences | yes |
| Cells | 164 | Ring, a ring-11 square, and four spokes between them: defences sit in 4 walled cells (Clash's compartments) | new |
| Cells and Pen | 184 | Cells with the Keep in its own pen | new |
| Fortress | 208 | Double plus a Keep Pen and four spokes | new |

"Mixed L5/L6" in the table means: most pieces at the lower level, and the side that guards the strongest defence at the higher one, never above the Keep's top wall level (Clash's wood-plus-stone look). If that is too much work, use the single level.

### 4b. Per-camp table

Notation: "2 x L4" = two at level 4. Traps are Keg / Snare / Great Keg. Loot and names are unchanged. "Cap" columns stay at or under the Keep's caps in section 3, apart from the one exception called out at camp 2.

| # | Name | Keep | Ballista | Watchtower | Trebuchet | Walls: shape, pieces, level | Keg / Snare / Great | What's new here |
|---|---|---|---|---|---|---|---|---|
| 1 | Bandit Camp | 1 | 1 x L1 | - | - | Open, 0 | - | First raid (tutorial, keep it gentle) |
| 2 | Raider Outpost | 1 | 1 x L2 | - | - | Keep Pen, 20, L1 | - | **First walls.** (Keep 1 allows 0 walls; the owner asked for walls from camp 2, so this is the one deliberate exception. Today's Watchtower L1 goes: Keep 1 can't have one.) |
| 3 | Rebel Fort | 2 | 2 x L2 | 1 x L2 | - | Keep Pen, 20, L2 | - | **First Watchtower** (longer range than a Ballista) |
| 4 | Warlord's Citadel | 3 | 2 x L3 | 1 x L3 | - | Broken Ring, 44, L2 | 2 / - / - | **First Powder Kegs**, hidden in the ring's gaps |
| 5 | The Narrow Gate | 3 | 2 x L4 | 1 x L3 | - | Short Gauntlet, 50, L3 | 2 / - / - | First walled lane with Kegs in it; walls now L3 (400 HP) |
| 6 | Ballista Hill | 3 | 2 x L4 | 1 x L3 | 1 x L1 | Broken Ring, 44, L3 | 2 / - / - | **First Trebuchet** (splash, can't hit anything within 4 tiles); full Keep-3 cap |
| 7 | Twin Bolts | 4 | 2 x L4 | 1 x L4 | 1 x L1 | Ring, 60, L3 | 2 / - / - | First fully closed ring: no way in without breaking a wall |
| 8 | Miser's Hoard | 4 | 2 x L5 | 2 x L3 | 1 x L2 | Halves, 70, L3 | 2 / 1 / - | **First Snare** and the second Watchtower; walls split the base in two |
| 9 | Ditch and Rampart | 4 | 2 x L5 | 2 x L4 | 1 x L2 | Gauntlet, 66, L4 | 2 / 2 / - | Walls L4 (800 HP, double camp 8's); Snares at the lane's mouth |
| 10 | Rat's Hollow | 4 | 2 x L5 | 2 x L4 | 1 x L2 | Pen and Broken Ring, 64, L4 | 2 / 2 / - | First Keep in its own pen: two walls between you and the Keep |
| 11 | Ironbrow Hold | 4 | 2 x L5 | 2 x L4 | 1 x L2 | Halves, 70, L4 | 2 / 2 / - | Full Keep-4 cap: the "boss" of Fenreach |
| 12 | Mudbury | 5 | 3 x L5 | 2 x L5 | 1 x L2 | Ring, 60, L4 (+ Keep Pen 20 = 80) | 3 / 1 / - | Third Ballista; a crowd of filler buildings (Clash's Gobbotown is mostly huts) |
| 13 | Stonethrower's Yard | 5 | 3 x L5 | 2 x L5 | 1 x L3 | Quarters, 80, L4 | 3 / 2 / - | Trebuchet L3 in the middle, quartered walls round it |
| 14 | Thunder Ridge | 5 | 3 x L6 | 3 x L5 | 1 x L3 | Quarters, 80, L5 | 4 / 2 / - | **Walls L5 (1,200 HP)**, third Watchtower |
| 15 | Oakheart Bastion | 5 | 3 x L6 | 3 x L6 | 1 x L3 | Quarters and Pen, 100, L5 | 4 / 2 / - | First camp at the full Keep-5 cap; Keep in its own pen inside the quarters |
| 16 | Pikewall | 5 | 3 x L6 | 3 x L6 | 1 x L3 | Gauntlet and Pen, 86, L5 | 4 / 2 / - | Four Kegs fill the lane (a real killing corridor) |
| 17 | Lookout Crag | 5 | 3 x L5 | 3 x L6 | 1 x L3 | Ring, 60, L5 (+ 4 spokes = 80) | 4 / 2 / - | All three Watchtowers bunched on one side, the "lookout" |
| 18 | Gilded Snare | 5 | 3 x L6 | 3 x L6 | 1 x L3 | Quarters and Pen, 100, L5 | 4 / 2 / - | Bait: a Treasury outside the walls ringed with all the traps |
| 19 | Crossroads Toll | 6 | 3 x L6 | 3 x L6 | 2 x L3 | Crossroads and Pen, 104, L5 | 4 / 2 / - | **Second Trebuchet**; four gated lanes in, one per side |
| 20 | Hayloft Hold | 6 | 3 x L7 | 3 x L6 | 2 x L4 | Quarters and Pen, 100, L5 | 4 / 3 / 1 | **First Great Keg** (big splash, 175 damage) |
| 21 | Wychwood | 6 | 3 x L7 | 3 x L7 | 2 x L4 | Three Layers, 120, L6 | 4 / 4 / 1 | **Walls L6 (1,800 HP)**; four Snares; three layers to the Keep |
| 22 | Scribes' Close | 6 | 3 x L7 | 3 x L7 | 2 x L4 | Halves and Pen, 90, L6 (mixed L5/L6) | 4 / 4 / 1 | Two compartments, like Clash's Gobbo Campus: one of filler, one of defences |
| 23 | Piper's Barrow | 6 | 3 x L7 | 3 x L7 | 2 x L4 | Twin Gates, 92, L6 | 4 / 4 / 1 | Two trap lanes (Kegs in one, Snares in the other) |
| 24 | Saltmarsh Strand | 6 | 3 x L7 | 3 x L7 | 2 x L4 | Quarters and Pen, 100, L6 | 4 / 4 / 1 | Everything faces one "beach" side (defences in a line) |
| 25 | Ironbound Walls | 6 | 3 x L7 | 3 x L7 | 2 x L4 | Three Layers, 120, L6 | 4 / 4 / 1 | The wall camp: nearly the full 125 pieces, all L6 |
| 26 | Bishop's Ward | 6 | 3 x L7 | 3 x L7 | 2 x L4 | Quarters and Pen, 100, L6 | 4 / 4 / 1 | Full Keep-6 cap: the "boss" of Wychwood Deep |
| 27 | Blackstone Spire | 7 | 4 x L7 | 4 x L7 | 2 x L4 | Three Layers, 120, L6 | 5 / 3 / 1 | **Fourth Ballista and Watchtower**; the Watchtowers ring the Keep inside the walls |
| 28 | Spearpoint | 7 | 4 x L7 | 4 x L7 | 2 x L5 | Cells, 164, L6 | 5 / 3 / 1 | **First Cells**: each defence pair in its own walled cell |
| 29 | Royal Road | 7 | 4 x L8 | 4 x L7 | 3 x L5 | Gauntlet and Pen + outer brackets, 106, L7 | 6 / 3 / 2 | **Walls L7 (2,400 HP)**, third Trebuchet, two Great Kegs; a long "road" lane to the Keep |
| 30 | Wildwood Vault | 7 | 4 x L8 | 4 x L8 | 3 x L5 | Double, 168, L7 | 6 / 4 / 2 | The Treasury in a walled vault, all Great Kegs and Snares round it (Clash's level 30 idea) |
| 31 | Anvil Pass | 7 | 5 x L8 | 4 x L8 | 3 x L5 | Crossroads and Pen + outer brackets, 124, L7 | 6 / 4 / 2 | **Fifth Ballista**; four lanes, each with a trap mix |
| 32 | The Duchess's Ploy | 7 | 5 x L8 | 4 x L8 | 3 x L5 | Cells, 164, L7 | 6 / 4 / 2 | Bait again: an easy-looking open side packed with Kegs |
| 33 | Open Field | 7 | 5 x L8 | 4 x L8 | 3 x L5 | Broken Ring + Keep Pen, 64, L7 | 6 / 4 / 2 | Few walls on purpose; all the strength is in defences and traps (a change of pace) |
| 34 | Boarhide Barracks | 7 | 5 x L8 | 4 x L8 | 3 x L5 | Double, 168, L7 | 6 / 4 / 2 | Full Keep-7 cap: the "boss" of Blackmere |
| 35 | Leaning Towers | 8 | 5 x L8 | 5 x L8 | 3 x L5 | Cells, 164, L7 | 6 / 4 / 2 | **Fifth Watchtower** |
| 36 | Vanguard Point | 8 | 5 x L9 | 5 x L8 | 3 x L6 | Cells and Pen, 184, L7 | 6 / 5 / 2 | **Ballista L9** and **Trebuchet L6** |
| 37 | Threefold Watch | 8 | 5 x L9 | 5 x L9 | 4 x L6 | Cells and Pen, 184, L8 | 6 / 5 / 2 | **Walls L8 (3,000 HP)**, fourth Trebuchet, Watchtowers in three groups |
| 38 | Harvest Feast | 8 | 5 x L9 | 5 x L9 | 4 x L6 | Double, 168, L8 | 6 / 6 / 3 | Third Great Keg; all six Snares round the Granaries |
| 39 | Fool's Bargain | 8 | 5 x L10 | 5 x L9 | 4 x L6 | Fortress, 208, L8 | 6 / 6 / 3 | **Ballista L10**; bait storage outside the walls |
| 40 | Ruin and Rubble | 8 | 5 x L10 | 5 x L10 | 4 x L6 | Cells and Pen, 184, L8 | 6 / 6 / 3 | **Watchtower L10**; full Keep-8 defence cap |
| 41 | Two Roads | 8 | 5 x L10 | 5 x L10 | 4 x L6 | Twin Gates + Double, 200, L8 | 6 / 6 / 3 | Two lanes in: one wide and trapped, one narrow and guarded |
| 42 | The Black Abbey | 8 | 5 x L10 | 5 x L10 | 4 x L6 | Fortress, 208, L8 (+ up to 225) | 6 / 6 / 3 | Everything at the Keep-8 cap: the final camp |

Trap levels: always the Keep's top level (Keg L2, L2, L3, L3, L4, L5 at Keep 3 to 8; Snare L1 to L3; Great Keg L2, L2, L3).

Filler: keep today's Mints, Farms, Barracks and Muster Grounds, but at the Keep's full counts (not half) and pulled in to rings 13 to 15, next to the walls, so the camp reads as one dense block. Shapes that need walls at ring 13 (Double, Fortress) push filler to rings 14 to 17.

**How "something new every 2 to 3 camps" lands:** new defence or trap at camps 2, 3, 4, 6, 8, 12, 19, 20, 27, 31, 35; new wall level at 5, 9, 14, 21, 29, 37; new wall or layout idea at 7, 10, 15, 16, 17, 18, 22, 23, 25, 28, 30, 32, 33, 41; new top defence level at 13, 36, 39, 40. Camps 11, 26, 34 and 42 are each region's "boss" at the full cap. No more than two camps in a row go without something new.

### 4c. Things the writer should check, as tests (not prose)

1. **Caps test.** For every camp, count each kind and its top level from `level_plan(n)` and assert it is at or under `max_count(keep)` and `max_level_at(keep)`, walls included, except camp 2's 20 walls. This is a cheap unit test and stops the plan drifting.
2. **Beatable test.** We have no wall-breaking troop, no spells and no heroes, so L5+ walls (1,200 to 3,000 HP) will be much harder for us than for a Clash player. Spearman L1 hits for 9, so an L5 piece takes about 130 hits. Run the deterministic battle in a test: a full army of the Keep's max space (Lancers in front, Bowmen behind) dropped on one side must win at least 1 star on every camp, and the best of a few fixed drop plans must reach 3 stars. If a camp fails, lower its wall level first, then its piece count.
3. **Not-too-easy test.** The same camp attacked with the previous Keep's army should usually fail to get 3 stars. That is the owner's "harder" turned into a number.
4. **Look test.** Screenshot camps 2, 7, 15, 28 and 42 in the battle view (`our-game-video` style) and check the base fills the middle third, the way Clash's does (clash-video3.md section 5).

### 4d. Simpler alternative, and why it isn't better

Simpler: keep today's generator and just raise every camp's defences, wall level and traps to the Keep's cap. One rule, no new shapes. It isn't better because it gives the same three wall squares 42 times. The owner's complaint is "bare" and "where is the new stuff", and a cap bump fixes "easy" but not "same". The new shapes are a few lines each in `walls_of` (square rings, gaps and spokes the code already builds).

### 4z. Walls as built vs plan (camp walls run, 2026-12-02)

Since this plan was written the camps became Clash's own layouts (`camps.rs` sketches, CAMPAIGN-LAYOUTS.md), so the **shapes** are Clash's (C-halves, chevrons, zig-zags, compartments, cells, spirals), not the made-up shapes in 4a. What was still wrong was the walls' **strength** and **count**: every camp's walls were level 1 to 5 by a stage rule (paper at Keep 6 to 8), and the sketches drawn at our scale gave up to twice the Keep's piece count early on (Ironbrow Hold 150 at a 75 cap).

What changed (`battle.rs` `CAMPAIGN` wall pairs, `wall_cap`, `walls_of`):
- **Levels** follow 4b's column: L1 at camp 2 rising to each Keep's top level by the band's last camp (L2 at Rebel Fort, L3 Ballista Hill, L4 Ironbrow Hold, L5 Gilded Snare, L6 Bishop's Ward, L7 Boarhide Barracks, L8 from Threefold Watch). Where Clash's level mixes wood and stone (CAMPAIGN-LAYOUTS.md: 4, 7, 8, 11 to 17, 19, 22, 30, 34) the half of the pieces nearer the Keep is at the level and the outer half one below.
- **Pieces** are cut to the Keep's count (camp 2: 20, the owner's one exception), the pieces farthest from the Keep first, so inner lines stay shut and the outermost line opens at its corners. Camps under the cap keep every piece.
- **Skyguards** past the Keep's count stand as huts (16, 18, 21, 42).
- Loot unchanged; every camp still wins at its Keep (`every_level_is_winnable_at_its_keep`); `walls_and_skyguards_stay_within_each_keeps_caps` pins all of this.

"Before" = the pieces and levels shipped in the Keep 2-5 pack; "Plan" = 4b's level with the Keep's piece cap; "Now" = as built.

| # | Camp | Keep | Shape (Clash sketch) | Cap: pieces, level | Before | Plan | Now | Skyguards before / now (cap) |
|---|---|---|---|---|---|---|---|---|
| 1 | Bandit Camp | 1 | none | 0, L1 | 0: - | - | 0: - | - |
| 2 | Raider Outpost | 1 | L-line by the Keep | 20, L1 | 26: 26 L1 | ≤20, L1 | 20: 20 L1 | - |
| 3 | Rebel Fort | 2 | two C-halves, door gaps | 25, L2 | 75: 75 L1 | ≤25, L2 | 25: 25 L2 | - |
| 4 | Warlord's Citadel | 3 | ring, open on the Ballista side | 50, L3 | 90: 90 L2 | ≤50, L2 | 50: 25 L1 + 25 L2 | - |
| 5 | The Narrow Gate | 3 | nested chevrons (narrow gate) | 50, L3 | 77: 77 L1 | ≤50, L3 | 50: 50 L3 | - |
| 6 | Ballista Hill | 3 | zig-zag ring hugging the Keep | 50, L3 | 91: 91 L1 | ≤50, L3 | 50: 50 L3 | - |
| 7 | Twin Bolts | 4 | corridor to the Keep | 75, L4 | 93: 93 L1 | ≤75, L3 | 75: 34 L2 + 41 L3 | - |
| 8 | Miser's Hoard | 4 | outer ring with side gates, inner split in two | 75, L4 | 124: 124 L1 | ≤75, L3 | 75: 37 L2 + 38 L3 | - |
| 9 | Ditch and Rampart | 4 | almost none (a line of Kegs) | 75, L4 | 18: 18 L1 | ≤75, L4 | 18: 18 L4 | - |
| 10 | Rat's Hollow | 4 | ring with one gap | 75, L4 | 63: 63 L1 | ≤75, L4 | 63: 63 L4 | - |
| 11 | Ironbrow Hold | 4 | outer ring, inner ring, compartments | 75, L4 | 150: 150 L2 | ≤75, L4 | 75: 37 L3 + 38 L4 | - |
| 12 | Mudbury | 5 | big square ring, hut town | 100, L5 | 117: 117 L1 | ≤100, L4 | 100: 46 L3 + 54 L4 | - |
| 13 | Stonethrower's Yard | 5 | two nested rings | 100, L5 | 154: 154 L1 | ≤100, L4 | 100: 50 L3 + 50 L4 | - |
| 14 | Thunder Ridge | 5 | spiral / maze | 100, L5 | 96: 96 L1 | ≤100, L5 | 96: 48 L4 + 48 L5 | 1 / 1 (1) |
| 15 | Oakheart Bastion | 5 | nested rings, side entrance | 100, L5 | 136: 136 L2 | ≤100, L5 | 100: 50 L4 + 50 L5 | 1 / 1 (1) |
| 16 | Pikewall | 5 | two nested rings | 100, L5 | 148: 148 L2 | ≤100, L5 | 100: 48 L4 + 52 L5 | 2 / 1 (1) |
| 17 | Lookout Crag | 5 | stone box plus L-shapes | 100, L5 | 115: 115 L3 | ≤100, L5 | 100: 50 L4 + 50 L5 | - |
| 18 | Gilded Snare | 5 | three nested rings | 100, L5 | 197: 197 L3 | ≤100, L5 | 100: 100 L5 | 2 / 1 (1) |
| 19 | Crossroads Toll | 6 | lanes through the base | 125, L6 | 106: 106 L3 | ≤125, L5 | 106: 52 L4 + 54 L5 | 2 / 2 (2) |
| 20 | Hayloft Hold | 6 | compact castle plus a long wall | 125, L6 | 112: 112 L3 | ≤125, L5 | 112: 112 L5 | - |
| 21 | Wychwood | 6 | three short Ls (trees are the wall) | 125, L6 | 38: 38 L3 | ≤125, L6 | 38: 38 L6 | 4 / 2 (2) |
| 22 | Scribes' Close | 6 | two compartments | 125, L6 | 114: 114 L3 | ≤125, L6 | 114: 56 L5 + 58 L6 | 2 / 2 (2) |
| 23 | Piper's Barrow | 6 | zig-zag cross with bottlenecks | 125, L6 | 103: 103 L3 | ≤125, L6 | 103: 103 L6 | 1 / 1 (2) |
| 24 | Saltmarsh Strand | 6 | compound plus a beach wall | 125, L6 | 97: 97 L3 | ≤125, L6 | 97: 97 L6 | 2 / 2 (2) |
| 25 | Ironbound Walls | 6 | big C-fort plus a C-pen | 125, L6 | 84: 84 L3 | ≤125, L6 | 84: 84 L6 | - |
| 26 | Bishop's Ward | 6 | spine with side pockets | 125, L6 | 91: 91 L3 | ≤125, L6 | 91: 91 L6 | - |
| 27 | Blackstone Spire | 7 | core box, two Skyguard boxes | 175, L7 | 118: 118 L4 | ≤175, L6 | 118: 118 L6 | 2 / 2 (3) |
| 28 | Spearpoint | 7 | arrow / cross with pens | 175, L7 | 102: 102 L4 | ≤175, L6 | 102: 102 L6 | 1 / 1 (3) |
| 29 | Royal Road | 7 | tight ring, one opening | 175, L7 | 92: 92 L4 | ≤175, L7 | 92: 92 L7 | 1 / 1 (3) |
| 30 | Wildwood Vault | 7 | fort compartments plus the vault | 175, L7 | 124: 124 L4 | ≤175, L7 | 124: 62 L6 + 62 L7 | 1 / 1 (3) |
| 31 | Anvil Pass | 7 | three broken rings (gauntlet) | 175, L7 | 200: 200 L4 | ≤175, L7 | 175: 175 L7 | 2 / 2 (3) |
| 32 | The Duchess's Ploy | 7 | corner rectangle plus a tail | 175, L7 | 94: 94 L5 | ≤175, L7 | 94: 94 L7 | 2 / 2 (3) |
| 33 | Open Field | 7 | grid of single cells | 175, L7 | 134: 134 L5 | ≤175, L7 | 134: 134 L7 | 2 / 2 (3) |
| 34 | Boarhide Barracks | 7 | dense ring | 175, L7 | 90: 90 L5 | ≤175, L7 | 90: 45 L6 + 45 L7 | 2 / 2 (3) |
| 35 | Leaning Towers | 8 | cross-shaped grid of cells | 225, L8 | 169: 169 L5 | ≤225, L7 | 169: 169 L7 | 1 / 1 (3) |
| 36 | Vanguard Point | 8 | cells | 225, L8 | 138: 138 L5 | ≤225, L7 | 138: 138 L7 | 1 / 1 (3) |
| 37 | Threefold Watch | 8 | spiral of rings | 225, L8 | 122: 122 L5 | ≤225, L8 | 122: 122 L8 | 2 / 2 (3) |
| 38 | Harvest Feast | 8 | maze | 225, L8 | 102: 102 L5 | ≤225, L8 | 102: 102 L8 | 2 / 2 (3) |
| 39 | Fool's Bargain | 8 | grid of cells | 225, L8 | 129: 129 L5 | ≤225, L8 | 129: 129 L8 | 2 / 2 (3) |
| 40 | Ruin and Rubble | 8 | one tight rectangle | 225, L8 | 95: 95 L5 | ≤225, L8 | 95: 95 L8 | 1 / 1 (3) |
| 41 | Two Roads | 8 | inner ring, outer C splitting two roads | 225, L8 | 104: 104 L5 | ≤225, L8 | 104: 104 L8 | 2 / 2 (3) |
| 42 | The Black Abbey | 8 | square spiral maze | 225, L8 | 151: 151 L5 | ≤225, L8 | 151: 151 L8 | 6 / 3 (3) |

Ballistas over the Keep's count (Clash's own levels ignore caps: Mudbury 6, Wildwood Vault 8, Spearpoint 6) are left as Clash has them; only walls and Skyguards were clamped in this run.

---

## 5. Clash defences and traps through TH8 that we don't have

| Clash | Our planned name | Unlock TH | Role | Needs our air troops to matter? |
|---|---|---|---|---|
| Air Defense | none | 4 | Big single-target damage (80 to 230 a hit), air only, range 10 | **Yes.** Pointless until we have flyers (Balloon, Healer, Dragon, Minion) |
| Wizard Tower | Mage Tower | 5 | Splash damage (1 tile) at ground and air, range 7. The main counter to massed small troops | **No.** It would shred massed Spearmen and Bowmen at once; the best next defence for us |
| Air Sweeper | none | 6 | Deals no damage; pushes air troops back in a 90-degree arc | **Yes**, air only |
| Hidden Tesla | Arcane Spire | 7 | Hidden until a troop comes within 6 tiles, then pops up; fast single-target at ground and air, range 7 | **No.** Works on ground troops; the surprise suits camps (Clash's level 30 hides 4 in a flower bed) |
| Bomb Tower | Powder Tower | 8 | Ground splash, range 6, and a big blast when destroyed | **No.** Ground only; punishes troops that crowd round it |
| Air Bomb | Sky Keg (piece 5) | 5 | Hidden, splash, air only | done |
| Seeking Air Mine | none | 7 | Hidden, one big hit (1,500) on a single flyer | **Yes** |
| Skeleton Trap | none | 8 | Hidden; spawns 2 to 3 Skeletons that fight ground troops (can be set to air) | **No.** Works on ground troops; a good distraction trap |

Also Clash-only, not defences but they defend: the **Clan Castle** (TH3; troops inside come out to fight) and the **Barbarian King** (TH4; a hero that defends). The campaign also has the **Goblin Hut** (2x2, 250 HP, counts toward %, filler only) and the **Goblin Castle** (3x3, 4,000 HP, releases defending goblins within 13 tiles).

**Order to add them if the owner wants more variety**, ground-useful first: Mage Tower (Keep 5), Arcane Spire (Keep 7), Powder Tower (Keep 8), Skeleton Trap (Keep 8). The four air-only ones wait until we have a flying troop. A cheap camp-only "Bandit Hut" filler (Clash's Goblin Hut) would make camps look fuller without touching the player's own buildings.
