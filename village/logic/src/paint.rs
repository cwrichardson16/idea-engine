//! The painted buildings (ART-IN-GAME-PLAN.md phase B): twelve kinds draw
//! their approved painting instead of a 3D model, as a "hinged card" per
//! (kind, level). The painting's pad (the tile's top face) lies on the
//! ground, its front, left and right corners on the footprint's; everything
//! above the pad's left-to-right line stands up as a card facing the camera,
//! hinged on that line (so it leans back 40°). The camera never turns, so the
//! card shows the painting exactly, while a troop in front of the building's
//! middle draws over it and one behind is hidden by it.
//!
//! Each card is a cosmetic model (`paint_<pic>_<level>.model`): `Game::present`
//! builds it from `paint_cards.rs` the first time a `Mesh` names it, and its
//! texture (`art/textures/paint_<pic>_<level>.png`, baked to `.tex`) loads
//! when first shown and is freed when nothing shows it. Neither is in
//! `Game::ASSETS` or `STREAMED`. tools/art-cutout.mjs --paint writes both.
//! Drawing only: nothing a tick reads, never saved.

use crate::economy::Kind;
use exact_game::asset::{AlphaMode, MaterialData, MeshData, Model, Node};

/// One painting: its texture's size, its pad's front, left and right
/// corners and its top row, in texture pixels from the top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    pub pic: &'static str,
    pub level: u8,
    pub size: u8,
    pub w: u16,
    pub h: u16,
    pub f: [f32; 2],
    pub l: [f32; 2],
    pub r: [f32; 2],
    pub top: u16,
}

pub use crate::paint_cards::CARDS;

/// The kinds drawn painted (the rest stay 3D: the Ballista turns whole, the
/// Watchtower's archer and the Skyguard's bow aim, walls join, traps hide,
/// and the Roost has no painting).
pub const PAINTED: [Kind; 12] = [
    Kind::TownHall,
    Kind::GoldMine,
    Kind::ElixirCollector,
    Kind::GoldStorage,
    Kind::ElixirStorage,
    Kind::BuilderHut,
    Kind::Barracks,
    Kind::ArmyCamp,
    Kind::Lab,
    Kind::Chapel,
    Kind::Mortar,
    Kind::MageTower,
];

/// The camera's fixed directions (`EYE` to `LOOK`; only pan and zoom move it):
/// screen right is (1, 0, -1)/√2 and screen up leans back 40° from vertical.
pub const RIGHT: [f32; 3] = [0.707_106_77, 0.0, -0.707_106_77];
pub const UP: [f32; 3] = [-0.454_747_7, 0.765_884_4, -0.454_747_7];
/// Toward the camera (minus its forward).
pub const BACK: [f32; 3] = [0.541_516_8, 0.643_067_5, 0.541_516_8];
/// The pad's height over the ground: over the grass and the selection, under
/// the green or red footprint of a building being placed.
pub const PAD_Y: f32 = 0.02;
/// The scene's exposure (look.rs, 0.92) dims every colour; an unlit painting
/// is lifted by its inverse so it draws in its own colours.
pub const EXPOSURE: f32 = 0.92;

/// The painting a kind draws at `level` (its top one above that), if painted.
pub fn card(kind: Kind, level: u8) -> Option<&'static Card> {
    if !PAINTED.contains(&kind) {
        return None;
    }
    let pic = crate::screens::pic(kind);
    let level = level.max(1);
    CARDS.iter().filter(|c| c.pic == pic && c.level <= level).max_by_key(|c| c.level)
}

/// A card's cosmetic model name.
pub fn name(c: &Card) -> String {
    format!("paint_{}_{}.model", c.pic, c.level)
}

/// The model name a kind draws at `level`, if painted.
pub fn model_name(kind: Kind, level: u8) -> Option<String> {
    card(kind, level).map(name)
}

/// The card a model name names.
pub fn by_name(model: &str) -> Option<&'static Card> {
    let stem = model.strip_prefix("paint_")?.strip_suffix(".model")?;
    let (pic, level) = stem.rsplit_once('_')?;
    let level: u8 = level.parse().ok()?;
    CARDS.iter().find(|c| c.pic == pic && c.level == level)
}

