//! Base edit mode and saved layouts (BASE-EDIT-PLAN.md): the rules
//! (layout.rs), the save (contract 23) and the world (edit.rs: commands, the
//! press-and-drag, the tray).
use exact_game::*;
use village_logic::economy::*;
use village_logic::edit::Edit;
use village_logic::layout::*;
use village_logic::layout;
use village_logic::*;

/// A village with one of every kind the rules single out: the Keep, a
/// Dragon Roost, two walls, a Powder Keg (a trap), and a Mint mid-upgrade.
fn town() -> Town {
    let mut t = Town::new();
    t.buildings[0].level = 5;
    let mut add = |kind, x, z, level| {
        let id = t.next_id;
        t.next_id += 1;
        t.buildings.push(Building { id, kind, level, x, z, ..Building::default() });
        id
    };
    add(Kind::Roost, 30, 30, 1);
    add(Kind::Bomb, 5, 5, 1);
    add(Kind::Wall, 10, 30, 1);
    add(Kind::Wall, 11, 30, 2);
    let mint = t.buildings.iter().position(|b| b.kind == Kind::GoldMine).unwrap();
    t.buildings[mint].done_at = 900_000;
    t.buildings[mint].started_at = 100_000;
    t.buildings[mint].banked_milli = 12_000;
    assert!(t.valid());
    t
}

fn id_of(t: &Town, kind: Kind) -> u32 {
    t.buildings.iter().find(|b| b.kind == kind).unwrap().id
}

/// Everything but the places: what a battle and the economy read.
fn without_places(t: &Town) -> Town {
    let mut t = t.clone();
    for b in &mut t.buildings {
        (b.x, b.z) = (0, 0);
    }
    t.layouts = Default::default();
    t
}

// ---- The rules ----

#[test]
fn every_kind_moves_freely_and_overlaps_and_edges_are_refused() {
    let t = town();
    let mut plan = Plan::home(&t);
    for kind in [Kind::TownHall, Kind::Roost, Kind::Wall, Kind::Bomb, Kind::GoldMine] {
        let id = id_of(&t, kind);
        let s = kind.size();
        let before = plan.clone();
        // Onto the Mason's Lodge (or, for the Lodge's neighbours, any other piece).
        let lodge = t.buildings.iter().find(|b| b.kind == Kind::BuilderHut).unwrap();
        assert_eq!(plan.put(id, lodge.x, lodge.z), Err("Something is in the way".into()), "{kind:?}");
        assert_eq!(plan.put(id, -1, 0), Err("Off the edge".into()), "{kind:?}");
        assert_eq!(plan.put(id, GRID - s + 1, 0), Err("Off the edge".into()), "{kind:?}");
        assert_eq!(plan, before, "{kind:?}: a refused put changes nothing");
        // Free ground in the far corner: no cost, no timer.
        plan.put(id, GRID - s, 0).unwrap();
        assert_eq!(plan.piece(id).unwrap().at, Some((GRID - s, 0)));
        plan.undo();
    }
    // Its own old footprint never blocks it.
    let keep = id_of(&t, Kind::TownHall);
    let (kx, kz) = plan.piece(keep).unwrap().at.unwrap();
    plan.put(keep, kx + 1, kz).unwrap();
}

