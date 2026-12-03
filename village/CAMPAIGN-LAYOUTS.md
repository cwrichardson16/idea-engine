# Campaign layouts: what Clash's goblin levels 1 to 42 actually contain

Written 2026-12-01. Read-only research for the game writer; no code was changed. Purpose: let each of our 42 camps copy its Clash level "for the most part" (which buildings, how many, levels where known, walls, traps, rough layout). Our names and the 1:1 mapping come from `village/CLASH-CAMPAIGN.md` section (a). Never ship a Clash level name.

## Sources

- **Text:** https://clashofclans.fandom.com/wiki/Single_Player_Campaign, fetched 2026-12-01 as raw wikitext through the MediaWiki API (`action=parse&prop=wikitext|images`). Each level has a short section there. That text gives building counts and levels for only about 15 of the 42 levels. For the rest it gives just a strategy that names some defences.
- **Pictures:** each level's section embeds one full-base screenshot. All 42 exist (URLs below, from `prop=imageinfo`). They were all uploaded on 16–20 March 2016. I downloaded every one into the session scratchpad and looked at each myself. They are not in the repo.
- **Per-level pages:** none exist. `Goblin_Outpost`, `Payback`, `Gobbotown`, `Rat_Valley`, `Faulty_Towers` and `Mega_Evil` all return "missing". The only source is the campaign page.
- **Other guides:** not needed. The wiki had a screenshot for every level, so I did not use any third-party guide.
- **Result: all 42 levels have a real source** (a screenshot, plus some wiki text). None is "no source found".

**Caveats (read these first)**
1. **The screenshots are from 2016.** The wiki's own summary has a newer image, `Attack_Singleplayer_(2025).png`, so the map UI has been updated since. I found nothing saying the goblin bases themselves were changed, but I can't prove that today's in-game layouts still match these pictures.
2. **The counts were made by eye** from screenshots about 1,200 px wide. Huts, storages, Cannons, Mortars and walls are easy to tell apart. Some towers are not:
   - Air Defense L1–3 (a small dark wooden tower with a red rocket) can look like a low-level Archer Tower.
   - From L5 up, Archer Towers are stone towers with a purple flag, or with a green roof at higher levels.
   - Wizard Towers are dark stone cones with purple trim.

   Where the wiki text names a building, I used the wiki. Where I'm unsure, the entry says so.
3. **Traps are mostly invisible.** Some early screenshots happen to show Bombs as black balls (levels 5, 6, 7, 9, 10, 11, 12, 13). For the other levels, traps come only from the wiki text ("Bombs in the passage", "Spring Traps at the side entrances") or are unknown.
4. **Levels are given only where the wiki states them.** Elsewhere the level is read from the wall's look: wood = L1, light grey stone = L2–3, dark grey stone = L4, gold = L5. The wiki text backs this up: Rocky Fort's light stone is "level 2", Chimp in Armor's dark segments are "Level 4", and Natural Defense's gold ring is "level 5". One exception: Rat Valley's wall looks like stone, but the text says L1.

## Findings across all 42 levels

- **No Gold Mines or Elixir Collectors in any level.** I saw no Mint- or Farm-type building in any of the 42 screenshots. Every loot holder is a storage (Gold Storage or Elixir Storage) or the Goblin Hall. Gold piles and gold bars appear only as decoration.
- **No army buildings** (Barracks, Army Camp, Laboratory, Spell Factory). Levels 3, 5 and 9 have a ruined army camp or campfire as decoration that doesn't count toward destruction (the wiki says so for 5 and 9).
- **Goblin Huts are the filler.** Clash uses them like our "huts possible as filler":
  - Gobbotown (level 12) has about 15–18 huts and M is for Mortar (13) about 15.
  - Many mid levels have 2–8.
  - Some have none: Payback (1), Danny Boy (23), Faulty Towers (35), Point Man (36), Goblin Picnic (38) and Bait 'n Switch (39).
- **Walls by stage:**
  - 1–16: wooden rings with short stone sections.
  - 17–26: light grey stone in compartments and C-shapes.
  - 27–31: dark stone.
  - 32–42: gold walls, often one 3×3 cell around each building (32, 33, 35, 36, 39) or a spiral maze (37, 38, 42).
- **Most camps sit in the middle of a fixed arena.** The arena is about 44 tiles a side and ringed by pine trees. Exceptions:
  - Queen's Gambit (32), Full Frontal (33) and Point Man (36) pack the base into one corner.
  - Natural Defense (30) puts a walled Gold Storage far from the fort.
- **Torches, signposts, rocks and pine trees are decoration** on nearly every level. Some decorations are special:
  - Statues: levels 8, 11, 12, 18, 38.
  - Leafy trees: levels 18, 20, 21, 23, 24, 30.
  - Christmas trees: levels 8, 12, 18.
  - Halloween headstone: level 27.
- **A wiki loot clash.** The loot table (used in CLASH-CAMPAIGN.md) gives Goblin Picnic 2,000 gold / 270,000 elixir. The level's own text says 140,000 / 140,000. The screenshot has one big Elixir Storage and no Gold Storage, which fits the loot table.

## Clash buildings we don't have yet, and what to use until the Keep 2–5 pack

