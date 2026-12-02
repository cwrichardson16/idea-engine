//! What each of the 42 single-player camps holds: every building, wall
//! piece and trap with its level, copied from Clash's goblin maps 1 to 42
//! (owner 2026-12-02: "copy its building types, counts and levels
//! exactly"; the layouts are ours, `battle::campaign_plan`).
//!
//! Source: village/campaign-npc-data.md (Supercell's NPC level files
//! tutorial_npc*.json / npc1-40.json as bundled by Supercell.Magic, about
//! 2019), with the wiki's current numbers winning for maps 1-14 and 35
//! (Single_Player_Campaign rev 625835, CLASH-CAMPAIGN.md section a).
//! Our pieces stand in for theirs at the same level: a Hidden Tesla is
//! our Hidden Tesla (a Ballista with a Great Keg L1 beside it), map 1's
//! Eagle Artillery the wiki's Cannon L1, Pumpkin Bomb -> Powder Keg
//! (Bomb), Goblin Hut and Builder's Hut -> hut; Skeleton Traps and the
//! Santa Strike are left out; Wall L10 -> L8 (our top). Every change from
//! the source file is listed in `CHANGES` ("TODO Keep 6-8 pack" where the
//! real piece is still to come). Generated; the test
//! `every_camp_holds_its_table` checks each layout against it.

use crate::economy::Kind;
use Kind::*;

/// One camp: its Keep (Clash's Goblin Hall) level and (kind, level, count).
pub struct Camp {
    pub hall: u8,
    pub has: &'static [(Kind, u8, u16)],
}