#[test]
fn store_take_undo_and_remove_all() {
    let t = town();
    let mut plan = Plan::home(&t);
    let keep = id_of(&t, Kind::TownHall);
    assert!(!plan.dirty() && plan.complete());
    plan.store(keep).unwrap();
    assert_eq!((plan.tray_count(), plan.complete()), (1, false));
    assert!(plan.check(&t).unwrap_err().starts_with("Place all first: 1 in storage"));
    // Taking it out puts it on free ground near the middle, selected.
    let got = plan.take(Kind::TownHall, 5).unwrap();
    assert_eq!((got, plan.selected, plan.complete()), (keep, keep, true));
    assert_eq!(plan.take(Kind::TownHall, 5), Err("None in storage".into()));
    // Undo steps back one change at a time.
    assert!(plan.undo());
    assert_eq!(plan.tray_count(), 1);
    assert!(plan.undo());
    assert_eq!(plan, Plan::home(&t));
    assert!(!plan.undo());
    // Remove all: one step, and one Undo brings it all back.
    plan.store_all();
    assert_eq!(plan.tray_count(), t.buildings.len());
    assert_eq!(plan.placed(), 0);
    plan.undo();
    assert_eq!(plan.pieces, Plan::home(&t).pieces);
    // Everything out of storage again: the plan is complete and checks.
    plan.store_all();
    for b in &t.buildings {
        plan.take(b.kind, b.level).unwrap();
    }
    assert!(plan.complete());
    plan.check(&t).unwrap();
    // Undo remembers at most UNDO_MAX steps.
    for _ in 0..UNDO_MAX + 10 {
        let id = plan.pieces[1].id;
        let (x, z) = plan.piece(id).unwrap().at.unwrap();
        let _ = plan.put(id, if x == 0 { 1 } else { 0 }, z).or_else(|_| plan.store(id));
    }
    assert!(plan.undo.len() <= UNDO_MAX);
}

#[test]
fn walls_follow_on_and_place_a_row_lays_a_straight_line() {
    let mut t = Town::new();
    for i in 0..14 {
        let id = t.next_id;
        t.next_id += 1;
        t.buildings.push(Building { id, kind: Kind::Wall, level: 1, x: i, z: 43, ..Building::default() });
    }
    t.buildings[0].level = 6;
    assert!(t.valid());
    let mut plan = Plan::home(&t);
    plan.store_all();
    for b in t.buildings.iter().filter(|b| b.kind != Kind::Wall) {
        plan.take(b.kind, b.level).unwrap();
    }
    // The first wall goes near the middle; the next carries on beside it.
    let a = plan.take(Kind::Wall, 1).unwrap();
    let b = plan.take(Kind::Wall, 1).unwrap();
    let (pa, pb) = (plan.piece(a).unwrap().at.unwrap(), plan.piece(b).unwrap().at.unwrap());
    assert_eq!((pb.0 - pa.0).abs() + (pb.1 - pa.1).abs(), 1, "{pa:?} {pb:?}");
    // Place a row: up to ROW_MAX more in a straight line from the selected wall.
    assert_eq!(plan.selected, b);
    let (dir, n) = plan.row_room(b).unwrap();
    assert_eq!(n, ROW_MAX);
    assert_eq!(plan.wall_row(b), Ok(ROW_MAX));
    let line: Vec<(i32, i32)> = (1..=ROW_MAX as i32).map(|i| (pb.0 + dir.0 * i, pb.1 + dir.1 * i)).collect();
    let placed: Vec<(i32, i32)> = plan.pieces.iter().filter(|p| p.kind == Kind::Wall).filter_map(|p| p.at).collect();
    assert!(line.iter().all(|s| placed.contains(s)), "{line:?} in {placed:?}");
    // Two walls left: the row helper lays both; then none are left.
    assert_eq!(plan.wall_row(plan.selected), Ok(2));
    assert_eq!(plan.row_room(plan.selected), None);
    assert!(plan.complete());
    plan.check(&t).unwrap();
    // One Undo takes the last row back.
    plan.undo();
    assert_eq!(plan.tray_count(), 2);
    // Not a wall: no row.
    assert_eq!(plan.row_room(t.buildings[0].id), None);
}

