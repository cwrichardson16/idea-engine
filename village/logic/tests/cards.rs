//! The painted buildings (ART-IN-GAME-PLAN.md phase B, logic/src/paint.rs):
//! every painted (kind, level) has its painting baked, its hinged card puts
//! the pad's corners on the footprint's to within a pixel and runs on across
//! the hinge without a seam, and the paintings stay within their byte budget,
//! loaded only when shown (never in ASSETS or STREAMED).
use exact_game::*;
use std::io::Write;
use std::process::{Command, Stdio};
use village_logic::economy::{Kind, GRID};
use village_logic::paint::{self, Card, CARDS, PAINTED};
use village_logic::*;

fn gzip_len(bytes: &[u8]) -> usize {
    let mut child = Command::new("gzip").args(["-c", "-6", "-n"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("needs `gzip` on PATH");
    let mut stdin = child.stdin.take().unwrap();
    let input = bytes.to_vec();
    let writer = std::thread::spawn(move || stdin.write_all(&input).unwrap());
    let out = child.wait_with_output().unwrap();
    writer.join().unwrap();
    out.stdout.len()
}

fn village() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every painted kind has a painting for each of its levels, and only those.
#[test]
fn every_painted_level_has_its_painting() {
    for kind in PAINTED {
        for level in 1..=kind.max_level() {
            let c = paint::card(kind, level).unwrap_or_else(|| panic!("{kind:?} {level}: no painting"));
            assert_eq!(c.level, level, "{kind:?} {level} draws level {}'s painting", c.level);
            assert_eq!(i32::from(c.size), kind.size(), "{kind:?}: the painting's footprint");
        }
        assert_eq!(paint::card(kind, kind.max_level() + 1).map(|c| c.level), Some(kind.max_level()));
    }
    assert_eq!(CARDS.len(), PAINTED.iter().map(|k| usize::from(k.max_level())).sum::<usize>());
    for kind in [Kind::Cannon, Kind::ArcherTower, Kind::AirDefense, Kind::Wall, Kind::Bomb, Kind::Roost] {
        assert!(paint::card(kind, 1).is_none(), "{kind:?} stays 3D");
    }
}

/// The bake made every painting's texture, each PNG is the card's size (sides
/// a multiple of 4, a clear border), and none is declared or streamed.
#[test]
fn every_painting_is_baked_and_loads_lazily() {
    let art = exact_game_bake::game_art(env!("CARGO_MANIFEST_DIR")).unwrap();
    for c in CARDS {
        let tex = format!("paint_{}_{}.tex", c.pic, c.level);
        assert!(art.contains_key(&tex), "{tex} was not baked");
        let png = std::fs::read(village().join(format!("art/textures/paint_{}_{}.png", c.pic, c.level))).unwrap();
        let (w, h) = (u32::from_be_bytes(png[16..20].try_into().unwrap()), u32::from_be_bytes(png[20..24].try_into().unwrap()));
        assert_eq!((w, h), (u32::from(c.w), u32::from(c.h)), "{tex}: the PNG is not the card's size");
        assert!(w % 4 == 0 && h % 4 == 0, "{tex}: {w}x{h}, sides must be multiples of 4");
        for p in [c.f, c.l, c.r] {
            assert!(p[0] >= 4.0 && p[1] >= 4.0 && p[0] <= f32::from(c.w) - 4.0 && p[1] <= f32::from(c.h) - 4.0, "{tex}: a corner in the border");
        }
        assert!(c.top >= 4, "{tex}: art in the border");
        let model = paint::name(c);
        assert!(!Village::ASSETS.contains(&model.as_str()) && !Village::STREAMED.contains(&model.as_str()), "{model} must load lazily");
        assert!(!Village::ASSETS.contains(&tex.as_str()) && !Village::STREAMED.contains(&tex.as_str()), "{tex} must load lazily");
    }
}

/// What a phone or computer fetches for one painting: the larger of its two
/// block-compressed families (BC7, ASTC), gzipped. The RGBA8 `.tex` is only
/// for a device with neither (bake/README.md), so it is reported, not budgeted.
fn painting_bytes(art: &std::collections::BTreeMap<String, Vec<u8>>, c: &Card) -> (usize, usize) {
    let stem = format!("paint_{}_{}", c.pic, c.level);
    let gz = |f: String| art.get(&f).map(|b| gzip_len(b)).unwrap_or_else(|| panic!("{f} was not baked"));
    (gz(format!("{stem}.bc.tex")).max(gz(format!("{stem}.astc.tex"))), gz(format!("{stem}.tex")))
}

/// Each painting at most 120 KB gzip; a grown village (every painted kind at
/// its top level, and the level below it, as during its last upgrade) at most 2.5 MB.
#[test]
fn paintings_stay_in_budget() {
    let art = exact_game_bake::game_art(env!("CARGO_MANIFEST_DIR")).unwrap();
    let mut grown = 0;
    let mut over = Vec::new();
    let mut report = Vec::new();
    for c in CARDS {
        let (n, rgba) = painting_bytes(&art, c);
        report.push(format!("{}_{}: {n} (RGBA8 fallback {rgba})", c.pic, c.level));
        if n > 120_000 {
            over.push(format!("paint_{}_{}: {n} B gzip", c.pic, c.level));
        }
        let kind = PAINTED.into_iter().find(|k| paint::card(*k, 1).unwrap().pic == c.pic).unwrap();
        if c.level + 1 >= kind.max_level() {
            grown += n;
        }
    }
    let text = format!("grown village paintings: {grown} B gzip\n{}\n", report.join("\n"));
    println!("{text}");
    // Kept for a look (target/ is not committed).
    let _ = std::fs::write(village().join("target/paint-budget.txt"), &text);
    assert!(over.is_empty(), "over 120 KB gzip: {over:?}");
    assert!(grown <= 2_500_000, "a grown village's paintings are {grown} B gzip");
}

/// Where texel (u, v) of a card draws in the model's frame, found through the
/// built mesh: the triangle whose texture coordinates hold it.
fn through_mesh(model: &asset::Model, c: &Card, u: f32, v: f32) -> Vec3 {
    let m = &model.meshes[0];
    let (s, t) = (u / f32::from(c.w), v / f32::from(c.h));
    for tri in m.indices.chunks(3) {
        let uv = |i: u32| Vec2::new(m.uvs[i as usize * 2], m.uvs[i as usize * 2 + 1]);
        let pos = |i: u32| Vec3::new(m.positions[i as usize * 3], m.positions[i as usize * 3 + 1], m.positions[i as usize * 3 + 2]);
        let (a, b, d) = (uv(tri[0]), uv(tri[1]), uv(tri[2]));
        let det = (b - a).perp_dot(d - a);
        if det.abs() < 1e-9 {
            continue;
        }
        let p = Vec2::new(s, t) - a;
        let (l1, l2) = (p.perp_dot(d - a) / det, (b - a).perp_dot(p) / det);
        if l1 >= -1e-4 && l2 >= -1e-4 && l1 + l2 <= 1.0 + 1e-4 {
            return pos(tri[0]) + (pos(tri[1]) - pos(tri[0])) * l1 + (pos(tri[2]) - pos(tri[0])) * l2;
        }
    }
    panic!("paint_{}_{}: texel ({u}, {v}) is on no triangle", c.pic, c.level);
}

/// At the closest zoom on a desktop (the most pixels per tile), anywhere on
/// the plot: the pad's front, left and right corners draw within a pixel of
/// the footprint's, and texels just either side of the hinge draw together.
#[test]
fn the_pad_lands_on_the_footprint_and_the_hinge_has_no_seam() {
    let view = Vec2::new(1440.0, 900.0);
    let half = GRID as f32 / 2.0;
    let mut worst: f32 = 0.0;
    for (x, z) in [(20, 20), (4, 4), (36, 6), (6, 36), (36, 36)] {
        let v = CamView { zoom: ZOOM_MIN, fit: 1.0, view, pan_x: x as f32 - 20.0, pan_z: z as f32 - 20.0, ..Default::default() };
        for c in CARDS {
            let model = paint::model(c);
            let h = f32::from(c.size) / 2.0;
            let centre = Vec3::new(x as f32 + h - half, 0.0, z as f32 + h - half);
            let px = |p: Vec3| screen_at(view, p, &v).expect("on screen");
            let y = Vec3::Y * paint::PAD_Y;
            for (corner, want) in [(c.f, Vec3::new(h, 0.0, h)), (c.l, Vec3::new(-h, 0.0, h)), (c.r, Vec3::new(h, 0.0, -h))] {
                let got = px(centre + through_mesh(&model, c, corner[0], corner[1]));
                let d = got.distance(px(centre + want + y));
                worst = worst.max(d);
                assert!(d <= 1.0, "paint_{}_{} at ({x}, {z}): a corner draws {d:.2} px off the footprint's", c.pic, c.level);
            }
            let hinge = |u: f32| c.l[1] + (c.r[1] - c.l[1]) * (u - c.l[0]) / (c.r[0] - c.l[0]);
            for k in 0..=8 {
                let u = f32::from(c.w) * k as f32 / 8.0;
                let (above, below) = (px(centre + through_mesh(&model, c, u, hinge(u) - 0.25)), px(centre + through_mesh(&model, c, u, hinge(u) + 0.25)));
                let d = above.distance(below);
                assert!(d <= 1.0, "paint_{}_{}: a seam of {d:.2} px at the hinge", c.pic, c.level);
            }
        }
    }
    println!("worst corner: {worst:.3} px");
}

/// Labels and health bars sit just over the painting: a sane height for every one.
#[test]
fn labels_sit_over_each_painting() {
    for c in CARDS {
        let kind = PAINTED.into_iter().find(|k| paint::card(*k, 1).unwrap().pic == c.pic).unwrap();
        let top = paint::top(kind, c.level).unwrap();
        assert!((0.4..7.0).contains(&top), "paint_{}_{}: its top is {top}", c.pic, c.level);
    }
}

/// The Keep draws its chunky model and stays there. A painted neighbour (the
/// Farm) still swaps to its card, which `Game::present` registers.
#[test]
fn the_keep_draws_its_card() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    // Past a painting's stand-in (`Shown::swaps`).
    sim.run(300.0);
    let names: Vec<String> = sim.world().query::<&Mesh>().iter().filter_map(|(_, m)| if let Mesh::Asset(n) = m { Some(n.clone()) } else { None }).collect();
    assert!(names.iter().any(|n| n == "kit_keep_1.model"), "the Keep draws its kit model: {names:?}");
    assert!(!names.iter().any(|n| n.starts_with("paint_keep")), "the Keep does not swap to a painting: {names:?}");
    let farm = paint::model_name(Kind::ElixirCollector, 1).unwrap();
    assert!(names.contains(&farm), "the Farm still draws {farm}");
    let built: Vec<&str> = sim.presentation_models().map(|(n, _)| n).collect();
    assert!(built.contains(&farm.as_str()), "present built {farm}: {built:?}");
}

/// Every painting has its tap silhouette, the size of its texture in cells,
/// and solid over its pad's middle.
#[test]
fn every_painting_has_its_tap_silhouette() {
    for c in CARDS {
        let m = paint::mask(c).unwrap_or_else(|| panic!("paint_{}_{}: no silhouette (node tools/paint-masks.mjs)", c.pic, c.level));
        let (cw, ch) = (c.w.div_ceil(paint::CELL), c.h.div_ceil(paint::CELL));
        assert_eq!(m.rows.len(), usize::from(ch), "paint_{}_{}: rows", c.pic, c.level);
        assert!(m.rows.iter().all(|r| r >> cw == 0), "paint_{}_{}: a cell past the right edge", c.pic, c.level);
        let mid = [(c.f[0] + c.l[0] + c.r[0]) / 3.0, (c.f[1] + c.l[1] + c.r[1]) / 3.0];
        assert!(paint::opaque(c, mid[0], mid[1]), "paint_{}_{}: the pad's middle is clear", c.pic, c.level);
        assert!(!paint::opaque(c, -1.0, mid[1]) && !paint::opaque(c, mid[0], f32::from(c.h)), "paint_{}_{}: hit outside", c.pic, c.level);
    }
}

const VIEW: Vec2 = Vec2::new(844.0, 390.0);

/// The bare village (Keep only) on a phone-sized canvas, settled.
fn bare() -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(VIEW.x, VIEW.y);
    sim.run(1.0);
    sim.world_mut().insert_resource(economy::Town::bare());
    sim.run(3000.0);
    sim
}

