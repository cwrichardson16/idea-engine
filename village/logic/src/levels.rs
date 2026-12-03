//! Level looks: every upgradable building and every wall looks different at
//! each level, the way the reference game does it (artifacts/art-pack/LEVEL-LOOKS.md):
//! a 12-step material ladder (sand stone → grey → blue-grey → granite →
//! marble; a new roof every step, terracotta → timber → slate → lead → red →
//! gilt → dark slate → copper → midnight → violet → amethyst → obsidian;
//! iron trim turning gold; a kind with fewer levels spreads them over the
//! steps, `step`) plus parts added on top (pennants, a gold then a
//! crystal finial, glowing braziers) and a taller silhouette at milestone
//! levels. Walls climb timber → sand stone → grey → gold-capped → crystal →
//! spiked granite → gold spikes → obsidian with a lava cap.
//!
//! The models are shared (one mesh per building, `art/custom/`); a level
//! recolours a model's materials by glTF name (`art_table::MODEL_ART`,
//! applied in `Game::present` as `MaterialOverrides`) and spawns its parts
//! from primitives, so the levels cost no download. Drawing only: nothing
//! here reaches the battle's numbers.
use crate::art_table::MODEL_ART;
use crate::economy::Kind;
use exact_game::*;

/// Stone ladder: (light, dark, mid) for stone, stone_dark and mortar. Tier 0
/// keeps the model's own sand-cream stone.
const STONE: [[&str; 3]; 5] = [
    ["", "", ""],
    ["#d3cfca", "#b3ada6", "#c1bbb3"],
    ["#b4c0d0", "#91a0b4", "#a3b0c2"],
    ["#8a8692", "#696571", "#78747f"],
    ["#f7f4ef", "#ddd6cc", "#ebe5dc"],
];
/// A model with stone but no roof of its own (the Ballista's platform, the
/// Mint's frame, the Skyguard's base) shows mostly stone, so its stone takes a
/// new colour at every step instead of the slower ladder above: sandstone,
/// pale grey, blue-grey, rose granite, steel, sea-green, dark granite,
/// midnight, lilac crystal, marble, obsidian.
const STONE_STEP: [[&str; 3]; 12] = [
    ["", "", ""],
    ["#b98d62", "#94704e", "#a67e58"],
    ["#d3cfca", "#a8a5a1", "#bdbab5"],
    ["#a9b8cc", "#8793a3", "#98a5b7"],
    ["#c98f80", "#a07266", "#b48073"],
    ["#8f98a3", "#727982", "#808892"],
    ["#8fb3a6", "#728f84", "#80a195"],
    ["#6f6b77", "#58555f", "#63606b"],
    ["#55607f", "#444c65", "#4c5672"],
    ["#b9a6d8", "#9484ac", "#a695c2"],
    ["#f4f1ec", "#c3c0bc", "#dbd8d4"],
    ["#3d3944", "#302d36", "#36333d"],
];
/// The materials that make a model's own roof (`roof_dark` alone is trim).
pub const MAIN_ROOF: &[&str] = &["roof", "thatch", "band", "roof_blue", "awning_b"];
/// Roof ladder, one colour per step so every level shows a new roof (the
/// biggest surface at game zoom): (light, dark). Step 1 keeps the model's
/// terracotta; then timber, slate, lead, royal red, gilt, dark slate,
/// copper, midnight, violet crystal, deep amethyst, obsidian.
const ROOF: [[&str; 2]; 12] = [
    ["", ""],
    ["#a5764a", "#835a35"],
    ["#7ea3d6", "#5f84bd"],
    ["#a3adb8", "#828c98"],
    ["#d65a4f", "#b2423b"],
    ["#e3b23c", "#c4922a"],
    ["#5f6782", "#474e66"],
    ["#4fae94", "#368a72"],
    ["#34406e", "#252f55"],
    ["#a77de0", "#8459c4"],
    ["#6a3a96", "#4f2878"],
    ["#2e2a36", "#1f1c26"],
];
/// Glowing parts (a Mage Tower's crystal, a Chapel's cauldron and windows)
/// follow the roof step: (base colour, linear emission).
const GLOW: [(&str, [f32; 3]); 12] = [
    ("", [0.0; 3]),
    ("#ffc98f", [2.2, 1.2, 0.4]),
    ("#8fc4ff", [0.5, 1.0, 2.4]),
    ("#e6f0ff", [1.4, 1.6, 2.0]),
    ("#ff8fb0", [2.2, 0.6, 1.0]),
    ("#ffd36b", [2.4, 1.6, 0.4]),
    ("#c8d0ff", [1.0, 1.2, 2.4]),
    ("#8fffc4", [0.6, 2.2, 1.2]),
    ("#7fa8ff", [0.4, 0.9, 2.8]),
    ("#d9a8ff", [1.6, 0.7, 2.6]),
    ("#ff9cf0", [2.4, 0.6, 2.2]),
    ("#ff7a2a", [2.6, 0.9, 0.15]),
];
const GOLD: &str = "#e8b93a";

