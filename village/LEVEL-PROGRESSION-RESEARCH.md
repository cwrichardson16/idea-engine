# Level progression research: how Clash of Clans changes a building's look per level

Purpose: learn the *rhythm* of added complexity so Stonehaven's own models grow the same way.
This is a study of patterns only. Do not copy Clash shapes, colours, icons or layouts. Every
Stonehaven model must be our own design.

Researched 2026-12-02.

## How this was gathered (and what was not seen)

- The Fandom wiki pages (clashofclans.fandom.com) refused automated fetching (HTTP 402). clashofclans.wiki.gg
  returned 404. cocmap.com / clasher.us and liquipedia returned 403. These blocks were not worked around.
- I DID look at the actual per-level images. The wiki's image server (static.wikia.nocookie.net, a separate
  public CDN that served them normally) returned every per-level picture by its standard filename
  (e.g. `Cannon1.png` ... `Cannon20.png`). I built contact sheets and viewed every level of every building
  listed below. Notes marked "(seen)" come from my own look at those images.
- Written per-level descriptions (paraphrased from the old Fandom "upgrade differences" text) came from fan
  mirrors: strategycoc.blogspot.com (Cannon, Mortar, Air Defense, Wizard Tower, Walls, Bomb, Spring Trap,
  Giant Bomb, Air Bomb) and clash-of-clan28.blogspot.com (Archer Tower). Builder's Hut turret note from
  clash-of-clans.1337wiki.com.
- Size numbers: each building's level images share one canvas size (for levels 1 to ~14), so the trimmed
  picture width is a fair measure of how much bigger the building *looks* at each level. Those numbers are
  measured, not guessed.
- Trap images on the wiki come one per pair of levels (L1–2 share a picture, L3–4 share one, and so on).
  So for traps, I could only see every second level. The in-between level is assumed to match its pair: UNVERIFIED.
- Everything after about level 12 is a "late game" look. Stonehaven caps around Town Hall 10, so those
  levels are listed only briefly.

Sources:
- Image CDN pattern: `https://static.wikia.nocookie.net/clashofclans/images/<h>/<hh>/<Name><Level>.png` (the Fandom image store)
- https://strategycoc.blogspot.com/2016/07/cannon.html
- https://strategycoc.blogspot.com/2016/07/mortar.html
- https://strategycoc.blogspot.com/2016/07/air-defense.html
- https://strategycoc.blogspot.com/2016/07/wizard-tower.html
- https://strategycoc.blogspot.com/2016/07/walls.html
- https://strategycoc.blogspot.com/2016/07/bomb.html
- https://strategycoc.blogspot.com/2016/07/spring-trap.html
- https://strategycoc.blogspot.com/2016/07/giant-bomb.html
- https://strategycoc.blogspot.com/2016/07/air-bomb.html
- https://clash-of-clan28.blogspot.com/2015/02/archer-tower.html
- https://clash-of-clans.1337wiki.com/builders-hut-home-village/
- Blocked (not used): https://clashofclans.fandom.com/wiki/Cannon/Home_Village (402), https://cocmap.com/wiki/units/Cannon (403), https://liquipedia.net/clashofclans/Cannon (403)

---

## The general rules (the part to design from)

1. **Level 1 is tiny and crude.** L1 is a bare minimum object, often a third of the max size. Cannon L1 is
   71 px wide against about 205 px at L11 (≈3x). Mortar 77 → 167 (≈2.2x). Air Defense 87 → 157 (≈1.8x).
   Elixir Storage 64 → 217 (≈3.4x). Army Camp 110 → 192 (≈1.7x). Buildings that are already a "house"
   grow less: Archer Tower 125 → 165 (1.3x), Gold Mine 174 → 188 (1.1x), Town Hall L1 → L10 ≈1.2x wide
   and 1.4x tall. Rule of thumb: **weapons and storages grow 2–3x, houses grow 1.2–1.4x but get taller.**
2. **Growth is front-loaded.** Most of the size gain happens in levels 1–6. After that, size barely moves and
   the change is in material and parts.
3. **Material ladder, always in the same order:**
   rope + raw wood → cut wood + stone footings → full stone → iron/dark metal bands → brass/gold trim →
   all-gold "peak" → dark/black metal with glowing lava, crystal or magic. Roughly:
   - L1–3: wood and rope.
   - L4–6: stone appears (feet, base, plinth), then iron bands.
   - L6–8: gold trim spreads; often one level is "all gold" (Cannon L10, Mortar L6, Walls L5).
   - L8–10: dark iron, spikes, skulls, lava or glowing cores. The "evil" late look.
   - L11+: a fresh theme each level (white stone, blue, purple, etc.).
