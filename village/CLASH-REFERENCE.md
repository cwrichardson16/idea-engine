# Clash of Clans home village: screen-by-screen UX reference (Town Hall 1 to 8)

What this is: a map of the screens, buttons and flows a Town Hall 1 to 8 player
sees in Clash of Clans, so Stonehaven can copy the UX patterns. It is written
in our own words from public sources. No art, screenshots or game text are
copied here, and none should be copied into the game. For how the systems work
(resources, loot maths, progression), see `../CLASH_REFERENCE.md`. This file
covers the screens: what is on them, where, and what a tap does.

Method: the replica-recon steps (sources, screen inventory, flows,
components), limited to public sources: the fandom wiki (read through its
`api.php?action=parse` wikitext endpoint), Supercell's own blog, and written
beginner guides. Researched 2026-11-30.

## Two layouts: classic and October 2026

Supercell overhauled the HUD on 8 October 2026 [S1][S2]. Almost every guide,
video and wiki page describing the Town Hall 1 to 8 experience shows the
**classic** layout (2017 to Sept 2026), and Stonehaven's HUD already follows
it. So this map describes the classic layout first and notes where the 2026
version differs. 2026 changes worth knowing:

- Bottom-left **Battle** button replaces Attack. It holds the battle menu, the
  Battle Log and Edit Army. A flaming-sword badge means revenge is available,
  and an eye badge means a live replay is running [S1][S2].
- Bottom-right **Build** button: one menu that lists everything you can build or
  upgrade, with tabs, a Recommended section, cost sorting and filters. Tapping
  a row pans the camera to that building and opens its upgrade confirm.
  Tapping a locked row pans to the building that gates it. The village stays
  visible behind the menu [S1].
- **Edit Layout** appears bottom-right only while the Build menu is open [S1][S2].
- **Shop** stays where it was but now holds only offers, gifts and special
  items, because buildings moved to Build [S1].
- **Profile** button, top-left: Town Hall level, XP bar, Settings, clan info and
  account switching [S1][S2].
- Shield moved next to the resource bars. An event tray (Event Hub, Inbox)
  opens by itself when the village loads and collapses with an arrow [S1][S2].

Confidence tags: **[K]** means the detail is the long-standing classic layout
from general knowledge of the game. No fetched public page states it
explicitly, so check it against a gameplay video before building to it.

## Sources

| key | source |
|---|---|
| S1 | Supercell blog, "We've revamped the Clash of Clans User Interface" (8 Oct 2026): https://supercell.com/en/games/clashofclans/blog/news/weve-revamped-the-clash-of-clans-user-interface/ |
| S2 | TrophyCoach, "Clash of Clans new UI 2026: where did my buttons go": https://trophycoach.com/clash-of-clans/guides/clash-of-clans-new-ui-2026-where-did-my-buttons-go |
| S3 | Gamezebo walkthrough (classic HUD positions): https://www.gamezebo.com/walkthroughs/clash-of-clans-walkthrough/ |
| S4 | TalkAndroid beginner's guide (HUD positions): https://www.talkandroid.com/15269-beginners-guide-to-clash-of-clans-2023/ |
| S5 | Pocket Gamer total beginner's guide: https://www.pocketgamer.com/clash-of-clans/total-beginners-guide-to-clash-of-clans |
| S6 | cocmap, Wall (row select, rotate, upgrade row): https://cocmap.com/coc/unit/buildings/wall-home-village |
| S7 | Supercell blog, ranked update (revenge from Defense Log): https://supercell.com/en/games/clashofclans/blog/release-notes/get-ready-for-ranked-update |
| W-shield | https://clashofclans.fandom.com/wiki/Shield |
| W-guard | https://clashofclans.fandom.com/wiki/Guard |
| W-gems | https://clashofclans.fandom.com/wiki/Gems |
| W-edit | https://clashofclans.fandom.com/wiki/Village_Edit_Mode |
| W-mp | https://clashofclans.fandom.com/wiki/Multiplayer_Battles |
| W-builder | https://clashofclans.fandom.com/wiki/Builder |
| W-hut | https://clashofclans.fandom.com/wiki/Builder%27s_Hut |
| W-mine | https://clashofclans.fandom.com/wiki/Gold_Mine/Home_Village |
| W-coll | https://clashofclans.fandom.com/wiki/Elixir_Collector/Home_Village |
| W-camp | https://clashofclans.fandom.com/wiki/Army_Camp/Home_Village |
| W-obst | https://clashofclans.fandom.com/wiki/Obstacles/Home_Village |
| W-wall | https://clashofclans.fandom.com/wiki/Wall/Home_Village |
| W-barr | https://clashofclans.fandom.com/wiki/Barracks |
| W-lab | https://clashofclans.fandom.com/wiki/Laboratory |
| W-spf | https://clashofclans.fandom.com/wiki/Spell_Factory |
| W-spc | https://clashofclans.fandom.com/wiki/Single_Player_Campaign |
| W-prof | https://clashofclans.fandom.com/wiki/Player_Profile |
| W-xp | https://clashofclans.fandom.com/wiki/Experience |
| W-clans | https://clashofclans.fandom.com/wiki/Clans |
| W-cc | https://clashofclans.fandom.com/wiki/Clan_Castle |
| W-removed | https://clashofclans.fandom.com/wiki/Removed_features |
| W-boat | https://clashofclans.fandom.com/wiki/Master_Builder%27s_Boat |
| W-magic | https://clashofclans.fandom.com/wiki/Magic_Items |
| W-flammy | https://clashofclans.fandom.com/wiki/Flammy%27s_Strategy_Guides/Total_Newbie_Guide |
| W-micah | https://clashofclans.fandom.com/wiki/Micah_Martins_4July%27s_Strategy_Guides/Newbie_Guide |
| W-azur | https://clashofclans.fandom.com/wiki/KingAzur%27s_Strategy_Guides/The_Clash_Guide_Bundle/Basics_of_Clash |
| W-gloss | https://clashofclans.fandom.com/wiki/Glossary/A-I |

