//! ROADMAP step 5: moving buildings. The rules (economy) and the press-and-drag
//! a finger or the mouse does (a world fed real pointer events).
use exact_game::*;
use village_logic::economy::*;
use village_logic::*;

const VIEW: Vec2 = Vec2::new(1440.0, 810.0);

/// The bare village (Keep only, 500/500) in a world with a canvas.
fn sim() -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(VIEW.x, VIEW.y);
    sim.run(1.0);
    sim.world_mut().insert_resource(Town::bare());
    // Settle the camera on the bare village's own zoom.
    sim.run(3000.0);
    sim
}

/// A screen point over tile (x, z) for the camera now.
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

/// The host clock now: events stamped later would wait for it.
fn now(sim: &Sim<Village>) -> f64 {
    sim.world().tick() as f64 * 1000.0 / f64::from(HZ)
}

fn send(sim: &mut Sim<Village>, phase: PointerPhase, at: Vec2, _t: f64) {
    send_id(sim, 1, phase, at);
}

fn send_id(sim: &mut Sim<Village>, id: u64, phase: PointerPhase, at: Vec2) {
    let at_ms = now(sim);
    sim.input(InputEvent::Pointer {
        id, phase, x: at.x, y: at.y, dx: 0.0, dy: 0.0, buttons: u32::from(id == 1 && phase != PointerPhase::Up), at_ms, player: 0,
    });
}

/// Presses at `from`, moves to `to` over `steps` ticks, and lets go; calls
/// `during` at each step while the pointer is down.
fn drag(sim: &mut Sim<Village>, from: Vec2, to: Vec2, steps: u32, mut during: impl FnMut(&Sim<Village>)) {
    let mut t = 5000.0;
    send(sim, PointerPhase::Down, from, t);
    sim.run(34.0);
    for i in 1..=steps {
        t += 34.0;
        send(sim, PointerPhase::Move, from + (to - from) * (i as f32 / steps as f32), t);
        sim.run(34.0);
        during(sim);
    }
    t += 34.0;
    send(sim, PointerPhase::Up, to, t);
    sim.run(600.0);
}

fn keep(sim: &Sim<Village>) -> Building {
    sim.world().resource::<Town>().buildings[0].clone()
}

fn pan(sim: &Sim<Village>) -> (f32, f32) {
    let v = sim.world().resource::<CamView>();
    (v.pan_x, v.pan_z)
}

// ---- The rules ----

#[test]
fn a_move_to_a_free_tile_succeeds() {
    let mut t = Town::bare();
    let id = t.buildings[0].id;
    t.move_to(id, 2, 3).unwrap();
    let b = t.get(id).unwrap();
    assert_eq!((b.x, b.z), (2, 3));
    // Overlapping its own old footprint is fine: only others are in the way.
    t.move_to(id, 3, 3).unwrap();
    assert_eq!(t.get(id).map(|b| (b.x, b.z)), Some((3, 3)));
}

#[test]
fn a_move_onto_a_building_or_off_the_edge_is_refused_and_changes_nothing() {
    let mut t = town_with_mine();
    let before = t.clone();
    let (keep, mine) = (t.buildings[0].id, t.buildings[1].id);
    let (mx, mz) = (t.buildings[1].x, t.buildings[1].z);
    assert_eq!(t.move_to(keep, mx, mz), Err("Something is in the way".into()));
    assert_eq!(t.move_to(mine, -1, 0), Err("Off the edge".into()));
    assert_eq!(t.move_to(mine, GRID - 1, 0), Err("Off the edge".into()));
    assert_eq!(t.move_to(99, 0, 0), Err("No such building".into()));
    assert_eq!(t, before);
}

fn town_with_mine() -> Town {
    let mut t = Town::bare();
    t.place(Kind::GoldMine, 0, 0, 0).unwrap();
    t
}

#[test]
fn a_moved_building_keeps_its_place_through_the_save() {
    let mut t = town_with_mine();
    let mine = t.buildings[1].id;
    t.move_to(mine, 20, 4).unwrap();
    let back = Town::decode(&t.encode()).expect("decodes");
    assert_eq!(back.get(mine).map(|b| (b.x, b.z)), Some((20, 4)));
    assert_eq!(back, t);
}

