# Milestone 1 — 2D isometric foundation

Gate 1 passed. The pure rules compile without the Exact engine, the 18 game tests pass unchanged, and the raid-check fixtures match byte for byte. The PixiJS shell loads those same rules as wasm.

Nothing under `village/` was modified. This tree does not talk to Supabase, sign in, or upload a save. The pull request is not merged.

## (a) What `exact_game::*` gave the pure modules

The integer rules (`economy`, `battle`, `bots`, `basegen`, `camps`, `heroes`, `layout`, `referee`, `roost`, `screens`, `paint_cards`, `paint_masks`, plus `paint.rs` for the card mesh) imported the engine with `use exact_game::*`. They only used five things. Combat maths never calls the engine: `battle.rs` uses its own integer `sin_milli`.

| Engine item | What it did | Replacement |
|---|---|---|
| `#[derive(Data)]` and `#[data(skip)]` | Deterministic bytes for `bin::to_vec`. `Battle.paths` is skipped: the path cache is a speed-up, not state. | `village-2d/sim/exact_game` derive. Little-endian fields in declaration order. |
| `exact_game::bin::to_vec` | `path_cache` and `drop_strip` compare two battles. | Same path, on the shim. Tests still say `use exact_game::bin`. |
| `#[derive(Resource)]` | Marker so the engine can store `Town`. No rule reads it. | Empty derive. |
| `math::{sin, cos, atan2}` | Drawing. `roost` facing uses `atan2`. Mason bob in `lib.rs` uses `sin` (not linked). | `f32::sin` / `cos` / `atan2`. |
| `asset::{Model, MeshData, MaterialData, Node, AlphaMode}` | `paint::model` builds the hinged-card mesh. Not a rule. | Plain structs, so that function still typechecks. The viewer does not call it. |

`World`, `Entity`, cameras, audio, assets-as-files, and `Game::tick` are not replaced. Those stay in the 3D host.

The copied modules say `use crate::host::*`, which re-exports the shim. The shim crate is still named `exact_game` so the two tests that serialize battles keep their original import.

## (b) Rules that still live in `lib.rs::command` and `edit.rs`

They are string routers and HUD state, not a second copy of the numbers.

`village/logic/src/lib.rs::command` parses HUD words (`buy`, `place`, `move`, `upgrade`, `train`, `tap`, `collect`, `getpay`, …). Each one calls a `Town` method (`can_buy`, `place`, `move_to`, `move_row_turned`, `upgrade`, `train`, …) and then writes engine resources: toasts, the selection, the ghost, the camera, the tutorial lock. During a raid it hands `tap` to `fight::deploy_at`, which calls `Battle::deploy`.

`edit.rs::command` accepts only `edit` and `layout`. It refuses them during a raid or before the save has loaded, then calls `layout::Plan` (`fits`, undo, store, wall row, presets). The tray and slot cards are HUD rows for the page.

The 2D shell does not link either function. Drag-to-place calls `Town::can_place` / `Town::place`. Drag-to-move calls `Town::can_move` / `Town::move_to`. A raid drop is `Battle::deploy` inside the same step loop as `referee::replay`.

`fight.rs` in this tree keeps only the pure looks the tests read (`troop_look`, `walk_rate`, `body_fade`, `dev_drop_tile`). `look.rs` keeps the roof/gold tables `paint` checks against the glTF files. `pvp.rs` keeps `snapshot`, the defender JSON. The world halves of those files stay in `village/logic`.

## (c) Commands

From the repo root. Rust is pinned to 1.99.1 by `village-2d/sim/rust-toolchain.toml` (same channel as `village/referee`). The dev profile sets `opt-level = 1` so a debug `cargo test` is the same integers without a multi-minute path-cache run. Release is what was measured.

```sh
# Gate 1 — 18 unchanged tests, plus raid-check / save fixture checks
cd village-2d/sim
cargo test --release

# One raid, same JSON the edge function prints
cargo run --release -p village-logic --example verdict -- ../supabase/functions/raid-check/fixtures/raid.json

# 40 footmen: Battle::step + a JSON frame
cargo run --release -p village-logic --example bench

# Wasm (no imports). Copies village_sim.wasm to village-2d/web/public/sim.wasm
cd ..
./build-wasm.sh

# Viewer
cd web
npm install
npm run dev          # http://127.0.0.1:5173
npm run build && npm run preview
```

`cargo test --release` also runs `referee_fixtures`: `raid.json`, `raid-balloon`, `raid-strip`, and `raid-wallring` match the `.expect.json` files byte for byte (including `loot` and `sprung`). `grown-village.txt` is the showcase byte check. `keep8-busy.txt` and `keep8-army.txt` decode, pass `valid()`, and round-trip through `encode`.

Paths in the 18 tests are unchanged (`CARGO_MANIFEST_DIR/../../…`). `village-2d/art`, `assets`, `supabase`, `tools`, and `app.contract` are symlinks into `village/`, so those tests still read the real fixtures and menu art.

## Measurements

| | |
|---|---|
| Wasm | **330,157 bytes** (133,115 gzip), **no imports**. `village/referee` is about 170 KB because it only replays a raid. This binary also links place/move and save decode. `paint_cards` is not in the binary. |
| Cold load | Full `web/dist` **1,053,736 bytes** raw, **351,411 gzip**, including the lazy WebGPU chunk. WebGL path (index, WebGL renderer, render target, browser chunk, css, wasm, grown-village fixture, html) is about **930 KB raw / 315 KB gzip**. Both are under the 2.5 MB budget (live web build is 6.4 MB). |
| Wasm build | **9.9 s** `cargo build --release --target wasm32-unknown-unknown -p village-2d-wasm` on this machine, after the native release build. |
| Tick | **32 µs** per `Battle::step` plus a JSON frame, 40 footmen, 30 steps, native release. Limit for a 30 Hz tick is 33 ms. This is about a thousand times under that. `fits_33ms` is true. |
| Path cache | 168 raids, 226,446 steps, cached and uncached byte-equal, **41 s** in release. |

