# Troop stats audit: Stonehaven vs Clash of Clans (home village, TH1-8)

Written 2026-12-03. Read-only. Code read at `origin/main` = dcac64b (detached worktree).
All file:line references below are at dcac64b, under `village/logic/src/`.

## Sources and what could not be re-read today

- **Ours:** `economy.rs` (research, housing, training, unlocks), `battle.rs` (hit points, damage, speed, range, behaviour).
- **Clash (A):** `village/CLASH-NUMBERS-COMBAT.md` section 1 (lines 84-415). It was read from the fandom wiki API on 2026-12-01 (page revisions 2026-11-16 to 11-21). It was re-read live in the owner's Chrome on 2026-12-02 (`TROOP-SPELL-AUDIT.md`, section "Fresh re-read"). Page URLs: https://clashofclans.fandom.com/wiki/Barbarian/Home_Village, .../Archer, .../Giant, .../Goblin, .../Wall_Breaker, .../Balloon, .../Wizard.
- **Today's re-fetch failed.** WebFetch got HTTP 402 and curl got HTTP 403 from fandom. I did not try to get around the block. So "CONFIRMED (A)" below means two earlier reads of the wiki agree (12-01 API, 12-02 Chrome). It does not mean a read made today.
- **Today's extra check:** a web search (German guide on netzwelt.de) gives Balloon level 5 at 390 hit points and 108 damage per second. That matches A. It also gives the older 4-second bomb (432 a bomb). Today's 3-second bomb (324 a bomb) gives the same damage per second.
- **Source C (older):** a fan-made clone's database from about 2022, quoted in `TROOP-SPELL-AUDIT.md:13-17`. It is the only full table of last-classic training costs I have. UNVERIFIED against Supercell.

Units: hit points (HP) and damage are whole numbers. In code they are stored in tenths (`battle.rs:16`). Speed is in tiles per second. Times are in seconds or hours.

---

## Summary of mismatches (more than 15% off, or a behaviour difference)

| # | What | Ours | Clash | Off | Tag |
|---|---|---|---|---|---|
| 1 | Training cost at level 1, relative to the others (see "Training" below) | Cutpurse 25, Sapper 500, Balloonist 2,000, Wizard 1,500 | last classic, inferred: 15 / 360 / 1,050 / 600 | +67% / +39% / +90% / +150% | UNVERIFIED (inference from C x 0.6) |
| 2 | Training cost does not rise with troop level | flat (`economy.rs:719`) | classic rose each level (Giant 150 / 300 / 750 / 1,500) | up to -90% at level 5 | CONFIRMED (A, COMBAT 1.2, line 290) |
| 3 | Balloonist and Wizard training time | 480 s each (`economy.rs:733`) | 2014: 8 min. Last classic: 30 s. Ratio to Giant 1:1 | 4x the Lancer's, where Clash had them equal | UNVERIFIED (C) |
| 4 | One Barracks, with 2014-era times per troop | 1 Barracks (`economy.rs:552`) | 2014 Clash had up to 4 Barracks training at once (that is why times were long) | a full Keep 5 Wizard army takes 4.4 h for us | UNVERIFIED (memory of 2014 Clash) |
| 5 | Where the Balloonist's bomb lands | under the Balloonist, which stops 0.5 tile **outside** the target's edge (`battle.rs:1441-1445`) | the Balloon hovers **over** its target and the bomb falls on it | behaviour | UNVERIFIED (exact geometry not in A) |
| 6 | First bomb | at once on arrival (`cooldown: 0`, `battle.rs:1292`), with no fall time | the bomb takes time to fall. Whether there is a delay before the first bomb is not in A | behaviour | UNVERIFIED |
| 7 | Balloonist looks | the Cutpurse model in a basket, attacking with a **stab** clip (`fight.rs:242`) | drops bombs | visual, likely part of "feels weird" | CONFIRMED (code) |
| 8 | Today's Clash has free, instant training (since 27 Mar 2025) | classic training cost and time (the owner's choice, 2026-12-01) | 0 / 0 | by design | CONFIRMED (A, COMBAT 1.2, line 285) |

Everything else matches A exactly: hit points, damage per hit, damage per second, attack speed, speed, range, housing, research cost, research time, Lab level, Barracks unlock, and max level for every Keep (0 rows more than 15% off).

---

## Per troop

The research cells are cost / time / Lab level needed. Research rows are in `economy.rs:298-304` (the table starts at :297).