fn press(sim: &mut Sim<Village>, phase: PointerPhase, at: Vec2) {
    let at_ms = sim.world().tick() as f64 * 1000.0 / f64::from(HZ);
    sim.input(InputEvent::Pointer { id: 1, phase, x: at.x, y: at.y, dx: 0.0, dy: 0.0, buttons: u32::from(phase != PointerPhase::Up), at_ms, player: 0 });
}

fn tap(sim: &mut Sim<Village>, at: Vec2) {
    press(sim, PointerPhase::Down, at);
    sim.run(34.0);
    press(sim, PointerPhase::Up, at);
    sim.run(100.0);
}

/// Where a point over the Keep's footprint centre, `y` high, shows.
fn over_keep(sim: &Sim<Village>, y: f32) -> (Vec2, u32, (i32, i32, i32)) {
    let k = sim.world().resource::<economy::Town>().buildings[0].clone();
    assert_eq!(k.kind, Kind::TownHall);
    let half = GRID as f32 / 2.0;
    let s = k.kind.size();
    let c = Vec3::new(k.x as f32 + s as f32 / 2.0 - half, y, k.z as f32 + s as f32 / 2.0 - half);
    let v = sim.world().resource::<CamView>();
    (screen_at(VIEW, c, &v).expect("on screen"), k.id, (k.x, k.z, s))
}

