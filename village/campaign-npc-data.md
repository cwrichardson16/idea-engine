# Clash campaign (goblin) maps 1-42: exact building, wall and trap data

Pulled 2026-12-02 from Supercell's own NPC level files, as bundled by open-source private-server projects. Research notes only. This is Supercell's game data, so it is for reference: do not copy it into Stonehaven.

## Sources
- **Level files (main source):** github.com/Mimi8298/Supercell.Magic, `www/data/level/tutorial_npc.json`, `tutorial_npc2.json`, `npc1.json` to `npc40.json`. Commit `277245bc0c78bc01686685c00a681d1b66472229`. This is a 9.256.x server from 2019. **Repo license: none declared.**
- **Cross-check:** github.com/ClashersRepublic/Cerberus, `src/MAGIC/Gamefiles/level/` (commit `9194144d5bc114853a7ac0a851045d55f1e1bb7e`, license NOASSERTION). All 42 maps have identical building, wall and trap lists (data ID plus level) **except map 1**. Details are under map 1 below.
- **ID-to-name decoding and campaign order:** github.com/milanmaldini/Clashofclans-Crack, `9.105.9/buildings.csv`, `traps.csv`, `npcs.csv`, `texts.csv` (commit `424d6163b1345fdf4e51e18febe2ae820fdf274f`, no license). In `npcs.csv`, TutorialNPC is `tutorial_npc.json` ("Payback"), TutorialNPC2 is `tutorial_npc2.json` ("Goblin Forest"), and NPCn is `npcn.json`. So campaign **map N = npc(N-2).json** for N >= 3. Map names come from `texts.csv` (TID_NPC*). Loot figures also come from `npcs.csv` 9.105.9.
- Not useful: developers-hub-org/clash-of-clans-clone (MIT) has no NPC level data. The `level/NPC/level*.json` files in skyprolk/Clash-Of-SL (CC0) are bot player bases, not the campaign.

## How to read the tables
- Levels are 1-based in-game levels. The JSON stores `lvl` 0-based, so 1 was added.
- The Goblin Hall uses the normal Town Hall data ID (1000001). Its level is the Town Hall level the goblin skin is drawn on.
- Internal names were swapped for in-game names: Worker Building = Builder's Hut, Elixir Pump = Elixir Collector, Mine = Bomb, Ejector = Spring Trap, Halloweenbomb = Pumpkin Bomb, Halloweenskels = Skeleton Trap, SantaTrap = Santa Strike, Ancient Artillery = Eagle Artillery.
- Every data ID decoded, with no unknown IDs. This is data from around 2017-2019. Supercell has since reworked the goblin maps, so today's maps may differ.
- Wall counts are exact piece counts. They are much higher than the counts estimated from screenshots in levels.md / CLASH-CAMPAIGN notes.
- Map 1 caveat: in Supercell.Magic (9.256), Payback has an **Eagle Artillery L2 with ammo 999999**. In Cerberus (an older version) it has a **Cannon L1** at that spot. The wiki's "strange tiny cannon" matches the Cannon. Everything else in map 1 is the same in both.
- Seasonal traps (Pumpkin Bomb, Skeleton Trap, Santa Strike) really are in some of the maps. Both sources agree on them.

### Map 1: Payback  (`tutorial_npc.json`; loot 500 gold / 500 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Eagle Artillery | building | 2 | 1 |
| Goblin Hall (Town Hall data) | building | 1 | 1 |

Totals: 2 buildings, 0 wall pieces, 0 traps, 12 obstacles. (Older Cerberus copy: Cannon L1 instead of the Eagle Artillery.)

### Map 2: Goblin Forest  (`tutorial_npc2.json`; loot 500 gold / 500 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Archer Tower | building | 1 | 1 |
| Goblin Hut | building | 1 | 1 |
| Goblin Hall (Town Hall data) | building | 1 | 1 |
| Wall | wall | 1 | 14 |

Totals: 3 buildings, 14 wall pieces, 0 traps, 10 obstacles.

### Map 3: Goblin Outpost  (`npc1.json`; loot 1,000 gold / 1,500 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Cannon | building | 1 | 2 |
| Goblin Hut | building | 1 | 1 |
| Goblin Hall (Town Hall data) | building | 1 | 1 |
| Wall | wall | 1 | 51 |
| Wall | wall | 2 | 15 |
| Bomb | trap | 1 | 1 |

