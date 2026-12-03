# Level stories (draft for owner approval, 2026-12-02)
Rule: each level = previous level + one thing; big change only at L4 and L7 (and L10 where it goes that high); signature part and footprint never change.
Method after approval: Gemini chained edits (make L1, then "same building, add X" from the previous image).
Materials climb wood → stone → iron → gold trim → dark iron. Build upward: base, then body, then crown. Never only a colour change.
Style: the painted, soft low-poly look of the shop icons (assets/icons/b-*.png), on a square grass tile.
Max levels come from the game code (logic/src/economy.rs: `Kind::max_level` / the `*_TOP` tables, `TROOP_TOP`), read 2026-12-02.
Our own designs only: nothing here copies Clash's characters, art or exact designs.

# Buildings

## Keep (max 8, 4x4; signature: the front door with the red banner over it, front centre, every level)
The owner's choice: a central hall that grows into a castle.
1. Small timber hall with a red banner over the door.
2. + a wooden fence around the yard.
3. + a stone foundation under the same hall.
4. BIG: a tall stone tower on the back-left corner.
5. + low stone walls round the yard in place of the fence.
6. + a second stone tower on the back-right corner.
7. BIG: the hall rebuilt in stone with a gatehouse round the door; banner still over it.
8. + gold trim on the walls and a tall spire on the first tower.

## Defences

### Ballista (max 10, 3x3; from option B; signature: the bow on a wooden swivel deck, same spot every level)
1. Small bow on a low wooden deck on the grass.
2. + a rope-and-wood ammo rack with 3 bolts beside it.
3. + deck raised on 4 short wooden legs, ladder at the back.
4. BIG: legs replaced by a squat square stone base; deck sits on top.
5. + iron bands on the bow arms and a bolt crate.
6. + low crenellated stone rim around the deck.
7. BIG: stone base becomes a round stone tower, deck on top; bow doubles (two arms side by side).
8. + gold trim on the tower ring and bow tips.
9. + third bow arm (triple), banner on the back.
10. Dark-iron tower body, gold rims, glowing blue bolt tips.

### Watchtower (max 10, 3x3; signature: the bronze alarm bell hanging at the front of the lookout)
1. Four rough log legs with a plank lookout on top; the bell hangs from a crossbar.
2. + a rope ladder up the back.
3. + flat stone pads under the four legs.
4. BIG: the legs boxed in by a squat stone lower storey; lookout on top.
5. + a pitched wooden roof over the lookout, bell under it.
6. + iron braces on the stone corners.
7. BIG: whole tower rebuilt in stone up to the lookout, with a crenellated parapet.
8. + gold trim on the parapet and roof ridge.
9. + a tall pennant pole on the roof peak.
10. BIG: dark-iron roof and corner plates with gold rims; the bell stays bronze.

### Trebuchet (max 6, 3x3; signature: the throwing arm and sling, always cocked back at the same angle)
1. Two rough timber uprights, a short arm and a rope sling; a small rock pile in front.
2. + a wooden counterweight box hanging from the arm.
3. + stone blocks weighting the base frame.
4. BIG: the frame stands on a square stone platform; counterweight becomes a stone block in iron straps.
5. + an iron winch wheel at the back.
6. + gold caps on the uprights and a dark-iron counterweight cage.

### Skyguard (max 6, 3x3; signature: the round turret disc on top of the drum, launchers aimed at the sky)
Count up, then merge.
1. Low wooden drum with one bolt tube on the turret disc.
2. + a second tube.
3. + a third tube, and a stone ring round the drum's foot.
4. BIG merge: the three tubes merge into one big four-arm sky crossbow; drum rebuilt in stone.
5. + iron bands round the drum and a bolt rack on the turret.
6. + gold tips on dark-iron crossbow arms.

### Mage Tower (max 6, 3x3; signature: the glowing blue crystal orb at the very top)
1. Squat round stone stump; the orb rests in a wooden claw on top.
2. + a small arched wooden door at the front.
3. + a ring of four short standing stones round the base.
4. BIG: the stump rises into a slim stone tower with a balcony; orb in an iron claw on the peak.
5. + two floating rune stones circling the orb.
6. + a gold-trimmed dark-iron cone roof beneath the orb.

## Resources

