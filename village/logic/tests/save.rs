//! Save safety (ROADMAP.md step 1): every past save format still loads, rule
//! retunes clamp instead of refusing, and a save that can't be read is never
//! overwritten, locally or in the cloud.
use exact_game::*;
use village_logic::cloud::Cloud;
use village_logic::economy::*;
use village_logic::heroes::{Hero, HEROES};
use village_logic::*;

/// The village with its art baked in memory: setup waits for `Game::ASSETS`
/// (the animated Spearman), so a plain `Sim::new` never runs it. One call
/// site, so the bake runs once per test binary.
fn new_sim() -> Sim<Village> {
    exact_game::sim_with_art!(Options::default()).unwrap()
}


/// One frozen save string per format ever shipped, with the buildings'
/// (kind, x, z) it must decode to. Never edit one: add the next format's
/// string when SAVE_CONTRACT is bumped (village/CLAUDE.md "SAVE_CONTRACT").
const FROZEN: &[(&str, &str, &[(Kind, i32, i32)])] = &[
    (
        "v1: slice 1, no '#' sections",
        "500,350,50,0,3;1,0,1,13,13,0,0,0,0;2,1,0,9,9,10200,200,0,200",
        &[(Kind::TownHall, 13, 13), (Kind::GoldMine, 9, 9)],
    ),
    (
        "army: + #army counts,queue_start#queue",
        "420,380,48,0,4;1,0,1,13,13,0,0,0,0;2,6,1,0,0,0,0,0,25000;3,7,1,5,0,0,0,0,30000#3,2,0,61000#0,1",
        &[(Kind::TownHall, 13, 13), (Kind::Barracks, 0, 0), (Kind::ArmyCamp, 5, 0)],
    ),
    (
        "campaign: + #stars#looted",
        "900,640,45,0,5;1,0,2,13,13,0,0,0,0;2,6,1,0,0,0,0,0,25000;3,7,1,5,0,0,0,0,30000;4,1,2,9,9,0,0,100000,90000#0,0,0,0#\
         #3,1,0,0#31,5,0,0",
        &[(Kind::TownHall, 13, 13), (Kind::Barracks, 0, 0), (Kind::ArmyCamp, 5, 0), (Kind::GoldMine, 9, 9)],
    ),
    (
        "study: + #9 study fields (no last_event)",
        "900,640,45,12,5;1,0,2,13,13,0,0,0,0;2,6,1,0,0,0,0,0,25000;3,7,1,5,0,0,0,0,30000;4,1,2,9,9,0,0,200000,90000#0,0,0,0#\
         #3,1,0,0#31,5,0,0#20000,60,1,0,0,1,20000,0,0",
        &[(Kind::TownHall, 13, 13), (Kind::Barracks, 0, 0), (Kind::ArmyCamp, 5, 0), (Kind::GoldMine, 9, 9)],
    ),
    (
        "v4: the 10-field study format, the last before SAVE_CONTRACT was written in",
        "1900,1500,40,52,6;1,0,2,13,13,0,0,0,0;2,6,2,0,0,0,0,0,25000;3,7,2,5,0,0,0,0,30000;4,1,2,9,9,0,0,400000,90000;\
         5,3,2,18,9,0,0,0,40000#4,3,1,61000#0,0#3,2,0,0#31,7,0,0#20000,260,3,2,0,1,20000,72000000,79200000,5",
        &[
            (Kind::TownHall, 13, 13),
            (Kind::Barracks, 0, 0),
            (Kind::ArmyCamp, 5, 0),
            (Kind::GoldMine, 9, 9),
            (Kind::GoldStorage, 18, 9),
        ],
    ),
    (
        "v5: step 1, + #contract,camp_day",
        "1900,1500,40,52,6;1,0,2,13,13,0,0,0,0;2,6,2,0,0,0,0,0,25000;3,7,2,5,0,0,0,0,30000;4,1,2,9,9,0,0,400000,90000;\
         5,3,2,18,9,0,0,0,40000#4,3,1,61000#0,0#3,2,0,0#31,7,0,0#20000,260,3,2,0,1,20000,72000000,79200000,5#5,20001",
        &[
            (Kind::TownHall, 13, 13),
            (Kind::Barracks, 0, 0),
            (Kind::ArmyCamp, 5, 0),
            (Kind::GoldMine, 9, 9),
            (Kind::GoldStorage, 18, 9),
        ],
    ),
    (
        "v6: step 4.5, START_ELIXIR 750 (same text shape, contract 6)",
        "1900,1500,40,52,6;1,0,2,13,13,0,0,0,0;2,6,2,0,0,0,0,0,25000;3,7,2,5,0,0,0,0,30000;4,1,2,9,9,0,0,400000,90000;\
         5,3,2,18,9,0,0,0,40000#4,3,1,61000#0,0#3,2,0,0#31,7,0,0#20000,260,3,2,0,1,20000,72000000,79200000,5#6,20001",
        &[
            (Kind::TownHall, 13, 13),
            (Kind::Barracks, 0, 0),
            (Kind::ArmyCamp, 5, 0),
            (Kind::GoldMine, 9, 9),
            (Kind::GoldStorage, 18, 9),
        ],
    ),
    (
        "v7: step 5.4, Clash's numbers on the 44-tile map (same text shape, contract 7)",
        "1900,1500,40,52,6;1,0,2,20,20,0,0,0,0;2,6,2,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,90000;\
         5,3,2,25,16,0,0,0,40000#4,3,1,61000#0,0#3,2,0,0#31,7,0,0#20000,260,3,2,0,1,20000,72000000,79200000,5#7,20001",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
        ],
    ),
    (
        "v8: step 5.5, walls in their own compact section (#id.x.z.level,...)",
        "1900,1500,40,52,11;1,0,2,20,20,0,0,0,0;2,6,2,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,90000;\
         5,3,2,25,16,0,0,0,40000#4,3,1,61000#0,0#3,2,0,0#31,7,0,0#20000,260,3,2,0,1,20000,72000000,79200000,5#8,20001#9.10.30.1,10.11.30.2",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v9: step 5.5, Trebuchet and traps (kinds 11-14) and a #sprung-trap-ids section",
        "1900,1500,40,52,14;1,0,4,20,20,0,0,0,0;2,6,2,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,90000;\
         5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000#4,3,1,61000#0,0#3,2,0,0#31,7,0,0\
         #20000,260,3,2,0,1,20000,72000000,79200000,5#9,20001#9.10.30.1,10.11.30.2#12",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v10: step 5.5, the Scholar's Hall (kind 15) and a #troop-levels;research section",
        "1900,1500,40,52,15;1,0,4,20,20,0,0,0,0;2,6,2,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,90000;\
         5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2,30,10,0,0,0,40000\
         #4,3,1,61000#0,0#3,2,0,0#31,7,0,0#20000,260,3,2,0,1,20000,72000000,79200000,5#10,20001#9.10.30.1,10.11.30.2#12#2,1,1;1,60000,3660000",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v11: step 5.6, masons live in Mason's Lodges (kind 5; up to 5, the Keep houses none)",
        "1900,1500,40,52,16;1,0,4,20,20,0,0,0,0;2,6,2,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,90000;\
         5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2,30,10,0,0,0,40000;\
         15,5,1,34,30,0,0,0,0#4,3,1,61000#0,0#3,2,0,0#31,7,0,0#20000,260,3,2,0,1,20000,72000000,79200000,5#11,20001#9.10.30.1,10.11.30.2#12\
         #2,1,1;1,60000,3660000",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v12: step 5.6 chunk B, 42 single-player levels; #stars then gold.grain taken per level",
        "1900,1500,40,52,16;1,0,4,20,20,0,0,0,0;2,6,2,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,900\
         00;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2\
         ,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0#4,3,1,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,\
         0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,\
         0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20000,260,3,2,\
         0,1,20000,72000000,79200000,5#12,20001#9.10.30.1,10.11.30.2#12#2,1,1;1,60000,3660000",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v13: Keep 2-5 pack piece 1, the Cutpurse: 4 troop counts and 4 troop levels",
        "1900,1500,40,52,16;1,0,4,20,20,0,0,0,0;2,6,4,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,900\
         00;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2\
         ,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0#4,3,1,2,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,\
         0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,\
         0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20000,260,3,2,\
         0,1,20000,72000000,79200000,5#13,20001#9.10.30.1,10.11.30.2#12#2,1,1,1;1,60000,3660000",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v14: Keep 2-5 pack piece 2, the Sapper: 5 troop counts and 5 troop levels",
        "1900,1500,40,52,16;1,0,4,20,20,0,0,0,0;2,6,5,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,900\
         00;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2\
         ,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0#4,3,1,2,3,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,\
         0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,\
         0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20000,260,3,2,\
         0,1,20000,72000000,79200000,5#14,20001#9.10.30.1,10.11.30.2#12#2,1,1,1,1;1,60000,3660000",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v15: Keep 2-5 pack piece 3, the Balloonist and the Skyguard: 6 troop counts and levels, kind 16",
        "1900,1500,40,52,17;1,0,4,20,20,0,0,0,0;2,6,6,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,900\
         00;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2\
         ,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000#4,3,1,2,3,1,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,\
         0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,\
         0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.\
         0,0.0,0.0,0.0,0.0#20000,260,3,2,0,1,20000,72000000,79200000,5#15,20001#9.10.30.1,10.11.30.2#12#2,1,1,1,1,1;1,6\
         0000,3660000",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::AirDefense, 20, 34),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v16: Keep 2-5 pack piece 4, the Wizard and the Mage Tower: 7 troop counts and levels, kind 17",
        "1900,1500,40,52,18;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,900\
         00;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2\
         ,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000;17,17,1,25,34,0,0,0,40000#4,3,1,2,0,1,1,6100\
         0#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,\
         0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.\
         0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20000,260,3,2,0,1,20000,72000000,79200000,5#16,20001#9.10.30.1,1\
         0.11.30.2#12#2,1,1,1,1,1,1;1,60000,3660000",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::AirDefense, 20, 34),
            (Kind::MageTower, 25, 34),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v17: Keep 2-5 pack piece 5, the Chapel, the Sky Keg and spells: kinds 18 and 19, a spells section",
        "1900,1500,40,52,21;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,900\
         00;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2\
         ,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000;17,17,1,25,34,0,0,0,40000;18,18,1,2,2,0,0,0,4\
         0000;19,19,1,5,40,0,0,0,0;20,19,2,7,40,0,0,0,0#4,3,1,2,0,1,1,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,\
         0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0\
         ,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20\
         000,260,3,2,0,1,20000,72000000,79200000,5#17,20001#9.10.30.1,10.11.30.2#12,19#2,1,1,1,1,1,1;1,60000,3660000#1;5\
         000;0.15000;1",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::AirDefense, 20, 34),
            (Kind::MageTower, 25, 34),
            (Kind::Chapel, 2, 2),
            (Kind::AirBomb, 5, 40),
            (Kind::AirBomb, 7, 40),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v18: PvP S1b, the per-raid guard: a #raid:kind,... section, then ;gold.grain while You were raided is open",
        "1900,1500,40,52,21;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,900\
         00;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2\
         ,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000;17,17,1,25,34,0,0,0,40000;18,18,1,2,2,0,0,0,4\
         0000;19,19,1,5,40,0,0,0,0;20,19,2,7,40,0,0,0,0#4,3,1,2,0,1,1,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,\
         0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0\
         ,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20\
         000,260,3,2,0,1,20000,72000000,79200000,5#18,20001#9.10.30.1,10.11.30.2#12,19#2,1,1,1,1,1,1;1,60000,3660000#1;5\
         000;0.15000;1#aaaaaaaa-0000-4000-8000-000000000001:lost_gold,aaaaaaaa-0000-4000-8000-000000000001:trap;300.100",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::AirDefense, 20, 34),
            (Kind::MageTower, 25, 34),
            (Kind::Chapel, 2, 2),
            (Kind::AirBomb, 5, 40),
            (Kind::AirBomb, 7, 40),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v19: cards -> Lore + XP + heroes: a #lore,xp;key.level,... section (Lore, total XP, hero levels by kind)",
        "1900,1500,40,52,21;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,900\
         00;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2\
         ,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000;17,17,1,25,34,0,0,0,40000;18,18,1,2,2,0,0,0,4\
         0000;19,19,1,5,40,0,0,0,0;20,19,2,7,40,0,0,0,0#4,3,1,2,0,1,1,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,\
         0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0\
         ,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20\
         000,260,3,2,0,1,20000,72000000,79200000,5#19,20001#9.10.30.1,10.11.30.2#12,19#2,1,1,1,1,1,1;1,60000,3660000#1;5\
         000;0.15000;1#aaaaaaaa-0000-4000-8000-000000000001:lost_gold,aaaaaaaa-0000-4000-8000-000000000001:trap;300.100#350,1234;dragonknight.3",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::AirDefense, 20, 34),
            (Kind::MageTower, 25, 34),
            (Kind::Chapel, 2, 2),
            (Kind::AirBomb, 5, 40),
            (Kind::AirBomb, 7, 40),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v20: training prices rise with troop level: a #paid,... section, the Grain paid per queued troop",
        "1900,1500,40,52,21;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,900\
         00;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2\
         ,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000;17,17,1,25,34,0,0,0,40000;18,18,1,2,2,0,0,0,4\
         0000;19,19,1,5,40,0,0,0,0;20,19,2,7,40,0,0,0,0#4,3,1,2,0,1,1,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,\
         0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0\
         ,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20\
         000,260,3,2,0,1,20000,72000000,79200000,5#20,20001#9.10.30.1,10.11.30.2#12,19#2,1,1,1,1,1,1;1,60000,3660000#1;5\
         000;0.15000;1#aaaaaaaa-0000-4000-8000-000000000001:lost_gold,aaaaaaaa-0000-4000-8000-000000000001:trap;300.100#350,1234;dragonknight.3#15,30",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::AirDefense, 20, 34),
            (Kind::MageTower, 25, 34),
            (Kind::Chapel, 2, 2),
            (Kind::AirBomb, 5, 40),
            (Kind::AirBomb, 7, 40),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v21: the Dragon Knight to level 60: v20's format, higher hero caps (Keep 5 now allows 10)",
        "1900,1500,40,52,21;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,900\
         00;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2\
         ,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000;17,17,1,25,34,0,0,0,40000;18,18,1,2,2,0,0,0,4\
         0000;19,19,1,5,40,0,0,0,0;20,19,2,7,40,0,0,0,0#4,3,1,2,0,1,1,61000#0,0#3,2,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,\
         0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0\
         ,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#20\
         000,260,3,2,0,1,20000,72000000,79200000,5#21,20001#9.10.30.1,10.11.30.2#12,19#2,1,1,1,1,1,1;1,60000,3660000#1;5\
         000;0.15000;1#aaaaaaaa-0000-4000-8000-000000000001:lost_gold,aaaaaaaa-0000-4000-8000-000000000001:trap;300.100#350,1234;dragonknight.10#15,30",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::AirDefense, 20, 34),
            (Kind::MageTower, 25, 34),
            (Kind::Chapel, 2, 2),
            (Kind::AirBomb, 5, 40),
            (Kind::AirBomb, 7, 40),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),    (
        "v22: the Dragon Roost (kind 20, Keep 4+, Gold, instant), the Dragon Knight's home",
        "1900,1500,40,52,22;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,900\
         00;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2\
         ,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000;17,17,1,25,34,0,0,0,40000;18,18,1,2,2,0,0,0,4\
         0000;19,19,1,5,40,0,0,0,0;20,19,2,7,40,0,0,0,0;21,20,1,36,36,0,0,0,0#4,3,1,2,0,1,1,61000#0,0#3,2,1,0,0,0,0,0,0,0\
         ,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.\
         0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.\
         0,0.0,0.0,0.0,0.0#20000,260,3,2,0,1,20000,72000000,79200000,5#22,20001#9.10.30.1,10.11.30.2#12,19#2,1,1,1,1,1,1\
         ;1,60000,3660000#1;5000;0.15000;1#aaaaaaaa-0000-4000-8000-000000000001:lost_gold,aaaaaaaa-0000-4000-8000-000000\
         000001:trap;300.100#350,1234;dragonknight.10#15,30",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::AirDefense, 20, 34),
            (Kind::MageTower, 25, 34),
            (Kind::Chapel, 2, 2),
            (Kind::AirBomb, 5, 40),
            (Kind::AirBomb, 7, 40),
            (Kind::Roost, 36, 36),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
    (
        "v23: saved layouts: a last #name:id.x.z,...;...;... section, three layout slots (a space in a name is _)",
        "1900,1500,40,52,22;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,900\
         00;5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000;14,15,2\
         ,30,10,0,0,0,40000;15,5,1,34,30,0,0,0,0;16,16,1,20,34,0,0,0,40000;17,17,1,25,34,0,0,0,40000;18,18,1,2,2,0,0,0,\
         40000;19,19,1,5,40,0,0,0,0;20,19,2,7,40,0,0,0,0;21,20,1,36,36,0,0,0,0#4,3,1,2,0,1,1,61000#0,0#3,2,1,0,0,0,0,0,\
         0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#500.500,250.100,0.0,0.0,0.0,0.0,0.0,0.0,0.\
         0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,\
         0.0,0.0,0.0,0.0,0.0,0.0#20000,260,3,2,0,1,20000,72000000,79200000,5#23,20001#9.10.30.1,10.11.30.2#12,19#2,1,1,\
         1,1,1,1;1,60000,3660000#1;5000;0.15000;1#aaaaaaaa-0000-4000-8000-000000000001:lost_gold,aaaaaaaa-0000-4000-800\
         0-000000000001:trap;300.100#350,1234;dragonknight.10#15,30#War_base:1.21.20,2.7.7,3.12.7,4.16.16,5.25.16,11.30\
         .20,12.8.30,13.9.32,14.30.10,15.34.30,16.20.34,17.25.34,18.2.2,19.5.40,20.7.40,21.36.36,9.10.30,10.11.30;;Farm\
         :1.0.0",
        &[
            (Kind::TownHall, 20, 20),
            (Kind::Barracks, 7, 7),
            (Kind::ArmyCamp, 12, 7),
            (Kind::GoldMine, 16, 16),
            (Kind::GoldStorage, 25, 16),
            (Kind::Mortar, 30, 20),
            (Kind::Bomb, 8, 30),
            (Kind::SpringTrap, 9, 32),
            (Kind::Lab, 30, 10),
            (Kind::BuilderHut, 34, 30),
            (Kind::AirDefense, 20, 34),
            (Kind::MageTower, 25, 34),
            (Kind::Chapel, 2, 2),
            (Kind::AirBomb, 5, 40),
            (Kind::AirBomb, 7, 40),
            (Kind::Roost, 36, 36),
            (Kind::Wall, 10, 30),
            (Kind::Wall, 11, 30),
        ],
    ),
];

