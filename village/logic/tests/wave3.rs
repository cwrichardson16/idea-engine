//! QA wave 3: the defense log and Revenge (dlog.rs, migration 022), and sound (sfx.rs).
use exact_game::*;
use village_logic::cloud::Cloud;
use village_logic::dlog::{self, Log};
use village_logic::pvp::{self, Pvp};
use village_logic::sfx::{self, Sfx};
use village_logic::economy::*;
use village_logic::*;

const R1: &str = "aaaaaaaa-0000-4000-8000-000000000001";
const R2: &str = "bbbbbbbb-0000-4000-8000-000000000002";
const NEW: &str = "cccccccc-0000-4000-8000-000000000003";
const PLAN: &str = "townhall.1.20.20.0.0.0,goldstorage.1.10.10.400.0.0,elixirstorage.1.30.10.0.400.0";
/// The tests' wall clock (epoch 1795850000000 ms).
const T0: u64 = 1_795_850_000_000;

fn new_sim() -> Sim<Village> {
    exact_game::sim_with_art!(Options::default()).unwrap()
}

fn net(sim: &mut Sim<Village>, line: &str) {
    sim.bind(
        &[Value::Number(7.0), Value::Bool(false), Value::Bool(false), Value::Number(T0 as f64), Value::str(line)],
        None,
    )
    .unwrap();
    sim.run(100.0);
}

fn ask(sim: &Sim<Village>) -> String {
    sim.world().resource::<Cloud>().ask.clone()
}

fn until(sim: &mut Sim<Village>, kind: &str, pvp_block: &str) -> u64 {
    for _ in 0..400 {
        let a = ask(sim);
        let mut f = a.split('\t');
        let (id, k) = (f.next().unwrap_or(""), f.next().unwrap_or(""));
        if k == kind {
            return id.parse().unwrap();
        }
        match k {
            "save" => net(sim, &format!("{id}\tok\t2")),
            "state" => net(sim, &format!("{id}\tok\t2\t\t{pvp_block}\t")),
            "" => {
                sim.run(1000.0);
            }
            other => panic!("unexpected ask {other}: {a:?}"),
        }
    }
    panic!("never asked for {kind}");
}

fn signed_in(pvp_block: &str) -> Sim<Village> {
    pvp::live_for_tests_on_this_thread(true);
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post(&format!("load {T0} "));
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, &format!("2\tok\t0\t\t{pvp_block}\t"));
    sim
}

fn hud_now(sim: &Sim<Village>) -> Hud {
    let w = sim.world();
    hud(w, now_ms(w), String::new())
}

/// Two defenses: R1 an hour ago (Revenge open, 11 h left), R2 a day ago (ended).
fn log_line(now: u64) -> String {
    let h = 3_600_000;
    format!(
        "{R1},{},2,55,300,200,-7,ok,{},5,Berry Hill;{R2},{},0,12,0,40,6,expired,{},4,",
        now - h,
        now + 11 * h,
        now - 24 * h,
        now - 12 * h
    )
}

#[test]
fn reads_the_log_line() {
    let rows = dlog::parse(&log_line(T0));
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].raid.as_str(), rows[0].stars, rows[0].percent, rows[0].gold, rows[0].grain), (R1, 2, 55, 300, 200));
    assert_eq!((rows[0].trophies, rows[0].state.as_str(), rows[0].keep, rows[0].name.as_str()), (-7, "ok", 5, "Berry Hill"));
    assert_eq!((rows[1].trophies, rows[1].name.as_str()), (6, ""));
    assert!(dlog::parse("").is_empty() && dlog::parse("bad,row").is_empty());
    assert_eq!(dlog::ago(T0, T0 - 90_000), "1 min ago");
    assert_eq!(dlog::ago(T0, T0 - 3 * 3_600_000), "3 h ago");
    assert_eq!(dlog::ago(T0, T0 - 50 * 3_600_000), "2 days ago");
    assert_eq!(dlog::why("ok", T0, T0 + 30 * 60_000), "30 min left");
    assert_eq!(dlog::why("shield", T0, 0), "They have a shield");
}

