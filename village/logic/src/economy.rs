//! The village's rules: what buildings cost, how long they take, what they
//! produce and hold, and how builders are shared. No graphics here: every
//! function takes "now" in village milliseconds, so the same rules run while
//! playing, after time away, and in tests.

use exact_game::*;
use crate::heroes::{player_level, Hero, CARD_CHEST_NAMES, CARD_LORE, HEROES};
use crate::layout::{decode_slots, encode_slots, Layout, LAYOUT_SLOTS};

/// The village is GRID × GRID tiles (Clash's 44, owner 2026-12-01).
pub const GRID: i32 = 44;
/// How far save contract 7 moved every old building (from the 30-tile map),
/// so an old village stays in the middle of the bigger one.
pub const V7_SHIFT: i32 = (44 - 30) / 2;
/// The Keep's highest level (Clash Town Hall 1-8 for now). Other buildings
/// have their own top levels (`Kind::max_level`) and per-Keep limits
/// (`Kind::max_level_at`), as in Clash: they may run ahead of the Keep.
pub const MAX_LEVEL: u8 = 8;

/// Clash's starting Gold, Elixir and Gems (CLASH-NUMBERS-ECONOMY.md section 12).
pub const START_GOLD: u32 = 750;
pub const START_ELIXIR: u32 = 750;
/// The Keep trickles this much Gold and Grain an hour, forever (up to the
/// caps), so a village can never be left with nothing to spend. Ours, not
/// Clash's (like Knowledge): the never-stuck floor.
pub const KEEP_TRICKLE_PER_HOUR: u64 = 60;
/// `Town::bare`'s Keep clock: a trickle that never comes (tests only).
pub const TRICKLE_PAUSED: u64 = 1 << 50;
pub const START_GEMS: u32 = 250;
/// Study rewards come from the server (ROADMAP step 4, ANTICHEAT.md v3): it
/// sends `knowledge`, `chest`, `power`, `streak` and `week_chest` events and the
/// game only pays them (`Town::apply_study`). Chest n = 1 to 4 is the 10 / 30 /
/// 60 / 90 credited-minute tier; n = 5 is the queue-cleared chest, paid like tier 2.
pub const QUEUE_CHEST: u32 = 5;
/// Power hours one event can add (the server pays at most 4 a day).
pub const POWER_HOURS_MAX: u32 = 4;
pub const CHEST_NAMES: [&str; 5] = ["10-minute chest", "30-minute chest", "60-minute chest", "90-minute chest", "Queue-cleared chest"];
/// What each daily chest tier pays per Keep level (before the streak bonus).
pub const CHEST_PAY: [u32; 4] = [150, 400, 800, 1600];
const HOUR_MS: u64 = 3_600_000;

/// The save contract: the version written into every save (`Town::encode`'s
/// last section). Bump it, add a migration in `Town::migrate`, and freeze the
/// old format's string in `old_saves_decode` whenever a number `valid()` or
/// `decode` reads changes (see village/CLAUDE.md "SAVE_CONTRACT").
/// v4 = every save before the version was written in (no contract section);
/// v5 = step 1 (production per hour, camps refill daily: `camp_day`);
/// v6 = step 4.5 (START_ELIXIR 500 → 750, which `valid` and `clamp` read);
/// v7 = step 5.4 (Clash's numbers: map 44, holds, caps, counts, per-Keep
/// levels, Lancer housing 5, start gold 750, Lodges 4 + the Keep's mason);
/// v8 = step 5.5 walls (Kind::Wall, 0/25/50/.../225 a Keep, a compact
/// `#id.x.z.level,...` section of their own; older villages have none);
/// v9 = step 5.5 traps + Trebuchet (Kind::Mortar, Bomb, SpringTrap,
/// GiantBomb with Clash's counts per Keep; a `#id,id,...` section of
/// traps sprung in a raid and waiting to be re-armed; older villages have
/// no traps, so nothing is sprung);
/// v10 = step 5.5 research (Kind::Lab, the Scholar's Hall, one from Keep 3;
/// a `#levels;troop,start,done` section of researched troop levels and the
/// research running. Older villages have no Hall, and every troop fought at
/// level 1 in v9, so they read as level 1 with nothing running);
/// v11 = step 5.6 masons live in Lodges (Clash's Builder's Huts): the Keep
/// no longer houses a mason, a village may have 5 Lodges (was 4), and new
/// villages start with 1 (the 2nd is free). An older village gets one Lodge for the Keep's
/// mason, on a free tile, so it keeps every mason it had;
/// v12 = step 5.6 chunk B, the single-player map: 42 levels (was 4 camps),
/// loot paid once and taken as holders are damaged (`taken_gold` and
/// `taken_grain` per level, written "gold.grain" where the looted masks
/// were). Old camp stars carry to levels 1 to 4; loot starts fresh;
/// v13 = Keep 2-5 pack piece 1: a 4th troop, the Cutpurse (Clash's
/// Goblin, Barracks level 4), so the army and troop-level lists grow from
/// 3 to 4. An older village has no Cutpurses (0 trained, level 1) and keeps
/// every troop it had;
/// v14 = Keep 2-5 pack piece 2: a 5th troop, the Sapper (Clash's Wall
/// Breaker, Barracks level 5, housing 2), so the army and troop-level lists
/// grow from 4 to 5. An older village has no Sappers (0 trained, level 1)
/// and keeps every troop it had;
/// v15 = Keep 2-5 pack piece 3: a 6th troop, the Balloonist (Clash's
/// Balloon, Barracks level 6, housing 5), so the army and troop-level lists
/// grow from 5 to 6, and a new building kind, the Skyguard (Clash's Air
/// Defense: 1 at Keep 4-5, 2 at Keep 6, 3 at Keep 7-8), so the kind list
/// grows to 17. An older village has neither (0 Balloonists, level 1; no
/// Skyguards) and keeps everything it had;
/// v16 = Keep 2-5 pack piece 4: a 7th troop, the Wizard (Clash's Wizard,
/// Barracks level 7, housing 4), so the army and troop-level lists grow
/// from 6 to 7, and a new building kind, the Mage Tower (Clash's Wizard
/// Tower: 1 at Keep 5, 2 at Keep 6-7, 3 at Keep 8), so the kind list grows
/// to 18. An older village has neither (0 Wizards, level 1; no Mage
/// Towers) and keeps everything it had;
/// v17 = Keep 2-5 pack piece 5: two new building kinds, the Chapel (Clash's
/// Spell Factory: 1 from Keep 5, spell space 2 / 4 / 6) and the Sky Keg
/// (Clash's Air Bomb: 2 at Keep 5-7, 4 at Keep 8), so the kind list grows
/// to 20; and spells: a `#counts;start;queue;levels[;spell,start,done]`
/// section of brewed spells, the brewing queue, researched spell levels
/// and a spell's research running. An older village has no Chapel, no
/// Sky Kegs and no spells (level 1) and keeps everything it had;
/// v18 = PvP slice S1b (MULTIPLAYER-SPEC section 5): a `#raid:kind,...`
/// section, the per-raid guard (the (raid id, event kind) pairs already
/// applied here, so a raid's loot or loss lands once). An older village has
/// applied none (an empty list) and keeps everything it had;
/// v19 = cards -> Lore + XP + heroes (ROADMAP "cards -> Lore + uncapped
/// XP"): a `#lore,xp;key.level,...` section: Lore (from Anki's daily card
/// chests), total XP (1 counted card = 1 XP), and each hero's level keyed by
/// its kind (`heroes::Hero::key`; levels above what the Keep allows are
/// clamped). An older village has no Lore, no XP and no heroes.
/// v20 = training prices rise with troop level (TROOP-STATS-AUDIT-2026-12-03):
/// a `#paid,...` section, the Grain paid for each queued troop, refunded on a
/// cancel. An older village's queued troops were paid the old flat prices
/// (`LEGACY_TRAIN_COST`), so they refund exactly those;
/// v21 = the Dragon Knight goes to level 60 (village/DK60.md): the hero caps
/// per Keep rose (`heroes::Hero::cap`). The format is v20's; the bump only
/// stops an older build from reading a village whose hero is past its old
/// cap of 10 (it would clamp him down and could upload that). Every v20
/// village reads unchanged: no cap went down.
/// v22 = the Dragon Roost (village/DRAGON-ROOST-PLAN.md): a new building
/// kind at the end of `KINDS` (one from Keep 4, Gold, placed at once), the
/// Dragon Knight's home: he is recruited only with one. An older village at
/// Keep 4 or more (or with him recruited) gets one free on a free tile; with
/// no gap his level stays and the Roost costs 0 while he is recruited.
/// v23 = base edit mode and saved layouts (village/BASE-EDIT-PLAN.md): a new
/// last `#` section, `LAYOUT_SLOTS` layout slots `name:id.x.z,...` with `;`
/// between. An older village has three empty slots; nothing else changes.
pub const SAVE_CONTRACT: u32 = 23;

/// The per-raid guard keeps at least this many applied (raid id, kind)
/// pairs once the server has confirmed the save holding them (MULTIPLAYER-SPEC 4).
pub const RAID_SEEN_KEEP: usize = 64;

/// The server's raid event kinds (MULTIPLAYER-SPEC 2.1, 3): loot and
/// refunds add (up to storage), losses and claw-backs take (floored at 0),
/// `trap` marks a trap sprung (n = its building id).
pub const RAID_KINDS: [&str; 9] =
    ["loot_gold", "loot_grain", "lost_gold", "lost_grain", "trap", "clawback_gold", "clawback_grain", "refund_gold", "refund_grain"];

/// Crowns to finish `secs` of a timer now: Clash's gem curve, straight lines
/// between 1 min = 1, 1 h = 20, 1 day = 260, 1 week = 1,000 (the last line
/// goes on past a week); anything up to 246 s costs 1.
pub fn gems_for(secs: u64) -> u32 {
    if secs == 0 {
        return 0;
    }
    if secs <= 246 {
        return 1;
    }
    let (s0, s1, g0, g1) = if secs <= 3600 {
        (60, 3600, 1, 20)
    } else if secs <= 86_400 {
        (3600, 86_400, 20, 260)
    } else {
        (86_400, 604_800, 260, 1000)
    };
    let gems = ((secs + 1 - s0) * (g1 - g0)).div_ceil(s1 - s0) + g0 - 1;
    gems.min(u64::from(u32::MAX)) as u32
}

/// Clash's price in gems for buying `n` of a resource (the Treasure
/// calculator): linear between 100 = 1, 1,000 = 5, 10,000 = 25,
/// 100,000 = 125, 1,000,000 = 600 and 10,000,000 = 3,000, rounded to the
/// nearest gem; anything under 100 is 1, and past 10 million the last slope
/// goes on. Migration v7 pays resources that no longer fit in Crowns at it.
pub fn gems_for_resources(n: u64) -> u32 {
    const AT: [(u64, u64); 6] = [(100, 1), (1_000, 5), (10_000, 25), (100_000, 125), (1_000_000, 600), (10_000_000, 3_000)];
    if n == 0 {
        return 0;
    }
    if n <= 100 {
        return 1;
    }
    let i = AT.iter().position(|&(a, _)| n <= a).unwrap_or(AT.len() - 1).max(1);
    let ((a0, g0), (a1, g1)) = (AT[i - 1], AT[i]);
    let gems = g0 + ((n - a0) * (g1 - g0) * 2 + (a1 - a0)) / (2 * (a1 - a0));
    gems.min(u64::from(u32::MAX)) as u32
}

/// What studying is worth today, and the power-hour window, in one place.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Study {
    /// Before step 4 the game counted reviews itself: `day`, `reviews`,
    /// `chests`, `power_today` and `toward` are those old local counts, still
    /// read and written so old saves keep their format, never used now.
    pub day: u32,
    pub reviews: u32,
    pub chests: u32,
    pub power_today: u32,
    pub toward: u32,
    /// The server's study streak (its last `streak` event) and the Anki day it came for.
    pub streak: u32,
    pub streak_day: u32,
    /// Power hour, in village ms: production and capacity doubled, training halved.
    pub power_from: u64,
    pub power_until: u64,
    /// The newest cloud review event already counted here (never counted twice).
    pub last_event: u64,
}

impl Study {
    pub fn powered(&self, now: u64) -> bool {
        now >= self.power_from && now < self.power_until
    }
    /// The streak as the player sees it today: broken once a whole day passed without one.
    pub fn streak_on(&self, day: u32) -> u32 {
        if self.streak_day + 1 >= day { self.streak } else { 0 }
    }
}

/// The review day of a real wall-clock time: rolls over at 4 am local, like Anki.
pub fn review_day(wall_ms: u64, utc_offset_min: i64) -> u32 {
    let local = wall_ms as i64 + utc_offset_min * 60_000 - 4 * HOUR_MS as i64;
    (local.max(0) / 86_400_000) as u32
}

// Clash's tables (CLASH-NUMBERS-ECONOMY.md and -COMBAT.md), by level from 1.
// `*_TOP` = the highest level allowed at Keep 1 to 8.
/// Gold Mine / Elixir Collector = Mint / Farm.
const MINE_RATE: [u64; 12] = [200, 400, 600, 800, 1000, 1300, 1600, 1900, 2200, 2800, 3500, 4200];
const MINE_HOLDS: [u64; 12] = [1000, 2000, 3000, 5000, 10000, 20000, 30000, 50000, 75000, 100000, 150000, 200000];
const MINE_COST: [u32; 12] = [150, 300, 700, 1400, 3000, 7000, 14000, 28000, 56000, 75000, 85000, 170000];
const MINE_SECS: [u64; 12] = [5, 15, 60, 120, 300, 900, 1800, 3600, 5400, 7200, 10800, 14400];
const MINE_TOP: [u8; 8] = [2, 4, 6, 8, 10, 10, 11, 12];
/// Gold / Elixir Storage = Treasury / Granary.
const STORE_COST: [u32; 11] = [300, 750, 1500, 3000, 6000, 12000, 25000, 50000, 100000, 250000, 500000];
const STORE_HOLDS: [u32; 11] = [1500, 3000, 6000, 12000, 25000, 45000, 100000, 225000, 450000, 850000, 1750000];
const STORE_SECS: [u64; 11] = [10, 120, 300, 900, 1800, 3600, 7200, 10800, 14400, 18000, 21600];
const STORE_TOP: [u8; 8] = [1, 3, 6, 8, 9, 10, 11, 11];
/// Town Hall = Keep.
const KEEP_COST: [u32; 8] = [0, 1000, 4000, 25000, 150000, 500000, 1000000, 2000000];
const KEEP_SECS: [u64; 8] = [0, 10, 1800, 10800, 21600, 43200, 64800, 86400];
const KEEP_HOLDS: [u32; 8] = [1000, 2500, 10000, 50000, 100000, 300000, 500000, 750000];
const BARRACKS_COST: [u32; 10] = [100, 500, 2500, 5000, 20000, 120000, 270000, 600000, 1000000, 1400000];
const BARRACKS_SECS: [u64; 10] = [10, 15, 120, 1800, 7200, 14400, 21600, 43200, 86400, 129600];
const BARRACKS_TOP: [u8; 8] = [3, 4, 5, 6, 7, 8, 9, 10];
/// Army Camp = Muster Ground.
const CAMP_COST: [u32; 6] = [200, 2000, 10000, 100000, 250000, 500000];
const CAMP_SECS: [u64; 6] = [60, 300, 1800, 7200, 21600, 43200];
const CAMP_HOUSING: [u32; 6] = [20, 30, 35, 40, 45, 50];
const CAMP_TOP: [u8; 8] = [1, 2, 3, 4, 5, 6, 6, 6];
/// Cannon = Ballista.
const CANNON_COST: [u32; 10] = [250, 1000, 4000, 16000, 50000, 60000, 100000, 160000, 250000, 330000];
const CANNON_SECS: [u64; 10] = [5, 30, 120, 1200, 1800, 3600, 7200, 10800, 12600, 14400];
const CANNON_TOP: [u8; 8] = [2, 3, 4, 5, 6, 7, 8, 10];
/// Archer Tower = Watchtower.
const TOWER_COST: [u32; 10] = [1000, 2000, 5000, 20000, 70000, 80000, 150000, 200000, 400000, 460000];
const TOWER_SECS: [u64; 10] = [15, 120, 1200, 3600, 5400, 7200, 10800, 14400, 18000, 21600];
const TOWER_TOP: [u8; 8] = [0, 2, 3, 4, 6, 7, 8, 10];
/// Mason's Lodges (Clash's Builder's Huts, one mason each, step 5.6): a
/// new village starts with one, the second is free, then 500, 1,000 and
/// 2,000 Crowns; five at most. (Indexed by Lodges owned; an old village
/// with none gets its first free too.)
const LODGE_CROWNS: [u32; 5] = [0, 0, 500, 1000, 2000];
/// Walls (Clash's Wall page, CLASH-NUMBERS-ECONOMY.md section 11): pieces a
/// Keep allows, Gold to reach each level (level 1 is placing it: free), and
/// the highest level a Keep allows (level 1 at Keep 1 has no walls anyway).
pub const WALL_COUNT: [usize; 8] = [0, 25, 50, 75, 100, 125, 175, 225];
pub const WALL_COST: [u32; 8] = [0, 1000, 5000, 10000, 20000, 30000, 50000, 75000];
const WALL_TOP: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
/// Mortar = Trebuchet (CLASH-NUMBERS-COMBAT.md 3.2, 3.3).
const MORTAR_COUNT: [usize; 8] = [0, 0, 1, 1, 1, 2, 3, 4];
const MORTAR_COST: [u32; 6] = [5000, 25000, 90000, 180000, 300000, 500000];
const MORTAR_SECS: [u64; 6] = [1800, 3600, 7200, 10800, 21600, 28800];
const MORTAR_TOP: [u8; 8] = [0, 0, 1, 2, 3, 4, 5, 6];
/// Traps (COMBAT section 4): Bomb = Powder Keg, Spring Trap = Snare, Giant
/// Bomb = Great Keg. Level 1 is placed at once ("N/A" build time); later
/// levels take a mason, like buildings.
const BOMB_COUNT: [usize; 8] = [0, 0, 2, 2, 4, 4, 6, 6];
const BOMB_COST: [u32; 5] = [400, 1000, 10000, 40000, 100000];
const BOMB_SECS: [u64; 5] = [0, 60, 300, 2400, 3600];
const BOMB_TOP: [u8; 8] = [0, 0, 2, 2, 3, 3, 4, 5];
const SPRING_COUNT: [usize; 8] = [0, 0, 0, 2, 2, 4, 4, 6];
const SPRING_COST: [u32; 3] = [2000, 130000, 240000];
const SPRING_SECS: [u64; 3] = [0, 3600, 7200];
const SPRING_TOP: [u8; 8] = [0, 0, 0, 1, 1, 1, 2, 3];
const GIANT_COUNT: [usize; 8] = [0, 0, 0, 0, 0, 1, 2, 3];
const GIANT_COST: [u32; 3] = [12500, 75000, 220000];
const GIANT_SECS: [u64; 3] = [0, 3600, 10800];
const GIANT_TOP: [u8; 8] = [0, 0, 0, 0, 0, 2, 2, 3];
/// The Scholar's Hall (Clash's Laboratory, CLASH-NUMBERS-ECONOMY.md 8):
/// one from Keep 3, paid in Grain (Clash's Elixir).
const LAB_COUNT: [usize; 8] = [0, 0, 1, 1, 1, 1, 1, 1];
const LAB_COST: [u32; 6] = [5000, 25000, 50000, 100000, 200000, 400000];
const LAB_SECS: [u64; 6] = [60, 1800, 7200, 14400, 28800, 57600];
const LAB_TOP: [u8; 8] = [0, 0, 1, 2, 3, 4, 5, 6];
/// Air Defense = Skyguard (CLASH-NUMBERS-COMBAT.md 3.2, 3.3, Air_Defense/
/// Home_Village rev 2026-11-19): air only, Gold, from Keep 4.
const AIR_COUNT: [usize; 8] = [0, 0, 0, 1, 1, 2, 3, 3];
const AIR_COST: [u32; 6] = [22000, 90000, 210000, 500000, 800000, 1000000];
const AIR_SECS: [u64; 6] = [3600, 7200, 21600, 43200, 64800, 86400];
const AIR_TOP: [u8; 8] = [0, 0, 0, 2, 3, 4, 5, 6];
/// Wizard Tower = Mage Tower (CLASH-NUMBERS-COMBAT.md 3.2, 3.3, Wizard_Tower
/// rev 2026-11-21): splash at ground and air, Gold, from Keep 5.
const MAGE_COUNT: [usize; 8] = [0, 0, 0, 0, 1, 2, 2, 3];
const MAGE_COST: [u32; 6] = [100000, 150000, 250000, 400000, 550000, 660000];
const MAGE_SECS: [u64; 6] = [3600, 5400, 14400, 28800, 36000, 43200];
const MAGE_TOP: [u8; 8] = [0, 0, 0, 0, 2, 3, 4, 6];
/// Spell Factory = Chapel (CLASH-NUMBERS-ECONOMY.md 9, Spell_Factory rev
/// 626592; CLASH-NUMBERS-COMBAT.md 2): Grain (Clash: Elixir), from Keep 5;
/// level 1 holds 2 spell spaces, level 2 4, level 3 6.
const CHAPEL_COUNT: [usize; 8] = [0, 0, 0, 0, 1, 1, 1, 1];
const CHAPEL_COST: [u32; 3] = [150_000, 300_000, 600_000];
const CHAPEL_SECS: [u64; 3] = [21_600, 43_200, 86_400];
const CHAPEL_TOP: [u8; 8] = [0, 0, 0, 0, 1, 2, 3, 3];
const CHAPEL_SPACE: [u32; 3] = [2, 4, 6];
/// Air Bomb = Sky Keg (CLASH-NUMBERS-COMBAT.md 4, Air_Bomb rev 2026-11-30;
/// counts and top levels from the Town Hall page rev 2026-11-28): Gold, 2
/// at Keep 5-7 and 4 at Keep 8; level 1 is placed at once.
const AIRBOMB_COUNT: [usize; 8] = [0, 0, 0, 0, 2, 2, 2, 4];
/// The Dragon Roost (village/DRAGON-ROOST-PLAN.md): the Dragon Knight's
/// home, one per village from Keep 4 (his unlock Keep), bought with Gold
/// (not Lore: Lore is his only levelling currency), placed at once, one level.
const ROOST_COUNT: [usize; 8] = [0, 0, 0, 1, 1, 1, 1, 1];
pub const ROOST_COST: u32 = 10_000;
const AIRBOMB_COST: [u32; 3] = [4_000, 20_000, 75_000];
const AIRBOMB_SECS: [u64; 3] = [0, 1_800, 3_600];
const AIRBOMB_TOP: [u8; 8] = [0, 0, 0, 0, 2, 2, 3, 3];
/// The highest troop level research reaches (Clash's at Laboratory 6).
pub const TROOP_TOP: u8 = 5;
/// Research to troop level 2 to 5 (CLASH-NUMBERS-COMBAT.md 1.4): Grain
/// cost, seconds, and the Hall level it needs. Barbarian, Archer, Giant,
/// Goblin (CLASH-NUMBERS-ECONOMY.md 8, Goblin rev 626272), Wall Breaker
/// (Wall_Breaker rev 626721), Balloon (Balloon rev 626276), Wizard
/// (CLASH-NUMBERS-COMBAT.md 1.4, Wizard rev 2026-11-16).
const RESEARCH: [[(u32, u64, u8); 4]; 7] = [
    [(10_000, 1800, 1), (50_000, 3600, 3), (130_000, 7200, 5), (300_000, 14_400, 6)],
    [(20_000, 3600, 1), (80_000, 7200, 3), (200_000, 10_800, 5), (500_000, 28_800, 6)],
    [(40_000, 7200, 2), (150_000, 14_400, 4), (400_000, 21_600, 5), (800_000, 43_200, 6)],
    [(45_000, 7200, 1), (100_000, 10_800, 3), (500_000, 21_600, 5), (700_000, 43_200, 6)],
    [(80_000, 10_800, 2), (200_000, 14_400, 4), (450_000, 43_200, 5), (1_000_000, 57_600, 6)],
    [(100_000, 14_400, 2), (400_000, 21_600, 4), (720_000, 64_800, 5), (1_300_000, 86_400, 6)],
    [(120_000, 14_400, 3), (300_000, 18_000, 4), (600_000, 43_200, 5), (1_200_000, 64_800, 6)],
];

