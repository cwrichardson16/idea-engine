//! QA wave 4: toasts wait under the chest moment.
use exact_game::*;
use village_logic::*;

fn new_sim() -> Sim<Village> {
    exact_game::sim_with_art!(Options::default()).unwrap()
}

fn toast_now(sim: &Sim<Village>) -> String {
    let w = sim.world();
    hud(w, now_ms(w), String::new()).toast
}

#[test]
fn a_toast_said_under_the_chest_waits_and_then_shows_in_full() {
    let mut sim = new_sim();
    sim.run(100.0);
    chest_moment(sim.world_mut(), true);
    toast(sim.world_mut(), "+18 Knowledge from Anki");
    assert_eq!(toast_now(&sim), "", "hidden while the chest shows");
    // Longer than a toast lasts: it still waits.
    sim.run(5000.0);
    assert_eq!(toast_now(&sim), "");
    sim.post("chest done");
    sim.run(100.0);
    assert_eq!(toast_now(&sim), "+18 Knowledge from Anki");
    sim.run(3000.0);
    assert_eq!(toast_now(&sim), "", "then it goes as usual");
}

#[test]
fn a_toast_showing_when_the_chest_opens_waits_too() {
    let mut sim = new_sim();
    sim.run(100.0);
    toast(sim.world_mut(), "Built");
    assert_eq!(toast_now(&sim), "Built");
    chest_moment(sim.world_mut(), true);
    assert_eq!(toast_now(&sim), "");
    sim.run(4000.0);
    sim.post("chest done");
    sim.run(100.0);
    assert_eq!(toast_now(&sim), "Built");
}

#[test]
fn without_a_chest_toasts_are_unchanged() {
    let mut sim = new_sim();
    sim.run(100.0);
    toast(sim.world_mut(), "Hello");
    assert_eq!(toast_now(&sim), "Hello");
    sim.run(3000.0);
    assert_eq!(toast_now(&sim), "");
    sim.post("chest done");
    sim.run(100.0);
    assert_eq!(toast_now(&sim), "", "no chest, nothing held");
}
