# Base edit mode and saved layouts

Approved for the overnight queue (owner, 2026-12-04). Clash's Layout Editor is the
reference for behaviour and numbers; the names and art are ours.

## SPEC

### UI (style B: cream cards, stone frames, wood title bar, amber buttons; phones landscape)

- **Home:** a new "Edit" button (`edit-open`) in the right-hand column above Store. Hidden in a
  raid and while placing or moving (before the village loads it does nothing).
- **Edit mode** (`edit-bar` along the top, `edit-tray` along the bottom; the rest of the HUD hides):
  - The grid lines show; nothing is see-through. Press and drag **any** building, wall or trap:
    it floats under the finger and lands on the tile under it if it fits, else it goes back.
    No cost, no timer, no ✓ needed. Dropped over the tray, it goes into storage.
  - A tap selects a piece (its soft footprint); `edit-store` sends it to storage.
  - Title bar: the title (`Edit village` or `Edit layout: <name>`), Undo (`edit-undo`, greyed
    with nothing to undo), Remove all (`edit-clear`), Layouts (`edit-layouts`), Cancel
    (`edit-cancel`, throws the edit away) and Save (`edit-save`, amber; greyed with
    "Place everything first: N in storage" while the tray has anything).
  - Tray (`edit-tray`): one card per kind and level with its picture and count
    (`tray-<key>-<level>`). A tap takes one out and puts it on the nearest free spot to the
    middle (a wall: beside the last wall put down, carrying on the line), selected, ready to drag.
    "Storage is empty" when nothing is there.
  - Walls, "place a row": with a wall selected and walls in storage, `edit-row` lays up to
    10 of them in a straight line from it, the way with the most room.
- **Layouts** (`layouts` window, a style-B BWin from `edit-layouts`): three slot cards
  (`layout-<n>`, n = 1..3). Each shows its name, how many pieces it places and how many of
  today's buildings it is missing. Buttons:
  - "Copy current base" (`layout-copy-<n>`): the live base's places into the slot.
  - "Edit" (`layout-edit-<n>`): edit mode on the slot; the live base is not touched. Save
    writes the slot.
  - "Apply" (`layout-apply-<n>`): puts the slot's places on the home base. If the slot is
    missing buildings owned now, they wait in the tray and the note says so; Save then
    applies it once they are placed. An empty slot can't be applied ("Empty").
  - Name: a text field and OK (`layout-name-<n>`, `layout-rename-<n>`), up to 16 letters,
    digits and spaces.
  - Opening Layouts with unsaved changes in hand asks to Save or Cancel them first.

### Rules (logic/src/layout.rs, pure and tested hostless)

- A plan holds a spot (x, z) or "in storage" for every building the village owns.
- A put fails "Off the edge" outside the 44x44 grid and "Something is in the way" on any
  overlap with another placed piece; a failed put changes nothing.
- Every kind follows the same rule (Keep, Dragon Roost, walls, traps). A building being
  upgraded moves like any other: its level, timers and banked loot stay as they were.
- Save (and Apply) needs every building placed, the same set of ids as the village now
  (a cloud copy that arrives mid-edit cancels the edit), no overlaps, all inside the map.
  It changes only x and z: levels, timers, troops, loot, traps sprung and everything a
  battle reads stay the same.
- Undo steps back one move, store, take, row or remove-all (up to 64 steps).
- Layout slots keep only (id, x, z) per building. On load, a slot's spots for buildings
  that no longer exist, duplicates, off-map spots and overlapping spots are dropped (never a
  refused village). A building bought after the slot was saved is "missing" from it.
- Battle results are unaffected: raids and the PvP snapshot read the live base only, and a
  layout changes only where things stand.

### Save impact

- Layout slots must live in the village save, so they follow the player to a new device
  (restore code) and the cloud; a separate local-only key would lose them. Adding a section
  can't stay in contract 22: a contract-22 build would see a 15-section save as unreadable.
  So **SAVE_CONTRACT 22 → 23**: a new last `#` section
  `name:id.x.z,id.x.z,...;name:...;name:...` (3 slots, `;` between; a space in a name is
  saved as `_`). Contract 22 saves migrate with 3 empty slots (nothing else changes).
- Server: `supabase/migrations/018_layouts_save_rules.sql` (not applied anywhere but a
  local stack) raises `save_contract_max()` to 23, accepts the 15th section in `save_parse`
  (refused as `shape` if a save below 23 has one) and flags `layout_over` (more than 3
  slots, or a slot with more spots than a village can own), the size cap stays 32 KB (the
  biggest legit save with 3 full layouts is in the fixture). The generated rules block now
  lives in 018 (`save_rules.rs`); 017 stays as applied.
- `tools/check-save-contract.sh` fails against production until 018 is applied: expected.

### Tests

- Rust (`logic/tests/layout.rs`): put/store/take/undo/remove-all/row; overlaps and edges
  refused for every kind (Keep, Roost, wall, trap); a busy building moves with its timers;
  save needs an empty tray and the same ids; apply of a slot missing new buildings puts them
  in the tray; invalid slots cleaned on decode; apply changes only x/z (battle input equal);
  encode/decode round trip with names; a v22 save loads with empty slots (save.rs FROZEN v23
  added; old saves still decode); the world: edit, drag, drop on the tray, save.
- Page (`edit.test.contract`, 844x390 and 1440x900): enter edit, drag the Keep, store it
  and see Save greyed, take it back from the tray, undo, Remove all, Save, Cancel; layouts:
  copy, rename, edit a slot without moving the live base, apply.
