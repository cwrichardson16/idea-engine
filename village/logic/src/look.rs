//! The village's look (ROADMAP step 4.5, target art/target/chosen-look.png,
//! with the owner's change: no floating island). The plot sits on open
//! ground that runs off every edge of the screen: a grass apron round the
//! walls, then a ring of dense forest that darkens and fades into haze, with
//! a stream along one side. Fixed scenery only: nothing here is saved or
//! read by a tick.

use crate::economy::GRID;
use exact_game::*;

/// The scenery was laid out round the old 30-tile plot; the 44-tile map
/// (step 5.4) scales all of it by this, so the world looks as it did from a
/// camera that stands this much further back (and draws as many trees).
pub const S: f32 = GRID as f32 / 30.0;
/// The grass apron's half width round the plot; the forest starts beyond it.
pub const ISLAND: f32 = 21.5 * S;
/// How far the forest reaches (beyond it, forest-floor ground under haze).
pub const FOREST: f32 = 52.0 * S;
/// The stream runs along the plot's +x side (the near-right on screen), its
/// water clear of the raid's drop strip (`battle::STRIP` tiles past the plot;
/// owner 12-10): it was 17.9 S, which put water on the strip.
pub const RIVER_X: f32 = 19.7 * S;

pub const SKY: &str = "#8ec4ef";
/// Where the haze starts and where it hides everything, in metres from the
/// camera on a landscape screen; an upright phone's camera stands `fit`
/// times further back, and its haze with it (`fog_for`). Far enough that the
/// village sits in clear daylight; the old 68 m start washed the plot grey-teal.
pub const FOG: [f32; 2] = [120.0 * S, 220.0 * S];

/// The haze for a camera standing `fit` times further back.
pub fn fog_for(w: &mut World, fit: f32) {
    let fit = fit.max(1.0);
    if let Some(f) = w.resource_mut::<Environment>().fog.as_mut() {
        f.linear = Some([FOG[0] * fit, FOG[1] * fit]);
    }
}
// Sunlit lawn, not the old mint that went grey-teal under the cool fill.
const GRASS: &str = "#b6d47a";
/// The buildable square, its alternate tiles, and its soft edge.
const GRASS_BUILD: &str = "#c0dc88";
const PLOT_CHECK: &str = "#c6e292";
const PLOT_EDGE: &str = "#b7d67e";
/// Ground under the forest: darker, so the distance reads as woodland.
const FOREST_FLOOR: &str = "#7ea85a";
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
    RIVER_X + S * (0.7 * math::sin(z / S * 0.21) + 0.35 * math::sin(z / S * 0.47 + 1.0))
}

/// Sky, light and shadows, after the target: a soft blue sky that is
/// lighter low down (the sky dome below the horizon: horizon colour at the
/// screen's top, ground colour at its bottom), a warm key light from the
/// upper left, a cool fill, gentle contact shadows and haze toward the back.
pub fn environment(w: &mut World) {
    w.insert_resource(Environment {
        background: None,
        zenith: [0.45, 0.72, 0.96],
        horizon: [0.55, 0.74, 0.95],
        ground: [0.98, 0.86, 0.62],
        ambient: 0.48,
        sun_disc: 0.0,
        exposure: 1.06,
        tone_mapping: ToneMapping::None,
        fog: Some(Fog {
            color: Some(Color::hex("#f6e6c4")),
            density: 0.0,
            height_falloff: 0.0,
            linear: Some(FOG),
        }),
        bloom: None,
    });
    // One fixed sun box over everything a camera can see with shadows that
    // matter (the plot, the apron and the forest's edge) instead of
    // camera-fitted cascades: the box never moves, so the static scenery's
    // depth is drawn once and reused while panning (`cache_static`), and a
    // phone draws one shadow pass. Ambient occlusion and the sharper shadow
    // map come with a computer's GPU (`quality`).
    w.insert_resource(Shadows {
        softness: 4.0,
        strength: 0.35,
        fixed_box: Some(ShadowBox { center: Vec3::new(-4.0 * S, 0.0, -4.0 * S), half_width: 48.0 * S, half_depth: 70.0 * S }),
        cache_static: true,
        resolution: 2048,
        cascades: 1,
        ..Shadows::default()
    });
    // Key: warm, from the front left and above, so the camera-facing walls
    // are sunlit (a sun behind them left only the cool ambient: grey stone).
    w.spawn_named(
        "sun",
        (
            Transform::at(-12.0, 34.0, 27.0).looking_at(Vec3::ZERO, Vec3::Y),
            DirectionalLight { color: [1.0, 0.93, 0.78], illuminance: 16000.0, shadows: true },
        ),
    );
    // A warm fill, so a shadowed face stays sand-coloured instead of teal.
    w.spawn((
        Transform::at(26.0, 16.0, -8.0).looking_at(Vec3::ZERO, Vec3::Y),
        DirectionalLight { color: [1.0, 0.94, 0.84], illuminance: 700.0, shadows: false },
    ));
}

