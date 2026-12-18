//! Stonehaven's pure integer rules, compiled without the Exact engine.
//!
//! The 13 shared rule modules below are compiled straight from
//! `village/logic/src` by `#[path]` (one copy of the rules; their
//! `use exact_game::*` resolves to the `exact_game` stand-in crate).
//! `tests/sim_guard.rs` fails if a copy reappears here or a path changes.
//! `fight`, `look`, `pvp`, `api`, `door`, `host` and this file are 2D-only.
//! Placement and economy *rules* live in `economy` and `layout`. `village/logic/src/lib.rs::command` and `edit.rs` only route
//! HUD strings onto those rules and then update engine resources (toasts,
//! selection, camera). Those adapters are not linked; the 2D shell calls
//! `Town::can_place`, `Town::place`, and `Town::move_to` directly.
//!
//! Functions copied out of the engine `lib.rs` because the pure tests call
//! them and they do not touch `World`: save reading, duration text, grain
//! prices, and the no-drop mask geometry.

#![allow(dead_code)]

pub mod host;

#[path = "../../../../village/logic/src/basegen.rs"]
pub mod basegen;
#[path = "../../../../village/logic/src/battle.rs"]
pub mod battle;
#[path = "../../../../village/logic/src/bots.rs"]
pub mod bots;
#[path = "../../../../village/logic/src/camps.rs"]
pub mod camps;
#[path = "../../../../village/logic/src/economy.rs"]
pub mod economy;
pub mod fight;
#[path = "../../../../village/logic/src/heroes.rs"]
pub mod heroes;
#[path = "../../../../village/logic/src/layout.rs"]
pub mod layout;
pub mod look;
#[path = "../../../../village/logic/src/paint.rs"]
pub mod paint;
#[path = "../../../../village/logic/src/paint_cards.rs"]
mod paint_cards;
#[path = "../../../../village/logic/src/paint_masks.rs"]
mod paint_masks;
pub mod pvp;
#[path = "../../../../village/logic/src/referee.rs"]
pub mod referee;
#[path = "../../../../village/logic/src/roost.rs"]
pub mod roost;
#[path = "../../../../village/logic/src/screens.rs"]
pub mod screens;

pub mod api;
pub mod door;

use economy::{Spell, Town, Troop, GRID};

/// A duration for people: "45s", "2m 30s" (under 10 minutes), "12m",
/// "1h 20m", "2d 3h".
pub fn duration(secs: u64) -> String {
    let (d, h, m, s) = (secs / 86_400, secs / 3600 % 24, secs / 60 % 60, secs % 60);
    let pair = |a: u64, ua: &str, b: u64, ub: &str| if b == 0 { format!("{a}{ua}") } else { format!("{a}{ua} {b}{ub}") };
    match secs {
        0..60 => format!("{s}s"),
        60..600 => pair(m, "m", s, "s"),
        600..3600 => format!("{m}m"),
        3600..86_400 => pair(h, "h", m, "m"),
        _ => pair(d, "d", h, "h"),
    }
}

/// A grain job the popup can cover: `train:<troop>`, `research:<troop or spell>`
/// or `brew:<spell>`. Its grain price now, or None for anything else.
pub fn grain_job_cost(town: &Town, key: &str) -> Option<u32> {
    let (verb, k) = key.split_once(':')?;
    match verb {
        "train" => Some(town.train_cost(Troop::from_key(k)?)),
        "research" => match (Troop::from_key(k), Spell::from_key(k)) {
            (Some(t), _) => Some(t.research(town.troop_level(t) + 1)?.0),
            (None, Some(sp)) => Some(sp.research(town.spell_level(sp) + 1)?.0),
            _ => None,
        },
        "brew" => {
            let sp = Spell::from_key(k)?;
            Some(sp.cost(town.spell_level(sp)))
        }
        _ => None,
    }
}

/// A kept save `v1|<village ms>|<town>@<wall ms>` (or v2) read back.
pub fn read_kept(kept: &str) -> Option<(u64, f64, Town)> {
    let (body, wall_then) = kept.rsplit_once('@')?;
    let mut f = body.splitn(3, '|');
    let (Some("v1" | "v2"), Some(then), Some(town)) = (f.next(), f.next(), f.next()) else {
        return None;
    };
    Some((then.parse::<u64>().ok()?, wall_then.parse::<f64>().ok()?, Town::decode(town)?))
}

