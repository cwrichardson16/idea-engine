//! Heroes (owner decision 2026-12-02: "hero + Lore chests + XP"; roster 2026-12-02 late).
//!
//! A hero is levelled with Lore (only from Anki's daily card chests) and has
//! no builder timer: an upgrade is instant. Each kind has its own unlock
//! Keep, level table, Lore costs, battle stats and one active ability; the
//! village keeps one level per kind (`Town::hero_levels`, saved as a list
//! keyed by the kind's `key`, so a new hero never needs a save bump).
//!
//! Only the Dragon Knight (Keep 4) is playable. The other roster entries are
//! here so the list is ready; they are disabled: locked, never shown to
//! players, never recruitable, never brought to a raid. Looks are generic
//! for now (art comes later).
//!
//! Our own numbers, shaped like Clash's first hero: sturdy, a hit a second,
//! the level cap rising with the Keep (Keep 4: 5, 5: 10, 6: 20, 7: 40,
//! 8: 60; see `Hero::cap`), each level costing more than the last.

use crate::battle::{HP, MILLI, TPS};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hero {
    /// A melee knight with a baby dragon that grows with his level.
    /// Ability: Dragonfire, a fire cone at the buildings in front of him.
    #[default]
    DragonKnight,
    /// Disabled roster entry: a healer (Keep 6, later).
    PlagueDoctor,
    /// Disabled roster entry: ranged (Keep 8, later).
    Huntress,
    /// Disabled roster entry: a flyer (later).
    StoneGargoyle,
}

/// Every hero kind, in save-list order (new kinds only ever go at the end).
pub const HEROES: [Hero; 4] = [Hero::DragonKnight, Hero::PlagueDoctor, Hero::Huntress, Hero::StoneGargoyle];

/// The highest hero level of any kind (the Dragon Knight's; see `Hero::max_level`).
pub const HERO_MAX: u8 = 60;

/// Dragon Knight, by level from 1: hit points and damage per hit (whole
/// points; one hit a second), and the Lore to go from level L to L + 1.
/// Levels 1 to 10 are the original numbers, unchanged (owner feedback
/// 2026-12-03 #20 took him to 60; village/DK60.md has the full table).
/// Above 10, like Clash's first hero: hit points +120 a level up to 35 then
/// +130 (8,230 at 60, about 7.5x level 1); damage +7 then +8 (491, 7x).
const DK_HP: [i32; 60] = [1100, 1180, 1260, 1350, 1440, 1540, 1640, 1750, 1860, 1980, 2100, 2220, 2340, 2460, 2580, 2700, 2820, 2940, 3060, 3180, 3300, 3420, 3540, 3660, 3780, 3900, 4020, 4140, 4260, 4380, 4500, 4620, 4740, 4860, 4980, 5110, 5240, 5370, 5500, 5630, 5760, 5890, 6020, 6150, 6280, 6410, 6540, 6670, 6800, 6930, 7060, 7190, 7320, 7450, 7580, 7710, 7840, 7970, 8100, 8230];
const DK_HIT: [i32; 60] = [70, 74, 78, 83, 88, 93, 98, 104, 110, 116, 123, 130, 137, 144, 151, 158, 165, 172, 179, 186, 193, 200, 207, 214, 221, 228, 235, 242, 249, 256, 263, 270, 277, 284, 291, 299, 307, 315, 323, 331, 339, 347, 355, 363, 371, 379, 387, 395, 403, 411, 419, 427, 435, 443, 451, 459, 467, 475, 483, 491];
/// Lore: levels 1 to 10 as before (2,090 in all); then 505 rising slowly
/// to 1,250 for 59 to 60 (500 + 3k + 600 (k/50)^3 for the k-th level past
/// 10, in fives). 38,905 Lore from 1 to 60: about 278 days at the free
/// chests' 140 a day.
const DK_LORE: [u32; 59] = [50, 80, 110, 150, 200, 260, 330, 410, 500, 505, 510, 515, 520, 525, 530, 535, 540, 545, 550, 555, 560, 565, 570, 575, 580, 585, 590, 595, 600, 605, 615, 625, 640, 650, 660, 675, 690, 705, 720, 735, 755, 770, 790, 810, 830, 855, 875, 900, 925, 955, 980, 1010, 1040, 1070, 1105, 1140, 1175, 1210, 1250];
/// Dragonfire's damage to each building in the cone, by level (the dragon
/// grows): +40 a level to 10 as before, then +150 at every fifth level
/// (15, 20, ..., 60: 2,160, about 7x level 1).
const DK_FIRE: [i32; 60] = [300, 340, 380, 420, 460, 500, 540, 580, 620, 660, 660, 660, 660, 660, 810, 810, 810, 810, 810, 960, 960, 960, 960, 960, 1110, 1110, 1110, 1110, 1110, 1260, 1260, 1260, 1260, 1260, 1410, 1410, 1410, 1410, 1410, 1560, 1560, 1560, 1560, 1560, 1710, 1710, 1710, 1710, 1710, 1860, 1860, 1860, 1860, 1860, 2010, 2010, 2010, 2010, 2010, 2160];
/// Dragonfire's reach from the knight (milli-tiles) and its cone: 90 degrees wide.
pub const DRAGONFIRE_REACH: i64 = 4 * MILLI;

fn at(table: &[i32], level: u8) -> i32 {
    table[(level.max(1) as usize - 1).min(table.len() - 1)]
}

