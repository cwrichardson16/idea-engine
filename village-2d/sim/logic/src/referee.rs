//! The referee (MULTIPLAYER-SPEC section 3, slice S0): re-runs a raid from
//! its inputs alone (the defender's layout, the attacker's army and levels,
//! and the timed drop log) with the same `Battle` the game plays, so a
//! server can recompute destroyed buildings, % and stars instead of trusting
//! the client. No world, no engine resources: only `battle.rs` maths.
//!
//! Timing: a drop's `at` is the number of `Battle::step` calls made before
//! it (`Battle::scout + Battle::tick` while the battle runs), which is what
//! the game has done when the tap is handled (commands run before
//! `fight::step` in `Village::tick`). Drops the battle refuses (inside the
//! red border, none left, over) are skipped and counted, exactly as the game
//! toasts and ignores them.

use crate::battle::{Battle, Plan, BATTLE_TICKS, SCOUT_TICKS};
use crate::economy::{Spell, Troop};

/// What happens at one moment of the raid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Troop(Troop, i32, i32),
    Spell(Spell, i32, i32),
    Surrender,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    /// `Battle::step` calls made before this act.
    pub at: u32,
    pub act: Act,
}

/// Everything a raid depends on.
#[derive(Clone, Debug, Default)]
pub struct Raid {
    pub plan: Vec<Plan>,
    /// Loot holders already spent (bitmask by plan index), as `Battle::on`.
    pub looted: u32,
    /// Troops brought, per `TROOPS` index, and their levels.
    pub army: Vec<u32>,
    pub troop_levels: Vec<u8>,
    /// Spells brought, per `SPELLS` index, and their levels.
    pub spells: Vec<u32>,
    pub spell_levels: Vec<u8>,
    /// A single-player level (no scouting, no clock); PvP raids are timed.
    pub untimed: bool,
    /// The single-player level number (0 for PvP).
    pub camp: u32,
    /// In `at` order (ties keep their order).
    pub drops: Vec<Drop>,
}

/// The referee's verdict.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub destroyed: u32,
    pub buildings: u32,
    pub percent: u32,
    pub stars: u8,
    pub gold: u32,
    pub grain: u32,
    /// Steps run (scouting + battle ticks).
    pub steps: u32,
    /// Plan indexes of buildings destroyed (walls and traps excluded).
    pub destroyed_ids: Vec<u32>,
    /// Drops the battle refused.
    pub refused: u32,
}

/// The battle as it stands before the first step.
pub fn start(raid: &Raid) -> Battle {
    let mut b = Battle::on(&raid.plan, raid.army.clone(), raid.looted).with_spells(raid.spells.clone(), raid.spell_levels.clone());
    b.troop_levels = raid.troop_levels.clone();
    b.untimed = raid.untimed;
    b.camp = raid.camp;
    b
}

/// The longest a raid can run: scouting, then the clock (an untimed level
/// ends at 100% or when the troops are gone; the cap keeps a hostile log
/// from looping for ever).
pub const MAX_STEPS: u32 = SCOUT_TICKS + BATTLE_TICKS + 1;

/// Replays `raid` to its end, returning the final battle and the verdict.
pub fn replay(raid: &Raid) -> (Battle, Outcome) {
    let mut b = start(raid);
    let mut refused = 0;
    let mut steps = 0u32;
    let mut next = 0usize;
    loop {
        while let Some(d) = raid.drops.get(next).filter(|d| d.at <= steps) {
            next += 1;
            let ok = match d.act {
                Act::Troop(t, x, z) => b.deploy(t, x, z).is_ok(),
                Act::Spell(s, x, z) => b.cast(s, x, z).is_ok(),
                Act::Surrender => {
                    b.surrender();
                    true
                }
            };
            refused += u32::from(!ok);
        }
        if b.over || steps >= MAX_STEPS {
            break;
        }
        b.step();
        steps += 1;
    }
    let out = outcome(&b, steps, refused);
    (b, out)
}

pub fn outcome(b: &Battle, steps: u32, refused: u32) -> Outcome {
    let destroyed_ids = b
        .targets
        .iter()
        .enumerate()
        .filter(|(_, t)| t.kind.scores() && !t.alive())
        .map(|(i, _)| i as u32)
        .collect();
    Outcome {
        destroyed: b.destroyed() as u32,
        buildings: b.buildings() as u32,
        percent: b.percent(),
        stars: b.stars(),
        gold: b.gold,
        grain: b.elixir,
        steps,
        destroyed_ids,
        refused,
    }
}