#[test]
fn a_building_mid_upgrade_keeps_its_timer_after_a_move() {
    // The Keep (a mine can't outgrow it), upgraded and then moved mid-build.
    let mut t = Town::bare();
    let mine = t.buildings[0].id;
    t.gold = t.caps().0;
    t.elixir = t.caps().1;
    t.upgrade(mine, 60_000).unwrap();
    let before = t.get(mine).unwrap().clone();
    assert!(before.busy());
    t.move_to(mine, 2, 22).unwrap();
    let after = t.get(mine).unwrap().clone();
    assert_eq!((after.done_at, after.started_at, after.level, after.banked_milli, after.mark),
        (before.done_at, before.started_at, before.level, before.banked_milli, before.mark));
    // And it still finishes on time, where it now stands.
    t.settle(before.done_at);
    let done = t.get(mine).unwrap();
    assert_eq!((done.level, done.busy(), done.x, done.z), (before.level + 1, false, 2, 22));
}

// ---- The drag ----

#[test]
fn dragging_a_building_carries_it_smoothly_and_drops_it_on_a_free_tile() {
    let mut sim = sim();
    let k = keep(&sim);
    let s = k.kind.size();
    let from = screen_of(&sim, k.x + s / 2, k.z + s / 2);
    let to = screen_of(&sim, k.x + s / 2 - 6, k.z + s / 2 - 6);
    let pan0 = pan(&sim);
    let mut shifts = Vec::new();
    let mut pads = 0;
    drag(&mut sim, from, to, 12, |sim| {
        let shown = sim.world().resource::<Shown>();
        let d = shown.buildings.iter().find(|d| d.id == k.id).unwrap();
        shifts.push(d.shift);
        pads += usize::from(!shown.pad.is_empty() && shown.pad_sig.ends_with("true"));
    });
    // It lifted and followed the pointer between tiles, not in whole-tile jumps.
    assert!(shifts.iter().all(|s| s.y > 0.0), "carried buildings float: {shifts:?}");
    let between = shifts.iter().filter(|s| s.x.fract().abs() > 0.05 && s.x.fract().abs() < 0.95).count();
    assert!(between >= 4, "only {between} of the carried positions fell between tiles: {shifts:?}");
    assert!(pads >= 10, "a green footprint showed while carrying ({pads})");
    // Dropped six tiles up and left, the camera unmoved and nothing selected.
    let after = keep(&sim);
    assert_eq!((after.x, after.z), (k.x - 6, k.z - 6));
    assert_eq!(pan(&sim), pan0);
    assert_eq!(sim.world().resource::<Ui>().selected, 0);
    // The camera holds still after the drop, so the building stays under the finger.
    let zoom = sim.world().resource::<CamView>().zoom;
    sim.run(2000.0);
    assert_eq!(sim.world().resource::<CamView>().zoom, zoom);
    // Landed: the parts settle onto the new tile and the footprint goes.
    let shown = sim.world().resource::<Shown>();
    let d = shown.buildings.iter().find(|d| d.id == k.id).unwrap();
    let (cx, cz) = (after.x as f32 + s as f32 / 2.0 - GRID as f32 / 2.0, after.z as f32 + s as f32 / 2.0 - GRID as f32 / 2.0);
    assert!((d.home.x + d.shift.x - cx).abs() < 0.02 && (d.home.y + d.shift.z - cz).abs() < 0.02 && d.shift.y.abs() < 0.02);
    assert!(shown.pad.is_empty());
    drop(shown);
    // And the save the world writes carries the new place.
    let back = Town::decode(&sim.world().resource::<Town>().encode()).unwrap();
    assert_eq!((back.buildings[0].x, back.buildings[0].z), (k.x - 6, k.z - 6));
}

#[test]
fn dropping_on_a_blocked_tile_goes_back_and_changes_nothing() {
    let mut sim = sim();
    let mut t = Town::bare();
    t.place(Kind::GoldMine, 8, 13, 0).unwrap();
    sim.world_mut().insert_resource(t);
    sim.run(200.0);
    let before = sim.world().resource::<Town>().clone();
    let (k, mine) = (before.buildings[0].clone(), before.buildings[1].clone());
    let from = screen_of(&sim, k.x + 1, k.z + 1);
    // Onto the mine (the Keep's top-left one tile into it).
    let to = screen_of(&sim, mine.x + 1, mine.z + 1);
    let mut red = 0;
    drag(&mut sim, from, to, 10, |sim| {
        red += usize::from(sim.world().resource::<Shown>().pad_sig.ends_with("false"));
    });
    assert!(red > 0, "the footprint turned red over the mine");
    assert_eq!(*sim.world().resource::<Town>(), before);
    assert!(sim.world().resource::<Ui>().toast.starts_with("Can't go there"));
    // It slid back home.
    let shown = sim.world().resource::<Shown>();
    let d = shown.buildings.iter().find(|d| d.id == k.id).unwrap();
    assert!(d.shift.length() < 0.02, "back on its tile: {:?}", d.shift);
}

