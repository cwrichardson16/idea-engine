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

/// A short press at `at` (selects what is there).
fn tap(sim: &mut Sim<Village>, at: Vec2) {
    send(sim, PointerPhase::Down, at, 0.0);
    sim.run(34.0);
    send(sim, PointerPhase::Up, at, 0.0);
    sim.run(100.0);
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
    let (keep, mine) = (t.buildings[0].id, t.buildings[2].id);
    let (mx, mz) = (t.buildings[2].x, t.buildings[2].z);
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
    let mine = t.buildings[2].id;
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

// ---- The drag (owner's flow 2026-12-01: tap, Move, drag, ✓ or ✗) ----

/// Taps the building at tile (x, z) and presses Move.
fn start_moving(sim: &mut Sim<Village>, x: i32, z: i32) -> u32 {
    let at = screen_of(sim, x, z);
    tap(sim, at);
    let id = sim.world().resource::<Ui>().selected;
    assert_ne!(id, 0, "the tap selected a building");
    sim.post("lift");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().moving, id);
    id
}

fn shown(sim: &Sim<Village>, id: u32) -> village_logic::Drawn {
    sim.world().resource::<Shown>().buildings.iter().find(|d| d.id == id).unwrap().clone()
}

fn move_tile(sim: &Sim<Village>) -> (i32, i32) {
    let ui = sim.world().resource::<Ui>();
    (ui.move_x, ui.move_z)
}

#[test]
fn move_lifts_it_a_drag_carries_it_letting_go_keeps_it_floating_and_check_places_it() {
    let mut sim = sim();
    let k = keep(&sim);
    let s = k.kind.size();
    let id = start_moving(&mut sim, k.x + s / 2, k.z + s / 2);
    // Move lifts it at once, on a green footprint.
    sim.run(500.0);
    assert!(shown(&sim, id).shift.y > 0.3, "lifted: {:?}", shown(&sim, id).shift);
    assert!(sim.world().resource::<Shown>().pad_sig.ends_with("true"));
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
    // It followed the pointer between tiles, not in whole-tile jumps.
    assert!(shifts.iter().all(|s| s.y > 0.0), "carried buildings float: {shifts:?}");
    let between = shifts.iter().filter(|s| s.x.fract().abs() > 0.05 && s.x.fract().abs() < 0.95).count();
    assert!(between >= 4, "only {between} of the carried positions fell between tiles: {shifts:?}");
    assert!(pads >= 10, "a green footprint showed while carrying ({pads})");
    assert_eq!(pan(&sim), pan0, "the camera held still");
    // Letting go dropped nothing: the village is unchanged and it still floats there.
    assert_eq!(keep(&sim), k);
    assert_eq!(move_tile(&sim), (k.x - 6, k.z - 6));
    assert!(shown(&sim, id).shift.y > 0.3);
    // ✓ places it.
    sim.post("place");
    sim.run(100.0);
    // The camera holds still after the drop (zoom too, for 2 s), so the
    // building stays under the finger.
    let zoom = sim.world().resource::<CamView>().zoom;
    let pan1 = pan(&sim);
    sim.run(2000.0);
    assert_eq!(sim.world().resource::<CamView>().zoom, zoom, "the zoom held still for 2 s after ✓");
    assert_eq!(pan(&sim), pan1);
    let after = keep(&sim);
    assert_eq!((after.x, after.z), (k.x - 6, k.z - 6));
    assert_eq!(sim.world().resource::<Ui>().moving, 0);
    assert_eq!(sim.world().resource::<Ui>().selected, k.id);
    let d = shown(&sim, id);
    let (cx, cz) = (after.x as f32 + s as f32 / 2.0 - GRID as f32 / 2.0, after.z as f32 + s as f32 / 2.0 - GRID as f32 / 2.0);
    assert!((d.home.x + d.shift.x - cx).abs() < 0.02 && (d.home.y + d.shift.z - cz).abs() < 0.02 && d.shift.y.abs() < 0.02, "{:?}", d.shift);
    assert!(sim.world().resource::<Shown>().pad.is_empty());
    let back = Town::decode(&sim.world().resource::<Town>().encode()).unwrap();
    assert_eq!((back.buildings[0].x, back.buildings[0].z), (k.x - 6, k.z - 6));
}

#[test]
fn cross_puts_it_back_and_changes_nothing() {
    let mut sim = sim();
    let k = keep(&sim);
    let id = start_moving(&mut sim, k.x + 1, k.z + 1);
    let from = screen_of(&sim, k.x + 1, k.z + 1);
    drag(&mut sim, from, from + Vec2::new(-150.0, 0.0), 8, |_| {});
    assert_ne!(move_tile(&sim), (k.x, k.z));
    sim.post("cancel");
    sim.run(2000.0);
    assert_eq!(keep(&sim), k);
    let ui = sim.world().resource::<Ui>();
    assert_eq!((ui.moving, ui.selected), (0, id), "back, and still selected");
    drop(ui);
    assert!(shown(&sim, id).shift.length() < 0.02, "back on its tile");
}