pub const CAMPS: [Camp; 42] = [
    // 1
    Camp { hall: 1, has: &[(Cannon, 1, 1)] },
    // 2
    Camp { hall: 1, has: &[(ArcherTower, 1, 1), (BuilderHut, 1, 1), (Wall, 1, 14)] },
    // 3
    Camp { hall: 1, has: &[(Cannon, 1, 2), (BuilderHut, 1, 1), (Wall, 1, 66), (Bomb, 1, 1)] },
    // 4
    Camp { hall: 1, has: &[(Cannon, 1, 2), (Cannon, 2, 1), (BuilderHut, 1, 2), (Wall, 1, 13), (Wall, 2, 65), (Bomb, 1, 1)] },
    // 5
    Camp { hall: 1, has: &[(Cannon, 1, 2), (BuilderHut, 1, 3), (Wall, 1, 62), (Bomb, 1, 2)] },
    // 6
    Camp { hall: 2, has: &[(Cannon, 1, 3), (BuilderHut, 1, 3), (Wall, 1, 72), (Bomb, 1, 2)] },
    // 7
    Camp { hall: 2, has: &[(Cannon, 1, 1), (Cannon, 4, 1), (BuilderHut, 1, 4), (Wall, 1, 97), (Bomb, 1, 4)] },
    // 8
    Camp { hall: 2, has: &[(GoldStorage, 1, 1), (GoldStorage, 2, 1), (Cannon, 2, 4), (BuilderHut, 1, 2), (Wall, 1, 56), (Wall, 2, 37), (Bomb, 1, 2)] },
    // 9
    Camp { hall: 2, has: &[(GoldStorage, 1, 2), (ElixirStorage, 1, 2), (Cannon, 2, 2), (Mortar, 1, 1), (BuilderHut, 1, 4), (Wall, 1, 11), (Bomb, 1, 14)] },
    // 10
    Camp { hall: 2, has: &[(ElixirStorage, 3, 1), (Cannon, 2, 3), (BuilderHut, 1, 2), (Wall, 1, 62), (Bomb, 1, 26)] },
    // 11
    Camp { hall: 2, has: &[(GoldStorage, 1, 2), (ElixirStorage, 3, 2), (Cannon, 4, 3), (BuilderHut, 1, 6), (Wall, 1, 109), (Wall, 2, 8), (Wall, 3, 2), (Bomb, 1, 6)] },
    // 12
    Camp { hall: 2, has: &[(GoldStorage, 3, 4), (Cannon, 4, 6), (BuilderHut, 1, 15), (Wall, 1, 84), (Wall, 2, 16), (Bomb, 1, 2)] },
    // 13
    Camp { hall: 2, has: &[(GoldStorage, 3, 2), (ElixirStorage, 3, 2), (Cannon, 4, 4), (Mortar, 1, 2), (BuilderHut, 1, 14), (Wall, 1, 126), (Wall, 2, 8), (Bomb, 1, 2), (SpringTrap, 1, 3)] },
    // 14
    Camp { hall: 2, has: &[(GoldStorage, 4, 2), (Cannon, 5, 2), (Cannon, 8, 1), (AirDefense, 1, 1), (BuilderHut, 1, 4), (Wall, 1, 108), (Wall, 2, 15), (Bomb, 1, 9), (SpringTrap, 1, 2)] },
    // 15
    Camp { hall: 2, has: &[(GoldStorage, 4, 1), (ElixirStorage, 4, 1), (Cannon, 8, 2), (Mortar, 1, 1), (AirDefense, 1, 1), (BuilderHut, 1, 4), (Wall, 1, 80), (Wall, 2, 30), (Bomb, 1, 6), (SpringTrap, 1, 5)] },
    // 16
    Camp { hall: 2, has: &[(GoldStorage, 3, 2), (ElixirStorage, 3, 2), (Cannon, 7, 4), (Mortar, 1, 2), (AirDefense, 6, 2), (BuilderHut, 1, 2), (Wall, 1, 78), (Wall, 2, 18), (Bomb, 1, 2), (SpringTrap, 1, 4)] },
    // 17
    Camp { hall: 3, has: &[(GoldStorage, 3, 2), (ElixirStorage, 4, 2), (Cannon, 6, 2), (Cannon, 7, 1), (ArcherTower, 10, 1), (BuilderHut, 1, 2), (Wall, 1, 43), (Wall, 2, 13), (Wall, 3, 17), (SpringTrap, 1, 1)] },
    // 18
    Camp { hall: 4, has: &[(GoldStorage, 4, 3), (ElixirStorage, 2, 2), (Cannon, 4, 3), (ArcherTower, 5, 2), (Mortar, 2, 2), (Mortar, 4, 1), (AirDefense, 2, 2), (BuilderHut, 1, 2), (Wall, 1, 153), (Wall, 5, 5), (Bomb, 1, 13), (SpringTrap, 1, 3)] },
    // 19
    Camp { hall: 4, has: &[(GoldStorage, 4, 2), (ElixirStorage, 4, 2), (Cannon, 6, 4), (ArcherTower, 7, 3), (Mortar, 3, 1), (AirDefense, 6, 2), (BuilderHut, 1, 2), (Wall, 1, 107), (Wall, 2, 32), (Bomb, 1, 10), (SpringTrap, 1, 2)] },
    // 20
    Camp { hall: 4, has: &[(GoldStorage, 5, 1), (ElixirStorage, 4, 2), (Cannon, 6, 3), (ArcherTower, 6, 2), (Mortar, 2, 2), (BuilderHut, 1, 3), (Wall, 3, 101), (Bomb, 1, 9), (SpringTrap, 1, 6)] },
    // 21
    Camp { hall: 4, has: &[(GoldStorage, 5, 2), (ElixirStorage, 5, 2), (Cannon, 7, 2), (Mortar, 3, 2), (Mortar, 4, 1), (AirDefense, 3, 4), (BuilderHut, 1, 4), (Wall, 1, 29), (Bomb, 1, 28), (SpringTrap, 1, 6)] },
    // 22
    Camp { hall: 4, has: &[(GoldStorage, 5, 2), (ElixirStorage, 5, 2), (Cannon, 7, 2), (ArcherTower, 7, 3), (Mortar, 4, 1), (AirDefense, 4, 2), (BuilderHut, 1, 8), (Wall, 2, 98), (Wall, 3, 1), (Bomb, 1, 4), (SpringTrap, 1, 4)] },
    // 23
    Camp { hall: 4, has: &[(GoldStorage, 2, 1), (GoldStorage, 6, 1), (ElixirStorage, 6, 1), (Cannon, 9, 4), (ArcherTower, 7, 4), (Mortar, 3, 1), (AirDefense, 3, 1), (Wall, 2, 94), (Bomb, 1, 4), (SpringTrap, 1, 2)] },
    // 24
    Camp { hall: 4, has: &[(GoldStorage, 6, 1), (ElixirStorage, 6, 1), (Cannon, 6, 2), (ArcherTower, 8, 4), (Mortar, 3, 2), (AirDefense, 3, 2), (BuilderHut, 1, 4), (Wall, 3, 79), (Bomb, 1, 13), (SpringTrap, 1, 2)] },
    // 25
    Camp { hall: 5, has: &[(GoldStorage, 5, 3), (ElixirStorage, 5, 3), (Cannon, 8, 4), (ArcherTower, 8, 2), (Mortar, 5, 2), (BuilderHut, 1, 6), (Wall, 4, 57), (Bomb, 1, 21), (SpringTrap, 1, 11)] },
    // 26
    Camp { hall: 4, has: &[(GoldStorage, 5, 2), (ElixirStorage, 5, 2), (Cannon, 7, 4), (ArcherTower, 5, 2), (ArcherTower, 9, 1), (BuilderHut, 1, 4), (Wall, 3, 104), (Bomb, 1, 8), (SpringTrap, 1, 14)] },
    // 27
    Camp { hall: 4, has: &[(GoldStorage, 3, 1), (GoldStorage, 5, 1), (ElixirStorage, 7, 2), (ArcherTower, 8, 4), (AirDefense, 5, 1), (AirDefense, 6, 1), (MageTower, 2, 2), (BuilderHut, 1, 2), (Wall, 4, 119), (Bomb, 1, 4), (SpringTrap, 1, 4)] },
    // 28
    Camp { hall: 4, has: &[(GoldStorage, 5, 2), (ElixirStorage, 5, 2), (Cannon, 1, 2), (Cannon, 9, 4), (ArcherTower, 8, 4), (Mortar, 4, 2), (Mortar, 5, 1), (AirDefense, 4, 1), (Wall, 4, 94), (GiantBomb, 1, 2)] },
    // 29
    Camp { hall: 4, has: &[(GoldStorage, 6, 2), (ElixirStorage, 6, 2), (Cannon, 8, 2), (ArcherTower, 6, 2), (Mortar, 5, 2), (AirDefense, 5, 1), (MageTower, 3, 2), (BuilderHut, 1, 3), (Wall, 4, 67), (Bomb, 1, 8)] },
    // 30
    Camp { hall: 2, has: &[(GoldStorage, 8, 1), (Cannon, 1, 2), (Cannon, 2, 3), (Cannon, 6, 4), (AirDefense, 5, 1), (BuilderHut, 1, 10), (Wall, 4, 118), (Wall, 5, 16), (Bomb, 1, 4), (SpringTrap, 1, 2), (GiantBomb, 1, 4)] },
    // 31
    Camp { hall: 4, has: &[(GoldStorage, 7, 2), (ElixirStorage, 7, 2), (Cannon, 8, 4), (ArcherTower, 7, 2), (Mortar, 3, 2), (AirDefense, 3, 2), (BuilderHut, 1, 2), (Wall, 4, 171), (Bomb, 1, 30), (SpringTrap, 1, 3)] },
    // 32
    Camp { hall: 2, has: &[(GoldStorage, 6, 2), (ElixirStorage, 6, 2), (Cannon, 8, 2), (ArcherTower, 7, 2), (ArcherTower, 8, 2), (Mortar, 4, 1), (AirDefense, 5, 2), (BuilderHut, 1, 6), (Wall, 5, 74), (Bomb, 1, 12), (SpringTrap, 1, 4)] },
    // 33
    Camp { hall: 5, has: &[(GoldStorage, 5, 2), (ElixirStorage, 7, 2), (Cannon, 8, 2), (Mortar, 3, 2), (Mortar, 4, 3), (AirDefense, 5, 2), (GoldMine, 6, 1), (ElixirCollector, 6, 1), (BuilderHut, 1, 4), (Wall, 5, 125), (Bomb, 1, 4), (SpringTrap, 1, 3)] },
    // 34
    Camp { hall: 5, has: &[(GoldStorage, 6, 4), (ElixirStorage, 6, 2), (Cannon, 10, 4), (Mortar, 6, 2), (AirDefense, 4, 2), (MageTower, 2, 2), (GoldMine, 5, 1), (ElixirCollector, 5, 1), (BuilderHut, 1, 4), (Wall, 3, 4), (Wall, 4, 6), (Wall, 5, 64), (Bomb, 1, 12)] },
    // 35
    Camp { hall: 5, has: &[(GoldStorage, 8, 3), (ElixirStorage, 9, 3), (Cannon, 8, 3), (ArcherTower, 6, 2), (Mortar, 5, 1), (AirDefense, 3, 1), (MageTower, 2, 3), (Wall, 5, 151), (SpringTrap, 1, 5)] },
    // 36
    Camp { hall: 5, has: &[(GoldStorage, 7, 2), (ElixirStorage, 7, 2), (Cannon, 9, 4), (ArcherTower, 9, 2), (Mortar, 5, 2), (AirDefense, 5, 1), (MageTower, 3, 1), (Wall, 5, 90), (Bomb, 1, 11), (SpringTrap, 1, 5)] },
    // 37
    Camp { hall: 5, has: &[(GoldStorage, 9, 2), (ElixirStorage, 7, 2), (Cannon, 9, 4), (ArcherTower, 9, 3), (Mortar, 5, 2), (AirDefense, 5, 2), (BuilderHut, 1, 4), (Wall, 5, 141), (Bomb, 1, 6), (SpringTrap, 1, 4)] },
    // 38
    Camp { hall: 5, has: &[(ElixirStorage, 9, 1), (Cannon, 10, 1), (ArcherTower, 7, 2), (Mortar, 5, 2), (AirDefense, 5, 2), (MageTower, 3, 3), (Wall, 5, 127), (Wall, 8, 12), (Bomb, 1, 5), (SpringTrap, 1, 4)] },
    // 39
    Camp { hall: 6, has: &[(GoldStorage, 8, 2), (ElixirStorage, 6, 2), (Cannon, 10, 4), (Mortar, 5, 2), (AirDefense, 4, 2), (Wall, 5, 112), (Bomb, 1, 30), (SpringTrap, 1, 2)] },
    // 40
    Camp { hall: 5, has: &[(GoldStorage, 8, 2), (ElixirStorage, 8, 2), (Cannon, 10, 2), (ArcherTower, 10, 1), (Mortar, 5, 2), (AirDefense, 6, 1), (MageTower, 4, 1), (BuilderHut, 1, 8), (Wall, 5, 76), (SpringTrap, 1, 8)] },
    // 41
    Camp { hall: 5, has: &[(GoldStorage, 9, 1), (ElixirStorage, 9, 1), (Cannon, 10, 4), (ArcherTower, 10, 2), (Mortar, 6, 2), (AirDefense, 6, 2), (MageTower, 4, 1), (BuilderHut, 1, 4), (Wall, 5, 119), (Bomb, 1, 9), (SpringTrap, 1, 2)] },
    // 42
    Camp { hall: 6, has: &[(GoldStorage, 9, 3), (ElixirStorage, 9, 3), (Cannon, 10, 1), (ArcherTower, 9, 4), (Mortar, 6, 1), (AirDefense, 5, 6), (MageTower, 4, 3), (BuilderHut, 1, 10), (Wall, 5, 170), (Bomb, 1, 15), (SpringTrap, 1, 6)] },
];

