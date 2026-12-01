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

pub const SKY: &str = "#a9c4de";
// Soft mint-sage grass, muted brown cliffs, a calm blue river with thin
// banks (art-review-r1: target grass ~#8fcb9b, cliffs ~#8d6a4f, river ~#4f9fe0).
const GRASS: &str = "#86c896";
const GRASS_BUILD: &str = "#8ecf9d";
const GRASS_EDGE: &str = "#7dbb8a";
const DIRT_TOP: &str = "#8d6a4f";
const DIRT_LOW: &str = "#765842";
const BANK: &str = "#c9dfb4";
const WATER: &str = "#4f9fe0";
const STONE: &str = "#efe6d2";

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
        ambient: 0.75,
        sun_disc: 0.0,
        exposure: 0.86,
        tone_mapping: ToneMapping::None,
        fog: Some(Fog {
            color: Some(Color::hex("#c4d6e6")),
            density: 0.0,
            height_falloff: 0.0,
            linear: Some([62.0, 150.0]),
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
    // Key: warm, from the screen's upper left (world -x), so shadows fall
    // toward the lower right as in the target.
    w.spawn_named(
        "sun",
        (
            Transform::at(-30.0, 34.0, -6.0).looking_at(Vec3::ZERO, Vec3::Y),
            DirectionalLight { color: [1.0, 0.94, 0.85], illuminance: 9000.0, shadows: true },
        ),
    );
    // A cool fill from the other side keeps shadowed faces soft, not black.
    w.spawn((
        Transform::at(24.0, 14.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
        DirectionalLight { color: [0.7, 0.8, 1.0], illuminance: 2400.0, shadows: false },
    ));
}

/// The island block, its build plot, the river and the dressed border.
pub fn island(w: &mut World) {
    let side = ISLAND * 2.0;
    // Grass cap, then two dirt layers that step in underneath.
    w.spawn((Transform::at(0.0, -0.27, 0.0), Mesh::cuboid(Vec3::new(side, 0.5, side)), Material::hex(GRASS).rough(0.9)));
    // A slightly darker lip round the top edge reads as the cap's thickness.
    w.spawn((Transform::at(0.0, -0.56, 0.0), Mesh::cuboid(Vec3::new(side + 0.06, 0.12, side + 0.06)), Material::hex(GRASS_EDGE).rough(0.9)));
    w.spawn((Transform::at(0.0, -2.0, 0.0), Mesh::cuboid(Vec3::new(side - 0.1, 3.0, side - 0.1)), Material::hex(DIRT_TOP).rough(1.0)));
    w.spawn((Transform::at(0.0, -5.2, 0.0), Mesh::cuboid(Vec3::new(side - 1.6, 3.6, side - 1.6)), Material::hex(DIRT_LOW).rough(1.0)));
    w.spawn((Transform::at(0.0, -7.6, 0.0), Mesh::cuboid(Vec3::new(side - 5.0, 1.6, side - 5.0)), Material::hex(DIRT_LOW).rough(1.0)));
    // The buildable plot, ringed by a low cream stone wall with corner posts
    // (the target's walls, at the plot's edge; real wall pieces are step 10).
    let r = GRID as f32 / 2.0 + 0.45;
    let stone = Material::hex(STONE).rough(0.95);
    for (x, z, sx, sz) in [(0.0, -r, 2.0 * r + 0.7, 0.7), (0.0, r, 2.0 * r + 0.7, 0.7), (-r, 0.0, 0.7, 2.0 * r + 0.7), (r, 0.0, 0.7, 2.0 * r + 0.7)] {
        w.spawn((Transform::at(x, 0.32, z), Mesh::cuboid(Vec3::new(sx, 0.64, sz)), stone.clone()));
    }
    for (x, z) in [(-r, -r), (r, -r), (-r, r), (r, r)] {
        w.spawn((Transform::at(x, 0.5, z), Mesh::cuboid(Vec3::new(1.2, 1.0, 1.2)), stone.clone()));
    }
    // River: overlapping flat discs along a curve, sandy banks beneath.
    let mut z = -ISLAND;
    while z <= ISLAND {
        let x = river_x(z);
        w.spawn((Transform::at(x, 0.004, z), Mesh::cylinder(1.62, 0.01), Material::hex(BANK).rough(1.0)));
        w.spawn((Transform::at(x, 0.016, z), Mesh::cylinder(1.4, 0.01), Material::hex(WATER).rough(0.3).emissive(0.01, 0.03, 0.06)));
        z += 0.45;
    }
    // Where it meets the island's front edge, it pours over the dirt side.
    let fx = river_x(ISLAND);
    w.spawn((Transform::at(fx, -1.6, ISLAND + 0.06), Mesh::cuboid(Vec3::new(2.3, 3.2, 0.14)), Material::hex(WATER).emissive(0.02, 0.05, 0.09)));
    let bx = river_x(-ISLAND);
    w.spawn((Transform::at(bx, -1.6, -ISLAND - 0.06), Mesh::cuboid(Vec3::new(2.3, 3.2, 0.14)), Material::hex(WATER).emissive(0.02, 0.05, 0.09)));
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
    while placed.len() < 50 && tries < 4000 {
        tries += 1;
        let x = dice.range(-outer, outer);
        let z = dice.range(-outer, outer);
        if x.abs() < inner && z.abs() < inner {
            continue;
        }
        if (x - river_x(z)).abs() < 2.4 {
            continue;
        }
        if placed.iter().any(|&(px, pz)| math::hypot(px - x, pz - z) < 2.3) {
            continue;
        }
        placed.push((x, z));
        let roll = dice.next();
        let yaw = dice.range(0.0, std::f32::consts::TAU);
        if roll < 0.3 {
            let name = rocks[(dice.next() * 3.0) as usize % 3];
            let k = dice.range(3.0, 4.4);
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
    const LEAVES: [&str; 3] = ["#9ccf88", "#a8d795", "#90c682"];
    w.spawn((Transform::at(x, 0.45 * k, z), Mesh::cylinder(0.17 * k, 0.9 * k), Material::hex("#8a6a4f").rough(1.0)));
    let leaf = Material::hex(LEAVES[shade % 3]).rough(0.85);
    // A slightly tall, soft crown like the target's toy trees.
    w.spawn((Transform::at(x, 1.55 * k, z).with_scale(Vec3::new(1.0, 1.2, 1.0)), Mesh::sphere(0.95 * k), leaf.clone()));
    for _ in 1..puffs {
        let a = dice.range(0.0, std::f32::consts::TAU);
        let (sa, ca) = math::sin_cos(a);
        w.spawn((Transform::at(x + 0.55 * k * ca, 1.15 * k, z + 0.55 * k * sa), Mesh::sphere(0.68 * k), leaf.clone()));
    }
}

/// Faint soft clouds in the sky round the island (below and behind it, so
/// the island always covers them): flattened translucent puffs.
fn clouds(w: &mut World) {
    // (x, y, z, size): screen top-left is world -x, top-right -z,
    // bottom-left +z, bottom-right +x.
    let spots: [(f32, f32, f32, f32); 6] = [
        (-46.0, -10.0, 8.0, 5.0),
        (-30.0, -16.0, -40.0, 4.0),
        (6.0, -12.0, -50.0, 4.5),
        (8.0, -22.0, 44.0, 5.5),
        (44.0, -20.0, 6.0, 5.0),
        (34.0, -26.0, 34.0, 4.0),
    ];
    let puff = Material::glow([0.95, 0.97, 1.0]).alpha(0.32);
    for (i, (x, y, z, k)) in spots.into_iter().enumerate() {
        for (j, (dx, dz, r)) in [(0.0f32, 0.0f32, 1.0f32), (1.1, 0.3, 0.75), (-1.0, -0.2, 0.7), (0.4, -0.7, 0.6)].into_iter().enumerate() {
            if (i + j) % 5 == 4 {
                continue;
            }
            let mut t = Transform::at(x + dx * k, y + 0.1 * k * j as f32, z + dz * k);
            t.scale = Vec3::new(1.6, 0.55, 1.2);
            w.spawn((t, Mesh::sphere(r * k), puff.clone()));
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