### Spearman = Barbarian

Fixed stats: `battle.rs:696`, `economy.rs:701`.

| Stat | Ours | Clash | % off |
|---|---|---|---|
| Housing | 1 (`economy.rs:706`) | 1 | 0 |
| Speed | 2.2 tiles/s | 18 in-game, about 2.2 | 0 |
| Attack speed | 1 s | 1 s | 0 |
| Range | 0.4 | 0.4 | 0 |
| Unlock | Barracks 1 (`economy.rs:759`) | Barracks 1, TH1 | 0 |

| Lvl | HP ours / Clash (`battle.rs:554`) | Dmg per hit = DPS (`:555`) | Research ours (`economy.rs:298`) | Research Clash | % off |
|---|---|---|---|---|---|
| 1 | 45 / 45 | 9 / 9 | - | - | 0 |
| 2 | 54 / 54 | 12 / 12 | 10,000 Grain / 30m / Lab 1 | 10,000 Elixir / 30m / 1 | 0 |
| 3 | 65 / 65 | 15 / 15 | 50,000 / 1h / 3 | 50,000 / 1h / 3 | 0 |
| 4 | 85 / 85 | 18 / 18 | 130,000 / 2h / 5 | 130,000 / 2h / 5 | 0 |
| 5 | 105 / 105 | 23 / 23 | 300,000 / 4h / 6 | 300,000 / 4h / 6 | 0 |

Training: ours 15 Grain and 20 s at every level (`economy.rs:719,733`). Clash classic: 15 then 30 at level 2 (A, history; CONFIRMED). C x 0.6: 15 / 24 / 36 / 60 / 90 (UNVERIFIED). Clash today: free.

### Bowman = Archer

Fixed stats: `battle.rs:697`. Housing 1, 3.0 tiles/s (Clash 24 in-game, about 3.0), 1 s, range 3.5. Barracks 2. All 0% off.

| Lvl | HP ours / Clash (`battle.rs:556`) | Dmg = DPS (`:557`) | Research ours (`economy.rs:299`) | Research Clash | % off |
|---|---|---|---|---|---|
| 1 | 22 / 22 | 8 / 8 | - | - | 0 |
| 2 | 26 / 26 | 10 / 10 | 20,000 / 1h / 1 | 20,000 / 1h / 1 | 0 |
| 3 | 29 / 29 | 13 / 13 | 80,000 / 2h / 3 | 80,000 / 2h / 3 | 0 |
| 4 | 33 / 33 | 16 / 16 | 200,000 / 3h / 5 | 200,000 / 3h / 5 | 0 |
| 5 | 40 / 40 | 20 / 20 | 500,000 / 8h / 6 | 500,000 / 8h / 6 | 0 |

Training: ours 30 and 24 s, flat. Clash classic: 30, then 60 at level 2 (CONFIRMED, A). Clash classic time: 24 s (A).

### Lancer = Giant

Fixed stats: `battle.rs:698`. Housing 5, 1.5 tiles/s (Clash 12 in-game), a hit every 2 s, range 1. Targets defences first (`battle.rs:1312`; Clash: defences). Barracks 3. All 0% off.

| Lvl | HP ours / Clash (`battle.rs:558`) | Dmg per hit (`:559`) | DPS ours / Clash | Research ours (`economy.rs:300`) | Research Clash | % off |
|---|---|---|---|---|---|---|
| 1 | 400 / 400 | 24 / 24 | 12 / 12 | - | - | 0 |
| 2 | 500 / 500 | 30 / 30 | 15 / 15 | 40,000 / 2h / 2 | 40,000 / 2h / 2 | 0 |
| 3 | 600 / 600 | 40 / 40 | 20 / 20 | 150,000 / 4h / 4 | 150,000 / 4h / 4 | 0 |
| 4 | 700 / 700 | 48 / 48 | 24 / 24 | 400,000 / 6h / 5 | 400,000 / 6h / 5 | 0 |
| 5 | 900 / 900 | 62 / 62 | 31 / 31 | 800,000 / 12h / 6 | 800,000 / 12h / 6 | 0 |

Training: ours 150 and 2 min, flat. Clash classic: 150 / 300 / 750 / 1,500 for levels 1-4 (CONFIRMED, A line 290). **Ours is 50% to 90% under at levels 2-4.**

### Cutpurse = Goblin