4. **Something new to look at every level, but only a big jump every 3–4 levels.** Typical building with
   ~10 levels has **3–4 distinct silhouettes** (true "looks") and small touches in between.
   Small touches: one extra rib, a ring of trim, rivets, a bigger flag, a spike row, a skull, a colour shift on
   one part. Big jumps: the base is replaced, the frame/legs are replaced, the part count changes (1 → 2 → 3
   barrels), or a whole new tier/battlement is added.
5. **Add by counting.** A very common early rhythm is literally adding one more of the same thing:
   Air Defense 1 → 2 → 3 rocket tubes; Elixir Storage 1 → 2 → 3 → 4 small jars, then they merge into one
   big jar; Elixir Collector adds one more pipe loop per level; Gold Storage adds one more metal band.
   Then a "merge" level collapses the many small parts into one bigger, better part (Air Defense L4 and L7,
   Elixir Storage L5).
6. **Base first, then body, then crown.** Upgrades usually work bottom up: L2–5 change the feet/base
   (rope → stone pads → stone plinth → metal footing), mid levels change the body (wood → stone/metal),
   later levels add a crown (battlement, spikes, flag, glowing top, ornament).
7. **Same footprint, more vertical stuff.** The grid size never changes. Growth is upward and outward
   within the tile: taller towers, roof tiers, poles, flags, side props.
8. **Side props tell the story.** Clash adds little "lived-in" props next to the building: a weapon rack,
   cannonballs, bones, a cauldron, a lookout ladder, a gear wheel, a gold cart. Props come and go as part of
   the small touches.
9. **Each building has a "signature part" that never leaves** (Barracks sword sign, Gold Mine cart,
   Collector purple tank, Storage gold pile, Army Camp fire, Air Bomb balloons, Hut hammer-and-saw sign).
   Everything else can change; the signature part keeps it recognisable. This matters most for us.
10. **Traps change least.** Traps get about one visible change per 2 levels, all small: thicker spring,
    metal edge, gold corners, spikes on the bomb. They stay the same silhouette almost to the end.

---

## Per-building notes

Format: level → what you'd see. Big jumps are **bold**. "(seen)" = I viewed the image. Material in [brackets].

### Cannon → our Ballista
Sizes (trimmed width px): L1 71, L2 98, L3 107, L4 122, L5 122, L6 135, L7 175, L8 175, L9 197, L10 197, L11 207.
Distinct looks across L1–10: about 4 (crude wood stand / stone square base / gold-trimmed base / all gold).

| Level | Look |
|---|---|
| 1 | Short dark barrel on a crude 4-legged wooden stand. Very small. [wood] (seen; source text) |
| 2 | Bigger. Wooden brace tied to the legs with rope. (seen; source) |
| 3 | Thicker brace, larger barrel; base turned 45 degrees. (source) |
| 4 | **Base becomes a flat stone/white square pad with short legs**; two decorative rings on the barrel. [stone] (seen; source) |
| 5 | Legs turn metal, wider pivot ring. (source) |
| 6 | Metal clamps hold the barrel; pale stone platform clearly visible. (seen; source) |
| 7 | **Platform becomes wide, trimmed with gold/brass on its edges; noticeably bigger.** [gold trim] (seen; source) |
| 8 | Brass ring on the rear of the barrel and brass straps. (source) |
| 9 | Third brass ring at the muzzle, more bolted straps; small spikes on the corners. (seen; source) |
| 10 | **Whole barrel is gold/brass.** Dark legs with spikes. "Peak gold" level. (seen; source) |
| 11 | **Barrel goes black and angular (faceted), dark footings with spikes.** [dark metal] (seen) |
| 12+ | Red rings and red crystal feet (12), lava-red stone base (13), then square stone/blue/teal themed bases. One theme per level. (seen) |

### Archer Tower → our Watchtower
Sizes (width x height): L1 125x174, L5 136x183, L6 143x199, L9 173x210, L11 165x225.
Distinct looks L1–10: about 3 (open wooden lookout / closed tower with stone battlement / metal-and-gold tower).

