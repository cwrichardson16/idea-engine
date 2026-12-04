# KayKit: the whole game's look (plan and trial)

**Status: paused 12-04: owner disliked the look.** WIP as left: models built, dev flag
`?art=kaykit`; last test-rust failed only asset_budget (fixed after, not re-run); `test web`, the referee wasm
rebuild and the screenshots were not run; no artifact published.

Owner decision 2026-12-04: Stonehaven's look is **KayKit** by Kay Lousberg (CC0): real 3D
buildings plus matching rigged characters, one artist, one gradient-atlas style. The painted
cards (ART-IN-GAME-PLAN.md) and the C+D style guide are dropped.

The trial is in the real game behind a dev flag: open a **dev build** with `?art=kaykit`
(the page sends `art kaykit`; `kaykit.rs`). A release build ignores it, so players and
gameplay are untouched: SAVE_CONTRACT stays 23, battles never read any of it, and with the
flag off every mesh is main's (`tests/kaykit.rs`).

Licence and credit: `assets/kaykit/LICENSE.md`. Rebuild the models:
`KAYKIT=<unzipped packs> tools/kaykit_build.sh` (pure Python `tools/kaykit_compose.py`).

## Sources (free, CC0, all already downloaded)

| Pack | What we take |
|---|---|
| Medieval Hexagon 1.0 FREE | every building, walls, fences, props, trees, rocks, hills, clouds; 4 team colours (blue, red, green, yellow); one 1024² gradient atlas |
| Adventurers 2.0 FREE | Knight, Barbarian, Mage, Ranger, Rogue (+ hooded); swords, axes, bows, crossbows, shields, staff, wand, spellbook, smoke bomb |
| Skeletons 1.1 FREE | Warrior, Mage, Rogue, Minion (+ their weapons): raid defenders / PvE camps later |
| Character Animations 1.1 FREE | the shared Rig_Medium clip set (idle, walk, run, melee, ranged, hit, death, cheer...) that every KayKit character plays |

The Medieval Builder Pack (legacy) is **not** used: flat vertex colours, a different, older
look. Kenney and Quaternius stay out too (one artist only).

## Rules

**Team colours.** The player's village is **blue**; raid camps and PvP opponents are **red**
(green and yellow kept for clans/events). A building's roof, banner and flags carry the colour;
the level growth never uses colour, so a red Keep 6 reads the same as a blue Keep 6.

**Eras.** Every building grows **wood → stone → castle → fancy**, made by swapping or
combining pack pieces (one piece added per step where possible, never a brand-new look):

| Era | Levels (of a 10-level building) | How |
|---|---|---|
| Wood | 1-2 | timber pieces (`home_A/B`, `tavern`, `stage_*`, wood fence, lumber, crates) |
| Stone | 3-5 | add stone (`tower_base`, `tower_A`, stone fence, `wall_straight`) |
| Castle | 6-8 | fortress pieces (`barracks` keep, `castle`, `tower_B`, banners) |
| Fancy | 9+ / top | extra towers, flags on every tip, a second banner, gold props (crates of gold, `flag_yellow` pennants); with the paid EXTRA, its alternative atlas as a "royal" trim |

**Footprint (Clash-like fill).** A model is scaled uniformly so its widest side is **92% of
its footprint** and centred on it (`kaykit::building`: scale and offset measured from the
built glb). Height is never squashed. A thin dirt yard sits under it, 0.1 tile inside the
footprint. Small props (crates, barrels, flags, racks) fill the corners a round building
leaves. Pack unit: a hex is 2 units across; our tile is 1 unit; so a 3x3 building is scaled
about 1.3-1.6, a 4x4 about 1.6-2.4.