## Screen inventory

| ID | screen | how you get there |
|---|---|---|
| S01 | Home village with HUD | app start, Return Home |
| S02 | Building info bar (selection) | tap a building |
| S03 | Info panel | Info button on S02 |
| S04 | Upgrade confirm dialog | Upgrade button on S02 |
| S05 | Finish-now / cancel confirm | gem button / cancel on S02 |
| S06 | Shop (tabbed) | Shop button, or "+" on a resource or builder bar |
| S07 | Placement mode | buy a building in S06 |
| S08 | Village Edit Mode (layout editor) | Layout button (TH3+) |
| S09 | Army / training screen | Army button, or Train on Barracks |
| S10 | Laboratory research | Research on Laboratory |
| S11 | Attack menu (single player map and Find a Match) | Attack button |
| S12 | Scouting and battle screen | Find a Match / a goblin level |
| S13 | Battle results | battle ends |
| S14 | Battle log (Defense / Attack tabs) | log button |
| S15 | Replay viewer | Replay in S14 |
| S16 | Builder menu | tap the builder counter |
| S17 | Profile | tap the XP badge |
| S18 | Settings | gear button |
| S19 | Clan / chat drawer | chat tab on the left edge |
| S20 | Tutorial overlay | first launch |

---

## 1. Home village HUD (S01)

Classic layout (what Stonehaven copies):

| element | position | what it shows | tap |
|---|---|---|---|
| XP level badge + name | top-left | experience level number in a blue star, player name, XP progress bar [S3][S5][W-xp] | tapping the bar shows current XP and how much the next level needs [W-xp]. Tapping the badge opens your Profile (S17) [W-prof] |
| Trophies | top-left, under the level [S3] | trophy count with league badge | opens leagues / leaderboard [K] |
| Builders | top-centre [S3][S4] | "free/total" builders, e.g. 1/2 | opens the Builder menu (S16): what each builder is doing plus suggested upgrades. Tapping a row pans the camera to that building, and repeated taps cycle through same-type buildings. A "+" goes to the Shop to buy another hut [W-builder][W-micah] |
| Shield | top-centre, right of builders [S3][W-flammy] | time left on the shield or guard, or "none" | opens a small panel: shield/guard time and a link to buy shields in the Shop [K]. A small info "i" on it explained the personal-break timer until that was removed in 2023 [W-guard] |
| Gold bar | top-right [S3] | amount, fill level, "Max: N" storage cap | "+" opens the Shop's Treasure/Resources tab to buy with gems [K] |
| Elixir bar | top-right, under Gold [S3] | same | same |
| Dark Elixir bar | top-right, appears at TH7 [W-micah] | same | same |
| Gems bar | top-right, bottom of the stack [S3] | gem count, no cap | "+" opens Treasure (buy gems) [W-gems] |
| Attack | bottom-left, large [S3] | crossed swords | opens the Attack menu (S11) [S3] |
| Army (helmet) | bottom-left, above Attack [K] | housing used / cap | opens the Army screen (S09) [K] |
| Shop | bottom-right, large [S3][S4] | cart / stall icon | opens the Shop (S06) [S3] |
| Settings gear | right edge, above the Shop [S4] | gear | opens Settings (S18) [S4] |
| Achievements | right edge [S3][S4] | character icon, badge when a reward is claimable | opens the achievements list, claim XP and gems [S3] |
| Layout editor | centre-left edge arrow, TH3+ [S4][W-edit] | arrow / pencil | opens Village Edit Mode (S08) [S4] |
| Chat / clan tab | left edge, half-hidden tab with an arrow [K] | unread count badge | slides the chat drawer in from the left (S19). Tap the tab again to close [K] |
| Battle log (mail) | left, under the trophies [K] | envelope / log icon, red badge with new defences | opens the Battle Log (S14) [K]. In 2026 it moved inside the Battle button [S1] |
| News / events | top-left or left, under the log [K] | newspaper, badge when there is news | opens the news and events feed, close with X [K]. In 2026 this became the event tray [S1] |
| Builder Base boat | in the world, on the shore (not a HUD button) | a boat at the edge of the map | after it is repaired, tapping it sails to the Builder Base. Out of scope for TH1 to 8 [W-boat] |
| Clan Castle | in the world | ruined until rebuilt (TH3) | tap to rebuild, then it holds the Clan button [W-clans][W-cc] |

