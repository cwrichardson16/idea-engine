//! The village's look (ROADMAP step 4.5, target art/target/chosen-look.png,
//! with the owner's change: no floating island). The plot sits on open
//! ground that runs off every edge of the screen: a grass apron round the
//! walls, then a ring of dense forest that darkens and fades into haze, with
//! a stream along one side. Fixed scenery only: nothing here is saved or
//! read by a tick.

use crate::economy::GRID;
use exact_game::*;

/// The grass apron's half width round the plot; the forest starts beyond it.
pub const ISLAND: f32 = 21.5;
/// How far the forest reaches (beyond it, forest-floor ground under haze).
pub const FOREST: f32 = 52.0;
/// The stream runs along the plot's +x side (the near-right on screen).
pub const RIVER_X: f32 = 17.9;

pub const SKY: &str = "#a9c4de";
// Soft mint-sage grass, muted brown cliffs, a calm blue river with thin
// banks (art-review-r1: target grass ~#8fcb9b, cliffs ~#8d6a4f, river ~#4f9fe0).
const GRASS: &str = "#8cc89a";
const GRASS_BUILD: &str = "#8fcb9c";
/// Ground under the forest: darker, so the distance reads as woodland.
const FOREST_FLOOR: &str = "#5f9668";
const BANK: &str = "#c9dfb4";
const WATER: &str = "#4f9fe0";

fn turned(t: Transform, yaw: f32) -> Transform {
    let mut t = t;
    t.rotation = Quat::from_rotation_y(yaw);
    t
}

/// A small fixed pseudo-random stream (the scenery is the same every run).
pub struct Dice(pub u64);
impl Dice {
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as f32) / (u32::MAX >> 1) as f32
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}

/// The river's centre line at depth `z`: a gentle S along the +x edge.
pub fn river_x(z: f32) -> f32 {
    RIVER_X + 0.7 * math::sin(z * 0.21) + 0.35 * math::sin(z * 0.47 + 1.0)
}

/// Sky, light and shadows, after the target: a soft blue sky that is
/// lighter low down (the sky dome below the horizon: horizon colour at the
/// screen's top, ground colour at its bottom), a warm key light from the
/// upper left, a cool fill, gentle contact shadows and haze toward the back.
pub fn environment(w: &mut World) {
    w.insert_resource(Environment {
        background: None,
        zenith: [0.95, 0.9, 0.82],
        horizon: [0.07, 0.3, 0.66],
        ground: [0.6, 0.79, 0.94],
        ambient: 0.62,
        sun_disc: 0.0,
        exposure: 0.92,
        tone_mapping: ToneMapping::None,
        fog: Some(Fog {
            color: Some(Color::hex("#b9d2c4")),
            density: 0.0,
            height_falloff: 0.0,
            linear: Some([55.0, 140.0]),
        }),
        bloom: None,
    });
    w.insert_resource(Shadows {
        softness: 3.0,
        strength: 0.5,
        distance: 120.0,
        cascades: 2,
        ..Shadows::default()
    });
    w.insert_resource(AmbientOcclusion { radius: 0.7, intensity: 0.8, quality: AoQuality::Low });
    // Key: warm, from the front left and above, so the camera-facing walls
    // are sunlit (a sun behind them left only the cool ambient: grey stone).
    w.spawn_named(
        "sun",
        (
            Transform::at(-12.0, 34.0, 27.0).looking_at(Vec3::ZERO, Vec3::Y),
            DirectionalLight { color: [1.0, 0.91, 0.78], illuminance: 10500.0, shadows: true },
        ),
    );
    // A cool fill from the other side keeps shadowed faces soft, not black.
    w.spawn((
        Transform::at(26.0, 16.0, -8.0).looking_at(Vec3::ZERO, Vec3::Y),
        DirectionalLight { color: [0.85, 0.88, 1.0], illuminance: 1800.0, shadows: false },
    ));
}

/// The island block, its build plot, the river and the dressed border.
pub fn island(w: &mut World) {
    // Open ground far past any view: forest floor, with the grass apron on it.
    w.spawn((Transform::at(0.0, -0.06, 0.0), Mesh::plane(1200.0, 1200.0), Material::hex(FOREST_FLOOR).rough(1.0)));
    w.spawn((Transform::at(0.0, -0.03, 0.0), Mesh::cylinder(ISLAND + 9.0, 0.02), Material::hex(GRASS).rough(0.9)));
    // The buildable plot, ringed by the set's stone wall: straight pieces
    // (1 tile along x; turned a quarter for the z sides), corners and posts.
    wall(w);
    // The stream: overlapping flat discs along a curve, grassy banks beneath,
    // running on into the forest both ways.
    let mut z = -FOREST;
    while z <= FOREST {
        let x = river_x(z);
        w.spawn((Transform::at(x, -0.01, z), Mesh::cylinder(1.62, 0.01), Material::hex(BANK).rough(1.0)));
        w.spawn((Transform::at(x, 0.002, z), Mesh::cylinder(1.4, 0.01), Material::hex(WATER).rough(0.3).emissive(0.01, 0.03, 0.06)));
        z += 0.45;
    }
    grass_patches(w);
    scenery(w);
}