/// A computer's GPU (tier `high`) gets ambient occlusion and a sharper
/// shadow map; a phone's (`mid`, `low`) neither. Render state only: nothing
/// here reaches the simulation.
pub fn quality(w: &mut World, high: bool) {
    if high {
        w.insert_resource(AmbientOcclusion { radius: 0.7, intensity: 0.8, quality: AoQuality::Low });
    }
    w.resource_mut::<Shadows>().resolution = if high { 4096 } else { 2048 };
}

/// Whether anything at (x, z) up to `top` metres high can show on screen:
/// inside some camera's view (every pan corner, the nearest, middle and
/// furthest zoom, a wide desktop, a landscape phone and an upright one) and
/// nearer than the fog's end. Scenery nothing can see is left out.
pub fn seen(cams: &Cams, x: f32, z: f32, top: f32) -> bool {
    // A tree's crown reaches about 2 m out: a little slack round the screen.
    const SLACK: f32 = 1.12;
    cams.0.iter().any(|(vp, eye, fog_end)| {
        [0.0, top].iter().any(|&y| {
            let p = Vec3::new(x, y, z);
            if p.distance(*eye) > *fog_end {
                return false;
            }
            let c = *vp * p.extend(1.0);
            c.w > 0.0 && (c.x / c.w).abs() <= SLACK && (c.y / c.w).abs() <= SLACK
        })
    })
}

/// The cameras `seen` tries: view-projection and eye.
pub struct Cams(Vec<(Mat4, Vec3, f32)>);
impl Cams {
    pub fn new() -> Self {
        use crate::{camera_pose, lens, CamView, FRAME_ASPECT, PAN_LIMIT, ZOOM_MAX, ZOOM_MIN};
            let mut cams = Vec::new();
            for view in [Vec2::new(2400.0, 1000.0), Vec2::new(1600.0, 900.0), Vec2::new(390.0, 844.0)] {
                let fit = (FRAME_ASPECT / (view.x / view.y)).clamp(1.0, 2.6);
                let proj = lens().matrix(view);
                for zoom in [ZOOM_MIN, (ZOOM_MIN + ZOOM_MAX) / 2.0, ZOOM_MAX] {
                    for px in [-PAN_LIMIT, 0.0, PAN_LIMIT] {
                        for pz in [-PAN_LIMIT, 0.0, PAN_LIMIT] {
                            let v = CamView { pan_x: px, pan_z: pz, zoom, fit, grab: None, auto: false, ..CamView::default() };
                            let t = camera_pose(&v);
                            let pose = Mat4::from_rotation_translation(t.rotation, t.position);
                            cams.push((proj * pose.inverse(), t.position, FOG[1] * fit));
                        }
                    }
                }
            }
            Cams(cams)
    }
}