/// Materials each ladder recolours, with which shade (0 light, 1 dark, 2 mid).
const STONE_MATS: &[(&str, usize)] = &[("stone", 0), ("stone_dark", 1), ("mortar", 2)];
/// A model with no stone takes the stone ladder here instead.
const STONE_ALT: &[(&str, usize)] = &[("field_frame", 2), ("rock", 0), ("rock_dark", 1), ("sand", 0)];
const ROOF_MATS: &[(&str, usize)] = &[("roof", 0), ("roof_dark", 1), ("roof_blue", 0), ("thatch", 0), ("band", 0), ("awning_b", 0)];
/// A model with no roof paints its timber (or its earth) with the roof ladder.
const ROOF_ALT: &[(&str, usize)] = &[("wood", 0), ("wood_dark", 1), ("dirt", 0)];
const GLOW_MATS: &[&str] = &["glow_violet", "glow_teal", "glow_warm"];

/// What one level of one kind looks like.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    pub stone: usize,
    pub roof: usize,
    /// Iron trim gilded.
    pub gold: bool,
    /// Pennants at the side corners (0 to 2) and their colour.
    pub flags: u8,
    pub flag: &'static str,
    /// The ornament tier: 0 a wooden knob, 1 gold ball, 2 crystal, 3 big
    /// crystal, on the pennant poles and (`roof_finial`) the roof's highest point.
    pub finial: u8,
    pub roof_finial: bool,
    /// Two glowing braziers by the pennants.
    pub braziers: bool,
    /// Height scale (milestone levels stand taller).
    pub tall: f32,
    /// The ladder step (`step`).
    pub step: u8,
    /// Walls: spikes on the posts and runs (0 none, 1 iron, 2 gold).
    pub spikes: u8,
    /// Walls: the full recolour (material, colour, emission), ladder aside.
    pub wall: Vec<(&'static str, &'static str, [f32; 3])>,
}

/// Whether a kind's model has a roof point worth a finial.
fn finial_fits(kind: Kind) -> bool {
    matches!(kind, Kind::TownHall | Kind::GoldStorage | Kind::ElixirStorage | Kind::Barracks | Kind::ArcherTower | Kind::Chapel | Kind::Lab | Kind::ArmyCamp)
}

/// The ladder has 12 steps. A kind with fewer levels spreads its levels over
/// them, so its top level always wears the top of the ladder (crystal,
/// violet roof) and each of its steps is a bigger change, as the reference
/// game's short-ladder buildings do.
pub const STEPS: u8 = 12;

/// The ladder step `kind` wears at `level` (1 to `STEPS`).
pub fn step(kind: Kind, level: u8) -> u8 {
    let top = kind.max_level();
    let l = level.max(1);
    if top <= 1 || top >= STEPS {
        return l.min(STEPS);
    }
    if l >= top {
        return STEPS;
    }
    // Rounded to the nearest step; strictly rising, so neighbours differ.
    let span = u32::from(STEPS - 1);
    1 + ((u32::from(l - 1) * span * 2 + u32::from(top - 1)) / (u32::from(top - 1) * 2)) as u8
}

/// The look of `kind` at `level` (1-based; a level past the top keeps the top).
pub fn look(kind: Kind, level: u8) -> Look {
    if kind == Kind::Wall {
        return wall(level);
    }
    let l = step(kind, level);
    let count = |steps: &[u8]| steps.iter().filter(|&&s| l >= s).count();
    let flags = match l {
        0..=1 => 0,
        2..=5 => 1,
        _ => 2,
    };
    let flag = match l {
        0..=3 => "#4f7cc4",
        4..=9 => "#d64b3f",
        _ => "#f2c24c",
    };
    let finial = match l {
        0..=4 => 0,
        5..=7 => 1,
        8..=11 => 2,
        _ => 3,
    };
    Look {
        stone: count(&[4, 7, 9, 11]),
        roof: usize::from(l - 1),
        gold: l >= 5,
        flags,
        flag,
        finial,
        roof_finial: finial_fits(kind),
        braziers: l >= 9,
        tall: match l {
            0..=5 => 1.0,
            6..=9 => 1.07,
            _ => 1.14,
        },
        spikes: 0,
        wall: Vec::new(),
        step: l,
    }
}