Totals: 4 buildings, 66 wall pieces, 1 traps, 89 obstacles.

### Map 4: Rocky Fort  (`npc2.json`; loot 1,000 gold / 1,500 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Cannon | building | 1 | 2 |
| Cannon | building | 2 | 1 |
| Goblin Hut | building | 1 | 2 |
| Goblin Hall (Town Hall data) | building | 1 | 1 |
| Wall | wall | 1 | 13 |
| Wall | wall | 2 | 39 |
| Wall | wall | 3 | 26 |
| Bomb | trap | 1 | 1 |

Totals: 6 buildings, 78 wall pieces, 1 traps, 93 obstacles.

### Map 5: Goblin Gauntlet  (`npc3.json`; loot 1,000 gold / 1,500 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Cannon | building | 1 | 2 |
| Goblin Hut | building | 1 | 3 |
| Goblin Hall (Town Hall data) | building | 1 | 1 |
| Wall | wall | 1 | 62 |
| Bomb | trap | 1 | 2 |

Totals: 6 buildings, 62 wall pieces, 2 traps, 83 obstacles.

### Map 6: Cannonball Run  (`npc4.json`; loot 1,000 gold / 1,500 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Cannon | building | 1 | 3 |
| Goblin Hut | building | 1 | 3 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Wall | wall | 1 | 70 |
| Wall | wall | 2 | 1 |
| Wall | wall | 4 | 1 |
| Bomb | trap | 1 | 2 |

Totals: 7 buildings, 72 wall pieces, 2 traps, 85 obstacles.

### Map 7: Two Smoking Barrels  (`npc5.json`; loot 1,500 gold / 2,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Cannon | building | 1 | 1 |
| Cannon | building | 4 | 1 |
| Goblin Hut | building | 1 | 4 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Wall | wall | 1 | 75 |
| Wall | wall | 2 | 22 |
| Bomb | trap | 1 | 4 |

Totals: 7 buildings, 97 wall pieces, 4 traps, 82 obstacles.

### Map 8: Gold Rush  (`npc6.json`; loot 6,000 gold / 2,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Cannon | building | 1 | 2 |
| Cannon | building | 2 | 2 |
| Goblin Hut | building | 1 | 2 |
| Gold Storage | building | 1 | 1 |
| Gold Storage | building | 2 | 1 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Wall | wall | 1 | 56 |
| Wall | wall | 2 | 4 |
| Wall | wall | 3 | 26 |
| Wall | wall | 5 | 7 |
| Bomb | trap | 1 | 2 |

Totals: 9 buildings, 93 wall pieces, 2 traps, 92 obstacles.

### Map 9: Maginot Line  (`npc7.json`; loot 4,000 gold / 4,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Cannon | building | 2 | 2 |
| Elixir Storage | building | 1 | 2 |
| Goblin Hut | building | 1 | 4 |
| Gold Storage | building | 1 | 2 |
| Mortar | building | 1 | 1 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Wall | wall | 1 | 11 |
| Bomb | trap | 1 | 14 |

Totals: 12 buildings, 11 wall pieces, 14 traps, 98 obstacles.

### Map 10: Rat Valley  (`npc8.json`; loot 2,000 gold / 6,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Cannon | building | 2 | 2 |
| Cannon | building | 3 | 1 |
| Elixir Storage | building | 3 | 1 |
| Goblin Hut | building | 1 | 2 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Wall | wall | 2 | 34 |
| Wall | wall | 3 | 28 |
| Pumpkin Bomb | trap | 1 | 1 |
| Bomb | trap | 1 | 25 |

Totals: 7 buildings, 62 wall pieces, 26 traps, 111 obstacles.

### Map 11: Brute Force  (`npc9.json`; loot 4,000 gold / 10,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Cannon | building | 5 | 2 |
| Elixir Storage | building | 3 | 2 |
| Goblin Hut | building | 1 | 6 |
| Gold Storage | building | 1 | 2 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Wall | wall | 1 | 109 |
| Wall | wall | 2 | 8 |
| Wall | wall | 3 | 2 |
| Pumpkin Bomb | trap | 1 | 2 |
| Bomb | trap | 1 | 4 |

Totals: 13 buildings, 119 wall pieces, 6 traps, 93 obstacles.