/// The island block, its build plot, the river and the dressed border.
pub fn island(w: &mut World) {
    // Open ground far past any view: forest floor, with the grass apron on it.
    w.spawn((Transform::at(0.0, -0.06, 0.0), Mesh::plane(1200.0, 1200.0), Material::hex(FOREST_FLOOR).rough(1.0)));
    w.spawn((Transform::at(0.0, -0.03, 0.0), Mesh::cylinder(ISLAND + 9.0 * S, 0.02), Material::hex(GRASS).rough(0.9)));
    // The buildable plot: no wall round it (players build their own walls),
    // just a lighter, faintly checkered square of grass with a soft edge.
    plot(w);
    // The stream: straight flat pieces along the curve, each running half a
    // metre past its ends so the bends close without joints, grassy banks
    // beneath, running on into the forest both ways (only as far as any
    // camera sees it).
    let cams = Cams::new();
    let bank = Material::hex(BANK).rough(1.0);
    let water = Material::hex(WATER).rough(0.3).emissive(0.01, 0.03, 0.06);
    const STEP: f32 = 2.5 * S;
    let mut z = -FOREST;
    while z <= FOREST {
        let (x0, x1) = (river_x(z), river_x(z + STEP));
        let (dx, dz) = (x1 - x0, STEP);
        if seen(&cams, x0, z, 0.0) || seen(&cams, x1, z + STEP, 0.0) {
            let (mx, mz) = (x0 + dx / 2.0, z + dz / 2.0);
            let len = math::hypot(dx, dz) + 1.0;
            let yaw = math::atan2(dx, dz);
            w.spawn((turned(Transform::at(mx, -0.005, mz), yaw).with_scale(Vec3::new(3.24 * S, 1.0, len + 0.2)), Mesh::plane(1.0, 1.0), bank));
            w.spawn((turned(Transform::at(mx, 0.007, mz), yaw).with_scale(Vec3::new(2.8 * S, 1.0, len)), Mesh::plane(1.0, 1.0), water));
        }
        z += STEP;
    }
    grass_patches(w);
    scenery(w, &cams);
}

