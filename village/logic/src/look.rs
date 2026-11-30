//! The village's look (ROADMAP step 4.5, target art/target/chosen-look.png):
//! a floating square diorama island with dirt sides over a soft sky, its
//! edges dressed with rounded trees, rocks and a river, under a warm sun with
//! soft shadows. Fixed scenery only: nothing here is saved or read by a tick.

use crate::economy::GRID;
use exact_game::*;

/// The island's half width: the 30-tile grid plus a dressed border.
pub const ISLAND: f32 = 20.5;
/// The river runs along the island's +x edge (the near-right side on screen).
pub const RIVER_X: f32 = 17.9;

pub const SKY: &str = "#86c1ec";
const GRASS: &str = "#6fbf4f";
const GRASS_BUILD: &str = "#86cc5e";
const DIRT_TOP: &str = "#a8683c";
const DIRT_LOW: &str = "#7d4a2c";
const BANK: &str = "#e2d29c";
const WATER: &str = "#2fa3ea";

fn turned(t: Transform, yaw: f32) -> Transform {
    let mut t = t;
    t.rotation = Quat::from_rotation_y(yaw);
    t
}

/// A small fixed pseudo-random stream (the scenery is the same every run).
struct Dice(u64);
impl Dice {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as f32) / (u32::MAX >> 1) as f32
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}

/// The river's centre line at depth `z`: a gentle S along the +x edge.
pub fn river_x(z: f32) -> f32 {
    RIVER_X + 0.7 * math::sin(z * 0.21) + 0.35 * math::sin(z * 0.47 + 1.0)
}

/// Sky, light and shadows: warm low sun, soft light shadows, bright ambient.
pub fn environment(w: &mut World) {
    let sky = Color::hex(SKY);
    w.insert_resource(Environment {
        background: Some(sky),
        zenith: [0.55, 0.72, 0.9],
        horizon: [0.85, 0.88, 0.85],
        ground: [0.35, 0.3, 0.22],
        ambient: 0.62,
        exposure: 1.0,
        fog: None,
        bloom: None,
        ..Environment::default()
    });
    w.insert_resource(Shadows {
        softness: 2.5,
        strength: 0.45,
        distance: 140.0,
        cascades: 2,
        ..Shadows::default()
    });
    w.spawn_named(
        "sun",
        (
            Transform::at(-14.0, 30.0, 22.0).looking_at(Vec3::ZERO, Vec3::Y),
            DirectionalLight { color: [1.0, 0.9, 0.76], illuminance: 11000.0, shadows: true },
        ),
    );
    // A cool fill from the other side keeps shadowed faces soft, not black.
    w.spawn((
        Transform::at(18.0, 20.0, -16.0).looking_at(Vec3::ZERO, Vec3::Y),
        DirectionalLight { color: [0.72, 0.8, 1.0], illuminance: 2600.0, shadows: false },
    ));
}

/// The island block, its build plot, the river and the dressed border.
pub fn island(w: &mut World) {
    let side = ISLAND * 2.0;
    // Grass cap, then two dirt layers that step in underneath.
    w.spawn((Transform::at(0.0, -0.27, 0.0), Mesh::cuboid(Vec3::new(side, 0.5, side)), Material::hex(GRASS).rough(0.9)));
    w.spawn((Transform::at(0.0, -2.0, 0.0), Mesh::cuboid(Vec3::new(side - 0.1, 3.0, side - 0.1)), Material::hex(DIRT_TOP).rough(1.0)));
    w.spawn((Transform::at(0.0, -5.2, 0.0), Mesh::cuboid(Vec3::new(side - 1.6, 3.6, side - 1.6)), Material::hex(DIRT_LOW).rough(1.0)));
    w.spawn((Transform::at(0.0, -7.6, 0.0), Mesh::cuboid(Vec3::new(side - 5.0, 1.6, side - 5.0)), Material::hex(DIRT_LOW).rough(1.0)));
    // The buildable plot, a shade lighter, with a pale path round it.
    w.spawn((Transform::at(0.0, -0.01, 0.0), Mesh::plane(GRID as f32 + 1.4, GRID as f32 + 1.4), Material::hex("#d9c79a").rough(1.0)));
    // River: overlapping flat discs along a curve, sandy banks beneath.
    let mut z = -ISLAND;
    while z <= ISLAND {
        let x = river_x(z);
        w.spawn((Transform::at(x, 0.004, z), Mesh::cylinder(2.05, 0.01), Material::hex(BANK).rough(1.0)));
        w.spawn((Transform::at(x, 0.016, z), Mesh::cylinder(1.35, 0.01), Material::hex(WATER).rough(0.15).emissive(0.02, 0.06, 0.1)));
        z += 0.45;
    }
    // Where it meets the island's front edge, it pours over the dirt side.
    let fx = river_x(ISLAND);
    w.spawn((Transform::at(fx, -1.6, ISLAND + 0.06), Mesh::cuboid(Vec3::new(2.3, 3.2, 0.14)), Material::hex(WATER).emissive(0.04, 0.1, 0.16)));
    let bx = river_x(-ISLAND);
    w.spawn((Transform::at(bx, -1.6, -ISLAND - 0.06), Mesh::cuboid(Vec3::new(2.3, 3.2, 0.14)), Material::hex(WATER).emissive(0.04, 0.1, 0.16)));
    for (i, z) in [-14.0f32, -6.5, 3.0, 11.5].into_iter().enumerate() {
        let x = river_x(z) + if i % 2 == 0 { 0.5 } else { -0.5 };
        w.spawn((turned(Transform::at(x, 0.02, z), i as f32).with_scale(1.4), Mesh::asset("waterlily_A.model")));
    }
    scenery(w);
    clouds(w);
}