### Map 12: Gobbotown  (`npc10.json`; loot 12,000 gold / 2,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Cannon | building | 4 | 6 |
| Goblin Hut | building | 1 | 15 |
| Gold Storage | building | 3 | 4 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Wall | wall | 1 | 84 |
| Wall | wall | 2 | 8 |
| Wall | wall | 5 | 8 |
| Bomb | trap | 1 | 2 |

Totals: 26 buildings, 100 wall pieces, 2 traps, 87 obstacles.

### Map 13: M is for Mortar  (`npc11.json`; loot 8,000 gold / 8,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Cannon | building | 4 | 4 |
| Elixir Storage | building | 3 | 2 |
| Goblin Hut | building | 1 | 14 |
| Gold Storage | building | 3 | 2 |
| Mortar | building | 1 | 2 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Wall | wall | 1 | 126 |
| Wall | wall | 2 | 8 |
| Spring Trap | trap | 1 | 3 |
| Bomb | trap | 1 | 2 |

Totals: 25 buildings, 134 wall pieces, 5 traps, 87 obstacles.

### Map 14: Megablaster  (`npc12.json`; loot 8,000 gold / 8,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 1 | 1 |
| Cannon | building | 4 | 2 |
| Cannon | building | 9 | 1 |
| Goblin Hut | building | 1 | 4 |
| Gold Storage | building | 4 | 2 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Wall | wall | 1 | 108 |
| Wall | wall | 2 | 15 |
| Spring Trap | trap | 1 | 2 |
| Bomb | trap | 1 | 9 |

Totals: 11 buildings, 123 wall pieces, 11 traps, 86 obstacles.

### Map 15: Immovable Object  (`npc13.json`; loot 10,000 gold / 10,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 1 | 1 |
| Cannon | building | 8 | 2 |
| Elixir Storage | building | 4 | 1 |
| Goblin Hut | building | 1 | 4 |
| Gold Storage | building | 4 | 1 |
| Mortar | building | 1 | 1 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Wall | wall | 1 | 80 |
| Wall | wall | 2 | 30 |
| Spring Trap | trap | 1 | 5 |
| Bomb | trap | 1 | 6 |

Totals: 11 buildings, 110 wall pieces, 11 traps, 92 obstacles.

### Map 16: Fort Knobs  (`npc14.json`; loot 15,000 gold / 15,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 6 | 2 |
| Cannon | building | 7 | 4 |
| Elixir Storage | building | 3 | 2 |
| Gold Storage | building | 3 | 2 |
| Mortar | building | 1 | 2 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Builder's Hut | building | 1 | 2 |
| Wall | wall | 1 | 78 |
| Wall | wall | 2 | 18 |
| Spring Trap | trap | 1 | 4 |
| Bomb | trap | 1 | 2 |

Totals: 15 buildings, 96 wall pieces, 6 traps, 92 obstacles.

### Map 17: Watchtower  (`npc15.json`; loot 10,000 gold / 12,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Archer Tower | building | 10 | 1 |
| Cannon | building | 6 | 2 |
| Cannon | building | 7 | 1 |
| Elixir Storage | building | 4 | 2 |
| Goblin Hut | building | 1 | 2 |
| Gold Storage | building | 3 | 2 |
| Goblin Hall (Town Hall data) | building | 3 | 1 |
| Wall | wall | 1 | 43 |
| Wall | wall | 2 | 13 |
| Wall | wall | 3 | 17 |
| Spring Trap | trap | 1 | 1 |

Totals: 11 buildings, 73 wall pieces, 1 traps, 84 obstacles.

### Map 18: Fool's Gold  (`npc16.json`; loot 20,000 gold / 6,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 2 | 2 |
| Archer Tower | building | 5 | 2 |
| Cannon | building | 4 | 3 |
| Elixir Storage | building | 2 | 2 |
| Goblin Hut | building | 1 | 2 |
| Gold Storage | building | 4 | 3 |
| Mortar | building | 2 | 2 |
| Mortar | building | 4 | 1 |
| Goblin Hall (Town Hall data) | building | 4 | 1 |
| Wall | wall | 1 | 153 |
| Wall | wall | 5 | 5 |
| Spring Trap | trap | 1 | 3 |
| Skeleton Trap | trap | 1 | 2 |
| Bomb | trap | 1 | 13 |

