//! "Erase my data" (migration 020, Settings): the erase goes only with the exact word,
//! only once signed in, and only a server "done" starts the village over here.

use exact_game::*;
use village_logic::cloud::{self, Cloud, Step};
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

fn note(sim: &Sim<Village>) -> String {
    sim.world().resource::<Cloud>().erase_note.clone()
}

/// Signed in on a fresh village (the first state read answered): the cloud is Ready.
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

/// Answers saves and state polls until the cloud asks for `kind`; returns (id, ask).
fn until(sim: &mut Sim<Village>, kind: &str) -> (u64, String) {
    for _ in 0..400 {
        let a = ask(sim);
        let mut f = a.split('\t');
        let (id, k) = (f.next().unwrap_or(""), f.next().unwrap_or(""));
        if k == kind {
            return (id.parse().unwrap(), a.clone());
        }
        match k {
            "save" => net(sim, &format!("{id}\tok\t2")),
            "state" => net(sim, &format!("{id}\tok\t2\t\t\t")),
            "signin" => net(sim, &format!("{id}\tok\tTOKEN2")),
            "" => {
                sim.run(1000.0);
            }
            other => panic!("unexpected ask {other}: {a:?}"),
        }
    }
    panic!("never asked for {kind}");
}

/// Spends some gold so a fresh village is easy to tell apart.
fn change_village(sim: &mut Sim<Village>) {
    sim.world_mut().resource_mut::<Town>().gold = 7;
    sim.run(200.0);
}

#[test]
fn only_the_exact_word_erases() {
    let mut sim = signed_in();
    for word in ["erase", "", "ERASE now", "Erase"] {
        sim.post(&format!("erase {word}"));
        sim.run(500.0);
        assert!(!ask(&sim).contains("\terase\t"), "word {word:?}");
        assert!(!sim.world().resource::<Cloud>().want_erase);
    }
    assert_eq!(note(&sim), "");
}

#[test]
fn a_done_erase_starts_over_and_tells_the_page() {
    let mut sim = signed_in();
    change_village(&mut sim);
    sim.take_messages();
    sim.post("erase ERASE");
    let (id, a) = until(&mut sim, "erase");
    assert!(a.ends_with("\terase\tTOKEN\tERASE"), "{a:?}");
    assert_eq!(note(&sim), cloud::ERASING);
    // Nothing local changes before the server answers.
    assert_eq!(sim.world().resource::<Town>().gold, 7);
    net(&mut sim, &format!("{id}\tok\t1\t1"));
    let msgs = sim.take_messages();
    assert!(msgs.iter().any(|m| m == "erased"), "the page is told: {msgs:?}");
    {
        let w = sim.world();
        assert_eq!(w.resource::<Town>().gold, START_GOLD, "a brand-new village");
        assert_eq!(w.resource::<Town>().buildings.len(), Town::new().buildings.len());
        let c = w.resource::<Cloud>();
        assert!(c.email.is_empty() && c.token.is_empty(), "no account left on this device");
        assert_eq!(c.erase_note, "");
        assert!(!w.resource::<Ui>().loaded, "nothing saved until Play loads again");
    }
    // Nothing is sent, nothing saved, until the page loads again.
    sim.run(20_000.0);
    assert!(ask(&sim).is_empty(), "{:?}", ask(&sim));
    assert!(!sim.take_messages().iter().any(|m| m.starts_with("save ")), "the old village is never saved again");
    // Play again: a new account is made (join), like a first visit.
    sim.post("load 1795850100000 ");
    sim.run(500.0);
    assert!(ask(&sim).contains("\tjoin\t"), "{:?}", ask(&sim));
}

