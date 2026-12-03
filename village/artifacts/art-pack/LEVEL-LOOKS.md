# Level looks (phase 2 of the art pack)

Source note: the Clash of Clans wiki blocks automated fetches, so the "Clash pattern" column is
from general knowledge of the game, not read off the wiki pages this session. If you want it
checked, the pages to open are Walls, Cannon, Archer Tower, Gold Mine, Elixir Collector, Gold/Elixir
Storage, Town Hall, Army Camp, Barracks, Laboratory, Mortar, Air Defense, Wizard Tower, Spell
Factory, Bomb, Spring Trap, Giant Bomb, Air Bomb (each "/Home Village", the level gallery).

## The pattern Clash uses (what we borrow, not the art)

- Material ladder: wood -> plain stone -> dressed stone with iron -> gold trim -> crystal/purple ->
  dark stone, with lava or glow at the very top.
- Parts added as levels climb: more barrels or sacks, banners and flags, roofs and spires, spikes.
- Silhouette grows at milestone levels (taller, wider, a new roof or tower), so a glance tells the
  level band; the levels between differ by colour and trim.
- Walls: wood palisade -> stone -> bigger stone -> gold blocks -> purple crystal -> dark spiked ->
  black with lava.

## Our version (logic/src/levels.rs)

One shared model per building (no download per level). A level recolours the model's own
materials by name, then adds parts made from primitives. Every step changes at least one thing
you can see; logic/tests/levels.rs checks that every kind at every level has a look and that no
two neighbouring levels look the same.

### Buildings (Keep, Mint, Farm, Treasury, Granary, Barracks, Muster Ground, Ballista,
### Watchtower, Skyguard, Mage Tower, Chapel, Trebuchet, Scholar's Hall)

The ladder has 12 steps. A kind with 12 levels (Mint, Farm) walks it one level per step; a kind
with fewer levels spreads them over it (`levels::step`), so its top level always wears the top of
the ladder and each of its levels is a bigger jump: 3 levels (Chapel) are steps 1, 7, 12; 6 levels
(Muster, Trebuchet, Skyguard, Mage Tower, Scholar's Hall) are 1, 3, 5, 8, 10, 12; 10 levels
(Ballista, Watchtower, Barracks) are 1, 2, 3, 5, 6, 7, 8, 10, 11, 12; the Keep's 8 are
1, 3, 4, 6, 7, 9, 10, 12.

The roof changes at every step (it is the biggest surface at game zoom); stone, trim and parts
come on top:

| Step | Roof | Also |
|---|---|---|
| 1 | Terracotta (the model as built), sand-cream stone | |
| 2 | Timber brown | one blue pennant |
| 3 | Slate blue | |
| 4 | Lead grey | stone turns grey; pennants (and the model's banners) turn red |
| 5 | Royal red | iron trim turns gold; gold ball on the pennant pole and the roof's peak |
| 6 | Gilt | second pennant; milestone: stands 7% taller |
| 7 | Dark slate | stone turns blue-grey |
| 8 | Copper green | ornaments become glowing crystals |
| 9 | Midnight blue | stone turns dark granite; two glowing braziers |
| 10 | Violet crystal | pennants turn gold; milestone: 14% taller |
| 11 | Deep amethyst | stone turns white marble |
| 12 | Obsidian | a bigger crystal; glowing parts turn lava orange |

Buildings with stone but no roof of their own (Ballista, Mint, Skyguard) are mostly stone at game
zoom, so their stone takes a new colour at every step instead (sandstone, pale grey, blue-grey,
rose granite, steel, sea-green, dark granite, midnight, lilac, marble, obsidian); a test checks
that neighbours differ in a big surface or part, not only in trim.

Buildings without a roof take the roof colour on their timber or earth (Farm, Skyguard, Mint's
earth, Trebuchet's frame); glowing parts (Mage Tower crystal, Chapel cauldron and windows) take a
matching glow at every step.

Notes:
- The Keep also swaps its model at 4 and 7 (keep_1, keep_2, keep_3), the big silhouette steps.
- A building without stone takes the stone ladder on its frame or earth (Farm frame, Muster
  sand and rocks); without a roof, on its timber (Skyguard, Farm).
- The Mage Tower's crystal and dotted band, and the Chapel's cauldron and windows, glow in the
  roof tier's colour, so the magic buildings change colour of light as they grow.
- Finials only go where there is a roof point (Keep, storages, Barracks, Watchtower, Chapel,
  Hall, Muster); the Watchtower and Ballista don't grow taller (the archer's deck and the turning
  Ballista have fixed heights).
- The Scholar's Hall tower already rises per level; it also takes the stone and roof ladders.

### Walls (8 levels)

| Level | Look |
|---|---|
| 1 | Timber (brown) |
| 2 | Sand-cream stone (the model as built) |
| 3 | Grey stone |
| 4 | Grey stone, gold cap |
| 5 | Lilac crystal stone, glowing violet cap |
| 6 | Dark granite, iron spikes |
| 7 | Dark granite, gold cap, gold spikes |
| 8 | Obsidian, glowing lava cap, gold spikes |

### Traps (Powder Keg 5, Snare 3, Great Keg 3, Sky Keg 3)

Their hoops and coils: dark iron -> gold -> glowing violet -> glowing green -> lava.

The Mason's Lodge has one level, so no ladder.

## Proof

- logic/tests/levels.rs: every kind at every level up to the higher of its Keep-8 top and the
  highest level a campaign camp uses has a look; neighbouring levels differ; every kind spans the
  whole ladder.
- artifacts/art-levels/levels/<kind>.png: every level of one kind, from `dev levels <kind>` (a
  dev-only showcase village) at 1440x812 and game zoom, cropped and enlarged by
  tools/level_sheets.py. Level 1 is nearest the castle (a Keep 8, not part of the set).
- artifacts/art-levels/mixed-village.png (`dev shuffle`) and camp-42.png.
