# Single-player map (ROADMAP 5.6 chunk B): Clash's numbers and our build spec

Written 2026-12-01 for the game writer. Read-only research; no code was changed.

**Sources**
- https://clashofclans.fandom.com/wiki/Single_Player_Campaign, revision 625835 (2026-11-03T07:58Z). Checked on 2026-12-01: this is still the page's latest revision. The "Available Loot Table" and the per-level sections are used below.
- https://clashofclans.fandom.com/wiki/Practice_Mode, revision 616129 (2025-07-22).
- https://clashofclans.fandom.com/wiki/Goblin_Workers ("Goblin Builder" redirects here), revision 623411 (2026-06-01).
- There is no wiki page called "Goblin Map".
- The owner's recording, `village/artifacts/research/clash-video3.md` (sections 1, 2, 5 and 8). This is Clash as it is today, late 2026.
- Our code: `logic/src/battle.rs` (`CAMPS`, `CAMP_WALLS`, `GOBLIN_LOOT`, `GOBLIN_FIRST`, `camp_loot`, `camp_plan`, `defend_camp`), `logic/src/economy.rs` (`Town.stars`, `looted`, `camp_day`, `refill_camps`, `record_raid`, `CAMP_COUNT`, `SAVE_CONTRACT` = 11), `logic/src/fight.rs` (`can_attack`, `attack`) and `logic/src/lib.rs` (`CampRow`, `Hud.campaign`).

**Obstacles check (from the brief).** `CLASH-NUMBERS-ECONOMY.md` section 12 cites Obstacles/Home_Village revision 626945 (2026-11-30). That is still the latest revision on 2026-12-01, so the gem cycles there are current.

---

## (a) Clash's levels reachable at Town Hall 1 to 8

Clash has 90 levels, 3 stars each, 270 stars in all (it was 75 levels until v15.83.6 in December 2022). The wiki shows no newer chapters and no 2024–2026 map rework.

Levels 1 to 42 are the ones whose Goblin Hall is level 8 or lower. The loot table's "TH Level" column is the Goblin Hall's level, and the game shows it as **"At least Town Hall level N is recommended"** (the video saw this for level 13: TH 5). Our names replace Clash's: Keep, Gold, Grain, Ballista (Cannon), Watchtower (Archer Tower), Trebuchet (Mortar), Powder Keg (Bomb), Snare (Spring Trap), Great Keg (Giant Bomb).

**Our names are new; never ship a Clash level name.** Levels 1 to 4 keep our four existing camp names, so players see their old stars on the same names.

