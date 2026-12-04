//! The KayKit trial (KAYKIT-PLAN.md): the owner's chosen art pack (Kay
//! Lousberg, CC0; assets/kaykit/LICENSE.md) drawn in the real game behind a
//! dev flag. The page's `?art=kaykit` keeps `artKaykit` (app.json's head
//! script), and the page then sends `art kaykit`; a release build ignores it,
//! so players never see it. Off, nothing here draws and the game is exactly
//! main's. Drawing only: nothing a battle or a save reads.
//!
//! Converted in the trial: Keep (levels 1 to 3, castle above), Farm, Mint,
//! Treasury, Barracks, Watchtower, walls, trees and rocks; three villagers
//! wander round the Keep, and the Spearman is the KayKit Knight in a raid.
//! Every other kind keeps its painted card or 3D model.

use crate::economy::{Kind, Town, Troop, GRID};
use exact_game::*;

/// Whether the KayKit look is on (dev builds only), and whether the scenery
/// (trees, rocks) was last swapped to it.
#[derive(Default, Resource)]
pub struct Art {
    pub kaykit: bool,
    pub scenery: bool,
    /// The villagers drawn (`draw_folk`): entity, and whether drawn walking.
    pub folk: Vec<(Entity, bool)>,
}

/// Whether the KayKit look is on.
pub fn on(w: &World) -> bool {
    w.try_resource::<Art>().is_some_and(|a| a.kaykit)
}

/// The KayKit building and scenery models (art/kk_*.glb, tools/kaykit_build.sh).
/// Streamed in dev builds only (`Village::STREAMED`): a release never fetches them.
pub const MODELS: &[&str] = &[
    "kk_keep_1.model",
    "kk_keep_2.model",
    "kk_keep_3.model",
    "kk_keep_4.model",
    "kk_farm_1.model",
    "kk_farm_2.model",
    "kk_mint.model",
    "kk_treasury.model",
    "kk_barracks.model",
    "kk_watchtower.model",
    "kk_wall_post.model",
    "kk_keep_1_red.model",
    "kk_keep_2_red.model",
    "kk_keep_3_red.model",
    "kk_keep_4_red.model",
    "kk_farm_1_red.model",
    "kk_farm_2_red.model",
    "kk_mint_red.model",
    "kk_treasury_red.model",
    "kk_barracks_red.model",
    "kk_watchtower_red.model",
    "kk_wall_post_red.model",
    "kk_wall_straight.model",
    "kk_tree_1.model",
    "kk_tree_2.model",
    "kk_tree_3.model",
    "kk_rock_1.model",
    "kk_rock_2.model",
    "kk_rock_3.model",
];

/// The KayKit characters (Adventurers 2.0 with the Character Animations
/// clips, renamed to the game's: `crate::KNIGHT_CLIPS`). A tick animates
/// them, so dev builds declare them in `Village::ASSETS`.
pub const ANIMATED: &[&str] = &["kk_knight.model", "kk_barbarian.model", "kk_mage.model"];

/// One placed model: name, x and z offset from the footprint's centre, scale.
pub type Piece = (&'static str, f32, f32, f32);

/// A kind's KayKit look at `level` (a raid camp's in red), if converted.
/// Each model fills its footprint like a Clash building: scaled so its
/// widest side is 92% of the footprint, and centred on it (scales and
/// offsets measured from the built glbs, KAYKIT-PLAN.md "Footprint").
pub fn building(kind: Kind, level: u8, enemy: bool) -> Option<Piece> {
    let (blue, red, k, dx, dz) = match kind {
        Kind::TownHall => match level {
            0..=1 => ("kk_keep_1.model", "kk_keep_1_red.model", 2.437, -0.085, 0.195),
            2 => ("kk_keep_2.model", "kk_keep_2_red.model", 1.978, -0.247, -0.237),
            3..=5 => ("kk_keep_3.model", "kk_keep_3_red.model", 2.344, -0.012, -0.152),
            _ => ("kk_keep_4.model", "kk_keep_4_red.model", 1.628, 0.0, 0.0),
        },
        Kind::ElixirCollector => match level {
            0..=4 => ("kk_farm_1.model", "kk_farm_1_red.model", 1.314, 0.0, 0.0),
            _ => ("kk_farm_2.model", "kk_farm_2_red.model", 1.314, 0.0, 0.0),
        },
        Kind::GoldMine => ("kk_mint.model", "kk_mint_red.model", 1.438, 0.022, 0.086),
        Kind::GoldStorage => ("kk_treasury.model", "kk_treasury_red.model", 1.533, 0.0, 0.084),
        Kind::Barracks => ("kk_barracks.model", "kk_barracks_red.model", 1.605, -0.016, 0.152),
        Kind::ArcherTower => ("kk_watchtower.model", "kk_watchtower_red.model", WATCHTOWER_K, 0.0, -0.045),
        _ => return None,
    };
    Some((if enemy { red } else { blue }, dx, dz, k))
}

/// The Watchtower's scale; its open top (1.5 pack units up) is the archer's deck.
pub const WATCHTOWER_K: f32 = 1.8;
pub const WATCHTOWER_DECK: f32 = 1.5 * WATCHTOWER_K;

/// The wall pieces (`spawn_wall`): a little round turret where a run ends
/// or turns, and a crenellated run between two walls.
pub fn wall_post(enemy: bool) -> &'static str {
    if enemy {
        "kk_wall_post_red.model"
    } else {
        "kk_wall_post.model"
    }
}
pub const WALL_RUN: &str = "kk_wall_straight.model";