#[test]
fn on_a_blocked_tile_it_floats_red_check_is_refused_and_nothing_changes() {
    let mut sim = sim();
    let mut t = Town::bare();
    t.place(Kind::GoldMine, 8, 13, 0).unwrap();
    sim.world_mut().insert_resource(t);
    sim.run(200.0);
    let before = sim.world().resource::<Town>().clone();
    let (k, mine) = (before.buildings[0].clone(), before.buildings[2].clone());
    start_moving(&mut sim, k.x + 1, k.z + 1);
    let from = screen_of(&sim, k.x + 1, k.z + 1);
    let to = screen_of(&sim, mine.x + 1, mine.z + 1);
    let mut red = 0;
    drag(&mut sim, from, to, 10, |sim| {
        red += usize::from(sim.world().resource::<Shown>().pad_sig.ends_with("false"));
    });
    assert!(red > 0, "the footprint turned red over the mine");
    assert!(sim.world().resource::<Shown>().pad_sig.ends_with("false"), "still red after letting go");
    assert!(!sim.world().resource::<Shown>().hud.place_reason.is_empty(), "✓ is greyed with a reason");
    sim.post("place");
    sim.run(100.0);
    assert_eq!(*sim.world().resource::<Town>(), before);
    assert!(sim.world().resource::<Ui>().toast.starts_with("Can't go there"));
    assert_ne!(sim.world().resource::<Ui>().moving, 0, "still moving");
}

#[test]
fn a_short_press_on_a_building_selects_it_and_moves_nothing() {
    let mut sim = sim();
    let k = keep(&sim);
    let at = screen_of(&sim, k.x + 1, k.z + 1);
    drag(&mut sim, at, at + Vec2::new(4.0, 3.0), 2, |_| {});
    assert_eq!(sim.world().resource::<Ui>().selected, k.id);
    assert_eq!(sim.world().resource::<Ui>().moving, 0);
    assert_eq!(keep(&sim), k);
}

#[test]
fn a_drag_on_a_building_not_being_moved_pans_the_camera_and_moves_nothing() {
    let mut sim = sim();
    let k = keep(&sim);
    let from = screen_of(&sim, k.x + 1, k.z + 1);
    // Unselected, then selected (but Move not pressed): both pan.
    for round in 0..2 {
        if round == 1 {
            tap(&mut sim, from);
            assert_eq!(sim.world().resource::<Ui>().selected, k.id);
        }
        let pan0 = pan(&sim);
        drag(&mut sim, from, from + Vec2::new(-120.0, -40.0), 8, |sim| {
            assert!(sim.world().resource::<Lift>().pointer.is_none(), "nothing lifted");
        });
        assert_ne!(pan(&sim), pan0, "the camera panned");
        assert_eq!(keep(&sim), k);
        // Back where it was, for the next round.
        let mut v = sim.world_mut().resource_mut::<CamView>();
        v.pan_x = pan0.0;
        v.pan_z = pan0.1;
        drop(v);
        sim.run(100.0);
    }
}

#[test]
fn a_drag_on_empty_ground_still_pans_and_moves_nothing() {
    let mut sim = sim();
    let k = keep(&sim);
    let from = screen_of(&sim, 3 + V7_SHIFT, 3 + V7_SHIFT);
    let pan0 = pan(&sim);
    drag(&mut sim, from, from + Vec2::new(120.0, 60.0), 8, |_| {});
    assert_ne!(pan(&sim), pan0);
    assert_eq!(keep(&sim), k);
}

#[test]
fn a_second_finger_cancels_the_carry_without_dropping_it() {
    let mut sim = sim();
    let k = keep(&sim);
    start_moving(&mut sim, k.x + 1, k.z + 1);
    let from = screen_of(&sim, k.x + 1, k.z + 1);
    send(&mut sim, PointerPhase::Down, from, 0.0);
    sim.run(34.0);
    for i in 1..=4 {
        send(&mut sim, PointerPhase::Move, from + Vec2::new(-30.0 * i as f32, 0.0), 0.0);
        sim.run(34.0);
    }
    assert_ne!(move_tile(&sim), (k.x, k.z), "it was carried");
    let other = screen_of(&sim, 3 + V7_SHIFT, 3 + V7_SHIFT);
    send_id(&mut sim, 2, PointerPhase::Down, other);
    sim.run(34.0);
    assert!(sim.world().resource::<Lift>().pointer.is_none(), "the carry ended");
    assert_eq!(move_tile(&sim), (k.x, k.z), "back where it was pressed");
    // Both fingers move and lift: still nothing placed or carried.
    send_id(&mut sim, 2, PointerPhase::Move, other + Vec2::new(80.0, 40.0));
    send(&mut sim, PointerPhase::Move, from + Vec2::new(-200.0, -20.0), 0.0);
    sim.run(34.0);
    send_id(&mut sim, 2, PointerPhase::Up, other + Vec2::new(80.0, 40.0));
    send(&mut sim, PointerPhase::Up, from + Vec2::new(-200.0, -20.0), 0.0);
    sim.run(300.0);
    assert_eq!(keep(&sim), k);
    assert_eq!(move_tile(&sim), (k.x, k.z));
    assert!(sim.world().resource::<Lift>().pointer.is_none());
}