**Facing.** Doors face +z (toward the camera's side); never turned per building, so a
village reads as a grid.

## Every piece

Buildings (✓ = in the trial now). Max level from `economy.rs`.

| Kind (size, top) | Wood | Stone | Castle | Fancy |
|---|---|---|---|---|
| Keep (4x4, 8) ✓ | L1 `tavern` + crates, barrel, lumber, flag | L2 `tower_A` joined to `home_B` | L3-5 `barracks` (four-tower keep) + flag | L6-7 `castle`; L8 castle + two `tower_B` + flags |
| Mint (3x3, 12) ✓ | L1-3 `mine` | L4-6 + `stage_B` hoist, rails, crates | L7-9 + stone `tower_base` gatehouse | L10-12 + gold crates, flags |
| Farm (3x3, 12) ✓ | L1-4 `grain` field + sack, barrow | L5-8 + `windmill` | L9-10 + stone fence ring | L11-12 + second windmill, flags |
| Treasury (3x3, 11) ✓ | L1-2 `market` | L3-5 + `tower_base` vault | L6-8 vault on `wall_straight` ring | L9-11 + gold crates, flags |
| Granary (3x3, 11) | L1-2 `home_A` barn + sacks | L3-5 + `well`, stacked crates | L6-8 `watermill` style hall (`lumbermill` body) | L9-11 + windmill, flags |
| Mason's Lodge (2x2, 1) | `home_A` + `stage_A` lumber | | | |
| Barracks (3x3, 10) ✓ | L1-3 `archeryrange` + rack, target | L4-6 + `tower_A` | L7-8 `barracks` fort | L9-10 + flags, banner |
| Muster Ground (4x4, 6) | L1-2 two `tent` + rack | L3-4 four tents + stone fence | L5 + `tower_base` | L6 + flags |
| Scholar's Hall (3x3, 6) | L1-2 `blacksmith` | L3-4 + `tower_A` | L5 + `tower_B` | L6 + flags |
| Chapel (3x3, 3) | L1 `church` | L2 + stone fence | L3 + `tower_B` | |
| Watchtower (3x3, 10) ✓ | L1-3 `tower_base`, archer on its open top | L4-6 taller (stacked base) | L7-8 + banner, crenels | L9-10 + flags |
| Ballista (3x3, 10) | gap: see below | | | |
| Trebuchet (3x3, 6) | L1-2 `tower_catapult` | L3-4 on stone base | L5 + banners | L6 + flags |
| Mage Tower (3x3, 6) | L1-2 `tower_A` + staff, spellbook | L3-4 `tower_B` | L5 + orb glow (material) | L6 + flags |
| Skyguard (3x3, 6) | `tower_base` + KayKit `crossbow_2handed` (x3 size) aiming up | L3-4 taller | L5-6 + banners | |
| Dragon Roost (3x3, 1) | `tower_base` pair + `wall_straight` perch, banner, nest of `sack`s, egg (shape) | | | |
| Walls (1x1, 8) ✓ | L1-2 `fence_wood` | L3-8 `wall_straight` runs, a little `tower_base` turret at ends/turns (✓ now for all levels); higher levels add `flag_*` | | |
| Traps | Powder Keg `barrel`; Great Keg three barrels; Snare `fence_wood` with rope (shape); Sky Keg `barrel` + `flag` | | | |

Scenery: trees `tree_single_A/B`, `trees_A_small` (✓, swapped one for one, same place, turn
and size); forest edges `trees_A/B_large`; rocks `rock_single_C/D/E` (✓); far edges
`hills_*_trees`, `mountain_*`; `cloud_big/small` drifting. Ground: the plot tinted to the
atlas's grass green; a raid's rubble is `building_destroyed`; a building site is
`building_scaffolding` (replaces the rope fence).

Troops and heroes (all Rig_Medium, one clip set, 5 clips each):

| Game | KayKit | Notes |
|---|---|---|
| Spearman ✓ (raid) | Adventurers 2.0 Knight + sword + shield | `kk_knight`, in raids under the flag |
| Bowman | Ranger + bow | `Ranged_Bow_Shoot` from Character Animations |
| Lancer | Knight (helmet, cape) + `sword_2handed` | 2H clips |
| Cutpurse | Rogue + dagger + sack | runs |
| Sapper | Rogue (hooded) + `smokebomb` scaled as a keg | runs |
| Balloonist | Rogue in the basket (shapes) | |
| Wizard | Mage + staff | ✓ as a villager now |
| Villagers ✓ | Knight, Barbarian, Mage wander round the Keep (idle/walk) | `kaykit::draw_folk` |
| Raid defenders (later) | Skeletons Warrior/Mage/Rogue/Minion | PvE camps |
| **Dragon Knight** (hero) | replaced: Knight 2.0 recoloured crimson/black (free, a texture swap like today's) or **The Black Knight** (Series 5, paid) | the chibi look is dropped |

## Gaps and proposals

| Gap | Free proposal (KayKit pieces, same atlas) | Paid option |
|---|---|---|
| Ballista | Adventurers `crossbow_2handed` scaled x3 on a timber stand (`pallet`, `crate_long`, `weaponrack`) on a stone `tower_base` stub; turns whole as now | Adventurers EXTRA's Engineer **Turret**; Hexagon EXTRA "vehicles" (unverified contents) |
| Skyguard crossbow | the same crossbow, tilted up | as above |
| Dragon (Roost theme) | no KayKit dragon exists in any pack (checked every page 2026-12-04). Roost = perch + nest + glowing egg; the hero is a knight, not a dragon | none from KayKit; the Quaternius CC0 dragon recoloured to the KayKit gradient (below) is the best outside match |
| Dragon Knight | Knight 2.0 with a crimson/black atlas swap | **Series 5** "The Black Knight" |
| Mage Tower glow, Sky Keg balloon, Snare | engine shapes + emissive material in atlas colours | |
| More building variety (eras 3-4) | combinations above | **Hexagon EXTRA**: 150+ extra assets (new buildings, units, horses, vehicles) and 3 alternative atlases (a "royal"/season look for fancy levels) |

**Outside candidates per gap (shortlist from the coordinator, 2026-12-04; nothing
downloaded, plan only: download only with the owner's OK).** Sketchfab models are CC-BY
unless noted, so each one used needs a credit line next to the KayKit credit
(`assets/kaykit/LICENSE.md`). The step for any of them: **recolour to the KayKit gradient**:
rebuild its UVs onto `hexagons_medieval.png` (each face takes the atlas swatch nearest its
old colour: stone grey, wood brown, roof in the team colour), drop its own textures and
materials, scale to the footprint rule, then run it through `tools/kaykit_compose.py` and
`add_outline.py` like the pack pieces, so it shares the one material and the outline.

| Gap | Candidate | Licence / size | Notes |
|---|---|---|---|
| Dragon | Quaternius Ultimate Monsters Pack dragon | CC0 (quaternius.com) | best style match (5/5); the Drive download hit a quota error before, try again |
| Ballista | anton.engdahl "Medieval Ballista Low Poly" | CC-BY, 1.2k tris | or bukkbeek "Fantasy Archer Tower" (2.9k) |
| Traps | allvis "Armadilha" spike plate (Snare); warcool "Free Low Poly Bomb" (Powder Keg) | CC-BY, 2k / 384 tris | |
| Siege (Trebuchet) | baodai "Catapult Animation" | CC-BY, 554 tris, move/fire/idle clips | animated alternative to `tower_catapult` |
| Mage Tower | VitSh "Tower for Tower of the Wizard" | CC-BY, 1.5k tris (4/5) | |
| Skyguard (anti-air) | nunesands "Crossbow Tower" | CC-BY, 1.8k tris | **avoid** "Air difence TH4": a Clash copy |

**Paid suggestion (owner buys, within $40):**

1. **KayKit - Medieval Hexagon Pack, EXTRA**: $9.99 list (itch download list showed $4.99 on
   2026-12-04's sale). Most value: more buildings for the eras, units, vehicles, alternative
   textures. https://kaylousberg.itch.io/kaykit-medieval-hexagon
2. **KayKit - Character Pack: Adventurers, EXTRA**: $7.95 list ($3.97 on sale). Engineer + his
   Turret (Ballista/Skyguard), Druid, larger Barbarian (a Lancer/Brute), 3 alternative textures.
   https://kaylousberg.itch.io/kaykit-adventurers
3. Optional: **KayKit - Character Pack: Mystery Monthly Series 5**: $19.99 list ($13.39 on
   sale). The Black Knight (Dragon Knight), Witch, Frost Golem. https://kaylousberg.itch.io/kaykit-series-5

1 + 2 = **$17.94** list (about $9 on sale); with 3 = **$37.93** list (about $22 on sale). Prices
are as the pages showed on 2026-12-04; confirm on the purchase page.

## Phone performance budget

- **Textures:** one 1024² atlas for every building and scenery piece (16 KB PNG; the bake
  makes BC/ASTC), one 1024² per character (13-15 KB). The pack says the atlas can be cut to
  128²; 256² is plenty on a phone.
- **Triangles:** buildings 1-6k each (castle 5.7k, barracks keep 4k, tavern 3k, mine 1.1k),
  trees 50-430, rocks 20-70, wall run 500. A grown village (about 45 buildings, 100 walls)
  is roughly 150-200k triangles: inside a phone budget of 300k. The biggest cost is the wall
  turret (`tower_base`, 1.5k): the plan uses a 400-triangle `wall_corner_B` post on phones.
- **Draw calls:** each composite is merged into one model with **one material**
  (`kaykit_compose.py` points every piece at the atlas material), so a building is one draw
  plus its outline. Target under 250 draws in a grown village.
- **Download:** the trial glbs are plain floats with outline normals (60-460 KB each,
  8 MB total, 29 building/scenery files and 3 characters). Before shipping: quantize positions
  (KHR_mesh_quantization, as the Blender set does) and drop the red copies in favour of a
  colour swap if the atlas allows, targeting under 2 MB gzip for the whole set.
  Characters: 650-690 KB each with 5 clips; the ASSETS budget test (2 MB gzip) still passes.
- **Animation:** villagers and troops share Rig_Medium (23 bones); 3 villagers + up to ~40
  troops in a raid.

## Trial status (claude/kaykit)

- Converted under `?art=kaykit`: Keep L1 (timber hall), L2 (stone tower + house), L3 (keep
  fortress), L6+ castle; Farm; Mint; Treasury; Barracks; Watchtower (archer on top); walls;
  trees and rocks; raid camps in red.
- Three KayKit villagers (Knight, Barbarian, Mage) idle and walk round the Keep; the
  Spearman is the KayKit Knight in raids.
- Kept as fallbacks: every other kind keeps its painted card or 3D model.
- Next: the rest of the table above, the ground tint, the building site, then remove the
  painted cards and the Blender set.
