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
```

## Kind -> glb (names from `logic/src/economy.rs`)

| Kind (display name) | footprint | glb |
|---|---|---|
| TownHall (Keep) | 4 | `keep_1` levels 1-3, `keep_2` levels 4-6, `keep_3` levels 7-8 |
| GoldMine (Mint) | 3 | `mint` |
| ElixirCollector (Farm) | 3 | `farm` |
| GoldStorage (Treasury) | 3 | `treasury` |
| ElixirStorage (Granary) | 3 | `granary` |
| BuilderHut (Mason's Lodge) | 2 | `lodge` (a mason's yard: workshop, crane, cut blocks; sheet 12) |
| Barracks | 3 | `barracks` |
| ArmyCamp (Muster Ground) | 4 | `muster` |
| Cannon (Ballista) | 3 | `ballista` |
| ArcherTower (Watchtower) | 3 | `watchtower` (sheet 11) |
| walls | 1 | `wall_straight` (1 tile along x), `wall_corner` (arms to +x and glTF -z), `wall_post` (plain, like the target) |
| scenery | - | `tree_1..3`, `rock_1..3` (sheet 14) |
| decorative houses (no kind) | 1 | `cottage_1` (plaster + timber, gable), `cottage_2` (stone, hip roof, lean-to) |
| decorative houses (no kind) | 2 | `cottage_3` (two storeys, shed), `cottage_4` (straw roof, stone shed, woodpile) |

To swap in: in `lib.rs` `pieces()`, replace the KayKit model with the custom one at scale 1.0,
offset 0, yaw 0 (check the baked name of a file under `art/custom/`, e.g. `custom/keep_1.model`,
and add it to `MODELS`).

## Conventions

- Scale: 1 grid tile = 1 unit (glTF metres). Origin at the footprint centre, on the ground.
  Every model fits inside its footprint (each generator prints `half_extent` in tile units).
- Buildings are back-face culled for the fixed game camera (+x, +z in glTF; 40 deg down): faces
  pointing away from it and downward faces are removed. **Never yaw a building.** Walls, trees,
  rocks and cottages keep every face, so they may be rotated freely.
- Walls (plain and low like the target, no merlons) tile seamlessly: un-bevelled ends, a block
  pattern that wraps at the tile ends, and the +y face is the -y face turned 180 degrees (yaw 0/90/180/270 all join).
- Colour: one flat material per palette entry (`stonehaven.PALETTE`) times vertex colour `COLOR_0`,
  which carries per-block stone tints and a baked ground occlusion (cooler/darker near the ground).
  No textures.
- Files are written with `KHR_mesh_quantization` (int16 positions + node scale, int8 normals,
  uint8 colours), which the exact2 bake accepts; each glb <= 150 KB (cottages <= 40 KB), whole set ~1.13 MB raw.
- Shapes for the Keep tiers, Treasury, Watchtower, Lodge, trees and rocks follow the design sheets in `artifacts/design-sheets/`.