Totals: 18 buildings, 158 wall pieces, 18 traps, 84 obstacles.

### Map 19: Thoroughfare  (`npc17.json`; loot 15,000 gold / 15,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 6 | 2 |
| Archer Tower | building | 7 | 3 |
| Cannon | building | 6 | 4 |
| Elixir Storage | building | 4 | 2 |
| Goblin Hut | building | 1 | 2 |
| Gold Storage | building | 4 | 2 |
| Mortar | building | 3 | 1 |
| Goblin Hall (Town Hall data) | building | 4 | 1 |
| Wall | wall | 1 | 107 |
| Wall | wall | 2 | 32 |
| Spring Trap | trap | 1 | 2 |
| Bomb | trap | 1 | 10 |

Totals: 17 buildings, 139 wall pieces, 12 traps, 83 obstacles.

### Map 20: Bouncy Castle  (`npc18.json`; loot 17,000 gold / 17,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Archer Tower | building | 6 | 2 |
| Cannon | building | 6 | 3 |
| Elixir Storage | building | 4 | 2 |
| Goblin Hut | building | 1 | 3 |
| Gold Storage | building | 5 | 1 |
| Mortar | building | 2 | 2 |
| Goblin Hall (Town Hall data) | building | 4 | 1 |
| Wall | wall | 3 | 101 |
| Spring Trap | trap | 1 | 6 |
| Pumpkin Bomb | trap | 1 | 3 |
| Bomb | trap | 1 | 6 |

Totals: 14 buildings, 101 wall pieces, 15 traps, 90 obstacles.

### Map 21: Fikova  (`npc19.json`; loot 20,000 gold / 20,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 3 | 4 |
| Cannon | building | 7 | 2 |
| Elixir Storage | building | 5 | 2 |
| Goblin Hut | building | 1 | 4 |
| Gold Storage | building | 5 | 2 |
| Mortar | building | 3 | 2 |
| Mortar | building | 4 | 1 |
| Goblin Hall (Town Hall data) | building | 4 | 1 |
| Wall | wall | 1 | 29 |
| Spring Trap | trap | 1 | 6 |
| Bomb | trap | 1 | 28 |

Totals: 18 buildings, 29 wall pieces, 34 traps, 115 obstacles.

### Map 22: Gobbo Campus  (`npc20.json`; loot 25,000 gold / 25,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 4 | 2 |
| Archer Tower | building | 7 | 3 |
| Cannon | building | 7 | 2 |
| Elixir Storage | building | 5 | 2 |
| Goblin Hut | building | 1 | 8 |
| Gold Storage | building | 5 | 2 |
| Mortar | building | 4 | 1 |
| Goblin Hall (Town Hall data) | building | 4 | 1 |
| Wall | wall | 2 | 98 |
| Wall | wall | 3 | 1 |
| Spring Trap | trap | 1 | 4 |
| Bomb | trap | 1 | 4 |

Totals: 21 buildings, 99 wall pieces, 8 traps, 85 obstacles.

### Map 23: Danny Boy  (`npc21.json`; loot 30,000 gold / 30,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 3 | 1 |
| Archer Tower | building | 7 | 4 |
| Cannon | building | 9 | 4 |
| Elixir Storage | building | 6 | 1 |
| Gold Storage | building | 2 | 1 |
| Gold Storage | building | 6 | 1 |
| Mortar | building | 3 | 1 |
| Goblin Hall (Town Hall data) | building | 4 | 1 |
| Wall | wall | 2 | 94 |
| Spring Trap | trap | 1 | 2 |
| Bomb | trap | 1 | 4 |

Totals: 14 buildings, 94 wall pieces, 6 traps, 83 obstacles.

### Map 24: Ommahha Beech  (`npc22.json`; loot 35,000 gold / 35,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 3 | 2 |
| Archer Tower | building | 8 | 4 |
| Cannon | building | 6 | 2 |
| Elixir Storage | building | 6 | 1 |
| Goblin Hut | building | 1 | 4 |
| Gold Storage | building | 6 | 1 |
| Mortar | building | 3 | 2 |
| Goblin Hall (Town Hall data) | building | 4 | 1 |
| Wall | wall | 3 | 79 |
| Spring Trap | trap | 1 | 2 |
| Bomb | trap | 1 | 13 |