#[test]
fn a_short_press_on_a_building_selects_it_and_moves_nothing() {
    let mut sim = sim();
    let k = keep(&sim);
    let at = screen_of(&sim, k.x + 1, k.z + 1);
    drag(&mut sim, at, at + Vec2::new(4.0, 3.0), 2, |_| {});
    assert_eq!(sim.world().resource::<Ui>().selected, k.id);
    assert_eq!(keep(&sim), k);
}

#[test]
fn a_drag_on_empty_ground_still_pans_and_moves_nothing() {
    let mut sim = sim();
    let k = keep(&sim);
    let from = screen_of(&sim, 3, 3);
    let pan0 = pan(&sim);
    drag(&mut sim, from, from + Vec2::new(120.0, 60.0), 8, |_| {});
    assert_ne!(pan(&sim), pan0);
    assert_eq!(keep(&sim), k);
}

#[test]
fn a_second_finger_never_pans_while_a_building_is_carried() {
    let mut sim = sim();
    let k = keep(&sim);
    let from = screen_of(&sim, k.x + 1, k.z + 1);
    let pan0 = pan(&sim);
    send(&mut sim, PointerPhase::Down, from, 5000.0);
    sim.run(34.0);
    send(&mut sim, PointerPhase::Move, from + Vec2::new(-40.0, 0.0), 5034.0);
    sim.run(34.0);
    let other = screen_of(&sim, 3, 3);
    send_id(&mut sim, 2, PointerPhase::Down, other);
    sim.run(34.0);
    send_id(&mut sim, 2, PointerPhase::Move, other + Vec2::new(150.0, 80.0));
    sim.run(34.0);
    assert_eq!(pan(&sim), pan0);
    assert_eq!(sim.world().resource::<Lift>().pointer, Some(1));
}

#[test]
fn a_new_building_from_the_shop_is_dragged_into_place() {
    let mut sim = sim();
    sim.post("buy goldmine");
    sim.run(100.0);
    let (gx, gz) = {
        let ui = sim.world().resource::<Ui>();
        (ui.ghost_x, ui.ghost_z)
    };
    let from = screen_of(&sim, gx + 1, gz + 1);
    let to = screen_of(&sim, 4, 20);
    drag(&mut sim, from, to, 10, |_| {});
    let (nx, nz) = {
        let ui = sim.world().resource::<Ui>();
        (ui.ghost_x, ui.ghost_z)
    };
    assert_ne!((nx, nz), (gx, gz));
    assert!((nx - 3).abs() <= 1 && (nz - 19).abs() <= 1, "landed near (3, 19): {nx},{nz}");
    sim.post("place");
    sim.run(100.0);
    let town = sim.world().resource::<Town>();
    assert_eq!(town.buildings.last().map(|b| (b.kind, b.x, b.z)), Some((Kind::GoldMine, nx, nz)));
}

#[test]
fn a_raid_moves_nothing() {
    let mut sim = sim();
    let mut t = Town::bare();
    let b = t.place(Kind::Barracks, 0, 0, 0).unwrap();
    t.skip(b, 0, Pay::Gems).unwrap();
    let c = t.place(Kind::ArmyCamp, 5, 0, 0).unwrap();
    t.skip(c, 0, Pay::Gems).unwrap();
    t.army = vec![8, 0, 0];
    sim.world_mut().insert_resource(t);
    sim.run(100.0);
    let before = sim.world().resource::<Town>().buildings.clone();
    command(sim.world_mut(), "attack 0");
    assert!(fight::active(sim.world()));
    let id = before[0].id;
    command(sim.world_mut(), &format!("move {id} 2 20"));
    let from = screen_of(&sim, 15, 15);
    drag(&mut sim, from, from + Vec2::new(-200.0, 0.0), 8, |_| {});
    assert!(sim.world().resource::<Lift>().pointer.is_none());
    assert_eq!(sim.world().resource::<Town>().buildings, before);
}