| Level | Look |
|---|---|
| 1 | Open wooden lookout: four legs, plank platform on top, ladder outside, rope lashings. [wood] (seen; source) |
| 2 | Four short posts stand up on the platform corners; thicker timber. (seen; source) |
| 3 | Grey stone pads under each leg. (seen; source) |
| 4 | Stone pads become bigger supports; green cloth banner hung under the platform. (seen; source) |
| 5 | Solid stone block fills between the legs at the bottom. (seen; source) |
| 6 | **Ladder and open frame removed; it becomes a closed square tower with a stone crenellated top (battlement) and a green banner.** [wood body, stone crown] (seen; source) |
| 7 | Wider battlement, taller stone base. (seen; source) |
| 8 | Metal braces on each corner leg. (seen; source) |
| 9 | Metal corner feet become spiked. (seen; source) |
| 10 | Gold plating on the upper corners. (seen; source) |
| 11 | **Dark iron replaces the wood; corner shields with skull-ish details; orange/red top accents.** [dark iron] (seen; source) |
| 12–13 | Gold guard pieces at the base, spikes everywhere, silver then gold trim on the battlement. (seen; source) |
| 14+ | New theme every 1–2 levels: grey/blue, then gold-and-blue, then ice/teal, then purple-green. (seen) |

### Mortar → our Trebuchet
Sizes: L1 77, L2 80, L3 104, L4–6 104, L7 109, L8 137, L9 141, L10 164.
Distinct looks L1–10: about 4 (plain black tube / gold-ringed / skull-and-bones / big armoured with lava).

| Level | Look |
|---|---|
| 1 | Plain black stubby tube between two half-disc side brackets. [iron] (seen; source) |
| 2 | Thin gold ring on the rim. (seen; source) |
| 3 | Bigger; wider gold rim. (seen; source) |
| 4 | Side brackets turn gold; wide pitted gold ring. (seen; source) |
| 5 | Gold rim at its widest. (seen; source) |
| 6 | **Whole tube is gold** ("peak gold"). (seen; source) |
| 7 | Tube back to black with gold trim; **skulls on the brackets and bones/skull on the ground in front.** (seen; source) |
| 8 | **Much bigger; metal finish, inside glows like lava; brackets become big trapezoid blocks with spikes.** (seen; source) |
| 9 | White/grey plating, slimmer longer barrel, gold chain between the side pieces. (seen; source) |
| 10 | **Red-and-gold armoured body with gold spikes, very large.** (seen) |
| 11+ | Heavy grey stone blocks with gold buckles (11–12), then dark green, purple, red/orange, blue themes. (seen) |

### Air Defense → our Skyguard
Sizes: L1 87x117, L4 108x136, L6 118x149, L7 157x186, L8 157x208.
Distinct looks L1–10: about 4 (one tube on a rope stand / 3 tubes / merged 4-rocket wooden launcher / big painted launcher).

| Level | Look |
|---|---|
| 1 | One wooden launch tube with one rocket, on a small rope-lashed wooden frame. [wood + rope] (seen; source) |
| 2 | **A second tube and rocket added.** (seen; source) |
| 3 | **A third tube.** (seen; source) |
| 4 | **Tubes merge into one cluster with more rockets; base reinforced with metal.** (seen; source) |
| 5 | Another tube/rocket added. (seen; source) |
| 6 | Another tube/rocket added. (seen; source) |
| 7 | **Replaced by one large launcher holding four big striped rockets; heavy dark frame with gold feet.** (seen; source) |
| 8 | Launcher painted red with dark metal bands and gold rivets; rockets bigger and patterned. (seen; source) |
| 9–10 | Gold trim spreads; red tip spikes on the base; then cool blue/grey body. (seen) |
| 11+ | Teal, dark purple, red, green spiky rockets, blue, then white-and-gold. Mostly recolours with new trim. (seen) |

### Wizard Tower → our Mage Tower
Sizes: almost constant (150–172 px wide) - its footprint is already full at L1. It changes by *material*, then grows *upward* (171 → 197 px tall).
Distinct looks L1–10: about 4 (grey rock spire / rock turning to crystal / spiky dark crystal / built tower on a crystal mound).