#[test]
fn a_server_without_020_or_offline_erases_nothing() {
    let mut sim = signed_in();
    change_village(&mut sim);
    sim.post("erase ERASE");
    let (id, _) = until(&mut sim, "erase");
    net(&mut sim, &format!("{id}\terror\tHTTP 404: not found"));
    assert!(note(&sim).contains("isn't switched on yet"), "{}", note(&sim));
    assert_eq!(sim.world().resource::<Town>().gold, 7);
    assert_eq!(sim.world().resource::<Cloud>().email, "p@players.invalid");
    sim.post("erase clear");
    sim.run(100.0);
    assert_eq!(note(&sim), "");
    sim.post("erase ERASE");
    let (id, _) = until(&mut sim, "erase");
    net(&mut sim, &format!("{id}\toffline"));
    assert_eq!(note(&sim), cloud::ERASE_UNSURE, "it went out: maybe done");
    sim.post("erase ERASE");
    let (id, _) = until(&mut sim, "erase");
    net(&mut sim, &format!("{id}\terror\tHTTP 500: boom"));
    assert!(note(&sim).contains("Nothing was erased"), "{}", note(&sim));
    assert_eq!(sim.world().resource::<Town>().gold, 7);
    // It is never sent again by itself.
    for _ in 0..30 {
        assert!(!ask(&sim).contains("\terase\t"));
        let a = ask(&sim);
        let id = a.split('\t').next().unwrap_or("").to_string();
        match a.split('\t').nth(1).unwrap_or("") {
            "save" => net(&mut sim, &format!("{id}\tok\t2")),
            "state" => net(&mut sim, &format!("{id}\tok\t2\t\t\t")),
            _ => {
                sim.run(1000.0);
            }
        }
    }
}

/// The erase finished on the server but its answer was lost (the tab closed, the
/// connection dropped): the next Play's sign-in is refused, which means it finished, so
/// the device starts fresh instead of saying "moved".
#[test]
fn a_lost_answer_still_ends_in_a_fresh_start() {
    let mut sim = signed_in();
    change_village(&mut sim);
    sim.take_messages();
    sim.post("erase ERASE");
    let (id, _) = until(&mut sim, "erase");
    assert!(sim.take_messages().iter().any(|m| m == "erase sent"), "the page keeps that it went out");
    net(&mut sim, &format!("{id}\toffline"));
    assert_eq!(note(&sim), cloud::ERASE_UNSURE);
    assert!(sim.world().resource::<Cloud>().erase_sent);

    // Next visit: the page sends what it kept, then the sign-in is refused (account gone).
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("erase pending");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.take_messages();
    assert!(ask(&sim).starts_with("1\tsignin"), "{:?}", ask(&sim));
    net(&mut sim, "1\tauth");
    assert!(sim.take_messages().iter().any(|m| m == "erased"), "a fresh start, not 'moved'");
    assert_ne!(sim.world().resource::<Cloud>().step, Step::Moved);

    // The same, but the account still signs in: the erase never happened; the page forgets it.
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("erase pending");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.take_messages();
    net(&mut sim, "1\tok\tTOKEN");
    let msgs = sim.take_messages();
    assert!(msgs.iter().any(|m| m == "erase off"), "{msgs:?}");
    assert!(!msgs.iter().any(|m| m == "erased"));
    assert!(!sim.world().resource::<Cloud>().erase_sent);
}

/// The village moved by a restore code while this device still held a sign-in: the
/// server refuses the erase (403, "auth"), the password changed so signing in again is
/// refused too. Nothing was erased, so nothing here is wiped and it says "moved".
#[test]
fn a_moved_village_refused_erase_wipes_nothing() {
    let mut sim = signed_in();
    change_village(&mut sim);
    sim.post("erase ERASE");
    let (id, _) = until(&mut sim, "erase");
    sim.take_messages();
    net(&mut sim, &format!("{id}\tauth"));
    assert!(sim.take_messages().iter().any(|m| m == "erase off"), "the page forgets it was pending");
    assert!(!sim.world().resource::<Cloud>().erase_sent);
    let a = ask(&sim);
    assert!(a.contains("\tsignin\t"), "{a:?}");
    let id = a.split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\tauth"));
    assert!(!sim.take_messages().iter().any(|m| m == "erased"), "never a fresh start here");
    assert_eq!(sim.world().resource::<Cloud>().step, Step::Moved);
    assert_eq!(note(&sim), cloud::ERASE_MOVED);
    assert_eq!(sim.world().resource::<Town>().gold, 7);
}