/// Soft lighter and darker patches (±6%) in the grass round the plot, so the
/// island's top isn't one flat colour.
fn grass_patches(w: &mut World) {
    let mut dice = Dice(5);
    let edge = GRID as f32 / 2.0 + 1.0;
    let mut n = 0;
    let mut tries = 0;
    while n < 40 && tries < 3000 {
        tries += 1;
        let x = dice.range(-ISLAND - 8.0 * S, ISLAND + 8.0 * S);
        let z = dice.range(-ISLAND - 8.0 * S, ISLAND + 8.0 * S);
        let r = dice.range(3.0, 6.0) * S;
        let off_cap = math::hypot(x, z) + r > ISLAND + 8.5 * S;
        if off_cap || (x.abs() < edge + r && z.abs() < edge + r) || (x - river_x(z)).abs() < 2.0 * S + r {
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

/// The buildable square: a lighter grass, every other tile a shade lighter
/// still, on a slightly wider band halfway to the apron's colour for a soft
/// edge. Below the placing grid (which shows only while placing).
fn plot(w: &mut World) {
    let n = GRID as f32;
    w.spawn((Transform::at(0.0, -0.012, 0.0), Mesh::plane(n + 1.6, n + 1.6), Material::hex(PLOT_EDGE).rough(0.9)));
    w.spawn((Transform::at(0.0, -0.009, 0.0), Mesh::plane(n + 0.4, n + 0.4), Material::hex(GRASS_BUILD).rough(0.9)));
    let half = GRID / 2;
    for i in -half..half {
        for j in -half..half {
            if (i + j).rem_euclid(2) == 0 {
                w.spawn((Transform::at(i as f32 + 0.5, -0.006, j as f32 + 0.5), Mesh::plane(1.0, 1.0), Material::hex(PLOT_CHECK).rough(0.9)));
            }
        }
    }
}

/// One of the set's trees, turned and sized at random.
pub fn tree(w: &mut World, x: f32, z: f32, dice: &mut Dice) -> Entity {
    sized_tree(w, x, z, 1.0, dice)
}

/// A tree `big` times the usual size.
fn sized_tree(w: &mut World, x: f32, z: f32, big: f32, dice: &mut Dice) -> Entity {
    const TREES: [&str; 3] = ["tree_1.model", "tree_2.model", "tree_3.model"];
    let name = TREES[(dice.next() * 3.0) as usize % 3];
    let yaw = dice.range(0.0, std::f32::consts::TAU);
    let k = dice.range(2.2, 3.0) * big;
    w.spawn((turned(Transform::at(x, 0.0, z), yaw).with_scale(k), Mesh::asset(name)))
}

/// A forest tree, only where some camera can see it; the dice roll the same
/// either way, so the trees that stay are exactly the ones there were.
fn forest_tree(w: &mut World, cams: &Cams, x: f32, z: f32, big: f32, dice: &mut Dice) {
    if seen(cams, x, z, 7.0 * big) {
        sized_tree(w, x, z, big, dice);
    } else {
        dice.next();
        dice.next();
        dice.next();
    }
}

/// A forest rock, likewise.
fn forest_rock(w: &mut World, cams: &Cams, x: f32, z: f32, k: f32, dice: &mut Dice) {
    if seen(cams, x, z, 2.0 * S) {
        rock(w, x, z, k, dice);
    } else {
        dice.next();
        dice.next();
    }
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
fn scenery(w: &mut World, cams: &Cams) {
    let mut dice = Dice(7);
    // Clear of the raid's drop strip (troops land there), with a little room.
    let inner = GRID as f32 / 2.0 + crate::battle::STRIP as f32 + 0.6;
    let mut placed: Vec<(f32, f32)> = Vec::new();
    let mut tries = 0;
    while placed.len() < 26 && tries < 3000 {
        tries += 1;
        let x = dice.range(-ISLAND, ISLAND);
        let z = dice.range(-ISLAND, ISLAND);
        if (x.abs() < inner && z.abs() < inner) || (x - river_x(z)).abs() < 2.4 * S {
            continue;
        }
        if placed.iter().any(|&(px, pz)| math::hypot(px - x, pz - z) < 2.4 * S) {
            continue;
        }
        placed.push((x, z));
        if dice.next() < 0.45 {
            let k = dice.range(1.8, 3.0) * S;
            rock(w, x, z, k, &mut dice);
        } else {
            sized_tree(w, x, z, S, &mut dice);
        }
    }
    let step = 2.0 * S;
    let n = (FOREST / step) as i32;
    for i in -n..=n {
        for j in -n..=n {
            let x = i as f32 * step + dice.range(-0.8, 0.8) * S;
            let z = j as f32 * step + dice.range(-0.8, 0.8) * S;
            let d = x.abs().max(z.abs());
            if d < ISLAND || d > FOREST || (x - river_x(z)).abs() < 2.6 * S {
                continue;
            }
            // Thin at the forest's edge, dense several tiles in.
            let fill = ((d - ISLAND) / (9.0 * S)).clamp(0.15, 0.9);
            if dice.next() > fill {
                if d < ISLAND + 4.0 * S && dice.next() < 0.3 {
                    let k = dice.range(1.6, 2.8) * S;
                    forest_rock(w, cams, x, z, k, &mut dice);
                }
                continue;
            }
            if d < DEEP {
                forest_tree(w, cams, x, z, S, &mut dice);
            } else {
                // Rolled as before, so the near trees stay exactly as they were.
                dice.next();
                dice.next();
                dice.next();
            }
        }
    }
    // Deeper in, where the haze thickens, fewer and bigger trees fill the
    // same ground (about a third as many to draw).
    let mut dice = Dice(11);
    let step = 3.4 * S;
    let n = (FOREST / step) as i32 + 1;
    for i in -n..=n {
        for j in -n..=n {
            let x = i as f32 * step + dice.range(-1.2, 1.2) * S;
            let z = j as f32 * step + dice.range(-1.2, 1.2) * S;
            let d = x.abs().max(z.abs());
            if d < DEEP || d > FOREST || (x - river_x(z)).abs() < 3.4 * S {
                continue;
            }
            if dice.next() > 0.92 {
                continue;
            }
            forest_tree(w, cams, x, z, 1.6 * S, &mut dice);
        }
    }
}

/// Where the forest's big far trees take over from the near ones.
const DEEP: f32 = ISLAND + 10.0 * S;

/// The build plot's grass: plain, with tile lines only while placing.
pub fn grid_look() -> Material {
    Material::grid(Color::hex("#b2dcb9"), 1.0)
}

/// Roofs and gold, 15% less saturated than the Blender palette (the art
/// review's grade), by material name. The colours are the palette's
/// (tools/blender/stonehaven.py) with HSV saturation × 0.85.
pub const MUTED: &[(&str, &str)] = &[
    ("roof", "#f2a77e"),
    ("roof_dark", "#dc8965"),
    ("roof_blue", "#8dbcdc"),
    ("gold", "#f8d560"),
    ("gold_dark", "#e2b549"),
];

/// Each set model's roof and gold materials, as (glTF material index,
/// material name). `tests/paint.rs` checks these against art/custom/*.glb,
/// so a re-export that reorders materials fails a test, not the look.
pub const PAINTED: &[(&str, &[(u32, &str)])] = &[
    ("ballista_base", &[(3, "roof_dark")]),
    ("barracks", &[(5, "roof"), (6, "roof_dark"), (11, "gold")]),
    ("keep_1", &[(4, "roof_dark"), (8, "roof"), (10, "gold")]),
    ("keep_2", &[(4, "roof_dark"), (8, "roof"), (10, "gold")]),
    ("keep_3", &[(4, "roof_dark"), (8, "gold"), (11, "roof")]),
    ("lodge", &[(6, "roof_blue"), (12, "gold")]),
    ("mint", &[(5, "gold"), (6, "gold_dark")]),
    ("muster", &[(4, "gold")]),
    ("treasury", &[(5, "roof"), (6, "roof_dark"), (9, "gold"), (10, "gold_dark")]),
    ("watchtower", &[(5, "roof"), (6, "roof_dark")]),
];

/// The 3D defences that stand among the paintings (the Ballista's platform
/// and turning crossbow, and the Watchtower), every material by glTF index
/// and name: `tests/paint.rs` checks these against art/custom/*.glb.
pub const DEFENCES: &[(&str, &[(u32, &str)])] = &[
    ("ballista_base", &[(0, "mortar"), (1, "stone"), (2, "stone_dark"), (3, "roof_dark"), (4, "wood_dark"), (5, "wood"), (6, "iron")]),
    ("ballista_top", &[(0, "wood"), (1, "wood_dark"), (2, "iron"), (3, "plaster"), (4, "banner")]),
    ("watchtower", &[(0, "stone_dark"), (1, "mortar"), (2, "stone"), (3, "wood"), (4, "wood_dark"), (5, "roof"), (6, "roof_dark"), (7, "banner"), (8, "plaster")]),
];

/// The paintings' own palette (sampled from art/textures/paint_*.png): warm
/// grey stone, muted wood browns, slate-blue roofs and a brick-red banner, in
/// place of the Blender set's bright sand and orange, so a 3D defence sits
/// with the painted buildings round it.
pub const PAINTED_PALETTE: &[(&str, &str)] = &[
    ("stone", "#b9ae9b"),
    ("stone_dark", "#958a7a"),
    ("mortar", "#8e8273"),
    ("plaster", "#cdc0a8"),
    ("wood", "#8a6a4e"),
    ("wood_dark", "#5e4636"),
    ("roof", "#7884a0"),
    ("roof_dark", "#5a6580"),
    ("banner", "#b04a3e"),
    ("iron", "#4a4c52"),
];

/// The muted overrides for one model (`name` or `name.model`): a defence in
/// the paintings' palette; another set model's roof and gold muted; empty
/// for the rest.
pub fn muted(model: &str) -> Vec<MaterialOverride> {
    let model = model.strip_suffix(".model").unwrap_or(model);
    let (mats, palette) = match DEFENCES.iter().find(|(m, _)| *m == model) {
        Some((_, mats)) => (*mats, PAINTED_PALETTE),
        None => match PAINTED.iter().find(|(m, _)| *m == model) {
            Some((_, mats)) => (*mats, MUTED),
            None => return Vec::new(),
        },
    };
    mats.iter()
        .filter_map(|&(i, name)| {
            let (_, hex) = palette.iter().find(|(n, _)| *n == name)?;
            Some(MaterialOverride { material: i, color: Some(Color::hex(hex).0), ..Default::default() })
        })
        .collect()
}

/// `Game::present`: mutes every roof and gold on the set's models.
pub fn present(p: &mut Present<'_>) {
    let mut models = Vec::new();
    p.for_each::<Mesh>(|e, m| {
        if let Mesh::Asset(name) = m {
            let o = muted(name);
            if !o.is_empty() {
                models.push((e, o));
            }
        }
    });
    for (e, o) in models {
        p.insert(e, MaterialOverrides(o));
    }
}
