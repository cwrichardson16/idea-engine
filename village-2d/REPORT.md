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

## Milestone 3 — visual fixes and the offline loop

Part A. The Roost's mint plate and the pale lawn pads under painted buildings are flood-filled to transparent in `pack-atlas.py` before the atlas is trimmed. The Roost's dark stone dais stays. Farm and granary roofs stay: a roof is a stronger green than its blue, and the key only removes pale lawn. The board is full-bleed grass (`0xc5d492`) with a shore, a river, and tree rings out to the viewport edge. The parchment bars are gone. The HUD floats: Keep badge and village name top-left, Gold/Grain/Gems/Builders top-right, Attack and Campaign bottom-left, Build/Army/Research/Layout bottom-right. The canvas is the whole 844×390 and 1440×812 frame.

Part B. The page ticks the village every 250 ms (`tick` → `Town::settle`) unless a raid is playing. Builders finish, mines and farms fill, and a producer with loot shows a `+N` bubble (`+100k` when the amount is large). Tap collects. The town encode is written to `localStorage` key `stonehaven-2d` (skipped when `?shot=` is set, so screenshots stay on the fixture). A dev menu (`···`) switches fixtures, runs the sample raid, resets the village, and mutes sound. Mute is `stonehaven-2d-mute`.

The campaign drawer lists all 42 camps by region (name, loot) from `campaign`. Launching one builds `Battle::level` with the trained army, spells, and heroes. Finish calls `Town::record_raid` and writes stars. The lab lists `screens::research_rows` and starts research. The army drawer brews Thunderbolt and levels the Dragon Knight (`level_hero`, Lore cost and cap). In a raid, Bolt drops `cast` thunderbolt and the hero drops with `deploy_hero`. Holding place on a wall follows `next_wall_spot` (`nextX` / `nextZ`). Layout mode is `layout::Plan`: drag calls `layout_put`, Keep applies, Cancel restores the backup town.

A five-step tutorial opens once (`stonehaven-2d-tut`) and can be skipped. `sfx.ts` plays short Web Audio tones for tap, collect, place, upgrade, sword, arrow, and cannon. There is a mute toggle. No audio files.

`village/` is still untouched. Nothing here calls Supabase. Anki embedding is still Milestone 4 (the note in Milestone 2 is unchanged).

### Measurements (this milestone)

| | |
|---|---|
| Wasm | **496,243 bytes**, no imports. Larger because tick, campaign, lab, spells, hero Lore, and the layout editor are linked. |
| Cold load | `web/dist` **1,967,329 bytes raw**, **1,083,392 gzip**. Under 2.5 MB raw. |
| Atlas | **645,518 bytes**, 2048×1455, 146 frames, after the wider lawn key. |
| Tests | `cargo test --release` exit 0. All 18 game tests pass (`army_screen`, `art`, `balance`, `bases`, `battle`, `battle6`, `bots`, `campaign`, `drop_strip`, `footman_run`, `mask`, `paint`, `path_cache`, `pvp_tables`, `readable`, `save_rules`, `showcase`, `training`). `referee_fixtures` matches `raid.json`, `raid-balloon`, `raid-strip`, and `raid-wallring` to their `.expect.json` files. `tsc --noEmit` clean. `npm run build` clean. |

Screenshots (headless Chrome, WebGL2, SwiftShader), inspected after the last rebuild:

- `shots/m3-grown-village-844.png` — full-bleed lawn, river, forest. Floating HUD. Roost is the dark stone dais, not a mint box. Keep 7, builders 5/5.
- `shots/m3-keep8-busy-844.png` — Keep 8, gold and grain at the 6,000,000 cap, builders busy, collect bubbles.
- `shots/m3-campaign-map-844.png` — opaque campaign list. Millbrook Vale through Fenreach, no HUD showing through.
- `shots/m3-mid-raid-844.png` — `raid.json` at 34% and 0 stars, troops, hit points, a projectile. Badge says Raid. Verdict chip is `match`. Finish is still 100% and 3 stars.
- `shots/m3-desktop-1440.png` — same village at 1440×812. Layout is fully inside the frame.

Query shots (`?shot=grown|keep8|campaign|mid`) skip the saved town and the tutorial so these files stay on the fixture.

## Milestone 3.5 — the three review fixes

The campaign screen is a scrolling map, not a list. Nodes sit on a winding path over the same grass and river colours, one region at a time (Millbrook Vale, Greystone Moor, Fenreach, Ashford Hills, Wychwood Deep, Blackmere, Crowncrag). Each node shows drawn star icons. A camp is locked until the one before it has a star, and the node then shows a lock. Tapping a node opens a card with Gold, Grain, and Attack. The old `· ·` reward text is gone. `?shot=campaign` loads the grown village with the first five camps already starred so the screenshot shows both states. A normal village still starts with only Bandit Camp open.