#[test]
fn the_log_is_read_while_open_and_clears_the_badge() {
    let mut sim = signed_in("120,2,0");
    assert_eq!(hud_now(&sim).log_unseen, 2, "the badge counts unseen defenses");
    sim.post("log open");
    sim.run(100.0);
    assert_eq!(hud_now(&sim).log_unseen, 0, "opening the log clears the badge");
    let id = until(&mut sim, "dlog", "120,2,0");
    let now = wall_ms(sim.world());
    net(&mut sim, &format!("{id}\tok\t{}", log_line(now)));
    let h = hud_now(&sim);
    assert!(h.log_fetched);
    assert_eq!(h.log_rows.len(), 2);
    let r = &h.log_rows[0];
    assert_eq!((r.tid.as_str(), r.name.as_str(), r.ago.as_str(), r.can), ("log-1", "Berry Hill", "1 h ago", true));
    assert_eq!(r.why, "11 h left");
    let r = &h.log_rows[1];
    assert_eq!((r.name.as_str(), r.can, r.why.as_str()), ("A former player", false, "Revenge ended"));
    // A state poll while the log is open never brings the old badge back.
    sim.world_mut().resource_mut::<Cloud>().next_poll = 0;
    let id = until(&mut sim, "state", "120,2,0");
    net(&mut sim, &format!("{id}\tok\t2\t\t120,2,0\t"));
    assert_eq!(hud_now(&sim).log_unseen, 0);
    // Closed: no more reads; the badge follows the server again.
    sim.post("log close");
    sim.run(40_000.0);
    assert!(!ask(&sim).contains("\tdlog\t"));
    sim.world_mut().resource_mut::<Cloud>().next_poll = 0;
    let id = until(&mut sim, "state", "120,0,0");
    net(&mut sim, &format!("{id}\tok\t2\t\t120,1,0\t"));
    assert_eq!(hud_now(&sim).log_unseen, 1);
}

#[test]
fn revenge_raids_the_attacker_once_for_free_and_has_no_next() {
    let mut sim = signed_in("120,0,0");
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    let gold = sim.world().resource::<Town>().gold;
    sim.post("log open");
    sim.run(100.0);
    let id = until(&mut sim, "dlog", "120,0,0");
    let now = wall_ms(sim.world());
    net(&mut sim, &format!("{id}\tok\t{}", log_line(now)));
    // An expired row's Revenge does nothing; an unknown id does nothing.
    sim.post(&format!("revenge {R2}"));
    sim.post("revenge ffffffff-0000-4000-8000-000000000009");
    sim.run(100.0);
    assert!(sim.world().resource::<Pvp>().want_revenge.is_empty());
    sim.post(&format!("revenge {R1}"));
    sim.run(100.0);
    assert!(hud_now(&sim).pvp_searching);
    assert!(!sim.world().resource::<Log>().watch, "the log closes for the raid");
    let id = until(&mut sim, "revenge", "120,0,0");
    assert!(ask(&sim).ends_with(&format!("\trevenge\tTOKEN\t{R1}")), "{:?}", ask(&sim));
    net(&mut sim, &format!("{id}\tok\t1\t{NEW}\tBerry Hill\t5\t90\t20\t10\t0\t400\t400\t{PLAN}"));
    let h = hud_now(&sim);
    assert!(h.raiding && h.pvp && h.pvp_revenge);
    assert_eq!(sim.world().resource::<Town>().gold, gold, "revenge costs no gold");
    // No Next on a revenge.
    sim.post("next");
    sim.run(100.0);
    assert!(hud_now(&sim).raiding && !hud_now(&sim).pvp_searching);
    assert_eq!(sim.world().resource::<Pvp>().raid, NEW);
}

#[test]
fn a_refused_revenge_keeps_my_shield_and_says_why() {
    let mut sim = signed_in("120,0,0");
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    let shield = wall_ms(sim.world()) + 5 * 3_600_000;
    sim.world_mut().resource_mut::<Pvp>().shield_until = shield;
    sim.post("log open");
    sim.run(100.0);
    let id = until(&mut sim, "dlog", "120,0,0");
    let now = wall_ms(sim.world());
    net(&mut sim, &format!("{id}\tok\t{}", log_line(now)));
    sim.post(&format!("revenge {R1}"));
    sim.run(100.0);
    let id = until(&mut sim, "revenge", "120,0,0");
    net(&mut sim, &format!("{id}\tok\t0\tonline\t0"));
    assert_eq!(sim.world().resource::<Pvp>().shield_until, shield, "a refused revenge ends no shield");
    assert!(sim.world().resource::<Ui>().toast.contains("online"));
    assert!(!hud_now(&sim).pvp_searching && !hud_now(&sim).raiding);
    assert!(sim.world().resource::<Pvp>().want_revenge.is_empty());
}