/// The first erase finished but its answer was lost; the retry's token has run out (401,
/// "auth") and signing in again is refused because the account is gone: still a fresh
/// start, never "moved".
#[test]
fn a_retry_after_a_lost_answer_with_a_run_out_token_still_starts_fresh() {
    let mut sim = signed_in();
    change_village(&mut sim);
    sim.post("erase ERASE");
    let (id, _) = until(&mut sim, "erase");
    net(&mut sim, &format!("{id}\toffline"));
    sim.post("erase ERASE");
    let (id, _) = until(&mut sim, "erase");
    sim.take_messages();
    net(&mut sim, &format!("{id}\tauth"));
    assert!(!sim.take_messages().iter().any(|m| m == "erase off"), "still maybe done: the page keeps it");
    let a = ask(&sim);
    assert!(a.contains("\tsignin\t"), "{a:?}");
    let id = a.split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\tauth"));
    assert!(sim.take_messages().iter().any(|m| m == "erased"), "a fresh start");
    assert_ne!(sim.world().resource::<Cloud>().step, Step::Moved);
}

/// A lost answer, then a retry refused with "auth", then the sign-in WORKS: the account
/// exists, so the first erase never happened. The pending state is settled there; the
/// erase that goes out next marks itself sent again.
#[test]
fn a_working_sign_in_settles_a_lost_answer_even_mid_retry() {
    let mut sim = signed_in();
    sim.post("erase ERASE");
    let (id, _) = until(&mut sim, "erase");
    net(&mut sim, &format!("{id}\toffline"));
    sim.post("erase ERASE");
    let (id, _) = until(&mut sim, "erase");
    net(&mut sim, &format!("{id}\tauth"));
    let a = ask(&sim);
    assert!(a.contains("\tsignin\t"), "{a:?}");
    let id = a.split('\t').next().unwrap().to_string();
    sim.take_messages();
    net(&mut sim, &format!("{id}\tok\tTOKEN2"));
    let msgs = sim.take_messages();
    assert!(msgs.iter().any(|m| m == "erase off"), "{msgs:?}");
    assert!(!sim.world().resource::<Cloud>().erase_unsure);
    let (id, a) = until(&mut sim, "erase");
    assert!(a.ends_with("\terase\tTOKEN2\tERASE"), "{a:?}");
    assert!(sim.world().resource::<Cloud>().erase_sent, "the new erase is pending again");
    let later = sim.take_messages();
    assert!(msgs.iter().chain(later.iter()).any(|m| m == "erase sent"), "{msgs:?} {later:?}");
    // "erase sent" comes after "erase off", so the page ends with it pending.
    let all: Vec<&String> = msgs.iter().chain(later.iter()).collect();
    let off = all.iter().rposition(|m| *m == "erase off").unwrap();
    let sent = all.iter().rposition(|m| *m == "erase sent").unwrap();
    assert!(sent > off, "{all:?}");
    net(&mut sim, &format!("{id}\terror\tHTTP 500: boom"));
    assert!(!sim.world().resource::<Cloud>().erase_sent, "the server answered: nothing pending");
}

#[test]
fn a_run_out_sign_in_signs_in_again_then_erases() {
    let mut sim = signed_in();
    sim.post("erase ERASE");
    let (id, _) = until(&mut sim, "erase");
    net(&mut sim, &format!("{id}\tauth"));
    let (id, a) = until(&mut sim, "erase");
    assert!(a.ends_with("\terase\tTOKEN2\tERASE"), "{a:?}");
    net(&mut sim, &format!("{id}\tok\t1\t0"));
    assert!(sim.take_messages().iter().any(|m| m == "erased"));
}

#[test]
fn no_account_yet_starts_over_at_once_and_a_moved_village_says_so() {
    // Offline from the start: no account was ever made, so only the village here goes.
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    change_village(&mut sim);
    sim.take_messages();
    sim.post("erase ERASE");
    sim.run(100.0);
    assert!(sim.take_messages().iter().any(|m| m == "erased"));
    assert_eq!(sim.world().resource::<Town>().gold, START_GOLD);

    // A village moved away by a restore code: this device can't erase it.
    let mut sim = signed_in();
    sim.world_mut().resource_mut::<Cloud>().step = Step::Moved;
    sim.world_mut().resource_mut::<Cloud>().token.clear();
    sim.post("erase ERASE");
    sim.run(500.0);
    assert!(note(&sim).contains("moved to another device"), "{}", note(&sim));
    assert!(!ask(&sim).contains("\terase\t"));
}