/// A tap on the top of the Keep's painting, high above its tiles, selects
/// the Keep; a tap on the clear sky over it does not.
#[test]
fn a_tap_on_the_top_of_the_keeps_painting_selects_the_keep() {
    let mut sim = bare();
    let top = paint::top(Kind::TownHall, 1).unwrap();
    // Above the back corner of its tiles (which shows 1.82 up the screen, a
    // height of 2.37), below the roof's top.
    let (at, id, (x, z, s)) = over_keep(&sim, top - 0.7);
    {
        let v = sim.world().resource::<CamView>();
        let tile = tile_at(VIEW, at, &v);
        assert!(tile.is_none_or(|(tx, tz)| !(x..x + s).contains(&tx) || !(z..z + s).contains(&tz)), "the point is over the Keep's own tiles: {tile:?}");
    }
    assert_eq!(card_at(sim.world(), at).map(|h| h.0), Some(id), "the painting is under {at}");
    tap(&mut sim, at);
    assert_eq!(sim.world().resource::<Ui>().selected, id, "the Keep is selected");
    let (sky, ..) = over_keep(&sim, top + 1.2);
    assert_eq!(card_at(sim.world(), sky), None, "the sky over the Keep at {sky}");
    tap(&mut sim, sky);
    assert_ne!(sim.world().resource::<Ui>().selected, id, "a tap on the sky closes it");
}

