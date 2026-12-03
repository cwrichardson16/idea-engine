# Troop and spell audit: Stonehaven vs Clash of Clans, Keep (Town Hall) 1-8

Written 2026-12-02 by an audit helper. Read-only on code. Branch checked:
`claude/eloquent-goodall-rrq9xv` (main checkout).

## How it was checked, and what could not be

- Our numbers: `village/logic/src/economy.rs` and `village/logic/src/battle.rs`.
- Clash numbers, source A: `CLASH-NUMBERS-COMBAT.md` and `CLASH-NUMBERS-ECONOMY.md`
  (fandom wiki, read through its API on 2026-12-01, revisions dated 2026-11-16 to 11-25).
- Source B: Supercell's own post "Cost and time reductions, December 2023"
  (https://supercell.com/en/games/clashofclans/blog/news/cost-and-time-reductions-december-2023/, posted 6 Dec 2023, read 2026-12-02).
- Source C: the open-source clone developers-hub-org/clash-of-clans-clone,
  `Database/database.sql` (`server_units`, `server_spells`, `server_buildings`), read with the
  GitHub API on 2026-12-02. Its numbers are a snapshot from about 2022-2023 (it has the
  pre-Dec-2023 Balloon costs and the pre-2021 Giant hit points), so where it differs from
  Clash today, Clash wins. It is useful for corroboration and for the last *classic*
  (pre-2025) training costs and times.
- Not available on 2026-12-02: the fandom wiki (HTTP 402 to fetches; reading it in Chrome
  was refused by the permission system, so not done), Clash Ninja (403), liquipedia (403),
  cocmap/clasher.us (403). game8 did not come up in search. So the wiki numbers were NOT
  re-read today; this audit checks our code against the 12-01 notes and checks those notes
  against B and C where they overlap.

## MISMATCHES

Level-ups, research (cost, time, Lab level), hit points, damage, housing, speed, range,
unlocks, the Laboratory and the Spell Factory: **0 mismatches** between our code and the
Clash numbers in the notes. Everything below is the classic training side (Clash removed
training cost and time in 2025; the owner chose to keep classic training on 2026-12-01),
where the sources disagree.

1. **Training cost does not rise with troop level.** `economy.rs:699` (`Troop::cost`) is one
   price per troop at every level. Classic Clash raised it with each level. Wiki histories
   (COMBAT 1.2): Barbarian 15 then 30 at level 2; Archer 30 then 60; Giant 150 / 300 / 750 /
   1,500. Source C (about 2022): Barbarian 25/40/60/100/150, Archer 50/80/120/200/300,
   Goblin 25/40/60/80/100, Giant 250/750/1,250/1,750/2,250, Wall Breaker 600/800/1,000/1,200/1,400,
   Balloon 1,750/2,250/2,750/3,500/4,000, Wizard 1,000/1,400/1,800/2,200/2,600.
   (Our spells already scale: Thunderbolt 15,000 to 22,000, `economy.rs:778`, matching C exactly.)
2. **Training and brewing times are 2014-era, not the last classic values.**
   `economy.rs:713` (`train_secs`) and `economy.rs:813` (`brew_secs`). Ours: Barbarian 20 s,
   Archer 24 s, Giant 2 min, Goblin 30 s, Wall Breaker 1 min, Balloon 8 min, Wizard 8 min,
   Thunderbolt 30 min (Pocket Gamer 2014 [old]). Source C (about 2022, just before Clash
   removed timers on 27 Mar 2025): Barbarian 5 s, Archer 6 s, Goblin 7 s, Wall Breaker 15 s,
   Giant 30 s, Balloon 30 s, Wizard 30 s, Lightning 3 min. Not counted as a hard mismatch:
   "classic" is an owner choice of era; but a Balloonist taking 16x longer than Clash's last
   timer is worth one decision.
3. **Classic level-1 training costs conflict between sources.** Ours: Giant 150, Wall Breaker
   500, Balloon 2,000, Wizard 1,500 (`economy.rs:699`). Source C: Giant 250, Wall Breaker 600,
   Balloon 1,750, Wizard 1,000. The wiki history (COMBAT 1.2) agrees with our Giant 150. Can't
   settle without the wiki history pages; leave as is.

Missing mechanic (not a number): the Lightning Spell stuns defences for 0.1 s (COMBAT 2);
we don't model the stun (stated in COMBAT 1.1d). Tiny effect.

## Laboratory (ours: Scholar's Hall)

Research needs a Hall, a Hall at the needed level, the troop unlocked at the Barracks
(`economy.rs` `can_research`), one research at a time (troops and spells share it), half
the cost back on cancel. The Hall's own top level is capped by the Keep (`LAB_TOP`), so
research is gated by Keep through the Hall, as in Clash.

| | Clash (A) | Ours (`economy.rs:239-242`, HP `battle.rs:666`) | C (older) | Match |
|---|---|---|---|---|
| First at | TH3, one | Keep 3, one | - | yes |
| Top level TH1-8 | 0,0,1,2,3,4,5,6 | 0,0,1,2,3,4,5,6 | - | yes |
| Cost L1-6 (Elixir) | 5k / 25k / 50k / 100k / 200k / 400k | same | same | yes |
| Time L1-6 | 1m / 30m / 2h / 4h / 8h / 16h | 60 / 1800 / 7200 / 14400 / 28800 / 57600 s | L2 1h, rest same | yes |
| HP L1-6 | 500 / 550 / 600 / 650 / 700 / 750 | same | same | yes |

(Pocket Gamer's Laboratory guide [old] lists L1 25,000 / 30m, L2 50,000 / 5h: pre-2021 values.)

## Unlocks

| Troop / spell | Clash unlock | Clash TH | Ours (`economy.rs:739`, `BARRACKS_TOP` :192) | Match |
|---|---|---|---|---|
| Spearman (Barbarian) | Barracks 1 | 1 | Barracks 1, Keep 1 | yes |
| Bowman (Archer) | Barracks 2 | 1 | 2, Keep 1 | yes |
| Lancer (Giant) | Barracks 3 | 1 | 3, Keep 1 | yes |
| Cutpurse (Goblin) | Barracks 4 | 2 | 4, Keep 2 | yes |
| Sapper (Wall Breaker) | Barracks 5 | 3 | 5, Keep 3 | yes |
| Balloonist (Balloon) | Barracks 6 | 4 | 6, Keep 4 | yes |
| Wizard | Barracks 7 | 5 | 7, Keep 5 | yes |
| Thunderbolt (Lightning) | Spell Factory 1 | 5 | Chapel 1, Keep 5 (`CHAPEL_*` :258-262) | yes |

Barracks top level per TH 3,4,5,6,7,8,9,10 (A) = ours. Barracks costs match A; B (Dec 2023)
confirms L9 1M and L10 1.4M. B gives L10 time 2d 12h where A and ours say 1d 12h; A is newer
(Oct 2025 brought more cuts), so ours stands, unverified today.

Spell Factory (Chapel): 150k / 300k / 600k Elixir, 6h / 12h / 1d, HP 425 / 470 / 520,
space 2 / 4 / 6, top level per TH5-8 1,2,3,3 (A) = ours. C has the same costs, HP and
space, older (longer) times.

## Max level per Keep (follows from Lab gates)

| | K1 | K2 | K3 | K4 | K5 | K6 | K7 | K8 | Match |
|---|---|---|---|---|---|---|---|---|---|
| Spearman, Bowman | 1 | 1 | 2 | 2 | 3 | 3 | 4 | 5 | yes |
| Lancer | 1 | 1 | 1 | 2 | 2 | 3 | 4 | 5 | yes |
| Cutpurse | - | 1 | 2 | 2 | 3 | 3 | 4 | 5 | yes |
| Sapper | - | - | 1 | 2 | 2 | 3 | 4 | 5 | yes |
| Balloonist | - | - | - | 2 | 2 | 3 | 4 | 5 | yes |
| Wizard | - | - | - | - | 2 | 3 | 4 | 5 | yes |
| Thunderbolt | - | - | - | - | 4 | 4 | 4 | 5 | yes |

## Per troop (Clash = A unless noted | ours | match)

Research cells are cost / time / Lab level. Ours: research `economy.rs:277-285`,
stats `battle.rs:592-626`, speed/range/attack rate `battle.rs:732`, housing `economy.rs:681`.

### Spearman = Barbarian (housing 1, speed 2.2 tiles/s, range 0.4, 1 hit/s)
| Lvl | HP | Dmg | Research | Ours | Match |
|---|---|---|---|---|---|
| 1 | 45 | 9 | - | 45 / 9 | yes |
| 2 | 54 | 12 | 10,000 / 30m / 1 | same | yes |
| 3 | 65 | 15 | 50,000 / 1h / 3 | same | yes |
| 4 | 85 | 18 | 130,000 / 2h / 5 | same | yes |
| 5 | 105 | 23 | 300,000 / 4h / 6 | same | yes |
C (older): HP same; damage 8/11/14/18/23; research 20k/2h, 60k/5h, 200k/12h, 650k/1d (pre-cut).

### Bowman = Archer (housing 1, 3.0 tiles/s, range 3.5, 1 hit/s)
| Lvl | HP | Dmg | Research | Ours | Match |
|---|---|---|---|---|---|
| 1 | 22 | 8 | - | same | yes |
| 2 | 26 | 10 | 20,000 / 1h / 1 | same | yes |
| 3 | 29 | 13 | 80,000 / 2h / 3 | same | yes |
| 4 | 33 | 16 | 200,000 / 3h / 5 | same | yes |
| 5 | 40 | 20 | 500,000 / 8h / 6 | same | yes |
C (older): HP 20/23/28/33/40, damage 7/9/12/16/20.

### Lancer = Giant (housing 5, 1.5 tiles/s, range 1, a hit every 2 s, targets defences)
| Lvl | HP | Dmg/hit | Research | Ours | Match |
|---|---|---|---|---|---|
| 1 | 400 | 24 | - | same | yes |
| 2 | 500 | 30 | 40,000 / 2h / 2 | same | yes |
| 3 | 600 | 40 | 150,000 / 4h / 4 | same | yes |
| 4 | 700 | 48 | 400,000 / 6h / 5 | same | yes |
| 5 | 900 | 62 | 800,000 / 12h / 6 | same | yes |
C (older): HP 300/360/450/600/800 (pre-2021 Giant), damage 22/28/38/48/62.

### Cutpurse = Goblin (housing 1, 4.0 tiles/s, range 0.4, 1 hit/s, 2x on resources)
| Lvl | HP | Dmg | Research | Ours | Match |
|---|---|---|---|---|---|
| 1 | 25 | 11 | - | same | yes |
| 2 | 30 | 14 | 45,000 / 2h / 1 | same | yes |
| 3 | 36 | 19 | 100,000 / 3h / 3 | same | yes |
| 4 | 50 | 24 | 500,000 / 6h / 5 | same | yes |
| 5 | 65 | 32 | 700,000 / 12h / 6 | same | yes |
C agrees on HP, damage and the 2x bonus.

### Sapper = Wall Breaker (housing 2, 3.0 tiles/s, range 1, splash 2 tiles, 40x on walls)
| Lvl | HP | Dmg | Dmg when killed | Research | Ours | Match |
|---|---|---|---|---|---|---|
| 1 | 20 | 10 | 6 | - | same | yes |
| 2 | 24 | 20 | 9 | 80,000 / 3h / 2 | same | yes |
| 3 | 29 | 25 | 13 | 200,000 / 4h / 4 | same | yes |
| 4 | 35 | 30 | 16 | 450,000 / 12h / 5 | same | yes |
| 5 | 53 | 43 | 23 | 1,000,000 / 16h / 6 | same | yes |
C (older): HP same, damage 6/10/15/20/43, no death damage.

### Balloonist = Balloon (housing 5, about 1.25 tiles/s, range 0.5, a bomb every 3 s, splash 1.2)
| Lvl | HP | Dmg/bomb | Death bomb | Research | Ours | Match |
|---|---|---|---|---|---|---|
| 1 | 150 | 75 | 25 | - | same | yes |
| 2 | 180 | 96 | 32 | 100,000 / 4h / 2 | same | yes |
| 3 | 216 | 144 | 48 | 400,000 / 6h / 4 | same | yes |
| 4 | 280 | 216 | 72 | 720,000 / 18h / 5 | same | yes (B: 800k to 720k, 18h, Dec 2023) |
| 5 | 390 | 324 | 108 | 1,300,000 / 1d / 6 | same | yes (B: 1.5M to 1.3M, 1d) |
C agrees on HP, damage, splash, speed 1.3.

### Wizard (housing 4, 2.0 tiles/s, range 3, a fireball every 1.5 s, splash 0.3)
| Lvl | HP | Dmg/hit | Research | Ours | Match |
|---|---|---|---|---|---|
| 1 | 75 | 75 | - | same | yes |
| 2 | 90 | 105 | 120,000 / 4h / 3 | same | yes |
| 3 | 108 | 135 | 300,000 / 5h / 4 | same | yes |
| 4 | 135 | 187.5 | 600,000 / 12h / 5 | same (1875 tenths) | yes |
| 5 | 165 | 255 | 1,200,000 / 18h / 6 | same | yes |
C agrees on HP, damage, range, splash.

## Thunderbolt = Lightning Spell (space 1, radius 2 tiles, 6 bolts 0.4 s apart)

Ours: damage `battle.rs:572-575`, research `economy.rs:772`, brew cost `economy.rs:778`.

| Lvl | Damage (total) | Research | Brew cost [classic] | Ours | Match |
|---|---|---|---|---|---|
| 1 | 150 | - | 15,000 | same | yes |
| 2 | 180 | 50,000 / 2h / 1 | 16,500 | same | yes |
| 3 | 210 | 100,000 / 4h / 2 | 18,000 | same | yes |
| 4 | 240 | 200,000 / 6h / 3 | 20,000 | same | yes |
| 5 | 270 | 600,000 / 1d / 6 | 22,000 | same | yes |

C confirms: 6 pulses, 0.4 s apart, 25/30/35/40/45 a bolt (= 150-270), radius 2, space 1,
brew 15,000-22,000 by level; its research times (4h/8h/12h/1d) are pre-cut. C brews in 3 min;
ours 30 min (see MISMATCHES 2).

## Not verified today

- Every wiki number (A) was not re-read: the wiki refused fetches and the browser read was
  not permitted. A is backed here only by B (Balloon L4-5, Barracks L9-10 costs) and by C
  where C is not older.
- Whether Lightning damages walls (we say no).
- Barracks L10 build time (A 1d 12h vs B 2d 12h in Dec 2023).
- The true last-classic training costs and times (wiki history pages); C is a fan clone.

## Fresh re-read 2026-12-02 (main session, owner's Chrome, fandom wiki live pages)

Read today: Archer, Giant, Goblin, Wall Breaker, Balloon, Wizard, Lightning Spell, Laboratory, Barracks, Spell Factory (Barbarian earlier). Compared to economy.rs:
- RESEARCH rows (economy.rs:277-285), levels 2-5 cost / time / Lab level: all 7 troops match exactly.
- SPELL_RESEARCH (economy.rs:772): Lightning 50k/2h/Lab1, 100k/4h/Lab2, 200k/6h/Lab3, 600k/1d/Lab6: match. Damage 150/180/210/240/270, radius 2, 1 space, Spell Factory 1: match.
- Barracks unlock levels (Goblin 4 / TH2, Wall Breaker 5 / TH3, Balloon 6 / TH4, Wizard 7 / TH5), BARRACKS_COST / BARRACKS_SECS: match.
- Laboratory LAB_COST / LAB_SECS / TH needed (3..8 for levels 1..6): match.
- Spell Factory 425/470/520 HP, 2/4/6 spaces, 150k/300k/600k, 6h/12h/1d, TH 5/6/7: match.
- Troop stat lines (housing, speed, attack speed, range, HP, damage) as on the pages: match the notes the code was built from.
Gaps: Lightning's 0.1 s stun on defences is missing. Current Clash has no training time (removed 2025-03-27) and no training-cost column; ours uses classic grain + time (owner's call).