Totals: 17 buildings, 79 wall pieces, 15 traps, 85 obstacles.

### Map 25: Walls of Steel  (`npc23.json`; loot 40,000 gold / 40,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Archer Tower | building | 8 | 2 |
| Cannon | building | 8 | 4 |
| Elixir Storage | building | 5 | 3 |
| Goblin Hut | building | 1 | 6 |
| Gold Storage | building | 5 | 3 |
| Mortar | building | 5 | 2 |
| Goblin Hall (Town Hall data) | building | 5 | 1 |
| Wall | wall | 4 | 57 |
| Spring Trap | trap | 1 | 11 |
| Bomb | trap | 1 | 21 |

Totals: 21 buildings, 57 wall pieces, 32 traps, 80 obstacles.

### Map 26: Sicilian Defense  (`npc24.json`; loot 45,000 gold / 45,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Archer Tower | building | 5 | 2 |
| Archer Tower | building | 9 | 1 |
| Cannon | building | 7 | 4 |
| Elixir Storage | building | 5 | 2 |
| Goblin Hut | building | 1 | 4 |
| Gold Storage | building | 5 | 2 |
| Goblin Hall (Town Hall data) | building | 4 | 1 |
| Wall | wall | 3 | 104 |
| Spring Trap | trap | 1 | 14 |
| Bomb | trap | 1 | 8 |

Totals: 16 buildings, 104 wall pieces, 22 traps, 80 obstacles.

### Map 27: Obsidian Tower  (`npc25.json`; loot 20,000 gold / 80,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 5 | 1 |
| Air Defense | building | 6 | 1 |
| Archer Tower | building | 8 | 4 |
| Elixir Storage | building | 7 | 2 |
| Goblin Hut | building | 1 | 2 |
| Gold Storage | building | 3 | 1 |
| Gold Storage | building | 5 | 1 |
| Goblin Hall (Town Hall data) | building | 4 | 1 |
| Wizard Tower | building | 2 | 2 |
| Wall | wall | 4 | 119 |
| Spring Trap | trap | 1 | 4 |
| Skeleton Trap | trap | 3 | 5 |
| Bomb | trap | 1 | 4 |

Totals: 15 buildings, 119 wall pieces, 13 traps, 80 obstacles.

### Map 28: Arrow Head  (`npc26.json`; loot 60,000 gold / 60,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 4 | 1 |
| Archer Tower | building | 8 | 4 |
| Cannon | building | 9 | 4 |
| Elixir Storage | building | 5 | 2 |
| Gold Storage | building | 5 | 2 |
| Mortar | building | 4 | 2 |
| Mortar | building | 5 | 1 |
| Tesla Tower | building | 1 | 2 |
| Goblin Hall (Town Hall data) | building | 4 | 1 |
| Wall | wall | 4 | 94 |

Totals: 19 buildings, 94 wall pieces, 0 traps, 88 obstacles.

### Map 29: Red Carpet  (`npc27.json`; loot 70,000 gold / 70,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 5 | 1 |
| Archer Tower | building | 6 | 2 |
| Cannon | building | 8 | 2 |
| Elixir Storage | building | 6 | 2 |
| Goblin Hut | building | 1 | 3 |
| Gold Storage | building | 6 | 2 |
| Mortar | building | 5 | 2 |
| Goblin Hall (Town Hall data) | building | 4 | 1 |
| Wizard Tower | building | 3 | 2 |
| Wall | wall | 4 | 67 |
| Bomb | trap | 1 | 8 |

Totals: 17 buildings, 67 wall pieces, 8 traps, 79 obstacles.

### Map 30: Natural Defense  (`npc28.json`; loot 150,000 gold / 2,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 5 | 1 |
| Cannon | building | 2 | 1 |
| Cannon | building | 6 | 4 |
| Goblin Hut | building | 1 | 10 |
| Gold Storage | building | 8 | 1 |
| Tesla Tower | building | 1 | 2 |
| Tesla Tower | building | 2 | 2 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Wall | wall | 4 | 118 |
| Wall | wall | 5 | 16 |
| Spring Trap | trap | 1 | 2 |
| Bomb | trap | 1 | 4 |

Totals: 22 buildings, 134 wall pieces, 6 traps, 77 obstacles.