/// Walls: timber, sand stone, grey, gold cap, crystal cap, spiked granite,
/// gold spikes, obsidian with a glowing lava cap.
fn wall(level: u8) -> Look {
    let w = |v: &[(&'static str, &'static str, [f32; 3])]| v.to_vec();
    let none = [0.0f32; 3];
    let (wall, spikes) = match level.max(1) {
        1 => (w(&[("stone", "#c08f5e", none), ("stone_dark", "#94693f", none), ("mortar", "#7d5937", none), ("wall_top", "#a9794a", none)]), 0),
        2 => (Vec::new(), 0),
        3 => (w(&[("stone", STONE[1][0], none), ("stone_dark", STONE[1][1], none), ("mortar", STONE[1][2], none), ("wall_top", "#a9a39c", none)]), 0),
        4 => (w(&[("stone", STONE[1][0], none), ("stone_dark", STONE[1][1], none), ("mortar", STONE[1][2], none), ("wall_top", GOLD, none)]), 0),
        5 => (w(&[("stone", "#c9c3dc", none), ("stone_dark", "#a59dc2", none), ("mortar", "#b7b0cf", none), ("wall_top", "#c9a0ff", [0.9, 0.4, 1.8])]), 0),
        6 => (w(&[("stone", STONE[3][0], none), ("stone_dark", STONE[3][1], none), ("mortar", STONE[3][2], none), ("wall_top", "#56535d", none)]), 1),
        7 => (w(&[("stone", STONE[3][0], none), ("stone_dark", STONE[3][1], none), ("mortar", STONE[3][2], none), ("wall_top", GOLD, none)]), 2),
        _ => (w(&[("stone", "#4a4650", none), ("stone_dark", "#36333b", none), ("mortar", "#3f3c45", none), ("wall_top", "#ff7a2a", [2.6, 0.9, 0.15])]), 2),
    };
    Look { tall: 1.0, spikes, wall, ..Look::default() }
}

/// A trap's bands (hoops, coils) by level, with their glow: dark iron, gold,
/// violet crystal, teal crystal, lava.
pub fn trap_band(level: u8) -> (&'static str, [f32; 3]) {
    match level.max(1) {
        1 => ("#3b3b3b", [0.0; 3]),
        2 => (GOLD, [0.0; 3]),
        3 => ("#c9a0ff", [0.9, 0.4, 1.8]),
        4 => ("#8fffc4", [0.5, 1.8, 1.0]),
        _ => ("#ff7a2a", [2.6, 0.9, 0.15]),
    }
}

/// A model's glTF material names and highest point (`art_table`), by Mesh
/// asset name ("keep_1.model") or stem.
pub fn model_art(model: &str) -> Option<(&'static [&'static str], [f32; 3])> {
    let stem = model.strip_suffix(".model").unwrap_or(model);
    MODEL_ART.iter().find(|(m, ..)| *m == stem).map(|&(_, mats, top)| (mats, top))
}