/// The frozen strings written before contract 22: migration v22 gives a
/// village at Keep 4 or more (or with the Dragon Knight) a free Dragon Roost,
/// after its own buildings (before the walls).
const BEFORE_V22: usize = 22;

/// Whether migration v22 owes this decoded village a Roost.
fn owed_roost(t: &Town) -> bool {
    t.town_hall_level() >= 4 || t.hero_level(Hero::DragonKnight) > 0
}

/// Two decoded villages compared across a bump each got their free Roost
/// (migration v22) with the next id each had: line `same`'s up with `other`'s.
fn match_roost(same: &mut Town, other: &Town) {
    if let (Some(a), Some(b)) = (same.buildings.iter_mut().find(|b| b.kind == Kind::Roost), other.buildings.iter().find(|b| b.kind == Kind::Roost)) {
        (a.id, a.x, a.z) = (b.id, b.x, b.z);
    }
}

/// The frozen strings written before contract 11: migration v11 adds one
/// Mason's Lodge (the Keep's old mason) after their own buildings.
const BEFORE_V11: usize = 11;

/// The frozen strings written before contract 7 (the 30-tile map): migration
/// v7 moves their buildings `V7_SHIFT` tiles in, onto the 44-tile map.
const BEFORE_V7: usize = 7;

#[test]
fn old_saves_decode() {
    for (i, (name, text, want)) in FROZEN.iter().enumerate() {
        let town = Town::decode(text).unwrap_or_else(|| panic!("{name} no longer decodes"));
        let mut got: Vec<(Kind, i32, i32)> = town.buildings.iter().map(|b| (b.kind, b.x, b.z)).collect();
        let shift = if i < BEFORE_V7 { V7_SHIFT } else { 0 };
        let want: Vec<(Kind, i32, i32)> = want.iter().map(|&(k, x, z)| (k, x + shift, z + shift)).collect();
        if i < BEFORE_V22 {
            // A free Roost for a Keep 4+ village, placed before its walls.
            let roosts = got.iter().filter(|g| g.0 == Kind::Roost).count();
            assert_eq!(roosts, usize::from(owed_roost(&town)), "{name}");
            if let Some(at) = got.iter().position(|g| g.0 == Kind::Roost) {
                assert!(got[at + 1..].iter().all(|g| g.0 == Kind::Wall), "{name}: the Roost goes before the walls");
                let b = town.buildings.iter().find(|b| b.kind == Kind::Roost).unwrap();
                assert_eq!((b.level, b.busy()), (1, false), "{name}: placed at once");
                got.remove(at);
            }
        }
        if i < BEFORE_V11 {
            // One Lodge more, after the buildings it had (walls come last):
            // its one mason (the Keep's) is kept.
            let at = got.iter().position(|g| g.0 == Kind::Wall).unwrap_or(got.len()) - 1;
            assert_eq!(got.remove(at).0, Kind::BuilderHut, "{name}");
            assert_eq!(town.builders(), 1, "{name}: the Keep's one mason, now in a Lodge");
        }
        assert_eq!(got, want, "{name}");
        // What decodes re-encodes in today's format and reads back the same.
        assert!(town.encode().contains(&format!("#{SAVE_CONTRACT},{}#", town.camp_day)), "{name}");
        assert_eq!(Town::decode(&town.encode()).as_ref(), Some(&town), "{name}");
    }
    // The newest frozen string is today's format.
    let newest = FROZEN.last().unwrap().1;
    assert_eq!(Town::decode(newest).unwrap().encode(), newest, "add a frozen string for SAVE_CONTRACT {SAVE_CONTRACT}");
    // Contract 23's layout slots: a v22 village has three empty ones; v23's keep theirs.
    let n = FROZEN.len();
    assert!(Town::decode(FROZEN[n - 2].1).unwrap().layouts.iter().all(|l| l.is_empty()));
    let v23 = Town::decode(FROZEN[n - 1].1).unwrap();
    assert_eq!((v23.layouts[0].name.as_str(), v23.layouts[0].spots.len(), v23.layouts[1].is_empty(), v23.layouts[2].name.as_str()), ("War base", 18, true, "Farm"));
    // Old details survive: the army-era queue, campaign stars, study counts.
    let army = Town::decode(FROZEN[1].1).unwrap();
    assert_eq!((army.army.clone(), army.queue.clone()), (vec![3, 2, 0, 0, 0, 0, 0], vec![Troop::Fighter, Troop::Archer]));
    let v4 = Town::decode(FROZEN[4].1).unwrap();
    assert_eq!((v4.stars[..4].to_vec(), v4.study.reviews, v4.study.last_event, v4.camp_day), (vec![3, 2, 0, 0], 260, 5, 0));
    assert_eq!(Town::decode(FROZEN[5].1).unwrap().camp_day, 20001);
    assert_eq!(Town::decode(FROZEN[6].1).unwrap().camp_day, 20001);
    // The v6 village migrates to exactly the v7 one (moved in, nothing else changed).
    assert_eq!(Town::decode(FROZEN[6].1), Town::decode(FROZEN[7].1));
    // The v7 village reads as the v8 one less its walls (older villages have
    // none), each with the Lodge migration v11 adds (ids differ: set aside).
    let no_lodge = |t: Town| {
        let mut t = t;
        t.buildings.retain(|b| b.kind != Kind::BuilderHut);
        t.next_id = 0;
        t
    };
    let mut v8 = Town::decode(FROZEN[8].1).unwrap();
    v8.buildings.retain(|b| b.kind != Kind::Wall);
    assert_eq!(Town::decode(FROZEN[7].1).map(no_lodge), Some(no_lodge(v8)));
    assert_eq!(Town::decode(FROZEN[8].1).unwrap().get(10).map(|b| b.level), Some(2));
    // The v8 village reads with no traps and nothing sprung; the v9 one keeps
    // its Trebuchet, traps and the sprung Powder Keg (the Snare still armed).
    assert!(Town::decode(FROZEN[8].1).unwrap().sprung.is_empty());
    let v9 = Town::decode(FROZEN[9].1).unwrap();
    assert_eq!(v9.sprung, vec![12]);
    assert!(!v9.armed(12) && v9.armed(13));
    assert_eq!((v9.count(Kind::Mortar), v9.count(Kind::Bomb), v9.count(Kind::SpringTrap)), (1, 1, 1));
    assert_eq!(v9.get(12).map(|b| b.level), Some(2));
    // The v9 village reads with every troop at level 1 (as it fought) and
    // no research; the v10 one keeps its Hall, levels and running research.
    assert_eq!((v9.troop_levels.clone(), v9.research), (vec![1, 1, 1, 1, 1, 1, 1], None));
    let v10 = Town::decode(FROZEN[10].1).unwrap();
    assert_eq!((v10.hall_level(), v10.troop_levels.clone(), v10.research), (2, vec![2, 1, 1, 1, 1, 1, 1], Some(Troop::Archer)));
    assert_eq!((v10.research_start, v10.research_done), (60_000, 3_660_000));
    // v11 → v12: the 4 camps' stars carry to levels 1 to 4 (same names), 42
    // levels in all, and loot starts fresh (old masks indexed old layouts).
    let v11 = Town::decode(FROZEN[11].1).unwrap();
    assert_eq!(v11.stars.len(), CAMP_COUNT);
    assert_eq!(v11.stars[..4], [3, 2, 0, 0]);
    assert!(v11.stars[4..].iter().all(|&s| s == 0));
    assert_eq!((v11.taken_gold.clone(), v11.taken_grain.clone()), (vec![0; CAMP_COUNT], vec![0; CAMP_COUNT]));
    assert!(v11.unlocked(0) && v11.unlocked(1) && v11.unlocked(2) && !v11.unlocked(3), "won 1 and 2: 3 opens");
    // The v12 village keeps what was taken: level 1 bare, level 2 part-looted.
    let v12 = Town::decode(FROZEN[12].1).unwrap();
    assert_eq!((v12.loot_left(0), v12.loot_left(1), v12.loot_left(2)), ((0, 0), (250, 400), (1500, 1500)));
    // Nothing besides the campaign changed from v11 to v12.
    let mut same = v12.clone();
    same.stars = v11.stars.clone();
    same.taken_gold = v11.taken_gold.clone();
    same.taken_grain = v11.taken_grain.clone();
    match_roost(&mut same, &v11);
    assert_eq!(same, v11);
    // v12 → v13: the Cutpurse joined. The v12 army (4 Spearmen, 3 Bowmen,
    // 1 Lancer) and its research stay; the new 4th troop starts at 0 trained,
    // level 1.
    assert_eq!((v12.army.clone(), v12.troop_levels.clone()), (vec![4, 3, 1, 0, 0, 0, 0], vec![2, 1, 1, 1, 1, 1, 1]));
    assert_eq!((v12.queue.clone(), v12.research), (vec![Troop::Fighter, Troop::Fighter], Some(Troop::Archer)));
    let v13 = Town::decode(FROZEN[13].1).unwrap();
    assert_eq!(v13.barracks_level(), 4);
    // Nothing besides the Barracks and the Cutpurses changed from v12 to v13.
    let mut same = v13.clone();
    same.army[Troop::Looter.index()] = 0;
    same.buildings[1].level = 2;
    match_roost(&mut same, &v12);
    assert_eq!(same, v12);
    // v13 → v14: the Sapper joined. The v13 army (4, 3, 1, 2) and its
    // research stay; the new 5th troop starts at 0 trained, level 1.
    assert_eq!((v13.army.clone(), v13.troop_levels.clone()), (vec![4, 3, 1, 2, 0, 0, 0], vec![2, 1, 1, 1, 1, 1, 1]));
    assert_eq!((v13.queue.clone(), v13.research), (vec![Troop::Fighter, Troop::Fighter], Some(Troop::Archer)));
    let v14 = Town::decode(FROZEN[14].1).unwrap();
    assert_eq!((v14.army.clone(), v14.troop_levels.clone()), (vec![4, 3, 1, 2, 3, 0, 0], vec![2, 1, 1, 1, 1, 1, 1]));
    assert_eq!(v14.barracks_level(), 5);
    // Nothing besides the Barracks and the Sappers changed from v13 to v14.
    let mut same = v14.clone();
    same.army[Troop::Sapper.index()] = 0;
    same.buildings[1].level = 4;
    match_roost(&mut same, &v13);
    assert_eq!(same, v13);
    // v14 → v15: the Balloonist joined. The v14 army (4, 3, 1, 2, 3) and its
    // research stay; the new 6th troop starts at 0 trained, level 1, and
    // the village has no Skyguard (a new kind).
    assert_eq!((v14.army.clone(), v14.troop_levels.clone()), (vec![4, 3, 1, 2, 3, 0, 0], vec![2, 1, 1, 1, 1, 1, 1]));
    assert_eq!((v14.queue.clone(), v14.research), (vec![Troop::Fighter, Troop::Fighter], Some(Troop::Archer)));
    assert_eq!(v14.count(Kind::AirDefense), 0);
    let v15 = Town::decode(FROZEN[15].1).unwrap();
    assert_eq!((v15.army.clone(), v15.troop_levels.clone()), (vec![4, 3, 1, 2, 3, 1, 0], vec![2, 1, 1, 1, 1, 1, 1]));
    assert_eq!((v15.barracks_level(), v15.count(Kind::AirDefense)), (6, 1));
    // Nothing besides the Barracks, the Balloonist and the Skyguard changed from v14 to v15.
    let mut same = v15.clone();
    same.army[Troop::Balloon.index()] = 0;
    same.buildings[1].level = 5;
    same.buildings.retain(|b| b.kind != Kind::AirDefense);
    same.next_id = v14.next_id;
    match_roost(&mut same, &v14);
    assert_eq!(same, v14);
    // v15 → v16: the Wizard joined. The v15 army (4, 3, 1, 2, 3, 1) and its
    // research stay; the new 7th troop starts at 0 trained, level 1, and
    // the village has no Mage Tower (a new kind).
    assert_eq!(v15.count(Kind::MageTower), 0);
    let v16 = Town::decode(FROZEN[16].1).unwrap();
    assert_eq!((v16.army.clone(), v16.troop_levels.clone()), (vec![4, 3, 1, 2, 0, 1, 1], vec![2, 1, 1, 1, 1, 1, 1]));
    assert_eq!((v16.town_hall_level(), v16.barracks_level(), v16.count(Kind::MageTower)), (5, 7, 1));
    // Nothing besides the Keep, the Barracks, the army (3 Sappers made way
    // for a Wizard, inside the 30 spaces) and the Mage Tower changed from v15 to v16.
    let mut same = v16.clone();
    same.army[Troop::Wizard.index()] = 0;
    same.army[Troop::Sapper.index()] = 3;
    same.buildings[0].level = 4;
    same.buildings[1].level = 6;
    same.buildings.retain(|b| b.kind != Kind::MageTower);
    same.next_id = v15.next_id;
    match_roost(&mut same, &v15);
    assert_eq!(same, v15);
    // v16 → v17: spells arrived. The v16 village has no Chapel, no Sky Keg,
    // no spells brewed or brewing, every spell at level 1, no spell research;
    // its troops and their research stay.
    assert_eq!((v16.count(Kind::Chapel), v16.count(Kind::AirBomb)), (0, 0));
    assert_eq!((v16.spells.clone(), v16.spell_queue.clone(), v16.spell_levels.clone(), v16.research_spell), (vec![0], vec![], vec![1], None));
    assert_eq!(v16.research, Some(Troop::Archer));
    let v17 = Town::decode(FROZEN[17].1).unwrap();
    assert_eq!((v17.chapel_level(), v17.spell_cap(), v17.count(Kind::AirBomb)), (1, 2, 2));
    assert_eq!((v17.spells.clone(), v17.spell_queue.clone(), v17.spell_start), (vec![1], vec![Spell::Lightning], 5000));
    assert_eq!(v17.spell_paid, vec![15_000], "what the queued spell cost, refunded on a cancel");
    assert_eq!(v17.sprung, vec![12, 19], "a sprung Sky Keg waits to be re-armed like the others");
    // Nothing besides the Chapel, the Sky Kegs, the spells and the sprung keg changed from v16 to v17.
    let mut same = v17.clone();
    same.buildings.retain(|b| b.kind != Kind::Chapel && b.kind != Kind::AirBomb);
    same.next_id = v16.next_id;
    same.spells = vec![0];
    same.spell_queue.clear();
    same.spell_paid.clear();
    same.spell_start = 0;
    same.sprung = vec![12];
    match_roost(&mut same, &v16);
    assert_eq!(same, v16);
    // v17 → v18: the per-raid guard arrived, empty (no raid applied yet);
    // nothing else changed.
    assert!(v17.raid_seen.is_empty());
    let v18 = Town::decode(FROZEN[18].1).unwrap();
    assert_eq!(v18.raid_seen, vec!["aaaaaaaa-0000-4000-8000-000000000001:lost_gold", "aaaaaaaa-0000-4000-8000-000000000001:trap"]);
    assert!(v18.raid_applied("aaaaaaaa-0000-4000-8000-000000000001", "trap"));
    assert_eq!((v18.raided_gold, v18.raided_grain), (300, 100), "You were raided, still open");
    assert!(v17.raided_gold == 0 && v17.raided_grain == 0);
    let mut same = v18.clone();
    same.raid_seen.clear();
    same.raided_gold = 0;
    same.raided_grain = 0;
    match_roost(&mut same, &v17);
    assert_eq!(same, v17);
    // Closed (0 and 0): the tail isn't written at all.
    assert!(Town::decode(&same.encode()).is_some_and(|t| t.raided_gold == 0) && !same.encode().contains(";300.100"));
    // A guard section before v18, or a pair that isn't one, isn't a village.
    let v17_text = FROZEN[17].1;
    assert!(Town::decode(&format!("{v17_text}#")).is_none());
    let v18_text = FROZEN[18].1;
    assert!(Town::decode(&v18_text.replace(":trap", ":gold")).is_none());
    assert!(Town::decode(&v18_text.replace(";300.100", ";300")).is_none());
    assert!(Town::decode(&v18_text.replace(";300.100", ";x.1")).is_none());
    // v18 → v19: Lore, XP and heroes arrived: none yet; nothing else changed.
    assert!(v18.lore == 0 && v18.xp == 0 && v18.hero_levels.iter().all(|&l| l == 0));
    let v19 = Town::decode(FROZEN[19].1).unwrap();
    assert_eq!((v19.lore, v19.xp, v19.hero_level(Hero::DragonKnight)), (350, 1234, 3));
    // The Anki panel reads this same string on the server (supabase/functions/anki/panel_view_test.ts).
    assert_eq!((v19.gold, v19.elixir, v19.gems, v19.knowledge, v19.builders(), v19.builders_free()), (1900, 1500, 40, 52, 1, 1));
    assert_eq!(v19.card_event, 0, "no card cursor written until a card event is applied");
    let mut cursor = v19.clone();
    cursor.card_event = 77;
    assert!(cursor.encode().ends_with("#350,1234,77;dragonknight.3#15,15#;;"), "{}", cursor.encode());
    assert_eq!(Town::decode(&cursor.encode()).unwrap(), cursor);
    let mut same = v19.clone();
    same.lore = 0;
    same.xp = 0;
    same.hero_levels = vec![0; HEROES.len()];
    match_roost(&mut same, &v18);
    assert_eq!(same, v18);
    let v19_text = FROZEN[19].1;
    // A hero section before v19 isn't a village; a hero kind this build doesn't know is dropped (a later roster).
    assert!(Town::decode(&v18_text.replace(";300.100", ";300.100#0,0;")).is_none());
    let later = Town::decode(&v19_text.replace("dragonknight.3", "dragonknight.3,phoenix.2")).unwrap();
    assert_eq!(later, v19);
    // A level over what the Keep allows (Keep 5: 10 since v21, 7 before) is clamped, never refused.
    assert_eq!(Town::decode(&v19_text.replace("dragonknight.3", "dragonknight.40")).unwrap().hero_level(Hero::DragonKnight), 10);
    assert!(Town::decode(&v19_text.replace("#350,1234;", "#350;")).is_none());
    // v19 → v20: the queue keeps what was paid. A v19 queue was paid the old
    // flat prices, so its two Spearmen refund 15 each, whatever the new
    // table says (Spearman level 2 trains for 30 now): nobody gains or loses.
    assert_eq!((v19.queue.clone(), v19.queue_paid.clone()), (vec![Troop::Fighter, Troop::Fighter], vec![15, 15]));
    let v20 = Town::decode(FROZEN[20].1).unwrap();
    assert_eq!(v20.queue_paid, vec![15, 30]);
    let mut same = v20.clone();
    same.queue_paid = vec![15, 15];
    match_roost(&mut same, &v19);
    assert_eq!(same, v19, "v20 adds only the prices");
    let mut c = v19.clone();
    let grain = c.elixir;
    c.cancel_training(1, 61_000).unwrap();
    c.cancel_training(0, 61_000).unwrap();
    assert_eq!(c.elixir, grain + 30, "the old flat price back, no more, no less");
    // Every old troop's flat price, as a v19 queue of one of each.
    let one_each = v19_text.replacen("#0,0#3,2,1", "#0,1,2,3,4,5,6#3,2,1", 1);
    let t = Town::decode(&one_each).expect("clamped, not refused");
    assert!(t.queue.len() >= 2, "{:?}", t.queue);
    assert_eq!(t.queue_paid, t.queue.iter().map(|k| LEGACY_TRAIN_COST[k.index()]).collect::<Vec<_>>());
    assert_eq!(LEGACY_TRAIN_COST, [15, 30, 150, 25, 500, 2_000, 1_500]);
    let v20_text = FROZEN[20].1;
    // A price section before v20 isn't a village, nor a v20 save without one.
    assert!(Town::decode(&format!("{v19_text}#15,15")).is_none());
    assert!(Town::decode(&v20_text.replace(";dragonknight.3#15,30", ";dragonknight.3")).is_none());
    assert!(Town::decode(&v20_text.replace("#15,30", "#15,x")).is_none());
    // A price over the troop's top level is clamped; a missing one is its level-1 price.
    assert_eq!(Town::decode(&v20_text.replace("#15,30", "#15,999999")).unwrap().queue_paid, vec![15, 90]);
    assert_eq!(Town::decode(&v20_text.replace("#15,30", "#15")).unwrap().queue_paid, vec![15, 15]);
    // v20 → v21: the Dragon Knight to 60, v20's format. A v20 village reads
    // unchanged (no hero cap went down): his level 3 stays 3.
    assert_eq!(v20.hero_level(Hero::DragonKnight), 3);
    let v21 = Town::decode(FROZEN[21].1).unwrap();
    assert_eq!(v21.hero_level(Hero::DragonKnight), 10, "Keep 5 allows 10 now (7 before)");
    let mut same = v21.clone();
    same.hero_levels[Hero::DragonKnight.index()] = 3;
    match_roost(&mut same, &v20);
    assert_eq!(same, v20, "v21 changes only the caps");
    // A v20 save re-encodes in today's format; with its Roost (v22) and the
    // hero at 3 it is the v21 village.
    let mut as_v21 = v21.clone();
    as_v21.hero_levels[Hero::DragonKnight.index()] = 3;
    assert_eq!(v20.encode(), as_v21.encode());
    // v21 → v22: the Keep 5 village with its knight gets the Dragon Roost free,
    // on a free tile, standing at once; nothing else changes.
    let v22 = Town::decode(FROZEN[22].1).unwrap();
    assert_eq!(v21.count(Kind::Roost), 1);
    assert_eq!(v22.count(Kind::Roost), 1);
    let mut v21_moved = v21.clone();
    let r = v21_moved.buildings.iter_mut().find(|b| b.kind == Kind::Roost).unwrap();
    (r.x, r.z) = (36, 36);
    assert_eq!(v21_moved, v22, "v22 adds only the Roost");
    // A Roost in a save before v22 isn't a village.
    let v21_text = FROZEN[21].1;
    assert!(Town::decode(&v21_text.replacen("20,19,2,7,40,0,0,0,0", "20,19,2,7,40,0,0,0,0;21,20,1,36,36,0,0,0,0", 1).replacen("52,21;", "52,22;", 1)).is_none());
    // And through the page's load path, every one loads into the world.
    for (i, (name, text, want)) in FROZEN.iter().enumerate() {
        let mut sim = new_sim();
        sim.post(format!("load 9000 v2|5000|{text}@9000"));
        sim.run(100.0);
        let w = sim.world();
        assert!(!w.resource::<Ui>().load_failed, "{name}");
        let roost = i < BEFORE_V22 && owed_roost(&Town::decode(text).unwrap());
        let added = usize::from(i < BEFORE_V11) + usize::from(roost);
        assert_eq!(w.resource::<Town>().buildings.len(), want.len() + added, "{name}");
    }
}