/// The Keep's card entity draws its 3D model first (the renderer keeps that
/// until the painting can draw), names its painting a moment later, and
/// keeps its entity, naming the painting at once, when redrawn (selected).
#[test]
fn a_painting_stands_in_with_its_model_and_keeps_its_entity_when_redrawn() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(VIEW.x, VIEW.y);
    let card = paint::model_name(Kind::ElixirCollector, 1).unwrap();
    let keep_entity = |sim: &Sim<Village>| {
        let w = sim.world();
        let d = w.resource::<Shown>().buildings.iter().find(|d| w.resource::<economy::Town>().get(d.id).is_some_and(|b| b.kind == Kind::ElixirCollector)).map(|d| d.parts[0]);
        d.map(|e| (e, w.get::<Mesh>(e).map(|m| if let Mesh::Asset(n) = &*m { n.clone() } else { String::new() }).unwrap_or_default()))
    };
    let mut seen = Vec::new();
    for _ in 0..12 {
        sim.run(34.0);
        if let Some(k) = keep_entity(&sim) {
            seen.push(k);
        }
    }
    let first = seen.first().expect("the Keep drawn").clone();
    assert!(first.1.starts_with("farm"), "first its 3D model: {seen:?}");
    let last = seen.last().unwrap().clone();
    assert_eq!((last.0, last.1.as_str()), (first.0, card.as_str()), "then its painting, same entity: {seen:?}");
    // Selected: redrawn (a new signature), the same entity, its painting at once.
    let farm_b = sim.world().resource::<economy::Town>().buildings.iter().find(|b| b.kind == Kind::ElixirCollector).unwrap().clone();
    let half = GRID as f32 / 2.0;
    let s = farm_b.kind.size() as f32;
    let c = Vec3::new(farm_b.x as f32 + s / 2.0 - half, 0.5, farm_b.z as f32 + s / 2.0 - half);
    let at = screen_at(VIEW, c, &sim.world().resource::<CamView>()).expect("the Farm is on screen");
    tap(&mut sim, at);
    assert_eq!(sim.world().resource::<Ui>().selected, farm_b.id);
    let now = keep_entity(&sim).unwrap();
    assert_eq!((now.0, now.1.as_str()), (first.0, card.as_str()), "kept across the redraw");
}