/// The wash's height: over the grass and the 3D buildings' bases (0.012),
/// under the painted pads (`paint::PAD_Y`) and the outline (0.03).
pub const WASH_Y: f32 = 0.014;

/// A raid's no-drop tiles, each once, by row then column.
pub fn no_drop_tiles(targets: &[battle::Target]) -> Vec<(i32, i32)> {
    let on = battle::no_drop_grid(targets);
    field_tiles().filter(|&(x, z)| on[battle::field_index(x, z)]).collect()
}

/// Every battlefield tile (the plot and the drop strip round it), by row then column.
pub fn field_tiles() -> impl Iterator<Item = (i32, i32)> {
    let span = -battle::STRIP..GRID + battle::STRIP;
    span.clone().flat_map(move |z| span.clone().map(move |x| (x, z)))
}

/// The no-drop area's outline, merged into straight runs
/// (`along_x`, line, first, length).
pub fn mask_outline(strips: &[(i32, i32, i32)]) -> Vec<(bool, i32, i32, i32)> {
    let (lo, hi) = (-battle::STRIP, GRID + battle::STRIP);
    let mut on = vec![false; (battle::FIELD * battle::FIELD) as usize];
    for &(x, z, n) in strips {
        for t in x..x + n {
            on[battle::field_index(t, z)] = true;
        }
    }
    let at = |x: i32, z: i32| battle::on_field(x, z) && on[battle::field_index(x, z)];
    let mut out: Vec<(bool, i32, i32, i32)> = Vec::new();
    for along_x in [true, false] {
        for line in lo..=hi {
            let mut run: Option<(i32, i32)> = None;
            for k in lo..=hi {
                let edge = k < hi && if along_x { at(k, line) != at(k, line - 1) } else { at(line, k) != at(line - 1, k) };
                match (edge, run) {
                    (true, None) => run = Some((k, 1)),
                    (true, Some((s, n))) => run = Some((s, n + 1)),
                    (false, Some((s, n))) => {
                        out.push((along_x, line, s, n));
                        run = None;
                    }
                    (false, None) => {}
                }
            }
        }
    }
    out
}

/// The mask's strips: each run of side-by-side tiles in a row as (first x, z, length).
pub fn mask_strips(tiles: &[(i32, i32)]) -> Vec<(i32, i32, i32)> {
    let mut out: Vec<(i32, i32, i32)> = Vec::new();
    for &(x, z) in tiles {
        match out.last_mut() {
            Some(last) if last.1 == z && last.0 + last.2 == x => last.2 += 1,
            _ => out.push((x, z, 1)),
        }
    }
    out
}

/// The no-drop mask's faint red wash: no-drop tiles minus every building's
/// and wall's footprint (never a trap's), as `mask_strips`.
pub fn wash_strips(targets: &[battle::Target]) -> Vec<(i32, i32, i32)> {
    let mut under = vec![false; (battle::FIELD * battle::FIELD) as usize];
    for t in targets {
        if t.kind.is_trap() {
            continue;
        }
        let s = t.kind.size();
        for z in t.z.max(-battle::STRIP)..(t.z + s).min(GRID + battle::STRIP) {
            for x in t.x.max(-battle::STRIP)..(t.x + s).min(GRID + battle::STRIP) {
                under[battle::field_index(x, z)] = true;
            }
        }
    }
    let tiles: Vec<(i32, i32)> = no_drop_tiles(targets).into_iter().filter(|&(x, z)| !under[battle::field_index(x, z)]).collect();
    mask_strips(&tiles)
}

/// Eight facing buckets, clockwise from screen-down. Screen right is `dx - dz`,
/// screen down is `dx + dz` (the isometric axes). 0 faces the camera.
pub fn dir8(dx: i64, dz: i64) -> u8 {
    if dx == 0 && dz == 0 {
        return 0;
    }
    let right = (dx - dz) as f32;
    let down = (dx + dz) as f32;
    let deg = down.atan2(right).to_degrees();
    let a = (deg - 90.0).rem_euclid(360.0);
    ((a + 22.5) / 45.0) as u8 % 8
}