Fixed stats: `battle.rs:699`. Housing 1, 4.0 tiles/s (Clash 32 in-game), 1 s, range 0.4. Goes for resource buildings and hits them 2x (`battle.rs:565`, `:1313`). Barracks 4 (TH2). All 0% off.

| Lvl | HP (`battle.rs:562`) | Dmg = DPS (`:563`), 2x on resources | Research ours (`economy.rs:301`) | Research Clash | % off |
|---|---|---|---|---|---|
| 1 | 25 / 25 | 11 / 11 (22) | - | - | 0 |
| 2 | 30 / 30 | 14 / 14 (28) | 45,000 / 2h / 1 | 45,000 / 2h / 1 | 0 |
| 3 | 36 / 36 | 19 / 19 (38) | 100,000 / 3h / 3 | 100,000 / 3h / 3 | 0 |
| 4 | 50 / 50 | 24 / 24 (48) | 500,000 / 6h / 5 | 500,000 / 6h / 5 | 0 |
| 5 | 65 / 65 | 32 / 32 (64) | 700,000 / 12h / 6 | 700,000 / 12h / 6 | 0 |

Training: ours 25 and 30 s. C: 25 / 40 / 60 / 80 / 100, about 2022 (UNVERIFIED). Inferred last classic (C x 0.6): 15. **+67% FLAG.** Our 25 is the 2014 value: Barbarian and Goblin both cost 25 then, and ours now have Spearman 15 next to Cutpurse 25.

### Sapper = Wall Breaker

Fixed stats: `battle.rs:701`. Housing 2, 3.0 tiles/s, range 1, splash 2 tiles (`:575`), 40x on walls (`:573`), blows up on contact. Barracks 5 (TH3). All 0% off.

| Lvl | HP (`battle.rs:568`) | Blast (`:569`) / vs walls | Blast when killed (`:570`) | Research ours (`economy.rs:302`) | Research Clash | % off |
|---|---|---|---|---|---|---|
| 1 | 20 / 20 | 10 / 400 | 6 / 6 | - | - | 0 |
| 2 | 24 / 24 | 20 / 800 | 9 / 9 | 80,000 / 3h / 2 | 80,000 / 3h / 2 | 0 |
| 3 | 29 / 29 | 25 / 1,000 | 13 / 13 | 200,000 / 4h / 4 | 200,000 / 4h / 4 | 0 |
| 4 | 35 / 35 | 30 / 1,200 | 16 / 16 | 450,000 / 12h / 5 | 450,000 / 12h / 5 | 0 |
| 5 | 53 / 53 | 43 / 1,720 | 23 / 23 | 1,000,000 / 16h / 6 | 1,000,000 / 16h / 6 | 0 |

Training: ours 500 and 1 min. C: 600 / 800 / 1,000 / 1,200 / 1,400. Inferred last classic: 360. **+39% FLAG** (UNVERIFIED).

### Balloonist = Balloon

Fixed stats: `battle.rs:703`. Housing 5 (`economy.rs:703`). 1.25 tiles/s (Clash 10 in-game). A bomb every 3 s. Range 0.5. Splash 1.2 tiles (`battle.rs:583`). Flies (`economy.rs:697`). Barracks 6 (TH4). All 0% off.

| Lvl | HP (`battle.rs:578`) | Dmg per bomb (`:579`) | DPS ours / Clash | Death bomb (`:580`) | Research ours (`economy.rs:303`) | Research Clash | % off |
|---|---|---|---|---|---|---|---|
| 1 | 150 / 150 | 75 / 75 | 25 / 25 | 25 / 25 | - | - | 0 |
| 2 | 180 / 180 | 96 / 96 | 32 / 32 | 32 / 32 | 100,000 / 4h / 2 | 100,000 / 4h / 2 | 0 |
| 3 | 216 / 216 | 144 / 144 | 48 / 48 | 48 / 48 | 400,000 / 6h / 4 | 400,000 / 6h / 4 | 0 |
| 4 | 280 / 280 | 216 / 216 | 72 / 72 | 72 / 72 | 720,000 / 18h / 5 | 720,000 / 18h / 5 | 0 |
| 5 | 390 / 390 | 324 / 324 | 108 / 108 | 108 / 108 | 1,300,000 / 1d / 6 | 1,300,000 / 1d / 6 | 0 |

Training: ours 2,000 and 8 min. C: 1,750 / 2,250 / 2,750 / 3,500 / 4,000, 30 s. Inferred last classic: 1,050. **+90% cost, and 4x the Lancer's time where Clash had them equal. FLAG** (UNVERIFIED).