impl Hero {
    pub fn key(self) -> &'static str {
        match self {
            Hero::DragonKnight => "dragonknight",
            Hero::PlagueDoctor => "plaguedoctor",
            Hero::Huntress => "huntress",
            Hero::StoneGargoyle => "gargoyle",
        }
    }
    pub fn from_key(key: &str) -> Option<Hero> {
        HEROES.into_iter().find(|h| h.key() == key)
    }
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        match self {
            Hero::DragonKnight => "Dragon Knight",
            Hero::PlagueDoctor => "Plague Doctor",
            Hero::Huntress => "Huntress",
            Hero::StoneGargoyle => "Stone Gargoyle",
        }
    }
    pub fn role(self) -> &'static str {
        match self {
            Hero::DragonKnight => "Melee",
            Hero::PlagueDoctor => "Healer",
            Hero::Huntress => "Ranged",
            Hero::StoneGargoyle => "Flyer",
        }
    }
    /// Playable now. Disabled kinds stay locked and hidden.
    pub fn enabled(self) -> bool {
        self == Hero::DragonKnight
    }
    /// The Keep level that unlocks it (Stone Gargoyle: later, past Keep 8).
    pub fn unlock_keep(self) -> u8 {
        match self {
            Hero::DragonKnight => 4,
            Hero::PlagueDoctor => 6,
            Hero::Huntress => 8,
            Hero::StoneGargoyle => 9,
        }
    }
    /// Its top level: the Dragon Knight 60, the disabled kinds 10 (as before).
    pub fn max_level(self) -> u8 {
        match self {
            Hero::DragonKnight => HERO_MAX,
            _ => 10,
        }
    }
    /// The highest level it may reach at Keep `keep` (0: locked).
    ///
    /// Dragon Knight, like Clash's Town Hall caps for its first hero (Keep 8
    /// is the top Keep, `economy::MAX_LEVEL`):
    ///
    /// | Keep | top level | was (to 2026-12-03) |
    /// |-----:|----------:|--------------------:|
    /// |  1-3 |         0 |                   0 |
    /// |    4 |         5 |                   5 |
    /// |    5 |        10 |                   7 |
    /// |    6 |        20 |                  10 |
    /// |    7 |        40 |                  10 |
    /// |    8 |        60 |                  10 |
    ///
    /// Every cap is at least the old one, so no kept hero is ever clamped
    /// down. The disabled kinds keep the old ladder (5, 7, then 10).
    pub fn cap(self, keep: u8) -> u8 {
        if !self.enabled() || keep < self.unlock_keep() {
            return 0;
        }
        let above = keep - self.unlock_keep();
        let cap = match self {
            Hero::DragonKnight => match above {
                0 => 5,
                1 => 10,
                2 => 20,
                3 => 40,
                _ => 60,
            },
            _ => match above {
                0 => 5,
                1 => 7,
                _ => 10,
            },
        };
        cap.min(self.max_level())
    }
    /// Lore to go from `level` to `level + 1` (recruiting, 0 to 1, is free);
    /// None at the top.
    pub fn lore_cost(self, level: u8) -> Option<u32> {
        if level == 0 {
            return Some(0);
        }
        if level >= self.max_level() {
            return None;
        }
        DK_LORE.get(level as usize - 1).copied()
    }
    /// Which look the hero wears at `level`: a new one every 10 levels,
    /// 0 (levels 1-10) to 5 (51-60). Only the tier for now (art comes later).
    pub fn look_tier(self, level: u8) -> u8 {
        (level.clamp(1, self.max_level()) - 1) / 10
    }
    /// The ability's name and what it does.
    pub fn ability(self) -> (&'static str, &'static str) {
        match self {
            Hero::DragonKnight => ("Dragonfire", "His dragon breathes a cone of fire at the buildings in front of him (once a battle)"),
            Hero::PlagueDoctor => ("Remedy", "Heals troops nearby"),
            Hero::Huntress => ("Volley", "A rain of arrows"),
            Hero::StoneGargoyle => ("Dive", "Swoops onto a defence"),
        }
    }
    /// Battle stats at `level`, the way `battle::troop_stats` gives a troop's:
    /// (hit points, damage per hit, ticks between hits, milli-tiles per tick,
    /// reach in milli-tiles), hit points and damage in tenths. Walks 2 tiles a
    /// second, reaches 0.6 tile. Disabled kinds share the knight's table.
    pub fn stats(self, level: u8) -> (i32, i32, u32, i64, i64) {
        let level = level.min(self.max_level());
        (at(&DK_HP, level) * HP, at(&DK_HIT, level) * HP, TPS, 2000 / i64::from(TPS), 600)
    }
    /// The ability's damage to each building it reaches, in tenths.
    pub fn ability_damage(self, level: u8) -> i32 {
        at(&DK_FIRE, level.min(self.max_level())) * HP
    }
    /// The baby dragon's drawn size at `level` (drawing only): it grows
    /// every level to 10 as before (0.85), then a little with each new look
    /// (1.0 at 51-60), so a level-60 dragon isn't drawn four times as big.
    pub fn dragon_scale(self, level: u8) -> f32 {
        0.35 + 0.05 * f32::from(level.clamp(1, 10)) + 0.03 * f32::from(self.look_tier(level))
    }
}

/// The player's level from total XP (1 card = 1 XP): level L to L + 1 costs
/// 50 x L, so level L starts at 25 L (L - 1). Returns (level, XP into it,
/// XP the next level needs from its start).
pub fn player_level(xp: u64) -> (u32, u64, u64) {
    let mut l: u64 = 1;
    while 25 * (l + 1) * l <= xp {
        l += 1;
    }
    (l as u32, xp - 25 * l * (l - 1), 50 * l)
}

/// Lore each daily card chest pays (server `CARD_LORE`), its name and its card count.
pub const CARD_LORE: [u32; 5] = [20, 40, 80, 70, 70];
pub const CARD_TIERS: [u32; 5] = [100, 300, 600, 1000, 1200];
pub const CARD_CHEST_NAMES: [&str; 5] = ["Bronze", "Silver", "Gold", "Diamond", "Mythic"];
