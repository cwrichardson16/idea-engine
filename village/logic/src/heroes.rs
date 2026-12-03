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
//! the level cap rising with the Keep (Keep 4: 5, Keep 5: 7, Keep 6 up: 10),
//! each level costing more than the last.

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

/// The highest hero level of any kind.
pub const HERO_MAX: u8 = 10;

/// Dragon Knight, by level from 1: hit points and damage per hit (whole
/// points; one hit a second), and the Lore to go from level L to L + 1.
const DK_HP: [i32; 10] = [1100, 1180, 1260, 1350, 1440, 1540, 1640, 1750, 1860, 1980];
const DK_HIT: [i32; 10] = [70, 74, 78, 83, 88, 93, 98, 104, 110, 116];
const DK_LORE: [u32; 9] = [50, 80, 110, 150, 200, 260, 330, 410, 500];
/// Dragonfire's damage to each building in the cone, by level (the dragon grows).
const DK_FIRE: [i32; 10] = [300, 340, 380, 420, 460, 500, 540, 580, 620, 660];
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
    /// The highest level it may reach at Keep `keep` (0: locked).
    pub fn cap(self, keep: u8) -> u8 {
        if !self.enabled() || keep < self.unlock_keep() {
            return 0;
        }
        match keep - self.unlock_keep() {
            0 => 5,
            1 => 7,
            _ => HERO_MAX,
        }
    }
    /// Lore to go from `level` to `level + 1` (recruiting, 0 to 1, is free);
    /// None at the top.
    pub fn lore_cost(self, level: u8) -> Option<u32> {
        if level == 0 {
            return Some(0);
        }
        DK_LORE.get(level as usize - 1).copied()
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
        (at(&DK_HP, level) * HP, at(&DK_HIT, level) * HP, TPS, 2000 / i64::from(TPS), 600)
    }
    /// The ability's damage to each building it reaches, in tenths.
    pub fn ability_damage(self, level: u8) -> i32 {
        at(&DK_FIRE, level) * HP
    }
    /// The baby dragon's drawn size at `level` (drawing only): it grows.
    pub fn dragon_scale(self, level: u8) -> f32 {
        0.35 + 0.05 * f32::from(level.clamp(1, HERO_MAX))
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