/// Wave 3b: a Revenge tap while scouting a paid Find a Match asks nothing of the server,
/// so the scout and its Gold stay as they were (023 keeps them server-side too).
#[test]
fn a_revenge_tap_while_scouting_leaves_my_paid_scout_alone() {
    let mut sim = signed_in("120,0,0");
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.world_mut().resource_mut::<Town>().buildings[0].mark = TRICKLE_PAUSED;
    sim.world_mut().resource_mut::<Town>().gold = 600;
    sim.post("log open");
    sim.run(100.0);
    let id = until(&mut sim, "dlog", "120,0,0");
    let now = wall_ms(sim.world());
    net(&mut sim, &format!("{id}\tok\t{}", log_line(now)));
    sim.post("log close");
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(&mut sim, "match", "120,0,0");
    net(&mut sim, &format!("{id}\tok\t1\t{NEW}\tBerry Hill\t5\t90\t20\t10\t5\t400\t400\t{PLAN}"));
    assert!(hud_now(&sim).raid_scouting);
    let gold = sim.world().resource::<Town>().gold;
    assert_eq!(gold, 595, "the search cost 5 gold");
    sim.post(&format!("revenge {R1}"));
    sim.run(2000.0);
    assert!(sim.world().resource::<Pvp>().want_revenge.is_empty());
    assert!(!ask(&sim).contains("\trevenge\t"), "no revenge request: {:?}", ask(&sim));
    assert!(sim.world().resource::<Ui>().toast.contains("Already raiding"));
    let h = hud_now(&sim);
    assert!(h.raiding && h.raid_scouting && !h.pvp_revenge);
    assert_eq!(sim.world().resource::<Pvp>().raid, NEW, "the scout in hand stays");
    assert_eq!(sim.world().resource::<Town>().gold, gold, "its Gold stays spent once, nothing more");
}

#[test]
fn no_army_no_revenge() {
    let mut sim = signed_in("120,0,0");
    sim.world_mut().resource_mut::<Town>().army.iter_mut().for_each(|n| *n = 0);
    sim.post("log open");
    sim.run(100.0);
    let id = until(&mut sim, "dlog", "120,0,0");
    let now = wall_ms(sim.world());
    net(&mut sim, &format!("{id}\tok\t{}", log_line(now)));
    sim.post(&format!("revenge {R1}"));
    sim.run(100.0);
    assert!(sim.world().resource::<Pvp>().want_revenge.is_empty());
    assert!(sim.world().resource::<Ui>().toast.contains("Train troops first"));
    assert!(!sim.world().resource::<Log>().watch, "a refused Revenge stops the log's reads too");
}

#[test]
fn sounds_follow_the_switches_and_the_game() {
    let mut sim = new_sim();
    sim.post(&format!("load {T0} "));
    sim.run(100.0);
    sim.post("sfx tap");
    sim.run(100.0);
    assert!(sim.world().resource::<Sfx>().played.iter().any(|p| p == "tap"), "a button tap clicks");
    sim.post("sound off");
    sim.run(100.0);
    sim.world_mut().resource_mut::<Sfx>().played.clear();
    sim.post("sfx tap");
    sim.post("sfx chest");
    sim.run(2000.0);
    assert!(sim.world().resource::<Sfx>().played.is_empty(), "sound off: silence");
    // Music: off by default; on plays the tune's notes, off stops them.
    assert!(!sim.world().resource::<Sfx>().music);
    sim.post("music on");
    sim.run(3000.0);
    let n = sim.world().resource::<Sfx>().played.iter().filter(|p| *p == "pluck" || *p == "pad").count();
    assert!(n >= 3, "music plays: {n}");
    sim.post("music off");
    sim.run(100.0);
    sim.world_mut().resource_mut::<Sfx>().played.clear();
    sim.run(3000.0);
    assert!(sim.world().resource::<Sfx>().played.is_empty());
    // Sound on again: building a Mint knocks, its end rings.
    sim.post("sound on");
    sim.run(100.0);
    let n = sim.world().journal().iter().filter(|e| e.line.contains("sfx ")).count();
    assert!(n > 0, "plays reach the engine's audio journal");
    assert!(sfx::semis(12.0) > 1.99 && sfx::semis(12.0) < 2.01);
}

#[test]
fn a_build_knocks_when_it_starts_and_rings_when_it_ends() {
    let mut sim = new_sim();
    sim.post(&format!("load {T0} "));
    sim.run(100.0);
    sim.world_mut().resource_mut::<Sfx>().played.clear();
    {
        let mut t = sim.world_mut().resource_mut::<Town>();
        t.gold = 100_000;
        t.elixir = 100_000;
    }
    let id = sim.world().resource::<Town>().buildings.iter().find(|b| b.kind == Kind::TownHall).unwrap().id;
    sim.post(&format!("select {id}"));
    sim.post("upgrade");
    sim.run(500.0);
    let played = sim.world().resource::<Sfx>().played.clone();
    if sim.world().resource::<Town>().builders_busy() > 0 {
        assert!(played.iter().any(|p| p == "knock"), "an upgrade starting knocks: {played:?}");
        sim.world_mut().resource_mut::<Sfx>().played.clear();
        // The village clock jumps past the timer (the tab was hidden): the next tick
        // finishes it and rings.
        sim.world_mut().resource_mut::<village_logic::Clock>().offline_ms += 3 * 24 * 3600 * 1000;
        sim.run(500.0);
        assert!(sim.world().resource::<Sfx>().played.iter().any(|p| p == "bell"), "{:?}", sim.world().resource::<Sfx>().played);
    }
}