#[test]
fn decode_clamps_not_refuses() {
    // Gold and grain over the cap, a mine banked over its holds, a Keep over
    // max level, a Mason's Lodge over its max level, a missing troop count, an
    // extra camp star and a missing looted mask.
    let a = "999999,999999,50,0,6;1,0,9,13,13,0,0,0,0;2,1,1,0,0,0,0,999999999,0;3,7,1,5,0,0,0,0,0;\
             4,6,1,10,0,0,0,0,0;5,5,5,20,0,0,0,0,0#3,0,6000#0#3,1,0,0,2#1,2,3#20000,0,0,0,0,0,0,0,0,0#5,20000";
    let t = Town::decode(a).expect("clamped, not refused");
    assert_eq!(t.town_hall_level(), MAX_LEVEL);
    assert_eq!(t.get(5).unwrap().level, Kind::BuilderHut.max_level());
    let (gc, ec) = t.caps();
    assert_eq!((t.gold, t.elixir), (gc, ec));
    let (_, _, holds) = Kind::GoldMine.production(1).unwrap();
    // A pre-v7 save: migration v7 moves output over the holds into storage
    // (and what doesn't fit into Crowns) instead of trimming it.
    assert_eq!(t.get(2).unwrap().banked_milli, holds * 1000, "the holds, the rest paid out");
    assert!(t.gems > 50, "what didn't fit came as Crowns");
    assert_eq!(t.army, vec![3, 0, 0, 0, 0, 0, 0]);
    assert_eq!(t.queue, vec![Troop::Fighter]);
    // (Stars pad to the 42 levels; old looted masks start fresh: v12.)
    assert_eq!(t.stars[..4], [3, 1, 0, 0]);
    assert_eq!(t.stars.len(), CAMP_COUNT);
    assert_eq!(t.taken_gold, vec![0; CAMP_COUNT]);
    // Unversioned (v4): an extra troop count, a missing star, an extra looted
    // mask, a Barracks above the Keep, a busy Keep upgrading past max, an army
    // over its housing, stars over 3.
    // (A Muster Ground over what Keep 1 allows; a Barracks may lead the Keep, as in Clash.)
    let b = "500,500,50,0,4;1,0,1,13,13,0,0,0,0;2,7,2,5,0,0,0,0,0;3,6,2,10,0,0,0,0,0#30,1,1,9,0#1#7#7,7,7,7,7";
    let t = Town::decode(b).expect("clamped, not refused");
    assert_eq!(t.get(2).unwrap().level, 1, "no higher than Keep 1 allows");
    assert_eq!(t.get(3).unwrap().level, 2, "Clash lets a Barracks reach level 3 at Keep 1");
    assert_eq!(t.housing_used(), t.housing_cap());
    assert_eq!(t.army.len(), TROOPS.len());
    assert!(t.queue.is_empty(), "queued troops go first when over housing");
    assert_eq!(t.stars[..4], [3, 0, 0, 0]);
    assert_eq!((t.taken_gold.len(), t.taken_grain.iter().sum::<u32>()), (CAMP_COUNT, 0));
    let busy_max = "500,500,50,0,2;1,0,8,13,13,99000,1000,0,0";
    let t = Town::decode(busy_max).expect("clamped, not refused");
    assert_eq!((t.town_hall_level(), t.buildings[0].busy()), (MAX_LEVEL, false));
    // Text that isn't a village is still refused.
    for bad in [
        "",
        "garbage",
        "1,2,3",
        "500,500,50,0,2;1,0,1,13,13,0,0,0,0#0,0,0,0",       // 2 sections
        "500,500,50,0,2;1,0,1,13,13,0,0,0,0#0,0,0,0##0,0,0,0", // 4 sections
        "500,500,50,0,2;1,0,1,13,13,0,0,x,0",
        "500,500,50,0,2;1,0,1,13,13,0,0,0,0#0,0,0,0##0,0,0,0#0,0,0,0#1,2,3,4,5,6,7,8,9#9,0", // a newer contract
        "500,500,50,0,2;1,0,1,13,13,0,0,0,0#0,0,0,0##0,0,0,0#0,0,0,0#1,2,3,4,5,6,7,8,9#5", // contract without camp_day
    ] {
        assert!(Town::decode(bad).is_none(), "{bad:?}");
    }
}