Patterns worth copying:
- Every number on the HUD can be tapped and takes you to the place you change it.
- A red badge appears on a button only when there is something to act on (new defence, claimable reward, news) [S1].
- During placement, edit mode and battle, the HUD hides everything except what that mode needs [K].

## 2. Tapping a building (S02 to S05)

**Selection** (S02): the building gets a bright outline and bounces a little. Its name
and level show above it, and a row of round action buttons slides up from the
bottom-centre of the screen [K]. Tap empty ground or another building to close
it. Defences also show their range ring when selected, and in battle prep
tapping a defence shows the ranges of all buildings of that type [W-mp][W-hut].

Buttons in the bar (left to right), shown only when they apply [K]:

| button | on | what happens |
|---|---|---|
| Info (i) | every building | opens S03: a card with a 3D portrait of the building, a short description, a stats table (hitpoints, damage, range, capacity, production per hour), and a target / damage-type line. Close with X top-right [K]. Flammy's guide sends players to the Barracks' "i" to read a troop's favourite target [W-flammy] |
| Upgrade | every building not at max for this TH level | opens S04 |
| Collect (resource icon) | mines and collectors with something waiting | collects. One tap collects that resource from every collector [W-mine][W-coll] |
| Train troops | Barracks | opens S09 on the Train tab [K] |
| Research | Laboratory | opens S10 [K] |
| Brew spells | Spell Factory (TH5) | opens S09 on the Spells tab [K] |
| Boost (gem) | collectors level 5+ and Barracks / Spell Factory | spends gems for x2 speed for a set time [W-mine][W-coll][S5] |
| Clan | Clan Castle | opens the clan screen (S19) [W-clans] |
| Select row / Rotate / Upgrade row | Walls | see section 4 [S6] |
| Remove (cost) | obstacles (trees, rocks) | a free builder walks over and clears it for a small gold/elixir cost. Gives XP and sometimes gems. Can be cancelled with a full refund [W-obst][W-gems] |
| Finish now (gem price) | anything under construction | opens S05 |
| Cancel (X) | anything under construction | opens S05 cancel confirm |

**Upgrade confirm dialog** (S04) [K]: a centred modal over a dimmed village.
- Header: "Upgrade to level N?"
- Left side: the building at its next level.
- Right side: a stats table where each row (hitpoints, damage, capacity...)
  shows the current value plus the gain in green.
- Bottom: upgrade time and a big button with the cost in gold or elixir. The
  button is red when you can't afford it, and tapping it then offers to buy
  the missing amount with gems.
- If no builder is free, a prompt offers to finish the current job with gems.
- If the Town Hall is too low, the button is greyed out with "Upgrade Town Hall to level N".
- Close with X top-right or by tapping outside.

Upgrading a collector first auto-collects what it holds (lost if storage is
full) and stops its production during the upgrade [W-mine].

**Under construction look** [K, partly W-camp]:
- Wooden scaffolding or a fence ring wraps the building.
- A builder walks from his hut to the site and hammers on it, with dust puffs.
- A small timer bar floats above it showing time left. The bar replaces other
  status signs, such as the army camp's "full" sign [W-camp].