### Mint (max 12, 3x3; from option A; signature: the stone well in the centre, always visible)
1. A dug hole with a few coins and a shovel.
2. + rough stone ring around the hole.
3. + wooden crank and bucket over the ring (a proper well).
4. BIG: + small tiled roof over the well, coin stacks around it.
5. + a wooden coin press beside the well.
6. + a little brick furnace on the other side (well still centre).
7. BIG: a stone mint house built around three sides of the well, well open at the front.
8. Tower rises from the house over the well; gold dome and a big gold coin emblem.
9. + a coin chute from the tower pouring into a small cart at the front corner.
10. BIG: house walls refaced in dark-iron plates with gold rims; dome stays gold.
11. + two lantern posts flanking the well.
12. + a dark-iron ring of gold spikes round the dome.

### Farm (max 12, 3x3; signature: the scarecrow at the front-left corner)
Count up, then merge.
1. One small wheat patch on bare earth, with the scarecrow.
2. + a second wheat patch.
3. + a third patch and a rough wooden fence.
4. BIG merge: the patches merge into one big fenced field round a small timber windmill at the back.
5. + a water trough and hand pump beside the field.
6. + a stone footing under the windmill.
7. BIG: windmill rebuilt in stone with a tiled cap and four full sails.
8. + iron bands on the sails and a hay cart by the fence.
9. + gold trim on the windmill cap and sail tips.
10. BIG: dark-iron sails and fence posts with gold rims.
11. + a beehive box beside the fence.
12. + a gold wheat-sheaf weathervane on the windmill top.

### Treasury (max 11, 3x3; signature: the iron-hasped coin chest, front and centre)
Count up, then merge.
1. One small wooden chest, lid open, a few coins.
2. + a second chest beside it.
3. + a third chest stacked on top.
4. BIG merge: the chests merge into one big wooden strongbox on a stone plinth.
5. + iron bands round the strongbox.
6. + a low stone wall round the plinth.
7. BIG: a small stone vault house built round the chest, seen through an open iron gate at the front.
8. + gold trim on the vault roof edges and a gold lock on the chest.
9. + two gold coin stacks flanking the gate.
10. BIG: vault refaced in dark-iron plates with gold rivets.
11. + a dark-iron roof crest with a gold key emblem.

### Granary (max 11, 3x3; signature: the timber hoist beam and pulley at the top front, a sack hanging from it)
Count up, then merge.
1. One grain sack under a single-post hoist.
2. + a second sack.
3. + a third sack and a wooden pallet under them.
4. BIG merge: the sacks merge into a round timber grain bin with a thatched cone roof; hoist on its front.
5. + a stone ring under the bin.
6. + a wooden ramp and a wheelbarrow of grain.
7. BIG: the bin rebuilt as a tall round stone silo with a tiled roof.
8. + iron bands round the silo.
9. + gold trim on the roof and a gold sheaf over the door.
10. BIG: dark-iron roof and bands with gold rims.
11. + lanterns hanging from the hoist beam.

### Mason's Lodge (max 1, 2x2; signature: the stack of cut stone blocks with a mallet by the door)
1. Small timber cottage with a stone chimney, block stack and mallet by the door.

## Army

### Barracks (max 10, 3x3; signature: the straw training dummy at the front-left corner)
1. Small cloth lean-to on poles, the dummy beside it.
2. + a wooden rack with three spears.
3. + a stone footing under the lean-to.
4. BIG: rebuilt as a timber hall with a shingle roof; dummy stays.
5. + a stone chimney at the back.
6. + iron-bound double doors.
7. BIG: the hall rebuilt in stone with a crenellated roofline.
8. + gold trim on the doors and a banner over them.
9. + a small stone turret on the back corner.
10. BIG: dark-iron roof plates and doors with gold rims; dummy gets a dark-iron helmet.

### Muster Ground (max 6, 4x4; signature: the tall war-banner pole in the centre)
Count up, then merge.
1. A trampled dirt square with the banner pole and one cloth tent.
2. + a second tent.
3. + a third tent and a log bench by the pole.
4. BIG merge: the tents merge into one long timber pavilion along the back; ground paved with flat stones.
5. + a low stone wall with a gate round the square.
6. + gold-trimmed iron weapon racks at the four corners.

### Scholar's Hall (max 6, 3x3; signature: the lectern with an open book outside the front door)
1. Small timber hut with the lectern by the door.
2. + a stack of scrolls on a crate.
3. + a stone foundation under the hut.
4. BIG: rebuilt as a stone hall with a tall arched window.
5. + a small round observatory dome with an iron telescope on the roof.
6. + a gold armillary sphere on the roof peak beside the dome.

### Chapel (max 3, 3x3; signature: the round rose window on the front gable, under a blue roof)
1. Small timber chapel with a blue roof and the round window.
2. + a square timber bell tower on the right side.
3. BIG: walls rebuilt in pale stone; the bell tower gets a gold-tipped spire.

