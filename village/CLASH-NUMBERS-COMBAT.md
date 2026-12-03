# Clash numbers: combat and PvP (Town Hall 1 to 8)

What this is: the combat half of the "use Clash's numbers exactly, change them
later" spec (owner decision, 2026-12-01). Troops, spells, defences, traps,
walls, the first hero, battle rules, the goblin campaign and multiplayer loot,
trophies and shields, for Town Hall 1 to 8. Buildings and economy (costs and
times of non-combat buildings, production, storage) are in the other helper's
file and are not repeated here.

How it was made: every table was read from the Clash of Clans fandom wiki
through its API (`api.php?action=query&prop=revisions`, raw wikitext) on
2026-12-01. Each table names its page and the page's last revision date.
Numbers are copied; all prose is ours. Rows stop at what Town Hall 8 can
reach (Laboratory 6 for research, "Town Hall Level Required" at most 8 for
buildings and traps).

Tags: **[K]** = long-standing game behaviour that no fetched page states in
numbers; check it against a gameplay video before building to it.
**[now]** / **[classic]** = Clash changed this rule in 2025; both versions are
given and "What changes in our code" says which one we assume.

Units: a tile is one village grid square. Times: s, m, h, d. "Research Cost"
is Elixir for Elixir troops and spells, Dark Elixir for Dark troops and spells.
Defence, trap and wall costs are Gold (walls can also be paid in Elixir from
level 5).

## Name map (Clash name to ours)

Our names come from `village/logic/src/economy.rs` (`Kind::name`,
`Troop::name`) and `PROGRESSION-DRAFT.md` (which Keep level unlocks what).
"Draft" means planned but not in the code yet. "None" means we have nothing
for it. Clash unlock level is the Town Hall where it first appears.