/// Soft lighter and darker patches (±6%) in the grass round the plot, so the
/// island's top isn't one flat colour.
fn grass_patches(w: &mut World) {
    let mut dice = Dice(5);
    let edge = GRID as f32 / 2.0 + 1.2;
    let mut n = 0;
    let mut tries = 0;
    while n < 70 && tries < 3000 {
        tries += 1;
        let x = dice.range(-ISLAND - 8.0, ISLAND + 8.0);
        let z = dice.range(-ISLAND - 8.0, ISLAND + 8.0);
        let r = dice.range(1.2, 2.6);
        let off_cap = math::hypot(x, z) + r > ISLAND + 8.5;
        if off_cap || (x.abs() < edge + r && z.abs() < edge + r) || (x - river_x(z)).abs() < 2.0 + r {
            continue;
        }
        let k = dice.range(0.94, 1.06);
        let mut m = Material::hex(GRASS).rough(0.9);
        for c in &mut m.color[..3] {
            *c *= k;
        }
        w.spawn((Transform::at(x, -0.015, z), Mesh::cylinder(r, 0.004), m));
        n += 1;
    }
}

/// The plot's wall, one tile outside the grid on every side.
fn wall(w: &mut World) {
    use std::f32::consts::FRAC_PI_2;
    let r = GRID as f32 / 2.0 + 0.5;
    let half = GRID / 2;
    for i in -half..half {
        let t = i as f32 + 0.5;
        for (x, z, yaw) in [(t, -r, 0.0), (t, r, 0.0), (-r, t, FRAC_PI_2), (r, t, FRAC_PI_2)] {
            w.spawn((turned(Transform::at(x, 0.0, z), yaw).with_scale(Vec3::new(1.0, 1.7, 2.0)), Mesh::asset("wall_straight.model")));
        }
    }
    // Corner arms run +x and -z unturned (README): turn each to point inward.
    for (x, z, yaw) in [(-r, -r, -FRAC_PI_2), (r, -r, std::f32::consts::PI), (r, r, FRAC_PI_2), (-r, r, 0.0)] {
        w.spawn((turned(Transform::at(x, 0.0, z), yaw).with_scale(Vec3::new(2.0, 1.7, 2.0)), Mesh::asset("wall_corner.model")));
    }
    // Posts every six tiles break up the long runs.
    for k in 1..5 {
        let t = -(GRID as f32) / 2.0 + 6.0 * k as f32;
        for (x, z) in [(t, -r), (t, r), (-r, t), (r, t)] {
            w.spawn((Transform::at(x, 0.0, z).with_scale(Vec3::new(2.0, 1.6, 2.0)), Mesh::asset("wall_post.model")));
        }
    }
}

/// One of the set's trees, turned and sized at random.
pub fn tree(w: &mut World, x: f32, z: f32, dice: &mut Dice) -> Entity {
    const TREES: [&str; 3] = ["tree_1.model", "tree_2.model", "tree_3.model"];
    let name = TREES[(dice.next() * 3.0) as usize % 3];
    let yaw = dice.range(0.0, std::f32::consts::TAU);
    let k = dice.range(2.2, 3.0);
    w.spawn((turned(Transform::at(x, 0.0, z), yaw).with_scale(k), Mesh::asset(name)))
}

/// One of the set's rocks, turned and sized at random.
pub fn rock(w: &mut World, x: f32, z: f32, k: f32, dice: &mut Dice) -> Entity {
    const ROCKS: [&str; 3] = ["rock_1.model", "rock_2.model", "rock_3.model"];
    let name = ROCKS[(dice.next() * 3.0) as usize % 3];
    let yaw = dice.range(0.0, std::f32::consts::TAU);
    w.spawn((turned(Transform::at(x, 0.0, z), yaw).with_scale(k), Mesh::asset(name)))
}

/// A few trees and rocks on the grass apron, then the forest: trees on a
/// jittered grid that fills in away from the plot, never on the stream,
/// with rocks along its edge.
fn scenery(w: &mut World) {
    let mut dice = Dice(7);
    let inner = GRID as f32 / 2.0 + 1.6;
    let mut placed: Vec<(f32, f32)> = Vec::new();
    let mut tries = 0;
    while placed.len() < 26 && tries < 3000 {
        tries += 1;
        let x = dice.range(-ISLAND, ISLAND);
        let z = dice.range(-ISLAND, ISLAND);
        if (x.abs() < inner && z.abs() < inner) || (x - river_x(z)).abs() < 2.4 {
            continue;
        }
        if placed.iter().any(|&(px, pz)| math::hypot(px - x, pz - z) < 2.4) {
            continue;
        }
        placed.push((x, z));
        if dice.next() < 0.45 {
            let k = dice.range(1.8, 3.0);
            rock(w, x, z, k, &mut dice);
        } else {
            tree(w, x, z, &mut dice);
        }
    }
    let step = 2.0;
    let n = (FOREST / step) as i32;
    for i in -n..=n {
        for j in -n..=n {
            let x = i as f32 * step + dice.range(-0.8, 0.8);
            let z = j as f32 * step + dice.range(-0.8, 0.8);
            let d = x.abs().max(z.abs());
            if d < ISLAND || d > FOREST || (x - river_x(z)).abs() < 2.6 {
                continue;
            }
            // Thin at the forest's edge, dense a few tiles in.
            let fill = ((d - ISLAND) / 5.0).clamp(0.25, 0.95);
            if dice.next() > fill {
                if d < ISLAND + 4.0 && dice.next() < 0.3 {
                    let k = dice.range(1.6, 2.8);
                    rock(w, x, z, k, &mut dice);
                }
                continue;
            }
            tree(w, x, z, &mut dice);
        }
    }
}

/// The build plot's grass: plain, with tile lines only while placing.
pub fn grid_look(lines: bool) -> Material {
    if lines {
        Material::grid(Color::hex("#b2dcb9"), 1.0)
    } else {
        Material::hex(GRASS_BUILD).rough(0.9)
    }
}