- The building keeps working during an upgrade except collectors. Army camps
  and the Laboratory keep working [W-camp][W-lab].
- When the job is done, the bar turns into a done badge or the building pops in
  its new form, and XP is awarded.

**Finish now** (S05): the gem button on a busy building shows the price.
Tapping it asks for confirmation ("Finish for N gems?") and then completes the
job instantly [W-gems][K]. **Cancel upgrade**: confirm dialog. It refunds 50%
of the cost (100% for obstacle removal) and frees the builder [W-obst].
Laboratory research cannot be cancelled [W-lab].

## 3. Shop (S06, S07)

Opened by the Shop button bottom-right [S3]. It is full-screen and slides up
over the village.
- Classic top-level page: a grid of big category tiles, which you tap to
  enter. Categories: **Treasure** (buy gems with money, resources with gems),
  **Resources** (collectors, storages, builder's hut), **Decorations**, **Army**
  (army camp, barracks, laboratory, spell factory), **Defences**, **Traps**,
  **Shields** (1/2/7-day shields and the 2-hour guard), and in later versions
  **Magic Items** / Trader [W-shield][W-guard][W-gems][S5][K].
- Close with X top-right. A back arrow returns to the categories [K].
- 2026: buildings moved out of the Shop into Build [S1].

**Card layout** inside a category [K]: horizontally scrolling cards. Each card has:
- a picture of the building,
- an "i" in the corner (opens its Info),
- the name,
- build time,
- "Built: x/y" (how many you have of how many this TH allows),
- the price as a resource icon and number.
If you can't afford it, the price turns red. Locked or maxed cards go grey and
say "Upgrade Town Hall to level N to unlock" (or "build more" when x = y).
Tapping a locked card shows a toast with the reason.

**Placing a bought building** (S07) [K, footprint colours confirmed in the Stonehaven code comments and W-edit trivia]:
- The Shop closes and the building appears as a ghost at a free spot near
  the screen centre. A grid shows under it, and its footprint is tinted green
  when it fits and red when it overlaps something or leaves the map.
- Drag the ghost to move it.
- A green check and a red X float right next to the ghost (not in a fixed
  HUD bar). The check is disabled while the footprint is red.
- Confirming spends the resources and starts building if it has a build
  time, sending a builder over.
- Walls stay in placement mode after each one so you can lay a line quickly,
  each new wall offered next to the last [K].
- Buildings don't rotate (they're square). Only walls and a few later buildings change direction [S6].

## 4. Moving buildings, edit mode, walls (S08)

- **Moving in the live village** [S3][K]: press on a building and drag. It lifts
  with a green/red footprint and drops when you let go on green. Moving is free
  and can be done at any time.
- **Village Edit Mode** (TH3+) [W-edit][S4]: a separate full-screen editor.
  - Layout slots: 1 at TH3, 2 at TH5, 3 at TH7 [W-edit].
  - Buildings can be removed into an inventory strip along the bottom, grouped
    by type and level with counts, then dragged back in [W-edit].
  - "Remove all" / "Move all" buttons, a walls-only view, a scout view of where
    attackers can spawn, and a photo mode [W-edit].
  - No upgrades and no Info button in this mode [W-edit].
  - Save, then Cancel / Exit, and the layout is also saved when the app closes [W-edit].
  - Obstacles can still be removed from inside edit mode [W-edit].
- **Walls** [S6][W-wall]:
  - Tapping a wall selects that one piece, with buttons for **Select Row**,
    Info and Upgrade.
  - Select Row grabs the longest connected straight run of walls.
  - With a row selected, **Rotate** (turns the row about the tapped piece) and
    **Upgrade row** (one price for the whole row) appear.
  - Upgrade row is hidden if the total cost is more than your storage cap. It
    offers gold only until every piece is level 5+ [W-wall].
  - Dragging a selected row moves it as one piece.
  - Edit mode also lets you place walls by dragging across tiles [K].

## 5. Army, training, lab, spells (S09, S10)

Classic Town Hall 1 to 8 era (timed training), which is the pattern to copy:
- **Army screen** (S09) [K]: opened from the Army button bottom-left or Train on
  a Barracks. Tabs along the top: **Army** (overview), **Train Troops**,
  **Brew Spells**, **Quick Train**.
  - Army tab: the current army as icons with counts, camp capacity "x/y" as a
    bar, spells "x/y", the Clan Castle troops, and a "Request" button.
  - Train tab: a grid of troop cards, each with a portrait, level pips, an "i"
    and its elixir cost. Locked troops are grey with "unlock at Barracks
    level N". Tap a card to add one to the queue (hold to add many).
  - The queue runs across the top, with a timer on the first troop and a red
    minus on each icon to take one out (full refund). There is a
    "Finish training: N gems" button.
  - The housing bar fills as you queue. Cards grey out when the next troop won't fit.
