//! The friends board on the client (friends.rs, migration 019): ranking by
//! trophies and by study minutes, the board's line, codes, and the requests the
//! open panel makes through the one `hud.ask` (never in the save).
use exact_game::*;
use village_logic::cloud::Cloud;
use village_logic::friends::{self, Friends, Mate};
use village_logic::*;

const ME: &str = "aaaaaaaa-0000-4000-8000-000000000001";
const BEA: &str = "bbbbbbbb-0000-4000-8000-000000000002";
const CAL: &str = "cccccccc-0000-4000-8000-000000000003";

fn mate(id: &str, name: &str, keep: u32, trophies: u32, study: u32) -> Mate {
    Mate { id: id.into(), name: name.into(), keep, trophies, study }
}

#[test]
fn ranks_by_trophies_with_shared_ranks_and_me_marked() {
    let rows = vec![mate(ME, "Ada", 3, 120, 90), mate(BEA, "Bea", 5, 340, 10), mate(CAL, "Cal", 9, 120, 0)];
    let r = friends::ranked(&rows, ME, false);
    let got: Vec<(u32, &str, u32, bool)> = r.iter().map(|x| (x.rank, x.name.as_str(), x.trophies, x.me)).collect();
    // Ada and Cal tie on 120: both 2nd, Ada first (more study), then the next rank is 4 if any.
    assert_eq!(got, vec![(1, "Bea", 340, false), (2, "Ada", 120, true), (2, "Cal", 120, false)]);
    assert_eq!(r[2].keep, 8, "a Keep level is clamped to 1..8");
    assert_eq!(r.iter().map(|x| x.tid.as_str()).collect::<Vec<_>>(), vec!["ft-1", "ft-2", "ft-3"]);
}

#[test]
fn ranks_by_study_minutes() {
    let rows = vec![mate(ME, "Ada", 3, 120, 90), mate(BEA, "Bea", 5, 340, 10), mate(CAL, "Cal", 2, 5, 10)];
    let r = friends::ranked(&rows, ME, true);
    let got: Vec<(u32, &str, u32)> = r.iter().map(|x| (x.rank, x.name.as_str(), x.study)).collect();
    assert_eq!(got, vec![(1, "Ada", 90), (2, "Bea", 10), (2, "Cal", 10)]);
    assert!(r[0].me && r[0].tid == "fs-1");
    assert!(friends::ranked(&[], ME, true).is_empty());
}

#[test]
fn reads_the_board_line() {
    let rest = ["ABC234", ME, &format!("{ME},3,120,40,Ada L;{BEA},5,340,0,Bea, the Bold;bad,row"), &format!("{CAL},Cal"), ""];
    let (code, me, rows, inc, out) = friends::parse_board(&rest);
    assert_eq!((code.as_str(), me.as_str()), ("ABC234", ME));
    assert_eq!(rows, vec![mate(ME, "Ada L", 3, 120, 40), mate(BEA, "Bea, the Bold", 5, 340, 0)]);
    assert_eq!(inc.len(), 1);
    assert_eq!((inc[0].id.as_str(), inc[0].name.as_str()), (CAL, "Cal"));
    assert!(out.is_empty());
    let (_, _, rows, inc, out) = friends::parse_board(&[]);
    assert!(rows.is_empty() && inc.is_empty() && out.is_empty());
}

#[test]
fn codes_are_six_from_the_alphabet() {
    assert_eq!(friends::clean_code("abc-234").as_deref(), Some("ABC234"));
    assert_eq!(friends::clean_code(" ab c2 34 ").as_deref(), Some("ABC234"));
    assert_eq!(friends::clean_code("ABC23"), None);
    assert_eq!(friends::clean_code("ABC2345"), None);
    assert_eq!(friends::clean_code("ABC10O"), None, "no 0, O, 1, I or L");
}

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
            "" => {
                sim.run(1000.0);
            }
            other => panic!("unexpected ask {other}: {a:?}"),
        }
    }
    panic!("never asked for {kind}");
}

fn hud_now(sim: &Sim<Village>) -> Hud {
    let w = sim.world();
    hud(w, now_ms(w), String::new())
}