#### Balloonist behaviour vs Clash Balloon

| Rule | Ours | Clash | Match |
|---|---|---|---|
| Favourite target | defences (Ballista, Watchtower, Trebuchet, Skyguard, Mage Tower), then anything (`battle.rs:1312`, `economy.rs:579`) | defences, then anything | yes, CONFIRMED (A, line 98) |
| Walls | flies over them (`battle.rs:1367`) | flies over them | yes |
| Who can shoot it | Watchtower, Skyguard, Mage Tower (`economy.rs:584`). Not the Ballista or Trebuchet. Ground traps don't trigger; the Sky Keg does | Archer Tower, Air Defense, Wizard Tower (and Air Bomb). Not the Cannon or Mortar | yes, CONFIRMED (A) |
| Splash | 1.2 tiles, buildings and walls, never troops (`battle.rs:1551`) | 1.2 tiles, ground only | yes for buildings. Wall damage UNVERIFIED |
| Bomb on death | once, 1.2 tiles, where it falls (`battle.rs:1532-1548`) | "Damage Upon Death" | yes |
| **Where the bomb lands** | stops at reach 0.5 + half the building's width from the centre, so it hovers 0.5 tile **beside** the target's edge and bombs its own spot (`battle.rs:1441-1445`). The 1.2-tile splash reaches about 0.7 tile into the target and misses things behind it. Things on the Balloonist's side (walls) get hit | hovers **over** the target | **MISMATCH (look and splash spread), UNVERIFIED geometry** |
| First bomb | at once on arrival; damage lands that same tick | the bomb visibly falls before it hits | **MISMATCH, small** |
| Animation | Cutpurse model, the "1H_Melee_Attack_Stab" clip (`fight.rs:242`) | drops a bomb | **visual mismatch** |

Why it may "feel weird", ranked:
1. It looks like a stabbing Cutpurse parked beside the building, not a balloon bombing from above (items 5 and 7).
2. Its damage comes in big chunks 3 s apart (75 a bomb at level 1). A Spearman chips 9 a second. That burstiness is Clash's design, and the numbers match.
3. It costs 13x a Lancer per housing space (400 vs 30) and takes 4x as long to train. In any Clash era that was about 7-8x the cost and 1-4x the time. So it feels poor value for what it does.