- Army camps show a "full" sign when at capacity [W-camp]. Trained troops walk
  from the barracks to a camp and idle round its campfire [W-barr].
- Current game: training is instant and free, and the army is a saved
  composition [W-barr]. Don't copy that for an early-game build. The timer is
  part of the classic loop.
- **Laboratory** (S10) [W-lab][K]: Research button on the Lab. A grid of troops and
  spells, each with its current level. Tap one to see its stats compared with
  the next level, plus cost (elixir) and time. Only one research at a time,
  research can't be cancelled, and it can be finished with gems. The Lab keeps
  researching while it is being upgraded. A label "Research" floats over the
  Lab when something can be started.
- **Spells** (Spell Factory, TH5) [W-spf][K]: same as the train tab, with spell
  capacity counted separately.

## 6. Attack flow (S11 to S13)

1. **Attack menu** (S11) [S3][W-spc][W-mp]: full screen.
   - Left half: the **single player map**, a parchment world map of goblin
     villages as numbered nodes along a path. Each node shows its best stars
     (0 to 3) and a lock until the previous one is done. Tapping a node opens
     a card with its loot and a play button. Single player attacks don't break
     your shield [S3].
   - Right half: **Find a Match** (multiplayer), with its gold cost under the
     button, which rises with TH level [W-mp]. If you have a shield, a warning
     asks you to confirm because attacking breaks it [W-flammy][W-azur].
   - Close with X.
2. **Searching**: a clouds screen while it looks for an opponent [W-gloss].
3. **Scouting** (S12) [W-mp]: the enemy village.
   - Top-left: the enemy's name and trophies, and the **available loot** (gold,
     elixir, DE) with what a win gains.
   - A 30-second scout countdown runs at the top.
   - **Next** (bottom-right, gold cost shown): pay to skip to another base.
   - **End Battle** (bottom-left): leave without penalty.
   - Tapping enemy buildings shows their level, the loot inside, and defence
     ranges.
4. **Battle** [W-mp][S3]:
   - The deploy bar runs along the bottom: one card per troop type with a
     count, and spells after troops. Tap a card to select it, then tap or hold
     on the ground to drop troops.
   - The no-deploy zone (red tint near buildings) flashes when you tap inside it.
   - The first drop starts the 3:00 battle timer at top-centre.
   - The stars earned (0 to 3) and the overall percent destroyed show
     bottom-right, with a star popping in at 50%, Town Hall and 100%.
   - Loot gained counts up top-left.
   - **End Battle** becomes **Surrender** (with a confirm) after the first
     deploy, and turns back into End Battle once you have a star.
   - A star is earned for 50% destroyed, one for the Town Hall, and one for 100%.
5. **Results** (S13) [W-mp][K]: banner reading Victory or Defeat with 0 to 3 stars,
   the percent destroyed, loot taken with the win bonus listed separately,
   trophies won or lost, and the troops used. One **Return Home** button
   (bottom-centre). Optional: watch the replay from here.

## 7. Battle log, revenge, replays, shields, guard (S14, S15)

- **Battle Log** (S14) [W-mp][S7][K]: a modal with tabs **Defense** and **Attack**.
  - Each row: the opponent's name, clan and level, time ago, stars and percent,
    loot lost or won, trophies, and the troops they used as small icons.
  - Buttons on each row: **Replay** (S15), **Revenge** (Defense tab only:
    attacks a snapshot of the attacker's base, available for 12 hours, not
    against a revenge attack) [W-mp], and **Share** (to clan chat).
  - A badge on the HUD log button counts unseen defences.
  - On login after being attacked, a "You were attacked" popup summarises the
    defence with a shortcut to the log [K].
- **Replay** (S15) [K]: plays the battle back. Controls are at the bottom:
  pause/play, speed x2/x4, and an exit X. The battle HUD (timer, stars, %) is
  shown read-only.
- **Shield** [W-shield]: a 3-day shield at the start. A raid that takes 30%+ of
  available loot gives an automatic shield. Shields can be bought for gems in
  the Shop (1, 2, 7 days, each with a cooldown). Attacking in multiplayer cuts
  shield time, single player doesn't, and you can dismiss it manually.
  Shown on the HUD as a timer [W-flammy].
