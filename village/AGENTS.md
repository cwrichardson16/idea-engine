<!-- exact:begin (exact new writes this block; bun exact.mjs update rewrites it) -->
# village: an Exact game

Run `bun exact.mjs --help` first to create `.exact/checkout`; set `EXACT=<checkout>` if needed.

The world is Rust: `logic/src/lib.rs` implements `Game` (its `Options` are the
canvas's arguments, `setup` and `tick` its gameplay). Menus, the HUD and accessible
controls are `app.contract` (Contract). `app.json` is optional and holds only keys
you author (a title, `game.audio`, `game.assets`, a data crate). The bake generates
the hosts under `.shells/` (ignored; never edit it), and so does `bun exact.mjs test-rust`:
run that once before `cargo` in `render/` or a render example, whose workspace it is. The game uses the exact2 checkout
at `.exact/checkout` by path (`EXACT` overrides it).

Look things up in this order before reading engine source:

- `bun exact.mjs game vocab <name>`: a component's fields and evaluated defaults, a `World` verb or a method, with its recipe (no name lists them all).
- .exact/checkout/game/recipes/README.md: runnable recipes by task: first the gameplay kit every game needs (steering, schools, pickups, spawners, a shop), which the starter's critter, coins and shop use; then cameras, emitters, sounds, saves, art export.
- .exact/checkout/game/names.md: names from three.js, Unity and Godot, and what they are here.
- .exact/checkout/game/README.md, by section: "The programming model", "Proof pins", "The agent's interface", "Determinism — the contract", "Assets, animation and placed UI".
- .exact/checkout/game/engine/README.md: the engine's reference (borrowing, registration, saves and assets).
- .exact/checkout/docs/contract-for-agents.md: Contract, for the menus and HUD; .exact/checkout/docs/contract-grammar.md for exact forms and events (keys at a game's canvas too).
- .exact/checkout/docs/game-pitfalls.md: verified footguns in games, symptom → cause → fix (search it; .exact/checkout/docs/agent-pitfalls.md holds Contract's).

Commands, from this directory (`exact.mjs` runs from any other too, and finds a file
you name where you are, else here):

| | |
|---|---|
| `bun exact.mjs <verb> --help`, `bun exact.mjs help` | a verb's flags, whether it stays in the foreground, and an example (`--help all`: every flag, its ports); the verbs |
| `bun exact.mjs test-rust` | the hostless Rust tests (`logic/tests`) and the determinism lints |
| `bun exact.mjs contract build app.contract --json` | compile; `[]` or every diagnostic with its range |
| `bun exact.mjs web` | the web dev loop, at the URL it prints (a game builds the wasm target) |
| `bun exact.mjs test web` | build the web game if needed, then run its `*.test.contract` (also `macos`, `ios`) |
| `bun exact.mjs agent web "tap play" "type world key ArrowRight for 800" "screenshot out.png"` | drive the game as a person would |
| `bun exact.mjs mac --run`, `bun exact.mjs ios --run` | build and launch natively |
| `bun exact.mjs linux`, then `test linux` or `agent linux …` | build the Linux host and drive it headless (any machine, no display); `bun exact.mjs android` builds the same host for Android (LLP 1107) |
| `bun exact.mjs windows --run` | build and launch the standalone Windows game; omit `--run` to package only |
| `bun exact.mjs prove`, then `bun proof.mjs web` | `prove` takes the first development baseline (seven legs); `prove --release` before you ship it. Existing pins are checked; `--repin` publishes intentional changes or release coverage. A warm continuous web leg is reused; Save and FreshGame compile their own wasm because the mode is compile-time. Hot-swap wasm is not reused |
| `bun exact.mjs update` | after exact2 moves; it rewrites `exact.mjs` and this block, and says when `Cargo.lock` needs `lock` |
| `bun exact.mjs lock` | when a build says exact2 moved since the game's `Cargo.lock` was captured, or after adding a dependency: fetches (the network), resolves again and prints what changed; builds never change the lock |
| `bun exact.mjs shells` | write `.shells/`, the generated workspace a crate here names, without a build (`cargo run --example` in `render/` needs it) |
| app.json `"commands": {"replay": ["bun", "tools/replay.mjs"]}` | the game's own verbs: `bun exact.mjs replay web` runs `bun tools/replay.mjs web` here |

The loop: `test-rust` while tuning gameplay (it makes a new `logic/tests/*.rs` a target),
`contract build --json` until it prints `[]`, `test web`, look at it with
`agent web … screenshot`, then the native hosts. A hostless test of a world with models
builds it with `exact_game::sim_with_art!(Options::default())`, which bakes `art/` in memory.
`proof.mjs` checks engine facts, then one block headed `// starter: replace these with
your game's checks`: replace that block. A proof script under `tools/` proves this game
too. Run `prove` once, last, when the game plays and `proof.mjs` describes it; it is the
release baseline, and the loop above never waits on it.
`bun .exact/checkout/scripts/exact.mjs setup --check` names anything this machine is missing.

Generated, so don't edit: `exact.mjs` and this block.

## Feedback (required)

When a doc was wrong or missing, a workaround was needed, something took several tries or a
command confused you, record it: `bun exact.mjs feedback note "<what happened>"`. It attaches
exact2's commit and the last exit code, never output or code. `bun exact.mjs feedback status` says
whether notes are sent and whether to keep a diary; under `never`, skip all of this.
<!-- exact:end -->

## Production Supabase: release builds only

Only a production-trust build talks to production Supabase (`data/src/lib.rs` picks the URL at compile time). `test web`, `agent web`, `web` and local native builds talk to `https://stonehaven.invalid` (never resolves); page tests mock it with `answer fetch "https://stonehaven.invalid/…"`. A local stack: build with `STONEHAVEN_SUPA_URL`/`STONEHAVEN_SUPA_KEY`. Release (deploy) build: `tools/release-build.sh` (into `target/release-dist`, never `target/web-dist`, then the deploy gate). Gates: `tools/check-build-url.sh --dev target/web-dist` (no prod), `tools/check-build-url.sh <release dist>` (prod, no local URL), `tools/check-release-dev.sh` (production-trust logic ignores dev mode; `release-build.sh` runs both).

## SAVE_CONTRACT (save safety, ROADMAP step 1)

Any change to a number that `valid()` or `decode` reads (caps, holds, housing, max_count, size, max_level, troop or camp count) must bump SAVE_CONTRACT, add a migration from the old version, and add the old format's frozen string to `old_saves_decode` before it ships. This applies during the test week too.

- `SAVE_CONTRACT` lives in `logic/src/economy.rs`; `Town::encode` writes it as the last `#` section, `Town::migrate` holds one step per bump, and the frozen strings are `FROZEN` in `logic/tests/save.rs` (never edit one; add the next).
- `decode` clamps rule-limited numbers (gold over cap, banked over holds, levels over max, troop/camp list lengths, army over housing) instead of refusing; only text that isn't a village returns None.
- A kept save that can't be read is never saved or uploaded over (`Ui::load_failed`, `Cloud::unreadable`); test `failed_load_never_uploads`.
- Production refuses saves above its `save_contract_max()` (017, BACKUPS.md "Save checks"): a bump also needs `SAVE_RULES_WRITE=1` on `logic/tests/save_rules.rs` and that block in a new migration applied before the release (`tools/check-save-contract.sh` gates it).