/// Where these numbers differ from the source file, and why.
pub const CHANGES: &[&str] = &[
    "map 1: Eagle Artillery L2 -> Cannon L1 (wiki: one odd Cannon; the older file has Cannon L1)",
    "map 3: walls [(1, 51), (2, 15)] -> wiki says up to L1: [(1, 66)]",
    "map 4: walls [(1, 13), (2, 39), (3, 26)] -> wiki says up to L2: [(1, 13), (2, 65)]",
    "map 6: walls [(1, 70), (2, 1), (4, 1)] -> wiki says up to L1: [(1, 72)]",
    "map 7: walls [(1, 75), (2, 22)] -> wiki says up to L1: [(1, 97)]",
    "map 8: Cannon [(1, 2), (2, 2)] -> wiki [(2, 4)]",
    "map 8: walls [(1, 56), (2, 4), (3, 26), (5, 7)] -> wiki says up to L2: [(1, 56), (2, 37)]",
    "map 10: Cannon [(2, 2), (3, 1)] -> wiki [(2, 3)]",
    "map 10: walls [(2, 34), (3, 28)] -> wiki says up to L1: [(1, 62)]",
    "map 10: Pumpkin Bomb L1 x1 -> Bomb L1",
    "map 11: Cannon [(5, 2)] -> wiki [(4, 3)]",
    "map 11: Pumpkin Bomb L1 x2 -> Bomb L1",
    "map 12: walls [(1, 84), (2, 8), (5, 8)] -> wiki says up to L2: [(1, 84), (2, 16)]",
    "map 14: Cannon [(4, 2), (9, 1)] -> wiki [(5, 2), (8, 1)]",
    "map 18: Skeleton Trap L1 x2 left out, no equivalent yet (TODO Keep 6-8 pack)",
    "map 20: Pumpkin Bomb L1 x3 -> Bomb L1",
    "map 27: Skeleton Trap L3 x5 left out, no equivalent yet (TODO Keep 6-8 pack)",
    "map 28: Hidden Tesla L1 x2 -> our Hidden Tesla: Ballista L1 with a Great Keg L1 beside it (TODO Keep 6-8 pack: a real Tesla)",
    "map 30: Hidden Tesla L1 x2 -> our Hidden Tesla: Ballista L1 with a Great Keg L1 beside it (TODO Keep 6-8 pack: a real Tesla)",
    "map 30: Hidden Tesla L2 x2 -> our Hidden Tesla: Ballista L2 with a Great Keg L1 beside it (TODO Keep 6-8 pack: a real Tesla)",
    "map 33: Pumpkin Bomb L1 x4 -> Bomb L1",
    "map 38: Wall L10 x12 -> Wall L8, our walls stop at 8 (TODO Keep 6-8 pack: wall levels 9-10)",
    "map 38: Santa Strike L1 x1 left out, no equivalent yet (TODO Keep 6-8 pack)",
];