# Wall (max 8, 1x1; signature: the square post at each joint, with its cap)
1. Sharpened wooden stakes lashed with rope.
2. + a plank rail binding the stakes.
3. + a rough stone footing under the stakes.
4. BIG: stakes replaced by a cut-stone block wall; posts become stone pillars.
5. + a crenellated top.
6. + iron bands and corner studs on the pillars.
7. BIG: the face clad in riveted iron plates; stone crenels stay.
8. + gold trim on the pillar caps and crenel edges.

# Traps (change about every 2 levels; shared looks marked)

## Powder Keg (max 5, 1x1; signature: the small keg with a rope fuse sticking up)
1-2. Small wooden keg with rope bands and a short fuse (L1 and L2 share this look).
3-4. + iron bands and a wooden lid (L3 and L4 share this look).
5. + a gold-trimmed lid and fuse cap.

## Snare (max 3, 1x1; signature: the hinged plank flap on a coiled spring)
1-2. Wooden plank flap on a rope-wound coil (L1 and L2 share this look).
3. + an iron spring and iron edges on the flap.

## Great Keg (max 3, 2x2; signature: the big barrel with a thick fuse)
1-2. Big oak barrel with rope hoops and a thick fuse (L1 and L2 share this look).
3. + iron hoops and a spiked iron rim.

## Sky Keg (max 3, 1x1; signature: the keg on a tall post with the blue flag)
1-2. Wooden keg on a wooden post with the blue flag (L1 and L2 share this look).
3. + iron bands on the keg and an iron-tipped post.

# Troops (all max 5, from `TROOP_TOP`)
Same body, pose and silhouette at every level; one signature item kept. Four looks: A (L1-2) cloth and wood; B (L3) leather + a helmet or hat; C (L4) iron + a shoulder guard; D (L5) gold-trimmed + a cape or plume. Dark iron is saved for later if troop levels ever go past 5.

## Spearman (signature: the spear and round shield)
L1-2 (A): plain cloth tunic, bare head, wooden spear, plain wooden round shield.
L3 (B): leather jerkin and a leather cap; leather-wrapped spear grip.
L4 (C): iron mail shirt and one iron shoulder guard; iron spearhead and iron-rimmed shield.
L5 (D): gold-trimmed mail and shield rim, and a red plume on the helmet.

## Bowman (signature: the longbow and the quiver on the back)
L1-2 (A): green cloth hood and tunic, plain wooden bow.
L3 (B): leather jerkin and a feathered leather cap.
L4 (C): iron-studded jerkin and an iron shoulder guard on the bow arm.
L5 (D): gold-tipped bow and quiver rim, and a short green cape.

## Lancer (signature: the long lance with a pennant; big, broad build)
L1-2 (A): padded cloth coat, wooden lance with a cloth pennant.
L3 (B): leather coat and a leather helm.
L4 (C): iron breastplate and a big iron shoulder guard; iron lance tip.
L5 (D): gold-trimmed breastplate and a tall plume on the helm.

## Cutpurse (signature: the loot sack over one shoulder and the short dagger)
L1-2 (A): patched cloth hood, rope belt, cloth sack.
L3 (B): leather vest and a leather half-mask.
L4 (C): iron bracers and an iron shoulder guard; iron-banded sack.
L5 (D): gold-trimmed dagger and a short cape with a coin fringe.

## Sapper (signature: the powder keg strapped on the back, fuse lit)
L1-2 (A): cloth smock, wooden keg tied with rope.
L3 (B): leather apron and a leather cap with goggles.
L4 (C): iron-banded keg and an iron shoulder guard.
L5 (D): gold-trimmed keg bands and a short scorched cape.

## Balloonist (signature: the round patched balloon and wicker basket, pilot leaning out with a bomb)
L1-2 (A): patched cloth balloon, wicker basket, cloth cap on the pilot.
L3 (B): leather straps on the balloon and a leather flying helmet.
L4 (C): iron-rimmed basket and an iron shoulder guard on the pilot.
L5 (D): gold-trimmed basket rim and a long pennant streaming from the balloon top.

## Wizard (signature: the tall staff with the flame orb)
L1-2 (A): plain cloth robe, rough wooden staff.
L3 (B): leather belt and bracers, and a wide-brimmed pointed hat.
L4 (C): iron-shod staff and an iron shoulder mantle.
L5 (D): gold-trimmed robe and a long cape with a star clasp.