| Level | Look |
|---|---|
| 1 | Grey rock spire on a rocky mound; wizard on top. [stone] (seen; source) |
| 2 | Barely any change; a hint of pink crystal at the bottom. (seen; source) |
| 3 | Crystal clearly showing in the lower rock. (seen; source) |
| 4 | Crystal spirals up around the rock. (seen; source) |
| 5 | Whole base crystal; only top still grey rock. (seen; source) |
| 6 | **All pink crystal, no rock left.** (seen; source) |
| 7 | **Dark purple, many crystal spikes sticking up all over.** (seen; source) |
| 8 | **A built platform with stone pillars appears on top of the crystal mound;** embers at the base. (seen; source) |
| 9 | Pillars turn white and ring the top — a white stone tower with a battlement-like rim. (seen; source) |
| 10 | Full white stone round tower with a window and a door. (seen) |
| 11 | Purple top plate with gold corner posts and gold trim. (seen) |
| 12+ | Dark tower with blue glowing top, then green, then patterned purple, then a wooden root/tree theme, then grey-blue. (seen) |
Pattern note: a gradual "infection" from one material to another over 6 levels (rock → crystal), then the object is replaced by a built structure.

### Walls → our Walls (every level)
Each wall level is a single post/segment, so the whole "look" is the material. Sizes stay about the same until L12.

| Level | Look (seen + source) |
|---|---|
| 1 | Pointed wooden stake bound with a ring of rope. [wood + rope] |
| 2 | Rough uncut rock, stacked lumps. [rough stone] |
| 3 | Smooth cut stone block. [cut stone] |
| 4 | Taller dark grey iron block with a stepped cap. [iron] |
| 5 | Carved gold block with draped/flowing sides. [gold] |
| 6 | Tall pointed pink crystal. [crystal] |
| 7 | Taller, sharper dark purple crystal cluster. [dark crystal] |
| 8 | Thick dull black stone with a skull carved on top. [black stone + skull] |
| 9 | Dark stone with gold spikes on the sides and a dark cap; fires on top at corners. |
| 10 | Black stone with spikes; lava running through a clear top section; flame at corners. |
| 11 | Glowing lava core in a dark frame; lava runs down the sides. |
| 12 | White stone post on a wide gold base and pale stone slab. [white + gold] |
| 13 | White post over glowing blue light on a dark slab. [white + blue glow] |
| 14 | Dark rounded stone with ice-blue top. |
| 15 | Squat dark purple block with gold top and gold trim. |
| 16 | Purple-and-gold diamond-patterned post with teal top. |
| 17 | White stone with gold top on a red base. |
| 18 | Dark crenellated stone with gold top. |
| 19 | Dark purple/grey block with gold band. |
| 20 | Olive stone in gold collars. |
Pattern: one new material per level, no shape change needed. For walls, *material is the whole message*, which
is fine because walls are small and repeated. (Wall images 15+ come from mixed sources and sizes; colours may be off slightly.)

### Gold Mine → our Mint
Sizes: almost constant width (174–188), gets taller late (113 → 151 px tall by L11).
Distinct looks L1–10: about 3 (wood mine shed / wood shed with metal bands on stone slab / iron machine with gears).

| Level | Look (all seen; no written source found - text descriptions UNVERIFIED) |
|---|---|
| 1 | Low wooden mine-shed entrance over a dark tunnel, gold cart and gold pile beside it. [wood] |
| 2 | Same, more planks. |
| 3 | Pile of pale rocks at the front edge. |
| 4 | More rocks. |
| 5 | **Shed now sits on a flat grey stone slab; a blue metal band wraps the roof.** [stone + iron] |
| 6–7 | More/wider blue metal bands. |
| 8 | Metal framework on top; small gear/winch appears. |
| 9 | Frame mostly metal, gear drum on top. |
| 10 | **Big metal machine: riveted iron arch, large gear drum, studded with spikes.** [iron] |
| 11 | Spiked grey metal skirt, darker. |
| 12 | Gold coil drum on top, dark iron body. |
| 13+ | Dark stone/iron, then gold-wedge feet and gold ingots (16+). |
Signature part: the gold cart in front - never removed.

### Elixir Collector → our Farm
Sizes: width 124 → 165 by L6, then stable; height 142 → 199.
Distinct looks L1–10: about 3 (small tank with one pipe / tank on stone slab with valves / big ornate gold machine).