/// Grain to train one troop at levels 1 to 5, by `TROOPS` index (classic
/// Clash, which priced training by troop level; today's Clash trains for
/// free, but the owner kept classic training on 2026-12-01). Source:
/// village/TROOP-STATS-AUDIT-2026-12-03.md "Training: proposed replacement
/// numbers". Where the fandom wiki's history gives a value it is used:
/// Barbarian 15 then 30, Archer 30 then 60, Giant 150 / 300 / 750 / 1,500
/// (CLASH-NUMBERS-COMBAT.md 1.2), Giant level 5 2,250 on the wiki's trend.
/// Every other cell is a fan clone's last-classic table (about 2022) x 0.6,
/// the factor that turns its Barbarian, Archer and Giant level 1 into the
/// wiki's 15 / 30 / 150; it keeps Clash's ratios between troops and levels.
/// UNVERIFIED for the Goblin, Wall Breaker, Balloon and Wizard rows.
/// The flat training prices through SAVE_CONTRACT 19 (one price at every
/// level): what a troop queued in a v19 save was paid, so `migrate` refunds it.
pub const LEGACY_TRAIN_COST: [u32; 7] = [15, 30, 150, 25, 500, 2_000, 1_500];
const TRAIN_COST: [[u32; 5]; 7] = [
    [15, 30, 36, 60, 90],              // Spearman (Barbarian)
    [30, 60, 72, 120, 180],            // Bowman (Archer)
    [150, 300, 750, 1_500, 2_250],     // Lancer (Giant)
    [15, 24, 36, 48, 60],              // Cutpurse (Goblin)
    [360, 480, 600, 720, 840],         // Sapper (Wall Breaker)
    [1_050, 1_350, 1_650, 2_100, 2_400], // Balloonist (Balloon)
    [600, 840, 1_080, 1_320, 1_560],   // Wizard
];

/// `table[level - 1]`, the last entry past its end (level 0 counts as 1).
fn lv<T: Copy, const N: usize>(table: &[T; N], level: u8) -> T {
    table[usize::from(level.clamp(1, N as u8)) - 1]
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Data)]
pub enum Kind {
    #[default]
    TownHall,
    GoldMine,
    ElixirCollector,
    GoldStorage,
    ElixirStorage,
    BuilderHut,
    // Slice 2. New kinds only ever go at the end: saves store a kind's position.
    Barracks,
    ArmyCamp,
    Cannon,
    ArcherTower,
    // Step 5.5.
    Wall,
    // Step 5.5 chunk 2: the Trebuchet (Clash's Mortar) and the ground traps.
    Mortar,
    Bomb,
    SpringTrap,
    GiantBomb,
    // Step 5.5 chunk 3: the Scholar's Hall (Clash's Laboratory).
    Lab,
    // Keep 2-5 pack piece 3: the Skyguard (Clash's Air Defense).
    AirDefense,
    // Keep 2-5 pack piece 4: the Mage Tower (Clash's Wizard Tower).
    MageTower,
    // Keep 2-5 pack piece 5: the Chapel (Clash's Spell Factory) and the
    // Sky Keg (Clash's Air Bomb).
    Chapel,
    AirBomb,
    // Save contract 22: the Dragon Roost (the Dragon Knight's home).
    Roost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Res {
    Gold,
    Elixir,
    /// Crowns (Clash's gems): Lodges past the first free one cost them.
    Gems,
}

pub const KINDS: [Kind; 21] = [
    Kind::TownHall,
    Kind::GoldMine,
    Kind::ElixirCollector,
    Kind::GoldStorage,
    Kind::ElixirStorage,
    Kind::BuilderHut,
    Kind::Barracks,
    Kind::ArmyCamp,
    Kind::Cannon,
    Kind::ArcherTower,
    Kind::Wall,
    Kind::Mortar,
    Kind::Bomb,
    Kind::SpringTrap,
    Kind::GiantBomb,
    Kind::Lab,
    Kind::AirDefense,
    Kind::MageTower,
    Kind::Chapel,
    Kind::AirBomb,
    Kind::Roost,
];

impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Kind::TownHall => "townhall",
            Kind::GoldMine => "goldmine",
            Kind::ElixirCollector => "collector",
            Kind::GoldStorage => "goldstorage",
            Kind::ElixirStorage => "elixirstorage",
            Kind::BuilderHut => "builderhut",
            Kind::Barracks => "barracks",
            Kind::ArmyCamp => "armycamp",
            Kind::Cannon => "cannon",
            Kind::ArcherTower => "archertower",
            Kind::Wall => "wall",
            Kind::Mortar => "trebuchet",
            Kind::Bomb => "powderkeg",
            Kind::SpringTrap => "snare",
            Kind::GiantBomb => "greatkeg",
            Kind::Lab => "scholarshall",
            Kind::AirDefense => "skyguard",
            Kind::MageTower => "magetower",
            Kind::Chapel => "chapel",
            Kind::AirBomb => "skykeg",
            Kind::Roost => "dragonroost",
        }
    }
    pub fn from_key(key: &str) -> Option<Kind> {
        KINDS.into_iter().find(|k| k.key() == key)
    }
    pub fn name(self) -> &'static str {
        match self {
            Kind::TownHall => "Keep",
            Kind::GoldMine => "Mint",
            Kind::ElixirCollector => "Farm",
            Kind::GoldStorage => "Treasury",
            Kind::ElixirStorage => "Granary",
            Kind::BuilderHut => "Mason's Lodge",
            Kind::Barracks => "Barracks",
            Kind::ArmyCamp => "Muster Ground",
            Kind::Cannon => "Ballista",
            Kind::ArcherTower => "Watchtower",
            Kind::Wall => "Wall",
            Kind::Mortar => "Trebuchet",
            Kind::Bomb => "Powder Keg",
            Kind::SpringTrap => "Snare",
            Kind::GiantBomb => "Great Keg",
            Kind::Lab => "Scholar's Hall",
            Kind::AirDefense => "Skyguard",
            Kind::MageTower => "Mage Tower",
            Kind::Chapel => "Chapel",
            Kind::AirBomb => "Sky Keg",
            Kind::Roost => "Dragon Roost",
        }
    }
    /// Footprint, in tiles per side.
    pub fn size(self) -> i32 {
        match self {
            Kind::TownHall | Kind::ArmyCamp => 4,
            Kind::BuilderHut | Kind::GiantBomb => 2,
            Kind::Wall | Kind::Bomb | Kind::SpringTrap | Kind::AirBomb => 1,
            _ => 3,
        }
    }
    /// The highest level it ever reaches (Clash's, up to Town Hall 8).
    pub fn max_level(self) -> u8 {
        self.max_level_at(MAX_LEVEL)
    }
    /// The highest level a Keep at level `th` allows (Clash lets most
    /// buildings run ahead of the Keep; 0 where it isn't allowed yet).
    pub fn max_level_at(self, th: u8) -> u8 {
        match self {
            Kind::TownHall => MAX_LEVEL,
            Kind::BuilderHut => 1,
            Kind::GoldMine | Kind::ElixirCollector => lv(&MINE_TOP, th),
            Kind::GoldStorage | Kind::ElixirStorage => lv(&STORE_TOP, th),
            Kind::Barracks => lv(&BARRACKS_TOP, th),
            Kind::ArmyCamp => lv(&CAMP_TOP, th),
            Kind::Cannon => lv(&CANNON_TOP, th),
            Kind::ArcherTower => lv(&TOWER_TOP, th),
            Kind::Wall => lv(&WALL_TOP, th),
            Kind::Mortar => lv(&MORTAR_TOP, th),
            Kind::Bomb => lv(&BOMB_TOP, th),
            Kind::SpringTrap => lv(&SPRING_TOP, th),
            Kind::GiantBomb => lv(&GIANT_TOP, th),
            Kind::Lab => lv(&LAB_TOP, th),
            Kind::AirDefense => lv(&AIR_TOP, th),
            Kind::MageTower => lv(&MAGE_TOP, th),
            Kind::Chapel => lv(&CHAPEL_TOP, th),
            Kind::AirBomb => lv(&AIRBOMB_TOP, th),
            Kind::Roost => u8::from(th >= 4),
        }
    }
    /// The Keep level that first allows `level`.
    pub fn keep_for(self, level: u8) -> u8 {
        (1..=MAX_LEVEL).find(|&th| self.max_level_at(th) >= level).unwrap_or(MAX_LEVEL)
    }
    /// What reaching `level` costs (level 1 is placing it; Lodges: `Town::price`).
    pub fn cost(self, level: u8) -> (Res, u32) {
        match self {
            Kind::TownHall => (Res::Gold, lv(&KEEP_COST, level)),
            Kind::GoldMine => (Res::Elixir, lv(&MINE_COST, level)),
            Kind::ElixirCollector => (Res::Gold, lv(&MINE_COST, level)),
            Kind::GoldStorage => (Res::Elixir, lv(&STORE_COST, level)),
            Kind::ElixirStorage => (Res::Gold, lv(&STORE_COST, level)),
            Kind::BuilderHut => (Res::Gold, 0),
            Kind::Barracks => (Res::Elixir, lv(&BARRACKS_COST, level)),
            Kind::ArmyCamp => (Res::Elixir, lv(&CAMP_COST, level)),
            Kind::Cannon => (Res::Gold, lv(&CANNON_COST, level)),
            Kind::ArcherTower => (Res::Gold, lv(&TOWER_COST, level)),
            Kind::Wall => (Res::Gold, lv(&WALL_COST, level)),
            Kind::Mortar => (Res::Gold, lv(&MORTAR_COST, level)),
            Kind::Bomb => (Res::Gold, lv(&BOMB_COST, level)),
            Kind::SpringTrap => (Res::Gold, lv(&SPRING_COST, level)),
            Kind::GiantBomb => (Res::Gold, lv(&GIANT_COST, level)),
            Kind::Lab => (Res::Elixir, lv(&LAB_COST, level)),
            Kind::AirDefense => (Res::Gold, lv(&AIR_COST, level)),
            Kind::MageTower => (Res::Gold, lv(&MAGE_COST, level)),
            Kind::Chapel => (Res::Elixir, lv(&CHAPEL_COST, level)),
            Kind::AirBomb => (Res::Gold, lv(&AIRBOMB_COST, level)),
            Kind::Roost => (Res::Gold, ROOST_COST),
        }
    }
    /// Seconds a builder spends reaching `level`. Zero is instant and needs no builder.
    pub fn build_secs(self, level: u8) -> u64 {
        match self {
            Kind::TownHall => lv(&KEEP_SECS, level),
            Kind::GoldMine | Kind::ElixirCollector => lv(&MINE_SECS, level),
            Kind::GoldStorage | Kind::ElixirStorage => lv(&STORE_SECS, level),
            // Walls are placed and upgraded at once, with no mason (Clash);
            // the Dragon Roost is placed at once too.
            Kind::BuilderHut | Kind::Wall | Kind::Roost => 0,
            Kind::Barracks => lv(&BARRACKS_SECS, level),
            Kind::ArmyCamp => lv(&CAMP_SECS, level),
            Kind::Cannon => lv(&CANNON_SECS, level),
            Kind::ArcherTower => lv(&TOWER_SECS, level),
            Kind::Mortar => lv(&MORTAR_SECS, level),
            Kind::Bomb => lv(&BOMB_SECS, level),
            Kind::SpringTrap => lv(&SPRING_SECS, level),
            Kind::GiantBomb => lv(&GIANT_SECS, level),
            Kind::Lab => lv(&LAB_SECS, level),
            Kind::AirDefense => lv(&AIR_SECS, level),
            Kind::MageTower => lv(&MAGE_SECS, level),
            Kind::Chapel => lv(&CHAPEL_SECS, level),
            Kind::AirBomb => lv(&AIRBOMB_SECS, level),
        }
    }
    /// What a mine or collector makes: (resource, per HOUR, holds).
    pub fn production(self, level: u8) -> Option<(Res, u64, u64)> {
        if level == 0 {
            return None;
        }
        let (rate, holds) = (lv(&MINE_RATE, level), lv(&MINE_HOLDS, level));
        match self {
            Kind::GoldMine => Some((Res::Gold, rate, holds)),
            Kind::ElixirCollector => Some((Res::Elixir, rate, holds)),
            _ => None,
        }
    }
    /// How much of each resource it lets the village hold: (gold, elixir).
    pub fn holds(self, level: u8) -> (u32, u32) {
        if level == 0 {
            return (0, 0);
        }
        match self {
            Kind::TownHall => {
                let n = lv(&KEEP_HOLDS, level);
                (n, n)
            }
            Kind::GoldStorage => (lv(&STORE_HOLDS, level), 0),
            Kind::ElixirStorage => (0, lv(&STORE_HOLDS, level)),
            _ => (0, 0),
        }
    }
    /// How many the Town Hall at `th` level allows.
    pub fn max_count(self, th: u8) -> usize {
        let i = usize::from(th.clamp(1, MAX_LEVEL) - 1);
        match self {
            Kind::TownHall => 1,
            Kind::GoldMine | Kind::ElixirCollector => [1, 2, 3, 4, 5, 6, 6, 6][i],
            Kind::GoldStorage | Kind::ElixirStorage => [1, 1, 2, 2, 2, 2, 2, 3][i],
            Kind::BuilderHut => LODGE_CROWNS.len(),
            Kind::Barracks => 1,
            Kind::ArmyCamp => [1, 1, 2, 2, 3, 3, 4, 4][i],
            Kind::Cannon => [1, 2, 2, 2, 3, 3, 5, 5][i],
            Kind::ArcherTower => [0, 1, 1, 2, 3, 3, 4, 5][i],
            Kind::Wall => WALL_COUNT[i],
            Kind::Mortar => MORTAR_COUNT[i],
            Kind::Bomb => BOMB_COUNT[i],
            Kind::SpringTrap => SPRING_COUNT[i],
            Kind::GiantBomb => GIANT_COUNT[i],
            Kind::Lab => LAB_COUNT[i],
            Kind::AirDefense => AIR_COUNT[i],
            Kind::MageTower => MAGE_COUNT[i],
            Kind::Chapel => CHAPEL_COUNT[i],
            Kind::AirBomb => AIRBOMB_COUNT[i],
            Kind::Roost => ROOST_COUNT[i],
        }
    }
    /// The Town Hall level that first allows one.
    pub fn unlocks_at(self) -> u8 {
        (1..=MAX_LEVEL).find(|&th| self.max_count(th) > 0).unwrap_or(MAX_LEVEL)
    }
    /// Army camp space at a level.
    pub fn housing(self, level: u8) -> u32 {
        match (self, level) {
            (Kind::ArmyCamp, 1..) => lv(&CAMP_HOUSING, level),
            _ => 0,
        }
    }
    pub fn is_defense(self) -> bool {
        matches!(self, Kind::Cannon | Kind::ArcherTower | Kind::Mortar | Kind::AirDefense | Kind::MageTower)
    }
    /// A defence that shoots flying troops (Clash: the Archer Tower, the
    /// Air Defense and the Wizard Tower; the Cannon and the Mortar can't).
    pub fn hits_air(self) -> bool {
        matches!(self, Kind::ArcherTower | Kind::AirDefense | Kind::MageTower)
    }
    /// A defence that shoots troops on the ground (all but the Air Defense).
    pub fn hits_ground(self) -> bool {
        self.is_defense() && self != Kind::AirDefense
    }
    /// A resource building, what the Cutpurse goes for and hits twice as
    /// hard (Clash's Goblin: mines, collectors, storages and the Town Hall,
    /// which holds loot).
    pub fn is_resource(self) -> bool {
        matches!(self, Kind::TownHall | Kind::GoldMine | Kind::ElixirCollector | Kind::GoldStorage | Kind::ElixirStorage)
    }
    /// A hidden trap: fires once when a troop comes near, then waits to be re-armed.
    pub fn is_trap(self) -> bool {
        matches!(self, Kind::Bomb | Kind::SpringTrap | Kind::GiantBomb | Kind::AirBomb)
    }
    /// A trap that only flying troops set off and only flying troops feel
    /// (Clash's Air Bomb); every other trap is ground only.
    pub fn air_trap(self) -> bool {
        self == Kind::AirBomb
    }
    /// Spell space a Chapel (Clash's Spell Factory) holds at `level` (0 for
    /// anything else, or level 0).
    pub fn spell_space(self, level: u8) -> u32 {
        match (self, level) {
            (Kind::Chapel, 1..) => lv(&CHAPEL_SPACE, level),
            _ => 0,
        }
    }
    /// Counts toward destruction % and stars, and troops go for it (walls
    /// and traps don't, as in Clash).
    pub fn scores(self) -> bool {
        self != Kind::Wall && !self.is_trap()
    }
    /// Kinds whose count the Keep limits at every level (a save over the
    /// limit loses the newest extras, refunded; walls were free).
    pub fn keep_limited(self) -> bool {
        matches!(self, Kind::Wall | Kind::Mortar | Kind::AirDefense | Kind::MageTower) || self.is_trap()
    }
    /// Part of a PvP base (`pvp::snapshot`, the server's `pvp_kinds`). The
    /// Dragon Roost isn't yet: the server refuses a kind it doesn't know, so
    /// it joins only after a migration adds it there (DRAGON-ROOST-PLAN phase 2).
    pub fn in_pvp(self) -> bool {
        self != Kind::Roost
    }
}