#[test]
fn a_cancelled_touch_or_lost_focus_mid_carry_changes_nothing() {
    for lose_focus in [false, true] {
        let mut sim = sim();
        let k = keep(&sim);
        start_moving(&mut sim, k.x + 1, k.z + 1);
        let before = sim.world().resource::<Town>().clone();
        let from = screen_of(&sim, k.x + 1, k.z + 1);
        send(&mut sim, PointerPhase::Down, from, 0.0);
        sim.run(34.0);
        for i in 1..=4 {
            send(&mut sim, PointerPhase::Move, from + Vec2::new(-30.0 * i as f32, 0.0), 0.0);
            sim.run(34.0);
        }
        assert!(sim.world().resource::<Lift>().lifted);
        if lose_focus {
            let at_ms = now(&sim);
            sim.input(InputEvent::Blur { at_ms, player: 0 });
        } else {
            send(&mut sim, PointerPhase::Cancel, from + Vec2::new(-150.0, 0.0), 0.0);
        }
        sim.run(300.0);
        assert!(sim.world().resource::<Lift>().pointer.is_none(), "focus lost {lose_focus}");
        assert_eq!(*sim.world().resource::<Town>(), before);
        assert_eq!(move_tile(&sim), (k.x, k.z), "back where it was pressed (focus lost {lose_focus})");
    }
}

#[test]
fn a_village_adopted_mid_carry_ends_the_carry() {
    let mut sim = sim();
    let k = keep(&sim);
    start_moving(&mut sim, k.x + 1, k.z + 1);
    let from = screen_of(&sim, k.x + 1, k.z + 1);
    send(&mut sim, PointerPhase::Down, from, 0.0);
    sim.run(34.0);
    send(&mut sim, PointerPhase::Move, from + Vec2::new(-60.0, 0.0), 0.0);
    sim.run(34.0);
    assert!(sim.world().resource::<Lift>().pointer.is_some());
    // The cloud's copy arrives (what `adopt` does: load it).
    let cloud = town_with_mine();
    sim.post(format!("load 9000 v2|200|{}@9000", cloud.encode()));
    sim.run(34.0);
    assert!(sim.world().resource::<Lift>().pointer.is_none());
    assert_eq!(sim.world().resource::<Ui>().moving, 0);
    // The finger goes on and lets go: the adopted village is untouched.
    send(&mut sim, PointerPhase::Move, from + Vec2::new(-160.0, 0.0), 0.0);
    sim.run(34.0);
    send(&mut sim, PointerPhase::Up, from + Vec2::new(-160.0, 0.0), 0.0);
    sim.run(300.0);
    assert_eq!(sim.world().resource::<Town>().buildings, cloud.buildings);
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
    let to = screen_of(&sim, 4 + V7_SHIFT, 20 + V7_SHIFT);
    drag(&mut sim, from, to, 10, |_| {});
    let (nx, nz) = {
        let ui = sim.world().resource::<Ui>();
        (ui.ghost_x, ui.ghost_z)
    };
    assert_ne!((nx, nz), (gx, gz));
    let (wx, wz) = (3 + V7_SHIFT, 19 + V7_SHIFT);
    assert!((nx - wx).abs() <= 1 && (nz - wz).abs() <= 1, "landed near ({wx}, {wz}): {nx},{nz}");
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
    t.army = vec![8, 0, 0, 0, 0];
    sim.world_mut().insert_resource(t);
    sim.run(100.0);
    let before = sim.world().resource::<Town>().buildings.clone();
    command(sim.world_mut(), "attack 0");
    assert!(fight::active(sim.world()));
    let id = before[0].id;
    command(sim.world_mut(), &format!("move {id} 2 20"));
    let from = screen_of(&sim, 15 + V7_SHIFT, 15 + V7_SHIFT);
    drag(&mut sim, from, from + Vec2::new(-200.0, 0.0), 8, |_| {});
    assert!(sim.world().resource::<Lift>().pointer.is_none());
    assert_eq!(sim.world().resource::<Town>().buildings, before);
}