| Level | Look (all seen; text UNVERIFIED) |
|---|---|
| 1 | Small wooden barrel-shaped tank with a purple glass window, one curved pipe, one small pump. [wood + brass] |
| 2 | Pipe gets a second loop. |
| 3 | Third pipe loop. |
| 4 | More pipes, tangled; extra side pump. |
| 5 | **Sits on a flat stone slab; pipes become fewer but thicker; a valve wheel added.** [stone] |
| 6 | Second valve wheel, more side tanks. |
| 7–9 | Pipes multiply again, more bolts; base gets bigger. |
| 10 | **Gold ribs wrap the tank; gear wheels on the sides.** [gold] |
| 11–12 | Gold cap and fin plates over the top. |
| 13+ | All-gold heavy machine with big gears on top. |
Signature part: the purple glass tank window.

### Gold Storage → our Treasury
Sizes: 169 → 212 wide by L10; height 139 → 212.
Distinct looks L1–10: about 4 (wooden crate of coins / crate with metal bands & ladder / stone-walled box / spiked metal vault).

| Level | Look (all seen; text UNVERIFIED) |
|---|---|
| 1 | Low square wooden box heaped with coins. [wood] |
| 2 | Wooden plank ramp/step added, one metal band. |
| 3 | Ladder on the side, two metal bands. |
| 4 | Three metal bands, taller. |
| 5 | **Lower half becomes grey stone; latch/lock on the front.** [stone] |
| 6 | Same, taller stone. |
| 7 | Stone base flares out at the corners (buttresses). |
| 8 | Small metal spikes on the corners. |
| 9 | More spikes, stone corner blocks. |
| 10 | **Body becomes metal-plated with spiky studs everywhere; gold padlocks.** [iron] |
| 11 | Gold plates and tall gold spikes on top. |
| 12 | Gold crown/rim, gold lock plate, stone skirt. |
| 13+ | Dark stone/purple themes with gold locks and big gold ladders. |
Signature part: the heaped coin pile on top - always visible.

### Elixir Storage → our Granary
Sizes: L1 64 (!), L2 131, L5 118, L8 148, L9 161, L10 217. Biggest relative growth of any building (≈3.4x).
Distinct looks L1–10: about 4 (one small jar / 2–4 small jars / one big corked jar / huge globe on a footed metal stand).

| Level | Look (all seen; text UNVERIFIED) |
|---|---|
| 1 | One small round purple jar with a tiny wooden post. |
| 2 | **Two jars.** |
| 3 | **Three jars.** |
| 4 | **Four jars.** |
| 5 | **Merges into one big jar with a cork stopper and a carved wooden post beside it.** |
| 6–8 | The big jar grows bigger each level. |
| 9 | **Jar gets small gold feet and a metal tap/spigot; cork gone.** |
| 10 | **Sits on a spiked metal ring base with spiked feet.** [iron] |
| 11 | Gold studs on the band. |
| 12 | Gold harness straps over the top, stone/spiked base. |
| 13+ | Dark metal feet blocks with gold trim, then red, then dark-green spiky, blue electric. |
Pattern: the clearest "count up, then merge" example.

### Barracks → our Barracks
Sizes: 144 → 198 wide by L6; height 165 → 200.
Distinct looks L1–10: about 3 (wooden hut with sword sign / hut plus lookout and props / dark stone hall with helmet).
Each Barracks level unlocks a troop, and that troop's prop is added next to the building.

| Level | Look (all seen; text UNVERIFIED) |
|---|---|
| 1 | Small wooden cabin, red shingle roof, a big crossed-swords sign on the roof. [wood] |
| 2 | Archery target and weapon rack added at the side. |
| 3 | More arrows/target details. |
| 4 | Small fence and supplies. |
| 5 | Gold-trimmed stone foundation; cannonballs and bones beside it. |
| 6 | **Wooden lookout tower with ladder added on the corner.** |
| 7 | Cauldron prop. |
| 8 | Lookout platform gets a gold disc/shield. |
| 9 | Sword sign replaced by a glowing grill/forge on the roof. |
| 10 | **Walls become dark grey stone; roof sign becomes a big horned helmet.** [dark stone] |
| 11–12 | Gold corner caps, wrought metal lookout, new roof emblem. |
| 13+ | Each level a new roof emblem (crossed hammers, crystals, mask, hand, wood idol...) on a stone hall. |
Signature part: something big on the roof that announces the newest troop.