fn net(sim: &mut Sim<Village>, line: &str) {
    sim.bind(
        &[Value::Number(7.0), Value::Bool(false), Value::Bool(false), Value::Number(1_795_850_000_000.0), Value::str(line)],
        None,
    )
    .unwrap();
    sim.run(100.0);
}

fn ask(sim: &Sim<Village>) -> String {
    sim.world().resource::<Cloud>().ask.clone()
}

/// Ten simulated minutes in 10 s steps: no upload ever queued, and no save or
/// kept message sent to the page (which is what would change its stored text).
fn ten_minutes_without_a_save(sim: &mut Sim<Village>) {
    for _ in 0..60 {
        sim.run(10_000.0);
        assert!(!ask(sim).contains("\tsave\t"), "a put_save went out: {:?}", ask(sim));
        for m in sim.take_messages() {
            assert!(!m.starts_with("save ") && !m.starts_with("kept "), "the page was told to store {m:?}");
        }
        let w = sim.world();
        assert!(w.resource::<Cloud>().dirty.is_empty());
        assert_eq!(w.resource::<Shown>().last_save, "");
    }
}

#[test]
fn failed_load_never_uploads() {
    // The page kept a save this build can't read (overlapping buildings and a broken army).
    let corrupt = "v2|5000|500,500,50,0,3;1,0,1,13,13,0,0,0,0;2,1,1,13,13,0,0,0,0#x#@1795849000000";
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post(format!("load 1795850000000 {corrupt}"));
    sim.run(100.0);
    sim.take_messages();
    // An error is shown, and stays shown.
    let w = sim.world();
    assert!(w.resource::<Ui>().load_failed);
    assert!(w.resource::<Ui>().toast.contains("couldn't be read"));
    assert_eq!(hud(w, now_ms(w), String::new()).cloud, LOAD_FAILED);
    // The cloud signs in and looks for a readable copy: there is none, but
    // Anki reviews are waiting.
    assert!(ask(&sim).starts_with("1\tsignin"), "{:?}", ask(&sim));
    net(&mut sim, "1\tok\tTOKEN");
    assert!(ask(&sim).starts_with("2\tstate\tTOKEN"));
    net(&mut sim, "2\tok\t0\t5:60:20000\t");
    // Playing on the fresh village changes things, and still nothing is saved.
    sim.post("devmode on");
    sim.post("dev rich");
    sim.post("buy goldmine");
    sim.run(100.0);
    sim.post("place");
    ten_minutes_without_a_save(&mut sim);
    let w = sim.world();
    assert_eq!(hud(w, now_ms(w), String::new()).cloud, LOAD_FAILED);

    // A readable cloud save, if there is one, replaces the fresh village and
    // saving resumes (the cloud copy is the newest readable truth).
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post(format!("load 1795850000000 {corrupt}"));
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    let mut other = Town::bare();
    other.gold = 777;
    let good = format!("v2|5000|{}@1795840000000", other.encode());
    net(&mut sim, &format!("2\tok\t3\t\t{good}"));
    assert!(!sim.world().resource::<Ui>().load_failed);
    assert_eq!(sim.world().resource::<Town>().gold, 777);

    // A cloud save this build can't read (say a newer version's) is never
    // uploaded over, even when this device's village is newer.
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, "2\tok\t9\t\tv3|5000|from-a-newer-build@1795800000000");
    sim.post("devmode on");
    sim.post("dev rich");
    for _ in 0..60 {
        sim.run(10_000.0);
        assert!(!ask(&sim).contains("\tsave\t"), "uploaded over an unreadable cloud save");
    }
    assert!(sim.world().resource::<Cloud>().status.contains("not uploading"));
}