- **Guard** [W-guard]: a short grace period after a shield ends (15 min) or after
  a weak defence. While on guard you can attack with no penalty. A 2-hour guard
  can be bought for a few gems once a day. The HUD shows it in the same slot as
  the shield, in a different colour [K].

## 8. Collecting resources, builders, gem speed-ups

- **Collectors** [W-mine][W-coll][S3][S4]:
  - When a collector has a useful amount waiting, a big gold or elixir icon in
    a bubble floats over it, and it shows a "full" look once it stops filling.
  - Tapping the bubble (or the building) flies the coins/drops to the HUD bar,
    and the number counts up with a sound.
  - Since 2017, one tap collects from all collectors of that type [W-coll].
  - The elixir collector's tank shows how full it is [W-coll].
  - If storage is full, a "Storage full" toast appears and the leftover stays
    in the collector [K].
  - The bar's "Max" shows the cap [K].
- **Builders** [W-builder][W-hut][S3]:
  - The HUD counter shows free/total, and 2 builders come from the tutorial.
  - Huts 3 to 5 cost gems in the Shop.
  - Idle builders wander around or sleep in their hut, and busy builders hammer on the site.
  - With no free builder, starting a job offers "finish the current job for N gems".
- **Gem speed-ups** [W-gems]:
  - Finish a build, an upgrade, research or training.
  - Buy missing resources at the confirm step.
  - Boost collectors (x2 for a day, level 5+) and barracks.
  - Buy shields and guard.
  - Gems come from clearing obstacles, achievements and the gem box [W-gems][W-micah].

## 9. First-time tutorial (S20)

Big arrows point at what to tap, and the rest of the UI is dimmed [W-flammy].
The order below is reconstructed from the wiki facts cited on each step. It is
medium confidence, and the tutorial has been revised over the years.

1. The village starts with a Town Hall, a Gold Mine, one Builder's Hut and an
   Army Camp [W-mine][W-hut].
2. A short story beat: goblins attack. The player is told to place a Cannon from the Shop, dragging it into place. Source: the Supercheats tutorial walkthrough, https://www.supercheats.com/clash-of-clans/walkthrough/tutorial. The page itself returned 403, so this comes from its search-result snippet only.
3. The player is walked through building or upgrading economy buildings
   (an elixir collector and storage), and told to speed one up with gems.
   Guides say this gem spend is optional [W-flammy][W-micah].
4. The player builds a Barracks, trains troops and opens the Attack menu.
5. Payback, the first single player level, is a tutorial battle with gifted
   Wizards. Only one is needed and the rest are kept [W-spc].
6. Goblin Forest, the second level, is also part of the tutorial [W-spc].
7. The player buys the second Builder's Hut with starting gems [W-hut].
8. The player names the village [W-flammy].
9. The tutorial ends with a 3-day shield, 2 builders, Town Hall 1 to 2 and some
   gems left [W-shield][W-azur][W-gems].

Pattern worth copying: the tutorial runs the whole loop once (build, speed up,
train, raid, spend) within about 3 minutes. It hands out a free army so the
first raid can't fail, and it ends on a choice the player makes (the name).

## 10. Profile and settings (S17, S18), brief

- **Profile** [W-prof]: opened by tapping the XP badge, or any player's name in a log or clan list.
  - Shows name, level, player tag with share/copy, trophies, best trophies,
    league, war stars, troops donated and received, and the clan.
  - Achievements are listed below.
  - Toggles: clan invites on/off, war preference (green = in, red = out).
  - Another player's profile shows "Invite to clan" and "Add friend" instead.
- **Settings** [S4][S2][K]:
  - A modal with toggles for music, sound, notifications and language.
  - Account: Supercell ID connect or switch, with device-link codes.
  - Help and Support, plus links to privacy, terms and credits.
  - Close with X. In 2026 it lives inside Profile [S1].
- **Chat / clan drawer** (S19) [W-clans][W-gloss][W-removed]:
  - A drawer slides in from the left edge and shows the last 100 clan messages.
  - Donation requests appear as cards with a Donate button.
  - Tabs for Clan, Search clans and My Profile.
  - Global chat was removed for safety reasons [W-removed].
  - Before the Clan Castle is rebuilt (TH3), the drawer explains that it has to be rebuilt first.

## Components (for replica-design)