/// The longest training queue: more than the biggest army, so the Muster
/// Grounds (housing) are the only limit.
pub const QUEUE_MAX: usize = 500;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]
pub enum Troop {
    #[default]
    Fighter,
    Archer,
    Brute,
    /// The Cutpurse (placeholder name; Clash's Goblin): fast and fragile,
    /// goes for loot holders and hits them twice as hard.
    Looter,
    /// The Sapper (placeholder name; Clash's Wall Breaker): runs for the
    /// nearest wall round a building and blows up on it, 40x on walls.
    Sapper,
    /// The Balloonist (placeholder name; Clash's Balloon): flies over walls
    /// to the defences and drops bombs on them; only the Watchtower and the
    /// Skyguard can hit it.
    Balloon,
    /// The Wizard (Clash's Wizard): a ranged fireball every 1.5 s that
    /// splashes the buildings and walls round where it lands.
    Wizard,
}

/// Every troop, in save order (new troops only ever go at the end).
pub const TROOPS: [Troop; 7] = [Troop::Fighter, Troop::Archer, Troop::Brute, Troop::Looter, Troop::Sapper, Troop::Balloon, Troop::Wizard];

impl Troop {
    pub fn key(self) -> &'static str {
        match self {
            Troop::Fighter => "fighter",
            Troop::Archer => "archer",
            Troop::Brute => "brute",
            Troop::Looter => "looter",
            Troop::Sapper => "sapper",
            Troop::Balloon => "balloon",
            Troop::Wizard => "wizard",
        }
    }
    pub fn from_key(key: &str) -> Option<Troop> {
        TROOPS.into_iter().find(|t| t.key() == key)
    }
    pub fn name(self) -> &'static str {
        match self {
            Troop::Fighter => "Spearman",
            Troop::Archer => "Bowman",
            Troop::Brute => "Lancer",
            Troop::Looter => "Cutpurse",
            Troop::Sapper => "Sapper",
            Troop::Balloon => "Balloonist",
            Troop::Wizard => "Wizard",
        }
    }
    /// The player-visible plural ("No Bowmen left").
    pub fn plural(self) -> &'static str {
        match self {
            Troop::Fighter => "Spearmen",
            Troop::Archer => "Bowmen",
            Troop::Brute => "Lancers",
            Troop::Looter => "Cutpurses",
            Troop::Sapper => "Sappers",
            Troop::Balloon => "Balloonists",
            Troop::Wizard => "Wizards",
        }
    }
    pub fn index(self) -> usize {
        self as usize
    }
    /// It flies (Clash's Balloon): over walls, out of reach of ground-only
    /// defences (Ballista, Trebuchet) and ground traps.
    pub fn flies(self) -> bool {
        self == Troop::Balloon
    }
    /// Army camp space one takes.
    pub fn housing(self) -> u32 {
        match self {
            Troop::Brute | Troop::Balloon => 5,
            Troop::Sapper => 2,
            Troop::Wizard => 4,
            _ => 1,
        }
    }
    /// Grain to train one at troop `level` (`TRAIN_COST`; level 0 counts as
    /// 1, past the top as the top).
    pub fn cost(self, level: u8) -> u32 {
        lv(&TRAIN_COST[self.index()], level)
    }
    /// Classic training times, in Clash's last-classic ratios (Barbarian 5 :
    /// Archer 6 : Giant 30 : Goblin 7 : Wall Breaker 15 : Balloon 30 :
    /// Wizard 30, a fan clone's table of about 2022) scaled by 4 so the
    /// Spearman keeps 20 s: Spearman 20 s, Bowman 24 s, Lancer 2 min,
    /// Cutpurse 28 s (kept at 30 s), Sapper 1 min, Balloonist and Wizard
    /// 2 min (8 min, the 2014 value, until 2026-12-03;
    /// TROOP-STATS-AUDIT-2026-12-03.md). Times don't change with level.
    pub fn train_secs(self) -> u64 {
        match self {
            Troop::Fighter => 20,
            Troop::Archer => 24,
            Troop::Brute => 120,
            Troop::Looter => 30,
            Troop::Sapper => 60,
            Troop::Balloon => 120,
            Troop::Wizard => 120,
        }
    }
    /// Researching it to `level` (2 to `TROOP_TOP`): (Grain, seconds,
    /// Scholar's Hall level needed). None for level 1 or past the top.
    pub fn research(self, level: u8) -> Option<(u32, u64, u8)> {
        let i = usize::from(level.checked_sub(2)?);
        RESEARCH[self.index()].get(i).copied()
    }
    /// The highest level research can reach with a Hall at `hall` (1 without one).
    pub fn top_with_hall(self, hall: u8) -> u8 {
        (2..=TROOP_TOP).take_while(|&l| self.research(l).is_some_and(|(_, _, need)| need <= hall)).last().unwrap_or(1)
    }
    /// The barracks level that unlocks it (Clash: Barbarian 1, Archer 2,
    /// Giant 3, Goblin 4; CLASH-NUMBERS-ECONOMY.md 6). The Barracks reaches
    /// 3, 4, 5 ... 10 at Keep 1 to 8, so the Cutpurse comes at Keep 2 and
    /// the Sapper (Wall Breaker, 5) at Keep 3 and the Balloonist (Balloon,
    /// 6) at Keep 4 and the Wizard (7) at Keep 5.
    pub fn barracks_level(self) -> u8 {
        match self {
            Troop::Fighter => 1,
            Troop::Archer => 2,
            Troop::Brute => 3,
            Troop::Looter => 4,
            Troop::Sapper => 5,
            Troop::Balloon => 6,
            Troop::Wizard => 7,
        }
    }
}

/// A spell, brewed in the Chapel and cast in a raid (Clash's Elixir
/// spells; only the Lightning Spell reaches Keep 5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]
pub enum Spell {
    /// The Thunderbolt (Clash's Lightning Spell): six bolts on a spot that
    /// hurt every building within 2 tiles (never walls).
    #[default]
    Lightning,
}

/// Every spell, in save order (new spells only ever go at the end).
pub const SPELLS: [Spell; 1] = [Spell::Lightning];

/// The highest spell level research reaches by Keep 8 (Clash's Lightning
/// at Laboratory 6).
pub const SPELL_TOP: u8 = 5;

/// Research to spell level 2 to 5: (Grain, seconds, Scholar's Hall level).
/// Lightning (CLASH-NUMBERS-COMBAT.md 2 and CLASH-NUMBERS-ECONOMY.md 8,
/// Lightning_Spell/Home_Village rev 626764, 2026-11-25).
const SPELL_RESEARCH: [[(u32, u64, u8); 4]; 1] = [[(50_000, 7_200, 1), (100_000, 14_400, 2), (200_000, 21_600, 3), (600_000, 86_400, 6)]];

/// Grain to brew one Thunderbolt at each level: classic Clash (Pocket
/// Gamer's Lightning Spell page, 11 Jul 2014: 15,000 / 16,500 / 18,000 /
/// 20,000 / 22,000 Elixir; Clash made brewing free and instant in 2025,
/// CLASH-NUMBERS-COMBAT.md 1.2; training stays classic, owner 2026-12-01).
const LIGHTNING_BREW: [u32; 5] = [15_000, 16_500, 18_000, 20_000, 22_000];

impl Spell {
    pub fn key(self) -> &'static str {
        match self {
            Spell::Lightning => "thunderbolt",
        }
    }
    pub fn from_key(key: &str) -> Option<Spell> {
        SPELLS.into_iter().find(|s| s.key() == key)
    }
    pub fn name(self) -> &'static str {
        match self {
            Spell::Lightning => "Thunderbolt",
        }
    }
    pub fn plural(self) -> &'static str {
        match self {
            Spell::Lightning => "Thunderbolts",
        }
    }
    pub fn index(self) -> usize {
        self as usize
    }
    /// Chapel space one takes (Clash: Lightning 1).
    pub fn housing(self) -> u32 {
        1
    }
    /// Grain to brew one at `level`.
    pub fn cost(self, level: u8) -> u32 {
        match self {
            Spell::Lightning => lv(&LIGHTNING_BREW, level),
        }
    }
    /// Classic brewing time: Lightning 30 min (Pocket Gamer, 2014).
    pub fn brew_secs(self) -> u64 {
        match self {
            Spell::Lightning => 1800,
        }
    }
    /// The Chapel level that unlocks it (Clash: Lightning at Spell Factory 1).
    pub fn chapel_level(self) -> u8 {
        1
    }
    /// Researching it to `level` (2 to `SPELL_TOP`), as `Troop::research`.
    pub fn research(self, level: u8) -> Option<(u32, u64, u8)> {
        let i = usize::from(level.checked_sub(2)?);
        SPELL_RESEARCH[self.index()].get(i).copied()
    }
    /// The highest level research can reach with a Hall at `hall`.
    pub fn top_with_hall(self, hall: u8) -> u8 {
        (2..=SPELL_TOP).take_while(|&l| self.research(l).is_some_and(|(_, _, need)| need <= hall)).last().unwrap_or(1)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Building {
    pub id: u32,
    pub kind: Kind,
    /// Finished level; 0 while it is first being built.
    pub level: u8,
    /// Top-left tile.
    pub x: i32,
    pub z: i32,
    /// When its builder finishes, in village ms; 0 when no one is working on it.
    pub done_at: u64,
    /// When that work started, for progress bars.
    pub started_at: u64,
    /// Production in thousandths of a unit, banked at `mark`.
    pub banked_milli: u64,
    /// The village time production last counted from.
    pub mark: u64,
}

impl Building {
    pub fn busy(&self) -> bool {
        self.done_at != 0
    }
    pub fn covers(&self, x: i32, z: i32) -> bool {
        let s = self.kind.size();
        x >= self.x && x < self.x + s && z >= self.z && z < self.z + s
    }
    /// Thousandths of a unit waiting to be collected at `now`. Nothing is
    /// made while it is being built or upgraded.
    pub fn waiting_milli(&self, now: u64) -> u64 {
        self.waiting_milli_in(now, (0, 0))
    }
    /// As `waiting_milli`, with a power-hour window `(from, until)`: production
    /// doubles inside it, and the mine holds twice as much until it is next collected.
    pub fn waiting_milli_in(&self, now: u64, (from, until): (u64, u64)) -> u64 {
        let Some((_, rate, holds)) = self.kind.production(self.level) else {
            return 0;
        };
        // Output made by village time t, in thousandths, counted from time 0: a
        // span's output is made(end) - made(start), so collecting often loses
        // no rounding (back-to-back spans add up exactly).
        let made_by = |t: u64| (u128::from(rate) * u128::from(t) / 3600).min(u128::from(u64::MAX / 4)) as u64;
        let made = if self.busy() || now <= self.mark {
            0
        } else {
            let (bs, be) = (self.mark.max(from), now.min(until));
            let boosted = if be > bs { made_by(be) - made_by(bs) } else { 0 };
            made_by(now) - made_by(self.mark) + boosted
        };
        let boosted_since_mark = until > self.mark && from < until;
        let cap = if boosted_since_mark { holds * 2000 } else { holds * 1000 };
        (self.banked_milli + made).min(cap.max(self.banked_milli))
    }
    /// Whole units waiting at `now`.
    pub fn waiting(&self, now: u64) -> u32 {
        (self.waiting_milli(now) / 1000) as u32
    }
    /// Whole units waiting at `now` with a power-hour window.
    pub fn waiting_in(&self, now: u64, power: (u64, u64)) -> u32 {
        (self.waiting_milli_in(now, power) / 1000) as u32
    }
}

#[derive(Clone, Debug, Default, PartialEq, Resource)]
pub struct Town {
    pub gold: u32,
    pub elixir: u32,
    pub gems: u32,
    pub knowledge: u32,
    pub buildings: Vec<Building>,
    pub next_id: u32,
    /// Trained troops, counted per `TROOPS` index.
    pub army: Vec<u32>,
    /// Troops waiting to train, the first one training.
    pub queue: Vec<Troop>,
    /// The Grain paid for each queued troop (same order as `queue`), refunded
    /// on a cancel: research may have raised the price since (contract 20).
    pub queue_paid: Vec<u32>,
    /// When the first troop in the queue started training; 0 when the queue is empty.
    pub queue_start: u64,
    /// Best stars (0 to 3) won at each single-player level.
    pub stars: Vec<u8>,
    /// Per level, the Gold and Grain already taken (Clash: a level's loot
    /// pays once, as its holders are damaged; what was taken stays taken).
    pub taken_gold: Vec<u32>,
    pub taken_grain: Vec<u32>,
    /// Today's studying, the streak and the power hour (SPEC-3 T2).
    pub study: Study,
    /// The review day camps last refilled (v5 to v11). Since v12 camp loot
    /// pays once (Clash): kept in the save, never read.
    pub camp_day: u32,
    /// Traps (by building id) that fired in a raid on this village and wait
    /// to be re-armed (free, Clash's "Rearm all"); they don't fire till then.
    pub sprung: Vec<u32>,
    /// Researched level of each troop, per `TROOPS` index (1 until researched).
    pub troop_levels: Vec<u8>,
    /// The research running in the Scholar's Hall (one at a time, Clash):
    /// the troop going up a level, and when it started and ends (village ms).
    pub research: Option<Troop>,
    pub research_start: u64,
    pub research_done: u64,
    /// Brewed spells, per `SPELLS` index (Keep 2-5 pack piece 5).
    pub spells: Vec<u32>,
    /// Spells waiting to brew in the Chapel, the first one brewing, and
    /// when it started (0 when the queue is empty).
    pub spell_queue: Vec<Spell>,
    /// The Grain paid for each queued spell (its price at the level it was
    /// brewed at): a cancel refunds exactly this, even after research.
    pub spell_paid: Vec<u32>,
    pub spell_start: u64,
    /// Researched level of each spell, per `SPELLS` index (1 until researched).
    pub spell_levels: Vec<u8>,
    /// A spell researching in the Scholar's Hall instead of a troop (one
    /// research at a time: at most one of `research` and this is set; the
    /// timer is `research_start` to `research_done`).
    pub research_spell: Option<Spell>,
    /// PvP (v18): the (raid id, event kind) pairs applied here, oldest
    /// first, as "raid:kind" (all of one raid's `trap` events share one).
    pub raid_seen: Vec<String>,
    /// PvP (v18): Gold and Grain lost to raids since "You were raided" was
    /// last closed; the popup shows while either is above 0 (kept in the
    /// save, so a tab closed before OK still shows it, once).
    pub raided_gold: u32,
    pub raided_grain: u32,
    /// v19: Lore (only from Anki's daily card chests; levels heroes).
    pub lore: u32,
    /// v19: total XP (1 counted card = 1 XP, uncapped): the player's level.
    pub xp: u64,
    /// v19: each hero's level, per `heroes::HEROES` index (0: not recruited).
    pub hero_levels: Vec<u8>,
    /// v19: the newest card event (`xp`, `card_chest`) applied here. Its own
    /// cursor, never `study.last_event`: a client from before cards skips
    /// those kinds yet moves `last_event` past them on a later Knowledge
    /// event, so a shared cursor would drop them as "already applied".
    pub card_event: u64,
    /// v23: the saved layout slots (empty ones have no spots).
    pub layouts: [Layout; LAYOUT_SLOTS],
}

/// How many single-player levels there are (battle::CAMPAIGN; 4 camps until v11).
pub const CAMP_COUNT: usize = 42;

/// How a timer gets skipped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pay {
    Gems,
    Knowledge,
}

impl Town {
    /// A new village: a level-1 Keep in the middle with a working Mint and
    /// Farm beside it (never stuck: both resources flow from the start), one
    /// Mason's Lodge (Clash's first hut; the second is free in the Build
    /// list), and the starting resources.
    pub fn new() -> Town {
        let s = Kind::TownHall.size();
        let mid = (GRID - s) / 2;
        let b = |id, kind, x, z| Building { id, kind, level: 1, x, z, ..Building::default() };
        Town {
            gold: START_GOLD,
            elixir: START_ELIXIR,
            gems: START_GEMS,
            knowledge: 0,
            buildings: vec![
                b(1, Kind::TownHall, mid, mid),
                b(2, Kind::GoldMine, mid - 5, mid),
                b(3, Kind::ElixirCollector, mid, mid + 6),
                // Inside the frame the other three make, so the opening view is unchanged.
                b(4, Kind::BuilderHut, mid - 5, mid + 6),
            ],
            next_id: 5,
            army: vec![0; TROOPS.len()],
            queue: Vec::new(),
            queue_paid: Vec::new(),
            queue_start: 0,
            stars: vec![0; CAMP_COUNT],
            taken_gold: vec![0; CAMP_COUNT],
            taken_grain: vec![0; CAMP_COUNT],
            study: Study::default(),
            camp_day: 0,
            sprung: Vec::new(),
            troop_levels: vec![1; TROOPS.len()],
            research: None,
            research_start: 0,
            research_done: 0,
            spells: vec![0; SPELLS.len()],
            spell_queue: Vec::new(),
            spell_paid: Vec::new(),
            spell_start: 0,
            spell_levels: vec![1; SPELLS.len()],
            research_spell: None,
            raid_seen: Vec::new(),
            raided_gold: 0,
            raided_grain: 0,
            lore: 0,
            xp: 0,
            hero_levels: vec![0; HEROES.len()],
            card_event: 0,
            layouts: Default::default(),
        }
    }

    /// A village with only its Keep and one Mason's Lodge (one mason, out in
    /// the far corner), its trickle paused (its clock far ahead), and the old
    /// 500/500 start: the rules' tests build from this to count exactly what
    /// they add. Never a player's village.
    pub fn bare() -> Town {
        let mut t = Town::new();
        t.buildings.truncate(1);
        t.buildings[0].mark = TRICKLE_PAUSED;
        // (Clear of the tiles tests build on, and still on the map if a test
        // cuts its save down to a pre-v7 shape, which moves it V7_SHIFT in.)
        t.buildings.push(Building { id: 2, kind: Kind::BuilderHut, level: 1, x: 32, z: 2, ..Building::default() });
        t.next_id = 3;
        t.gold = 500;
        t.elixir = 500;
        t
    }

    /// What buying a new `kind` costs now: the first Mint or Farm is free
    /// when the village owns none (an old village that never built one), and
    /// Lodges go free, free, 500, 1,000, 2,000 Crowns (Clash's huts).
    pub fn price(&self, kind: Kind) -> (Res, u32) {
        if kind == Kind::BuilderHut {
            let n = LODGE_CROWNS[self.count(kind).min(LODGE_CROWNS.len() - 1)];
            return if n == 0 { (Res::Gold, 0) } else { (Res::Gems, n) };
        }
        let (r, n) = kind.cost(1);
        // A village that recruited the Dragon Knight before Roosts (save
        // contract 22) and had no gap for one gets it free (`migrate_v22`).
        if kind == Kind::Roost && self.count(kind) == 0 && self.hero_level(Hero::DragonKnight) > 0 {
            return (r, 0);
        }
        let producer = matches!(kind, Kind::GoldMine | Kind::ElixirCollector);
        if producer && self.count(kind) == 0 { (r, 0) } else { (r, n) }
    }