### Army Camp → our Muster Ground
Sizes: L1 110, L2–6 124, L7 154, L8 172, L9 192.
Distinct looks: about 4 (campfire / fire with spit-roast / fire ringed by rock spikes / paved square with corner braziers).

| Level | Look (all seen; text UNVERIFIED) |
|---|---|
| 1 | Small campfire on a patch of dirt with logs and stones. |
| 2 | **Spit-roast bar on two posts added over the fire.** |
| 3 | A carrot on the spit (joke food). |
| 4 | A small roast on the spit. |
| 5 | A whole roast animal. |
| 6 | Bigger roast with horns; ring of stones around the fire. |
| 7 | **Spit removed; tall dark rock spikes ring the fire.** |
| 8 | Rock spikes turn red/lava-lit. |
| 9 | Metal cage/grid over the fire inside the red spikes. |
| 10 | **Paved flagstone square with a stone fire pit in the middle.** [cut stone] |
| 11 | Small gold braziers on the corners. |
| 12 | Four lit corner braziers, dark stone pit. |
| 13 | Gold-trimmed dark pit with flaming corner torches. |
| 14 | Blue magic glowing pit (late theme). |
Pattern: a flat building; complexity comes from props (spit, food) then from the ring around it.

### Laboratory → our Scholar's Hall
Sizes: 161 → 208 wide; height 144 → 184. Moderate growth.
Distinct looks L1–10: about 3 (wooden octagon with grate / octagon with purple orb and side tanks / bigger machine with a tall centre piece).

| Level | Look (all seen; text UNVERIFIED) |
|---|---|
| 1 | Low eight-sided wooden building with a metal grate on top, stone arch doors. [wood] |
| 2 | Side tank with a pressure gauge and a pipe added. |
| 3 | **Grate replaced by a dark orb with glowing purple dots.** |
| 4 | Gold trim on the arches. |
| 5 | Second side tank. |
| 6 | **Glass bulb on a coil sticks up out of the top** (tall antenna). |
| 7 | **Stone walls; centre piece becomes a gold coil spiral; tanks get coloured windows.** [stone + gold] |
| 8 | Red walls; black tower chimney with glowing eyes in the centre. |
| 9 | White-and-red walls, gold cylinder in centre. |
| 10 | Blue-grey walls, big gold bolt-shaped centre piece, teal tanks. |
| 11+ | Ice crystal, green potion, purple gem, wooden gear, open book, blue lightning orb, red gem. |
Signature part: side tanks with a round pressure gauge, from L2 to the end.

### Town Hall (1–10) → our Keep
Sizes: L1 792x691 → L10 950x973 on the same canvas (≈1.2x wider, ≈1.4x taller). Grows mostly upward.
Distinct looks L1–10: about 5 (thatched cabin / two-tier roof / stone-and-vine with corner turret / dark fortress / red lava fortress).
The Town Hall gets the most visible change per level of anything. It is the showpiece.

| Level | Look (all seen; text UNVERIFIED) |
|---|---|
| 1 | Wooden cabin with a single thick orange thatched roof and a chimney; plank walls, open door. [wood] |
| 2 | Bigger; roof becomes ribbed rows; small stone footings under the walls. |
| 3 | **Second roof tier: a grey stone band with a smaller roof stacked on top.** |
| 4 | Taller; stone band thicker. |
| 5 | **Walls become grey stone; stone arched doorway.** [stone] |
| 6 | Vines/ivy and short wooden posts around the base. |
| 7 | **A crenellated stone turret appears on one corner.** |
| 8 | **Top roof replaced by a full stone battlement (castle top) with a wooden deck.** |
| 9 | **New look: dark slate fortress, dark roof, grey turret with a red flag, skull over a gate with chains.** [dark stone + iron] |
| 10 | **New look: dark red fortress with lava streams down the walls, two red-capped turrets, gold-ringed roof hatch, gold faucets, chained gate.** [dark + lava + gold] |
| 11 | White stone castle with orange glowing lava pools on top (for reference). |
| 12 | Blue (for reference). |
Rhythm: small change, small change, *new tier*, small, *new material*, small, *new turret*, *castle top*, then two full redesigns.

### Builder's Hut → our Mason's Lodge
Note: in Clash the Hut had only 1 level for years; levels 2+ were added much later (2023). Sizes small (101–140 px).
Distinct looks: about 4 (plain wooden hut / green-roofed hut on stone / gold-trimmed / coloured late themes).