| component | variants / states | used on |
|---|---|---|
| Resource bar | gold / elixir / DE / gems. Fill level, "Max" label, "+" button, pulse when it changes, red flash when you can't afford | S01, S06, S12 |
| Counter chip | builders, shield/guard, army housing | S01 |
| Corner action button | large (Attack, Shop), small (log, army, settings, layout). Red badge with a count | S01 |
| Edge drawer tab | chat. Badge with unread count | S01 |
| Selection action bar | 1 to 5 round buttons, each with an optional price label | S02 |
| Modal card | title, X top-right, dimmed backdrop, tabs | S03, S04, S09, S10, S14, S17, S18 |
| Price button | resource icon + amount. Red when unaffordable, grey when locked | S04, S06, S09, S10 |
| Shop card | picture, name, time, built x/y, price, locked reason, "i" | S06 |
| Placement ghost | green / red footprint, check / X floating beside it | S07, S08 |
| Floating bubble | collect icon, full sign, timer bar, "Research" or "Upgrade" hint label | S01 |
| Deploy card | troop portrait, count, selected outline, empty state | S12 |
| Star row | 0 to 3 stars with a pop animation | S11, S12, S13, S14 |
| Toast | single line, top-centre, fades out | everywhere |
| Tutorial arrow + dim mask | the arrow points at one control, everything else is blocked | S20 |

## Flows (happy-path tap counts)

- F01 Build: Shop > category > card > drag > check = **5 taps**.
- F02 Upgrade: tap building > Upgrade > confirm = **3 taps**.
- F03 Collect: tap the bubble = **1 tap**, which collects every collector of that type.
- F04 Train: Army > Train tab > tap card (x n) > close = **3 + n taps**.
- F05 Raid: Attack > Find a Match > (Next...) > deploy > Return Home.
- F06 Revenge: log > Defense > Revenge > deploy > Return Home.
- F07 Finish with gems: tap building > gem button > confirm = **3 taps**.

---

## Stonehaven today vs Clash

Read from `village/app.contract` as it stands in the working tree, plus the
command list in `village/logic/src/lib.rs` (look only, nothing edited).
Stonehaven's names: Keep = Town Hall, masons = builders, grain = elixir,
crowns = gems, Mint / Farm = gold mine / elixir collector, Muster Ground =
army camp, Ballista / Watchtower = cannon / archer tower, Rival strongholds =
goblin map. Knowledge is a Stonehaven-only currency from Anki study.

Key: **Has** = works. **Placeholder** = the button exists but shows a "coming
soon" note or a fixed value. **Lacks** = not there.

### 1. HUD

| Clash element | Stonehaven | notes |
|---|---|---|
| XP level badge + bar, tap for XP | Lacks | the top-left ring shows the **Keep level**, not XP. Tapping it shows a note "Your Keep is level N" |
| Player name | Has (static) | "My village" bar, hidden on narrow screens. Not editable |
| Trophies | Has (display) | trophy tile with a count. Tapping does nothing |
| Builders free/total | Has | masons chip top-centre. No tap action (no builder menu, no "+") |
| Shield timer | Placeholder | shows a fixed "0" ("Shield: none"). No PvP yet |
| Guard | Lacks | |
| Resource bars | Has | gold, grain, crowns, knowledge top-right, with a fill level |
| Storage cap shown | Partly | fill shows fullness, but there is no "Max: N" number on the bar (the cap exists in the data) |
| "+" on bars (buy with gems) | Lacks | |
| Attack button bottom-left | Has | opens Rival strongholds |
| Army button above Attack | Has | opens the Army panel (or a note "Build a Barracks first") |
| Battle log button | Placeholder | "The battle log is coming soon." |
| Shop bottom-right | Has | |
| Settings | Has (as account) | gear-position button opens cloud save, restore code, and a bug report form. No sound/music/language toggles |
| Edit layout | Placeholder | button shows a hint "Press and drag any building to move it". There is no editor |
| Chat / clan drawer | Lacks | the left-edge drawer tab exists but opens **Study** (Anki) instead. Same pattern, different content |
| News / events | Lacks | |
| Achievements | Lacks | |
| Builder Base boat | Lacks | out of scope |
| Profile screen | Lacks | |
| Red notification badges | Partly | only the study streak and power-hour badges on the Study tab |

### 2. Tapping a building