/// The (material name, colour, emission) recolours `look` makes on a model
/// with these materials: only what the model has, so it is what shows.
pub fn recolours(mats: &[&str], lk: &Look) -> Vec<(&'static str, &'static str, [f32; 3])> {
    if !lk.wall.is_empty() || mats.contains(&"wall_top") {
        return lk.wall.iter().filter(|(m, ..)| mats.contains(m)).copied().collect();
    }
    let has = |list: &[(&str, usize)]| list.iter().any(|(m, _)| mats.contains(m));
    let mut out = Vec::new();
    let roofless = !MAIN_ROOF.iter().any(|m| mats.contains(m));
    if roofless && has(STONE_MATS) && lk.step > 1 {
        for &(m, shade) in STONE_MATS {
            if mats.contains(&m) {
                out.push((m, STONE_STEP[usize::from(lk.step.min(12)) - 1][shade], [0.0; 3]));
            }
        }
    } else if lk.stone > 0 {
        let list = if has(STONE_MATS) { STONE_MATS } else { STONE_ALT };
        for &(m, shade) in list {
            if mats.contains(&m) {
                out.push((m, STONE[lk.stone][shade], [0.0; 3]));
            }
        }
    }
    if lk.roof > 0 {
        let list = if has(ROOF_MATS) { ROOF_MATS } else { ROOF_ALT };
        for &(m, shade) in list {
            if mats.contains(&m) {
                out.push((m, ROOF[lk.roof][shade.min(1)], [0.0; 3]));
            }
        }
        for &m in GLOW_MATS {
            if mats.contains(&m) {
                let (hex, glow) = GLOW[lk.roof];
                out.push((m, hex, glow));
            }
        }
    }
    // A model's own banners fly the level's pennant colour.
    if lk.flags > 0 {
        for m in ["banner", "banner_blue"] {
            if mats.contains(&m) {
                out.push((m, lk.flag, [0.0; 3]));
            }
        }
    }
    if lk.gold && mats.contains(&"iron") {
        out.push(("iron", GOLD, [0.0; 3]));
    }
    // A material named twice (the stone list's "sand" never meets a roof one) keeps its first.
    let mut seen: Vec<&str> = Vec::new();
    out.retain(|(m, ..)| {
        let fresh = !seen.contains(m);
        seen.push(m);
        fresh
    });
    out
}

/// The material overrides for a model at a look (by glTF material index).
pub fn overrides(model: &str, lk: &Look) -> Vec<MaterialOverride> {
    let Some((mats, _)) = model_art(model) else { return Vec::new() };
    recolours(mats, lk)
        .into_iter()
        .filter_map(|(m, hex, glow)| {
            let i = mats.iter().position(|n| *n == m)?;
            Some(MaterialOverride { material: i as u32, color: Some(Color::hex(hex).0), emissive: glow, ..Default::default() })
        })
        .collect()
}

/// What tells two levels apart for a building drawn with `models` (empty for
/// one drawn from shapes): its models, the recolours they show, the parts.
pub fn signature(kind: Kind, level: u8, models: &[&str]) -> String {
    let lk = look(kind, level);
    let mut s = format!("{models:?}");
    for m in models {
        if let Some((mats, _)) = model_art(m) {
            s += &format!("{:?}", recolours(mats, &lk));
        }
    }
    if kind.is_trap() {
        return s + &format!("band{:?}", trap_band(level));
    }
    if models.is_empty() {
        s += &format!("stone{} roof{}", lk.stone, lk.roof);
    }
    s + &format!(" flags{}{} finial{} braziers{} tall{} spikes{}", lk.flags, lk.flag, lk.finial, lk.braziers, lk.tall, lk.spikes)
}