    /// The Keep's trickle: whole units of Gold and Grain made since its
    /// `mark` go straight into storage (up to the caps; what doesn't fit is
    /// lost), and the mark moves on by the time those units took.
    pub fn trickle(&mut self, now: u64) {
        let Some(i) = self.buildings.iter().position(|b| b.kind == Kind::TownHall) else { return };
        let per_unit = HOUR_MS / KEEP_TRICKLE_PER_HOUR;
        let mark = self.buildings[i].mark;
        if now <= mark {
            return;
        }
        let units = (now - mark) / per_unit;
        if units == 0 {
            return;
        }
        self.buildings[i].mark = mark + units * per_unit;
        let n = units.min(u64::from(u32::MAX)) as u32;
        self.earn(Res::Gold, n);
        self.earn(Res::Elixir, n);
    }

    /// Level `n` is open to attack: the first, any already won, or the one
    /// after a won level (Clash; the Keep is only a recommendation).
    pub fn unlocked(&self, n: usize) -> bool {
        let won = |i: usize| self.stars.get(i).is_some_and(|&s| s > 0);
        n < CAMP_COUNT && (n == 0 || won(n) || won(n - 1))
    }

    /// The level to play next: the first open one not yet won (the last
    /// when all are won).
    pub fn next_level(&self) -> usize {
        (0..CAMP_COUNT).find(|&n| self.unlocked(n) && self.stars.get(n).copied().unwrap_or(0) == 0).unwrap_or(CAMP_COUNT - 1)
    }

    /// (Gold, Grain) of level `n`'s loot not yet taken.
    pub fn loot_left(&self, n: usize) -> (u32, u32) {
        let Some(l) = crate::battle::CAMPAIGN.get(n) else { return (0, 0) };
        let tg = self.taken_gold.get(n).copied().unwrap_or(0);
        let te = self.taken_grain.get(n).copied().unwrap_or(0);
        (l.gold.saturating_sub(tg), l.grain.saturating_sub(te))
    }

    /// The end of a raid on level `n`: keep the best stars, count what was
    /// taken from the level (never past its loot: it pays once), and credit
    /// the loot up to the storage caps (what doesn't fit is lost, as in
    /// Clash, but still counts as taken). Returns the (gold, grain) kept.
    pub fn record_raid(&mut self, n: usize, stars: u8, gold: u32, elixir: u32) -> (u32, u32) {
        let (gl, el) = self.loot_left(n);
        let (gold, elixir) = (gold.min(gl), elixir.min(el));
        if let Some(best) = self.stars.get_mut(n) {
            *best = (*best).max(stars.min(3));
        }
        if let Some(t) = self.taken_gold.get_mut(n) {
            *t += gold;
        }
        if let Some(t) = self.taken_grain.get_mut(n) {
            *t += elixir;
        }
        (self.earn(Res::Gold, gold), self.earn(Res::Elixir, elixir))
    }

