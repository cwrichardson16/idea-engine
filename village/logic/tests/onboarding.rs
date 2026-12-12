//! Onboarding slice A (ONBOARDING-SPEC A2, A4, A6): a new player's village runs
//! behind the title before Play. It never saves or calls the server there, the
//! minutes on the title earn nothing, and the title's camera drift goes home at Play.

use exact_game::*;
use village_logic::cloud::Cloud;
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

/// Ten minutes on the title (10 s steps), drifting as the page asks: no save is
/// sent to the page and no server call goes out.
fn ten_minutes_on_the_title(sim: &mut Sim<Village>) {
    sim.post("drift on");
    for _ in 0..60 {
        sim.run(10_000.0);
        assert_eq!(ask(sim), "", "a server call went out before Play");
        for m in sim.take_messages() {
            assert!(!m.starts_with("save ") && !m.starts_with("kept "), "the page was told to store {m:?}");
        }
        assert_eq!(sim.world().resource::<Shown>().last_save, "");
        assert!(sim.world().resource::<Cloud>().dirty.is_empty());
    }
}

#[test]
fn time_on_the_title_makes_no_trickle_and_banks_nothing() {
    let mut sim = new_sim();
    net(&mut sim, "");
    ten_minutes_on_the_title(&mut sim);
    // The premise: the village did run (the Keep trickled, the Mint and Farm filled).
    {
        let w = sim.world();
        let t = w.resource::<Town>();
        let now = now_ms(w);
        let filled: u64 = t.buildings.iter().map(|b| b.waiting_milli(now)).sum();
        assert!(t.gold > START_GOLD || filled > 0, "nothing ran on the title: gold {} banked {filled}", t.gold);
    }
    // Play with nothing kept: the village starts now.
    sim.post("drift off");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    let w = sim.world();
    let t = w.resource::<Town>();
    let now = now_ms(w);
    assert_eq!((t.gold, t.elixir, t.gems), (START_GOLD, START_ELIXIR, START_GEMS));
    for b in &t.buildings {
        // Nothing banked from the title (the 100 ms since Play make thousandths, never a unit).
        assert_eq!(b.banked_milli, 0, "{:?} has banked output from the title", b.kind);
        assert_eq!(b.waiting(now), 0, "{:?} has output waiting from the title", b.kind);
        assert!(b.mark + 1_000 >= now, "{:?}'s clock was not marked at Play ({} vs {now})", b.kind, b.mark);
    }
    // The same village as a fresh one, buildings and all.
    let fresh = Town::new();
    let at = |t: &Town| t.buildings.iter().map(|b| (b.id, b.kind, b.level, b.x, b.z)).collect::<Vec<_>>();
    assert_eq!(at(&t), at(&fresh));
}

#[test]
fn after_play_production_and_saving_run_as_before() {
    let mut sim = new_sim();
    net(&mut sim, "");
    ten_minutes_on_the_title(&mut sim);
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    // Saving starts at Play (a fresh village is saved at once).
    sim.run(6_000.0);
    assert!(sim.take_messages().iter().any(|m| m.starts_with("save ")), "no save after Play");
    // An hour later the Mint and Farm have made their hour, and the Keep its trickle.
    away(sim.world_mut(), 3_600_000);
    let w = sim.world();
    let t = w.resource::<Town>();
    let now = now_ms(w);
    let mint = t.buildings.iter().find(|b| b.kind == Kind::GoldMine).unwrap();
    assert!(mint.waiting(now) > 0, "the Mint made nothing in an hour after Play");
    assert!(t.gold > START_GOLD, "the Keep's trickle stopped after Play");
}

#[test]
fn a_kept_village_loads_untouched_by_the_title_rule() {
    // A returning player's village (kept) is read as it was: its banked output and
    // clocks come from the save and the time away, not from Play.
    let mut first = new_sim();
    first.post("load 1000000 ");
    first.run(100.0);
    away(first.world_mut(), 2 * 3_600_000);
    first.run(6_000.0);
    let saved = first.world().resource::<Shown>().last_save.clone();
    assert!(saved.starts_with("save v2|"), "{saved}");
    let banked_then: u64 = {
        let w = first.world();
        let now = now_ms(w);
        w.resource::<Town>().buildings.iter().map(|b| b.waiting_milli(now)).sum()
    };
    assert!(banked_then > 0);
    let mut again = new_sim();
    again.post(format!("load 2000000 {}@2000000", &saved["save ".len()..]));
    again.run(100.0);
    let w = again.world();
    let now = now_ms(w);
    let banked_now: u64 = w.resource::<Town>().buildings.iter().map(|b| b.waiting_milli(now)).sum();
    // (The save was taken a moment before `banked_then` was read, so allow that moment.)
    assert!(banked_now * 100 >= banked_then * 99, "a kept village lost its banked output: {banked_now} < {banked_then}");
}