/// The shade of the stone ladder for a building drawn from shapes, or `own`.
pub fn stone_hex(lk: &Look, shade: usize, own: &'static str) -> &'static str {
    if lk.stone == 0 { own } else { STONE[lk.stone][shade.min(2)] }
}

/// The shade of the roof ladder for a building drawn from shapes, or `own`.
pub fn roof_hex(lk: &Look, shade: usize, own: &'static str) -> &'static str {
    if lk.roof == 0 { own } else { ROOF[lk.roof][shade.min(1)] }
}

/// Recolours waiting for `Game::present`, by entity (set when a model is spawned).
#[derive(Clone, Default, Resource)]
pub struct Looks(pub Vec<(Entity, Vec<MaterialOverride>)>);

/// Records a model entity's level recolours (dropping entries whose entity is gone).
pub fn remember(w: &mut World, e: Entity, model: &str, lk: &Look) {
    let o = overrides(model, lk);
    if o.is_empty() {
        return;
    }
    let mut looks = std::mem::take(&mut w.resource_mut::<Looks>().0);
    looks.retain(|(x, _)| w.get::<Mesh>(*x).is_some());
    looks.push((e, o));
    w.resource_mut::<Looks>().0 = looks;
}

/// The parts a level adds on a building of footprint `s` centred at (cx, cz):
/// pennants, braziers, and a finial on `top` (the model's highest point, in
/// world units from the footprint centre, already scaled).
pub fn spawn_parts(w: &mut World, lk: &Look, cx: f32, cz: f32, s: f32, top: Option<Vec3>) -> Vec<Entity> {
    let mut parts = Vec::new();
    let h = s / 2.0 - 0.14;
    let corners = [(-h, h), (h, -h)];
    for &(dx, dz) in corners.iter().take(usize::from(lk.flags)) {
        let (x, z) = (cx + dx, cz + dz);
        parts.push(w.spawn((Transform::at(x, 0.65, z), Mesh::cylinder(0.035, 1.3), Material::hex("#7b5230").rough(0.9))));
        let knob = match lk.finial {
            0 => (0.06, Material::hex("#5a3b22").rough(0.9)),
            1 => (0.08, Material::hex(GOLD).rough(0.35)),
            k => (if k == 3 { 0.12 } else { 0.1 }, Material::hex("#c48cff").emissive(1.2, 0.6, 2.4)),
        };
        parts.push(w.spawn((Transform::at(x, 1.3 + knob.0, z), Mesh::sphere(knob.0), knob.1)));
        // The pennant flies toward the footprint's middle.
        let (t, size) = if dx < 0.0 {
            (Transform::at(x + 0.2, 1.12, z), Vec3::new(0.4, 0.26, 0.03))
        } else {
            (Transform::at(x, 1.12, z + 0.2), Vec3::new(0.03, 0.26, 0.4))
        };
        parts.push(w.spawn((t, Mesh::cuboid(size), Material::hex(lk.flag).rough(0.8))));
    }
    if lk.braziers {
        for &(dx, dz) in &corners {
            let (bx, bz) = if dx < 0.0 { (cx + dx, cz + dz - 0.42) } else { (cx + dx - 0.42, cz + dz) };
            parts.push(w.spawn((Transform::at(bx, 0.18, bz), Mesh::cylinder(0.1, 0.36), Material::hex("#6f6a62").rough(0.9))));
            parts.push(w.spawn((Transform::at(bx, 0.4, bz), Mesh::cylinder(0.17, 0.09), Material::hex("#4e4a44").rough(0.8))));
            parts.push(w.spawn((Transform::at(bx, 0.5, bz), Mesh::sphere(0.11), Material::hex("#ffb347").emissive(2.6, 1.2, 0.2))));
        }
    }
    if let (Some(top), true) = (top, lk.finial > 0 && lk.roof_finial) {
        let at = Vec3::new(cx + top.x, top.y, cz + top.z);
        parts.push(w.spawn((Transform::at(at.x, at.y + 0.1, at.z), Mesh::cylinder(0.025, 0.2), Material::hex("#6f6a62"))));
        match lk.finial {
            1 => parts.push(w.spawn((Transform::at(at.x, at.y + 0.26, at.z), Mesh::sphere(0.11), Material::hex(GOLD).rough(0.35)))),
            k => {
                let r = if k == 3 { 0.17 } else { 0.12 };
                parts.push(w.spawn((Transform::at(at.x, at.y + 0.2 + r * 1.6, at.z),Mesh::cone(r, r * 2.4), Material::hex("#c48cff").emissive(1.2, 0.6, 2.4))));
                let mut down = Transform::at(at.x, at.y + 0.2 + r * 0.8, at.z);
                down.rotation = Quat::from_rotation_x(std::f32::consts::PI);
                parts.push(w.spawn((down, Mesh::cone(r, r * 1.6), Material::hex("#c48cff").emissive(1.2, 0.6, 2.4))));
            }
        }
    }
    parts
}

/// Spikes on a wall piece at (x, z) (1 iron, 2 gold), in a row along x
/// (`along_x`) or z, or round a post.
pub fn wall_spikes(w: &mut World, kind: u8, x: f32, z: f32, along_x: Option<bool>) -> Vec<Entity> {
    if kind == 0 {
        return Vec::new();
    }
    let look = if kind == 2 { Material::hex(GOLD).rough(0.35) } else { Material::hex("#8d939b").rough(0.45) };
    let spots: Vec<(f32, f32, f32)> = match along_x {
        Some(true) => vec![(-0.3, 0.0, 0.62), (0.0, 0.0, 0.62), (0.3, 0.0, 0.62)],
        Some(false) => vec![(0.0, -0.3, 0.62), (0.0, 0.0, 0.62), (0.0, 0.3, 0.62)],
        None => vec![(0.0, 0.0, 0.82)],
    };
    spots
        .into_iter()
        .map(|(dx, dz, y)| {
            let r = if along_x.is_none() { 0.12 } else { 0.07 };
            w.spawn((Transform::at(x + dx, y + r * 1.2, z + dz), Mesh::cone(r, r * 3.0), look.clone()))
        })
        .collect()
}