#[test]
fn save_applies_only_places_and_a_building_mid_upgrade_moves() {
    let mut t = town();
    let before = t.clone();
    let mint = id_of(&t, Kind::GoldMine);
    let mut plan = Plan::home(&t);
    plan.put(mint, 40, 40).unwrap();
    plan.put(id_of(&t, Kind::Roost), 0, 40).unwrap();
    plan.apply(&mut t).unwrap();
    assert_eq!(t.get(mint).map(|b| (b.x, b.z)), Some((40, 40)));
    // Levels, timers, loot and everything a battle reads stay as they were.
    assert_eq!(without_places(&t), without_places(&before));
    let (b0, b1) = (before.get(mint).unwrap(), t.get(mint).unwrap());
    assert_eq!((b1.done_at, b1.started_at, b1.banked_milli, b1.level), (b0.done_at, b0.started_at, b0.banked_milli, b0.level));
    assert!(t.valid());
    // The battle's view of the base: the same pieces, only moved.
    let snap0: Vec<(Kind, u8)> = before.buildings.iter().map(|b| (b.kind, b.level)).collect();
    let snap1: Vec<(Kind, u8)> = t.buildings.iter().map(|b| (b.kind, b.level)).collect();
    assert_eq!(snap0, snap1);
}

#[test]
fn save_needs_an_empty_tray_and_the_same_village() {
    let mut t = town();
    let mut plan = Plan::home(&t);
    let keep = id_of(&t, Kind::TownHall);
    plan.store(keep).unwrap();
    let before = t.clone();
    assert!(plan.apply(&mut t).is_err());
    assert_eq!(t, before, "a refused save changes nothing");
    plan.undo();
    // A building bought (or a cloud copy adopted) since: edit again.
    let id = t.next_id;
    t.next_id += 1;
    t.buildings.push(Building { id, kind: Kind::GoldMine, level: 1, x: 0, z: 40, ..Building::default() });
    assert_eq!(plan.check(&t), Err("Your village changed: edit it again".into()));
}

#[test]
fn a_layout_missing_new_buildings_puts_them_in_storage_on_apply() {
    let mut t = town();
    let mut slot = Layout::of(&t, "War base");
    // Everything one step right in the slot... where it fits.
    for s in &mut slot.spots {
        s.1 = (s.1 + 1).min(39);
    }
    let mut ok = Plan::from_layout(&t, &slot, layout::Target::Home);
    // Pieces whose slot spot overlaps wait in storage: the plan stays valid.
    for p in ok.pieces.iter().filter(|p| p.at.is_some()) {
        let (x, z) = p.at.unwrap();
        assert!(ok.fits(p.id, x, z).is_ok());
    }
    while ok.tray_count() > 0 {
        let p = ok.tray().next().unwrap().clone();
        ok.take(p.kind, p.level).unwrap();
    }
    ok.apply(&mut t).unwrap();
    // A building bought after the slot was saved: missing, so it waits in storage.
    let slot = Layout::of(&t, "War base");
    let id = t.next_id;
    t.next_id += 1;
    t.buildings.push(Building { id, kind: Kind::Cannon, level: 1, x: 40, z: 2, ..Building::default() });
    assert!(t.valid());
    assert_eq!(slot.missing(&t), 1);
    let mut plan = Plan::from_layout(&t, &slot, layout::Target::Home);
    assert_eq!(plan.tray().map(|p| p.id).collect::<Vec<_>>(), vec![id]);
    assert!(plan.check(&t).is_err());
    plan.take(Kind::Cannon, 1).unwrap();
    plan.apply(&mut t).unwrap();
    assert!(t.valid());
}

#[test]
fn names_are_cleaned_and_slots_round_trip_through_the_save() {
    assert_eq!(clean_name("  War   base #1;:,.@|  "), "War base 1");
    assert_eq!(clean_name("abcdefghijklmnopqrstuvwxyz"), "abcdefghijklmnop");
    let mut t = town();
    t.layouts[0] = Layout::of(&t, "War base");
    t.layouts[2] = Layout { name: "Farming".into(), spots: Vec::new() };
    let text = t.encode();
    assert!(text.ends_with(&format!("#{}", encode_slots(&t.layouts))));
    assert!(!text.contains(' '), "no spaces in a save");
    let back = Town::decode(&text).expect("decodes");
    assert_eq!(back, t);
    assert_eq!(back.layouts[0].name, "War base");
    assert!(back.layouts[1].is_empty());
    assert_eq!(back.layouts[2].name, "Farming");
}

