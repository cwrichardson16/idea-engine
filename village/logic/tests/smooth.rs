//! ROADMAP step 5.2: smooth + fits the phone. The scenery stays inside a
//! budget (only what some camera can see), a drag hands the renderer a
//! finger-locked `PointerPan`, a flick glides and stops, two fingers pinch
//! about their midpoint, and the frame cap rests at 30.
use exact_game::*;
use village_logic::*;

const VIEW: Vec2 = Vec2::new(1440.0, 810.0);

fn sim() -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(VIEW.x, VIEW.y);
    sim.run(1.0);
    sim.run(3000.0);
    sim
}

fn now(sim: &Sim<Village>) -> f64 {
    sim.world().tick() as f64 * 1000.0 / f64::from(HZ)
}

fn send(sim: &mut Sim<Village>, id: u64, phase: PointerPhase, at: Vec2) {
    let at_ms = now(sim);
    sim.input(InputEvent::Pointer {
        id, phase, x: at.x, y: at.y, dx: 0.0, dy: 0.0, buttons: u32::from(phase != PointerPhase::Up), at_ms, player: 0,
    });
}

fn pan(sim: &Sim<Village>) -> Vec2 {
    let v = sim.world().resource::<CamView>();
    Vec2::new(v.pan_x, v.pan_z)
}

#[test]
fn the_scenery_keeps_to_its_budget() {
    let sim = sim();
    let (mut trees, mut all) = (0, 0);
    for (_, m) in sim.world().query::<&Mesh>().iter() {
        all += 1;
        if matches!(m, Mesh::Asset(name) if name.starts_with("tree_")) {
            trees += 1;
        }
    }
    eprintln!("scenery: {trees} trees, {all} objects");
    // Before step 5.2: 1,774 trees and 4,607 objects drawn.
    assert!(trees < 900, "{trees} trees");
    assert!(all < 2300, "{all} objects");
}

#[test]
fn a_drag_hands_the_renderer_the_finger_and_ends_with_the_ground_under_it() {
    let mut sim = sim();
    let start = Vec2::new(300.0, 300.0);
    let g0 = ground_at(VIEW, start, &sim.world().resource::<CamView>()).unwrap();
    send(&mut sim, 1, PointerPhase::Down, start);
    sim.run(34.0);
    let mut at = start;
    for _ in 0..6 {
        at += Vec2::new(20.0, 8.0);
        send(&mut sim, 1, PointerPhase::Move, at);
        sim.run(34.0);
        let v = sim.world().resource::<CamView>();
        let pp = pointer_pan(&v).expect("a PointerPan while dragging");
        assert_eq!(pp.pointer, 1);
        assert_eq!(pp.position, at);
        // The mapping moves the camera the way the tick does: the ground
        // under the finger stays put to within a few centimetres a point.
        let after = ground_at(VIEW, at + Vec2::new(10.0, 0.0), &CamView {
            pan_x: v.pan_x + pp.translation(Vec2::new(10.0, 0.0)).x,
            pan_z: v.pan_z + pp.translation(Vec2::new(10.0, 0.0)).z,
            ..v.clone()
        })
        .unwrap();
        let here = ground_at(VIEW, at, &v).unwrap();
        assert!((after - here).length() < 0.05, "{}", (after - here).length());
        assert!(v.active);
    }
    // Held still for a tick: no motion handed on.
    sim.run(100.0);
    let d = pointer_pan(&sim.world().resource::<CamView>()).unwrap().delta;
    assert_eq!(d, Vec2::ZERO);
    send(&mut sim, 1, PointerPhase::Up, at);
    sim.run(34.0);
    let g1 = ground_at(VIEW, at, &sim.world().resource::<CamView>()).unwrap();
    assert!((g1 - g0).length() < 0.05, "the ground slipped {}", (g1 - g0).length());
    // Held still before letting go: no glide.
    let p = pan(&sim);
    sim.run(1000.0);
    assert_eq!(pan(&sim), p);
    assert!(pointer_pan(&sim.world().resource::<CamView>()).is_none());
}