#[test]
fn migration_v7_removes_what_clash_allows_fewer_of_and_refunds_it() {
    // A v6 Keep-1 village with two Ballistas (Clash allows one at Town Hall 1):
    // the idle one goes and its v6 price (300 gold) comes back; the other,
    // upgrading, keeps its level, place (moved onto the 44-tile map) and timer.
    let v6 = "500,500,50,0,4;1,0,1,13,13,0,0,0,0;2,8,1,0,0,0,0,0,0;3,8,1,5,0,90000,1000,0,0#0,0,0,0##0,0,0,0#0,0,0,0\
              #0,0,0,0,0,0,0,0,0,0#6,0";
    let t = Town::decode(v6).expect("migrated, not refused");
    assert_eq!(t.count(Kind::Cannon), 1);
    let kept = t.get(3).expect("the upgrading Ballista stays");
    assert_eq!((kept.level, kept.x, kept.z, kept.done_at), (1, 5 + V7_SHIFT, V7_SHIFT, 90000));
    assert!(t.get(2).is_none());
    assert_eq!(t.gold, 800, "full refund of the removed Ballista");
    assert!(t.valid());
}

/// Value the migration hands back that no longer fits the storage comes as
/// Crowns at Clash's resource price; none of it is lost.
#[test]
fn migration_v7_pays_a_refund_over_the_cap_in_crowns() {
    // Keep 1 with a Treasury (cap 1,000 + 1,500) and 2,400 gold; the extra
    // Ballista's 300 gold makes 2,700: 2,500 fits, 200 comes as Crowns.
    let v6 = "2400,500,50,0,5;1,0,1,13,13,0,0,0,0;2,8,1,0,0,0,0,0,0;3,8,1,5,0,0,0,0,0;4,3,1,20,20,0,0,0,0\
              #0,0,0,0##0,0,0,0#0,0,0,0#0,0,0,0,0,0,0,0,0,0#6,0";
    let t = Town::decode(v6).expect("migrated");
    assert_eq!(t.count(Kind::Cannon), 1);
    assert_eq!(t.caps().0, 2500);
    assert_eq!(t.gold, 2500);
    assert_eq!(t.gems, 50 + gems_for_resources(2700 - 2500));
    assert_eq!(gems_for_resources(200), 1);
    assert!(t.valid());
}

