# Painted art into the game (owner approved all art 2026-12-03 ~19:00)
Plan agent findings (read-only, file:line evidence in session):
- Exact supports camera-facing sprites (engine/src/sprite.rs) w/ alpha mask/blend + color tint. Put painted PNGs in art/textures/ for linear filtering + mips (plain art/*.png = nearest → shimmer).
- Camera fixed (45° yaw, 40° pitch, 30° lens; pan+zoom only) → iso sprites can replace 3D buildings. Picking is a ground ray (tile_at) so unaffected; ghost tint/battle mute map to Sprite.color; HP bars separate; rubble stays. Gaps: defences aim via turrets (fight.rs:106); walls join neighbours (lib.rs:2616); anchor quad at footprint front corner.
- Bg removal: magick installed (no rembg/PIL). Flood fill from corners ~8% fuzz + 1-2px feather; keep tile top face as pad, cut side/shadow via diamond mask; trim; 384px max big buildings, 192px walls/traps; work from round2 PNGs.
- Troops stay 3D in battle (animated); painted art = portraits only.
- Phase A: portraits (troop cards, hero Look 1-6, Build store, upgrade panels, Research) → assets/portraits + assets/icons/b-<kind>-<lvl>.png; pic (lib.rs:392) takes level; key map archer→bowman, fighter→spearman. ~4 MB. Low risk.
- Phase B: buildings as sprites in spawn_building (lib.rs:2479); ~140 images ~23 MB if all streamed → check lazy texture fetch first; byte-budget test.
- Phase C: walls (posts cut out / flip), small 3D aiming heads on defences, real Dragon Knight model.
- Visual only: saves/server unaffected, but any logic/src edit changes referee SOURCE_HASH → rebuild wasm + raid-check (redeploy optional).