Destroyed buildings no longer keep their sprite or the dark contact shadow. They draw a brown scorch, a few stones, and a timber line, and the lawn shows through. `?shot=mid` loads the Keep 8 fixture and runs `showcase_raid`: a fixed army dropped on the strip, stepped until at least six scoring buildings are down and troops are still fighting. The sample `raid.json` replay is unchanged and still matches the referee.

The raid controls are one pill: percent, three star icons, Gold, Grain, Play, Finish. They do not wrap.

Screenshots: `shots/m35-campaign-map-844.png`, `shots/m35-mid-raid-844.png`.

## Milestone 4 — sync, Anki, parity, speed

### Cloud and matchmaking

`web/src/cloud.ts` speaks the shapes of `put_save`, `get_state`, `find_match`, `begin_raid`, and `finish_raid`. `MemoryCloud` enforces the version check (base 0 inserts version 1, a stale base returns the server text, a match bumps the version and marks those events applied). `MemoryMatchmaker` uses the same filters as `find_match` (shield, last-seen window, 600 trophies, skip list, no raid already fighting) and the SQL for `pvp_offer` and `pvp_star_gain`. The nearest opponent is chosen so the fixture is stable. `CLOUD_SYNC` is `false`. `remoteCloud()` throws. The page sets `data-cloud="off"`. No URL is fetched.

`node --experimental-strip-types src/cloud.test.ts`: 5 passed, 0 failed.

### Anki

`village-2d/anki/open_village.py` is the window choice from `open_village`, aimed at an http host of this build. `GAME_URL` is `http://127.0.0.1:4173/`. `village_in_anki` must be exactly true and Qt must be 6.3 or newer, or the result is `browser`. `village-2d/serve-dist.sh` serves `web/dist` on that port. `python3 -m unittest test_open.py`: 3 passed.

`village/anki-addon` was not edited. Qt is not installed on this machine, so a `QWebEngineView` was not opened. The harness is headless Chrome with `--disable-webgpu`, WebGL forced through SwiftShader. The page reported WebGL2, renderer `WebKit WebGL`, and `data-cloud="off"`. The badge on `shots/m4-anki-harness.png` reads WebGL.

### Test parity and the sim hash

`cargo test --release` exit 0, including `sim_guard`. The 19 test files shared with `village/logic/tests` are byte-identical. 36 other village tests construct `Sim<Village>` or call `sim_with_art!`; they are counted and not copied, because they need the Exact world. A new pure test in `village/logic/tests` that is neither identical here nor engine-bound fails `sim_guard`.

`sim/SIM_GUARD.txt` pins the rule sources (`logic/src`, `exact_game/src`, `exact_game_derive/src`, `wasm/src`) at `c1d6458636ec35a7d1bc783bee0cf735d1741f6e99bdb78e81fd9171d0ffe435` and the wasm at sha256 `12583a9d03f3539fda379bc58e05f8d28122b4b538c1c4d82402b267295ddc38`, **501,023 bytes**. `./check-sim.sh` checks both.

`tsc --noEmit` and `npm run build` are clean.

### Performance

Headless Chrome, SwiftShader, WebGL2. Cold load is the built tree, not the localhost transfer size.

| | |
|---|---|
| Wasm | **501,023 bytes** |
| `web/dist` | **1,980,294 bytes raw**, **1,086,768 gzip** (under 2.5 MB raw) |
| Ready, 844×390 mobile | **1,230 ms** to `data-ready`, wasm resource **10 ms** |
| Ready, 1440×812 | **920 ms** to `data-ready` |
| Frame interval, 844×390, mobile, device pixel ratio 2 | p50 **50 ms**, p95 **100 ms** |
| Frame interval, 1440×812 | p50 **100 ms**, p95 **183 ms** |

The frame samples land on 50 ms and 100 ms steps. That is this headless scheduler under SwiftShader, so it is an upper bound for this VM, not a phone GPU. The native battle step measured in Milestone 1 is still 32 µs, under the 33 ms tick.

`shots/m4-desktop-1440.png` is the grown village at 1440×812. Layout is inside the frame.

## Adversarial review

What holds up. The grown, Keep 8, and desktop views still have a transparent Roost plate, full-bleed lawn, river, and trees, and a corner HUD. The campaign map shows regions, a path, filled and empty stars, a lock on a later camp, and an Attack card with Gold and Grain. The mid-raid is the Keep 8 village, not the empty sample base: walls, troops on the east side, 12% destruction, one pill bar, star icons. The WebGL harness renders that village with WebGPU disabled. Cloud tests never leave the process.

What is still weak. At 844 the whole Keep 8 base is in frame, so a rubble pile is a few pixels and easy to miss among the buildings. The campaign card covers the path; the path does not stop at the card. `?shot=campaign` writes stars into the loaded text so the screenshot has something to show; it does not change a player's save. The live Supabase client does not exist, on purpose, and the real add-on still points `GAME_URL` at the 3D host until someone edits `village/`, which this branch does not. The 36 engine tests are not running here. Frame time on this VM is the headless clock, so it does not prove 60 fps on a phone. Qt WebEngine itself was not launched.