### Map 31: Steel Gauntlet  (`npc29.json`; loot 80,000 gold / 80,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 3 | 2 |
| Archer Tower | building | 7 | 2 |
| Cannon | building | 8 | 4 |
| Elixir Storage | building | 7 | 2 |
| Goblin Hut | building | 1 | 2 |
| Gold Storage | building | 7 | 2 |
| Mortar | building | 3 | 2 |
| Goblin Hall (Town Hall data) | building | 4 | 1 |
| Wall | wall | 4 | 171 |
| Spring Trap | trap | 1 | 3 |
| Bomb | trap | 1 | 30 |

Totals: 17 buildings, 171 wall pieces, 33 traps, 87 obstacles.

### Map 32: Queen's Gambit  (`npc30.json`; loot 90,000 gold / 90,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 5 | 2 |
| Archer Tower | building | 7 | 2 |
| Archer Tower | building | 8 | 2 |
| Cannon | building | 8 | 2 |
| Elixir Storage | building | 6 | 2 |
| Goblin Hut | building | 1 | 6 |
| Gold Storage | building | 6 | 2 |
| Mortar | building | 4 | 1 |
| Goblin Hall (Town Hall data) | building | 2 | 1 |
| Wall | wall | 5 | 74 |
| Spring Trap | trap | 1 | 4 |
| Bomb | trap | 1 | 12 |

Totals: 20 buildings, 74 wall pieces, 16 traps, 80 obstacles.

### Map 33: Full Frontal  (`npc31.json`; loot 50,000 gold / 140,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 5 | 2 |
| Cannon | building | 8 | 2 |
| Elixir Collector | building | 6 | 1 |
| Elixir Storage | building | 7 | 2 |
| Goblin Hut | building | 1 | 4 |
| Gold Mine | building | 6 | 1 |
| Gold Storage | building | 5 | 2 |
| Mortar | building | 3 | 2 |
| Mortar | building | 4 | 3 |
| Goblin Hall (Town Hall data) | building | 5 | 1 |
| Wall | wall | 5 | 125 |
| Spring Trap | trap | 1 | 3 |
| Pumpkin Bomb | trap | 1 | 4 |

Totals: 20 buildings, 125 wall pieces, 7 traps, 79 obstacles.

### Map 34: Chimp in Armor  (`npc32.json`; loot 150,000 gold / 50,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 4 | 2 |
| Cannon | building | 10 | 4 |
| Elixir Collector | building | 5 | 1 |
| Elixir Storage | building | 6 | 2 |
| Goblin Hut | building | 1 | 4 |
| Gold Mine | building | 5 | 1 |
| Gold Storage | building | 6 | 4 |
| Mortar | building | 6 | 2 |
| Goblin Hall (Town Hall data) | building | 5 | 1 |
| Wizard Tower | building | 2 | 2 |
| Wall | wall | 3 | 4 |
| Wall | wall | 4 | 6 |
| Wall | wall | 5 | 64 |
| Bomb | trap | 1 | 12 |

Totals: 23 buildings, 74 wall pieces, 12 traps, 80 obstacles.

### Map 35: Faulty Towers  (`npc33.json`; loot 110,000 gold / 110,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 3 | 1 |
| Archer Tower | building | 6 | 2 |
| Cannon | building | 8 | 3 |
| Elixir Storage | building | 9 | 3 |
| Gold Storage | building | 8 | 3 |
| Mortar | building | 5 | 1 |
| Goblin Hall (Town Hall data) | building | 5 | 1 |
| Wizard Tower | building | 2 | 3 |
| Wall | wall | 5 | 151 |
| Spring Trap | trap | 1 | 5 |

Totals: 17 buildings, 151 wall pieces, 5 traps, 23 obstacles.

### Map 36: Point Man  (`npc34.json`; loot 120,000 gold / 120,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 5 | 1 |
| Archer Tower | building | 9 | 2 |
| Cannon | building | 9 | 4 |
| Elixir Storage | building | 7 | 2 |
| Gold Storage | building | 7 | 2 |
| Mortar | building | 5 | 2 |
| Goblin Hall (Town Hall data) | building | 5 | 1 |
| Wizard Tower | building | 3 | 1 |
| Wall | wall | 5 | 90 |
| Spring Trap | trap | 1 | 5 |
| Bomb | trap | 1 | 11 |

Totals: 15 buildings, 90 wall pieces, 16 traps, 84 obstacles.

