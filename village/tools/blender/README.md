# Stonehaven custom art (Blender generators)

Headless generators for the building set in the look of `village/reference/chosen-look.png`.
Output: `village/art/custom/<name>.glb`; previews in `village/artifacts/blender/`.

```
blender -b -P tools/blender/keep.py          # keep_1, keep_2, keep_3   (--tier=N, --no-render)
blender -b -P tools/blender/farm.py
blender -b -P tools/blender/mint.py
blender -b -P tools/blender/buildings.py     # treasury granary barracks muster ballista watchtower lodge (--only=a,b)
blender -b -P tools/blender/props.py         # walls, trees, rocks (--only=a,b)
blender -b -P tools/blender/cottages.py      # cottage_1..4, decorative houses (--only=a,b)
blender -b -P tools/blender/combined.py      # combined.png (village) + lineup.png (every asset)
blender -b -P tools/blender/compare.py       # compare.png: target board | combined.png
SH_GAMELIGHT=1 blender -b -P tools/blender/combined.py -- --village-only   # combined-gamelight.png: the game's current sun
```

## Kind -> glb (names from `logic/src/economy.rs`)

| Kind (display name) | footprint | glb |
|---|---|---|
| TownHall (Keep) | 4 | `keep_1` levels 1-3, `keep_2` levels 4-6, `keep_3` levels 7-8: one squat sand-stone castle (square crenellated corner towers, terracotta trim, arched gates, central tower under a pointed tiled roof), wider and a storey taller per tier |
| GoldMine (Mint) | 3 | `mint` (gold, silver and teal coin stacks on packed earth in a low cream pen; no water) |
| ElixirCollector (Farm) | 3 | `farm` (two plots, chunky board frames, tall bright wheat) |
| GoldStorage (Treasury) | 3 | `treasury` (stone vault storey + timber-framed upper, gold chests and coins at the door) |
| ElixirStorage (Granary) | 3 | `granary` (plank barn, golden thatch, open hay loft, sacks and bales) |
| BuilderHut (Mason's Lodge) | 2 | `lodge` (a mason's yard: workshop, crane, cut blocks; sheet 12) |
| Barracks | 3 | `barracks` (long timber-framed hall, shields, banner, weapon rack) |
| ArmyCamp (Muster Ground) | 4 | `muster` |
| Cannon (Ballista) | 3 | `ballista` |
| ArcherTower (Watchtower) | 3 | `watchtower` (wide stone base, chunky timber scaffold, plank deck, tiled roof) |
| walls | 1 | `wall_straight` (1 tile along x), `wall_corner` (arms to +x and glTF -z), `wall_post` (square pillar, like the target); walls are thick sand-cream, 3 block courses |
| scenery | - | `tree_1..3`, `rock_1..3` (sheet 14) |
| decorative houses (no kind) | 1 | `cottage_1` (plaster + timber, gable), `cottage_2` (stone, hip roof, lean-to) |
| decorative houses (no kind) | 2 | `cottage_3` (two storeys, shed), `cottage_4` (straw roof, stone shed, woodpile) |

Art pack (sheets 15-22): `pack.py` builds `skyguard` + `skyguard_turret` (turret pivots at the
deck, `cull_back=False`), `mage_tower`, `chapel`; `troops.py` builds every troop (spearman, bowman,
lancer, cutpurse, sapper, balloonist, wizard) as rigid parts on joint empties, with node-TRS clips
Idle, Walk, Attack, Death written into the glb (no skin; `--only=a,b`, `--no-render`).

```
blender -b -P tools/blender/pack.py -- [--only=chapel]
blender -b -P tools/blender/troops.py -- [--only=wizard] [--no-render]
python3 -I tools/art_table.py   # regenerates logic/src/art_table.rs (material names + top point per model)
```

Re-run `art_table.py` after any building or wall export: level looks (`logic/src/levels.rs`) recolour
materials by name, and `logic/tests/levels.rs` checks the table matches the files. All art is our own
(no third-party packs; `logic/tests/assets.rs` `no_third_party_models_ship`).

## Conventions

- Scale: 1 grid tile = 1 unit (glTF metres). Origin at the footprint centre, on the ground.
  Every model fits inside its footprint (each generator prints `half_extent` in tile units).
- Buildings are back-face culled for the fixed game camera (+x, +z in glTF; 40 deg down): faces
  pointing away from it and downward faces are removed. **Never yaw a building.** Walls, trees,
  rocks and cottages keep every face, so they may be rotated freely.
- Walls (plain and low like the target, no merlons) tile seamlessly: un-bevelled ends, a block
  pattern that wraps at the tile ends, and the +y face is the -y face turned 180 degrees (yaw 0/90/180/270 all join).
- Palette (`stonehaven.PALETTE`): warm sand-cream stone (#ead9bb / #d8c3a0, light grey block shading), orange
  terracotta roofs in stepped tile courses, warm orange-brown wood. No earth pads under buildings.
- No z-fighting: `finish()` runs `separate_coplanar()`, which finds faces that share a plane and overlap
  (a trim flush with a core box, a frame or banner flush with a wall) and moves the smaller piece's mesh
  island 0.01 tile out along that face (a piece flush on two opposite sides grows instead); it also drops
  zero-area faces. `STAT ... coplanar_left=` must print 0 (a `WARN` line names any leftovers).
- Export is atomic: each glb is written under `artifacts/blender/.tmp/` and renamed into `art/custom/`.
- Colour: one flat material per palette entry (`stonehaven.PALETTE`) times vertex colour `COLOR_0`,
  which carries per-block stone tints and a baked ground occlusion (cooler/darker near the ground).
  No textures.
- Files are written with `KHR_mesh_quantization` (int16 positions + node scale, int8 normals,
  uint8 colours), which the exact2 bake accepts; each glb <= 150 KB (cottages <= 40 KB), whole set ~1.13 MB raw.
- Shapes for the Keep tiers, Treasury, Watchtower, Lodge, trees and rocks follow the design sheets in `artifacts/design-sheets/`.