#[test]
fn the_title_drift_moves_the_camera_and_play_brings_it_home() {
    let mut sim = new_sim();
    sim.viewport(844.0, 390.0);
    // The wide phone eases from the authored zoom to its closer framing.
    sim.run(4_000.0);
    let home = sim.world().require::<Transform>("camera").position;
    sim.post("drift on");
    sim.run(8_000.0);
    let drifted = sim.world().require::<Transform>("camera").position;
    assert!(home.distance(drifted) > 0.3, "the camera did not drift: {home:?} → {drifted:?}");
    assert!(sim.world().resource::<CamView>().drift_w > 0.99);
    // Play: home within about 0.6 s.
    sim.post("drift off");
    sim.run(800.0);
    let v = sim.world().resource::<CamView>().clone();
    assert_eq!(v.drift_w, 0.0);
    assert_eq!(v.drift(), (0.0, 0.0, 1.0));
    let back = sim.world().require::<Transform>("camera").position;
    assert!(home.distance(back) < 1e-3, "the camera did not come home: {home:?} vs {back:?}");
    // `drift` is the page's own message, never a player action in feedback reports.
    assert!(!sim.world().resource::<Ui>().actions.iter().any(|a| a == "drift"));
}

#[test]
fn the_save_contract_is_still_23() {
    assert_eq!(SAVE_CONTRACT, 23);
}

/// The title's restore code (fix round): it goes out before Play, and nothing else
/// does. A wrong code says why (`claim failed …`) and the world stays unentered, with
/// no account and nothing saved; a right one says `cred …` then `claimed`.
#[test]
fn the_title_restore_code_is_checked_before_play_and_a_wrong_one_changes_nothing() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("drift on");
    sim.post("restore ZZZZ2222");
    sim.run(100.0);
    let a = ask(&sim);
    let id = a.split('\t').next().unwrap().to_string();
    assert_eq!(a, format!("{id}\tclaim\t\tZZZZ2222"), "the claim did not go out from the title");
    net(&mut sim, &format!("{id}\terror\tno account has that code"));
    let said = sim.take_messages();
    assert!(said.iter().any(|m| m == "claim failed no account has that code"), "no failure for the page: {said:?}");
    assert!(!said.iter().any(|m| m.starts_with("cred ") || m == "claimed"), "a wrong code said {said:?}");
    {
        let w = sim.world();
        let c = w.resource::<Cloud>();
        assert!(!w.resource::<Ui>().loaded, "a wrong code entered the game");
        assert!(c.email.is_empty() && c.token.is_empty() && !c.take_cloud, "a wrong code made or took an account");
    }
    // Still nothing goes out from the title (no join, no save).
    for _ in 0..30 {
        sim.run(1_000.0);
        assert_eq!(ask(&sim), "", "a server call went out from the title after a wrong code");
    }
    // A right code: the account comes back, and only then the page enters.
    sim.post("restore ABCD2345");
    sim.run(100.0);
    let a = ask(&sim);
    let id = a.split('\t').next().unwrap().to_string();
    assert_eq!(a, format!("{id}\tclaim\t\tABCD2345"));
    net(&mut sim, &format!("{id}\tok\tme@players.invalid\tpw"));
    let said = sim.take_messages();
    let cred = said.iter().position(|m| m == "cred me@players.invalid pw").expect("no cred");
    let claimed = said.iter().position(|m| m == "claimed").expect("no claimed");
    assert!(cred < claimed, "the page must keep the account before it enters: {said:?}");
    assert!(sim.world().resource::<Cloud>().take_cloud, "the claimed village must replace this one");
    for _ in 0..10 {
        sim.run(1_000.0);
        assert_eq!(ask(&sim), "", "a server call went out before Play");
    }
}