Proposed fix (behaviour): let a flyer close to reach measured from the footprint, so it ends up over the building's edge or inside it, and drop the bomb on the target's nearest footprint point (the same rule the Wizard's fireball already uses at `battle.rs:1419-1429`). Optional: a bomb fall delay of about 0.5 s. Give it its own model and a "drop" clip in the art pass.

### Wizard = Wizard

Fixed stats: `battle.rs:706`. Housing 4, 2.0 tiles/s (Clash 16 in-game), a fireball every 1.5 s, range 3, splash 0.3 (`:591`). Barracks 7 (TH5). All 0% off.

| Lvl | HP (`battle.rs:587`) | Dmg per hit (`:588`, in tenths) | DPS ours / Clash | Research ours (`economy.rs:304`) | Research Clash | % off |
|---|---|---|---|---|---|---|
| 1 | 75 / 75 | 75 / 75 | 50 / 50 | - | - | 0 |
| 2 | 90 / 90 | 105 / 105 | 70 / 70 | 120,000 / 4h / 3 | 120,000 / 4h / 3 | 0 |
| 3 | 108 / 108 | 135 / 135 | 90 / 90 | 300,000 / 5h / 4 | 300,000 / 5h / 4 | 0 |
| 4 | 135 / 135 | 187.5 / 187.5 | 125 / 125 | 600,000 / 12h / 5 | 600,000 / 12h / 5 | 0 |
| 5 | 165 / 165 | 255 / 255 | 170 / 170 | 1,200,000 / 18h / 6 | 1,200,000 / 18h / 6 | 0 |

Training: ours 1,500 and 8 min. C: 1,000 / 1,400 / 1,800 / 2,200 / 2,600, 30 s. Inferred last classic: 600. **+150% FLAG** (UNVERIFIED).

---

## Keep to Town Hall mapping

Keep N = Town Hall N for N = 1-8. CONFIRMED (A, COMBAT 1.3, lines 301-335) against `economy.rs:212` (`BARRACKS_TOP` 3,4,5,6,7,8,9,10) and `economy.rs:262` (`LAB_TOP` 0,0,1,2,3,4,5,6). Max levels below follow from `top_with_hall` (`economy.rs:752`).

| Troop | K1 | K2 | K3 | K4 | K5 | K6 | K7 | K8 | vs Clash |
|---|---|---|---|---|---|---|---|---|---|
| Spearman, Bowman | 1 | 1 | 2 | 2 | 3 | 3 | 4 | 5 | match |
| Lancer | 1 | 1 | 1 | 2 | 2 | 3 | 4 | 5 | match |
| Cutpurse | - | 1 | 2 | 2 | 3 | 3 | 4 | 5 | match |
| Sapper | - | - | 1 | 2 | 2 | 3 | 4 | 5 | match |
| Balloonist | - | - | - | 2 | 2 | 3 | 4 | 5 | match |
| Wizard | - | - | - | - | 2 | 3 | 4 | 5 | match |

The Lancer unlocks at Keep 1 (Barracks 3), as Giant does at TH1 (A, line 44).

---

## Training: proposed replacement numbers (Grain = Elixir)

### Why we can't copy Clash exactly

- Clash today trains for free and at once. Copying that removes our main Grain sink between research jobs. The owner chose classic training (2026-12-01).
- Our mines match Clash's (`economy.rs:196`, e.g. 1,900 an hour at level 8). Research costs are Clash's current, post-cut ones. So nothing else needs scaling: the economy is Clash's, except for training.
- Today's training is a mix of eras. Spearman 15, Bowman 30 and Lancer 150 are the last-classic values. Cutpurse 25, Balloonist 2,000 and Wizard 1,500 are 2014 values. On the times, 2014 Clash had several Barracks training at once; we have one.

### Inference (UNVERIFIED, one source plus a pattern)

Source C's level-1 costs times 0.6 give exactly the three last-classic values the wiki history confirms: Barbarian 25 to 15, Archer 50 to 30, Giant 250 to 150. So I propose C x 0.6 for every troop and level, which keeps Clash's ratios between troops and between levels. One conflict: the wiki gives Giant levels 2-4 as 300 / 750 / 1,500, where C x 0.6 gives 450 / 750 / 1,050. I'd use the wiki's Giant values and C x 0.6 for the rest.

| Troop | L1 | L2 | L3 | L4 | L5 | Ours today |
|---|---|---|---|---|---|---|
| Spearman | 15 | 24 (wiki: 30) | 36 | 60 | 90 | 15 flat |
| Bowman | 30 | 48 (wiki: 60) | 72 | 120 | 180 | 30 flat |
| Lancer | 150 | 300 | 750 | 1,500 | 1,350 from C x 0.6. Wiki trend is about 2,250; pick 2,250 | 150 flat |
| Cutpurse | 15 | 24 | 36 | 48 | 60 | 25 flat |
| Sapper | 360 | 480 | 600 | 720 | 840 | 500 flat |
| Balloonist | 1,050 | 1,350 | 1,650 | 2,100 | 2,400 | 2,000 flat |
| Wizard | 600 | 840 | 1,080 | 1,320 | 1,560 | 1,500 flat |

Where the wiki gives a value, use it: Spearman L2 30, Bowman L2 60.

Training time: keep C's ratios (Barbarian 5 : Archer 6 : Giant 30 : Goblin 7 : Wall Breaker 15 : Balloon 30 : Wizard 30), scaled by 4 so the Spearman stays at 20 s. That gives Spearman 20, Bowman 24, Lancer 120, Cutpurse 28, Sapper 60, **Balloonist 120 (today 480), Wizard 120 (today 480)**. Only the two flagged times change.

Economy check with the proposal: a full Keep 4 army of 16 level-2 Balloonists costs 21,600 Grain. That is about 2.8 h of four level-8 Farms (7,600 an hour), against 4.2 h today. A Keep 5 army of 33 level-3 Wizards costs 35,640 Grain and takes 66 min to train, against 4.4 h today. Both are in Clash's classic range and don't break the research budget.

## Not verified today

- No live wiki read today (402/403). Every Clash number rests on the 12-01 API read and the 12-02 Chrome read.
- Last-classic training costs per level for Goblin, Wall Breaker, Balloon and Wizard. They come from an inference based on C. Settle them with the wiki's history sections in the owner's Chrome.
- Whether the Balloon's bomb damages walls, and whether it has a delay before its first bomb.