#[test]
fn a_flick_glides_on_and_slows_to_a_stop_in_about_a_second() {
    let mut sim = sim();
    let mut at = Vec2::new(500.0, 400.0);
    send(&mut sim, 1, PointerPhase::Down, at);
    sim.run(34.0);
    for _ in 0..5 {
        at += Vec2::new(30.0, 0.0);
        send(&mut sim, 1, PointerPhase::Move, at);
        sim.run(34.0);
    }
    send(&mut sim, 1, PointerPhase::Up, at);
    sim.run(34.0);
    let released = pan(&sim);
    assert!(sim.world().resource::<CamView>().vel.length() > 1.0, "it glides");
    sim.run(300.0);
    let mid = pan(&sim);
    sim.run(1500.0);
    let end = pan(&sim);
    assert!((mid - released).length() > 0.3, "it moved on after the finger left");
    assert_eq!(sim.world().resource::<CamView>().vel, Vec2::ZERO, "it stopped");
    // It slowed: the first 0.3 s covered more than the rest.
    assert!((mid - released).length() > (end - mid).length());
    // A touch stops a glide at once.
    let mut sim2 = sim;
    send(&mut sim2, 1, PointerPhase::Down, at);
    sim2.run(34.0);
    assert_eq!(sim2.world().resource::<CamView>().vel, Vec2::ZERO);
}

#[test]
fn two_fingers_pinch_zoom_about_their_midpoint_and_are_not_taps() {
    let mut sim = sim();
    let (a, b) = (Vec2::new(600.0, 400.0), Vec2::new(840.0, 400.0));
    let mid = (a + b) / 2.0;
    let g = ground_at(VIEW, mid, &sim.world().resource::<CamView>()).unwrap();
    let zoom0 = sim.world().resource::<CamView>().zoom;
    send(&mut sim, 1, PointerPhase::Down, a);
    send(&mut sim, 2, PointerPhase::Down, b);
    sim.run(34.0);
    for i in 1..=5 {
        let k = i as f32 * 12.0;
        send(&mut sim, 1, PointerPhase::Move, a - Vec2::new(k, 0.0));
        send(&mut sim, 2, PointerPhase::Move, b + Vec2::new(k, 0.0));
        sim.run(34.0);
    }
    let v = sim.world().resource::<CamView>();
    assert!(v.zoom < zoom0 * 0.85, "spreading the fingers zooms in: {} -> {}", zoom0, v.zoom);
    let now = ground_at(VIEW, mid, &v).unwrap();
    assert!((now - g).length() < 0.1, "the midpoint's ground stays put: {}", (now - g).length());
    drop(v);
    let selected = sim.world().resource::<Ui>().selected;
    send(&mut sim, 1, PointerPhase::Up, a - Vec2::new(60.0, 0.0));
    sim.run(34.0);
    // The finger left down pans from where it is, without a jump.
    let p = pan(&sim);
    send(&mut sim, 2, PointerPhase::Move, b + Vec2::new(64.0, 0.0));
    sim.run(34.0);
    assert!((pan(&sim) - p).length() < 0.5, "no jump: {}", (pan(&sim) - p).length());
    send(&mut sim, 2, PointerPhase::Up, b + Vec2::new(64.0, 0.0));
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().selected, selected, "no tap");
}

#[test]
fn the_frame_cap_is_60_while_moving_and_30_at_rest() {
    let mut sim = sim();
    sim.run(2000.0);
    assert_eq!(Village::max_fps(sim.world(), &Options::default()), 30);
    send(&mut sim, 1, PointerPhase::Down, Vec2::new(500.0, 400.0));
    sim.run(34.0);
    assert_eq!(Village::max_fps(sim.world(), &Options::default()), 60);
}

#[test]
fn the_world_is_drawn_at_most_one_and_a_half_pixels_a_point() {
    let at = |dpr: f32| Village::render_scale(&Options { dpr, ..Options::default() });
    assert_eq!(at(3.0), 0.5);
    assert_eq!(at(2.0), 0.75);
    assert_eq!(at(1.0), 1.0);
    assert_eq!(at(0.0), AUTO_RENDER_SCALE);
}
