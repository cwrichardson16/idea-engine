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

| Level | What changes |
|---|---|
| 1 | The model as built: sand-cream stone, terracotta roof |
| 2 | One blue pennant on the left corner |
| 3 | Roof turns slate blue (no roof: the timber is painted; glowing parts turn blue) |
| 4 | Stone turns grey; the pennant (and any banner the model carries) turns red |
| 5 | Iron trim turns gold; a gold ball on the pennant pole and on the highest roof point |
| 6 | Roof turns royal red (glow pink); a second pennant; milestone: stands 5% taller |
| 7 | Stone turns blue-grey |
| 8 | Roof turns dark slate (glow white); pole and roof ornaments become glowing crystals |
| 9 | Stone turns dark granite; two glowing braziers by the pennants |
| 10 | Roof turns copper green (glow green); pennants turn gold; milestone: 10% taller |
| 11 | Stone turns white marble |
| 12 | Roof turns violet (glow gold); a bigger crystal |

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

- levels/<kind>.png: every level of one kind in the game, level 1 first, along each row and then
  the next row, from `dev levels <kind>` (a dev-only showcase village). The castle behind is the
  level-8 Keep.
- mixed-levels-*.png: the grown village with each building at its own level (`dev shuffle`).
- Weakest steps at game zoom: the Farm and the Muster Ground (no roof or stone of their own; their
  frame, earth and banners carry the ladder, plus pennants, ornaments and braziers).