/// The scenery the look swaps (set model, KayKit model), each about the
/// same size at scale 1, so a tree keeps its place, turn and scale.
pub const SCENERY: &[(&str, &str)] = &[
    ("tree_1.model", "kk_tree_1.model"),
    ("tree_2.model", "kk_tree_2.model"),
    ("tree_3.model", "kk_tree_3.model"),
    ("rock_1.model", "kk_rock_1.model"),
    ("rock_2.model", "kk_rock_2.model"),
    ("rock_3.model", "kk_rock_3.model"),
];

/// Each tick: the trees and rocks named for the look that is on (a swap of
/// mesh names, only when the look changes).
pub fn swap_scenery(w: &mut World) {
    let want = on(w);
    if w.try_resource::<Art>().is_none_or(|a| a.scenery == want) {
        return;
    }
    w.resource_mut::<Art>().scenery = want;
    let es: Vec<Entity> = w.entities().collect();
    for e in es {
        let name = match w.get::<Mesh>(e).as_deref() {
            Some(Mesh::Asset(n)) => n.clone(),
            _ => continue,
        };
        let to = SCENERY.iter().find_map(|&(set, kk)| match want {
            true if name == set => Some(kk),
            false if name == kk => Some(set),
            _ => None,
        });
        if let Some(to) = to {
            w.insert(e, Mesh::asset(to));
        }
    }
}

/// The villagers: model, a seed for where they wander, and their scale.
pub const FOLK: [(&str, u64, f32); 3] = [("kk_knight.model", 11, 0.9), ("kk_barbarian.model", 23, 0.9), ("kk_mage.model", 37, 0.85)];
/// How far from the Keep the villagers roam, in tiles.
pub const FOLK_REACH: i32 = 4;

/// Each tick (drawing only): the villagers round the Keep, idling or
/// walking on free tiles (`roost::wander`, stateless from the village and
/// its clock). None in a raid or with the look off.
pub fn draw_folk(w: &mut World, now: u64, raiding: bool) {
    let show = on(w) && !raiding;
    let poses: Vec<Option<crate::roost::Pose>> = if show {
        let town = w.resource::<Town>();
        let tiles = crate::roost::area_near(&town, Kind::TownHall, FOLK_REACH);
        FOLK.iter().enumerate().map(|(i, f)| crate::roost::wander(&tiles, f.1, now + i as u64 * 2100)).collect()
    } else {
        Vec::new()
    };
    let mut had = std::mem::take(&mut w.resource_mut::<Art>().folk);
    if poses.iter().all(Option::is_none) {
        for (e, _) in had {
            w.despawn(e);
        }
        return;
    }
    let half = GRID as f32 / 2.0;
    let mut out = Vec::new();
    for (i, pose) in poses.into_iter().enumerate() {
        let (model, _, scale) = FOLK[i];
        let prev = had.get(i).copied();
        let Some(p) = pose else {
            if let Some((e, _)) = prev {
                w.despawn(e);
            }
            continue;
        };
        let mut t = Transform::at(p.x - half, 0.0, p.z - half).with_scale(scale);
        t.rotation = Quat::from_rotation_y(p.yaw);
        let clip = if p.walking { Animation::play("Walking_A").speed(1.1) } else { Animation::play("Idle") };
        let e = match prev {
            Some((e, was)) if w.get::<Transform>(e).is_some() => {
                if let Some(mut tr) = w.get_mut::<Transform>(e) {
                    *tr = t;
                }
                if was != p.walking {
                    w.insert(e, clip);
                }
                e
            }
            _ => w.spawn((t, Mesh::asset(model), clip)),
        };
        out.push((e, p.walking));
    }
    had.clear();
    w.resource_mut::<Art>().folk = out;
}

/// A raid troop's model under the look: the Spearman is the KayKit Knight
/// (same clip names, so `fight::clip` plays it unchanged).
pub fn troop_model(w: &World, troop: Troop, model: &'static str) -> &'static str {
    if troop == Troop::Fighter && on(w) {
        "kk_knight.model"
    } else {
        model
    }
}