    /// The highest finished barracks level (0 without one).
    pub fn barracks_level(&self) -> u8 {
        self.buildings
            .iter()
            .filter(|b| b.kind == Kind::Barracks)
            .map(|b| b.level)
            .max()
            .unwrap_or(0)
    }
    /// Army camp space from finished camps.
    pub fn housing_cap(&self) -> u32 {
        self.buildings.iter().map(|b| b.kind.housing(b.level)).sum()
    }
    /// Space taken by trained AND queued troops.
    pub fn housing_used(&self) -> u32 {
        let trained: u32 = TROOPS.iter().map(|t| self.trained(*t) * t.housing()).sum();
        trained + self.queue.iter().map(|t| t.housing()).sum::<u32>()
    }
    pub fn trained(&self, t: Troop) -> u32 {
        self.army.get(t.index()).copied().unwrap_or(0)
    }
    /// Why `t` can't be queued now.
    pub fn can_train(&self, t: Troop) -> Result<(), String> {
        let have = self.barracks_level();
        if have == 0 {
            return Err("Build a Barracks".into());
        }
        if have < t.barracks_level() {
            return Err(format!("Needs Barracks level {}", t.barracks_level()));
        }
        // No finished Muster Ground: there is nowhere to put them, not "full".
        if self.housing_cap() == 0 {
            return Err("Build a Muster Ground".into());
        }
        if self.queue.len() >= QUEUE_MAX {
            return Err("Queue full".into());
        }
        if self.housing_used() + t.housing() > self.housing_cap() {
            return Err("Muster Ground full".into());
        }
        self.afford(Res::Elixir, self.train_cost(t))
    }
    /// Grain to train one `t` now: its price at the level it has reached.
    pub fn train_cost(&self, t: Troop) -> u32 {
        t.cost(self.troop_level(t))
    }
    pub fn train(&mut self, t: Troop, now: u64) -> Result<(), String> {
        self.can_train(t)?;
        let price = self.train_cost(t);
        self.spend(Res::Elixir, price);
        if self.queue.is_empty() {
            self.queue_start = now;
        }
        self.queue.push(t);
        self.queue_paid.push(price);
        Ok(())
    }
    /// Takes queued troop `i` out and refunds what was paid for it (not
    /// today's price: research may have raised it since). Cancelling the one
    /// in training restarts the next from now.
    pub fn cancel_training(&mut self, i: usize, now: u64) -> Result<(), String> {
        if i >= self.queue.len() {
            return Err("Nothing to cancel".into());
        }
        self.queue.remove(i);
        let paid = if i < self.queue_paid.len() { self.queue_paid.remove(i) } else { 0 };
        self.earn_refund(paid);
        if i == 0 {
            self.queue_start = if self.queue.is_empty() { 0 } else { now };
        }
        Ok(())
    }
    /// A refund always comes back in full, even over the cap.
    /// How long `t` trains when it starts at `start`: half as long in a power hour.
    pub fn train_ms(&self, t: Troop, start: u64) -> u64 {
        let ms = t.train_secs() * 1000;
        if self.study.powered(start) { ms / 2 } else { ms }
    }
    fn earn_refund(&mut self, n: u32) {
        self.elixir = self.elixir.saturating_add(n);
    }
    /// Seconds until the troop in training is ready (rounded up), if any.
    pub fn training_left(&self, now: u64) -> u64 {
        match self.queue.first() {
            Some(&t) => (self.queue_start + self.train_ms(t, self.queue_start)).saturating_sub(now).div_ceil(1000),
            None => 0,
        }
    }
    /// Moves every troop whose training ended by `now` into the army (and
    /// every spell brewed by then into the Chapel).
    pub fn settle_training(&mut self, now: u64) {
        self.settle_brewing(now);
        while let Some(&t) = self.queue.first() {
            let done = self.queue_start + self.train_ms(t, self.queue_start);
            if done > now {
                break;
            }
            self.queue.remove(0);
            if !self.queue_paid.is_empty() {
                self.queue_paid.remove(0);
            }
            self.army[t.index()] += 1;
            self.queue_start = if self.queue.is_empty() { 0 } else { done };
        }
    }
    /// Seconds until the whole training queue is done (rounded up; 0 when empty).
    pub fn queue_left(&self, now: u64) -> u64 {
        let mut start = self.queue_start;
        for &t in &self.queue {
            start += self.train_ms(t, start);
        }
        if self.queue.is_empty() { 0 } else { start.saturating_sub(now).div_ceil(1000) }
    }
    /// Crowns (or Knowledge, the same) to finish the whole queue now: Clash's
    /// finish-now curve on the time left, as for buildings and research.
    pub fn train_skip_cost(&self, now: u64) -> Option<u32> {
        let left = self.queue_left(now);
        (left > 0).then(|| gems_for(left).max(1))
    }
    /// Finishes every queued troop now, paying Crowns or Knowledge.
    pub fn finish_training(&mut self, now: u64, pay: Pay) -> Result<(), String> {
        self.settle_training(now);
        let cost = self.train_skip_cost(now).ok_or("Nothing training")?;
        self.charge(pay, cost)?;
        for t in std::mem::take(&mut self.queue) {
            self.army[t.index()] += 1;
        }
        self.queue_paid.clear();
        self.queue_start = 0;
        Ok(())
    }
    /// Takes `n` of a trained troop out of the army (they go to battle).
    pub fn take_troops(&mut self, t: Troop, n: u32) -> u32 {
        let have = self.trained(t);
        let took = n.min(have);
        self.army[t.index()] = have - took;
        took
    }
    /// The Scholar's Hall's finished level (0 without one, or while it is first built).
    pub fn hall_level(&self) -> u8 {
        self.buildings.iter().filter(|b| b.kind == Kind::Lab).map(|b| b.level).max().unwrap_or(0)
    }
    /// The level troop `t` fights at: what research reached (at least 1).
    pub fn troop_level(&self, t: Troop) -> u8 {
        self.troop_levels.get(t.index()).copied().unwrap_or(1).max(1)
    }
    /// Every troop's level, per `TROOPS` index (what a raid uses).
    pub fn army_levels(&self) -> Vec<u8> {
        TROOPS.iter().map(|&t| self.troop_level(t)).collect()
    }
    /// Why troop `t` can't start research to its next level now.
    pub fn can_research(&self, t: Troop) -> Result<(), String> {
        let hall = self.buildings.iter().find(|b| b.kind == Kind::Lab).ok_or("Build a Scholar's Hall first")?;
        let next = self.troop_level(t) + 1;
        let Some((cost, _, need)) = t.research(next) else {
            return Err("Max level".into());
        };
        if let Some(r) = self.researching_name() {
            return Err(format!("Already researching {r}"));
        }
        if hall.busy() {
            return Err("The Scholar's Hall is being upgraded".into());
        }
        if self.barracks_level() < t.barracks_level() {
            return Err(format!("Needs Barracks level {}", t.barracks_level()));
        }
        if hall.level < need {
            return Err(format!("Needs Scholar's Hall level {need}"));
        }
        self.afford(Res::Elixir, cost)
    }
    /// Starts researching troop `t`'s next level: Grain now, its own timer
    /// (not a mason's), one at a time.
    pub fn start_research(&mut self, t: Troop, now: u64) -> Result<(), String> {
        self.settle(now);
        self.can_research(t)?;
        let (cost, secs, _) = t.research(self.troop_level(t) + 1).ok_or("Max level")?;
        self.spend(Res::Elixir, cost);
        self.research = Some(t);
        self.research_start = now;
        self.research_done = now + secs * 1000;
        Ok(())
    }
    /// Whether a research (a troop's or a spell's) is running.
    pub fn researching(&self) -> bool {
        self.research.is_some() || self.research_spell.is_some()
    }
    /// The name of what is researching, if anything.
    pub fn researching_name(&self) -> Option<&'static str> {
        self.research.map(|t| t.name()).or(self.research_spell.map(|s| s.name()))
    }
    /// The level the running research reaches (0 when none runs).
    pub fn researching_level(&self) -> u8 {
        match (self.research, self.research_spell) {
            (Some(t), _) => self.troop_level(t) + 1,
            (None, Some(s)) => self.spell_level(s) + 1,
            _ => 0,
        }
    }
    /// What the running research cost (Grain; 0 when none runs).
    fn researching_cost(&self) -> u32 {
        match (self.research, self.research_spell) {
            (Some(t), _) => t.research(self.troop_level(t) + 1).map_or(0, |(c, ..)| c),
            (None, Some(s)) => s.research(self.spell_level(s) + 1).map_or(0, |(c, ..)| c),
            _ => 0,
        }
    }
    /// Grain back if the running research stops (half, Clash).
    pub fn research_refund(&self) -> u32 {
        self.researching_cost() / 2
    }
    /// Seconds left on the research (0 when none runs).
    pub fn research_left(&self, now: u64) -> u64 {
        if !self.researching() { 0 } else { self.research_done.saturating_sub(now).div_ceil(1000) }
    }
    /// Crowns to finish the research now (Clash's gem curve), or None.
    pub fn research_skip_cost(&self, now: u64) -> Option<u32> {
        if !self.researching() {
            return None;
        }
        let left = self.research_left(now);
        (left > 0).then(|| gems_for(left).max(1))
    }
    /// Finishes the research now for Crowns.
    pub fn finish_research(&mut self, now: u64) -> Result<(), String> {
        self.finish_research_with(now, Pay::Gems)
    }
    /// Finishes the research now for Crowns or Knowledge (the same price).
    pub fn finish_research_with(&mut self, now: u64, pay: Pay) -> Result<(), String> {
        self.settle(now);
        let cost = self.research_skip_cost(now).ok_or("Nothing to finish")?;
        self.charge(pay, cost)?;
        self.end_research();
        Ok(())
    }
    /// Stops the research: half its Grain comes back (Clash's cancel rule),
    /// up to what storage holds (the rest is lost, as in Clash). Returns the refund.
    pub fn cancel_research(&mut self, now: u64) -> Result<u32, String> {
        self.settle(now);
        if !self.researching() {
            return Err("Nothing to cancel".into());
        }
        let cost = self.researching_cost();
        self.research = None;
        self.research_spell = None;
        self.research_start = 0;
        self.research_done = 0;
        Ok(self.earn(Res::Elixir, cost / 2))
    }
    /// The research ends: its troop (or spell) goes up one level.
    fn end_research(&mut self) {
        if let Some(t) = self.research.take() {
            self.troop_levels.resize(TROOPS.len(), 1);
            self.troop_levels[t.index()] = (self.troop_level(t) + 1).min(TROOP_TOP);
        }
        if let Some(sp) = self.research_spell.take() {
            self.spell_levels.resize(SPELLS.len(), 1);
            self.spell_levels[sp.index()] = (self.spell_level(sp) + 1).min(SPELL_TOP);
        }
        self.research_start = 0;
        self.research_done = 0;
    }
    /// The Chapel's finished level (0 without one, or while it is first built).
    pub fn chapel_level(&self) -> u8 {
        self.buildings.iter().filter(|b| b.kind == Kind::Chapel).map(|b| b.level).max().unwrap_or(0)
    }
    /// Spell space from finished Chapels (Clash's Spell Factory capacity).
    pub fn spell_cap(&self) -> u32 {
        self.buildings.iter().map(|b| b.kind.spell_space(b.level)).sum()
    }
    /// Spell space taken by brewed AND queued spells.
    pub fn spell_used(&self) -> u32 {
        let brewed: u32 = SPELLS.iter().map(|s| self.brewed(*s) * s.housing()).sum();
        brewed + self.spell_queue.iter().map(|s| s.housing()).sum::<u32>()
    }
    /// Spells of a kind brewed and waiting for a raid.
    pub fn brewed(&self, s: Spell) -> u32 {
        self.spells.get(s.index()).copied().unwrap_or(0)
    }
    /// The level spell `s` is cast at: what research reached (at least 1).
    pub fn spell_level(&self, s: Spell) -> u8 {
        self.spell_levels.get(s.index()).copied().unwrap_or(1).max(1)
    }
    /// Every spell's level, per `SPELLS` index (what a raid uses).
    pub fn spell_levels_now(&self) -> Vec<u8> {
        SPELLS.iter().map(|&s| self.spell_level(s)).collect()
    }
    /// Why spell `s` can't be queued now.
    pub fn can_brew(&self, s: Spell) -> Result<(), String> {
        let have = self.chapel_level();
        if have == 0 {
            return Err("Build a Chapel".into());
        }
        if have < s.chapel_level() {
            return Err(format!("Needs Chapel level {}", s.chapel_level()));
        }
        if self.spell_queue.len() >= QUEUE_MAX {
            return Err("Queue full".into());
        }
        if self.spell_used() + s.housing() > self.spell_cap() {
            return Err("Chapel full".into());
        }
        self.afford(Res::Elixir, s.cost(self.spell_level(s)))
    }
    /// Queues spell `s` in the Chapel, paying its Grain now.
    pub fn brew(&mut self, s: Spell, now: u64) -> Result<(), String> {
        self.settle_brewing(now);
        self.can_brew(s)?;
        let price = s.cost(self.spell_level(s));
        self.spend(Res::Elixir, price);
        if self.spell_queue.is_empty() {
            self.spell_start = now;
        }
        self.spell_queue.push(s);
        self.spell_paid.push(price);
        Ok(())
    }
    /// Takes queued spell `i` out and refunds it in full (as `cancel_training`).
    pub fn cancel_brew(&mut self, i: usize, now: u64) -> Result<(), String> {
        self.settle_brewing(now);
        if i >= self.spell_queue.len() {
            return Err("Nothing to cancel".into());
        }
        self.spell_queue.remove(i);
        // What was paid, not today's price (research may have raised it).
        let paid = self.spell_paid.remove(i);
        self.earn_refund(paid);
        if i == 0 {
            self.spell_start = if self.spell_queue.is_empty() { 0 } else { now };
        }
        Ok(())
    }
    /// How long `s` brews when it starts at `start`: half as long in a power hour.
    pub fn brew_ms(&self, s: Spell, start: u64) -> u64 {
        let ms = s.brew_secs() * 1000;
        if self.study.powered(start) { ms / 2 } else { ms }
    }
    /// Seconds until the spell brewing now is ready (rounded up), if any.
    pub fn brewing_left(&self, now: u64) -> u64 {
        match self.spell_queue.first() {
            Some(&s) => (self.spell_start + self.brew_ms(s, self.spell_start)).saturating_sub(now).div_ceil(1000),
            None => 0,
        }
    }
    /// Moves every spell whose brewing ended by `now` into the Chapel.
    pub fn settle_brewing(&mut self, now: u64) {
        self.spells.resize(SPELLS.len(), 0);
        while let Some(&s) = self.spell_queue.first() {
            let done = self.spell_start + self.brew_ms(s, self.spell_start);
            if done > now {
                break;
            }
            self.spell_queue.remove(0);
            self.spell_paid.remove(0);
            self.spells[s.index()] += 1;
            self.spell_start = if self.spell_queue.is_empty() { 0 } else { done };
        }
    }
    /// Seconds until the whole brewing queue is done (rounded up; 0 when empty).
    pub fn brew_queue_left(&self, now: u64) -> u64 {
        let mut start = self.spell_start;
        for &s in &self.spell_queue {
            start += self.brew_ms(s, start);
        }
        if self.spell_queue.is_empty() { 0 } else { start.saturating_sub(now).div_ceil(1000) }
    }
    /// Crowns (or Knowledge) to finish the whole brewing queue now.
    pub fn brew_skip_cost(&self, now: u64) -> Option<u32> {
        let left = self.brew_queue_left(now);
        (left > 0).then(|| gems_for(left).max(1))
    }
    /// Finishes every queued spell now, paying Crowns or Knowledge.
    pub fn finish_brewing(&mut self, now: u64, pay: Pay) -> Result<(), String> {
        self.settle_brewing(now);
        let cost = self.brew_skip_cost(now).ok_or("Nothing brewing")?;
        self.charge(pay, cost)?;
        self.spells.resize(SPELLS.len(), 0);
        for s in std::mem::take(&mut self.spell_queue) {
            self.spells[s.index()] += 1;
        }
        self.spell_paid.clear();
        self.spell_start = 0;
        Ok(())
    }
    /// Takes `n` brewed spells out of the Chapel (cast in a raid).
    pub fn take_spells(&mut self, s: Spell, n: u32) -> u32 {
        let have = self.brewed(s);
        let took = n.min(have);
        self.spells.resize(SPELLS.len(), 0);
        self.spells[s.index()] = have - took;
        took
    }
    /// Why spell `s` can't start research to its next level now.
    pub fn can_research_spell(&self, s: Spell) -> Result<(), String> {
        let hall = self.buildings.iter().find(|b| b.kind == Kind::Lab).ok_or("Build a Scholar's Hall first")?;
        let next = self.spell_level(s) + 1;
        let Some((cost, _, need)) = s.research(next) else {
            return Err("Max level".into());
        };
        if let Some(r) = self.researching_name() {
            return Err(format!("Already researching {r}"));
        }
        if hall.busy() {
            return Err("The Scholar's Hall is being upgraded".into());
        }
        if self.chapel_level() < s.chapel_level() {
            return Err("Build a Chapel first".into());
        }
        if hall.level < need {
            return Err(format!("Needs Scholar's Hall level {need}"));
        }
        self.afford(Res::Elixir, cost)
    }
    /// Starts researching spell `s`'s next level (one research at a time,
    /// shared with the troops).
    pub fn start_spell_research(&mut self, s: Spell, now: u64) -> Result<(), String> {
        self.settle(now);
        self.can_research_spell(s)?;
        let (cost, secs, _) = s.research(self.spell_level(s) + 1).ok_or("Max level")?;
        self.spend(Res::Elixir, cost);
        self.research_spell = Some(s);
        self.research_start = now;
        self.research_done = now + secs * 1000;
        Ok(())
    }
    /// Dev only: fill both storages.
    pub fn dev_rich(&mut self) {
        let (gc, ec) = self.caps();
        self.gold = gc;
        self.elixir = ec;
    }
    /// Dev only: raise the Town Hall one level, instantly.
    pub fn dev_town_hall(&mut self, now: u64) {
        if let Some(i) = self.buildings.iter().position(|b| b.kind == Kind::TownHall) {
            let b = &mut self.buildings[i];
            if !b.busy() && b.level < MAX_LEVEL {
                b.level += 1;
                b.mark = now;
            }
        }
    }

    /// Dev only: an army camp if there is none, then fill it with Fighters.
    pub fn dev_army(&mut self, now: u64) {
        if self.count(Kind::ArmyCamp) == 0 {
            if let Some((x, z)) = self.free_spot(Kind::ArmyCamp) {
                let id = self.next_id;
                self.next_id += 1;
                self.buildings.push(Building { id, kind: Kind::ArmyCamp, level: 1, x, z, mark: now, ..Building::default() });
            }
        }
        let room = self.housing_cap().saturating_sub(self.housing_used());
        self.army[Troop::Fighter.index()] += room;
    }

    /// Dev only: fill the army's free room with Bowmen (to watch arrows fly).
    pub fn dev_bowmen(&mut self, now: u64) {
        self.dev_army(now);
        let n = std::mem::take(&mut self.army[Troop::Fighter.index()]);
        self.army[Troop::Archer.index()] += n / Troop::Archer.housing().max(1);
    }
    /// Dev only: fill the army's free room with a third each (by housing) of
    /// Spearmen, Bowmen and Lancers (to see every troop's model together).
    pub fn dev_mixed(&mut self, now: u64) {
        self.dev_army(now);
        let n = std::mem::take(&mut self.army[Troop::Fighter.index()]);
        let third = n / 3;
        self.army[Troop::Archer.index()] += third / Troop::Archer.housing().max(1);
        self.army[Troop::Brute.index()] += third / Troop::Brute.housing().max(1);
        self.army[Troop::Fighter.index()] += n - 2 * third;
    }
    /// Dev only: open every single-player level (a star on each unwon one).
    pub fn dev_camps(&mut self) {
        for s in self.stars.iter_mut().filter(|s| **s == 0) {
            *s = 1;
        }
    }

    pub fn get(&self, id: u32) -> Option<&Building> {
        self.buildings.iter().find(|b| b.id == id)
    }
    fn index(&self, id: u32) -> Option<usize> {
        self.buildings.iter().position(|b| b.id == id)
    }
    pub fn at(&self, x: i32, z: i32) -> Option<&Building> {
        self.buildings.iter().find(|b| b.covers(x, z))
    }
    pub fn town_hall_level(&self) -> u8 {
        self.buildings
            .iter()
            .find(|b| b.kind == Kind::TownHall)
            .map_or(1, |b| b.level.max(1))
    }
    pub fn count(&self, kind: Kind) -> usize {
        self.buildings.iter().filter(|b| b.kind == kind).count()
    }
    /// (gold, elixir) the village can hold, from finished levels.
    pub fn caps(&self) -> (u32, u32) {
        self.buildings.iter().fold((0, 0), |(g, e), b| {
            let (bg, be) = b.kind.holds(b.level);
            (g + bg, e + be)
        })
    }
    /// Masons: one in each Mason's Lodge (step 5.6; the Keep houses none).
    pub fn builders(&self) -> usize {
        self.buildings
            .iter()
            .filter(|b| b.kind == Kind::BuilderHut && b.level >= 1)
            .count()
    }
    pub fn builders_busy(&self) -> usize {
        self.buildings.iter().filter(|b| b.busy()).count()
    }
    pub fn builders_free(&self) -> usize {
        self.builders().saturating_sub(self.builders_busy())
    }
    pub fn amount(&self, r: Res) -> u32 {
        match r {
            Res::Gold => self.gold,
            Res::Elixir => self.elixir,
            Res::Gems => self.gems,
        }
    }
    fn spend(&mut self, r: Res, n: u32) {
        match r {
            Res::Gold => self.gold -= n,
            Res::Elixir => self.elixir -= n,
            Res::Gems => self.gems -= n,
        }
    }
    /// Adds what fits under the caps and returns how much fitted.
    fn earn(&mut self, r: Res, n: u32) -> u32 {
        let (gc, ec) = self.caps();
        let (have, cap) = match r {
            Res::Gold => (&mut self.gold, gc),
            Res::Elixir => (&mut self.elixir, ec),
            Res::Gems => (&mut self.gems, u32::MAX),
        };
        let fits = n.min(cap.saturating_sub(*have));
        *have += fits;
        fits
    }

    fn afford(&self, r: Res, n: u32) -> Result<(), String> {
        if self.amount(r) < n {
            let what = match r {
                Res::Gold => "gold",
                Res::Elixir => "grain",
                Res::Gems => "Crowns",
            };
            // The HUD's number format ("Need 1 050 grain", owner 2026-12-03 #14).
            return Err(format!("Need {} {what}", crate::screens::num(u64::from(n))));
        }
        Ok(())
    }

    /// Why `kind` can't be bought now, regardless of where it goes.
    pub fn can_buy(&self, kind: Kind) -> Result<(), String> {
        let th = self.town_hall_level();
        if self.count(kind) >= kind.max_count(th) {
            return Err(if self.count(kind) >= kind.max_count(MAX_LEVEL) {
                "Max built".into()
            } else {
                "Upgrade the Keep".into()
            });
        }
        let (r, n) = self.price(kind);
        self.afford(r, n)?;
        if kind.build_secs(1) > 0 && self.builders_free() == 0 {
            return Err("No free mason".into());
        }
        Ok(())
    }

    /// Why `kind` can't go with its top-left at tile (x, z).
    pub fn can_place(&self, kind: Kind, x: i32, z: i32) -> Result<(), String> {
        self.can_buy(kind)?;
        self.fits(kind, x, z, 0)
    }

    /// Why a `kind` footprint can't sit with its top-left at tile (x, z),
    /// ignoring building `skip` (the one being moved; 0 for none).
    pub fn fits(&self, kind: Kind, x: i32, z: i32, skip: u32) -> Result<(), String> {
        self.fits_skipping(kind, x, z, &[skip])
    }

    /// As `fits`, ignoring every building in `skip` (a wall row being moved).
    pub fn fits_skipping(&self, kind: Kind, x: i32, z: i32, skip: &[u32]) -> Result<(), String> {
        let s = kind.size();
        if x < 0 || z < 0 || x + s > GRID || z + s > GRID {
            return Err("Off the edge".into());
        }
        let overlaps = self.buildings.iter().any(|b| {
            let bs = b.kind.size();
            !skip.contains(&b.id) && x < b.x + bs && b.x < x + s && z < b.z + bs && b.z < z + s
        });
        if overlaps {
            return Err("Something is in the way".into());
        }
        Ok(())
    }

    /// Where each wall of row `ids` lands when wall `anchor` goes to tile
    /// (x, z) and the rest keep their places beside it: (id, x, z).
    pub fn row_moved(&self, ids: &[u32], anchor: u32, x: i32, z: i32) -> Result<Vec<(u32, i32, i32)>, String> {
        self.row_moved_turned(ids, anchor, x, z, 0)
    }

    /// Each wall of row `ids` as its offset from `anchor`, the shape turned
    /// `turn` quarter turns about the anchor (owner 2026-12-03 #11: Rotate
    /// while a lifted row floats).
    pub fn row_offsets(&self, ids: &[u32], anchor: u32, turn: u8) -> Result<Vec<(u32, i32, i32)>, String> {
        let a = self.get(anchor).ok_or("No such building")?;
        if !ids.contains(&anchor) {
            return Err("Not in the row".into());
        }
        ids.iter()
            .map(|&id| {
                let b = self.get(id).ok_or_else(|| "No such building".to_string())?;
                let (mut dx, mut dz) = (b.x - a.x, b.z - a.z);
                for _ in 0..turn % 4 {
                    (dx, dz) = (-dz, dx);
                }
                Ok((id, dx, dz))
            })
            .collect()
    }

    /// Where row `ids` lands with `anchor` at (x, z), turned `turn` quarter turns.
    pub fn row_moved_turned(&self, ids: &[u32], anchor: u32, x: i32, z: i32, turn: u8) -> Result<Vec<(u32, i32, i32)>, String> {
        Ok(self.row_offsets(ids, anchor, turn)?.into_iter().map(|(id, dx, dz)| (id, x + dx, z + dz)).collect())
    }

    /// Turning a floating row a quarter about its middle: the anchor's new
    /// spot (x, z) for the next turn, so the row's centre stays where it is,
    /// or why not (a wall would leave the map).
    pub fn turn_row_spot(&self, ids: &[u32], anchor: u32, x: i32, z: i32, turn: u8) -> Result<(i32, i32), String> {
        let before = self.row_offsets(ids, anchor, turn)?;
        let after = self.row_offsets(ids, anchor, turn.wrapping_add(1))?;
        let n = before.len().max(1) as i32;
        // Centres in n-ths of a tile (sum of offsets), so no rounding until the end.
        let sum = |v: &[(u32, i32, i32)]| v.iter().fold((0, 0), |(sx, sz), &(_, dx, dz)| (sx + dx, sz + dz));
        let ((bx, bz), (ax, az)) = (sum(&before), sum(&after));
        // The anchor shifts by the centre's drift, rounded half toward zero:
        // an even row's middle sits between tiles, so it wobbles half a tile
        // and comes back rather than creeping one way turn after turn.
        let round = |v: i32| {
            let (q, r) = (v / n, v % n);
            if 2 * r.abs() > n { q + v.signum() } else { q }
        };
        let (nx, nz) = (x + round(bx - ax), z + round(bz - az));
        let off = after.iter().any(|&(_, dx, dz)| !(0..GRID).contains(&(nx + dx)) || !(0..GRID).contains(&(nz + dz)));
        if off {
            return Err("Off the edge".into());
        }
        Ok((nx, nz))
    }

    /// Why wall row `ids` can't move as one piece with `anchor` at (x, z):
    /// every wall must land on a free tile (the row's own tiles count as free).
    pub fn can_move_row(&self, ids: &[u32], anchor: u32, x: i32, z: i32) -> Result<(), String> {
        self.can_move_row_turned(ids, anchor, x, z, 0)
    }

    /// As `can_move_row`, the row turned `turn` quarter turns.
    pub fn can_move_row_turned(&self, ids: &[u32], anchor: u32, x: i32, z: i32, turn: u8) -> Result<(), String> {
        for (id, nx, nz) in self.row_moved_turned(ids, anchor, x, z, turn)? {
            let kind = self.get(id).map(|b| b.kind).ok_or("No such building")?;
            self.fits_skipping(kind, nx, nz, ids)?;
        }
        Ok(())
    }

    /// Moves wall row `ids` as one piece (Clash: Select row, then Move): all
    /// of it or, refused, none of it.
    pub fn move_row(&mut self, ids: &[u32], anchor: u32, x: i32, z: i32) -> Result<(), String> {
        self.move_row_turned(ids, anchor, x, z, 0)
    }

    /// As `move_row`, the row turned `turn` quarter turns.
    pub fn move_row_turned(&mut self, ids: &[u32], anchor: u32, x: i32, z: i32, turn: u8) -> Result<(), String> {
        self.can_move_row_turned(ids, anchor, x, z, turn)?;
        for (id, nx, nz) in self.row_moved_turned(ids, anchor, x, z, turn)? {
            if let Some(i) = self.index(id) {
                self.buildings[i].x = nx;
                self.buildings[i].z = nz;
            }
        }
        Ok(())
    }

    /// Why building `id` can't move its top-left to tile (x, z).
    pub fn can_move(&self, id: u32, x: i32, z: i32) -> Result<(), String> {
        let b = self.get(id).ok_or("No such building")?;
        self.fits(b.kind, x, z, id)
    }

    /// Moves building `id` to tile (x, z). Only its place changes: level,
    /// timers and what it has banked go with it. A refused move changes nothing.
    pub fn move_to(&mut self, id: u32, x: i32, z: i32) -> Result<(), String> {
        self.can_move(id, x, z)?;
        let i = self.index(id).ok_or("No such building")?;
        self.buildings[i].x = x;
        self.buildings[i].z = z;
        Ok(())
    }

    /// Buys and places `kind`; a builder starts on it unless it's instant.
    pub fn place(&mut self, kind: Kind, x: i32, z: i32, now: u64) -> Result<u32, String> {
        self.settle(now);
        self.can_place(kind, x, z)?;
        let (r, n) = self.price(kind);
        self.spend(r, n);
        let id = self.next_id;
        self.next_id += 1;
        let secs = kind.build_secs(1);
        let mut b = Building {
            id,
            kind,
            x,
            z,
            mark: now,
            ..Building::default()
        };
        if secs == 0 {
            b.level = 1;
        } else {
            b.started_at = now;
            b.done_at = now + secs * 1000;
        }
        self.buildings.push(b);
        Ok(id)
    }

    /// Why building `id` can't be upgraded now.
    pub fn can_upgrade(&self, id: u32) -> Result<(), String> {
        let b = self.get(id).ok_or("No such building")?;
        if b.busy() {
            return Err("Already being built".into());
        }
        if b.level >= b.kind.max_level() {
            return Err("Max level".into());
        }
        if b.kind == Kind::Lab {
            if let Some(t) = self.research {
                return Err(format!("Researching {}: wait or finish it", t.name()));
            }
        }
        let next = b.level + 1;
        if next > b.kind.max_level_at(self.town_hall_level()) {
            return Err(format!("Needs Keep level {}", b.kind.keep_for(next)));
        }
        let (r, n) = b.kind.cost(next);
        self.afford(r, n)?;
        if b.kind.build_secs(next) > 0 && self.builders_free() == 0 {
            return Err("No free mason".into());
        }
        Ok(())
    }

    pub fn upgrade(&mut self, id: u32, now: u64) -> Result<(), String> {
        self.settle(now);
        self.can_upgrade(id)?;
        let i = self.index(id).ok_or("No such building")?;
        let next = self.buildings[i].level + 1;
        let (r, n) = self.buildings[i].kind.cost(next);
        self.spend(r, n);
        let secs = self.buildings[i].kind.build_secs(next);
        if secs == 0 {
            // Instant (walls): the level is there at once.
            self.buildings[i].level = next;
            return Ok(());
        }
        let b = &mut self.buildings[i];
        // Bank what it made so far; it pauses while upgrading.
        b.banked_milli = b.waiting_milli_in(now, (self.study.power_from, self.study.power_until));
        b.mark = now;
        b.started_at = now;
        b.done_at = now + secs * 1000;
        Ok(())
    }

    /// Finishes every timer due by `now`, in the order they end. Returns how many finished.
    pub fn settle(&mut self, now: u64) -> usize {
        self.settle_training(now);
        self.trickle(now);
        if self.researching() && self.research_done <= now {
            self.end_research();
        }
        let mut finished = 0;
        loop {
            let next = self
                .buildings
                .iter()
                .enumerate()
                .filter(|(_, b)| b.busy() && b.done_at <= now)
                .min_by_key(|(_, b)| (b.done_at, b.id))
                .map(|(i, _)| i);
            let Some(i) = next else { break };
            let at = self.buildings[i].done_at;
            self.finish(i, at);
            finished += 1;
        }
        finished
    }

    /// Ends building `i`'s work at village time `at`: it gains its level and
    /// starts producing from that moment.
    fn finish(&mut self, i: usize, at: u64) {
        let b = &mut self.buildings[i];
        b.level += 1;
        // The Keep's mark is its trickle clock (already settled past `at`).
        if b.kind != Kind::TownHall {
            b.mark = at;
        }
        b.done_at = 0;
        b.started_at = 0;
    }

    /// Collects a mine or collector into storage; returns what moved. What
    /// doesn't fit stays in the building.
    pub fn collect(&mut self, id: u32, now: u64) -> u32 {
        self.settle(now);
        let Some(i) = self.index(id) else { return 0 };
        let b = &self.buildings[i];
        let Some((r, _, _)) = b.kind.production(b.level) else {
            return 0;
        };
        let have = b.waiting_milli_in(now, (self.study.power_from, self.study.power_until));
        let busy = b.busy();
        let moved = self.earn(r, (have / 1000) as u32);
        let b = &mut self.buildings[i];
        b.banked_milli = have - u64::from(moved) * 1000;
        if !busy {
            b.mark = now;
        }
        moved
    }

    /// Collects every mine and collector.
    pub fn collect_all(&mut self, now: u64) -> u32 {
        let ids: Vec<u32> = self.buildings.iter().map(|b| b.id).collect();
        ids.into_iter().map(|id| self.collect(id, now)).sum()
    }

    /// What finishing `id`'s timer right now costs, or None if it has no timer.
    pub fn skip_cost(&self, id: u32, now: u64, pay: Pay) -> Option<u32> {
        let b = self.get(id)?;
        if !b.busy() || b.done_at <= now {
            return None;
        }
        let left_s = (b.done_at - now).div_ceil(1000);
        Some(match pay {
            Pay::Gems => gems_for(left_s).max(1),
            // 1 Knowledge = 1 Crown (KNOWLEDGE-DESIGN.md): the same curve.
            Pay::Knowledge => gems_for(left_s).max(1),
        })
    }

    /// Finishes `id`'s timer now, paying with gems or Knowledge.
    pub fn skip(&mut self, id: u32, now: u64, pay: Pay) -> Result<(), String> {
        self.settle(now);
        let cost = self.skip_cost(id, now, pay).ok_or("Nothing to finish")?;
        self.charge(pay, cost)?;
        let i = self.index(id).ok_or("No such building")?;
        self.finish(i, now);
        Ok(())
    }

    /// What a payment comes out of: Crowns or Knowledge.
    pub fn wallet(&self, pay: Pay) -> u32 {
        match pay {
            Pay::Gems => self.gems,
            Pay::Knowledge => self.knowledge,
        }
    }
    fn charge(&mut self, pay: Pay, cost: u32) -> Result<(), String> {
        let have = match pay {
            Pay::Gems => &mut self.gems,
            Pay::Knowledge => &mut self.knowledge,
        };
        if *have < cost {
            return Err(match pay {
                Pay::Gems => format!("Need {cost} Crowns"),
                Pay::Knowledge => format!("Need {cost} Knowledge"),
            });
        }
        *have -= cost;
        Ok(())
    }

    /// Room left in storage for Gold or Grain (Crowns have no cap).
    pub fn room(&self, r: Res) -> u32 {
        let (gc, ec) = self.caps();
        match r {
            Res::Gold => gc.saturating_sub(self.gold),
            Res::Elixir => ec.saturating_sub(self.elixir),
            Res::Gems => u32::MAX,
        }
    }

    /// The price, in Crowns or Knowledge alike (1 Knowledge = 1 Crown), of
    /// `n` Gold or Grain (Clash's resource curve, step 5.6), or why it can't
    /// be bought: nothing to buy, Crowns themselves, or more than storage holds.
    pub fn resource_offer(&self, r: Res, n: u32) -> Result<u32, String> {
        let word = match r {
            Res::Gold => "gold",
            Res::Elixir => "grain",
            Res::Gems => return Err("Crowns can't be bought with Crowns".into()),
        };
        if n == 0 {
            return Err(format!("You have enough {word}"));
        }
        let room = self.room(r);
        if n > room {
            let store = if r == Res::Gold { "Treasury" } else { "Granary" };
            return Err(format!(
                "Storage can't hold {} more {word} (room for {}): build or upgrade a {store}",
                crate::screens::num(u64::from(n)),
                crate::screens::num(u64::from(room))
            ));
        }
        Ok(gems_for_resources(u64::from(n)))
    }

    /// Buys `n` Gold or Grain with Crowns or Knowledge; returns the price
    /// paid. Refused, with nothing spent, when storage can't hold it all.
    pub fn buy_resource(&mut self, r: Res, n: u32, pay: Pay) -> Result<u32, String> {
        let price = self.resource_offer(r, n)?;
        self.charge(pay, price)?;
        let got = self.earn(r, n);
        debug_assert_eq!(got, n);
        Ok(price)
    }

    /// The Store's fill offers (Clash): 10% or half of storage's size, or
    /// whatever fills it. The amount, or why not (full, or not that much room).
    pub fn fill_amount(&self, r: Res, pct: u32) -> Result<u32, String> {
        let (gc, ec) = self.caps();
        let cap = if r == Res::Gold { gc } else { ec };
        let room = self.room(r);
        if room == 0 {
            return Err("Storage full".into());
        }
        if pct >= 100 {
            return Ok(room);
        }
        let n = (u64::from(cap) * u64::from(pct) / 100) as u32;
        if n == 0 || n > room {
            return Err("Not that much room".into());
        }
        Ok(n)
    }

    /// The job that ends first (the masons-busy prompt's), by building id.
    pub fn soonest_job(&self) -> Option<u32> {
        self.buildings.iter().filter(|b| b.busy()).min_by_key(|b| (b.done_at, b.id)).map(|b| b.id)
    }

    /// Clash's "All builders are busy" prompt: when no mason is free,
    /// finish the job that ends soonest (paid with Crowns or Knowledge) and
    /// run `then` (start the new job) in one go. Both happen or neither:
    /// if `then` would fail, nothing is charged. With a mason free it is
    /// just `then`, for free.
    pub fn finish_soonest_then<T>(&mut self, now: u64, pay: Pay, then: impl FnOnce(&mut Town) -> Result<T, String>) -> Result<T, String> {
        self.settle(now);
        if self.builders_free() > 0 {
            return then(self);
        }
        let id = self.soonest_job().ok_or("No job to finish")?;
        let mut t = self.clone();
        t.skip(id, now, pay)?;
        let out = then(&mut t)?;
        *self = t;
        Ok(out)
    }

    /// The village as one line of text, for the page to keep between visits.
    pub fn encode(&self) -> String {
        let mut out = format!(
            "{},{},{},{},{}",
            self.gold, self.elixir, self.gems, self.knowledge, self.next_id
        );
        for b in self.buildings.iter().filter(|b| b.kind != Kind::Wall) {
            let kind = KINDS.iter().position(|k| *k == b.kind).unwrap_or(0);
            out += &format!(
                ";{},{},{},{},{},{},{},{},{}",
                b.id, kind, b.level, b.x, b.z, b.done_at, b.started_at, b.banked_milli, b.mark
            );
        }
        // Since v2: "#army counts,queue_start#queued troop indexes".
        let army: Vec<String> = self.army.iter().map(|n| n.to_string()).collect();
        let queue: Vec<String> = self.queue.iter().map(|t| t.index().to_string()).collect();
        out += &format!("#{},{}#{}", army.join(","), self.queue_start, queue.join(","));
        // Since the campaign: "#best stars per camp#looted masks per camp";
        // since v12 the second part is "gold.grain" taken per level.
        let stars: Vec<String> = self.stars.iter().map(|n| n.to_string()).collect();
        let taken: Vec<String> = self.taken_gold.iter().zip(&self.taken_grain).map(|(g, e)| format!("{g}.{e}")).collect();
        out += &format!("#{}#{}", stars.join(","), taken.join(","));
        // Since study (SPEC-3 T2): "#day,reviews,chests,power_today,toward,streak,streak_day,power_from,power_until,last_event".
        let s = &self.study;
        out += &format!(
            "#{},{},{},{},{},{},{},{},{},{}",
            s.day, s.reviews, s.chests, s.power_today, s.toward, s.streak, s.streak_day, s.power_from, s.power_until, s.last_event
        );
        // Since SAVE_CONTRACT 5: "#contract,camp_day".
        out += &format!("#{SAVE_CONTRACT},{}", self.camp_day);
        // Since SAVE_CONTRACT 8: "#id.x.z.level,..." per wall (compact: up to 225).
        let walls: Vec<String> = self
            .buildings
            .iter()
            .filter(|b| b.kind == Kind::Wall)
            .map(|b| format!("{}.{}.{}.{}", b.id, b.x, b.z, b.level))
            .collect();
        out += &format!("#{}", walls.join(","));
        // Since SAVE_CONTRACT 9: "#id,id,..." traps sprung and not re-armed.
        let sprung: Vec<String> = self.sprung.iter().map(|id| id.to_string()).collect();
        out += &format!("#{}", sprung.join(","));
        // Since SAVE_CONTRACT 10: "#level,level,...;troop,start,done" (the
        // research part only while one runs).
        let levels: Vec<String> = self.troop_levels.iter().map(|n| n.to_string()).collect();
        out += &format!("#{}", levels.join(","));
        if let Some(t) = self.research {
            out += &format!(";{},{},{}", t.index(), self.research_start, self.research_done);
        }
        // Since SAVE_CONTRACT 17: "#counts;spell_start;queue;levels" and
        // ";spell,start,done" while a spell researches; each queued spell is
        // "spell.paid" (the Grain paid for it, refunded on a cancel).
        let join = |v: Vec<String>| v.join(",");
        out += &format!(
            "#{};{};{};{}",
            join(self.spells.iter().map(|n| n.to_string()).collect()),
            self.spell_start,
            join(self.spell_queue.iter().zip(&self.spell_paid).map(|(s, p)| format!("{}.{p}", s.index())).collect()),
            join(self.spell_levels.iter().map(|n| n.to_string()).collect()),
        );
        if let Some(sp) = self.research_spell {
            out += &format!(";{},{},{}", sp.index(), self.research_start, self.research_done);
        }
        // Since SAVE_CONTRACT 18: "#raid:kind,..." the per-raid guard, then
        // ";gold.grain" while "You were raided" is still to be closed.
        out += &format!("#{}", self.raid_seen.join(","));
        if self.raided_gold > 0 || self.raided_grain > 0 {
            out += &format!(";{}.{}", self.raided_gold, self.raided_grain);
        }
        // Since SAVE_CONTRACT 19: "#lore,xp[,card_event];key.level,..." (recruited heroes only,
        // keyed by kind; the card cursor only once a card event was applied).
        let heroes: Vec<String> = HEROES
            .iter()
            .filter(|h| self.hero_level(**h) > 0)
            .map(|h| format!("{}.{}", h.key(), self.hero_level(*h)))
            .collect();
        let cursor = if self.card_event > 0 { format!(",{}", self.card_event) } else { String::new() };
        out += &format!("#{},{}{};{}", self.lore, self.xp, cursor, heroes.join(","));
        // Since SAVE_CONTRACT 20: "#paid,..." the Grain paid for each queued
        // troop, in queue order (refunded on a cancel).
        let paid: Vec<String> = self.queue_paid.iter().map(|n| n.to_string()).collect();
        out += &format!("#{}", paid.join(","));
        // Since SAVE_CONTRACT 23: "#name:id.x.z,...;...;..." the layout slots.
        out += &format!("#{}", encode_slots(&self.layouts));
        out
    }

    /// Reads `encode`'s text back (any past format: see `old_saves_decode`).
    /// Numbers the rules limit (gold over the cap, banked over a mine's holds,
    /// levels over the max, troop and camp lists of another length, an army over
    /// its housing) are clamped, never refused, so a retune can't wipe a
    /// village. None only for text that isn't a village: wrong shape, not
    /// numbers, an unknown building kind or troop, a newer contract than this
    /// build, or a layout play can't make (overlaps, duplicate ids...).
    pub fn decode(text: &str) -> Option<Town> {
        // Sections by format: 1 = v1; 3 = + army; 5 = + campaign; 6 = + study;
        // 7 = + contract (v5 on). Old unversioned saves are contract 4.
        let sections: Vec<&str> = text.split('#').collect();
        // 8 = + walls (v8 on); 9 = + sprung traps (v9 on); 10 = + research (v10 on).
        // 11 = + spells (v17 on); 12 = + the per-raid guard (v18 on); 13 = + Lore, XP, heroes (v19 on);
        // 14 = + the Grain paid per queued troop (v20 on); 15 = + layout slots (v23 on).
        if !matches!(sections.len(), 1 | 3 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15) {
            return None;
        }
        let nums = |s: &str| -> Option<Vec<u64>> { s.split(',').map(|n| n.parse().ok()).collect() };
        let small = |v: u64| u32::try_from(v).ok();
        let (version, camp_day) = match sections.get(6) {
            None => (4, 0),
            Some(c) => match nums(c)?[..] {
                // A newer contract than this build isn't readable here.
                [v, day] if (5..=u64::from(SAVE_CONTRACT)).contains(&v) => (v as u32, small(day)?),
                _ => return None,
            },
        };
        let study = match sections.get(5) {
            None => Study::default(),
            Some(sd) => {
                let n = nums(sd)?;
                let (day, reviews, chests, power_today, toward, streak, streak_day, power_from, power_until, last_event) = match n[..] {
                    [a, b, c, d, e, f, g, h, i] => (a, b, c, d, e, f, g, h, i, 0),
                    [a, b, c, d, e, f, g, h, i, j] => (a, b, c, d, e, f, g, h, i, j),
                    _ => return None,
                };
                Study {
                    day: small(day)?,
                    reviews: small(reviews)?,
                    chests: small(chests)?,
                    power_today: small(power_today)?,
                    toward: small(toward)?,
                    streak: small(streak)?,
                    streak_day: small(streak_day)?,
                    power_from,
                    power_until,
                    last_event,
                }
            }
        };
        // An army-era village has no campaign part. Through v11 the second
        // part is looted masks over the old 4 camps' layouts (read, then
        // dropped by `migrate`); since v12 it is "gold.grain" taken per level.
        let (stars, taken_gold, taken_grain) = match (sections.get(3), sections.get(4)) {
            (Some(st), Some(lo)) => {
                let stars: Vec<u8> = nums(st)?.into_iter().map(|n| n.min(3) as u8).collect();
                // ("gold.grain" pairs have a dot; old masks never do.)
                if lo.contains('.') {
                    let pairs = lo
                        .split(',')
                        .map(|p| {
                            let (g, e) = p.split_once('.')?;
                            Some((small(g.parse().ok()?)?, small(e.parse().ok()?)?))
                        })
                        .collect::<Option<Vec<(u32, u32)>>>()?;
                    (stars, pairs.iter().map(|p| p.0).collect(), pairs.iter().map(|p| p.1).collect())
                } else {
                    let masks = nums(lo)?.into_iter().map(small).collect::<Option<Vec<u32>>>()?;
                    let n = masks.len();
                    (stars, vec![0; n], vec![0; n])
                }
            }
            _ => (vec![0; CAMP_COUNT], vec![0; CAMP_COUNT], vec![0; CAMP_COUNT]),
        };
        let (army, queue_start, queue) = match (sections.get(1), sections.get(2)) {
            (Some(a), Some(q)) => {
                let n = nums(a)?;
                let (start, counts) = n.split_last()?;
                let army = counts.iter().map(|&n| small(n)).collect::<Option<Vec<u32>>>()?;
                let queue = if q.is_empty() {
                    Vec::new()
                } else {
                    q.split(',')
                        .map(|n| n.parse::<usize>().ok().and_then(|i| TROOPS.get(i).copied()))
                        .collect::<Option<Vec<Troop>>>()?
                };
                (army, *start, queue)
            }
            _ => (vec![0; TROOPS.len()], 0, Vec::new()),
        };
        let mut parts = sections[0].split(';');
        let head: Vec<u32> = parts
            .next()?
            .split(',')
            .map(|n| n.parse().ok())
            .collect::<Option<_>>()?;
        let [gold, elixir, gems, knowledge, next_id] = head[..] else {
            return None;
        };
        let mut buildings = Vec::new();
        for p in parts {
            let f = nums(p)?;
            let [id, kind, level, x, z, done_at, started_at, banked_milli, mark] = f[..] else {
                return None;
            };
            let kind = *KINDS.get(usize::try_from(kind).ok()?)?;
            // The Scholar's Hall exists from contract 10 only.
            if kind == Kind::Lab && version < 10 {
                return None;
            }
            // The Dragon Roost exists from contract 22 only.
            if kind == Kind::Roost && version < 22 {
                return None;
            }
            buildings.push(Building {
                id: small(id)?,
                kind,
                level: u8::try_from(level).ok()?,
                x: i32::try_from(x).ok()?,
                z: i32::try_from(z).ok()?,
                done_at,
                started_at,
                banked_milli,
                mark,
            });
        }
        // Walls: only in their own section, and only from contract 8.
        if let Some(ws) = sections.get(7) {
            if version < 8 {
                return None;
            }
            for wall in ws.split(',').filter(|w| !w.is_empty()) {
                let f = wall.split('.').map(|n| n.parse::<u64>().ok()).collect::<Option<Vec<u64>>>()?;
                let [id, x, z, level] = f[..] else { return None };
                buildings.push(Building {
                    id: small(id)?,
                    kind: Kind::Wall,
                    level: u8::try_from(level).ok()?,
                    x: i32::try_from(x).ok()?,
                    z: i32::try_from(z).ok()?,
                    ..Building::default()
                });
            }
        } else if version >= 8 {
            return None;
        }
        // Sprung traps: only in their own section, and only from contract 9.
        let sprung = match sections.get(8) {
            Some(_) if version < 9 => return None,
            Some(sp) if sp.is_empty() => Vec::new(),
            Some(sp) => nums(sp)?.into_iter().map(small).collect::<Option<Vec<u32>>>()?,
            None if version >= 9 => return None,
            None => Vec::new(),
        };
        // Research: only in its own section, and only from contract 10.
        let (troop_levels, research, research_start, research_done) = match sections.get(9) {
            Some(_) if version < 10 => return None,
            None if version >= 10 => return None,
            None => (vec![1; TROOPS.len()], None, 0, 0),
            Some(rs) => {
                let (levels, running) = match rs.split_once(';') {
                    Some((l, r)) => (l, Some(r)),
                    None => (*rs, None),
                };
                let levels = if levels.is_empty() {
                    Vec::new()
                } else {
                    nums(levels)?.into_iter().map(|n| u8::try_from(n.min(255)).ok()).collect::<Option<Vec<u8>>>()?
                };
                match running.map(nums) {
                    None => (levels, None, 0, 0),
                    Some(r) => match r?[..] {
                        [t, start, done] => (levels, Some(*TROOPS.get(usize::try_from(t).ok()?)?), start, done),
                        _ => return None,
                    },
                }
            }
        };
        // Spells: only in their own section, and only from contract 17.
        let (spells, spell_start, (spell_queue, spell_paid), spell_levels, research_spell, spell_research) = match sections.get(10) {
            Some(_) if version < 17 => return None,
            None if version >= 17 => return None,
            None => (vec![0; SPELLS.len()], 0, (Vec::new(), Vec::new()), vec![1; SPELLS.len()], None, (0, 0)),
            Some(sp) => {
                let parts: Vec<&str> = sp.split(';').collect();
                let list = |s: &str| -> Option<Vec<u64>> { if s.is_empty() { Some(Vec::new()) } else { nums(s) } };
                let (counts, start, queue, levels, running) = match parts[..] {
                    [c, st, q, l] => (c, st, q, l, None),
                    [c, st, q, l, r] => (c, st, q, l, Some(r)),
                    _ => return None,
                };
                let counts = list(counts)?.into_iter().map(small).collect::<Option<Vec<u32>>>()?;
                let start: u64 = start.parse().ok()?;
                // Each "spell.paid"; the price is clamped to its top level's.
                let queue = if queue.is_empty() { Vec::new() } else { queue.split(',').map(|e| {
                    let (i, paid) = e.split_once('.')?;
                    let s = *SPELLS.get(i.parse::<usize>().ok()?)?;
                    Some((s, paid.parse::<u32>().ok()?.min(s.cost(SPELL_TOP))))
                }).collect::<Option<Vec<(Spell, u32)>>>()? };
                let queue: (Vec<Spell>, Vec<u32>) = queue.into_iter().unzip();
                let levels = list(levels)?.into_iter().map(|n| u8::try_from(n.min(255)).ok()).collect::<Option<Vec<u8>>>()?;
                let (running, times) = match running.map(nums) {
                    None => (None, (0, 0)),
                    Some(r) => match r?[..] {
                        [i, a, b] => (Some(*SPELLS.get(usize::try_from(i).ok()?)?), (a, b)),
                        _ => return None,
                    },
                };
                (counts, start, queue, levels, running, times)
            }
        };
        // The per-raid guard: only in its own section, and only from contract 18.
        // Its ";gold.grain" tail: "You were raided" not closed yet.
        let (guard, (raided_gold, raided_grain)) = match sections.get(11).copied() {
            Some(sec) => match sec.split_once(';') {
                Some((g, r)) => {
                    let (a, b) = r.split_once('.')?;
                    (Some(g), (a.parse::<u32>().ok()?, b.parse::<u32>().ok()?))
                }
                None => (Some(sec), (0, 0)),
            },
            None => (None, (0, 0)),
        };
        let raid_seen = match guard {
            Some(_) if version < 18 => return None,
            None if version >= 18 => return None,
            None => Vec::new(),
            Some(rs) if rs.is_empty() => Vec::new(),
            Some(rs) => {
                let pairs: Vec<String> = rs.split(',').map(str::to_string).collect();
                let ok = |p: &String| {
                    p.split_once(':').is_some_and(|(id, kind)| {
                        !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') && RAID_KINDS.contains(&kind)
                    })
                };
                if !pairs.iter().all(ok) {
                    return None;
                }
                pairs
            }
        };
        // Lore, XP and heroes: only in their own section, and only from contract 19.
        // Hero kinds this build doesn't know are dropped (a later build's roster).
        let (lore, xp, card_event, hero_levels) = match sections.get(12).copied() {
            Some(_) if version < 19 => return None,
            None if version >= 19 => return None,
            None => (0, 0, 0, vec![0; HEROES.len()]),
            Some(sec) => {
                let (nums_part, list) = sec.split_once(';')?;
                let (l, x) = nums_part.split_once(',')?;
                let (x, cur) = match x.split_once(',') {
                    Some((x, c)) => (x, c.parse::<u64>().ok()?),
                    None => (x, 0),
                };
                let mut levels = vec![0u8; HEROES.len()];
                for e in list.split(',').filter(|e| !e.is_empty()) {
                    let (k, lv) = e.split_once('.')?;
                    let lv: u64 = lv.parse().ok()?;
                    if let Some(h) = Hero::from_key(k) {
                        levels[h.index()] = lv.min(255) as u8;
                    }
                }
                (l.parse::<u32>().ok()?, x.parse::<u64>().ok()?, cur, levels)
            }
        };
        // The Grain paid per queued troop: only in its own section, and only
        // from contract 20 (older queues get the old flat prices in `migrate`).
        let queue_paid = match sections.get(13).copied() {
            Some(_) if version < 20 => return None,
            None if version >= 20 => return None,
            None => Vec::new(),
            Some(sec) if sec.is_empty() => Vec::new(),
            Some(sec) => sec.split(',').map(|n| n.parse::<u32>().ok()).collect::<Option<Vec<u32>>>()?,
        };
        // Layout slots: only in their own section, and only from contract 23.
        // Read leniently (`Layout::decode`; `clamp` drops spots play can't make).
        let layouts = match sections.get(14).copied() {
            Some(_) if version < 23 => return None,
            None if version >= 23 => return None,
            None => Default::default(),
            Some(sec) => decode_slots(sec),
        };
        // A spell's research and a troop's never run together: that save
        // isn't one play could make.
        if research.is_some() && research_spell.is_some() {
            return None;
        }
        let (research_start, research_done) = if research_spell.is_some() { spell_research } else { (research_start, research_done) };
        let mut town = Town {
            gold,
            elixir,
            gems,
            knowledge,
            buildings,
            next_id,
            army,
            queue,
            queue_start,
            stars,
            taken_gold,
            taken_grain,
            study,
            camp_day,
            sprung,
            troop_levels,
            research,
            research_start,
            research_done,
            spells,
            spell_queue,
            spell_paid,
            spell_start,
            spell_levels,
            research_spell,
            raid_seen,
            raided_gold,
            raided_grain,
            lore,
            xp,
            hero_levels,
            card_event,
            queue_paid,
            layouts,
        };
        town.migrate(version);
        town.clamp();
        town.valid().then_some(town)
    }

    /// Brings a decoded village from save contract `from` up to `SAVE_CONTRACT`.
    /// Each bump adds one step here; values the new rules limit are then clamped.
    pub fn migrate(&mut self, from: u32) {
        if from < 5 {
            // v4 → v5: production became per hour (banked amounts are still
            // whole units × 1000, so they carry over; `clamp` trims them to the
            // new holds) and camps refill daily: never refilled yet.
            self.camp_day = 0;
        }
        // v5 → v6: START_ELIXIR rose (a looser grain limit for `valid`):
        // nothing in a v5 village changes.
        if from < 7 {
            self.migrate_v7();
        }
        // v7 → v8: walls arrived; an older village has none (nothing to change).
        // v8 → v9: the Trebuchet and traps arrived; an older village has
        // none, so nothing is sprung (nothing to change).
        if from < 10 {
            // v9 → v10: research arrived. Through v9 every one of the
            // player's troops fought at level 1 (fight.rs: "every troop is
            // level 1"), so researched levels start at 1: nobody loses (or
            // gains) strength. No Hall, so nothing is researching.
            self.troop_levels = vec![1; TROOPS.len()];
            self.research = None;
            self.research_start = 0;
            self.research_done = 0;
        }
        if from < 11 {
            self.migrate_v11();
        }
        if from < 12 {
            // v11 → v12 (step 5.6 chunk B): the 4 camps became the first 4 of
            // 42 single-player levels with the same names, so their stars
            // carry straight across (`clamp` pads the list to 42). The old
            // looted masks indexed the old layouts: loot starts fresh, so
            // nobody loses any (at most levels 1 to 4's 5,000 + 5,000 again).
            // Loot pays once now; `camp_day` stays in the save, unread.
            self.taken_gold = vec![0; CAMP_COUNT];
            self.taken_grain = vec![0; CAMP_COUNT];
        }
        if from < 13 {
            // v12 → v13: the Cutpurse joined as the 4th troop. Older lists
            // have 3 entries: none trained, level 1 (every troop the village
            // had, trained, queued or researched, stays as it was).
            self.army.resize(TROOPS.len(), 0);
            self.troop_levels.resize(TROOPS.len(), 1);
        }
        if from < 14 {
            // v13 → v14: the Sapper joined as the 5th troop, the same way.
            self.army.resize(TROOPS.len(), 0);
            self.troop_levels.resize(TROOPS.len(), 1);
        }
        if from < 15 {
            // v14 → v15: the Balloonist joined as the 6th troop, the same
            // way. The Skyguard is a new kind at the end of `KINDS`: an older
            // village has none (nothing to change).
            self.army.resize(TROOPS.len(), 0);
            self.troop_levels.resize(TROOPS.len(), 1);
        }
        if from < 16 {
            // v15 → v16: the Wizard joined as the 7th troop, the same way.
            // The Mage Tower is a new kind at the end of `KINDS`: an older
            // village has none (nothing to change).
            self.army.resize(TROOPS.len(), 0);
            self.troop_levels.resize(TROOPS.len(), 1);
        }
        if from < 17 {
            // v16 → v17: the Chapel and the Sky Keg are new kinds at the end
            // of `KINDS` (an older village has none), and spells arrived:
            // none brewed, none brewing, every spell at level 1, no spell
            // researching. Everything the village had stays as it was.
            self.spells = vec![0; SPELLS.len()];
            self.spell_queue.clear();
            self.spell_paid.clear();
            self.spell_start = 0;
            self.spell_levels = vec![1; SPELLS.len()];
            self.research_spell = None;
        }
        if from < 18 {
            // v17 → v18 (PvP S1b): the per-raid guard arrived. No raid has
            // paid or taken anything here yet: an empty list.
            self.raid_seen.clear();
            self.raided_gold = 0;
            self.raided_grain = 0;
        }
        if from < 19 {
            // v18 → v19: Lore, XP and heroes arrived. Nothing earned yet
            // (the server's card events start after this build), no hero.
            self.lore = 0;
            self.xp = 0;
            self.hero_levels = vec![0; HEROES.len()];
            self.card_event = 0;
        }
        if from < 20 {
            // v19 → v20: training prices rise with troop level, and the queue
            // keeps what was paid. Through v19 every troop cost one flat price
            // (`LEGACY_TRAIN_COST`), so a queued troop refunds exactly that:
            // nobody gains or loses at the change.
            self.queue_paid = self.queue.iter().map(|t| LEGACY_TRAIN_COST[t.index()]).collect();
        }
        // v20 → v21: nothing to change. The hero caps only rose, so every
        // v20 hero level is still allowed and stays as it was.
        if from < 22 {
            self.migrate_v22();
        }
        if from < 23 {
            // v22 → v23: layout slots arrived. None saved yet: three empty
            // slots. Every building stays where it was.
            self.layouts = Default::default();
        }
    }

    /// v21 → v22: the Dragon Roost, the Dragon Knight's home, bought in the
    /// Build list from Keep 4. A village already at Keep 4 or more (or with
    /// the knight recruited) gets one free, on a free tile near the middle,
    /// placed at once. Packed solid (no 3×3 gap): his level stays and the
    /// Roost's price is 0 while he is recruited (`Town::price`).
    fn migrate_v22(&mut self) {
        let kind = Kind::Roost;
        if self.count(kind) > 0 || (self.town_hall_level() < 4 && self.hero_level(Hero::DragonKnight) == 0) {
            return;
        }
        // A building off the map isn't a village (`valid` refuses it): no Roost to add.
        if self.buildings.iter().any(|b| !(0..GRID).contains(&b.x) || !(0..GRID).contains(&b.z)) {
            return;
        }
        let spot = self.free_spot(kind).or_else(|| {
            let s = kind.size();
            (0..=GRID - s).flat_map(|z| (0..=GRID - s).map(move |x| (x, z))).find(|&(x, z)| self.fits(kind, x, z, 0).is_ok())
        });
        let Some((x, z)) = spot else { return };
        let Some(next) = self.next_id.checked_add(1) else { return };
        let id = self.next_id;
        self.next_id = next;
        // Before the walls, the order a save keeps them in.
        let at = self.buildings.iter().position(|b| b.kind == Kind::Wall).unwrap_or(self.buildings.len());
        self.buildings.insert(at, Building { id, kind, level: 1, x, z, ..Building::default() });
    }

    /// v10 → v11 (step 5.6): masons live in Mason's Lodges. Through v10 the
    /// Keep housed one mason besides one per Lodge, so the village gets one
    /// more Lodge, on a free tile near the middle: it keeps every mason (and
    /// every job running). Lodges are instant, so it stands at once.
    fn migrate_v11(&mut self) {
        let kind = Kind::BuilderHut;
        // A building off the map isn't a village (`valid` refuses it): no Lodge to add.
        if self.buildings.iter().any(|b| !(0..GRID).contains(&b.x) || !(0..GRID).contains(&b.z)) {
            return;
        }
        let spot = self.free_spot(kind).or_else(|| {
            // Packed solid (no tile with a path round it): any gap that fits.
            let s = kind.size();
            (0..=GRID - s).flat_map(|z| (0..=GRID - s).map(move |x| (x, z))).find(|&(x, z)| self.fits(kind, x, z, 0).is_ok())
        });
        match spot {
            Some((x, z)) => {
                // (An id space already used up isn't a village: `valid` refuses it.)
                let Some(next) = self.next_id.checked_add(1) else { return };
                let id = self.next_id;
                self.next_id = next;
                // Before the walls, the order a save keeps them in.
                let at = self.buildings.iter().position(|b| b.kind == Kind::Wall).unwrap_or(self.buildings.len());
                self.buildings.insert(at, Building { id, kind, level: 1, x, z, ..Building::default() });
            }
            // No 2×2 gap anywhere (never seen): the Lodge's next price comes
            // back as Crowns instead, so the mason can be bought back.
            None => self.gems = self.gems.saturating_add(LODGE_CROWNS[self.count(kind).min(LODGE_CROWNS.len() - 1)].max(500)),
        }
    }

    /// v6 → v7 (step 5.4, Clash's numbers): the map grew from 30 to 44 tiles,
    /// so every building moves `V7_SHIFT` tiles in to stay in the middle;
    /// where Clash allows fewer of a kind at this Keep than we did, the
    /// lowest-level extras (idle before busy, newest first) are removed and what they cost (at the v6 prices
    /// they were bought at, plus a running upgrade) comes back. Timers carry
    /// over; `clamp` then trims levels to the new per-Keep limits.
    fn migrate_v7(&mut self) {
        for b in &mut self.buildings {
            b.x = b.x.saturating_add(V7_SHIFT);
            b.z = b.z.saturating_add(V7_SHIFT);
        }
        let th = self.town_hall_level();
        // The kinds Clash allows fewer of than v6 did (never the Keep: two
        // Keeps is not a village, and `valid` refuses it).
        let fewer = [Kind::GoldMine, Kind::ElixirCollector, Kind::GoldStorage, Kind::ElixirStorage, Kind::Cannon, Kind::ArcherTower];
        for kind in fewer {
            let allowed = kind.max_count(th);
            while self.count(kind) > allowed {
                let Some(i) = (0..self.buildings.len())
                    .filter(|&i| self.buildings[i].kind == kind)
                    .min_by_key(|&i| {
                        let b = &self.buildings[i];
                        (b.level, b.busy(), std::cmp::Reverse(b.id))
                    })
                else {
                    break;
                };
                let b = self.buildings.remove(i);
                let top = if b.busy() { b.level + 1 } else { b.level };
                for level in 1..=top {
                    self.refund(v6_cost(b.kind, level));
                }
            }
        }
        // Levels over what Clash allows at this Keep come back at the v6
        // price they were bought at, and so does an upgrade running past it.
        let mut back = Vec::new();
        for b in &mut self.buildings {
            let max = b.kind.max_level_at(th).min(b.kind.max_level()).max(1);
            if b.busy() && b.level >= max {
                back.push(v6_cost(b.kind, b.level + 1));
                b.done_at = 0;
                b.started_at = 0;
            }
            while b.level > max {
                back.push(v6_cost(b.kind, b.level));
                b.level -= 1;
            }
            // Output waiting over the new (lower) holds goes into storage.
            if let Some((r, _, holds)) = b.kind.production(b.level) {
                let over = b.banked_milli.saturating_sub(holds * 1000);
                b.banked_milli -= over;
                back.push((r, u32::try_from(over / 1000).unwrap_or(u32::MAX)));
            }
        }
        for r in back {
            self.refund(r);
        }
        self.overflow_to_crowns();
    }

    /// Whatever no longer fits storage is paid in Crowns at Clash's resource
    /// price, never lost (migration v7 and over-limit refunds).
    fn overflow_to_crowns(&mut self) {
        let (gc, ec) = self.caps();
        let (gc, ec) = (gc.max(START_GOLD), ec.max(START_ELIXIR));
        let over = u64::from(self.gold.saturating_sub(gc));
        let over_e = u64::from(self.elixir.saturating_sub(ec));
        self.gold = self.gold.min(gc);
        self.elixir = self.elixir.min(ec);
        self.gems = self.gems.saturating_add(gems_for_resources(over)).saturating_add(gems_for_resources(over_e));
    }

    /// Pays an amount back (migration refunds).
    fn refund(&mut self, (r, n): (Res, u32)) {
        match r {
            Res::Gold => self.gold = self.gold.saturating_add(n),
            Res::Elixir => self.elixir = self.elixir.saturating_add(n),
            Res::Gems => self.gems = self.gems.saturating_add(n),
        }
    }

    /// Clamps every number the rules limit, and pads or truncates per-troop and
    /// per-camp lists, so an old save always fits today's rules.
    pub fn clamp(&mut self) {
        self.clamp_buildings();
        // Layout slots keep only spots play can make (after any building above went).
        let mut layouts = std::mem::take(&mut self.layouts);
        for l in &mut layouts {
            l.clean(self);
        }
        self.layouts = layouts;
    }

    fn clamp_buildings(&mut self) {
        for b in &mut self.buildings {
            let max = b.kind.max_level();
            b.level = b.level.min(max);
            if b.busy() && b.level >= max {
                // Upgrading past the (new) max: the work is dropped.
                b.done_at = 0;
                b.started_at = 0;
            }
        }
        let th = self.town_hall_level();
        // One level per hero kind, never above what this Keep allows.
        self.hero_levels.resize(HEROES.len(), 0);
        for h in HEROES {
            let cap = h.cap(th);
            let l = &mut self.hero_levels[h.index()];
            *l = (*l).min(cap);
        }
        // More walls, traps or Trebuchets than this Keep allows: the newest
        // go, and what they cost comes back (walls were free).
        let mut trimmed = false;
        for kind in KINDS.into_iter().filter(|k| k.keep_limited()) {
            let allowed = kind.max_count(th);
            while self.count(kind) > allowed {
                let Some(i) = (0..self.buildings.len()).filter(|&i| self.buildings[i].kind == kind).max_by_key(|&i| self.buildings[i].id) else {
                    break;
                };
                let b = self.buildings.remove(i);
                let top = if b.busy() { b.level + 1 } else { b.level };
                for level in 1..=top.min(kind.max_level()) {
                    self.refund(kind.cost(level));
                }
                trimmed = true;
            }
        }
        // Only standing traps can be sprung, each once.
        let mut sprung = std::mem::take(&mut self.sprung);
        sprung.sort_unstable();
        sprung.dedup();
        sprung.retain(|&id| self.get(id).is_some_and(|b| b.kind.is_trap()));
        self.sprung = sprung;
        for b in &mut self.buildings {
            // A wall never has a timer.
            if b.kind == Kind::Wall {
                b.done_at = 0;
                b.started_at = 0;
            }
            let max = b.kind.max_level_at(th).max(1);
            b.level = b.level.min(max);
            if b.busy() && b.level >= max {
                // Upgrading past what this Keep allows: the work is dropped.
                b.done_at = 0;
                b.started_at = 0;
            }
            let holds = b.kind.production(b.level).map_or(0, |(_, _, h)| h);
            // A power hour lets a mine hold twice as much until it is collected.
            b.banked_milli = b.banked_milli.min(holds * 2000);
        }
        // Troop levels: one per troop, 1 up to what this Hall allows (Clash's
        // "Laboratory Level Required"); research needs a Hall that can take
        // the troop one level up, or it is dropped and refunded in full
        // (over storage: Crowns, like the other refunds here).
        self.troop_levels.resize(TROOPS.len(), 1);
        let hall = self.hall_level();
        for t in TROOPS {
            let l = &mut self.troop_levels[t.index()];
            *l = (*l).clamp(1, t.top_with_hall(hall));
        }
        // Spell levels the same way (Keep 2-5 pack piece 5).
        self.spell_levels.resize(SPELLS.len(), 1);
        for sp in SPELLS {
            let l = &mut self.spell_levels[sp.index()];
            *l = (*l).clamp(1, sp.top_with_hall(hall));
        }
        if self.research.is_some() && self.research_spell.is_some() {
            self.research_spell = None;
        }
        if let Some(t) = self.research {
            let ok = self.troop_level(t) < t.top_with_hall(hall) && self.research_done >= self.research_start;
            if !ok {
                let (cost, ..) = t.research(self.troop_level(t) + 1).unwrap_or_default();
                self.research = None;
                self.research_start = 0;
                self.research_done = 0;
                self.refund((Res::Elixir, cost));
                trimmed = true;
            }
        } else if let Some(sp) = self.research_spell {
            let ok = self.spell_level(sp) < sp.top_with_hall(hall) && self.research_done >= self.research_start;
            if !ok {
                let (cost, ..) = sp.research(self.spell_level(sp) + 1).unwrap_or_default();
                self.research_spell = None;
                self.research_start = 0;
                self.research_done = 0;
                self.refund((Res::Elixir, cost));
                trimmed = true;
            }
        } else {
            self.research_start = 0;
            self.research_done = 0;
        }
        self.army.resize(TROOPS.len(), 0);
        self.stars.resize(CAMP_COUNT, 0);
        self.taken_gold.resize(CAMP_COUNT, 0);
        self.taken_grain.resize(CAMP_COUNT, 0);
        for s in &mut self.stars {
            *s = (*s).min(3);
        }
        // Never more taken than a level holds.
        for (n, l) in crate::battle::CAMPAIGN.iter().enumerate() {
            self.taken_gold[n] = self.taken_gold[n].min(l.gold);
            self.taken_grain[n] = self.taken_grain[n].min(l.grain);
        }
        self.queue.truncate(QUEUE_MAX);
        // An army over its housing: drop queued troops from the back, then
        // trained ones from the last kind.
        let cap = u64::from(self.housing_cap());
        let used = |t: &Town| -> u64 {
            let trained: u64 = TROOPS.iter().map(|k| u64::from(t.trained(*k)) * u64::from(k.housing())).sum();
            trained + t.queue.iter().map(|k| u64::from(k.housing())).sum::<u64>()
        };
        while used(self) > cap && !self.queue.is_empty() {
            self.queue.pop();
        }
        for k in TROOPS.iter().rev() {
            let over = used(self).saturating_sub(cap);
            if over == 0 {
                break;
            }
            let have = u64::from(self.trained(*k));
            let drop = have.min(over.div_ceil(u64::from(k.housing())));
            self.army[k.index()] = (have - drop) as u32;
        }
        if self.queue.is_empty() {
            self.queue_start = 0;
        }
        // What was paid per queued troop: one each (dropped with the troops
        // dropped above, a missing one at its level-1 price), never more than
        // its top level's price.
        let queue = self.queue.clone();
        self.queue_paid.truncate(queue.len());
        for (i, t) in queue.iter().enumerate() {
            match self.queue_paid.get_mut(i) {
                Some(p) => *p = (*p).min(t.cost(TROOP_TOP)),
                None => self.queue_paid.push(t.cost(1)),
            }
        }
        // Spells over the Chapel's space: queued ones from the back, then
        // brewed ones from the last kind (as the army).
        self.spells.resize(SPELLS.len(), 0);
        self.spell_queue.truncate(QUEUE_MAX);
        self.spell_paid.truncate(QUEUE_MAX);
        let cap = u64::from(self.spell_cap());
        let used = |t: &Town| -> u64 {
            let brewed: u64 = SPELLS.iter().map(|k| u64::from(t.brewed(*k)) * u64::from(k.housing())).sum();
            brewed + t.spell_queue.iter().map(|k| u64::from(k.housing())).sum::<u64>()
        };
        while used(self) > cap && !self.spell_queue.is_empty() {
            self.spell_queue.pop();
            self.spell_paid.pop();
        }
        for k in SPELLS.iter().rev() {
            let over = used(self).saturating_sub(cap);
            if over == 0 {
                break;
            }
            let have = u64::from(self.brewed(*k));
            let drop = have.min(over.div_ceil(u64::from(k.housing())));
            self.spells[k.index()] = (have - drop) as u32;
        }
        if self.spell_queue.is_empty() {
            self.spell_start = 0;
        }
        if trimmed {
            // A refund over storage is paid in Crowns, like migration v7.
            self.overflow_to_crowns();
        }
        let (gc, ec) = self.caps();
        self.gold = self.gold.min(gc.max(START_GOLD));
        self.elixir = self.elixir.min(ec.max(START_ELIXIR));
    }

    /// Whether a village could have come from play: unique ids below next_id,
    /// one Town Hall, counts and levels within limits, on the grid without
    /// overlaps, no more busy builders than builders, nothing over its cap.
    pub fn valid(&self) -> bool {
        let bs = &self.buildings;
        let ids_ok = bs.iter().enumerate().all(|(i, b)| {
            b.id != 0 && b.id < self.next_id && bs[..i].iter().all(|o| o.id != b.id)
        });
        let th = self.town_hall_level();
        let counts_ok = self.count(Kind::TownHall) == 1
            && KINDS.iter().all(|&k| self.count(k) <= k.max_count(MAX_LEVEL))
            && KINDS.iter().filter(|k| k.keep_limited()).all(|&k| self.count(k) <= k.max_count(th));
        let sprung_ok = self.sprung.iter().enumerate().all(|(i, &id)| {
            self.get(id).is_some_and(|b| b.kind.is_trap()) && !self.sprung[..i].contains(&id)
        });
        let levels_ok = bs.iter().all(|b| {
            let top = if b.busy() { b.level + 1 } else { b.level.max(1) };
            top <= b.kind.max_level_at(th).max(1)
        });
        let grid_ok = bs.iter().enumerate().all(|(i, b)| {
            let s = b.kind.size();
            (0..=GRID - s).contains(&b.x)
                && (0..=GRID - s).contains(&b.z)
                && bs[..i].iter().all(|o| {
                    let os = o.kind.size();
                    !(b.x < o.x + os && o.x < b.x + s && b.z < o.z + os && o.z < b.z + s)
                })
        });
        let banked_ok = bs.iter().all(|b| {
            let holds = b.kind.production(b.level).map_or(0, |(_, _, h)| h);
            b.banked_milli <= holds * 2000
        });
        let (gc, ec) = self.caps();
        ids_ok
            && counts_ok
            && sprung_ok
            && levels_ok
            && grid_ok
            && banked_ok
            && self.builders_busy() <= self.builders()
            && self.army.len() == TROOPS.len()
            && self.troop_levels.len() == TROOPS.len()
            && TROOPS.iter().all(|t| (1..=t.top_with_hall(self.hall_level())).contains(&self.troop_level(*t)))
            && self.stars.len() == CAMP_COUNT
            && self.stars.iter().all(|&s| s <= 3)
            && self.taken_gold.len() == CAMP_COUNT
            && self.taken_grain.len() == CAMP_COUNT
            && self.queue.len() <= QUEUE_MAX
            && self.queue_paid.len() == self.queue.len()
            && self.housing_used() <= self.housing_cap()
            && self.spells.len() == SPELLS.len()
            && self.spell_levels.len() == SPELLS.len()
            && SPELLS.iter().all(|s| (1..=s.top_with_hall(self.hall_level())).contains(&self.spell_level(*s)))
            && self.spell_queue.len() <= QUEUE_MAX
            && self.spell_paid.len() == self.spell_queue.len()
            && self.spell_used() <= self.spell_cap()
            && !(self.research.is_some() && self.research_spell.is_some())
            && self.next_id < u32::MAX
            && self.gold <= gc.max(START_GOLD)
            && self.elixir <= ec.max(START_ELIXIR)
            && self.hero_levels.len() == HEROES.len()
            && HEROES.iter().all(|h| self.hero_level(*h) <= h.cap(self.town_hall_level()))
    }

    /// Hero `h`'s level (0: not recruited).
    pub fn hero_level(&self, h: Hero) -> u8 {
        self.hero_levels.get(h.index()).copied().unwrap_or(0)
    }

    /// The player's level from XP, the XP into it and the XP the next needs.
    pub fn player_level(&self) -> (u32, u64, u64) {
        player_level(self.xp)
    }

    /// Why hero `h` can't be recruited or go up a level now; else the Lore it costs.
    pub fn can_level_hero(&self, h: Hero) -> Result<u32, String> {
        let th = self.town_hall_level();
        if !h.enabled() {
            return Err("Not available yet".into());
        }
        if th < h.unlock_keep() {
            return Err(format!("Unlocks at Keep {}", h.unlock_keep()));
        }
        let level = self.hero_level(h);
        // He lives in the Dragon Roost: no recruiting without one.
        if level == 0 && h == Hero::DragonKnight && self.count(Kind::Roost) == 0 {
            return Err("Build a Dragon Roost first".into());
        }
        let Some(cost) = h.lore_cost(level) else { return Err("Top level".into()) };
        if level >= h.cap(th) {
            return Err(format!("Upgrade the Keep to level {} for more", th + 1));
        }
        if self.lore < cost {
            return Err(format!("Need {} more Lore", cost - self.lore));
        }
        Ok(cost)
    }

    /// Recruits hero `h` (free) or levels it up with Lore: instant, no mason.
    pub fn level_hero(&mut self, h: Hero) -> Result<u8, String> {
        let cost = self.can_level_hero(h)?;
        self.lore -= cost;
        self.hero_levels.resize(HEROES.len(), 0);
        self.hero_levels[h.index()] += 1;
        Ok(self.hero_levels[h.index()])
    }

    /// The heroes a raid brings: each playable, recruited hero's level (per
    /// `HEROES` index; 0: none). Empty when there is none, so a raid without
    /// heroes is the same `Battle` as before heroes (the referee's replay).
    pub fn battle_heroes(&self) -> Vec<u8> {
        let levels: Vec<u8> = HEROES.iter().map(|h| if h.enabled() { self.hero_level(*h) } else { 0 }).collect();
        if levels.iter().all(|&l| l == 0) { Vec::new() } else { levels }
    }

    /// The power-hour window, for production.
    pub fn power(&self) -> (u64, u64) {
        (self.study.power_from, self.study.power_until)
    }
    /// Banks every producer's output at `now` (before the power window moves).
    fn bank_all(&mut self, now: u64) {
        let power = self.power();
        for b in &mut self.buildings {
            if b.kind.production(b.level).is_some() && !b.busy() {
                b.banked_milli = b.waiting_milli_in(now, power);
                b.mark = now;
            }
        }
    }
    /// One server event `id` (oldest first): pays it once and moves its
    /// cursor, or returns None when this save has it already. Card events
    /// (`xp`, `card_chest`) have their own cursor, `card_event`: a client
    /// from before cards never sees them yet moves `study.last_event` past
    /// them, so they must not depend on it.
    pub fn apply_event(&mut self, id: u64, kind: &str, n: u32, day: u32, now: u64) -> Option<String> {
        if matches!(kind, "xp" | "card_chest") {
            if id <= self.card_event {
                return None;
            }
            self.card_event = id;
        } else {
            if id <= self.study.last_event {
                return None;
            }
            self.study.last_event = id;
        }
        Some(self.apply_study(kind, n, day, now))
    }
    /// The study hook: one server event (`kind`, `n`, Anki `day`) at village
    /// time `now`. The server already decided what is earned (ANTICHEAT.md v3);
    /// this only pays it. Returns what to tell the player ("" for nothing).
    pub fn apply_study(&mut self, kind: &str, n: u32, day: u32, now: u64) -> String {
        let th = u32::from(self.town_hall_level());
        match kind {
            "knowledge" => {
                let n = n.min(10_000);
                self.knowledge = self.knowledge.saturating_add(n);
                format!("📚 +{n} Knowledge from Anki")
            }
            "chest" if (1..=QUEUE_CHEST).contains(&n) => {
                let tier = if n == QUEUE_CHEST { 1 } else { n as usize - 1 };
                let (g, e) = self.pay_chest(tier, self.study.streak_on(day));
                let name = CHEST_NAMES[n as usize - 1];
                if g + e == 0 {
                    format!("🎁 {name} opened, but storage is full: spend some first next time")
                } else {
                    format!("🎁 {name}: +{g} 🪙 +{e} 🌾")
                }
            }
            "power" if n > 0 => {
                let n = n.min(POWER_HOURS_MAX);
                self.start_power(now, n);
                format!("⚡ {n} power {}: double production and training", if n == 1 { "hour" } else { "hours" })
            }
            "streak" => {
                let grew = n > self.study.streak_on(day);
                self.study.streak = n;
                self.study.streak_day = day;
                if grew && n > 0 { format!("🔥 {n}-day study streak") } else { String::new() }
            }
            "week_chest" => {
                let g = self.earn(Res::Gold, 3000 * th);
                let e = self.earn(Res::Elixir, 3000 * th);
                self.gems += 25;
                format!("🎁 Week chest: +{g} 🪙 +{e} 🌾 +25 👑")
            }
            // Cards (v19): 1 counted card = 1 XP; daily card chests pay Lore.
            "xp" => {
                let before = self.player_level().0;
                self.xp = self.xp.saturating_add(u64::from(n.min(100_000)));
                let after = self.player_level().0;
                if after > before { format!("⭐ Level {after}! +{n} XP from Anki cards") } else { format!("⭐ +{n} XP from Anki cards") }
            }
            "card_chest" if (1..=CARD_LORE.len() as u32).contains(&n) => {
                let i = n as usize - 1;
                self.lore = self.lore.saturating_add(CARD_LORE[i]);
                format!("📜 {} card chest: +{} Lore", CARD_CHEST_NAMES[i], CARD_LORE[i])
            }
            _ => String::new(),
        }
    }

    /// Pays daily chest `tier` (0 to 3): `CHEST_PAY[tier]` × Keep level of each
    /// resource, plus 10% per streak day (up to 7), up to the storage caps.
    /// Returns the (gold, elixir) that fitted.
    pub fn pay_chest(&mut self, tier: usize, streak: u32) -> (u32, u32) {
        let th = u32::from(self.town_hall_level());
        let base = CHEST_PAY[tier.min(CHEST_PAY.len() - 1)] * th;
        let pay = base + base * streak.min(7) / 10;
        (self.earn(Res::Gold, pay), self.earn(Res::Elixir, pay))
    }

    /// Adds `hours` power hours from `now` (or onto the running window).
    pub fn start_power(&mut self, now: u64, hours: u32) {
        self.bank_all(now);
        self.settle_training(now);
        let add = u64::from(hours) * HOUR_MS;
        if now >= self.study.power_until {
            self.study.power_from = now;
            self.study.power_until = now + add;
        } else {
            self.study.power_until += add;
        }
    }

    /// Whether raid `raid`'s `kind` events were applied here already.
    pub fn raid_applied(&self, raid: &str, kind: &str) -> bool {
        let pair = format!("{raid}:{kind}");
        self.raid_seen.iter().any(|p| *p == pair)
    }

    /// Applies one raid's events of one `kind` (MULTIPLAYER-SPEC 4), once:
    /// a (raid, kind) pair already applied changes nothing and returns None.
    /// Loot and refunds add up to the storage caps, losses and claw-backs
    /// take from storage down to 0, and `trap` marks each trap (n = its
    /// building id) sprung. Returns the total that changed hands.
    pub fn apply_raid(&mut self, raid: &str, kind: &str, ns: &[u32]) -> Option<u32> {
        if raid.is_empty() || !RAID_KINDS.contains(&kind) || self.raid_applied(raid, kind) {
            return None;
        }
        let total = ns.iter().fold(0u32, |a, &n| a.saturating_add(n));
        let moved = match kind {
            "loot_gold" | "refund_gold" => self.earn(Res::Gold, total),
            "loot_grain" | "refund_grain" => self.earn(Res::Elixir, total),
            "lost_gold" | "clawback_gold" => {
                let take = total.min(self.gold);
                self.gold -= take;
                take
            }
            "lost_grain" | "clawback_grain" => {
                let take = total.min(self.elixir);
                self.elixir -= take;
                take
            }
            _ => {
                self.spring_traps(ns);
                ns.len() as u32
            }
        };
        self.raid_seen.push(format!("{raid}:{kind}"));
        Some(moved)
    }

    /// The server has the save holding every pair: keep the newest
    /// `RAID_SEEN_KEEP` (its events are marked applied there, never sent again).
    pub fn trim_raid_seen(&mut self) {
        let n = self.raid_seen.len();
        if n > RAID_SEEN_KEEP {
            self.raid_seen.drain(..n - RAID_SEEN_KEEP);
        }
    }

    /// Whether trap `id` is armed (not sprung in a raid and waiting).
    pub fn armed(&self, id: u32) -> bool {
        self.get(id).is_some_and(|b| b.kind.is_trap()) && !self.sprung.contains(&id)
    }

    /// Traps that fired defending this village (a raid's end, step 6 PvP):
    /// they stay sprung until re-armed.
    pub fn spring_traps(&mut self, ids: &[u32]) {
        for &id in ids {
            if self.armed(id) {
                self.sprung.push(id);
            }
        }
    }

    /// Clash's "Rearm all": every sprung trap is armed again, free (Clash
    /// dropped re-arm costs; CLASH-NUMBERS-COMBAT.md section 4). Returns how many.
    pub fn rearm_all(&mut self) -> usize {
        let n = self.sprung.len();
        self.sprung.clear();
        n
    }

    /// Dev only: every trap fires (to see and test re-arming before raids between players).
    pub fn dev_spring(&mut self) {
        let ids: Vec<u32> = self.buildings.iter().filter(|b| b.kind.is_trap()).map(|b| b.id).collect();
        self.spring_traps(&ids);
    }

    /// Each tile's wall id (0 for none), by `z * GRID + x`.
    fn wall_grid(&self) -> Vec<u32> {
        let mut g = vec![0; (GRID * GRID) as usize];
        for b in self.buildings.iter().filter(|b| b.kind == Kind::Wall) {
            if (0..GRID).contains(&b.x) && (0..GRID).contains(&b.z) {
                g[(b.z * GRID + b.x) as usize] = b.id;
            }
        }
        g
    }

    /// Clash's Select Row: the straight run of touching walls of the same
    /// level through wall `id`, along x or z, whichever is longer (x on a
    /// tie), in order along the line. Empty when `id` isn't a wall.
    pub fn wall_row(&self, id: u32) -> Vec<u32> {
        let Some(b) = self.get(id).filter(|b| b.kind == Kind::Wall) else { return Vec::new() };
        let g = self.wall_grid();
        let same = |x: i32, z: i32| -> Option<u32> {
            if !(0..GRID).contains(&x) || !(0..GRID).contains(&z) {
                return None;
            }
            let id = g[(z * GRID + x) as usize];
            self.get(id).filter(|o| o.level == b.level).map(|o| o.id)
        };
        let line = |dx: i32, dz: i32| -> Vec<u32> {
            let (mut x, mut z) = (b.x, b.z);
            while same(x - dx, z - dz).is_some() {
                x -= dx;
                z -= dz;
            }
            let mut out = Vec::new();
            while let Some(id) = same(x, z) {
                out.push(id);
                x += dx;
                z += dz;
            }
            out
        };
        let (along_x, along_z) = (line(1, 0), line(0, 1));
        if along_z.len() > along_x.len() { along_z } else { along_x }
    }

    /// What upgrading every wall in `ids` one level costs, all at once
    /// (Clash's Upgrade Row: one price; walls upgrade instantly, no mason).
    pub fn row_cost(&self, ids: &[u32]) -> Result<(Res, u32), String> {
        let th = self.town_hall_level();
        let mut level = None;
        for &id in ids {
            let b = self.get(id).filter(|b| b.kind == Kind::Wall).ok_or("Not a wall")?;
            if *level.get_or_insert(b.level) != b.level {
                return Err("Walls of different levels".into());
            }
        }
        let level = level.ok_or("No walls selected")?;
        let next = level + 1;
        if level >= Kind::Wall.max_level() {
            return Err("Max level".into());
        }
        if next > Kind::Wall.max_level_at(th) {
            return Err(format!("Needs Keep level {}", Kind::Wall.keep_for(next)));
        }
        let (r, each) = Kind::Wall.cost(next);
        let total = u64::from(each) * ids.len() as u64;
        // Clash hides Upgrade Row when the total is more than storage holds.
        if total > u64::from(self.caps().0.max(START_GOLD)) {
            return Err("More than your storage holds".into());
        }
        Ok((r, total as u32))
    }

    /// Upgrades every wall in `ids` one level, charged once; all or nothing.
    pub fn upgrade_row(&mut self, ids: &[u32]) -> Result<(), String> {
        let (r, n) = self.row_cost(ids)?;
        self.afford(r, n)?;
        self.spend(r, n);
        for &id in ids {
            if let Some(i) = self.index(id) {
                self.buildings[i].level += 1;
            }
        }
        Ok(())
    }

    /// Where the walls in `ids` would go turned a quarter about wall
    /// `pivot` (Clash's Rotate Row), or why they can't.
    pub fn rotated_row(&self, ids: &[u32], pivot: u32) -> Result<Vec<(u32, i32, i32)>, String> {
        let p = self.get(pivot).filter(|b| b.kind == Kind::Wall).ok_or("Not a wall")?;
        let mut out = Vec::new();
        for &id in ids {
            let b = self.get(id).filter(|b| b.kind == Kind::Wall).ok_or("Not a wall")?;
            let (dx, dz) = (b.x - p.x, b.z - p.z);
            let (x, z) = (p.x - dz, p.z + dx);
            if !(0..GRID).contains(&x) || !(0..GRID).contains(&z) {
                return Err("Off the edge".into());
            }
            let blocked = self.buildings.iter().any(|o| !ids.contains(&o.id) && o.covers(x, z));
            if blocked {
                return Err("Something is in the way".into());
            }
            out.push((id, x, z));
        }
        Ok(out)
    }

    /// Turns the row; a refused turn changes nothing.
    pub fn rotate_row(&mut self, ids: &[u32], pivot: u32) -> Result<(), String> {
        for (id, x, z) in self.rotated_row(ids, pivot)? {
            if let Some(i) = self.index(id) {
                self.buildings[i].x = x;
                self.buildings[i].z = z;
            }
        }
        Ok(())
    }

    /// Where the next wall of a chain goes after one placed at (x, z) going
    /// `dir`: straight on if free, else to either side, else back.
    pub fn next_wall_spot(&self, x: i32, z: i32, dir: (i32, i32)) -> Option<(i32, i32)> {
        let (dx, dz) = if dir == (0, 0) { (1, 0) } else { dir };
        [(dx, dz), (-dz, dx), (dz, -dx), (-dx, -dz)]
            .into_iter()
            .map(|(a, b)| (x + a, z + b))
            .find(|&(nx, nz)| self.fits(Kind::Wall, nx, nz, 0).is_ok())
    }

    /// Where a building of `kind` would first fit, scanning from the middle out.
    pub fn free_spot(&self, kind: Kind) -> Option<(i32, i32)> {
        let s = kind.size();
        let mut spots: Vec<(i32, i32)> = (0..=GRID - s)
            .flat_map(|z| (0..=GRID - s).map(move |x| (x, z)))
            .collect();
        let mid = (GRID - s) / 2;
        spots.sort_by_key(|&(x, z)| ((x - mid).abs().max((z - mid).abs()), z, x));
        self.first_free(kind, spots)
    }

    /// The free spot (a one-tile path kept around everything) whose middle is
    /// nearest the tile point (`cx`, `cz`): where the screen's middle looks, so
    /// a new building lands in view (V-02), not in the first free corner.
    pub fn free_spot_near(&self, kind: Kind, cx: f32, cz: f32) -> Option<(i32, i32)> {
        let s = kind.size();
        let mut spots: Vec<(i32, i32)> = (0..=GRID - s)
            .flat_map(|z| (0..=GRID - s).map(move |x| (x, z)))
            .collect();
        // Twice the distance, squared, in whole half-tiles (deterministic ties: z, then x).
        let (tx, tz) = ((cx * 2.0).round() as i64, (cz * 2.0).round() as i64);
        spots.sort_by_key(|&(x, z)| {
            let (dx, dz) = (i64::from(2 * x + s) - tx, i64::from(2 * z + s) - tz);
            (dx * dx + dz * dz, z, x)
        });
        self.first_free(kind, spots)
    }

    fn first_free(&self, kind: Kind, spots: Vec<(i32, i32)>) -> Option<(i32, i32)> {
        let s = kind.size();
        spots.into_iter().find(|&(x, z)| {
            !self.buildings.iter().any(|b| {
                let bs = b.kind.size();
                // Keep a one-tile path around everything.
                x < b.x + bs + 1 && b.x < x + s + 1 && z < b.z + bs + 1 && b.z < z + s + 1
            })
        })
    }
}