What we have:
- Defences: Ballista (B, Clash's Cannon), Watchtower (A, Archer Tower), Trebuchet (M, Mortar).
- Traps: Powder Keg (Bomb), Snare (Spring Trap), Great Keg (Giant Bomb).
- Buildings: Keep (K), Mint, Farm, Treasury (G), Granary (E), and huts as filler (H).

Update (Keep 2–5 pack piece 3, 2026-12-02): the Balloonist (Clash's Balloon) flies, and every D below is a real Skyguard (Clash's Air Defense, air only). Before that we had no flyers and the D's were huts. The "Use now: Air Defense → dud building" lines below are history.

| Clash piece | Levels using it (of 1–42) | Use now | Why |
|---|---|---|---|
| Air Defense (D) | 14–16, 18, 19, 21–24, 27–42 (almost every level from 14) | **The Skyguard** (Keep 2–5 pack piece 3, 2026-12-02), on the same spot. Before that, a hut. | It is air only, like Clash's: ground armies play these camps as before, Balloonists get shot. |
| Wizard Tower (W) | 27, 29, 34–36, 38, 40–42 | **The Mage Tower** (Keep 2–5 pack piece 4, 2026-12-02), on the same spot. Before that, a Trebuchet. | Splash at ground and air, range 7, no dead zone, like Clash's. Loot unchanged; every level stays winnable at its Keep (campaign test). |
| Hidden Tesla (T) | 28 (2, between the storages), 30 (4 around the walled Gold Storage) | **Ballista**, plus a Great Keg at the same spot | We have no hidden defences. A Ballista with a Great Keg keeps the "surprise around the loot" idea. |
| Skeleton Trap | 18 (between the Gold Storages), 27 (decor easter egg) | Snare | |
| Pumpkin Bomb | 11 (2, under the left Gold Storage) | Powder Keg | |
| Bomb / Spring Trap / Giant Bomb | many | Powder Keg / Snare / Great Keg | Direct match. |
| Goblin Hut | most | Hut (filler; 250 HP in Clash, 2×2) | |
| Goblin Hall | all | Keep | |
| Gold / Elixir Storage | most | Treasury / Granary | |
| Gold Mine / Elixir Collector | **none** | (do not add) | Clash's camps have none. |
| Dark Elixir drill-like building | 33 and 34 (one small purple building each, unclear) | Hut | No Dark Elixir loot on these levels. |

## How to read the sketches

- Each sketch is a 16×16 top-down grid of **the built-up area only**. Everything around it is empty grass inside the tree ring.
- The isometric diamond is turned 45°:
  - the screenshot's **left corner = top-left**
  - the **top corner = top-right**
  - the **right corner = bottom-right**
  - the **bottom corner = bottom-left**
- A small script turned my by-eye pixel positions into the grid. Positions are rough: within 1–2 cells.
- Every building is one cell, except the Keep (2×2). Wall lines are drawn as continuous lines, so small door gaps may be missing; the text says where the gaps are.
- Legend:
  - K = Goblin Hall (Keep)
  - B = Cannon (Ballista)
  - A = Archer Tower (Watchtower)
  - M = Mortar (Trebuchet)
  - W = Wizard Tower
  - D = Air Defense
  - T = Hidden Tesla
  - G = Gold Storage (Treasury)
  - E = Elixir Storage (Granary)
  - g = gold mine (never used)
  - e = collector (never used)
  - H = Goblin Hut
  - \# = wall
  - x = trap (only where seen or placed by the wiki)

Images are at `https://static.wikia.nocookie.net/clashofclans/images/...`. The full URL for each level is listed under it. Text source for every level: https://clashofclans.fandom.com/wiki/Single_Player_Campaign

---

## 1. Payback → Bandit Camp (Keep 1)

- **Buildings:** Goblin Hall; 1 Cannon (the wiki calls it "strange": a tiny cannon on a soil pad, left of the Hall).
- **Walls:** none. **Traps:** none.
- **Decoration:** 2 torches, a few rocks, 3 pine trees.
- **Missing pieces:** none.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/a/a3/PayBack.png

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . B . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . K K . . . . .
. . . . . . . . . K K . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 2. Goblin Forest → Raider Outpost (Keep 1)

- **Buildings:** Goblin Hall; Archer Tower L1 (just in front of the Hall); 1 Goblin Hut.
- **Walls:** L1 (wood), about 12 pieces in one L-shaped line along the front of the Hall and the tower.
- **Traps:** none.
- **Decoration:** broken windmill, 2 torches.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/a/ac/Goblin_forest_arun.jpg

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . H . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . A . . . K K . . . .
. . . # # # . . . . K K # . . .
. . . . . # # # # # # # # . . .
. . . . . . . . . . . # # . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 3. Goblin Outpost → Rebel Fort (Keep 2)

- **Buildings:** Goblin Hall in the middle; 2 Cannons L1 (one beside the Hall, one in front); 1 Goblin Hut beside the Hall.
- **Walls:** L1 wood, about 30 pieces, in **two C-shaped halves** round the Hall. The gaps between them are doors, and the wiki's tip is to go "through the main door".
- **Traps:** none mentioned.
- **Decoration:** 2 torches; a ruined army-camp pen off to one side (decoration only).
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/e/e3/Goblin_outpost.png

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . # # # # # # # # # # # . .
. . # . . . . . H . . . . # . .
. # # . . . . . . . . . . # . .
. # . . . . . . . . . . . # # .
. . . . . . . . . K K . . . # .
. # . . . . . . . K K . . . # .
. # . . . . . . . . . . . . # .
. # . . . . . . . . . . . . # .
. # . . . . . . . . . . B . # .
. # # . B . . . . . . . . . # .
. . # . . . . . . . . . . # # .
. . # # # # # . . . # # # # . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 4. Rocky Fort → Warlord's Citadel (Keep 3)

- **Buildings:** Goblin Hall; 3 Cannons (L1, L1, L2); 2 Goblin Huts.
- **Walls:** L2 (light stone), a **rectangular ring** of about 40 pieces with an opening on the side that has 2 Cannons. One more Cannon sits on the far side behind a few L1 wooden pieces.
- **Traps:** none mentioned.
- **Decoration:** flag, 2 torches, flowers, 2 signposts outside.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/9/9b/Rocky_Fort.png

```
. . . # # # # # # # # # # . . .
. . . # . . . # # # # . . . . .
. . . # H . . . B . . # # . . .
. . . # . . . . . . H . # . . .
. . . # . . . . . . . . # . . .
. . . # . . . . K K . . # . . .
. . . # . . . . K K . . # . . .
. . . # . . . . . . . . # . . .
. . . # . . . . . . . . # . . .
. . . # . . . . . . . . # . . .
. . . # . . . . . . . . # . . .
. . . # . . . . . . . . # . . .
. . . # . . . . . . B . # . . .
. . . # B . . . . . . . # . . .
. . . # . # # . # # # # # . . .
. . . # # # . . . . . . . . . .
```

## 5. Goblin Gauntlet → The Narrow Gate (Keep 3)

- **Buildings:** Goblin Hall in a small box at one end; 2 Cannons L1, one on each flank outside the walls; 3 Goblin Huts.
- **Walls:** L1 wood, about 40 pieces in **three nested V/chevron lines** that make a narrow passage up to the Hall.
- **Traps:** **Bombs in the passage** (3 can be seen).
- **Decoration:** windmill, 5 torches, a campfire/army-camp ruin at the far edge (doesn't count toward destruction).
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/4/4a/Goblin_Gauntlet.png

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . # . . . . . . # . . . . .
. B . # . # . H . . # . . . . .
. . . # . # . . . . # . . . . .
. . . # . # . . . . # . K K . .
. . . # x # x H . # # . K K . .
. . . # . # . . . # . . . . . .
. . . # . # . . . . # # # . . .
. . . # . # . . . x . . # # # .
. . . # . # # # # # # # . . . .
. . . # . . . . . . . . . B . .
. . . # # # # # . . . . . . . .
. . . . . . H . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 6. Cannonball Run → Ballista Hill (Keep 3)

- **Buildings:** Goblin Hall; 3 Cannons L1 inside the bends; 3 Goblin Huts (1 + a pair).
- **Walls:** L1 wood, about 45 pieces in a **zig-zag ring hugging the Hall**, with no square corners.
- **Traps:** Bombs (2 can be seen next to the Hall).
- **Decoration:** about 10 torches, a small stone ruin, bushes.
- **Correction:** CAMPAIGN-HARDER.md said this level has "two storages". I saw none in the screenshot.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/7/7f/Cannonball_Run.png

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . # # # # # # # # # # # . . .
. # # . . . . . . . . . # . . .
# # . . B . . . . . . B # # . .
# H . . . . . . . . . . . # H .
# . . . x . . . K K x . . . # .
# H . . . . . . K K . . . . # #
# # # . . . . . . . . . . . # #
. . # . . . . . . . . . # # # .
. . # . . . . . . . . . # . . .
. . # # # . . . B . # # # . . .
. . . . # # # # # # # . . . . .
. . . . . . . . # # . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 7. Two Smoking Barrels → Twin Bolts (Keep 4)

- **Buildings:** Goblin Hall; 2 Cannons: **L4** inside the walls in front of the Hall, and L1 outside at the back; 4 Goblin Huts in two pairs.
- **Walls:** about 50 pieces. Wooden lines run along the back and one side. In front, a light-stone line forms a **corridor leading to the Hall**. The wiki says the walls are L1, but part of them looks like stone.
- **Traps:** **Bombs in the corridor** (4 can be seen).
- **Decoration:** 4 short fence pieces at the arena corners, 5 signposts.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/6/65/Two_Smoking_Barrels.png

```
. . . . . . . . . . . . . . . .
. . . . . . . . . B . . . . . .
. . . . . . . . . . . . . . . .
. # # # # # # # . . . . . . # .
. # . . . . . # # # . . . . # .
. # . . . H . . K K . . . H # .
. # . . H . . . K K . . . H # .
. # . . . . . . . . . . . . # .
. # . # # # # # # # # # # . # .
. # x # . . . . . . . . # x # .
. # x # . . . . B . . . # . # .
. # . # . . . . . . . . # x # .
. # . # . . . . . . . . # . # .
. # . # . . . . . . . . # . # .
. # . # . . . . . . . . # . # .
. . . . . . . . . . . . . . . .
```

## 8. Gold Rush → Miser's Hoard (Keep 4)

- **Buildings:** Goblin Hall near the back; 4 Cannons L2 (roughly one per side); 2 Gold Storages in the middle; 2 Goblin Huts.
- **Walls:** an outer L1 wooden ring with **openings on the left and right**, and two light-stone L2 lines inside that split the middle into **two compartments**. About 60 pieces.
- **Traps:** **none** (the wiki says so).
- **Decoration:** statue with gold bars, scattered gold bars, a 2012 Christmas tree.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/8/82/Gold_rush.png

```
. . # # # # # # # # # # # # # .
. # # . . . . . . . . . . . # .
. # . . . . . . K K . . . . # .
. # . B . . . . K K . . B . # .
. # . . . . . . . . . . . . # .
. # # # # # # # # # # # # . # .
. # . . . . . . . . . . . . # .
. . . . . . G . . G . . . . . .
. . . . . . . . . . . . . . . .
. . # # # # # . . . . . . . # .
. # # . . . . # # # # # # . # .
. # . . . . . . . . . . . . # .
. # . B . . H . . H . . B . # .
. # . . . . . . . . . . . . # .
. # . . . . . . . . . . . . # .
. # # # # # . . . . # # # # # .
```

## 9. Maginot Line → Ditch and Rampart (Keep 4)

- **Buildings:**
  - Goblin Hall
  - Mortar L1, in its own small wooden pen
  - 2 Cannons L2
  - 2 Gold Storages and 2 Elixir Storages
  - 4 Goblin Huts
  - 2 small stone sheds that look like Builder's Huts
- **Walls:** almost none. There are only about 8 wooden pieces round the Mortar. The "line" is made of bombs.
- **Traps:** **2 arcs of Bombs, about 25 in all**, in front of the base. There are also about a dozen small dark objects (maybe decoration).
- **Decoration:** campfire ruin (doesn't count).
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/e/e1/Maginot_Line.png

```
. . . . . . . . . . . . . . . .
. . . . . . E . . E . . . . . .
. . x x x x . . . . . x x x . .
. . x . . . x . . . . . . x . .
. . x . B . . . . . . B . x . .
. . x . . . . . K K . . . . . .
. . . . H . . . K K . H . . . .
. . . . . . . . . . . . . . . .
. . . . H . . . . . . H . . . .
. . . . . . G . . G . . . . . .
. . . . . . . . . . . . . . . .
. . . . . # . . . # . . . . . .
. . . . . # . M . # . . . . . .
. . . . . # . . . # . . . . . .
. . . . . # # # # # . . . . . .
. . . . . . . . . . . . . . . .
```

## 10. Rat Valley → Rat's Hollow (Keep 4)

- **Buildings:** Goblin Hall and 1 Elixir Storage inside the ring; 3 Cannons L2 outside it (2 at the back, 1 at the front); 2 Goblin Huts by the front Cannon.
- **Walls:** a **rectangular ring** of about 40 pieces with one gap near the Hall. The wiki says L1, but it looks like light stone.
- **Traps:** **26 Bombs** (wiki), lining the inside of the ring like a moat.
- **Decoration:** rocks only.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/2/24/Rat_Valley.png

```
. . . . . . . . . . . B . . . .
. . . . . . . . . . . . . . . .
. . # # # # # # # # # # # . . .
. . # x . x . . x . . . # . B .
. . # . . . . . . . . . x . . .
. . # x . . . . E . . . # . . .
. . # . . . . . . . . . x . . .
. . # x . . . . . . . . # . . .
. . # # . . . . . . . . x . . .
. . . x . . . . K K . . # . . .
. . . # . . . . K K . . x . . .
. . . x . . . . . # # . # # . .
. H . # # # # . . . # # # # . .
. . . . . . # # . . . . # # . .
. . . . H . . . . . . . . . . .
. . B . . . . . . . . . . . . .
```

## 11. Brute Force → Ironbrow Hold (Keep 4)

- **Buildings:** Goblin Hall; 3 Cannons L4; 2 Elixir Storages and 2 Gold Storages; 6–7 Goblin Huts.
- **Walls:** L1–3, about 80 pieces. An outer wooden diamond ring, an inner ring, and stone sections that make **compartments**.
- **Traps:** Bombs on one side corridor (2 can be seen), plus **2 Pumpkin Bombs under the left Gold Storage** (wiki).
- **Decoration:** statue garden with flower beds outside.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/1/17/Brute_Force.png

```
. . . . . . . . . . . . . . . .
# # # # # # # # # # # # # # # #
# . . . . . . . . . . . . . . .
# . . H . . . H . H . . H . . .
# . . # # # # # # # # # # . . .
# . . . . . . . K K . . # . . #
# . . # B . . . K K . B # . . #
# . . # . . . . . . . . # . . #
# . . # . . . . . . . . # # . #
# . . # # . E . . E . . . # . #
# . . G # # . . . . B . G # . #
# . . . # # # # # # # # # # . #
# . . . . . . . . . . . . . . #
# . . . . H . . x . x . . . H #
# # # # # # # # # # # # # # # #
. . . . . . . . . . . . . . . .
```

## 12. Gobbotown → Mudbury (Keep 5)

- **Buildings:** Goblin Hall in the centre; **about 15–18 Goblin Huts** packed round it; 4 Gold Storages; 6 Cannons L4 round the edge of the town.
- **Walls:** a big **square L1 wooden ring** (about 70 pieces) plus one short L2 stone section inside.
- **Traps:** Bombs (2 can be seen).
- **Decoration:** 2 statues, gold bars, a 2013 Christmas tree.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/6/6b/Gobbotown.png

```
# # # # # # # # # # # # # # # #
# . . . . . . . . . . . . . . #
# . . . . . . . . . . . . . . #
# . . B . H H . H H H . B . . #
# . . . . . . . . . . . . . . #
# . . . . . . G . G . . . . . #
# . . . . H . . . . H . . . . #
# . . B . . . . K K . . B . . #
# . . . . H . . K K H . . . . #
# . . . . H . G . . H . . . . #
# . . . . x . . . G x . . . . #
# . . . . H . H H . H . . . . #
# . . B . . . . . . . . B . . #
# . . . . # # # # # # # . . . #
# . . . . . . . . . . # # # # #
# # # # # # # # # # # # . . . .
```

## 13. M is for Mortar → Stonethrower's Yard (Keep 5)

- **Buildings:**
  - Goblin Hall
  - 4 Cannons L4
  - 2 Mortars L1, side by side in a corner pocket
  - 2 Gold Storages and 2 Elixir Storages, between the rings
  - **About 15 Goblin Huts**: about 10 in the inner ring, about 5 in the outer
- **Walls:** L1–2, **two nested diamond rings** (about 90 pieces) with stone sections by the Mortars.
- **Traps:** Bombs and **Spring Traps** (the first Spring Traps; 2 Bombs can be seen by the Mortars).
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/c/c0/M_is_for_Mortar.png

```
# # # # # # # # # # # # # # # #
# . . . . . . . H . . . . . . #
# . . . . H H . . H H . . . . #
# . B # # # # # # # # # . B . #
# . . # H . . . . . . . . . . #
# . . . # H H . H H . . . . . #
# . E . # H . . . . H # . G . #
# . . . # . . . K K . H . . . #
# . . . # H . . K K . # . . . #
# . E . # . . . . . H # . G . #
# . . . # # # # # # # # . . . #
# . . . B . . . . . # B . . . #
# . . . . . M . . M # . . . . #
# . . . . . . . . . # . . . . #
# . . . . . x . . x . . . . . #
# # # # # # # # # # # # # # # #
```

## 14. Megablaster → Thunder Ridge (Keep 5)

- **Buildings:** Goblin Hall; 2 Cannons L5 and **1 Cannon L8**; **Air Defense L1**; 2 Gold Storages; 4 Goblin Huts in two pairs. One more small building in front of the Hall isn't identified.
- **Walls:** L1–2, about 70 pieces in a **spiral / maze**. Long wooden corridors lead troops round, and an L2 stone pocket guards the L8 Cannon.
- **Traps:** **Spring Traps at the side entrances, Bombs along the stone walls** by the L8 Cannon (wiki). The sketch's x marks are guesses at "side entrances".
- **Use now:** Air Defense → hut-sized dud building (see the table above).
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/3/3b/Megablaster.png

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. # # # # # # # # # # # # # # .
. . . . H H . . B . H . H . # .
. . . # # # # . . . . . . . # .
# . . . . . . . K K . . . . . #
# . . . G . . . K K . G . . . #
# . . x . # . . . . . . . . . #
# . . . . # . . . . . . x . . #
# . . . . # x . . . . . . . . #
# . . . B # B # x # # D . # . .
# . . . . . . . . . . . . # . .
# # . . . . . . . . . . . # . .
. # # # # # # # # # # # # # . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 15. Immovable Object → Oakheart Bastion (Keep 5)

- **Buildings:**
  - Goblin Hall in a tight core with 1 Air Defense, 1 Elixir Storage and 1 Gold Storage
  - About 3 Cannons
  - 4 Goblin Huts in two pairs
- **Walls:** L1–2, about 70 pieces in **nested wooden rings with stone sections**, leaving a side entrance.
- **Traps:** **Spring Traps at the side entrance to the Cannons** (wiki; positions guessed).
- **Decoration:** 4 signposts.
- **Use now:** Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/b/b2/Immovable_Object.png

```
. . . . . . . . . . . . . . . .
# # # # # # # # # # # # # # . .
# . . . . . . . . . . . . # # #
# . H . H . . . . . . H . H # #
# . # # # # # # D # # # . . # #
# . . . . . . . . . . . . # . #
# . . . . G . . K K E . . # . #
# . . . . . . . K K . . . # . #
# . . . . B . . . . B . . # . #
# . . . . . . B . . . . . # . #
# . . . . . . . . . . . . # . #
# . . . . # # # # # # . . # . #
# . . x . . . . . . . # # # . #
# # # # # . . . . . . . # # # #
. . . . # # # . x . . . . . . .
. . . . . . . . . . . . . . . .
```

## 16. Fort Knobs → Pikewall (Keep 5)

- **Buildings:**
  - Goblin Hall
  - 4 Cannons, one per side between the rings
  - 2 Elixir Storages and 2 Gold Storages
  - **2 Air Defenses outside the walls**: dark wooden towers, which fits the wiki's tip to take them out with Archers from outside
  - 4 dark cylinder towers that look like Mortars: 2 in the inner ring by the Hall, 2 between the rings
- **Walls:** L1–2, about 90 pieces in **two nested diamond rings**.
- **Traps:** not mentioned.
- **Decoration:** 2 log stumps by the Hall, 4 signposts.
- **Use now:** Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/c/c9/Fort_Knobs.png

```
. . # # # # # # # # # # # # # #
. . # . . . . . . . . . . . . #
. . # . B . E . . M . E . B . #
. . # . . . . . . . . . . . . #
. . # . # # # # # # # # # # . #
. . # . # . . . . . . . . # . #
D . # . # . . . . . . M . # . #
. . # . # . . . . K K . . # . #
D . # . # . . . . K K . . # . #
. . # . # . . . . . . . M # . #
. . # . # # # # # # # # # # . #
. . # . . . . . . . . . . . . #
. . # . . . . . . . . . . . . #
. . # B . . G . M . . G . B . #
. . # . . . . . . . . . . . . #
. . # # # # # # # # # # # # # #
```

## 17. Watchtower → Lookout Crag (Keep 5)

- **Buildings:**
  - Goblin Hall in a **small stone box** (about 16 pieces)
  - Right outside the box: **1 Archer Tower L10**, far above the Hall's level (the wiki says so)
  - About 3 Cannons
  - 2 Elixir Storages and 2 Gold Storages
  - 2 Goblin Huts
- **Walls:** about 50 pieces: the stone box plus wooden L-shapes on two sides and a stone line on the third.
- **Traps:** not mentioned.
- **Decoration:** a field of about 12 torches on one side.
- **Use now:** a Watchtower at a level far above the Keep (Clash puts a TH8-level tower in a TH5 camp).
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/8/85/Watchtower.png

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . # # . . #
. . . . . . # # # # # # . . . #
. # # # # # E . . . . . . . . #
. . . B . . . # # # # # # A . #
# . . . . . . # . . K K # . . #
# # . . . . B # . . K K # . . #
. # . . . . . # . . . . # . . #
. # # B . . . # # # # # # . H #
. . # . . . E . . . . G . . . #
. . # # . . . . G . . . . . H #
. . . # . . . . . . . . . . . #
. . . # # # # # # # # # # # # .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 18. Fool's Gold → Gilded Snare (Keep 5)

- **Buildings:**
  - Goblin Hall
  - **3 Gold Storages** in a row
  - 2 Elixir Storages
  - 2 Archer Towers (stone, purple flag)
  - 2 Air Defenses (wooden)
  - 3 Mortars
  - 3 Cannons
  - 2 Goblin Huts
- **Walls:** L1 wood, about 120 pieces in **three nested diamond rings** with the Hall in the innermost. One Mortar sits half inside a wall.
- **Traps:** **Skeleton Traps between the Gold Storages** (wiki).
- **Decoration:** a line of gold bars outside (the "fool's gold"), palms and a statue, 2 leafy trees, a Christmas tree.
- **Use now:** Air Defense → dud building; Skeleton Trap → Snare.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/4/41/Fool%27s_Gold.png

```
. . . . . . . . . . . . . . . .
# # # # # # # # # # # # # # # #
# . M . . D . . A . H . . B . #
# . . . . . . . . . . . . # # #
# E . # # # # # # # # # # # # #
# . . # . # # # # # # # . G # #
# . . # . # . . . . # . . x . #
# . . # # # . K K . # M . # x #
# . M # # . . K K . # . . G . #
# . . # # . . . . . # . . # . #
# . . # # # # # # # # . # G . #
# . E # # # # # # # # # # . . #
# . . . . . . . A . . . . . . #
# . B . . D . . . . H . B . . #
# # # # # # # # # # # # # # # #
. . . . . . . . . . . . . . . .
```

## 19. Thoroughfare → Crossroads Toll (Keep 6)

- **Buildings:**
  - Goblin Hall
  - **3 Archer Towers standing outside the walls** (the wiki tip says "each of the Archer Towers")
  - **2 Air Defenses** beside the Hall
  - 4 Cannons and 1 Mortar
  - 2 Gold Storages
  - 2 Elixir Storages, each in its own small wall pen
  - 2 Goblin Huts
- **Walls:** about 70 pieces of wooden runs and stone sections. They form **lanes ("thoroughfares") through the base**, not a closed ring.
- **Traps:** not mentioned.
- **Decoration:** 7 torches.
- **Use now:** Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/d/d9/Thoroughfare.png

```
. . . . . . . . A . . . . . . .
. . . . . . . . . . . . . . . .
. . . # # # # # # # # # # . . .
. . . . . . . D D . # . # # . .
. . A . B . . . . . # B . # A .
. . . # H . . . . . # H . # . .
. . . # . . . . K K . # . # . .
. . # # . . . . K K . . . # . .
. # . . . . . . . . . . . . . .
. # . . # # G . M . G . . . # .
. # . B . . # # # # # # B . # .
. # . . . . . . . . . . . . # .
. # . . . . . . . # . . . . # .
. # # . . . . . . # # . . . # .
. . # E . . . . . . # . E . # .
. . # # # . . . . . # # # # # .
```

## 20. Bouncy Castle → Hayloft Hold (Keep 6)

- **Buildings:**
  - Goblin Hall
  - 2 Archer Towers side by side
  - 3 Cannons and 2 Mortars
  - 1 Gold Storage and 2 Elixir Storages (elixir-heavy loot)
  - 3 Goblin Huts in a row
- **Walls:** L2–3 stone, about 60 pieces. A compact **castle shape** in one half of the arena, plus a long straight wall that runs out from it.
- **Traps:** not mentioned.
- **Decoration:** 4 leafy trees.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/e/e8/Bouncy_Castle.png

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . # # # # # # # # # # # # . .
. . # . . . . E . E . . G # . .
. . # # B . . . . . . . . # . .
. . . # . . . . . . . . . # . .
. . H # . . . . . . . . . # . .
. . . # . M . . K K . A . # . .
. . H # . . . . K K . . . # # #
. . H # . . . . . . . A . . . #
# # # # . M . . . . . . . B . #
# . . . # # # # # # # # # # # #
# B . # # # # # # # # # # . . .
# # # # # . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 21. Fikova → Wychwood (Keep 6)

- **Buildings:**
  - Goblin Hall
  - 2 Gold Storages and 2 Elixir Storages
  - 3 Mortars and 2 Cannons
  - **About 4 small wooden towers**, which I read as Air Defenses (the wiki says "Air Defenses", plural). Some could be low Archer Towers.
  - 4 Goblin Huts
- **Walls:** few: about 20 wooden pieces in three short Ls.
- **The real wall is the trees:** **about 25 pine trees ring the core like a hedge maze.**
- **Traps:** not mentioned.
- **Decoration:** 6 leafy trees/bushes.
- **Use now:** Air Defense → dud building. Trees as obstacles, if our trees block troops.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/e/ec/Fikova.png

```
. . . E . G . . . . . . E . G .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . B . . . . . . B . . . .
. # . . . . . . K K . . . # . .
. # # . . . . . K K . . . # . .
. . # . M . . . . . . . M # . .
. . # . . . D . . D . . . # . .
. . # . H . . . . . . H . # . .
. . # . . . . . . . . # # # . .
. . # . H . D . . D . H . . . .
. . . . . . . . . . . . . . . .
. . . . . # . . . . . . . . . .
. . . . . # . M . . . . . . . .
. . . . . # # . . . . . . . . .
. . . . . . # # # # . . . . . .
```

## 22. Gobbo Campus → Scribes' Close (Keep 6)

- **Buildings:**
  - Goblin Hall with **8 Goblin Huts** in one compartment (the "campus")
  - 2 Gold Storages, 2 Elixir Storages, 1 Mortar, 2 Air Defenses and 2 Cannons in the second compartment
  - **3 Archer Towers outside the walls**
- **Walls:** L2–3 stone, about 70 pieces in **two compartments**.
- **Traps:** not mentioned.
- **Decoration:** 5 signposts.
- **Use now:** Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/b/b2/Gobbo_Campus.png

```
. . . . . . . . A . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. # # # # # # # # # # # # . . .
. # H . H . . . K K H H # # . .
. # H . . . . . K K H H . # . .
. # . . H . . . . . . . . # . .
. # # # # # # # # # # # . # . .
A # # . G . . M . . G # . # . A
. # # . . . . . . . . # . # . .
. # # . . . . . . . . # . # . .
. # # . . E . D . . E # . # . .
. # # . . . . . . . . # . # . .
. . # . . . . . . . . . . # . .
. . # . B . # D # B # # # # # .
. . # # # # # . . . . . . . . .
```

## 23. Danny Boy → Piper's Barrow (Keep 6)

- **Buildings:**
  - Goblin Hall
  - **4 Archer Towers, one at each point of the cross**
  - 4 Cannons, 1 Mortar and 1 Air Defense
  - 2 Gold Storages and 1 Elixir Storage
  - **No huts**
- **Walls:** stone, about 70 pieces in a **zig-zag cross-shaped ring with narrow bottlenecks** (the wiki calls them that).
- **Traps:** **traps in each bottleneck** (wiki; type not given).
- **Decoration:** 4 leafy trees.
- **Use now:** Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/8/85/Danny_Boy.png

```
. . . . . . . # # . . . . . . .
. . . . . # # # # . A . . . . .
. . . # # # . . # . . . . . . .
. . # # . . . . # # # # # . . .
. . # # B . . . . . . . # # . .
. . . # . . . D . . B . . # . .
. . # # . . . . . . G . . # . .
A . # . . G . K K . . . . # . .
. . # . . . . K K . . . . # . .
. . # . . . . . . . E . . # . .
. . # . B . . . M . . . . # . .
. . # . . . . . . . . B . # . A
. . # . . . . . . . # # # # . .
. . . # . . . # # . # . . . . .
. . . # # A . # # # # . . . . .
. . . . . # # # . . # . . . . .
```

## 24. Ommahha Beech → Saltmarsh Strand (Keep 6)

- **Buildings:**
  - Goblin Hall
  - **4 Archer Towers** (the "bottom" ones are the wiki's tip)
  - 2 Air Defenses
  - 2 Mortars and 2 Cannons
  - 1 Gold Storage and 1 Elixir Storage
  - 4 Goblin Huts
- **Walls:** stone, about 60 pieces: an **irregular compound** plus a long straight "beach" wall on one side.
- **Traps:** not mentioned.
- **Decoration:** 2 leafy trees, flowers.
- **Use now:** Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/7/79/Ommahha_Beech.jpg

```
. . . . . . . . . . . . . . . .
. . # # # # # # # # # # # # . .
. . . . . . . . . . . . . . . .
. . . . . M . . . . M . . . . .
. . . . # # # . # # # # # # # .
# # # # . . . . . . . . . . # .
# . G . A . . . . . . A . E # .
# . . . . . . . . K K . . . # .
# . . . . . . . . K K . . . # #
# . B . H . . . . . . . . B . #
# # . . H . . . . . . H . . . #
. # . . . . D . . D . . # # # #
. # # # # # . . . . . H # . . .
. . . . . . # # # A # # # . . .
. . . . . . . A . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 25. Walls of Steel → Ironbound Walls (Keep 6)

- **Buildings:**
  - Goblin Hall
  - **3 Gold Storages and 3 Elixir Storages**
  - 2 Archer Towers and 2 Mortars
  - 4 Cannons (one in a separate small pen in front)
  - **6 Goblin Huts**
  - **No Air Defense:** the wiki says balloons meet nothing that targets them
- **Walls:** dark stone, about 70 pieces: a **big C-shaped fort** with two side entrances, plus a small C-pen in front.
- **Traps:** **"many traps" at the two side entrances** (wiki). The sketch's x marks are guesses.
- **Decoration:** 3 signposts.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/1/13/Walls_of_Steel.jpg

```
. . . . . . . . . . . . . . . .
. . . . x . # # # # # # # # # .
# # # # # # # . . . . . . . # .
# . B . G . . M . . . H . B # #
# . . . . . . . . . . . . . . #
# . G . G . . . . . . H . H . #
# . . . . . . . . . . . . . . #
. . . . A . . . K K . . A . . .
. . . . . . . . K K . . . . . .
# . . . . . . . . . . E . E # .
# H . . . H . . . . . . . . # .
# . . . . . . . . . . . . . # .
# . . . . . . M . . E . . B # #
# . B . H . . . . . . . . . . #
# # # # # # . . . x # # # # # #
. . . . . . . . . . . . . . . .
```

## 26. Sicilian Defense → Bishop's Ward (Keep 6)

- **Buildings:**
  - Goblin Hall
  - **3 Archer Towers**: 2 outside at one end, 1 inside a pocket at the other
  - 4 Cannons
  - 2 Gold Storages and 2 Elixir Storages, with the Elixir Storages in pockets at the two far ends
  - 4 Goblin Huts in two pairs
  - No Air Defense and no Mortar
- **Walls:** stone, about 70 pieces in a **long spine with side pockets**, like a chess opening.
- **Traps:** not mentioned.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/b/b8/Sicilian_Defence.jpg

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
# . . . . . A . . . A . . . . .
# # # # # # # # # # # . . . # #
# . E . . . . . . . # # # # E #
# . . . . . . . . . . B . . . #
# . . . B . . . K K . . . . . #
# # . H . . . . K K . G . H . #
. # . H G . # # # # . . . H # #
. # . . . . . . . . . . . # # .
. . # # B . . . . . B . # # . .
. . . # # # # . A # # # # . . .
. . . . . . # . . . . . . . . .
. . . . . . # . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 27. Obsidian Tower → Blackstone Spire (Keep 7)

- **Buildings:**
  - Goblin Hall in its own compartment
  - **2 Wizard Towers** in the walled core (the first Wizard Towers)
  - 2 Gold Storages, 2 Elixir Storages and 2 Goblin Huts in the core
  - **4 Archer Towers** round the outside
  - **2 Air Defenses, each in its own small walled box**
- **Walls:** dark stone, about 90 pieces: a core box, two Air Defense boxes and the Hall's compartment.
- **Traps:** a Halloween headstone at the bottom hides **Skeleton Traps** (wiki easter egg).
- **Use now:** Wizard Tower → Trebuchet; Air Defense → dud building; Skeleton Trap → Snare.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/9/9e/Obsidian_Tower.jpg

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . # # # # # # # # # . . . .
. . . . . A . . K K . A . . . .
# # # # . . . . K K . # # . . .
# . D # # # # # # # # . # . . .
# # . # # G . W . G . # # . . .
. # # # # . . . . . . # # . . .
. . . # # E . W . E . # # # # #
. . . # # . . . . . . # . D . #
. . . # # # # # # # # # # # # #
. . . # . A H . . H . A . . . .
. . . # . . . . . . . . . . . .
. . . # # # # . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 28. Arrow Head → Spearpoint (Keep 7)

- **Buildings:**
  - Goblin Hall
  - **4 Archer Towers**, 1 Air Defense, 2 Mortars and about 4 Cannons
  - 2 Gold Storages in a pen at the "tip"
  - 2 Elixir Storages in a pen on one wing
  - **2 Hidden Teslas between the storages** (wiki), behind a **double wall layer**
- **Walls:** stone, about 80 pieces in an **arrow / cross shape** with a storage pen on each arm.
- **Traps:** none mentioned besides the Teslas.
- **Decoration:** 2 torches, logs.
- **Use now:** Hidden Tesla → Ballista + Great Keg; Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/7/73/Arrow_Head.jpg

```
. . . . . . . . . . . . . . . .
# # # . . . . . . . . . . . . .
# . # # # # # # . # # # # # # #
# . E . E . . . . . . G T . G #
# . . . . . . . . . # # # # # #
# . . . # # # # D # # # . . . .
. A . . . B . . . . B # T # . A
. . . # . . . . . . . . . # . .
. . . # . . . . . . . . . # . .
. . . # # . . . K K . M . # . .
. . . . # . . . K K . . . # . .
. . A . # . . . . . . . . # A .
. . . . # B . . M . B . # # . .
. . . . . # # . . . # # # . . .
. . . . . . # # . # . . . . . .
. . . . . . . . . . . . . . . .
```

## 29. Red Carpet → Royal Road (Keep 7)

- **Buildings:**
  - Goblin Hall
  - 2 Archer Towers, **2 Wizard Towers**, 1 Air Defense
  - 2 Mortars and 2 Cannons
  - 2 Gold Storages and 2 Elixir Storages
  - 3 Goblin Huts
  - Everything is packed into one compact square
- **Walls:** dark stone, a **single tight square ring** of about 45 pieces with one opening (the wiki's tip drops troops "at the opening").
- **Traps:** not mentioned.
- **Use now:** Wizard Tower → Trebuchet; Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/f/f6/Red_Carpet.jpg

```
. . . . . . . . . . . . . . . .
. # # # # # # # # # # # # # # .
. # . . . . . . . . . . . . # .
. # H . . A . . . . A . G . # .
. # H . . . . . . . . . . . # .
. # . . . . . D . . . . . . # .
. # H . . M . . . . M . G . # .
. # . . . . . . . . . . . . # .
. # . E . . . . K K . . E . # .
. # . . . . . . K K . . . . # .
. # . . . . . . . . . . . . # .
. # . W . B . . . B . . . W # .
. # . . . . . . . . . . . . # .
. # . . . . . . . . . . . . # .
. # # # # # # # # # # # # # # .
. . . . . . . . . . . . . . . .
```

## 30. Natural Defense → Wildwood Vault (Keep 7)

- **Buildings:**
  - **The fort**, at one corner of the arena: Goblin Hall, 1 Air Defense, 1 Mortar, 4 Cannons and **about 10 Goblin Huts** (a centre pen of 4 and two side pens of 3).
  - **The vault**, far from the fort: **1 Gold Storage inside a ring of L5 (gold) walls, guarded by 4 Hidden Teslas** marked by flower beds (wiki). This is where the 150,000 gold sits.
- **Walls:** about 100 pieces: dark stone in the fort (compartments), plus the gold ring of about 12 pieces round the vault.
- **Traps:** the Teslas are the "traps".
- **Decoration:** 3 leafy trees by the vault, torches with a short wall between the fort and the vault, signposts.
- **Use now:** Hidden Tesla → Ballista + Great Keg; Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/a/a3/Natural_Defense.jpg

```
. . . . # # # # # . . . . . . .
. . . . # H H H # B # # # # # #
. . . . # . . . . . . . M . D #
. . . # . . B . . . . . . . . #
. . . # # # # # # # # K K . . #
. . . . . . # # H . # K K . B #
. . . . . . . # . H . # . . . #
. . . . . . . # H H . # . . . #
. . . . . # . # # # # # . . H #
. . . . . . # . . . # . B . H #
. . # T . . # # . . # . . . H #
T . # # # . . . . . # # # # # #
. # # G T . . . . . . . . . . .
. # # # # . . . . . . . . . . .
. # # . . . . . . . . . . . . .
. . . T . . . . . . . . . . . .
```

## 31. Steel Gauntlet → Anvil Pass (Keep 7)

- **Buildings:**
  - Goblin Hall
  - 2 Archer Towers, 2 Air Defenses
  - 2 Mortars (one at the top, one at the bottom)
  - 4 Cannons
  - 2 Gold Storages and 2 Elixir Storages
  - 2 Goblin Huts
- **Walls:** dark stone, about 110 pieces in **three broken concentric rings**. These form long corridors (the "gauntlet"), with a gap at the bottom.
- **Traps:** not mentioned.
- **Use now:** Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/3/39/Steel_Gauntlet.jpg

```
# # # # # # # # # # # # # # # #
# . . . . G . . E . E . . . . #
# . . G . . # # # # # # M . . #
# . # # # # . . . . . . . . . #
# . . . # # # # # # # # # . . #
# . . . # B . H H . B . # . . #
# . . . # . . . . . . . # . . #
. . . . # D . . K K D . # . . #
# . . . # . . . K K . . # # . #
# . . . # B . A . . B . # # . #
# . . . # # # # # # # # # # . #
# . . . . . . . . . . . . A . #
# # . M . . . . . . . . . # . #
# # . . . . . . . . . . . # . #
# # # # # # # # # # # # # # . #
# # # # # # # # # # # # # # # #
```

## 32. Queen's Gambit → The Duchess's Ploy (Keep 7)

- **Buildings:**
  - Goblin Hall
  - **4 Archer Towers in a block** in the middle of the fort
  - 2 Air Defenses, 1 Mortar and 2 Cannons
  - 2 Gold Storages and 2 Elixir Storages
  - **about 7 Goblin Huts**
- **Layout:** everything sits in a **walled rectangle in one corner of the arena**. The rest of the arena is empty.
- **Walls:** gold (L5), about 70 pieces, plus a short tail wall.
- **Traps:** **Bombs in front of the fort** (wiki).
- **Decoration:** torches, signposts.
- **Use now:** Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/4/4e/Queen%27s_Gambit.jpg

```
. # # # # # # # # # # # # # # .
. # . . . . . . . . . . . . # .
. # . B . D . . K K M . B . # .
. # . . H . . . K K . . . . # .
. # . E . H . D . . H . G . # .
. # . . . . . . . . . . . . # .
. # . . . H . A . A . H . . # .
. # . E . H . . . . H . . G # .
. # # # # # # A # # # # # # # .
. . . . # . . . . A . . . . . .
. . . . # # . . . . # . . . . .
. . . . . # . . . . # . . . . .
. . . . . x x . . . # . . . . .
. . . . . # x . . . # . . . . .
. . . . . # # . . . # . . . . .
. . . . . . # . . . # . . . . .
```

## 33. Full Frontal → Open Field (Keep 7)

- **Buildings:**
  - Goblin Hall
  - **4–5 Mortars**, 2 Air Defenses and 3 Cannons
  - 2 Gold Storages and 2 Elixir Storages
  - 4 Goblin Huts
  - 1 small purple building, unclear (looks like a Dark Elixir drill)
  - **No Archer Towers**
- **Layout:** packed into **one corner**, with a long open field in front.
- **Walls:** gold (L5), about 110 pieces in a **grid of single cells**, one round each building. The wiki's tip breaks the "junctions at the top".
- **Traps:** not mentioned.
- **Decoration:** torches, signposts.
- **Use now:** Air Defense → dud building; the purple building → hut.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/f/f8/Full_Frontal.jpg

```
. . . . . . . . . . . . . . . .
# # # # # # # # # # # # # # # #
# . . . # . . # . . . # . . . #
# G . . # . . M . . M # E . . #
# . . . # . . # . . . # . . . #
# # G B # # # K K # B # E # # #
# . . . # . . K K . . # . . . #
# B . . D . H H . . D # . . . #
# . . . # . . # . . . # . . . #
# # # # # # H # # # # # # # # #
. . . . # . . # H . M # . . . .
. . . . M . . # . . . # . . . .
. . . . # . . # . . . # . . . .
. . . . # . . # . . . . . . . .
. . . . # . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 34. Chimp in Armor → Boarhide Barracks (Keep 7)

- **Buildings:**
  - Goblin Hall
  - **4 Gold Storages** and 2 Elixir Storages (gold-heavy loot)
  - **2 Wizard Towers**, 2 Air Defenses, 2 Mortars and about 5 Cannons
  - 4 Goblin Huts
  - 1 small purple building, unclear
- **Walls:** gold, with **L4 dark sections on the right side** (wiki), about 60 pieces in **one dense diamond ring**.
- **Traps:** not mentioned.
- **Use now:** Wizard Tower → Trebuchet; Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/0/0b/Chimp_in_Armor.jpg

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . # # # # . .
. . # # # # # # # # # . . # . .
. . # . . . B . . B . B . # . .
. . # . . . . . . . . . . # . .
. . # . G . . G . G . G . # # .
. # # . . . . . . . . . . . # .
. # D . W . . . K K . W . D # .
. # . . . . . . K K . . . . # .
. # M . E . . . . . E . . M # #
# # . . . . B . B . . . . . . #
# . . H . H . . . . H . H . . #
# # # # # # # # # # # # # # # #
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 35. Faulty Towers → Leaning Towers (Keep 8)

- **Buildings (wiki):**
  - Goblin Hall
  - **3 Cannons L8**
  - **2 Archer Towers L6**
  - **1 Mortar L5**
  - **1 Air Defense L3**
  - **3 Wizard Towers L2**
  - 3 Gold Storages and 3 Elixir Storages
  - **No huts**
- **Walls:** gold, about 100 pieces in a **cross-shaped grid where every building has its own 3×3 cell**.
- **Traps:** not mentioned.
- **Decoration:** leafy trees, flowers.
- **Use now:** Wizard Tower → Trebuchet; Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/c/cd/Faulty_Towers.jpg

```
. . # # # # # # # # # # # . . .
. # # . . . # . # . . . # . . .
. # . . E . # . E . E . # . . .
. # . . . . # . # . . . # # # .
. G # # # A # # # # # # # # # .
. # . . . . # W . # B . . G # .
. # . . . . # . . # . . . . # .
. W . . B . # K K # . . . . # .
. # # # # # # K K # D . W . # .
. # . . . . # . . # # # # # # .
. # . . B . M . . # A # # # # .
. # # # # . # . . # . # . . . .
. . . . # . # . . # # # . . . .
. . . . # . # G . # # . . . . .
. . . . # # # . . # . . . . . .
. . . . . # # # # . . . . . . .
```

## 36. Point Man → Vanguard Point (Keep 8)

- **Buildings:**
  - Goblin Hall
  - **1 Wizard Tower standing alone outside the walls** (the "point man"), with **Bombs round it** (wiki)
  - 2 Archer Towers, 1 Air Defense, 2 Mortars and 4 Cannons
  - 2 Gold Storages and 2 Elixir Storages
  - **No huts**
- **Layout:** a fort in one corner.
- **Walls:** gold, about 70 pieces in cells.
- **Traps:** Bombs round the outlying Wizard Tower.
- **Use now:** Wizard Tower → Trebuchet; Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/f/fa/Point_Man.jpg

```
. . . . . . . . . . . . . . . .
. # # # # # B # # # D # # # # #
# # M . . # . . . . # . . . . #
# . . . . # K K . . # . . M . #
# . . . . # K K . . B . . . . #
# # # A # # # # # # # # # A # #
# . . . . # . . . . # . . . . #
# . . . . # . . . . G . . . . #
# . . . . # E . . . # . . . . #
# . B . . # . . . . # . . B . #
# # . . . # E . . . G . . . . #
. # # # # # # # # # # # # # # #
. . . . . # x . W . x . . . . .
. . . . . . # . . . # . . . . .
. . . . . . # . x . . . . . . .
. . . . . . . . . . . . . . . .
```

## 37. Triple A → Threefold Watch (Keep 8)

- **Buildings:**
  - Goblin Hall
  - **3 Archer Towers** (2 outside the walls, 1 inside)
  - **2–3 Air Defenses**: I can see 2; the name "Triple A" and the wiki's plural suggest 3
  - 2 Mortars and 4 Cannons
  - 2 Gold Storages and 2 Elixir Storages
  - 4 Goblin Huts
- **Walls:** gold, about 110 pieces in a **spiral / maze of rings**.
- **Traps:** not mentioned.
- **Decoration:** signposts, torches.
- **Use now:** Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/0/05/Triple_A.jpg

```
. . . . . . . . . . . . # # . .
. # # # # # . . . . . . . # # .
. # . E . # . H . . . . E . # .
. # . . . # . . H . . . . . # .
. # . # # # # # # # # # . . # .
. # B . . D . . A . D # B . # .
. # . # . . . . . . . # . . # .
A # . # . . . K K . . # . . # A
. # . # B . . K K . B # . . # .
. # . # . . . . . . . # . . # .
. # . # . . H . H . . # . . # .
. # . G # # # # # . . G . . # .
. # . . . . . . . . . . . # # .
. # . M . . . . . . . M . # . .
. # . . . . . . . . . . . # . .
. . . . . . . # # # # # # . . .
```

## 38. Goblin Picnic → Harvest Feast (Keep 8)

- **Buildings:**
  - Goblin Hall
  - **1 large Elixir Storage in the centre** and no Gold Storage (fits the elixir-only loot)
  - **3 Wizard Towers**, 2 Archer Towers (outside), 2 Air Defenses
  - 2 Mortars and 1–2 Cannons
  - **No huts**
- **Walls:** gold, about 100 pieces in a **maze**.
- **Traps:** not mentioned.
- **Decoration:** a P.E.K.K.A statue in a black-walled pen in one corner (a Christmas easter egg).
- **Use now:** Wizard Tower → Trebuchet; Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/3/3e/Goblin_Picnic.jpg

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . A . . . . . . . . .
. . . . . . . # # # # # # # # .
# # # # # # # # . K K . D . # .
# . M . W . W . . K K . . . # .
# . . . . . . # # # # # # . # .
# # # # # # # . . . W . D . # A
. . . # . . . . E . . . . . # .
. . . # . . . . . . . . . . # .
. . . # # B . . . . . # # . . .
. . . . # . . . # # # . M # . .
. . . . # # # . . . # # # # # .
. . . . . . # # # . . . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 39. Bait 'n Switch → Fool's Bargain (Keep 8)

- **Buildings:**
  - Goblin Hall in the walled grid, with 2 Air Defenses, 2 Mortars and 4 Cannons
  - **The bait, outside the walls:** **2 Elixir Storages and 2 Gold Storages** on the open grass
  - No Archer Towers and no huts
- **Walls:** gold, about 80 pieces in a **grid of cells**.
- **Traps:** not mentioned, but the small post markers inside some cells may be traps.
- **Use now:** Air Defense → dud building. The bait idea works as it is: loot outside, defences inside.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/7/7e/Bait_%27n_Switch.jpg

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
. . . . # # # # M # # # # . . .
. # # # # . # . . . # . # # . .
E . # . . . # . . . # . . # E .
. . # B . . # K K # # B # # # #
. # # # # # # K K . # . . . . #
. . # . . . # . . . # . . . D #
. D # . . . # . . . # . . . # #
. . # . . . # . . . # . . . # .
. . # . . . # M . . # . # # # .
G . # B . . # . # # # B # . G .
. . # . . # # # # . # . . . . .
. . # # # # # . . . # . . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 40. Collateral Damage → Ruin and Rubble (Keep 8)

- **Buildings:**
  - Goblin Hall
  - 1 Wizard Tower, 1 Archer Tower, 1 Air Defense
  - 2 Mortars and 2 Cannons
  - 2 Gold Storages and 2 Elixir Storages
  - **about 9–10 Goblin Huts** packed in the middle
- **Walls:** gold, about 60 pieces in **one tight rectangle**.
- **Traps:** not mentioned.
- **Use now:** Wizard Tower → Trebuchet; Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/4/4f/Collateral_Damage.jpg

```
. . . . . . . . . . . . . . . .
. . . # # # # # # # # # # . . .
. . # # . . . . . . . . . # . .
. # # . B . . . W . . B . # . .
. # . . . . . . . . . . . # . .
# # . . H . . . . . . H . # . .
# . . . . . . . . . . . . # # .
# # A . H . . . K K . . . E # .
. # . . . . . . K K . . . . # .
. # . . H . . . . . . H . . # .
. # E . H . M . . M . H . D # #
. . # . . . . . . . . . . . . #
. . # . . . . H H . . . # # # #
. . # . . G . # # # G # # . . .
. . # # # # # # . . . . . . . .
. . . . . . . . . . . . . . . .
```

## 41. Choose Wisely → Two Roads (Keep 8)

- **Buildings:**
  - Goblin Hall with **1 Wizard Tower** beside it
  - 2 Archer Towers "on the outskirts", at two corners
  - 2 Air Defenses, 2 Mortars and 4 Cannons
  - 1 Gold Storage and 1 Elixir Storage
  - 4 Goblin Huts
- **Walls:** gold, about 80 pieces: an inner ring plus an **outer C-wall that splits the approach into two routes**.
- **Traps:** not mentioned.
- **Use now:** Wizard Tower → Trebuchet; Air Defense → dud building.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/8/8a/Choose_Wisely.jpg

```
. . . . . . . . . . . . . . . .
. . . . . . . . . . . # # # # .
. # # # # # # # M # # # . . # #
# # . . . . . . . . . . . . . #
# . A . . . . . . . . H . . . #
# . . . B . . G . D . . . . . #
# # # # . . . . . . . B . . . #
. . . . H . K K . W . . . . . #
. . . . H . K K . . . B . . # .
# . . . . . . . . D . . . . # .
# . A . B . E . . . . H . . # .
# . . . . . . . . . . . . . # .
# . . . . # # # . . . . . . # .
# # # # # . . # M # # # # # # .
. . . . . . # # # # # # . . . .
. . . . . . . . . . . . . . . .
```

## 42. Mega Evil → The Black Abbey (Keep 8)

- **Buildings:**
  - **Inside the spiral:** Goblin Hall, **3 Wizard Towers**, 1 Archer Tower, 1 Mortar, 1 Cannon.
  - **Ringed round the outside:** 3 Gold Storages and 3 Elixir Storages; **3 Archer Towers "on the perimeter"**; **about 6 Air Defenses** (the wiki: "each Air Defense on the perimeter"); about 10 Goblin Huts.
- **Walls:** gold, about 120 pieces in a **square spiral maze**.
- **Traps:** not mentioned.
- **Use now:** Wizard Tower → Trebuchet. With about 6 Air Defenses, use huts/duds there or the outside ring gets far too strong.
- **Picture:** https://static.wikia.nocookie.net/clashofclans/images/5/56/Mega_Evil.jpg

```
. . . . . . . . . A . H . . . .
. . . . H . H H . . . . . H . .
. . # # # # # # # # # # # # # .
E . # . . . . . . . . . B . # .
. . # . # # # # # . . . . . # G
D . # . . . . . # M # # # . # D
. E # . # . # W # # # . # . # .
. . # . # . . . . . # . # . # G
. . # . W . . . . . K K # . # .
D . # . # . . . . . K K # . # D
. E # . # . # # # # # . # . # .
. . # . # W . . . A . . # . # G
A . # . # # # # # # # # # . # .
. . # . . . . . . . . . . . # A
. . # # # # # # # # # # # # # .
. . H . H . D H . . D H . H . .
```