/// Trees, bushes and rocks in the border round the plot (never on the river).
fn scenery(w: &mut World) {
    let mut dice = Dice(7);
    let inner = GRID as f32 / 2.0 + 1.3;
    let outer = ISLAND - 0.9;
    let rocks = ["rock_single_A.model", "rock_single_C.model", "rock_single_E.model"];
    // Walk the border in steps; each step drops a tree clump or a rock.
    let mut placed: Vec<(f32, f32)> = Vec::new();
    let mut tries = 0;
    while placed.len() < 70 && tries < 4000 {
        tries += 1;
        let x = dice.range(-outer, outer);
        let z = dice.range(-outer, outer);
        if x.abs() < inner && z.abs() < inner {
            continue;
        }
        if (x - river_x(z)).abs() < 2.4 {
            continue;
        }
        if placed.iter().any(|&(px, pz)| math::hypot(px - x, pz - z) < 1.9) {
            continue;
        }
        placed.push((x, z));
        let roll = dice.next();
        let yaw = dice.range(0.0, std::f32::consts::TAU);
        if roll < 0.24 {
            let name = rocks[(dice.next() * 3.0) as usize % 3];
            let k = dice.range(1.6, 2.6);
            w.spawn((turned(Transform::at(x, 0.0, z), yaw).with_scale(k), Mesh::asset(name)));
        } else {
            let k = dice.range(0.85, 1.25);
            let shade = (dice.next() * 3.0) as usize % 3;
            let puffs = 1 + (dice.next() * 2.4) as usize;
            round_tree(w, x, z, k, shade, puffs, &mut dice);
        }
    }
    // A few rocks and trees on the far bank, and props by the plot's corners.
    for (i, z) in [-17.0f32, -9.0, 0.5, 8.5, 16.0].into_iter().enumerate() {
        let x = (river_x(z) + 2.6).min(ISLAND - 0.6);
        if i % 2 == 0 {
            round_tree(w, x, z, 0.9, i % 3, 1, &mut dice);
        } else {
            w.spawn((turned(Transform::at(x, 0.0, z), i as f32 * 1.7).with_scale(1.5), Mesh::asset("rock_single_C.model")));
        }
    }
    for (x, z, name) in [(-15.9f32, 15.9f32, "crate_A_big.model"), (-15.4, 16.3, "sack.model"), (15.9, -15.8, "sack.model")] {
        w.spawn((turned(Transform::at(x, 0.0, z), 0.6).with_scale(1.5), Mesh::asset(name)));
    }
}

/// A soft round toy tree: a short trunk under one to three leafy balls.
fn round_tree(w: &mut World, x: f32, z: f32, k: f32, shade: usize, puffs: usize, dice: &mut Dice) {
    const LEAVES: [&str; 3] = ["#4fa83e", "#5fb84a", "#46993a"];
    w.spawn((Transform::at(x, 0.45 * k, z), Mesh::cylinder(0.17 * k, 0.9 * k), Material::hex("#8a5a34").rough(1.0)));
    let leaf = Material::hex(LEAVES[shade % 3]).rough(0.85);
    w.spawn((Transform::at(x, 1.45 * k, z), Mesh::sphere(0.95 * k), leaf.clone()));
    for _ in 1..puffs {
        let a = dice.range(0.0, std::f32::consts::TAU);
        let (sa, ca) = math::sin_cos(a);
        w.spawn((Transform::at(x + 0.55 * k * ca, 1.15 * k, z + 0.55 * k * sa), Mesh::sphere(0.68 * k), leaf.clone()));
    }
}

/// Soft clouds drifting below and around the island, for depth.
fn clouds(w: &mut World) {
    let spots: [(f32, f32, f32, f32, &str); 8] = [
        (-40.0, -4.0, 4.0, 5.0, "cloud_big.model"),
        (-30.0, -2.0, 34.0, 4.0, "cloud_small.model"),
        (14.0, -6.0, 46.0, 5.5, "cloud_big.model"),
        (44.0, -3.0, 6.0, 4.5, "cloud_small.model"),
        (36.0, -8.0, -34.0, 6.0, "cloud_big.model"),
        (-16.0, -6.0, -44.0, 5.0, "cloud_big.model"),
        (-48.0, 2.0, -30.0, 4.0, "cloud_small.model"),
        (48.0, -2.0, 40.0, 5.0, "cloud_big.model"),
    ];
    for (i, (x, y, z, k, name)) in spots.into_iter().enumerate() {
        w.spawn((turned(Transform::at(x, y, z), i as f32 * 0.8).with_scale(k), Mesh::asset(name)));
    }
}

/// The build plot's grass: plain, with tile lines only while placing.
pub fn grid_look(lines: bool) -> Material {
    if lines {
        Material::grid(Color::hex("#b4e597"), 1.0)
    } else {
        Material::hex(GRASS_BUILD).rough(0.9)
    }
}