| Clash | Clash unlock | Ours | Our Keep (draft) | In code? |
|---|---|---|---|---|
| Town Hall | - | Keep (`Kind::TownHall`) | - | yes |
| Barbarian | TH1 | Spearman (`Troop::Fighter`) | 1 | yes |
| Archer | TH1 | Bowman (`Troop::Archer`) | 1 | yes |
| Giant | TH1 (Barracks 3; in practice TH2, see note) | Lancer (`Troop::Brute`) | 2 | yes |
| Goblin | TH2 | Cutpurse (`Troop::Looter`; was drafted as Raider) | 2 | yes (Keep 2-5 pack piece 1) |
| Wall Breaker | TH3 | Sapper (`Troop::Sapper`, placeholder name) | 3 | yes (Keep 2-5 pack piece 2) |
| Balloon | TH4 | None (fliers start at Keep 6) | - | no |
| Wizard | TH5 | Wizard (`Troop::Wizard`) | 5 | yes (Keep 2-5 pack piece 4) |
| Healer | TH6 | Priest (heals ground; Clash Healer flies) | 6 | draft |
| Dragon | TH7 | None (closest: none) | - | no |
| P.E.K.K.A | TH8 | Ironclad (draft puts it at Keep 7) | 7 | draft |
| Minion | TH7 (Dark Barracks) | None | - | no |
| Hog Rider | TH7 (Dark Barracks) | Battering Ram? (goes for defences; draft Keep 8) | 8 | draft |
| Valkyrie | TH8 (Dark Barracks) | None | - | no |
| Golem | TH8 (Dark Barracks) | None | - | no |
| Barbarian King | TH4 limited, TH7 full | first champion (Champion's Hall) | 4 | draft |
| Archer Queen | TH8 (Hero Hall 2) | 2nd champion | 8 | draft |
| Lightning Spell | TH5 | Thunderbolt (`Spell::Lightning`) | 5 | yes (Keep 2-5 pack piece 5) |
| Healing Spell | TH6 | Mending | 6 | draft |
| Rage Spell | TH7 | Fury | 7 | draft |
| Poison / Earthquake | TH8 (Dark Spell Factory) | None | - | no |
| Cannon | TH1 | Ballista (`Kind::Cannon`) | 1 | yes |
| Archer Tower | TH2 | Watchtower (`Kind::ArcherTower`) | 2 | yes |
| Mortar | TH3 | Trebuchet | 3 | draft |
| Air Defense | TH4 | None (anti-air from Keep 6) | - | no |
| Wizard Tower | TH5 | Mage Tower (`Kind::MageTower`, placeholder name) | 5 | yes (Keep 2-5 pack piece 4) |
| Air Sweeper | TH6 | None | - | no |
| Hidden Tesla | TH7 | Arcane Spire | 7 | draft |
| Bomb Tower | TH8 | Powder Tower | 8 | draft |
| Bomb | TH3 | Powder Keg | 3 | draft |
| Spring Trap | TH4 | Snare | 4 | draft |
| Air Bomb | TH5 | Sky Keg (`Kind::AirBomb`, placeholder name) | 5 | yes (Keep 2-5 pack piece 5) |
| Giant Bomb | TH6 | Great Keg | 6 | draft |
| Seeking Air Mine | TH7 | None | - | no |
| Skeleton Trap | TH8 | None | - | no |
| Wall | TH2 | walls (ROADMAP 5.5) | 2 | draft |
| Clan Castle | TH2 (rebuild) | None | - | no |
| Laboratory | TH3 | Scholar's Hall | 3 | draft |
| Spell Factory | TH5 | Chapel (`Kind::Chapel`) | 5 | yes (Keep 2-5 pack piece 5) |
| Goblin campaign | TH1 | campaign camps (`battle::CAMPS`) | 1 | yes (4 camps) |

Differences in unlock order worth a decision later (not ours to settle here):
Clash gives the Goblin at TH2 (draft: Raider at Keep 4), Balloon and Air
Defense at TH4 (draft: no fliers before Keep 6), and the Dragon at TH7 / P.E.K.K.A
at TH8 (draft: Ironclad at Keep 7). Note on the Giant: the Town Hall page lets
Barracks reach level 3 at TH1, but the Barracks page footnote says level 3 is
not reachable in practice before TH2.

## 1. Troops

### 1.1 Fixed stats (all levels)

Movement speed is Clash's in-game number; tiles per second = internal speed /
100, which is about in-game / 8 (source: Troop Movement Speed page below).
Attack speed is seconds between hits.

| Clash troop | Ours | Preferred target | Attack type | Housing | Speed (in-game / tiles per s) | Attack speed | Range | Barracks level |
|---|---|---|---|---|---|---|---|---|
| Barbarian | Spearman | none (nearest) | melee, ground only | 1 | 18 / 2.2 | 1s | 0.4 tiles | 1 |
| Archer | Bowman | none (nearest) | ranged, ground and air | 1 | 24 / 3.0 | 1s | 3.5 tiles | 2 |
| Giant | Lancer | defences | melee, ground only | 5 | 12 / 1.5 | 2s | 1 tile | 3 |
| Goblin | Raider | resources, deals 2x to them | melee, ground only | 1 | 32 / 4.0 | 1s | 0.4 tiles | 4 |
| Wall Breaker | Sapper | walls, 40x damage to walls | splash 2 tiles, ground; dies on hit | 2 | 24 / 3.0 | 1s | 1 tile | 5 |
| Balloon | none | defences | splash 1.2 tiles, ground only (flies) | 5 | 10 / about 1.25 | 3s | 0.5 tiles | 6 |
| Wizard | Battlemage | none | splash 0.3 tiles, ground and air | 4 | 16 / 2.0 | 1.5s | 3 tiles | 7 |
| Healer | Priest | heals ground troops (flies) | heal splash 1.5 tiles | 14 | 16 / 2.0 | 0.7s | 5 tiles | 8 |
| Dragon | none | none (flies) | splash 0.3 tiles, ground and air | 20 | 16 / 2.0 | 1.25s | 3 tiles | 9 |
| P.E.K.K.A | Ironclad | none | melee single target, ground | 25 | 16 / 2.0 | 1.8s | 0.8 tiles | 10 |
| Minion | none | none (flies) | ranged, ground and air | 2 | 32 / 4.0 | 1s | 2.75 tiles | Dark 1 |
| Hog Rider | Battering Ram? | defences, jumps walls [K] | melee, ground only | 5 | 24 / 3.0 | 1s | 0.6 tiles | Dark 2 |
| Valkyrie | none | none | splash 1 tile, ground only | 8 | 24 / 3.0 | 1.8s | 0.5 tiles | Dark 3 |
| Golem | none | defences | melee, ground only; death blast 1.5 tiles, splits into Golemites | 30 | 12 / 1.5 | 2.4s | 1 tile | Dark 4 |

Sources: each troop's page (revision dates in the per-level tables below);
speeds in tiles per second: https://clashofclans.fandom.com/wiki/Troop_Movement_Speed (revision 2026-11-07).
Barbarian speed rose 16 to 18 on 16 Jun 2025 (Barbarian history).

Extra rules from the same pages:
- Wall Breaker damage when it dies before reaching a wall (per level) is in its
  table. It goes for the nearest wall that encloses a building, and only for
  runs of two or more wall pieces; it ignores empty compartments and single
  spikes unless nothing else is left (Wall page).
- Balloon drops a death bomb (per level, ground only, 1.2 tiles).
- Healer: heals ground units only; heals heroes for less; several Healers on
  one target lose effect (table: 1-2 Healers 100% each, 3rd and 4th 90%, 5th 70%,
  6th 40%, 7th 10%, 8th+ 0%) (Healer page).
- Golem: on death deals the "Damage Upon Death" in 1.5 tiles and spawns
  Golemites (count in its table).

### 1.1a Our Sapper (Keep 2-5 pack piece 2, 2026-12-02)

How Clash's Wall Breaker maps to our Sapper (`logic/src/battle.rs`,
`economy.rs`; tests in `logic/tests/sapper.rs`):
- Unlock: Barracks level 5 (ECONOMY 6), which is Keep 3's top Barracks.
- Per level 1-5 from the table in 1.4: hit points 20/24/29/35/53, blast
  damage 10/20/25/30/43, "when destroyed" 6/9/13/16/23; walls take 40x
  (the table's "vs. Walls" column is exactly 40x: 400/800/1,000/1,200/1,720).
- 3 tiles/s, 1 tile reach, blast radius 2 tiles, housing 2 (1.1). The blast
  hurts every building and wall whose footprint is within 2 tiles of the
  Sapper (buildings at plain damage); it never hurts troops. One shot
  down (or caught by a Powder Keg or a stone) still goes off at the
  "when destroyed" damage; one flung by a Snare doesn't.
- Target: the wall in the way to the nearest building (the first wall the
  cheapest way in crosses, the same wall a Spearman would hack); when the
  way in needs no wall, the nearest standing wall that borders a walled-off
  area with a standing building in it (an area no troop reaches from the
  map's edge without crossing a wall); with none, the nearest wall; with
  no walls, the nearest building. Simplification: the "runs of two or more
  pieces" rule is not modelled (our camps have no single spikes).
- What it buys today (logic/tests/sapper.rs): on Warlord's Citadel (Keep 3,
  90 level-2 pieces) a full Keep 3 army with 2 Sappers in place of 4
  Spearmen wins all four sides sooner in total (2,196 vs 2,298 ticks). On
  the Keep 4 camps it doesn't pay yet: their walls are low and gapped
  (kept beatable without a breaker) and troops walk round through gaps, so
  Sappers cost more Spearmen than they save. That changes when camp walls
  rise to the full plan (CAMPAIGN-HARDER.md).
- Research: 80,000 / 3h / Hall 2, 200,000 / 4h / 4, 450,000 / 12h / 5,
  1,000,000 / 16h / 6 (ECONOMY 8).
- Training (Clash has none since 2025; we keep classic, owner 2026-12-01):
  500 Grain, 1 min. Sources disagree, and the fandom wiki refused the
  fetch on 2026-12-02 (HTTP 402), so these come from secondary sources:
  Pocket Gamer (Jun 2014,
  https://www.pocketgamer.com/clash-of-clans/wall-breaker-soldier-stats-and-troop-tactics-in-clash-of-clans)
  gives L1 1,000 Elixir and 2 min; a Feb 2016 guide
  (https://beastcocguides.blogspot.com/2016/02/clash-of-clans-wall-breaker-unit-guide.html)
  gives L1 500 Elixir; the 4 May 2016 update cut training 2 min to 1 min
  (Hungarian fandom wiki history, seen as a search snippet); the Oct 2018
  update "reduced training costs" for Wall Breakers without numbers
  (https://supercell.com/en/games/clashofclans/blog/news/october-2018-update-patch-notes).
  We use 500 / 1 min; check against the English wiki history when it loads.
- The Cutpurse's 25 Grain / 30 s: Pocket Gamer's Goblin page (Jun 2014,
  https://www.pocketgamer.com/clash-of-clans/goblin-soldier-stats-and-troop-tactics-in-clash-of-clans)
  says L1 25 Elixir, 30 s, matching what piece 1 used from memory. The
  Oct 2018 cost cuts did not list the Goblin. (Same caveat: later history
  not checked against the English wiki.)

### 1.1b Our Balloonist and Skyguard (Keep 2-5 pack piece 3, 2026-12-02)

How Clash's Balloon and Air Defense map to ours (`logic/src/battle.rs`,
`economy.rs`; tests in `logic/tests/balloon.rs`):
- Balloonist unlock: Barracks level 6 (ECONOMY 6), Keep 4's top Barracks.
- Per level 1-5 (1.4): hit points 150/180/216/280/390, a bomb every 3 s of
  75/96/144/216/324, death bomb 25/32/48/72/108; 1.25 tiles/s, 0.5 tile
  reach, housing 5. Bombs splash 1.2 tiles (footprint distance) on
  buildings and walls, never troops; shot down, it drops the death bomb once.
- Targets defences first (like the Lancer), then anything; flies straight
  over walls. Ballista and Trebuchet (Cannon, Mortar) can't hit it, nor can
  a Trebuchet stone's splash; the Watchtower (Archer Tower) can. Powder
  Keg, Snare and Great Keg are ground traps: a flyer never sets one off.
- Research: 100,000 / 4h / Hall 2, 400,000 / 6h / 4, 720,000 / 18h / 5,
  1,300,000 / 1d / 6 (ECONOMY 8).
- Training (classic, owner 2026-12-01): 2,000 Grain, 8 min. The fandom
  wiki refused fetches (HTTP 402) on 2026-12-02; source: Pocket Gamer's
  Balloon page (2014,
  https://www.pocketgamer.com/clash-of-clans/balloon-soldier-stats-and-troop-tactics-in-clash-of-clans),
  which also gives the old 4 s attack speed (we use today's 3 s table).
- Skyguard: air only, 3x3, 10 tiles, a shot a second, damage 80/110/140/
  160/190/230, hit points 800-1,050, Gold 22,000 / 90,000 / 210,000 /
  500,000 / 800,000 / 1,000,000, 1h / 2h / 6h / 12h / 18h / 1d (3.3);
  count per Keep 0,0,0,1,1,2,3,3, top level 0,0,0,2,3,4,5,6 (3.2). Keep-
  limited like the Trebuchet (a save over the count is clamped).
- Camps: every D in camps.rs is a Skyguard (Thunder Ridge L1 and Leaning
  Towers L3 from Clash's own lists; others by the level rule).
- Stand-in looks: the Balloonist is the Cutpurse model in a basket under a
  red balloon (shapes, drawn 2.6 high with a ground shadow); the Skyguard
  is a stone tower with a great crossbow tilted at the sky (shapes), both
  until the art pass.

### 1.1c Our Wizard and Mage Tower (Keep 2-5 pack piece 4, 2026-12-02)

How Clash's Wizard and Wizard Tower map to ours (`logic/src/battle.rs`,
`economy.rs`; tests in `logic/tests/wizard.rs`):
- Wizard (the name is generic, kept) unlock: Barracks level 7 (ECONOMY 6),
  Keep 5's top Barracks.
- Per level 1-5 (1.4): hit points 75/90/108/135/165, a fireball every
  1.5 s of 75/105/135/187.5/255 (kept in tenths), 2 tiles/s, 3 tiles'
  reach, housing 4. No favourite target (nearest building). The fireball
  lands on the target's edge nearest the Wizard and hurts every building
  and wall whose footprint is within 0.3 tiles of there (1.1: splash 0.3).
- Research: 120,000 / 4h / Hall 3, 300,000 / 5h / 4, 600,000 / 12h / 5,
  1,200,000 / 18h / 6 (1.4).
- Training (classic, owner 2026-12-01): 1,500 Grain, 8 min, from Pocket
  Gamer's Wizard page (25 Jun 2014,
  https://www.pocketgamer.com/clash-of-clans/wizard-soldier-stats-and-troop-tactics-in-clash-of-clans),
  which agrees with 1.4 on hit points, DPS, housing 4, 1.5 s, range 3
  and Barracks 7. The fandom wiki refused fetches (HTTP 402) on 2026-12-02.
- Mage Tower (placeholder name): ground and air, 3x3, 7 tiles, a shot
  every 1.3 s of 14.3/16.9/20.8/26/31.2/41.6, hit points 620/650/680/
  730/840/960, Gold 100,000 / 150,000 / 250,000 / 400,000 / 550,000 /
  660,000, 1h / 1h30 / 4h / 8h / 10h / 12h (3.3); count per Keep
  0,0,0,0,1,2,2,3, top level 0,0,0,0,2,3,4,6 (3.2). Its bolt hurts every
  troop, ground or air, within 1 tile of the one it aims at, at once (no
  dead zone, unlike the Trebuchet). Keep-limited (a save over the count is
  clamped).
- Camps: every W in camps.rs is a Mage Tower (Trebuchets before):
  levels 27, 29, 34-36, 38, 40-42; Leaning Towers' three are level 2
  (Clash's own list), the rest by the level rule. Every level is still
  won (a star, the band's first 3 stars) at its Keep (campaign test).
- Stand-in looks: the Wizard is the Knight bare-headed in its cape with a
  pointed hat and a gold-knobbed staff (import_kaykit.py --props
  handslot.r:staff,head:hat); the Mage Tower is a dark stone tower with a
  violet roof and a glowing orb (shapes), both until the art pass.

### 1.1d Our Chapel, Thunderbolt and Sky Keg (Keep 2-5 pack piece 5, 2026-12-02)

How Clash's Spell Factory, Lightning Spell and Air Bomb map to ours
(`logic/src/economy.rs`, `battle.rs`, `fight.rs`; tests in
`logic/tests/spells.rs`):
- Chapel (Spell Factory, ECONOMY 9, Spell_Factory rev 626592): 3x3, one
  from Keep 5, top level per Keep 0,0,0,0,1,2,3,3; 150,000 / 300,000 /
  600,000 Grain, 6h / 12h / 1d, hit points 425 / 470 / 520, spell space
  2 / 4 / 6. A building that scores (counts toward %), not a defence.
- Thunderbolt (Lightning, section 6 here): 1 space, damage per spell
  150/180/210/240/270 (Lightning_Spell/Home_Village rev 2026-11-25),
  radius 2 tiles. Delivered as 6 bolts 0.4 s apart (classic: "six
  lightning strikes", Pocket Gamer's Lightning Spell guide, 11 Jul 2014,
  https://www.pocketgamer.com/clash-of-clans/lightning-spell/), so 25 to
  45 a bolt. Each bolt hurts every scoring building whose footprint edge
  is within 2 tiles of the spot: not walls (our choice, open for the
  owner: one public guide says Lightning leaves walls alone and the wiki
  page lists no wall damage) and not hidden traps. Troops aren't hit (we
  have no defending troops). Stun of defences not modelled.
- Brewing (classic, like troop training, owner 2026-12-01): 15,000 /
  16,500 / 18,000 / 20,000 / 22,000 Grain by level, 30 min (Pocket Gamer
  2014, above). The queue, Finish-now (Clash's gem curve on the time left,
  Crowns or Knowledge), cancel with a full refund and the power hour's
  halving work as in the Barracks. Today's Clash brews free and instant.
- Research: 50,000 / 2h / Hall 1, 100,000 / 4h / 2, 200,000 / 6h / 3,
  600,000 / 1d / 6 (ECONOMY 8). One research at a time, troops and spells
  together; it needs a Chapel. Keep 5's Hall (3) reaches level 4.
- In a raid: the spell button sits after the troops in one row that
  scrolls sideways and stops short of Surrender. Pick it, tap a spot:
  that spell is spent (it leaves the Chapel). Casting ends scouting; a
  raid doesn't end while spells are left. Works in camps and raids.
- Sky Keg (Air Bomb, placeholder name, Keg family): 1x1 hidden trap,
  goes off when a flyer comes within 4 tiles, blast 3 tiles, 100 / 120 /
  144 damage to flyers only; ground troops never set it off. Gold 4,000 /
  20,000 / 75,000, 0 / 30m / 1h (Air_Bomb rev 2026-11-30); count per Keep
  0,0,0,0,2,2,2,4, top level 0,0,0,0,2,2,3,3 (3.2). Re-armed like the
  other traps.
- Camps: CAMPAIGN-LAYOUTS lists no Air Bombs in any level (Clash's goblin
  maps have none), so no camp changed; loot and winnability unchanged. No
  camp holds spells.
- Stand-in looks (shapes): the Chapel is a stone nave and bell tower with
  a blue spire and a glowing round window; the Sky Keg is a keg on a post
  with a little kite. A bolt is a tall white-blue shaft with a flash.

### 1.2 Training: [now] free and instant

- Clash removed troop training time on 27 Mar 2025 ("Clash Anytime" update,
  every troop's history). Training and spell brewing cost no resources and no
  time (Barracks and Spell Factory pages). Dark troop training cost was removed
  on 27 Jun 2022 (Minion history); the fetched pages do not date the Elixir
  troop cost removal.
- [classic] last Elixir costs seen in histories: Barbarian L1 15, L2 30;
  Archer L1 30, L2 60; Giant L1 150, L2 300, L3 750, L4 1,500. Last training
  times seen: Archer 24s, Minion 16s, Hog Rider 42s, Valkyrie 1m 10s, Golem
  4m 20s. The histories do not give a complete set, so a full classic table
  can't be built from this source.
- Army size is the sum of Army Camp capacity: 20 / 30 / 35 / 40 / 45 / 50 per
  camp level (levels 1-6), camps per TH 1,1,2,2,3,3,4,4, max camp level per TH
  1,2,3,4,5,6,6,6. So the full army is TH1 20, TH2 30, TH3 70, TH4 80, TH5 135,
  TH6 150, TH7 200, TH8 200 housing (Army Camp and Town Hall pages; the
  buildings file owns the camp itself).

### 1.3 Max troop and spell level per Town Hall

From Laboratory level per TH (TH3 1, TH4 2, TH5 3, TH6 4, TH7 5, TH8 6; Town
Hall page) and each level's "Laboratory Level Required". TH1-2 have no
Laboratory, so everything is level 1.

| Clash unit | Ours | TH1 | TH2 | TH3 | TH4 | TH5 | TH6 | TH7 | TH8 |
|---|---|---|---|---|---|---|---|---|---|
| Barbarian | Spearman | 1 | 1 | 2 | 2 | 3 | 3 | 4 | 5 |
| Archer | Bowman | 1 | 1 | 2 | 2 | 3 | 3 | 4 | 5 |
| Giant | Lancer | 1 | 1 | 1 | 2 | 2 | 3 | 4 | 5 |
| Goblin | Raider | - | 1 | 2 | 2 | 3 | 3 | 4 | 5 |
| Wall Breaker | Sapper | - | - | 1 | 2 | 2 | 3 | 4 | 5 |
| Balloon | none | - | - | - | 2 | 2 | 3 | 4 | 5 |
| Wizard | Battlemage | - | - | - | - | 2 | 3 | 4 | 5 |
| Healer | Priest | - | - | - | - | - | 1 | 2 | 3 |
| Dragon | none | - | - | - | - | - | - | 2 | 3 |
| P.E.K.K.A | Ironclad | - | - | - | - | - | - | - | 3 |
| Minion | none | - | - | - | - | - | - | 2 | 4 |
| Hog Rider | Battering Ram? | - | - | - | - | - | - | 2 | 4 |
| Valkyrie | none | - | - | - | - | - | - | - | 2 |
| Golem | none | - | - | - | - | - | - | - | 2 |
| Lightning Spell | Thunderbolt | - | - | - | - | 4 | 4 | 4 | 5 |
| Healing Spell | Mending | - | - | - | - | - | 3 | 4 | 5 |
| Rage Spell | Fury | - | - | - | - | - | - | 4 | 5 |
| Poison Spell | none | - | - | - | - | - | - | - | 2 |
| Earthquake Spell | none | - | - | - | - | - | - | - | 2 |


Laboratory (Scholar's Hall) build numbers: L1 5,000 Elixir 1m at TH3; L2 25,000
30m TH4; L3 50,000 2h TH5; L4 100,000 4h TH6; L5 200,000 8h TH7; L6 400,000 16h
TH8 (https://clashofclans.fandom.com/wiki/Laboratory, revision 2026-11-16).
One research at a time [K].

### 1.4 Per-level tables

Rows end at Laboratory 6 (the TH8 cap).

#### Barbarian (ours: Spearman)
| Level | Damage per Second | Damage per Attack | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|
| 1 | 9 | 9 | 45 | N/A | N/A | N/A |
| 2 | 12 | 12 | 54 | 10,000 | 30m | 1 |
| 3 | 15 | 15 | 65 | 50,000 | 1h | 3 |
| 4 | 18 | 18 | 85 | 130,000 | 2h | 5 |
| 5 | 23 | 23 | 105 | 300,000 | 4h | 6 |

Source: https://clashofclans.fandom.com/wiki/Barbarian/Home_Village (revision 2026-11-16)

#### Archer (ours: Bowman)
| Level | Damage per Second | Damage per Attack | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|
| 1 | 8 | 8 | 22 | N/A | N/A | N/A |
| 2 | 10 | 10 | 26 | 20,000 | 1h | 1 |
| 3 | 13 | 13 | 29 | 80,000 | 2h | 3 |
| 4 | 16 | 16 | 33 | 200,000 | 3h | 5 |
| 5 | 20 | 20 | 40 | 500,000 | 8h | 6 |

Source: https://clashofclans.fandom.com/wiki/Archer (revision 2026-11-16)

#### Giant (ours: Lancer)
| Level | Damage per Second | Damage per Attack | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|
| 1 | 12 | 24 | 400 | N/A | N/A | N/A |
| 2 | 15 | 30 | 500 | 40,000 | 2h | 2 |
| 3 | 20 | 40 | 600 | 150,000 | 4h | 4 |
| 4 | 24 | 48 | 700 | 400,000 | 6h | 5 |
| 5 | 31 | 62 | 900 | 800,000 | 12h | 6 |

Source: https://clashofclans.fandom.com/wiki/Giant (revision 2026-11-16)

#### Goblin (ours: Raider, draft)
| Level | Damage per Second | Damage per Attack | DPS on Resource Buildings | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|---|
| 1 | 11 | 11 | 22 | 25 | N/A | N/A | N/A |
| 2 | 14 | 14 | 28 | 30 | 45,000 | 2h | 1 |
| 3 | 19 | 19 | 38 | 36 | 100,000 | 3h | 3 |
| 4 | 24 | 24 | 48 | 50 | 500,000 | 6h | 5 |
| 5 | 32 | 32 | 64 | 65 | 700,000 | 12h | 6 |

Source: https://clashofclans.fandom.com/wiki/Goblin (revision 2026-11-16)

#### Wall Breaker (ours: Sapper)
| Level | Damage | Damage when destroyed | Damage vs. Walls | Damage when destroyed vs. Walls | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|---|---|
| 1 | 10 | 6 | 400 | 240 | 20 | N/A | N/A | N/A |
| 2 | 20 | 9 | 800 | 360 | 24 | 80,000 | 3h | 2 |
| 3 | 25 | 13 | 1,000 | 520 | 29 | 200,000 | 4h | 4 |
| 4 | 30 | 16 | 1,200 | 640 | 35 | 450,000 | 12h | 5 |
| 5 | 43 | 23 | 1,720 | 920 | 53 | 1,000,000 | 16h | 6 |

Source: https://clashofclans.fandom.com/wiki/Wall_Breaker (revision 2026-11-21)

#### Balloon (ours: Balloonist, placeholder name)
| Level | Damage per Second | Damage per Attack | Damage Upon Death | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|---|
| 1 | 25 | 75 | 25 | 150 | N/A | N/A | N/A |
| 2 | 32 | 96 | 32 | 180 | 100,000 | 4h | 2 |
| 3 | 48 | 144 | 48 | 216 | 400,000 | 6h | 4 |
| 4 | 72 | 216 | 72 | 280 | 720,000 | 18h | 5 |
| 5 | 108 | 324 | 108 | 390 | 1,300,000 | 1d | 6 |

Source: https://clashofclans.fandom.com/wiki/Balloon (revision 2026-11-16)

#### Wizard (ours: Battlemage, draft)
| Level | Damage per Second | Damage per Attack | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|
| 1 | 50 | 75 | 75 | N/A | N/A | N/A |
| 2 | 70 | 105 | 90 | 120,000 | 4h | 3 |
| 3 | 90 | 135 | 108 | 300,000 | 5h | 4 |
| 4 | 125 | 187.5 | 135 | 600,000 | 12h | 5 |
| 5 | 170 | 255 | 165 | 1,200,000 | 18h | 6 |

Source: https://clashofclans.fandom.com/wiki/Wizard (revision 2026-11-16)

#### Healer (ours: Priest, draft)
| Level | Healing per Second | Healing per Pulse | HPS on Heroes | HPP on Heroes | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|---|---|
| 1 | 36 | 25.2 | 19 | 13.3 | 500 | N/A | N/A | N/A |
| 2 | 48 | 33.6 | 26 | 18.2 | 700 | 450,000 | 12h | 5 |
| 3 | 60 | 42 | 33 | 23.1 | 900 | 900,000 | 1d | 6 |

Source: https://clashofclans.fandom.com/wiki/Healer (revision 2026-11-21)

#### Dragon (ours: none)
| Level | Damage per Second | Damage per Attack | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|
| 1 | 140 | 175 | 1,900 | N/A | N/A | N/A |
| 2 | 160 | 200 | 2,100 | 1,000,000 | 18h | 5 |
| 3 | 180 | 225 | 2,300 | 2,000,000 | 1d 12h | 6 |

Source: https://clashofclans.fandom.com/wiki/Dragon (revision 2026-11-16)

#### P.E.K.K.A (ours: Ironclad, draft)
| Level | Damage per Second | Damage per Attack | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|
| 1 | 260 | 468 | 3,000 | N/A | N/A | N/A |
| 2 | 290 | 522 | 3,500 | 600,000 | 12h | 6 |
| 3 | 320 | 576 | 4,000 | 1,300,000 | 18h | 6 |

Source: https://clashofclans.fandom.com/wiki/P.E.K.K.A (revision 2026-11-16)

#### Minion (ours: none)
| Level | Damage per Second | Damage per Hit | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|
| 1 | 38 | 38 | 58 | N/A | N/A | N/A |
| 2 | 41 | 41 | 63 | 1,000 | 6h | 5 |
| 3 | 44 | 44 | 68 | 2,500 | 8h | 6 |
| 4 | 47 | 47 | 73 | 5,000 | 12h | 6 |

Source: https://clashofclans.fandom.com/wiki/Minion (revision 2026-11-21)

#### Hog Rider (ours: Battering Ram?, draft)
| Level | Damage per Second | Damage per Hit | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|
| 1 | 60 | 60 | 270 | N/A | N/A | N/A |
| 2 | 70 | 70 | 312 | 2,000 | 10h | 5 |
| 3 | 80 | 80 | 370 | 3,500 | 18h | 6 |
| 4 | 92 | 92 | 430 | 5,000 | 1d | 6 |

Source: https://clashofclans.fandom.com/wiki/Hog_Rider (revision 2026-11-21)

#### Valkyrie (ours: none)
| Level | Damage per Second | Damage per Hit | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|
| 1 | 94 | 169.2 | 750 | N/A | N/A | N/A |
| 2 | 106 | 190.8 | 850 | 3,000 | 8h | 6 |

Source: https://clashofclans.fandom.com/wiki/Valkyrie (revision 2026-11-21)

#### Golem (ours: none)
| Level | Damage per Second | Damage per Hit | Damage Upon Death | Golemites spawned Upon Death | Hitpoints | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|---|---|
| 1 | 35 | 84 | 350 | 2 | 5,100 | N/A | N/A | N/A |
| 2 | 40 | 96 | 400 | 2 | 5,400 | 4,000 | 16h | 6 |

Source: https://clashofclans.fandom.com/wiki/Golem (revision 2026-11-21)


## 2. Spells (TH5 to TH8)

| Clash spell | Ours | Housing | Radius | Other fixed numbers | Factory level | Unlock |
|---|---|---|---|---|---|---|
| Lightning | Thunderbolt | 1 | 2 tiles | stuns 0.1s | Spell Factory 1 | TH5 |
| Healing | Mending | 2 | 5 tiles | 41 pulses, 0.3s apart | Spell Factory 2 | TH6 |
| Rage | Fury | 2 | 5 tiles | 60 pulses, 0.3s apart, boost lingers 1s | Spell Factory 3 | TH7 |
| Poison | none | 1 | 4 tiles | lasts 16s, hits ground and air | Dark Spell Factory 1 | TH8 |
| Earthquake | none | 1 | per level | hits buildings and walls, % of max HP | Dark Spell Factory 2 | TH8 |

Spell storage (Spell Factory capacity): L1 2, L2 4, L3 6 housing; Spell Factory
max level TH5 1, TH6 2, TH7 3, TH8 3; Dark Spell Factory TH8 max 2, capacity 1
each (https://clashofclans.fandom.com/wiki/Spell_Factory revision 2026-11-19;
https://clashofclans.fandom.com/wiki/Dark_Spell_Factory revision 2026-11-19).
Brewing is free and instant [now]. Jump and Freeze (Spell Factory 4) and Haste
(Dark Spell Factory 3) arrive at TH9 and are out of scope.

#### Lightning Spell (ours: Thunderbolt)
| Level | Damage | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|
| 1 | 150 | N/A | N/A | N/A |
| 2 | 180 | 50,000 | 2h | 1 |
| 3 | 210 | 100,000 | 4h | 2 |
| 4 | 240 | 200,000 | 6h | 3 |
| 5 | 270 | 600,000 | 1d | 6 |

Source: https://clashofclans.fandom.com/wiki/Lightning_Spell/Home_Village (revision 2026-11-25)

#### Healing Spell (ours: Mending)
Healing on heroes is the third column (55% of normal).
| Level | Total Healing | Healing per Pulse | Total Healing on Heroes | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|
| 1 | 615 | 15 | 338.25 | N/A | N/A | N/A |
| 2 | 820 | 20 | 451 | 75,000 | 3h | 2 |
| 3 | 1,025 | 25 | 563.75 | 150,000 | 6h | 4 |
| 4 | 1,230 | 30 | 676.5 | 300,000 | 12h | 5 |
| 5 | 1,435 | 35 | 789.25 | 900,000 | 1d | 6 |

Source: https://clashofclans.fandom.com/wiki/Healing_Spell/Home_Village (revision 2026-11-25)

#### Rage Spell (ours: Fury)
"Damage Increase" is the multiplier on the troop's damage; "Speed Increase" is
added to the in-game movement speed.
| Level | Damage Increase | Speed Increase | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|
| 1 | 130% | 20 | N/A | N/A | N/A |
| 2 | 140% | 22 | 400,000 | 6h | 3 |
| 3 | 150% | 24 | 800,000 | 12h | 4 |
| 4 | 160% | 26 | 1,000,000 | 1d | 5 |
| 5 | 170% | 28 | 2,000,000 | 2d | 6 |

Source: https://clashofclans.fandom.com/wiki/Rage_Spell/Home_Village (revision 2026-11-17)

#### Poison Spell (ours: none)
| Level | Max damage per second | Speed Decrease | Attack Rate Decrease | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|
| 1 | 90 | 26% | 35% | N/A | N/A | N/A |
| 2 | 115 | 30% | 40% | 5,000 | 6h | 6 |

Source: https://clashofclans.fandom.com/wiki/Poison_Spell (revision 2026-11-25)

#### Earthquake Spell (ours: none)
Damage is a percentage of each building's max hitpoints (the wiki marks L1 with
a footnote: repeated quakes on one building do less [K]).
| Level | Building Damage % | Troop Damage % | Radius | Research Cost | Research Time | Laboratory Level Required |
|---|---|---|---|---|---|---|
| 1 | 14.5%* | N/A | 3.5 tiles | N/A | N/A | N/A |
| 2 | 17% | N/A | 3.8 tiles | 6,000 | 12h | 6 |

Source: https://clashofclans.fandom.com/wiki/Earthquake_Spell (revision 2026-11-25)


## 3. Defences

### 3.1 Fixed stats

Range is in tiles. Clash measures range from the building's centre [K].

| Clash defence | Ours | Size | Range | Attack speed | Damage type | Targets | Unlock |
|---|---|---|---|---|---|---|---|
| Cannon | Ballista | 3x3 | 9 | 0.8s | single target | ground | TH1 |
| Archer Tower | Watchtower | 3x3 | 10 | 0.5s | single target | ground and air | TH2 |
| Mortar | Trebuchet | 3x3 | 4 to 11 (blind inside 4) | 5s | splash 1.5 tiles, knocks small troops back | ground | TH3 |
| Air Defense | none | 3x3 | 10 | 1s | single target | air only | TH4 |
| Wizard Tower | Mage Tower | 3x3 | 7 | 1.3s | splash 1 tile | ground and air | TH5 |
| Air Sweeper | none | 2x2 | 1 to 15 | 5s | no damage; pushes air units back (push per level); fires in a 90-degree arc, faces one of 8 directions | air only | TH6 |
| Hidden Tesla | Arcane Spire | 2x2 | 7 (pops up when a troop comes within 6) | 0.6s | single target | ground and air | TH7 |
| Bomb Tower | Powder Tower | 3x3 | 6 | 1.1s | splash 1.5 tiles; blasts when destroyed (per level) | ground | TH8 |

Sources: each defence's page (revision dates under the per-level tables).
Mortar knockback of small troops is 2 tiles for Barbarians (Barbarian page).
Defences pick the nearest troop in range and keep shooting it until it dies or
leaves range [K].

### 3.2 Count and max level per Town Hall

Count (how many you may build) and max level, TH1 to TH8
(https://clashofclans.fandom.com/wiki/Town_Hall, revision 2026-11-28).

| Clash | Ours | Count TH1-8 | Max level TH1-8 |
|---|---|---|---|
| Cannon | Ballista | 1, 2, 2, 2, 3, 3, 5, 5 | 2, 3, 4, 5, 6, 7, 8, 10 |
| Archer Tower | Watchtower | -, 1, 1, 2, 3, 3, 4, 5 | -, 2, 3, 4, 6, 7, 8, 10 |
| Wall | walls | -, 25, 50, 75, 100, 125, 175, 225 | -, 2, 3, 4, 5, 6, 7, 8 |
| Mortar | Trebuchet | -, -, 1, 1, 1, 2, 3, 4 | -, -, 1, 2, 3, 4, 5, 6 |
| Air Defense | none | -, -, -, 1, 1, 2, 3, 3 | -, -, -, 2, 3, 4, 5, 6 |
| Wizard Tower | Mage Tower | -, -, -, -, 1, 2, 2, 3 | -, -, -, -, 2, 3, 4, 6 |
| Air Sweeper | none | -, -, -, -, -, 1, 1, 1 | -, -, -, -, -, 2, 3, 4 |
| Hidden Tesla | Arcane Spire | -, -, -, -, -, -, 2, 3 | -, -, -, -, -, -, 3, 6 |
| Bomb Tower | Powder Tower | -, -, -, -, -, -, -, 1 | -, -, -, -, -, -, -, 2 |

### 3.3 Per-level tables

Build Cost is Gold. Rows end at "Town Hall Level Required" 8.

#### Cannon (ours: Ballista)
The Gear Up (Double Cannon) table on the page is a TH7+ side option and is left out.
| Level | Damage per Second | Damage per Shot | Hitpoints | Build Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|---|---|
| 1 | 7 | 5.6 | 300 | 250 | 5s | 1 |
| 2 | 10 | 8 | 360 | 1,000 | 30s | 1 |
| 3 | 13 | 10.4 | 420 | 4,000 | 2m | 2 |
| 4 | 17 | 13.6 | 500 | 16,000 | 20m | 3 |
| 5 | 23 | 18.4 | 600 | 50,000 | 30m | 4 |
| 6 | 30 | 24 | 660 | 60,000 | 1h | 5 |
| 7 | 40 | 32 | 730 | 100,000 | 2h | 6 |
| 8 | 48 | 38.4 | 800 | 160,000 | 3h | 7 |
| 9 | 56 | 44.8 | 880 | 250,000 | 3h 30m | 8 |
| 10 | 64 | 51.2 | 960 | 330,000 | 4h | 8 |

Source: https://clashofclans.fandom.com/wiki/Cannon/Home_Village (revision 2026-11-14)

#### Archer Tower (ours: Watchtower)
| Level | Damage per Second | Damage per Shot | Hitpoints | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|---|---|
| 1 | 11 | 5.5 | 380 | 1,000 | 15s | 2 |
| 2 | 15 | 7.5 | 420 | 2,000 | 2m | 2 |
| 3 | 19 | 9.5 | 460 | 5,000 | 20m | 3 |
| 4 | 25 | 12.5 | 500 | 20,000 | 1h | 4 |
| 5 | 30 | 15 | 540 | 70,000 | 1h 30m | 5 |
| 6 | 35 | 17.5 | 580 | 80,000 | 2h | 5 |
| 7 | 42 | 21 | 630 | 150,000 | 3h | 6 |
| 8 | 48 | 24 | 690 | 200,000 | 4h | 7 |
| 9 | 56 | 28 | 750 | 400,000 | 5h | 8 |
| 10 | 63 | 31.5 | 810 | 460,000 | 6h | 8 |

Source: https://clashofclans.fandom.com/wiki/Archer_Tower/Home_Village (revision 2026-11-14)

#### Mortar (ours: Trebuchet)
Damage per Hit lands on every ground troop in the 1.5-tile splash.
| Level | Damage per Second | Damage per Hit | Hitpoints | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|---|---|
| 1 | 4 | 20 | 400 | 5,000 | 30m | 3 |
| 2 | 5 | 25 | 450 | 25,000 | 1h | 4 |
| 3 | 6 | 30 | 500 | 90,000 | 2h | 5 |
| 4 | 7 | 35 | 550 | 180,000 | 3h | 6 |
| 5 | 9 | 45 | 600 | 300,000 | 6h | 7 |
| 6 | 11 | 55 | 650 | 500,000 | 8h | 8 |

Source: https://clashofclans.fandom.com/wiki/Mortar (revision 2026-11-19)

#### Air Defense (ours: Skyguard, placeholder name)
| Level | Damage per Second | Damage per Attack | Hitpoints | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|---|---|
| 1 | 80 | 80 | 800 | 22,000 | 1h | 4 |
| 2 | 110 | 110 | 850 | 90,000 | 2h | 4 |
| 3 | 140 | 140 | 900 | 210,000 | 6h | 5 |
| 4 | 160 | 160 | 950 | 500,000 | 12h | 6 |
| 5 | 190 | 190 | 1,000 | 800,000 | 18h | 7 |
| 6 | 230 | 230 | 1,050 | 1,000,000 | 1d | 8 |

Source: https://clashofclans.fandom.com/wiki/Air_Defense/Home_Village (revision 2026-11-19)

#### Wizard Tower (ours: Mage Tower)
| Level | Damage per Second | Damage per Shot | Hitpoints | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|---|---|
| 1 | 11 | 14.3 | 620 | 100,000 | 1h | 5 |
| 2 | 13 | 16.9 | 650 | 150,000 | 1h 30m | 5 |
| 3 | 16 | 20.8 | 680 | 250,000 | 4h | 6 |
| 4 | 20 | 26 | 730 | 400,000 | 8h | 7 |
| 5 | 24 | 31.2 | 840 | 550,000 | 10h | 8 |
| 6 | 32 | 41.6 | 960 | 660,000 | 12h | 8 |

Source: https://clashofclans.fandom.com/wiki/Wizard_Tower (revision 2026-11-21)

#### Air Sweeper (ours: none)
| Level | Push Strength | Hitpoints | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|---|
| 1 | 1.6 tiles | 750 | 200,000 | 4h | 6 |
| 2 | 2.0 tiles | 800 | 300,000 | 6h | 6 |
| 3 | 2.4 tiles | 850 | 450,000 | 8h | 7 |
| 4 | 2.8 tiles | 900 | 800,000 | 12h | 8 |

Source: https://clashofclans.fandom.com/wiki/Air_Sweeper (revision 2026-11-13)

#### Hidden Tesla (ours: Arcane Spire)
| Level | Damage per Second | Damage per Shot | Hitpoints | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|---|---|
| 1 | 34 | 20.4 | 600 | 250,000 | 2h | 7 |
| 2 | 40 | 24 | 630 | 350,000 | 3h | 7 |
| 3 | 48 | 28.8 | 660 | 500,000 | 4h | 7 |
| 4 | 55 | 33 | 690 | 600,000 | 6h | 8 |
| 5 | 64 | 38.4 | 730 | 800,000 | 12h | 8 |
| 6 | 75 | 45 | 770 | 1,200,000 | 1d | 8 |

Source: https://clashofclans.fandom.com/wiki/Hidden_Tesla/Home_Village (revision 2026-11-19)

#### Bomb Tower (ours: Powder Tower)
| Level | Damage per Second | Damage per Shot | Damage when destroyed | Hitpoints | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|---|---|---|
| 1 | 24 | 26.4 | 150 | 650 | 700,000 | 12h | 8 |
| 2 | 28 | 30.8 | 180 | 700 | 1,000,000 | 18h | 8 |

Source: https://clashofclans.fandom.com/wiki/Bomb_Tower/Home_Village (revision 2026-11-19)


## 4. Traps

All traps: hidden from the attacker, fire once per battle, and re-arm for free
by themselves the next time the owner logs in (re-arm costs were removed; Bomb
and Giant Bomb histories).

| Clash trap | Ours | Size | Trigger radius | Damage radius | Hits | Favourite | Unlock |
|---|---|---|---|---|---|---|---|
| Bomb | Powder Keg | 1x1 | 1.5 tiles | 3 tiles | ground, splash | none | TH3 |
| Spring Trap | Snare | 1x1 | 1 tile | single | ground; flings off the map any troop whose housing fits the spring's capacity | highest-housing troop | TH4 |
| Air Bomb | none | 1x1 | 4 tiles | 3 tiles | air, splash | none | TH5 |
| Giant Bomb | Great Keg | 2x2 | 2 tiles | 3 to 4 tiles (per level) | ground, splash | none | TH6 |
| Seeking Air Mine | none | 1x1 | 4 tiles | single | air | none | TH7 |
| Skeleton Trap | none | 1x1 | 5 tiles | - | spawns Skeletons (ground mode in the table; can be set to air [K]) | none | TH8 |

Count and max level per Town Hall (Town Hall page, revision 2026-11-28):

| Clash trap | Ours | Count TH1-8 | Max level TH1-8 |
|---|---|---|---|
| Bomb | Powder Keg | -, -, 2, 2, 4, 4, 6, 6 | -, -, 2, 2, 3, 3, 4, 5 |
| Spring Trap | Snare | -, -, -, 2, 2, 4, 4, 6 | -, -, -, 1, 1, 1, 2, 3 |
| Air Bomb | none | -, -, -, -, 2, 2, 2, 4 | -, -, -, -, 2, 2, 3, 3 |
| Giant Bomb | Great Keg | -, -, -, -, -, 1, 2, 3 | -, -, -, -, -, 2, 2, 3 |
| Seeking Air Mine | none | -, -, -, -, -, -, 1, 2 | -, -, -, -, -, -, 1, 1 |
| Skeleton Trap | none | -, -, -, -, -, -, -, 2 | -, -, -, -, -, -, -, 2 |

Total traps per TH: TH3 2, TH4 4, TH5 8, TH6 11, TH7 15, TH8 23 (Town Hall page).
Our draft has 0, 0, 2, 4, 6, 8, 11, 14 for Keep 1-8: equal to Clash up to
Keep 4, then lower (Clash 8, 11, 15, 23). Our draft's wall counts (25 to 225)
already equal Clash's.

#### Bomb (ours: Powder Keg)
| Level | Damage | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|
| 1 | 20 | 400 | N/A | 3 |
| 2 | 24 | 1,000 | 1m | 3 |
| 3 | 29 | 10,000 | 5m | 5 |
| 4 | 35 | 40,000 | 40m | 7 |
| 5 | 42 | 100,000 | 1h | 8 |

Source: https://clashofclans.fandom.com/wiki/Bomb (revision 2026-11-19)

#### Spring Trap (ours: Snare)
"Spring Capacity" is the housing space it can fling (Level 1 flings but deals no damage).
| Level | Spring Capacity | Damage | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|---|
| 1 | 10 | 0 | 2,000 | N/A | 4 |
| 2 | 12 | 250 | 130,000 | 1h | 7 |
| 3 | 14 | 300 | 240,000 | 2h | 8 |

Source: https://clashofclans.fandom.com/wiki/Spring_Trap/Home_Village (revision 2026-11-28)

#### Air Bomb (ours: none)
| Level | Damage | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|
| 1 | 100 | 4,000 | N/A | 5 |
| 2 | 120 | 20,000 | 30m | 5 |
| 3 | 144 | 75,000 | 1h | 7 |

Source: https://clashofclans.fandom.com/wiki/Air_Bomb (revision 2026-11-30)

#### Giant Bomb (ours: Great Keg)
| Level | Damage | Damage Radius | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|---|
| 1 | 175 | 3 tiles | 12,500 | N/A | 6 |
| 2 | 200 | 3.5 tiles | 75,000 | 1h | 6 |
| 3 | 225 | 3.5 tiles | 220,000 | 3h | 8 |

Source: https://clashofclans.fandom.com/wiki/Giant_Bomb (revision 2026-11-19)

#### Seeking Air Mine (ours: none)
| Level | Damage | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|
| 1 | 1,500 | 12,000 | N/A | 7 |

Source: https://clashofclans.fandom.com/wiki/Seeking_Air_Mine (revision 2026-11-19)

#### Skeleton Trap (ours: none)
Each Skeleton: 0.7s attack speed, 0.4 range, speed 24, melee ground. Skeleton
level 1: 25 DPS, 17.5 per hit, 30 HP.
| Level | Spawned Units | Skeleton Level | Cost | Build Time | Town Hall Level Required |
|---|---|---|---|---|---|
| 1 | 2 | 1 | 6,000 | N/A | 8 |
| 2 | 3 | 1 | 250,000 | 5h | 8 |

Source: https://clashofclans.fandom.com/wiki/Skeleton_Trap (revision 2026-11-28)


## 5. Walls

Walls are 1x1, have hitpoints only, and do not count toward destruction %. Air
troops never target them (Wall page). Level 1 is placed free.

| Level | Hitpoints | Gold cost | Elixir cost (alternative) | Wall Rings | Town Hall required |
|---|---|---|---|---|---|
| 1 | 100 | 0 | - | - | 2 |
| 2 | 200 | 1,000 | - | 1 | 2 |
| 3 | 400 | 5,000 | - | 1 | 3 |
| 4 | 800 | 10,000 | - | 1 | 4 |
| 5 | 1,200 | 20,000 | 20,000 | 1 | 5 |
| 6 | 1,800 | 30,000 | 30,000 | 1 | 6 |
| 7 | 2,400 | 50,000 | 50,000 | 1 | 7 |
| 8 | 3,000 | 75,000 | 75,000 | 1 | 8 |

Source: https://clashofclans.fandom.com/wiki/Wall/Home_Village (revision 2026-11-19).
Counts per TH are in 3.2. Upgrades are instant, no builder [K].

## 6. Heroes: Barbarian King

Fixed: melee, ground only, speed 16 (2.0 tiles/s), attack speed 1.2s, range 1
tile, defends a 9-tile area around his Hero Banner (TH7+). Upgrades cost Dark
Elixir. Ability once per battle: heals him (Health Recovery column) and fires
his equipment (default: Barbarian Puppet summons raged Barbarians; Rage Vial
enrages him). Heroes no longer need time to recover after a battle (regeneration
removed 27 Mar 2025). Heroes and Hero Banners do not count toward destruction %.

TH4 to TH6: he can be used in attacks at a fixed level 1 with stats scaled by
Town Hall (TH4 50%, TH5 75%, TH6 100%), cannot be upgraded and does not defend
(no Hero Banner before TH7). Hero Hall L1 (30,000, 1h, TH4) unlocks him; Hero
Hall L2 (TH8) unlocks the Archer Queen (https://clashofclans.fandom.com/wiki/Hero_Hall
revision 2026-11-27).

| Level | DPS | Damage per hit | Hitpoints | Health recovery | Upgrade cost (DE) | Upgrade time | TH |
|---|---|---|---|---|---|---|---|
| 1 at TH4 | 51 | 61.2 | 722.5 | 100 | - | - | 4 |
| 1 at TH5 | 76.5 | 91.8 | 1,083.75 | 150 | - | - | 5 |
| 1 at TH6 | 102 | 122.4 | 1,445 | 200 | - | - | 6 |
| 2 | 104 | 124.8 | 1,481 | 200 | 5,000 | 2h | 7 |
| 3 | 105 | 126 | 1,518 | 200 | 5,500 | 4h | 7 |
| 4 | 108 | 129.6 | 1,556 | 200 | 6,000 | 8h | 7 |
| 5 | 110 | 132 | 1,595 | 250 | 6,500 | 10h | 7 |
| 6 | 112 | 134.4 | 1,635 | 250 | 7,000 | 12h | 7 |
| 7 | 115 | 138 | 1,675 | 250 | 7,500 | 14h | 7 |
| 8 | 116 | 139.2 | 1,717 | 250 | 8,000 | 16h | 7 |
| 9 | 119 | 142.8 | 1,760 | 250 | 8,500 | 18h | 7 |
| 10 | 122 | 146.4 | 1,805 | 310 | 10,000 | 20h | 7 |
| 11 to 20 | 124 to 148 (+2 to 3 a level) | 148.8 to 177.6 | 1,850 to 2,309 | 310 (15+: 375, 20: 450) | 10,500 to 15,000 (+500 a level) | 22h, then 1d | 8 |

Source: https://clashofclans.fandom.com/wiki/Barbarian_King (revision 2026-11-29).
Levels 11-20 exact: DPS 124, 127, 129, 132, 134, 137, 139, 143, 145, 148;
HP 1,850, 1,896, 1,943, 1,992, 2,042, 2,093, 2,145, 2,198, 2,253, 2,309.

## 7. Battle rules

Source unless tagged: https://clashofclans.fandom.com/wiki/Multiplayer_Battles (revision 2026-09-01).

| Rule | Clash | Ours today (`battle.rs`) |
|---|---|---|
| Scouting time before the clock starts | 30s; the 3-minute clock starts at the first drop, or when the 30s run out | none: clock starts at once |
| Battle length | 3 minutes | 150s (`BATTLE_TICKS`) |
| Early end | "End Battle" ends early once you have 1 star; before that only "Surrender" (a loss) | surrender any time |
| Where you can drop | anywhere on the map except on a building or within 1 tile around it (the red area) [K]; non-defensive buildings and stray walls push that area outward (Layouts page) | same 1-tile red border (`can_deploy`) |
| Destruction % | buildings destroyed / buildings, rounded **up** to a whole %; walls, traps, Clan Castle troops, heroes and Hero Banners don't count | rounded **down**; no walls or traps yet |
| Stars | 1 for 50%, 1 for the Town Hall, 1 for 100%; a win is at least 1 star | same rules (with round-down %) |
| 50% with an odd count | n odd and over 50: (n-1)/2 buildings already shows 50% (round-up) | needs n/2 |
| Troops left over | troops not dropped go home; dropped troops are used up [K] | dropped are used up; undropped stay (`alive` / reserve) |
| Single-player levels | no time limit, no trophies, no league bonus, no Star Bonus stars, loot once per level (Single Player Campaign page) | 150s clock, camps refill daily |

Troop targeting (AI). Source: https://clashofclans.fandom.com/wiki/Flammy%27s_Strategy_Guides/Unit_Strengths,_AI,_and_Pathfinding_Guide
(revision 2024-09-11), troop pages, Wall page, Clan Castle page.
- A troop goes for the nearest building of its preferred type; when none is
  left it goes for the nearest building of any type (Giant, Goblin, Balloon,
  Hog Rider, Golem). Troops with no preference go for the nearest building.
- Ranged troops with no preference pick the nearest target they can reach;
  something just out of range behind walls is skipped for the next reachable
  one. An Archer can't hit a building sitting a wall plus two empty tiles away.
- Walls: a ground troop whose target is walled in will hit the wall if the way
  around is much longer (about 15-20 tiles more); once it starts on a wall it
  keeps going until that wall breaks or another nearby wall opens a way in. It
  does not re-target just because its building died.
- Air troops ignore walls. Wall Breakers seek walls that enclose buildings.
- Troops with no preferred target go for defending Clan Castle troops first,
  even breaking walls to reach them (Clan Castle page).
- Healers lock on the nearest hurt ground ally and follow it.

Clan Castle (defence). Troops inside defend when an attacker comes within 13
tiles (trigger radius); the owner can set Guard or Sleep mode. Capacity by
level: L1 10 troops, L2 15, L3 20, L4 25 + 1 spell. Max level TH2-8: 1 (rebuild
for 10,000 at TH2), 1, 2, 2, 3, 3, 4 (https://clashofclans.fandom.com/wiki/Clan_Castle
revision 2026-11-19; Town Hall page). Needs clans, which we don't have.

## 8. Single-player (goblin) campaign: first levels

Source: https://clashofclans.fandom.com/wiki/Single_Player_Campaign (revision 2026-11-03).
Each level's loot can be taken once; damage does not carry over between tries;
no time limit; Goblin Hall HP equals a player Town Hall of the same level;
Goblin Hut 2x2, 250 HP, counts for %.

| # | Level | Gold | Elixir | Suggested TH | What is in it |
|---|---|---|---|---|---|
| 1 | Payback | 500 | 500 | 1 (tutorial) | 1 Cannon (odd one), Goblin Hall |
| 2 | Goblin Forest | 500 | 500 | 1 (tutorial) | 1 Archer Tower L1, Goblin Hut, L1 walls, Goblin Hall |
| 3 | Goblin Outpost | 1,500 | 1,500 | 2 | 2 Cannons L1, L1 walls, Goblin Hut, Goblin Hall |
| 4 | Rocky Fort | 2,500 | 2,500 | 3 | Cannons L1, L1, L2; L2 walls |
| 5 | Goblin Gauntlet | 3,000 | 3,000 | 2 | 2 Cannons L1, L1 walls, Bombs in the passage |
| 6 | Cannonball Run | 4,000 | 4,000 | 4 | 3 Cannons L1, L1 walls, Bombs |
| 7 | Two Smoking Barrels | 5,000 | 5,000 | 3 | Cannons L4 and L1, L1 walls, Bombs |
| 8 | Gold Rush | 8,000 | 4,000 | 4 | - |
| 9 | Maginot Line | 8,000 | 8,000 | 4 | - |
| 10 | Rat Valley | 8,000 | 12,000 | 4 | - |
| 11 | Brute Force | 10,000 | 14,000 | 4 | - |
| 12 | Gobbotown | 20,000 | 10,000 | 5 | - |
| 13 | M is for Mortar | 14,000 | 14,000 | 5 | - |
| 14 | Megablaster | 20,000 | 10,000 | 5 | - |
| 15 | Immovable Object | 16,000 | 16,000 | 5 | - |
| 16 | Fort Knobs | 17,000 | 17,000 | 5 | - |
| 17 | Watchtower | 16,000 | 20,000 | 5 | - |
| 18 | Fool's Gold | 24,000 | 14,000 | 5 | - |
| 19-26 | (8 levels) | 15,000 to 45,000 | 20,000 to 45,000 | 6 | - |
| 27-34 | (8 levels) | 20,000 to 150,000 | 2,000 to 140,000 | 7 | - |
| 35-39 | (first 5 of TH8) | 2,000 to 140,000 | 110,000 to 270,000 | 8 | - |

Total for levels 1-18: 178,000 Gold and 156,000 Elixir (sum of the rows above).
(The tutorial hands out 3 Wizards for level 1.)

## 9. Multiplayer: loot

### 9.1 Loot available from storages (Gold and Elixir; Dark Elixir from TH7)

For each storage (the Town Hall counts as a storage), Clash works out two
numbers and takes the smaller:
- A: what that storage holds x the Town Hall's percentage (rounded down).
- B: (that storage's share of everything stored) x the loot cap, rounded to the
  nearest 10,000 (to 1,000 / 100 / 1 for results under 10,000 / 1,000 / 100).
Then the Town Hall difference multiplier (9.3) is applied.

| Defender TH | % of stored Gold/Elixir | Gold/Elixir loot cap | Stored amount that reaches the cap | % of stored DE | DE cap |
|---|---|---|---|---|---|
| 1 | 20% | 500 | 2,500 | - | - |
| 2 | 20% | 1,700 | 8,500 | - | - |
| 3 | 20% | 20,000 | 100,000 | - | - |
| 4 | 20% | 100,000 | 500,000 | - | - |
| 5 | 20% | 200,000 | 1,000,000 | - | - |
| 6 | 20% | 200,000 | 1,000,000 | - | - |
| 7 | 18% | 360,000 | 2,000,000 | 6% | 1,200 |
| 8 | 16% | 480,000 | 3,000,000 | 6% | 2,400 |

Source: https://clashofclans.fandom.com/wiki/Template:Loot_Availability (revision 2025-11-24).
The TH1-4 caps are marked "from game files" and equal 20% of the max storage at
those levels, so in practice it is just 20%. Conflict: the Multiplayer Battles
page lists 200,000 for TH1-6 and 2,000 DE at TH7; the template is the more
detailed table and is used here.

Storage split: Gold and Elixir are spread evenly over the storages and the Town
Hall (3 ways at TH3-7, 4 at TH8), with a precise fill rule on the Multiplayer
Battles page; Dark Elixir goes 4:1 storage to Town Hall. The Town Hall and the
Clan Castle only give their loot when destroyed; storages and collectors give
loot bit by bit as they take damage [K].

### 9.2 Loot from collectors and the Treasury

- Gold Mines and Elixir Collectors: 50% of what they hold, no cap but their own
  capacity. Max per collector TH1-8: 1,000 / 5,000 / 30,000 / 100,000 /
  250,000 / 300,000 / 450,000 / 600,000 (template above).
- Dark Elixir Drills: 75% (TH7 max 405, TH8 810 per drill).
- Clan Castle Treasury: 3% of what it holds (TH3 cap 18,000 ... TH8 90,000).
  Not changed by the Town Hall multiplier.

### 9.3 Town Hall difference multiplier

Applies to storages and collectors (not the Treasury, not the league bonus).

| Defender vs attacker | Loot you get |
|---|---|
| 4+ levels higher | 200% |
| 3 higher | 175% |
| 2 higher | 150% |
| 1 higher | 120% |
| same | 100% |
| 1 lower | 80% |
| 2 lower | 50% |
| 3 lower | 25% |
| 4+ lower | 5% |

Source: Template:Loot_Availability (revision 2025-11-24).

### 9.4 Search ("Next") cost, Gold, per attacker TH

TH1 5, TH2 10, TH3 50, TH4 100, TH5 150, TH6 250, TH7 350, TH8 550. Paid on
every search and every Next (Multiplayer Battles page).

### 9.5 League bonus and Star Bonus

- League bonus is paid on top of stolen loot for a win: 1.6% of the bonus per
  destruction % up to 50% (so 50% gives 80%, rounded down), then 1% per % up to
  70% (full bonus at 70%+). Stars don't matter beyond winning; losses get none.
- [now] amounts (Ranked Battles era, by league and TH;
  https://clashofclans.fandom.com/wiki/Template:RankedBattleLoot and
  Template:RankedBattleLoot/Base, revision 2026-11-29): TH7 unranked 900
  Gold/Elixir + 90 DE; TH7 Skeleton 1 1,000 + 100. TH8 unranked 1,800 + 140;
  TH8 Skeleton 2 (its floor) 2,000 + 150, Skeleton 3 3,000 + 200. TH1-6 also
  get a bonus "at a reduced amount" but the fetched pages give no numbers for
  them.
- Star Bonus (5 stars in battles; resets 24h after the 5th star; at most 2
  stacked; paid into the Treasury). Gold/Elixir by TH: TH3 40,000, TH4 50,000,
  TH5 60,000, TH6 150,000, TH7 300,000 (+1,500 DE), TH8 400,000 (+2,000 DE).
  Upgrading the Town Hall to 4+ gives 4x Star Bonus for 3-5 days
  (https://clashofclans.fandom.com/wiki/Star_Bonus, revision 2026-11-29).

## 10. Multiplayer: trophies, leagues, matchmaking

Clash split its PvP on 6 Oct 2025 (Ranked Battle update):

**[now]** Unranked "Battles": matched mainly by Town Hall level; no trophies
won or lost. Ranked Battles (unlock TH7): weekly groups of up to 100 players
in one league, 6-30 attacks and defences a week by league (lowest leagues 6),
no Next, defenders lose no loot (loot is generated), no shield, no revenge.
Trophies per ranked attack (max 40): 3 stars 40; 2 stars 16 + 1 per 3% over 50%
(98% 2-star = 32); 1 star 5 + 1 per 9% (91% 1-star = 15); 0 stars 1 per 10%
(nothing under 10%). The defender gets 40 minus the attacker's trophies (all 40
on a 0-star). Trophies can't be lost and reset weekly; top of the group
promotes, bottom demotes (Skeleton 1-3: 50% promote, 5% demote). League floor:
TH7 Skeleton 1, TH8 Skeleton 2.
Source: https://clashofclans.fandom.com/wiki/Ranked_Battles (revision 2026-11-17).

**[classic]** (before Oct 2025; what most TH1-8 guides and videos show):
- Matching by trophies (within about 600) and Town Hall as close as possible.
- Trophy offer depends on the trophy gap: equal trophies offer about 22 to win
  and 7 to lose; a defender about 600 higher offers about 43 to win and 1 to
  lose. Max offer 59 (44 after Mar 2025), max 39 gained on a defence (14 after
  Mar 2025). From Mar 2025: 1 star wins 1 trophy (2 if the offer is 30+), 2
  stars win a third of the offer, 3 stars all of it.
- Trophies never go below 0. Leagues start at 400 trophies (Bronze III);
  each league has 3 divisions; you drop a division 100 trophies under its
  floor (50 in Bronze II and I); under 300 you are unranked.
Source: https://clashofclans.fandom.com/wiki/Trophies (revision 2026-05-02),
https://clashofclans.fandom.com/wiki/Trophy_Leagues (revision 2025-10-06).
The classic per-league bonus amounts live in a template not fetched here.

## 11. Shields, guard, revenge

| Rule | [now] (2026) | [classic] (Champion III and below) |
|---|---|---|
| Shield trigger | attacker takes at least 30% of available loot (1 DE = 100 Gold/Elixir) | attacker destroys 30%+ (and, until removed, deploys a third of a full army) |
| Shield length | 8h flat | 30-59%: 12h; 60-89%: 14h; 90-100%: 16h |
| Starting shield | 3 days | 3 days |
| Bought shields (gems) | 1 day (4-day cooldown), 2 days (7-day), 7 days (35-day) | same |
| Attacking while shielded | does not shorten the shield (Shield page) | attacking cut the shield short [K] |
| Village Guard | removed (page marked removed) | 15 min after a shield ends or after a defence with no shield (30 min in older versions); 2h buyable once a day |
| Personal break | removed Oct 2023 | 4h online, then 6 min forced offline |
| Revenge | 12h window from the end of the attack; attacks a snapshot of the attacker's base; loot topped up to at least what you lost; gives no shield; not allowed on a revenge | similar |

Sources: https://clashofclans.fandom.com/wiki/Shield (revision 2026-03-29; the
12/14/16h table is in the page's retired section),
https://clashofclans.fandom.com/wiki/Guard (revision 2025-10-09),
Multiplayer Battles page (revenge).

## What changes in our code

Read: `village/logic/src/battle.rs`, `fight.rs`, `economy.rs` (troops, kinds,
save), and the tests in `logic/tests/battle.rs`, `balance.rs`, `sim.rs`,
`save.rs`. No code was changed. SAVE_CONTRACT = a change that `valid()` or
`decode` reads, so it needs a SAVE_CONTRACT bump (now 6), a migration and a
frozen old save (village/CLAUDE.md).

### Assumptions to confirm with Conner (one line each)
1. PvP rules: this spec assumes **[classic]** trophies + 12/14/16h shields for
   our first PvP (ROADMAP step 6 says "10% loot, 8 h shield", which matches
   neither Clash's 20% nor its classic shield). [now] Ranked Battles is a much
   bigger build.
2. Training: Clash is now free and instant. Our army costs Grain and takes
   time (`Troop::cost`, `train_secs`), which is an Elixir sink the economy
   file may rely on. Exact Clash = remove both.
3. Map size: Clash ranges assume a 44x44 village [K]; our `GRID` is 30. Using
   Clash ranges as-is makes a Ballista (9 tiles) cover far more of our map.

### Constants that change

| Where | Today | Clash value | SAVE_CONTRACT? |
|---|---|---|---|
| `battle.rs` `BATTLE_TICKS` | 150s | 180s, plus a 30s scouting phase before the clock | no |
| `battle.rs` `percent()` | rounds down | rounds up (`div_ceil`) | no (stars are saved per camp, but only as a best-of; old values stay valid) |
| `battle.rs` `troop_stats` Fighter (Spearman) | 55 HP, 9 per 1s, 1.5 t/s, reach 0.7 | 45 HP, 9 per 1s, 2.2 t/s, range 0.4 (levels in 1.4) | no |
| `troop_stats` Archer (Bowman) | 24 HP, 8 per 1s, 1.5 t/s, reach 4.0 | 22 HP, 8 per 1s, 3.0 t/s, range 3.5 | no |
| `troop_stats` Brute (Lancer) | 360 HP, 12 per 1s, 0.9 t/s, reach 0.7 | 400 HP, 24 per 2s, 1.5 t/s, range 1 | no |
| `TROOP_SCALE` (level from Barracks) | +15% steps | per-level tables in 1.4; level comes from Laboratory research, not Barracks | yes, once research levels are saved (new save field) |
| `economy.rs` `Troop::housing` Brute | 6 | 5 | **yes** (housing is read by `valid` and the over-housing clamp) |
| `Troop::barracks_level` | Brute 2 | Archer 2, Giant 3 (Barracks levels) | no (training rule only) |
| `Troop::cost`, `train_secs` | 30/60/280 Grain; 6/10/24s | 0 and 0 [now] | no, but queued troops in saves become instantly trained (migration should finish the queue) |
| `battle.rs` `defense()` Cannon (Ballista) | 28 per 0.9s, range 7.5 + half footprint | L1 5.6 per 0.8s (7 DPS), range 9 from centre; levels in 3.3 | no |
| `defense()` ArcherTower (Watchtower) | 14 per 0.45s, range 8.5 + half | L1 5.5 per 0.5s (11 DPS), range 10; levels in 3.3 | no |
| `building_hp` Cannon / ArcherTower | 900 x `BUILDING_HP_SCALE` | Cannon 300, 360, 420, 500, 600, 660, 730, 800, 880, 960; Archer Tower 380 ... 810 (3.3) | no |
| `Kind::max_count` Cannon | 2,2,3,3,4,4,5,5 | 1,2,2,2,3,3,5,5 | **yes** (`max_count` read by `valid`) |
| `Kind::max_count` ArcherTower | 0,1,2,2,3,3,4,4 | 0,1,1,2,3,3,4,5 | **yes** |
| `Kind::max_level` + "level <= Keep" rule | 8 for all, level capped by Keep level | per kind per TH (Cannon reaches 10 at TH8, Archer Tower 10); needs a per-TH cap table | **yes** (`max_level` and the level check are in `valid`/`decode`) |
| `Kind::cost` / `build_secs` Cannon, ArcherTower | ours | Gold and time columns in 3.3 (L1 Cannon 250 Gold 5s) | no (but the buildings helper may own these) |
| `CAMPS` (4 camps), `CAMP_LOOT_SCALE`, daily refill | 4 camps, loot x Keep, refill each Anki day | ordered levels, loot fixed per level and taken once (section 8) | **yes** if `CAMP_COUNT` changes (camp count is a SAVE_CONTRACT number; `stars`/`looted` vectors are sized by it) |
| `plans_from_town` (PvP loot) | 1/5 of storage, 1/2 of mines | 20% / 18% / 16% by TH with caps (9.1), split over storages and the Keep, 50% of collectors, then the TH multiplier (9.3) | no (computed at raid time) |
| Unit spacing on drop, `MELEE_REACH`, `TPS` | ours | no Clash number; keep | no |

Tests that pin today's numbers and will need new expectations:
`a_fixed_seed_battle_gives_the_same_result_values` and
`eight_levels_are_affordable_and_take_weeks` (balance.rs), the step-1 balance
sim band "average stars 1.0-2.0, 3-star rate at most 20%" (ROADMAP, which may
no longer hold), `a_cannon_shoots_troops_in_range_and_ignores_them_out_of_range`
and `stars_and_percent_follow_what_is_destroyed` (battle.rs), and the
training tests in sim.rs if training becomes free.

### Mechanics we don't have yet

- Scouting phase (30s, Next button, search cost by TH).
- Clock that starts at the first drop; "End Battle" only after 1 star.
- Hit timing per attack speed with damage per hit (we have it), plus splash
  damage (Mortar, Wizard Tower, Bomb Tower, Wizard, Valkyrie, Balloon, Wall
  Breaker), minimum range (Mortar 4), knockback (Mortar), death damage
  (Bomb Tower, Balloon, Golem, Wall Breaker), hidden defences (Hidden Tesla).
- Defence target lock (keep shooting one troop until it dies or leaves range);
  ours re-picks the nearest every shot.
- Range from the building's centre; ours adds half the footprint.
- Walls and pathing around them (go-around vs break-through, Wall Breakers,
  troops sticking to a wall), and walls not counting for %.
- Preferred targets beyond "defences": resources with 2x damage (Goblin),
  walls (Wall Breaker); fallback to any building when none of the preferred
  kind is left (ours has it for the Lancer).
- Ranged troops skipping targets they can't reach over walls.
- Traps: hidden, trigger radius, one use, free re-arm on next login; Spring
  Trap flinging by housing.
- Troop levels from research (Laboratory) instead of Barracks level.
- Spells (housing, radius, pulses), Spell Factory capacity.
- Heroes: Barbarian King with ability, scaled at TH4-6, Hero Banner defence.
- Clan Castle troops (needs clans; probably skip).
- Air units and anti-air (Keep 6+ per the draft).
- PvP loot formula with caps, storage split, Keep loot only on destruction,
  TH multiplier; league bonus by destruction %; Star Bonus.
- Shields (8h [now] or 12/14/16h [classic]), guard, revenge with top-up,
  trophies and leagues, matchmaking.