#[test]
fn a_saved_layout_play_cant_make_is_cleaned_on_load_never_refused() {
    let t = town();
    let keep = id_of(&t, Kind::TownHall);
    let mine = id_of(&t, Kind::GoldMine);
    let base = t.encode();
    let (head, _) = base.rsplit_once('#').unwrap();
    // A spot for no building, the Keep twice, one off the map, one overlapping,
    // one not a number, and a fourth slot.
    let sec = format!("Bad_one:999.1.1,{keep}.0.0,{keep}.5.5,{mine}.43.43,{mine}.1.1,x.y.z;;;Fourth:{keep}.9.9");
    let back = Town::decode(&format!("{head}#{sec}")).expect("a bad layout never makes a village unreadable");
    assert_eq!(back.layouts[0].name, "Bad one");
    assert_eq!(back.layouts[0].spots, vec![(keep, 0, 0)]);
    assert!(back.layouts.iter().skip(1).all(Layout::is_empty));
    // A layout section in a contract-22 save isn't one play could make.
    let old = base.replacen("#23,0#", "#22,0#", 1);
    assert_ne!(old, base);
    assert!(Town::decode(&old).is_none());
    assert!(Town::decode(head).is_none(), "contract 23 needs the section");
}

#[test]
fn a_contract_22_village_loads_with_three_empty_slots() {
    let t = town();
    let text = t.encode();
    let (head, _) = text.rsplit_once('#').unwrap();
    let v22 = head.replacen("#23,0#", "#22,0#", 1);
    assert_ne!(v22, head);
    let back = Town::decode(&v22).expect("a v22 save loads");
    assert!(back.layouts.iter().all(|l| *l == Layout::default()));
    assert_eq!(without_places(&back), without_places(&t));
    assert_eq!(back.buildings, t.buildings);
}

#[test]
fn spots_max_covers_every_building_a_village_can_own() {
    assert!(spots_max() >= Kind::Wall.max_count(MAX_LEVEL) + 1);
    assert!(spots_max() < 1000);
}

// ---- The world: Edit, drag, tray, Save ----

const VIEW: Vec2 = Vec2::new(1440.0, 810.0);

fn sim() -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(VIEW.x, VIEW.y);
    sim.run(1.0);
    sim.post("load 9000 ");
    sim.run(3000.0);
    sim
}

fn screen_of(sim: &Sim<Village>, x: i32, z: i32) -> Vec2 {
    let v = sim.world().resource::<CamView>();
    let mut best = None;
    for sy in (0..VIEW.y as i32).step_by(4) {
        for sx in (0..VIEW.x as i32).step_by(4) {
            let p = Vec2::new(sx as f32, sy as f32);
            if tile_at(VIEW, p, &v) == Some((x, z)) {
                best = Some(p);
            }
        }
    }
    best.expect("tile on screen")
}

fn send(sim: &mut Sim<Village>, phase: PointerPhase, at: Vec2) {
    let at_ms = sim.world().tick() as f64 * 1000.0 / f64::from(HZ);
    sim.input(InputEvent::Pointer { id: 1, phase, x: at.x, y: at.y, dx: 0.0, dy: 0.0, buttons: u32::from(phase != PointerPhase::Up), at_ms, player: 0 });
}

fn drag(sim: &mut Sim<Village>, from: Vec2, to: Vec2) {
    send(sim, PointerPhase::Down, from);
    sim.run(34.0);
    for i in 1..=10 {
        send(sim, PointerPhase::Move, from + (to - from) * (i as f32 / 10.0));
        sim.run(34.0);
    }
    send(sim, PointerPhase::Up, to);
    sim.run(300.0);
}

fn keep(sim: &Sim<Village>) -> Building {
    sim.world().resource::<Town>().buildings[0].clone()
}

fn plan(sim: &Sim<Village>) -> Option<Plan> {
    sim.world().resource::<Edit>().plan.clone()
}