| Clash element | Stonehaven | notes |
|---|---|---|
| Selection with action bar | Has | a panel with name and level and buttons, plus Close |
| Info button / stats card | Lacks | |
| Upgrade button with cost and time | Has | shows cost, resource and time, or the blocking reason |
| Upgrade **confirm dialog** (stats before/after) | Lacks | one tap starts the upgrade straight away, with no preview of what improves |
| Collect | Has | button plus "Ready to collect: N" |
| Train / Research / Brew on building | Partly | training is reached from the HUD Army button, not from the Barracks bar. No research or spells |
| Boost (gems) | Lacks | |
| Remove obstacle | Lacks | trees and rocks are scenery only, so there are no obstacles to clear |
| Under-construction look | Has | yellow scaffold cap while builders work, timer "N left" in the panel |
| Floating timer bar over the building | Lacks (not seen) | the timer shows only in the selection panel |
| Builder walking to the site | Lacks (not seen) | |
| Finish now with gems | Has | "Finish · crowns N". Also "Finish · knowledge N" (Stonehaven-only) |
| Finish-now **confirm** | Lacks | spends straight away (a mis-tap guard exists only right after placing) |
| Cancel upgrade (50% refund) | Lacks | |

### 3. Shop

| Clash element | Stonehaven | notes |
|---|---|---|
| Category tabs | Lacks | one flat list |
| Card: name, cost, time, x/y built | Has | "(owned/max)", cost and time |
| Card: picture | Partly | resource icon only, no building picture |
| Locked "requires Town Hall N" | Has | the reason text replaces the cost, and the card goes grey |
| Info "i" on card | Lacks | |
| Treasure / buy resources / shields | Lacks | |
| Placement: green/red footprint | Has | |
| Placement: confirm / cancel | Has | Place / Cancel in a fixed panel (Clash floats them beside the ghost). The reason is shown when blocked |
| Drag the ghost | Partly | tap the ground to move the ghost. Dragging works for existing buildings |

### 4. Moving and edit mode

| Clash element | Stonehaven | notes |
|---|---|---|
| Press-and-drag to move in the live village | Has | |
| Village Edit Mode / saved layouts | Lacks | the button is only a hint |
| Walls (place line, select row, rotate, upgrade row) | Lacks | no wall building type |

### 5. Army

| Clash element | Stonehaven | notes |
|---|---|---|
| Army overview with capacity x/y | Has | "Army · N of M spaces used" |
| Train grid with cost, time, housing | Has | list rows rather than a portrait grid, with a reason when locked |
| Training queue with timer | Has | "Training X · time · N queued" |
| Remove from queue (refund) | Has | cancels the first item only |
| Finish training with gems | Lacks | |
| Camp "full" sign / troops idling at camp | Unknown / not seen | |
| Laboratory research | Lacks | |
| Spells | Lacks | |
| Clan Castle troops | Lacks | |

### 6. Attack

| Clash element | Stonehaven | notes |
|---|---|---|
| Attack menu: single player map | Has (as a list) | "Rival strongholds": name, best stars, defences, lock reason. A list, not a map |
| Multiplayer find match with cost | Lacks | |
| Scouting phase, Next, End Battle before deploy | Lacks | goes straight to the battle |
| Available loot | Has | "Available: N gold · N grain" |
| Troop deploy bar | Has | buttons with counts, selected state |
| Battle timer | Has | |
| Stars and percent | Has | |
| Loot gained counter | Has | |
| End Battle / Surrender | Partly | Surrender only (no confirm, no switch back to End Battle after a star) |
| Results screen | Has | Victory or Defeat, stars, %, loot, troops used, Home button |
| Trophies won/lost on results | Lacks | |

### 7. Logs, shields

| Clash element | Stonehaven | notes |
|---|---|---|
| Battle / defence log | Placeholder | "coming soon" |
| Revenge | Lacks | |
| Replays | Lacks | |
| Shield / guard | Placeholder | fixed "0". Nobody can attack you yet |

### 8. Collecting and builders

| Clash element | Stonehaven | notes |
|---|---|---|
| Floating "ready" bubble over collectors | Has | glowing bubble when there's plenty to collect |
| One tap collects every collector of that type | Partly | a `collectall` command exists. Tapping a building collects that one |
| Coins fly to the HUD bar | Unknown / not seen | |
| "Storage full" feedback | Unknown | |
| Builder menu (what each is doing, suggestions) | Lacks | |
| Buy more builders | Partly | Mason's Lodge is in the Shop |

### 9 and 10. Tutorial, profile, settings

| Clash element | Stonehaven | notes |
|---|---|---|
| Guided first-time tutorial | Lacks | there are only one-off notes, such as "Build a Barracks from the Shop" |
| Profile screen | Lacks | |
| Settings: sound, music, language, notifications | Lacks | |
| Account / device link | Has | restore code to move a village between devices, bug report |