### Map 37: Triple A  (`npc35.json`; loot 130,000 gold / 130,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 5 | 2 |
| Archer Tower | building | 9 | 3 |
| Cannon | building | 9 | 4 |
| Elixir Storage | building | 7 | 2 |
| Goblin Hut | building | 1 | 4 |
| Gold Storage | building | 9 | 2 |
| Mortar | building | 5 | 2 |
| Goblin Hall (Town Hall data) | building | 5 | 1 |
| Wall | wall | 5 | 141 |
| Spring Trap | trap | 1 | 4 |
| Bomb | trap | 1 | 6 |

Totals: 20 buildings, 141 wall pieces, 10 traps, 91 obstacles.

### Map 38: Goblin Picnic  (`npc36.json`; loot 2,000 gold / 270,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 5 | 2 |
| Archer Tower | building | 7 | 2 |
| Cannon | building | 10 | 1 |
| Elixir Storage | building | 9 | 1 |
| Mortar | building | 5 | 2 |
| Goblin Hall (Town Hall data) | building | 5 | 1 |
| Wizard Tower | building | 3 | 3 |
| Wall | wall | 5 | 127 |
| Wall | wall | 10 | 12 |
| Spring Trap | trap | 1 | 4 |
| Bomb | trap | 1 | 5 |
| Santa Strike | trap | 1 | 1 |

Totals: 12 buildings, 139 wall pieces, 10 traps, 81 obstacles.

### Map 39: Bait 'n Switch  (`npc37.json`; loot 140,000 gold / 140,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 4 | 2 |
| Cannon | building | 10 | 4 |
| Elixir Storage | building | 6 | 2 |
| Gold Storage | building | 8 | 2 |
| Mortar | building | 5 | 2 |
| Goblin Hall (Town Hall data) | building | 6 | 1 |
| Wall | wall | 5 | 112 |
| Spring Trap | trap | 1 | 2 |
| Bomb | trap | 1 | 30 |

Totals: 13 buildings, 112 wall pieces, 32 traps, 84 obstacles.

### Map 40: Collateral Damage  (`npc38.json`; loot 150,000 gold / 150,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 6 | 1 |
| Archer Tower | building | 10 | 1 |
| Cannon | building | 10 | 2 |
| Elixir Storage | building | 8 | 2 |
| Goblin Hut | building | 1 | 8 |
| Gold Storage | building | 8 | 2 |
| Mortar | building | 5 | 2 |
| Goblin Hall (Town Hall data) | building | 5 | 1 |
| Wizard Tower | building | 4 | 1 |
| Wall | wall | 5 | 76 |
| Spring Trap | trap | 1 | 8 |

Totals: 20 buildings, 76 wall pieces, 8 traps, 88 obstacles.

### Map 41: Choose Wisely  (`npc39.json`; loot 150,000 gold / 150,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 6 | 2 |
| Archer Tower | building | 10 | 2 |
| Cannon | building | 10 | 4 |
| Elixir Storage | building | 9 | 1 |
| Goblin Hut | building | 1 | 4 |
| Gold Storage | building | 9 | 1 |
| Mortar | building | 6 | 2 |
| Goblin Hall (Town Hall data) | building | 5 | 1 |
| Wizard Tower | building | 4 | 1 |
| Wall | wall | 5 | 119 |
| Spring Trap | trap | 1 | 2 |
| Bomb | trap | 1 | 9 |

Totals: 18 buildings, 119 wall pieces, 11 traps, 82 obstacles.

### Map 42: Mega Evil  (`npc40.json`; loot 150,000 gold / 150,000 elixir)

| Type | Kind | Level | Count |
|---|---|---|---|
| Air Defense | building | 5 | 6 |
| Archer Tower | building | 9 | 4 |
| Cannon | building | 10 | 1 |
| Elixir Storage | building | 9 | 3 |
| Goblin Hut | building | 1 | 10 |
| Gold Storage | building | 9 | 3 |
| Mortar | building | 6 | 1 |
| Goblin Hall (Town Hall data) | building | 6 | 1 |
| Wizard Tower | building | 4 | 3 |
| Wall | wall | 5 | 170 |
| Spring Trap | trap | 1 | 6 |
| Bomb | trap | 1 | 15 |

Totals: 32 buildings, 170 wall pieces, 21 traps, 81 obstacles.