#[test]
fn migration_v7_refunds_levels_and_upgrades_over_the_keep_limit() {
    // Keep 7 allows Muster Grounds to level 6. One is at 6 upgrading to 7
    // (v6 price 34,000 grain); one is idle at 8 (v6 L7 34,000 + L8 70,000).
    let v6 = "1000,0,50,0,4;1,0,7,13,13,0,0,0,0;2,7,6,0,0,90000,1000,0,0;3,7,8,0,6,0,0,0,0\
              #0,0,0,0##0,0,0,0#0,0,0,0#0,0,0,0,0,0,0,0,0,0#6,0";
    let t = Town::decode(v6).expect("migrated");
    let (a, b) = (t.get(2).unwrap(), t.get(3).unwrap());
    assert_eq!((a.level, a.busy(), b.level), (6, false, 6));
    assert_eq!(t.elixir, 34_000 + 34_000 + 70_000, "every v6 level paid for comes back");
    assert_eq!(t.gold, 1000);
    assert_eq!(t.gems, 50);
    assert!(t.valid());
}

#[test]
fn migration_v7_moves_output_over_the_new_holds_into_storage() {
    // A full v6 level-1 Mint held 2,500; Clash's holds 1,000. The other 1,500
    // goes to storage (500 + 1,500 = 2,000 gold, cap 1,000) and the 1,000 that
    // still doesn't fit comes as Crowns.
    let v6 = "500,500,50,0,3;1,0,1,13,13,0,0,0,0;2,1,1,0,0,0,0,2500000,0\
              #0,0,0,0##0,0,0,0#0,0,0,0#0,0,0,0,0,0,0,0,0,0#6,0";
    let t = Town::decode(v6).expect("migrated");
    assert_eq!(t.get(2).unwrap().banked_milli, 1_000_000);
    assert_eq!(t.gold, 1000);
    assert_eq!(t.gems, 50 + gems_for_resources(1000));
    assert_eq!(gems_for_resources(1000), 5);
    assert!(t.valid());
}

#[test]
fn clash_resource_price_matches_its_anchors() {
    for (n, g) in [(0, 0), (1, 1), (100, 1), (1_000, 5), (10_000, 25), (100_000, 125), (1_000_000, 600), (10_000_000, 3_000), (550, 3)] {
        assert_eq!(gems_for_resources(n), g, "{n}");
    }
}
