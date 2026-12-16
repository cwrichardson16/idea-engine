//! Drawing-only troop looks the pure tests read. The raid *rules* stay in
//! `battle`. The engine half of `village/logic/src/fight.rs` (entities, clips,
//! `fight::command`) is the world adapter and is not linked here.
//!
//! These constants and functions are copied from that file so `footman_run`,
//! `battle6`, and `campaign` can call them unchanged.

use crate::battle::{Battle, TPS};
use crate::economy::{Troop, GRID};

pub const FOOTMAN_MODEL: &str = "t1a.model";
pub const BOWMAN_MODEL: &str = "bowman.model";
pub const LANCER_MODEL: &str = "lancer.model";
pub const CUTPURSE_MODEL: &str = "cutpurse.model";
pub const SAPPER_MODEL: &str = "sapper.model";
pub const BALLOONIST_MODEL: &str = CUTPURSE_MODEL;
pub const WIZARD_MODEL: &str = "wizard.model";

/// A troop's model, drawn scale and clip names (idle, walk, attack, die).
pub fn troop_look(t: Troop) -> (&'static str, f32, [&'static str; 4]) {
    match t {
        Troop::Fighter => (FOOTMAN_MODEL, 1.6, ["Idle", "Run", "Attack", "Death"]),
        Troop::Archer => (BOWMAN_MODEL, 0.85, ["Idle", "Walking_A", "2H_Ranged_Shoot", "Death_A"]),
        Troop::Brute => (LANCER_MODEL, 1.15, ["2H_Melee_Idle", "Walking_A", "2H_Melee_Attack_Stab", "Death_A"]),
        Troop::Looter => (CUTPURSE_MODEL, 0.7, ["Idle", "Running_A", "1H_Melee_Attack_Stab", "Death_A"]),
        Troop::Sapper => (SAPPER_MODEL, 0.65, ["Idle", "Running_A", "1H_Melee_Attack_Stab", "Death_A"]),
        Troop::Balloon => (BALLOONIST_MODEL, 0.6, ["Idle", "Idle", "1H_Melee_Attack_Stab", "Death_A"]),
        Troop::Wizard => (WIZARD_MODEL, 0.8, ["Idle", "Walking_A", "1H_Melee_Attack_Stab", "Death_A"]),
    }
}

/// How fast a troop's walk clip plays. The Footman's Run was timed for a 0.9
/// scale at 1.2; drawn bigger, it plays at `1.2 × 0.9 / scale`.
pub fn walk_rate(model: &str, scale: f32) -> f32 {
    if model == FOOTMAN_MODEL {
        1.2 * FOOTMAN_RUN_SCALE / scale
    } else {
        1.2
    }
}

pub const FOOTMAN_RUN_SCALE: f32 = 0.9;

pub const DEV_DROP: (i32, i32) = (22, 21);

pub fn dev_drop_tile(b: &Battle, t: Troop) -> Option<(i32, i32)> {
    let (cx, cz) = DEV_DROP;
    (0..GRID)
        .flat_map(|z| (0..GRID).map(move |x| (x, z)))
        .filter(|&(x, z)| b.can_deploy(t, x, z).is_ok())
        .min_by_key(|&(x, z)| ((x - cx).pow(2) + (z - cz).pow(2), z, x))
}

pub const BODY_LIE_TICKS: u32 = 2 * TPS;
pub const BODY_FADE_TICKS: u32 = TPS;

pub fn body_fade(n: u32, lie: u32, over: u32) -> f32 {
    let k = n.saturating_sub(lie) as f32 / over.max(1) as f32;
    (1.0 - k).clamp(0.0, 1.0)
}