Headless Chrome (WebGL 2, SwiftShader) at 844×390:

- `shots/grown-village.png` — grown village. Center tap selects the Keep (`data-selected=1`). A wall dragged off the diamond is refused (`Off the edge`). A wall on a free tile places (`Placed #201`).
- `shots/keep8-busy.png` — Keep 8 fixture. Gold shows 6,000,000 because `Town::decode` clamps to the cap.
- `shots/mid-raid.png` — `raid.json` at step 520 (34%, troops, a hit bar, rubble). The wasm replay of that file matches `raid.expect.json` (`data-verdict=pass`). Finish steps the same drops to **100% and 3 stars**, the referee's verdict.

## Layout

```
village-2d/sim/exact_game/     shim (Data, bin, math, asset stubs)
village-2d/sim/logic/          village_logic — copied rules + tests
village-2d/sim/wasm/           alloc / call / out_len / dealloc
village-2d/web/                PixiJS 8 + React + Tailwind
```

The viewer is a parchment HUD over an isometric board. Sprites are bottom-anchored on the footprint's front corner and sorted by `x + z`. Pan is a drag on empty ground, wheel and pinch zoom.

## Milestone 2 — real art, village HUD, Anki WebEngine

Placeholder boxes are gone. `web/tools/pack-atlas.py` packs the painted buildings (`village/art/textures/paint_*.png`), the isometric icons for kinds that have no painting (walls, Ballista, Watchtower, Skyguard, traps, Roost), and the troop/hero portraits into `web/public/atlas.webp` (146 frames, 554,126 bytes). Trees are two painted sprites in that atlas. Grass is a warm checker, a river runs along the +x side, and each building has a grounded shadow. Pixi is created with `preference: ['webgl', 'canvas']`, so WebGL2 is tried first, then WebGL1, then canvas. WebGPU is not requested.

The HUD (React + Tailwind) sits in a top bar and a bottom dock so controls do not overlap at 844×390 or 1440×812:

- Top: Gold, Grain, Gems, Keep level, builders.
- Build: every kind, live cost and count/limit from `catalog`. Tap enters placement; the footprint diamond is green or red from `can_place`. Confirm, Cancel, tap, or drag all call `Town::place`.
- Tap a building: level and stats, Move (`can_move` / `move_to`), Upgrade (`upgrade`, cost and timer), Collect (`collect`) when it produces.
- Army: housing, queue, and `train`.
- Attack drops the trained army on legal tiles (`deploy`). Sample raid replays `raid.json`. End raid shows percent, stars, and loot. The sample raid's finish is still **100% and 3 stars**, matching `raid.expect.json`.

New wasm ops (`catalog`, `inspect`, `upgrade`, `collect`, `army`, `train`, `raid_town`, `deploy`, `end_raid`) only call the existing `Town` and `Battle` methods. `cargo test --release` still passes, including the 18 game tests and the four raid-check byte matches (exit 0).

### Anki Qt WebEngine (for Milestone 4)

`village/anki-addon/stonehaven/addon.py` `open_village`: if config `village_in_anki` is not exactly true, or Qt is older than 6.3, it opens `core.GAME_URL` in the system browser. Otherwise `VillageWindow` loads that same URL in a non-modal `QWebEngineView` (about 1000×700), with its own `QWebEngineProfile` (`stonehaven-game-<profile>`, persistent cookies and storage under the add-on's `user_files`). The page's console is recorded via `javaScriptConsoleMessage`. The comment on `open_village` says no Anki WebEngine exposes WebGPU, so the current 3D game only shows "needs WebGPU" inside Anki.

This viewer does not need WebGPU. Milestone 4 can point `GAME_URL` at a static host of `village-2d/web/dist` (http or https; Qt will not treat a random `file://` folder as a safe origin for wasm). The add-on's `setWebExports` only publishes `web/.*\.(png|ttf)` from the add-on package, so the game itself stays a URL, not files inside the add-on. No bridge calls exist yet; the page is just the URL.

### Measurements (this milestone)

| | |
|---|---|
| Wasm | **375,424 bytes**. Still no imports. Larger than Milestone 1 because catalog, inspect, upgrade, train, and deploy are linked. |
| Cold load | `web/dist` **1,729,120 bytes raw**, **945,306 gzip**, including the atlas and the lazy WebGPU chunk. Under 2.5 MB raw. |
| Atlas | 554,126 bytes, 146 frames. |
| Wasm rebuild | **9.0 s** release wasm32, incremental. |
| Tests | `cargo test --release` exit 0. `tsc --noEmit` clean. `npm run build` clean. |

Screenshots: `shots/m2-grown-village-844.png`, `m2-keep8-busy-844.png`, `m2-shop-place-844.png`, `m2-mid-raid-844.png`, `m2-desktop-1440.png`.

### Still for Milestone 3

The village clock does not advance on its own, so builders do not finish and mines only collect what the save's clock already earned. Still unwired: spells and the Chapel, research, hero Lore, wall chains, the layout editor (`layout::Plan` is in the sim, the HUD is not), and a local save. Anki embedding is Milestone 4, not 3.