| # | Our name | Clash level (reference only) | Keep (rec.) | Gold | Grain | What Clash puts in it (wiki) |
|---|---|---|---|---|---|---|
| 1 | Bandit Camp | Payback | 1 | 500 | 500 | 1 odd Cannon, Hall (tutorial) |
| 2 | Raider Outpost | Goblin Forest | 1 | 500 | 500 | Archer Tower L1, Goblin Hut, L1 walls (tutorial) |
| 3 | Rebel Fort | Goblin Outpost | 2 | 1,500 | 1,500 | 2 Cannons L1, L1 walls, Hut |
| 4 | Warlord's Citadel | Rocky Fort | 3 | 2,500 | 2,500 | Cannons L1, L1, L2; L2 walls |
| 5 | The Narrow Gate | Goblin Gauntlet | 3 | 3,000 | 3,000 | 2 Cannons L1, L1 walls, Bombs in the passage |
| 6 | Ballista Hill | Cannonball Run | 3 | 4,000 | 4,000 | 3 Cannons L1, L1 walls, Bombs |
| 7 | Twin Bolts | Two Smoking Barrels | 4 | 5,000 | 5,000 | Cannons L4 + L1, L1 walls, Bombs |
| 8 | Miser's Hoard | Gold Rush | 4 | 8,000 | 4,000 | 4 Cannons L2, L1–2 walls, no Bombs |
| 9 | Ditch and Rampart | Maginot Line | 4 | 8,000 | 8,000 | Mortar L1, 2 Cannons L2, L1 walls, many Bombs |
| 10 | Rat's Hollow | Rat Valley | 4 | 8,000 | 12,000 | 3 Cannons L2, L1 walls, 26 Bombs |
| 11 | Ironbrow Hold | Brute Force | 4 | 10,000 | 14,000 | 3 Cannons L4, L1–3 walls, Bombs |
| 12 | Mudbury | Gobbotown | 5 | 20,000 | 10,000 | 6 Cannons L4, L1–2 walls, Bombs |
| 13 | Stonethrower's Yard | M is for Mortar | 5 | 14,000 | 14,000 | 4 Cannons L4, 2 Mortars L1, L1–2 walls, Bombs, Spring Traps |
| 14 | Thunder Ridge | Megablaster | 5 | 20,000 | 10,000 | 2 Cannons L5, 1 Cannon L8, Air Defense L1, L1–2 walls, Springs, Bombs |
| 15 | Oakheart Bastion | Immovable Object | 5 | 16,000 | 16,000 | Cannons, Air Defense, Springs |
| 16 | Pikewall | Fort Knobs | 5 | 17,000 | 17,000 | Cannons, 2 Air Defenses |
| 17 | Lookout Crag | Watchtower | 5 | 16,000 | 20,000 | One Archer Tower L10 (far above the TH) |
| 18 | Gilded Snare | Fool's Gold | 5 | 24,000 | 14,000 | Mortars, Air Defense, Archer Tower, Skeleton Traps |
| 19 | Crossroads Toll | Thoroughfare | 6 | 20,000 | 20,000 | 2 Archer Towers, 2 Air Defenses |
| 20 | Hayloft Hold | Bouncy Castle | 6 | 15,000 | 30,000 | – |
| 21 | Wychwood | Fikova | 6 | 24,000 | 24,000 | – |
| 22 | Scribes' Close | Gobbo Campus | 6 | 25,000 | 25,000 | – |
| 23 | Piper's Barrow | Danny Boy | 6 | 30,000 | 30,000 | – |
| 24 | Saltmarsh Strand | Ommahha Beech | 6 | 35,000 | 35,000 | – |
| 25 | Ironbound Walls | Walls of Steel | 6 | 40,000 | 40,000 | – |
| 26 | Bishop's Ward | Sicilian Defense | 6 | 45,000 | 45,000 | – |
| 27 | Blackstone Spire | Obsidian Tower | 7 | 20,000 | 80,000 | first Wizard Tower |
| 28 | Spearpoint | Arrow Head | 7 | 60,000 | 60,000 | – |
| 29 | Royal Road | Red Carpet | 7 | 70,000 | 70,000 | – |
| 30 | Wildwood Vault | Natural Defense | 7 | 150,000 | 2,000 | Gold Storage in L5 walls with Hidden Teslas |
| 31 | Anvil Pass | Steel Gauntlet | 7 | 80,000 | 80,000 | – |
| 32 | The Duchess's Ploy | Queen's Gambit | 7 | 90,000 | 90,000 | – |
| 33 | Open Field | Full Frontal | 7 | 50,000 | 140,000 | – |
| 34 | Boarhide Barracks | Chimp in Armor | 7 | 150,000 | 50,000 | – |
| 35 | Leaning Towers | Faulty Towers | 8 | 110,000 | 110,000 | 3 Cannons L8, 2 ATs L6, Mortar L5, AD L3, 3 WTs L2 |
| 36 | Vanguard Point | Point Man | 8 | 120,000 | 120,000 | – |
| 37 | Threefold Watch | Triple A | 8 | 130,000 | 130,000 | – |
| 38 | Harvest Feast | Goblin Picnic | 8 | 2,000 | 270,000 | – |
| 39 | Fool's Bargain | Bait 'n Switch | 8 | 140,000 | 140,000 | – |
| 40 | Ruin and Rubble | Collateral Damage | 8 | 150,000 | 150,000 | – |
| 41 | Two Roads | Choose Wisely | 8 | 150,000 | 150,000 | – |
| 42 | The Black Abbey | Mega Evil | 8 | 150,000 | 150,000 | – |

**Totals by Keep band** (one-time; summed from the table):

| Keep | Levels | Stars | Gold | Grain | Running total gold / grain |
|---|---|---|---|---|---|
| 1 | 1–2 | 6 | 1,000 | 1,000 | 1,000 / 1,000 |
| 2 | 3 | 3 | 1,500 | 1,500 | 2,500 / 2,500 |
| 3 | 4–6 | 9 | 9,500 | 9,500 | 12,000 / 12,000 |
| 4 | 7–11 | 15 | 39,000 | 43,000 | 51,000 / 55,000 |
| 5 | 12–18 | 21 | 127,000 | 101,000 | 178,000 / 156,000 |
| 6 | 19–26 | 24 | 234,000 | 249,000 | 412,000 / 405,000 |
| 7 | 27–34 | 24 | 670,000 | 572,000 | 1,082,000 / 977,000 |
| 8 | 35–42 | 24 | 952,000 | 1,220,000 | **2,034,000 / 2,197,000** |