/// A ghost's card goes with it: placing a Treasury, then stopping, leaves
/// no Treasury drawn.
#[test]
fn a_cancelled_ghost_leaves_no_painting_behind() {
    let mut sim = bare();
    let treasuries = |sim: &Sim<Village>| {
        let card = paint::model_name(Kind::GoldStorage, 1).unwrap();
        sim.world().query::<&Mesh>().iter().filter(|(_, m)| matches!(m, Mesh::Asset(n) if *n == card || n == "treasury.model")).count()
    };
    sim.world_mut().resource_mut::<Ui>().placing = Kind::GoldStorage.key().to_string();
    sim.run(500.0);
    assert_eq!(treasuries(&sim), 1, "the ghost draws one");
    sim.world_mut().resource_mut::<Ui>().placing = String::new();
    sim.run(500.0);
    assert_eq!(treasuries(&sim), 0, "none left");
}

/// The plain stand-in (the Trebuchet's, the Scholar's Hall's, the Mage
/// Tower's, the Chapel's: kinds with no 3D model) is a baked, streamed model:
/// the page never asks the host for a model it has no file for (it 404'd).
#[test]
fn stand_ins_are_never_fetched() {
    let village = "3000,90000,500,0,19;1,0,8,20,20,0,0,0,0;2,6,10,7,7,0,0,0,0;3,7,6,12,7,0,0,0,0;4,4,11,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,11,30,20,0,0,0,0;7,18,1,14,24,0,0,0,0;8,15,6,26,24,0,0,0,0;9,8,9,8,14,0,0,0,0;10,1,12,16,12,0,0,0,0;11,2,12,8,20,0,0,0,0;12,11,6,24,10,0,0,0,0;13,17,6,12,30,0,0,0,0;14,9,10,29,29,0,0,0,0;15,2,1,4,26,0,0,0,0;16,8,6,20,31,0,0,0,0;17,16,4,33,24,0,0,0,0;18,20,1,5,31,0,0,0,0#3,2,1,1,1,1,1,0##0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#0,0,0,0,0,0,0,0,0,0#22,0###1,2,3,4,5,3,5#0;0;;1##0,0;#";
    let town = economy::Town::decode(village).expect("the polish village decodes");
    assert_eq!(town.buildings.len(), 18, "every building kept");
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(VIEW.x, VIEW.y);
    let mut asked: Vec<String> = sim.take_assets();
    sim.run(1.0);
    asked.extend(sim.take_assets());
    sim.world_mut().insert_resource(town);
    let mut stood = false;
    for _ in 0..60 {
        sim.run(17.0);
        asked.extend(sim.take_assets());
        stood |= sim.world().query::<&Mesh>().iter().any(|(_, m)| matches!(m, Mesh::Asset(n) if n == STAND_IN_BLOCK));
    }
    assert!(stood, "the Trebuchet, Hall, Tower and Chapel stand in with the block");
    // Every model asked of the host is a file the bake made (the block is
    // one, art/custom/stand_in_block.glb); cosmetic cards are never asked.
    let art = exact_game_bake::game_art(env!("CARGO_MANIFEST_DIR")).unwrap();
    let missing: Vec<&String> = asked.iter().filter(|n| n.ends_with(".model") && !art.contains_key(n.as_str())).collect();
    assert!(missing.is_empty(), "models asked of the host with no file: {missing:?}");
    assert!(art.contains_key(STAND_IN_BLOCK) && MODELS.contains(&STAND_IN_BLOCK), "the block is baked and streamed");
}