fn add(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

/// The pad's left-to-right line (the hinge) at texture column `u`.
fn hinge_v(c: &Card, u: f32) -> f32 {
    c.l[1] + (c.r[1] - c.l[1]) * (u - c.l[0]) / (c.r[0] - c.l[0])
}

/// Where texture pixel (u, v) of the pad's plane lies on the ground, in the
/// model's frame (origin at the footprint's centre, y = 0): the affine map
/// taking the pad's front, left and right corners to the footprint's.
fn ground(c: &Card, u: f32, v: f32) -> [f32; 3] {
    let h = f32::from(c.size) / 2.0;
    let (ex, ey) = ([c.l[0] - c.f[0], c.l[1] - c.f[1]], [c.r[0] - c.f[0], c.r[1] - c.f[1]]);
    let det = ex[0] * ey[1] - ex[1] * ey[0];
    let (dx, dy) = (u - c.f[0], v - c.f[1]);
    // Toward the left corner (a) and the right corner (b), 0 to 1 on the pad.
    let a = (dx * ey[1] - dy * ey[0]) / det;
    let b = (ex[0] * dy - ex[1] * dx) / det;
    // Front (h, h), left (-h, h), right (h, -h).
    [h - 2.0 * h * a, 0.0, h - 2.0 * h * b]
}

/// World units along the card's up per texture pixel: the pad's own scale
/// up the screen (its front corner sits 0.909·h below the hinge on screen),
/// so the painting runs on across the hinge without a kink.
fn up_scale(c: &Card) -> f32 {
    let h = f32::from(c.size) / 2.0;
    let below = c.f[1] - hinge_v(c, c.f[0]);
    // -2·UP.x: how far down the screen the front corner is, per unit of h.
    -2.0 * UP[0] * h / below
}

/// Where texture pixel (u, v) draws, in the model's frame: on the ground
/// below the hinge, on the card above it.
pub fn place(c: &Card, u: f32, v: f32) -> [f32; 3] {
    let hv = hinge_v(c, u);
    let at = if v >= hv {
        ground(c, u, v)
    } else {
        add(ground(c, u, hv), UP, up_scale(c) * (hv - v))
    };
    [at[0], at[1] + PAD_Y, at[2]]
}

/// How high over its footprint's centre the painting's top shows (the height
/// whose point draws at the painting's top row), for labels and bars.
pub fn top(kind: Kind, level: u8) -> Option<f32> {
    let c = card(kind, level)?;
    let uc = (c.l[0] + c.r[0]) / 2.0;
    let rise = (hinge_v(c, uc) - f32::from(c.top)) * up_scale(c);
    // A height y shows UP.y·y up the screen.
    Some(rise / UP[1])
}

/// The card's six corners: where each draws (model frame) and its texture
/// pixel. Ground: hinge left, hinge right, bottom right, bottom left; card:
/// top left, top right (the hinge ends are shared).
pub fn corners(c: &Card) -> [([f32; 3], [f32; 2]); 6] {
    let (w, h) = (f32::from(c.w), f32::from(c.h));
    let (h0, h1) = (hinge_v(c, 0.0), hinge_v(c, w));
    [(0.0, h0), (w, h1), (w, h), (0.0, h), (0.0, 0.0), (w, 0.0)].map(|(u, v)| (place(c, u, v), [u, v]))
}

/// The card's four triangles, as `corners` indices: two on the ground, two
/// standing.
pub const TRIANGLES: [[usize; 3]; 4] = [[0, 2, 1], [0, 3, 2], [0, 1, 5], [0, 5, 4]];

/// A painting's silhouette, for taps (`paint_masks.rs`, written by
/// tools/paint-masks.mjs): bit x of row y is set when its `CELL`-pixel cell
/// (x, y) draws anything, grown a cell round for a finger.
pub struct Mask {
    pub pic: &'static str,
    pub level: u8,
    pub rows: &'static [u64],
}

pub use crate::paint_masks::{CELL, MASKS};

/// A card's silhouette.
pub fn mask(c: &Card) -> Option<&'static Mask> {
    MASKS.iter().find(|m| m.pic == c.pic && m.level == c.level)
}

/// Whether texture pixel (u, v) of a card draws something a tap can hit (to
/// a cell; the whole painting when it has no silhouette).
pub fn opaque(c: &Card, u: f32, v: f32) -> bool {
    if !(0.0..f32::from(c.w)).contains(&u) || !(0.0..f32::from(c.h)).contains(&v) {
        return false;
    }
    let Some(m) = mask(c) else { return true };
    let (x, y) = (u as u16 / CELL, v as u16 / CELL);
    m.rows.get(usize::from(y)).is_some_and(|r| (r >> x) & 1 == 1)
}