There are 42 levels and **126 stars** in all.

**Two wiki inconsistencies the writer should know about:**
- The per-level text sometimes says a different "Recommended Town Hall" from the loot table's TH column:
  - level 5: 2 (table says 3)
  - level 6: 4 (3)
  - level 7: 3 (4)
  - level 12: 4 (5)

  Use the table column. It never goes down, and it matches the in-game line the video saw.
- `CLASH-NUMBERS-COMBAT.md` section 8 has two errors that this file corrects:
  - It copies the per-level "Suggested TH".
  - It says "TH7 = 27–34, TH8 = first 5". TH8 is actually levels 35–42 (8 levels).

**Clash features that are not the map (LATER, not this build):**
- **Practice Mode** (the video's "Practice 1/19" tab):
  - 19 levels from TH4 up, each with a preset army given to you.
  - One-time loot: 100k/100k at TH4, 125k at TH5, 150k at TH6, 200k at TH7, 250k at TH8.
  - You can play any practice level up to your own TH.
  - It is a separate tab, not part of the map.
- **Goblin Builder** ("Goblin Workers"): a "Work For Hire" event that rents an extra builder or researcher for gems, at TH7 and up. It is unrelated to the map.
- **"Goblin Outpost"**: only the name of level 3. It is not a feature.
- **Campaign achievements**: Get those Goblins! (10, 50 and 150 stars) and later tiers. These belong in step 9, achievements.

## (b) Rules (Clash, from the wiki plus the video)

1. **Loot is one-time and stays taken.** "The resources available in the Single Player Campaign can only be obtained once." Damage does not carry over: every try starts with the camp fully repaired. Loot taken on an earlier try stays taken. The video showed a partly looted level reading "20 000 gold · 6 000 elixir", and a fully looted one reading 0 / 0. A replay of a looted level is free practice: you get stars, no loot.
2. **Where the loot sits.** Each resource is split evenly between the Goblin Hall and each storage of that type. Mines and collectors hold nothing. Destroying a holder gives its share. Clash takes loot in proportion to the damage done, but ours pays a holder's full share when it is destroyed; keep ours (see the open questions).
3. **Stars** are the same as in multiplayer: 1 for 50% destruction, 1 for the Hall, 1 for 100%. The best result per level is kept. The map shows the total, "N / 270" (ours: N / 126).
4. **No time limit** ("There is no time limit"). **No scout phase** (video: Attack → cloud wipe → straight into the battle). You end with End Battle, or the battle ends when the camp is 100% destroyed or you have no troops left.
5. **No trophies, no league bonus.** Campaign stars do not count toward the Star Bonus. A campaign attack does not shorten your shield.
6. **Unlocking.** Winning a level (1 star or more) opens the next one. The Town Hall level is only a recommendation:
   - Locked levels show a padlock but can still be tapped. Tapping one previews its loot and the line "At least Town Hall level N is recommended".
   - The next level to play carries a marker (a goblin face in Clash) and the Attack button.
   - Done levels show their 3 star slots.
7. **After the battle**, Return Home lands you **back on the map**, not in the village.
8. **Goblin levels ignore the player's limits.** Counts and levels of defences are not capped by what a player of that TH may build. For example, level 10 has 26 Bombs and level 17 has an Archer Tower L10.
9. Clash's goblin camps never refill. **Ours refill their loot every review day (4 am)** (`refill_camps`, ROADMAP done-check line 44). See the open questions.

## (c) Build spec for Stonehaven

### C1. Ship all 42 levels now

Ship all 42 now. A generator makes it cheap: 42 data rows plus one function. Hand-placing 42 layouts is not needed.

Simpler alternative considered: hand-lay 14 levels (Keep 1 to 5) now and add the rest later. That is not better, because players at Keep 6 to 8 would have nothing to raid, the generator is the same work either way, and the owner wants Clash's numbers.

### C2. Data (new, in `battle.rs`)

`pub const CAMPAIGN: [Level; 42]` replaces `CAMPS`, `CAMP_WALLS`, `GOBLIN_LOOT`, `GOBLIN_FIRST` and `camp_loot`. Each row holds:

`Level { name, keep, gold, grain, region, shape, def: Option<&[(Kind, u8)]>, kegs, snares, great_kegs }`

- `name`, `keep`, `gold` and `grain` come from the table above.
- `region` is a map label:
  - 1–3 Millbrook Vale
  - 4–6 Greystone Moor
  - 7–11 Fenreach
  - 12–18 Ashford Hills
  - 19–26 Wychwood Deep
  - 27–34 Blackmere
  - 35–42 Crowncrag
- `def` is an explicit list of defences and their levels, used for levels 1–14 (Clash's lists, mapped):
  - 1: Ballista L1
  - 2: Watchtower L1
  - 3: 2 Ballista L1
  - 4: Ballista L1, L1, L2
  - 5: 2 Ballista L1
  - 6: 3 Ballista L1
  - 7: Ballista L4 and L1
  - 8: 4 Ballista L2
  - 9: Trebuchet L1 and 2 Ballista L2
  - 10: 3 Ballista L2
  - 11: 3 Ballista L4
  - 12: 6 Ballista L4
  - 13: 4 Ballista L4 and 2 Trebuchet L1
  - 14: 2 Ballista L5, 1 Ballista L8, Watchtower L3 (standing in for the Air Defense; we have no fliers)

  `None` means use the rule in C3.
- Traps for levels 1–14 follow the wiki:
  - kegs in 5, 6, 7, 9, 10 (cap it at 12 for us), 11, 12, 13, 14
  - snares in 13 and 14
- `shape` is one of the wall shapes in C3.

### C3. Layout generator, `level_plan(n) -> Vec<Plan>`

The generator is deterministic, uses no RNG, and does not depend on the raider's Keep. It works in this order:

1. **Keep** at level `keep`, in the centre of the 44-tile map.
2. **Loot holders.** Treasuries and Granaries, `Kind::max_count(keep)` of each but at least 1, at `STORE_TOP[keep]`, in a ring 1 tile outside the Keep.
   - Gold is split evenly between the Keep and the Treasuries; Grain between the Keep and the Granaries. The rounding remainder goes to the Keep.
   - Exception: a 2,000 side (levels 30 and 38) sits only in the Keep.
   - Mines and Farms hold 0, as in Clash. Today's `camp_plan` shares loot over mines too; drop that.
3. **Defences.** Use `def` if the row has it. Otherwise, with `j` = the level's position in its Keep band (0-based) and `f = (j+1)/n_band`:
   - count = `max(1, round(cap × (0.5 + 0.5·f)))` for each of Ballista, Watchtower and Trebuchet, where cap = `max_count(keep)`; skip a kind whose cap is 0
   - level = `max_level_at(keep) − (f < 0.5 ? 1 : 0)`, and at least 1

   Place them on a ring 6 to 8 tiles from the Keep's centre, evenly spaced, starting at the angle `(n × 37°) mod 360` so that neighbouring levels look different. Use a fixed scan for the nearest free tile; reuse `defend_camp`'s `clear` and `dist2` helpers.
4. **Filler that counts for %** (it stands in for Clash's Goblin Huts):
   - Mints and Farms: `ceil(max_count(keep)/2)` each, at `MINE_TOP[keep] − 2`, but at least 1
   - 1 Barracks
   - Muster Grounds: `ceil(max_count/2)`

   They go on an outer ring 10 to 12 tiles out. No new art is needed.
5. **Walls**, at level `WALL_TOP[keep] − (f < 0.5)`, or the row's own walls for 1–14, by `shape`:
   - `Open`: no walls (levels 1, 3)
   - `Ring`: one ring round the Keep and stores
   - `Double`: that ring plus a ring round the defences
   - `Quarters`: a ring split by a cross wall
   - `Gauntlet`: a ring with a 2-tile gap on one side and a walled lane leading in, with kegs in the lane (levels 5, 7, 9, 10)

   Suggested shapes:
   - 2: Ring
   - 4: Ring
   - 6: Ring
   - 8: Double
   - 11: Double
   - 12 to 42: cycle `Ring, Double, Quarters, Gauntlet` by `n % 4`
   - levels 25 and 30 always `Double`, with walls at the band's top level (their names promise walls)

   Build every ring with the existing `ring()`.
6. **Traps** come from `defend_camp`'s placement, but counted by the row (or by the rule `round(cap × f)` at `*_TOP[keep]`) instead of the raider's Keep.
7. **Sort order** as today: buildings, then walls, then traps.

   The **looted bitmask counts the loot holders only, in plan order** (the Keep plus at most 3 + 3 stores, so 7 bits or fewer). This removes today's `i < 32` limit on all buildings.

The defence count and level are already rule-free in Clash (rule 8), but we keep them inside the Keep caps from level 15 on, so a Keep-k army can win. The sim test in C6 makes sure it can.

### C4. Rules in code

- **Loot is fixed per level.** `camp_loot(camp, keep)` goes away. The loot no longer scales with the raider's Keep.
- **`can_attack(level)`** also checks that the level is unlocked: `n == 0` or `stars[n−1] ≥ 1`. When it is locked, it returns the reason "Win {previous name} first".
  - The Keep is only a recommendation and never blocks an attack.
  - A level that already has stars is always open. Old saves could win camps out of order, and this keeps those open.
- **No scout and no clock in campaign battles.**
  - Add a `Battle.timed: bool` flag, false for campaign levels and true for PvP later.
  - When it is false, `scouting()` is false from tick 0, the 3:00 end does not apply, and the battle ends at 100%, when no troops are left alive or in reserve, or on End Battle.
  - The HUD hides the clock.
- **One-time loot.**
  - `record_raid` ORs in the holders that were destroyed.
  - A replay builds the plan with those holders `spent` (gold and grain 0).
  - The "Available loot" shown on the map and in the raid HUD is the shares of holders not yet looted.
- **Remove the daily refill** (`refill_camps` and the call in `lib.rs`), **only if the owner agrees** (open question 1). Until then, keep `camp_day` in the save as a no-op field so the format doesn't churn.

### C5. Save (SAVE_CONTRACT 11 → 12)

Use the next free number at build time; check `HANDOFF` first, in case 5.6 chunk A took 12.

- `CAMP_COUNT` goes from 4 to 42. `stars: Vec<u8>` and `looted: Vec<u32>` stay, now 42 long, and the masks are over loot holders.
- No new sections. The encode format is unchanged; the lists are just longer.
- **Migration v11 → v12 (nobody loses anything):**
  - Old camp `i` (0..4) becomes level `i + 1`: Bandit Camp, Raider Outpost, Rebel Fort and Warlord's Citadel keep their names, so `stars[0..4]` copy straight across. Levels 5–42 get 0 stars.
  - Every `looted` mask is set to 0, because the old masks indexed the old layouts. Players gain the one-time loot of levels 1–4 again (at most 5,000 gold + 5,000 grain). Nobody loses any.
  - Unlocking comes from the stars (C4), so a v11 save with stars on camp 3 sees levels 1–5 open.
  - `camp_day` is kept but ignored.
- **`valid()` and `decode`**:
  - expect lengths of 42, and `stars ≤ 3`
  - `decode` clamps or pads shorter lists, as it already does for camp-list lengths
  - a mask is clamped to the level's holder bits
- Add the v11 save string to `FROZEN` in `logic/tests/save.rs`. Never edit an existing string.
- `Hud.trophies` (the sum of the stars) keeps working.

### C6. UI, matching the owner's video, in our own art and words

- **Where.** The Attack! button opens the campaign as a **parchment map** inside the attack panel, replacing today's list modal. (The left drawer with tabs is step 6. If it is cheap, add a "Campaign" tab header now.)
- **Header:** "★ {won} / 126" and a close button.
- **The map:**
  - It scrolls vertically, with about 14 nodes per screen height and level 1 at the bottom.
  - Nodes sit on a dotted path that winds between the region labels from C2, drawn as painted map labels between nodes.
  - It opens scrolled to the next level.
- **Each node:**
  - a round medallion, orange when won, with 3 star slots above it (gold for earned, dark for missing) and the name in outlined text
  - **Locked**: a padlock medallion and a greyed name
  - **Next**: our marker (a red banner or flag, not a goblin) and a red-orange **Attack** button beside it
- **Tapping any node, locked ones included,** selects it and fills the **loot strip** at the bottom: "Available loot: {gold} gold · {grain} grain" (the remaining amounts; 0 · 0 once looted).
  - A tapped locked node also shows the guide strip "Keep {N} or higher is recommended for this fight." and no Attack button.
  - Show the same strip, without blocking, on an unlocked node whose recommendation is above the player's Keep.
- **Attack:** a cloud wipe, then the battle starts at once: no scout, no army-confirm screen, no clock.
  - The raid HUD shows the name and "Available loot" top-left, and the % and stars bottom-right.
  - With no troops, the Attack button is replaced by "Train troops first", which is today's reason text.
- **Results:** as today, with stars and loot. **Return Home reopens the map** on the level just played (or on the newly unlocked level, with its padlock popping open).
- **Contract changes:**
  - `CampRow` gains `keep: u32`, `gold: u32`, `grain: u32` (remaining), `locked: bool`, `next: bool` and `region: String`.
  - `Hud` gains `campaign_stars: u32` and `campaign_stars_max: u32`.
  - `defenses` stays.
  - Test ids: `campaign-map`, `camp-node-{n}`, `camp-lock-{n}`, `camp-attack`, `camp-loot`, `camp-recommend`, `campaign-stars`.

### C7. Tests

**Logic (`logic/tests/campaign.rs`):**
1. **The data.** There are 42 rows and the gold and grain match the table above exactly. Sums by band equal the band totals (2,034,000 gold and 2,197,000 grain overall). `keep` never goes down. Names are unique, and none appears in a list of Clash's 90 level names (case-insensitive).
2. **Determinism.** `level_plan(n)` is the same on every call. A frozen hash per level catches accidental layout changes.
3. **Layouts are valid.**
   - Every level is on the map, with no footprints overlapping (traps and walls included) and exactly 1 Keep.
   - The loot in the plan sums to the level's loot. Only the Keep, Treasuries and Granaries hold loot.
   - Levels 1–14 have exactly the defences in C2.
   - The holders fit in the mask (7 bits or fewer).
4. **Winnable.**
   - Level 1 gives at least 1 star to the starting army (with today's opening troops).
   - For every level, the deterministic sim with a full army at that level's Keep (max housing, max research at that Keep, a fixed drop script like `balance.rs`) gets at least 1 star. The band's first level gets 3 stars.
5. **One-time loot.**
   - Destroy one Treasury, then raid again: it pays 0, and the map's remaining loot is the total minus its share.
   - The sum over 10 raids is never more than the level's loot.
   - A fully looted replay pays 0 · 0 and still counts stars.
6. **Stars and unlocking.**
   - The best stars are kept.
   - Level n+1 stays locked until level n has at least 1 star, and `can_attack` returns the reason.
   - The Keep never blocks an attack.
7. **No refill** (if the owner agrees): moving the review day on leaves the masks unchanged.
8. **No clock or scout.** A campaign battle is still running at tick `BATTLE_TICKS + 1` with troops alive, and `scouting()` is false at tick 0. It ends when the troops run out.
9. **Save.**
   - The v11 frozen string decodes to stars on levels 1–4, all masks 0, and 42-long lists.
   - Encode and decode round-trip.
   - A save with 4-long lists (pre-v12) pads to 42.
   - Fix the existing `battle.rs` tests that use `camp_plan(0, 1)` and the old camp loot.

**Page (`app.test.contract`):**
- The map opens from Attack!, showing 42 nodes and "★ 0 / 126" on a new village.
- Levels 2–42 are padlocked on a new village.
- Tapping level 13 shows "Keep 5 or higher is recommended" and "14000 gold · 14000 grain".
- Attack on level 1 starts with no scout banner and no clock.
- After a win, Return Home shows the map with level 2 unlocked.
- Replaying level 1 after looting shows "0 gold · 0 grain".
- A screenshot of the map at phone width and at desktop width.

**Checks before "done":** the repo's checks and tests, then the page in Chrome. Per the owner's rules this is medium-to-high risk (it is a save migration), so use a skeptic and a verifier.

### C8. Open questions for the owner

1. **Daily refill versus one-time loot.**
   - Today the camps refill every review day; it is in the done-checks (ROADMAP line 44).
   - Clash, and ROADMAP 5.6(c), say one-time. One-time is Clash's number; the daily refill was our study-loop hook.
   - The recommendation is one-time, because the map's 42 levels now carry 2M gold and 2.2M grain. Changing a done-check needs the owner's OK.
2. **Loot by damage.** Clash takes loot as a building is damaged; ours pays a holder's share when it is destroyed. The recommendation is to keep ours (simpler, and the sim is tuned to it). Say if you want Clash's exact feel.
3. **Unlocks.** Gate only by "win the previous level" (Clash) and treat the Keep as a recommendation? That is the recommendation, matching the video.

**A smaller fix to make anyway:** today's `GOBLIN_FIRST[7] = 28` makes a Keep-8 raider get Keep-7 loot (`GOBLIN_LOOT` stops at level 31). C2's data replaces it.