#[test]
fn edit_drag_tray_and_save_in_the_world() {
    let mut sim = sim();
    let k = keep(&sim);
    sim.post("edit");
    sim.run(100.0);
    assert!(plan(&sim).is_some());
    assert!(sim.world().resource::<Shown>().grid_lines, "the grid shows");
    // Drag the Keep (no Move, no ✓): it lands where it is let go.
    let from = screen_of(&sim, k.x + 1, k.z + 1);
    let to = screen_of(&sim, k.x + 1 - 6, k.z + 1 - 6);
    drag(&mut sim, from, to);
    assert_eq!(plan(&sim).unwrap().piece(k.id).unwrap().at, Some((k.x - 6, k.z - 6)));
    assert_eq!(keep(&sim), k, "the village waits for Save");
    sim.run(1000.0);
    // Drawn where planned.
    let d = sim.world().resource::<Shown>().buildings.iter().find(|d| d.id == k.id).unwrap().clone();
    assert!((d.home.x + d.shift.x - (k.x as f32 - 6.0 + 2.0 - GRID as f32 / 2.0)).abs() < 0.2, "drawn at {}", d.home.x + d.shift.x);
    // Dropped over the tray: into storage, not drawn, Save greyed.
    let from = screen_of(&sim, k.x + 1 - 6, k.z + 1 - 6);
    drag(&mut sim, from, Vec2::new(VIEW.x / 2.0, VIEW.y - 20.0));
    let p = plan(&sim).unwrap();
    assert_eq!(p.piece(k.id).unwrap().at, None);
    assert!(!sim.world().resource::<Shown>().buildings.iter().any(|d| d.id == k.id));
    sim.post("edit save");
    sim.run(100.0);
    assert!(plan(&sim).is_some(), "Save refused with something in storage");
    assert_eq!(keep(&sim), k);
    // Out of the tray, then Save: the village takes the new places.
    sim.post(format!("edit take townhall {}", k.level));
    sim.run(100.0);
    let at = plan(&sim).unwrap().piece(k.id).unwrap().at.unwrap();
    sim.post("edit save");
    sim.run(100.0);
    assert!(plan(&sim).is_none());
    assert_eq!((keep(&sim).x, keep(&sim).z), at);
    // Cancel throws an edit away.
    sim.post("edit");
    sim.post("edit clear");
    sim.post("edit cancel");
    sim.run(100.0);
    assert!(plan(&sim).is_none());
    assert_eq!((keep(&sim).x, keep(&sim).z), at);
}

#[test]
fn layouts_copy_edit_and_apply_in_the_world() {
    let mut sim = sim();
    let k = keep(&sim);
    sim.post("layout copy 2");
    sim.post("layout name 2 War base");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Town>().layouts[1].name, "War base");
    // Editing the slot leaves the live base alone.
    sim.post("layout edit 2");
    sim.run(100.0);
    assert_eq!(plan(&sim).unwrap().target, layout::Target::Slot(1));
    let from = screen_of(&sim, k.x + 1, k.z + 1);
    let to = screen_of(&sim, k.x + 1 + 5, k.z + 1);
    drag(&mut sim, from, to);
    sim.post("edit save");
    sim.run(100.0);
    assert!(plan(&sim).is_none());
    assert_eq!(keep(&sim), k, "the live base is untouched");
    let slot = sim.world().resource::<Town>().layouts[1].clone();
    assert!(slot.spots.contains(&(k.id, k.x + 5, k.z)));
    // Apply: complete, so at once.
    sim.post("layout apply 2");
    sim.run(100.0);
    assert_eq!((keep(&sim).x, keep(&sim).z), (k.x + 5, k.z));
    // An empty slot can't be applied.
    sim.post("layout apply 3");
    // (Wave 4: toasts share one lane; this one waits for the last one's least time.)
    sim.run(1500.0);
    assert!(sim.world().resource::<Ui>().toast.contains("empty"));
    // The slots survive a save and a load.
    let text = sim.world().resource::<Town>().encode();
    assert_eq!(Town::decode(&text).unwrap().layouts[1], slot);
}