#[test]
fn the_board_is_read_only_while_open() {
    let mut sim = signed_in();
    for _ in 0..90 {
        assert!(!ask(&sim).contains("\tfboard\t"), "no board read while the panel is closed");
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
    sim.post("friends open");
    let (id, a) = until(&mut sim, "fboard");
    assert!(a.ends_with("\tfboard\tTOKEN"), "{a:?}");
    net(&mut sim, &format!("{id}\tok\tABC234\t{ME}\t{ME},3,120,40,Ada;{BEA},5,340,10,Bea\t{CAL},Cal\t"));
    let h = hud_now(&sim);
    assert!(h.friends_fetched);
    assert_eq!(h.friend_code, "ABC234");
    assert_eq!(h.friends.iter().map(|r| (r.rank, r.name.as_str(), r.me)).collect::<Vec<_>>(), vec![(1, "Bea", false), (2, "Ada", true)]);
    assert_eq!(h.friends_study.iter().map(|r| (r.rank, r.name.as_str())).collect::<Vec<_>>(), vec![(1, "Ada"), (2, "Bea")]);
    assert_eq!(h.friend_in.len(), 1);
    // Read again 30 s later while open; never after closing.
    let (id, _) = until(&mut sim, "fboard");
    net(&mut sim, &format!("{id}\tok\tABC234\t{ME}\t{ME},3,120,40,Ada\t\t"));
    sim.post("friends close");
    for _ in 0..70 {
        assert!(!ask(&sim).contains("\tfboard\t"));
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

#[test]
fn add_accept_remove_go_one_at_a_time_and_refresh_the_board() {
    let mut sim = signed_in();
    sim.post("friends open");
    let (id, _) = until(&mut sim, "fboard");
    net(&mut sim, &format!("{id}\tok\tABC234\t{ME}\t{ME},3,120,40,Ada\t{CAL},Cal\t"));
    // A bad code never goes out; my own code neither.
    sim.post("friend add 12");
    sim.run(100.0);
    assert_eq!(hud_now(&sim).friend_note, "A friend code has 6 letters and numbers");
    sim.post("friend add abc-234");
    sim.run(100.0);
    assert_eq!(hud_now(&sim).friend_note, "That's your own code: send it to a friend");
    sim.post("friend add xyz-789");
    sim.post(&format!("friend accept {CAL}"));
    let (id, a) = until(&mut sim, "fadd");
    assert!(a.ends_with("\tfadd\tTOKEN\tXYZ789"), "{a:?}");
    assert!(hud_now(&sim).friend_busy);
    net(&mut sim, &format!("{id}\tok\t1\tasked\tBea"));
    assert_eq!(hud_now(&sim).friend_note, "Asked Bea: you'll be friends once they accept");
    let (id, a) = until(&mut sim, "faccept");
    assert!(a.ends_with(&format!("\tfaccept\tTOKEN\t{CAL}")), "{a:?}");
    net(&mut sim, &format!("{id}\tok\t1\tfriends\tVillager"));
    // The board is read again at once.
    let (id, _) = until(&mut sim, "fboard");
    net(&mut sim, &format!("{id}\tok\tABC234\t{ME}\t{ME},3,120,40,Ada;{CAL},2,9,0,Cal\t\t{BEA},Bea"));
    let h = hud_now(&sim);
    assert_eq!(h.friends.len(), 2);
    assert_eq!(h.friend_out[0].name, "Bea");
    assert!(!h.friend_busy);
    sim.post(&format!("friend remove {CAL}"));
    let (id, a) = until(&mut sim, "fremove");
    assert!(a.ends_with(&format!("\tfremove\tTOKEN\t{CAL}")));
    net(&mut sim, &format!("{id}\tok"));
    let (id, _) = until(&mut sim, "fboard");
    net(&mut sim, &format!("{id}\tok\tABC234\t{ME}\t{ME},3,120,40,Ada\t\t{BEA},Bea"));
    assert_eq!(hud_now(&sim).friends.len(), 1);
    // A refusal says why; an id that isn't one is ignored.
    sim.post("friend add QQQQQQ");
    let (id, _) = until(&mut sim, "fadd");
    net(&mut sim, &format!("{id}\tok\t0\tslow"));
    assert_eq!(hud_now(&sim).friend_note, "Too many codes tried: wait an hour and try again");
    sim.post("friend remove x');drop");
    sim.run(100.0);
    assert!(sim.world().resource::<Friends>().ops.is_empty());
}

#[test]
fn a_server_without_friends_says_so_and_signin_resends() {
    let mut sim = signed_in();
    sim.post("friends open");
    let (id, _) = until(&mut sim, "fboard");
    net(&mut sim, &format!("{id}\terror\tHTTP 404: Could not find the function"));
    assert_eq!(hud_now(&sim).friend_note, "Friends aren't open yet: coming soon");
    assert!(!hud_now(&sim).friends_fetched);
    // The sign-in ran out mid-add: sign in again, then the same add goes.
    sim.post("friend add XYZ789");
    let (id, _) = until(&mut sim, "fadd");
    net(&mut sim, &format!("{id}\tauth"));
    let (id, _) = until(&mut sim, "signin");
    net(&mut sim, &format!("{id}\tok\tTOKEN2"));
    let (id, a) = until(&mut sim, "fadd");
    assert!(a.ends_with("\tfadd\tTOKEN2\tXYZ789"), "{a:?}");
    net(&mut sim, &format!("{id}\tok\t1\tfriends\tBea"));
    assert_eq!(hud_now(&sim).friend_note, "You and Bea are friends now");
}

#[test]
fn friends_never_touch_the_save() {
    let mut sim = signed_in();
    let before = sim.world().resource::<economy::Town>().encode();
    sim.post("friends open");
    let (id, _) = until(&mut sim, "fboard");
    net(&mut sim, &format!("{id}\tok\tABC234\t{ME}\t{ME},3,120,40,Ada;{BEA},5,340,10,Bea\t\t"));
    sim.post(&format!("friend remove {BEA}"));
    let (id, _) = until(&mut sim, "fremove");
    net(&mut sim, &format!("{id}\tok"));
    assert_eq!(sim.world().resource::<economy::Town>().encode(), before);
}
