//! M-03: once this device's village moved to another device (a restore code), play
//! here stops: nothing changes the village (it could never be saved), the HUD says
//! `moved` so the page shows its blocking card, and a restore code still works.

use exact_game::*;
use village_logic::cloud::{Cloud, Step};
use village_logic::economy::*;
use village_logic::*;

fn new_sim() -> Sim<Village> {
    exact_game::sim_with_art!(Options::default()).unwrap()
}

fn net(sim: &mut Sim<Village>, line: &str) {
    sim.bind(
        &[Value::Number(7.0), Value::Bool(false), Value::Bool(false), Value::Number(1_795_850_000_000.0), Value::str(line)],
        None,
    )
    .unwrap();
    sim.run(100.0);
}

fn ask(sim: &Sim<Village>) -> String {
    sim.world().resource::<Cloud>().ask.clone()
}

/// A device whose sign-in no longer works: its village moved away.
fn moved() -> Sim<Village> {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("devmode on");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    assert!(ask(&sim).starts_with("1\tsignin"), "{:?}", ask(&sim));
    net(&mut sim, "1\tauth");
    assert_eq!(sim.world().resource::<Cloud>().step, Step::Moved);
    sim
}

#[test]
fn a_moved_village_takes_no_play() {
    let mut sim = moved();
    assert!(moved_away(sim.world()));
    let before = sim.world().resource::<Town>().encode();
    for cmd in ["review", "collectall", "buy goldmine", "tap 20 20", "attack 1", "anki link", "study open"] {
        sim.post(cmd);
        sim.run(200.0);
    }
    let town = sim.world().resource::<Town>();
    assert_eq!(town.knowledge, 0, "a dev review still paid");
    assert_eq!(town.encode(), before, "the village changed after it moved away");
    assert!(!sim.world().resource::<Cloud>().anki_watch);
}

#[test]
fn a_restore_code_still_works_from_the_moved_card() {
    let mut sim = moved();
    sim.post("restore ABCD2345");
    sim.run(200.0);
    assert!(ask(&sim).contains("\tclaim\t"), "{:?}", ask(&sim));
    let id: u64 = ask(&sim).split('\t').next().unwrap().parse().unwrap();
    net(&mut sim, &format!("{id}\tok\tq@players.invalid\tnewsecret"));
    assert!(!moved_away(sim.world()), "still blocked after a good code");
    // Signed in again on the claimed account: play goes on.
    sim.post("review");
    sim.run(200.0);
    assert_eq!(sim.world().resource::<Town>().knowledge, 1);
}

#[test]
fn a_signed_in_village_still_plays() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("devmode on");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    sim.post("review");
    sim.run(200.0);
    assert!(!moved_away(sim.world()));
    assert_eq!(sim.world().resource::<Town>().knowledge, 1);
}
