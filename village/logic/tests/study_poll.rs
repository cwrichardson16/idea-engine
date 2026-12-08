//! M-02: the Study panel reads the server at a sane pace. The state poll and the
//! study poll once woke each other up while events waited to be marked applied
//! (~75 requests per opening); now an opening costs a handful, pairing and
//! failures back off, and a shut panel stops reading.

use exact_game::*;
use village_logic::cloud::Cloud;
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

fn signed_in() -> Sim<Village> {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    assert!(ask(&sim).starts_with("1\tsignin"), "{:?}", ask(&sim));
    net(&mut sim, "1\tok\tTOKEN");
    assert!(ask(&sim).starts_with("2\tstate\tTOKEN"));
    net(&mut sim, "2\tok\t0\t\t\t");
    sim
}

/// Plays `secs` seconds as a server would, answering every request at once. One
/// study event (41) waits on the server until a save marks it applied; the
/// study state says `linked` (or not, with a pairing code showing). Every
/// `anki` answer is `offline` when `fail`. Returns the requests' kinds in order.
fn serve(sim: &mut Sim<Village>, secs: u32, linked: bool, fail: bool) -> Vec<String> {
    let mut kinds = Vec::new();
    let mut last = String::new();
    for _ in 0..secs * 10 {
        let a = ask(sim);
        if a.is_empty() || a == last {
            net(sim, "");
            continue;
        }
        last = a.clone();
        let f: Vec<&str> = a.split('\t').collect();
        let (id, k) = (f[0], f[1]);
        let marked = sim.world().resource::<Cloud>().applied.is_empty() && kinds.iter().any(|x| x == "save");
        let reply = match k {
            "save" => format!("{id}\tok\t3"),
            "state" => {
                let ev = if marked { "" } else { "41:knowledge:5:1" };
                format!("{id}\tok\t2\t{ev}\t\t")
            }
            "anki" if fail => format!("{id}\toffline"),
            "anki" => format!("{id}\tok\t{}\t12\t12\t90\t0\t0\t0\t1\t\t30\t3\t0", u8::from(linked)),
            "ankicode" => format!("{id}\tok\tABCD1234"),
            other => panic!("unexpected ask {other}: {a:?}"),
        };
        kinds.push(k.to_string());
        net(sim, &reply);
    }
    kinds
}

fn count(kinds: &[String], k: &str) -> usize {
    kinds.iter().filter(|x| *x == k).count()
}

#[test]
fn opening_the_study_panel_while_linked_is_a_handful_of_requests() {
    let mut sim = signed_in();
    sim.post("study open");
    let kinds = serve(&mut sim, 15, true, false);
    // Before the fix: ~92 requests in 15 s (anki + state every ~0.3 s).
    assert!(kinds.len() <= 8, "too many requests in 15 s: {} {kinds:?}", kinds.len());
    assert!((1..=3).contains(&count(&kinds, "anki")), "{kinds:?}");
    assert!(count(&kinds, "state") <= 3, "{kinds:?}");
    // The Knowledge was paid, once.
    assert_eq!(sim.world().resource::<economy::Town>().knowledge, 5);
}

#[test]
fn an_open_panel_keeps_a_minute_pace_and_a_shut_one_stops() {
    let mut sim = signed_in();
    sim.post("study open");
    let first = serve(&mut sim, 20, true, false);
    let later = serve(&mut sim, 130, true, false);
    let anki = count(&later, "anki");
    assert!((1..=3).contains(&anki), "open for 130 s: {anki} study reads {later:?} (first {first:?})");
    sim.post("study close");
    let shut = serve(&mut sim, 130, true, false);
    assert_eq!(count(&shut, "anki"), 0, "{shut:?}");
    assert!(count(&shut, "state") <= 3, "{shut:?}");
}

#[test]
fn a_showing_pairing_code_backs_off() {
    let mut sim = signed_in();
    sim.post("study open");
    sim.post("anki link");
    let kinds = serve(&mut sim, 30, false, false);
    let early = count(&kinds, "anki");
    assert!((3..=8).contains(&early), "first 30 s: {early} {kinds:?}");
    let kinds = serve(&mut sim, 120, false, false);
    let late = count(&kinds, "anki");
    // Was every 5 s (24 in 120 s); now 20-30 s apart once it has shown a while.
    assert!(late <= 8, "next 120 s: {late} {kinds:?}");
}

#[test]
fn failing_reads_back_off() {
    let mut sim = signed_in();
    sim.post("study open");
    let kinds = serve(&mut sim, 300, true, true);
    // 15, 30, 60, 120 s apart (was every 15 s: 20 in 300 s).
    let anki = count(&kinds, "anki");
    assert!(anki <= 6, "{anki} study reads in 300 s offline: {kinds:?}");
}