/// The hinged card: a ground quad under the hinge and a card quad over it,
/// sharing the hinge's two ends, unlit and blended, sampling its painting.
pub fn model(c: &Card) -> Model {
    let (w, h) = (f32::from(c.w), f32::from(c.h));
    let mut positions = Vec::with_capacity(18);
    let mut uvs = Vec::with_capacity(12);
    let mut normals = Vec::with_capacity(18);
    for (i, (at, [u, v])) in corners(c).into_iter().enumerate() {
        positions.extend(at);
        uvs.extend([u / w, v / h]);
        normals.extend(if i < 4 { [0.0, 1.0, 0.0] } else { BACK });
    }
    let indices = TRIANGLES.iter().flatten().map(|&i| i as u32).collect();
    let mut bounds = [f32::MAX, f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN];
    for p in positions.chunks(3) {
        for k in 0..3 {
            bounds[k] = bounds[k].min(p[k]);
            bounds[k + 3] = bounds[k + 3].max(p[k]);
        }
    }
    let mesh = MeshData { positions, normals, uvs, indices, bounds, ..Default::default() };
    let lift = 1.0 / EXPOSURE;
    Model {
        bounds,
        meshes: vec![mesh],
        materials: vec![MaterialData {
            name: "painting".into(),
            base_color: [lift, lift, lift, 1.0],
            base_color_texture: Some(0),
            metallic: 0.0,
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            unlit: true,
            ..Default::default()
        }],
        textures: vec![format!("paint_{}_{}.tex", c.pic, c.level)],
        nodes: vec![Node { mesh: Some(0), ..Default::default() }],
        ..Default::default()
    }
}

/// The name of a painted kind's plain stand-in (`stand_in`), for the kinds
/// with no 3D model of their own.
pub fn stand_in_name(c: &Card) -> String {
    format!("stand_in_{}_{}.model", c.pic, c.size)
}

/// The size a stand-in's name gives, if it names one.
pub fn stand_in_size(model: &str) -> Option<u8> {
    let stem = model.strip_prefix("stand_in_")?.strip_suffix(".model")?;
    stem.rsplit_once('_')?.1.parse().ok()
}

/// A plain stand-in for a painted kind with no 3D model of its own, drawn
/// until its painting arrives (or for good if it never can): a packed-earth
/// plot and a stone block with a roof. No texture, so it draws at once.
pub fn stand_in(size: u8) -> Model {
    let s = f32::from(size);
    let boxes = [
        ([0.0, 0.05, 0.0], [s - 0.25, 0.1, s - 0.25], [0.84, 0.73, 0.54]),
        ([0.0, 0.7, 0.0], [s - 0.7, 1.2, s - 0.7], [0.74, 0.71, 0.65]),
        ([0.0, 1.5, 0.0], [s - 0.4, 0.4, s - 0.4], [0.43, 0.3, 0.25]),
    ];
    let (mut positions, mut normals, mut colors, mut indices) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (c, size, rgb) in boxes {
        let half = [size[0] / 2.0, size[1] / 2.0, size[2] / 2.0];
        for axis in 0..3 {
            for sign in [-1.0f32, 1.0] {
                let base = (positions.len() / 3) as u32;
                let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
                for (da, db) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let mut p = c;
                    p[axis] += sign * half[axis];
                    p[a] += da * half[a];
                    p[b] += db * half[b];
                    positions.extend(p);
                    let mut n = [0.0; 3];
                    n[axis] = sign;
                    normals.extend(n);
                    colors.extend([rgb[0], rgb[1], rgb[2], 1.0]);
                }
                // Counter-clockwise seen from outside (a, b, normal right-handed).
                if sign > 0.0 {
                    indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                } else {
                    indices.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
                }
            }
        }
    }
    let h = s / 2.0;
    let bounds = [-h, 0.0, -h, h, 1.7, h];
    let mesh = MeshData { positions, normals, colors, indices, bounds, ..Default::default() };
    Model {
        bounds,
        meshes: vec![mesh],
        materials: vec![MaterialData { name: "stand-in".into(), base_color: [1.0, 1.0, 1.0, 1.0], metallic: 0.0, double_sided: true, ..Default::default() }],
        nodes: vec![Node { mesh: Some(0), ..Default::default() }],
        ..Default::default()
    }
}