/// What a building cost to reach `level` under save contract 6 (the prices
/// before Clash's), for refunding what migration v7 removes.
fn v6_cost(kind: Kind, level: u8) -> (Res, u32) {
    let i = usize::from(level.clamp(1, 8) - 1);
    let mine = [150, 300, 700, 1400, 3000, 6000, 12000, 24000][i];
    let store = [300, 600, 1200, 3000, 8000, 20000, 50000, 100000][i];
    match kind {
        Kind::TownHall => (Res::Gold, [0, 1000, 3000, 8000, 20000, 50000, 120000, 300000][i]),
        Kind::GoldMine => (Res::Elixir, mine),
        Kind::ElixirCollector => (Res::Gold, mine),
        Kind::GoldStorage => (Res::Elixir, store),
        Kind::ElixirStorage => (Res::Gold, store),
        Kind::BuilderHut => (Res::Gold, if i == 0 { 500 } else { 0 }),
        Kind::Barracks => (Res::Elixir, [180, 550, 1400, 3000, 7000, 15000, 30000, 60000][i]),
        Kind::ArmyCamp => (Res::Elixir, [220, 700, 1600, 3500, 8000, 17000, 34000, 70000][i]),
        Kind::Cannon => (Res::Gold, [300, 800, 1700, 4000, 9000, 20000, 45000, 90000][i]),
        Kind::ArcherTower => (Res::Gold, [900, 1800, 3200, 7000, 15000, 32000, 65000, 120000][i]),
        Kind::Wall | Kind::Mortar | Kind::Bomb | Kind::SpringTrap | Kind::GiantBomb | Kind::Lab | Kind::AirDefense | Kind::MageTower | Kind::Chapel | Kind::AirBomb | Kind::Roost => (Res::Gold, 0),
    }
}