| Level | Look (all seen; source: 1337wiki for the turret) |
|---|---|
| 1 | Small dark wooden hut, steep plank roof, hammer-and-saw sign on the roof. [wood] |
| 2 | **Sits on a stone base; green roof trim; gains a small crossbow turret (gameplay; turret per 1337wiki).** [stone] |
| 3 | Dark corner caps on the roof. |
| 4 | Gold corner caps and gold trim along the roof edges. [gold] |
| 5 | **Blue roof with big gold triangle points.** |
| 6 | Red roof with gold studs on a grey stone base. |
| 7 | Dark blue body with blue-and-gold star-shaped roof. |
| 8 | White stone walls, blue glow at the base, gold star roof. |
| 9 | Dark body, gold star roof, red carpet step. |
Signature part: the hammer-and-saw roof sign at every level.

### Bomb → our Powder Keg
Images come in pairs (1–2, 3–4, ...). Odd levels seen; even levels UNVERIFIED (assumed same as the odd level below).
Distinct looks: about 4 across 14 levels.

| Level | Look (seen + source) |
|---|---|
| 1–2 | Plain round black bomb with a lit fuse. |
| 3–4 | Four gold spikes around its middle; a bit bigger. |
| 5–6 | Wrapped in two metal shell halves with gold bumps/rivets. |
| 7–8 | Gold shell halves with gold spikes. |
| 9–10 | Dark faceted ball with gold spikes all over. |
| 11–12 | Faceted ball inside a gold ring with spikes. |
| 13+ | Green-grey studded sea-mine look. |

### Spring Trap → our Snare
Pairs again; odd levels seen, even UNVERIFIED.

| Level | Look (seen + source) |
|---|---|
| 1–2 | Plain wooden trapdoor plank over a gold coil spring in a hole. |
| 3–4 | Thicker spring. |
| 5–6 | Plank gets a metal edge frame. |
| 7–8 | Metal frame with bolts. |
| 9–10 | Gold corner brackets. |
| 11–12 | Gold-and-metal frame, bolts. |
| 13 | Plank becomes metal plates. |
| 14 | Dark/black plate in a gold frame with spiked corners. |

### Giant Bomb → our Great Keg
Pairs; odd levels seen, even UNVERIFIED.

| Level | Look (seen + source) |
|---|---|
| 1–2 | One big bomb tied with one loop of rope to three gunpowder barrels. [wood + rope] |
| 3–4 | Dynamite sticks wedged between the barrels. |
| 5–6 | Gold spike and gold trim on the bomb; more dynamite. |
| 7–8 | Gold-ringed bomb, more gold. |
| 9–10 | Bomb fully gold-spiked, chains around the bundle. |
| 11 | Late redesign: green-and-red dynamite bundle with skull labels. |

### Air Bomb → our Sky Keg
Pairs; odd levels seen, even UNVERIFIED.

| Level | Look (seen + source) |
|---|---|
| 1–2 | Wooden trapdoor box with a bomb barrel underneath, two red balloons painted with skulls. |
| 3–4 | Spikes on the bomb; compartment opens slightly more. |
| 5–8 | Box gets gold trim; small changes. |
| 9–10 | Balloons turn deeper pink-red; box gets dark metal. |
| 11+ | Red/gold box trim, then gold box. Balloons stay. |
Signature part: the two skull balloons, at every level.

---

## What this means for Stonehaven (design checklist)

For every building with ~10 levels, plan it as a script, not a palette swap:

1. Write the 3–4 "looks" first (e.g. Ballista: rope-lashed log stand → stone pad → iron-banded with gold trim → dark spiked).
2. Pick the jump levels: usually around L4, L7, L9–10 (Town Hall/Keep gets more).
3. Fill the levels between jumps with ONE small added part each (a ring, rivets, a flag, a prop, a spike row, a
   second barrel). Never only a colour change.
4. Make L1 genuinely small and crude (half to a third of max width for weapons and storages).
5. Front-load size growth in L1–6, then change materials and parts instead.
6. Use the material ladder: rope/wood → stone → iron → gold peak → dark/glow.
7. Keep one signature part on every level so the building stays recognisable.
8. Use "count up, then merge" for multi-part buildings (Skyguard tubes, Granary jars, Farm pipes).
9. Traps: one small change per 2 levels is enough.
10. Test: line all levels up side by side. If two neighbours differ only in colour, add a part.
