//! QA wave 4: toasts wait under the chest moment and queue in one lane; a
//! surrender with nothing sent calls the attack off (F-09).
use exact_game::*;
use village_logic::cloud::Cloud;
use village_logic::economy::*;
use village_logic::fight::{self, Fight};
use village_logic::pvp::{self, Pvp};
use village_logic::*;

const RAID: &str = "aaaaaaaa-0000-4000-8000-000000000001";
const PLAN: &str = "townhall.1.20.20.0.0.0,goldstorage.1.10.10.400.0.0,elixirstorage.1.30.10.0.400.0";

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
fn a_second_toast_waits_its_turn_in_the_one_lane() {
    let mut sim = new_sim();
    sim.run(100.0);
    toast(sim.world_mut(), "First");
    toast(sim.world_mut(), "Second");
    toast(sim.world_mut(), "First");
    assert_eq!(toast_now(&sim), "First");
    sim.run(600.0);
    assert_eq!(toast_now(&sim), "First", "the first shows its least time");
    sim.run(900.0);
    assert_eq!(toast_now(&sim), "Second", "then the next");
    sim.run(3000.0);
    assert_eq!(toast_now(&sim), "");
    // One that has had its least time gives way at once.
    toast(sim.world_mut(), "Third");
    sim.run(1300.0);
    toast(sim.world_mut(), "Fourth");
    assert_eq!(toast_now(&sim), "Fourth");
}

#[test]
fn the_newest_toast_shows_at_once_and_the_one_it_cut_comes_back() {
    let mut sim = new_sim();
    sim.run(100.0);
    toast(sim.world_mut(), "Saved");
    sim.run(200.0);
    toast(sim.world_mut(), "That slot is empty");
    assert_eq!(toast_now(&sim), "That slot is empty", "the answer to the last tap shows at once");
    sim.run(1300.0);
    assert_eq!(toast_now(&sim), "Saved", "the cut one gets its turn");
    sim.run(3000.0);
    assert_eq!(toast_now(&sim), "");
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

fn until(sim: &mut Sim<Village>, kind: &str) -> u64 {
    for _ in 0..400 {
        let a = ask(sim);
        let mut f = a.split('\t');
        let (id, k) = (f.next().unwrap_or(""), f.next().unwrap_or(""));
        if k == kind {
            return id.parse().unwrap();
        }
        match k {
            "save" => net(sim, &format!("{id}\tok\t2")),
            "state" => net(sim, &format!("{id}\tok\t2\t\t100,0\t")),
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
fn a_campaign_surrender_with_nothing_sent_is_called_off_not_lost() {
    let mut sim = new_sim();
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.post("attack 0");
    sim.run(500.0);
    let h = hud_now(&sim);
    assert!(h.raiding && h.raid_sent == 0);
    sim.post("surrender");
    sim.run(200.0);
    let h = hud_now(&sim);
    assert!(!h.raiding && !h.has_result, "no Defeat card: the attack is called off");
    assert!(sim.world().resource::<Fight>().battle.is_none());
    assert_eq!(sim.world().resource::<Town>().army[0], 10, "the army is all still home");
    assert_eq!(h.toast, fight::CALLED_OFF);
}

#[test]
fn a_drop_off_the_battlefield_says_too_far_and_shows_where() {
    let mut sim = new_sim();
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.post("attack 0");
    sim.run(500.0);
    // Past the drop strip (3 tiles round the plot): too far.
    sim.post("tap -4 5");
    sim.run(100.0);
    let h = hud_now(&sim);
    assert_eq!(h.toast, TOO_FAR);
    assert_eq!(h.raid_sent, 0, "nothing dropped");
    let now = now_ms(sim.world());
    assert!(sim.world().resource::<Ui>().mask_flash_until > now, "the no-drop zone flashes");
}

#[test]
fn a_campaign_surrender_after_a_drop_is_still_a_defeat() {
    let mut sim = new_sim();
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.post("attack 0");
    sim.run(500.0);
    sim.post("tap 0 22");
    sim.run(200.0);
    assert_eq!(hud_now(&sim).raid_sent, 1);
    sim.post("surrender");
    sim.run(200.0);
    assert!(hud_now(&sim).has_result, "a surrender after sending troops ends the battle as before");
}

#[test]
fn a_pvp_surrender_with_nothing_sent_after_scouting_tells_the_server_no_drops() {
    pvp::live_for_tests_on_this_thread(true);
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, "2\tok\t0\t\t100,0\t");
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.world_mut().resource_mut::<Town>().gold = 600;
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(&mut sim, "match");
    net(&mut sim, &format!("{id}\tok\t1\t{RAID}\tBerry Hill\t1\t120\t24\t6\t5\t400\t400\t{PLAN}"));
    // Scouting runs out with nothing dropped: the battle clock starts and begin_raid goes.
    for _ in 0..40 {
        sim.run(1000.0);
        if !hud_now(&sim).raid_scouting {
            break;
        }
    }
    let id = until(&mut sim, "begin");
    net(&mut sim, &format!("{id}\tok\t1"));
    let _ = sim.take_messages();
    let h = hud_now(&sim);
    assert!(h.raiding && h.pvp && !h.raid_scouting && h.raid_sent == 0);
    sim.post("surrender");
    sim.run(200.0);
    let h = hud_now(&sim);
    assert!(!h.raiding && !h.has_result, "called off: no result card");
    assert_eq!(sim.world().resource::<Town>().army[0], 10);
    let kept = sim.take_messages();
    assert!(kept.iter().any(|m| m.starts_with(&format!("pvpkeep {RAID} {{")) && m.contains("\"drops\":[]")), "{kept:?}");
    let id = until(&mut sim, "finish");
    let a = ask(&sim);
    assert!(a.contains(&format!("\tfinish\tTOKEN\t{RAID}\t")) && a.contains("\"drops\":[]"), "{a}");
    // The server voids it (024): nothing changes here either.
    net(&mut sim, &format!("{id}\tok\tvoid"));
    assert_eq!(sim.world().resource::<Pvp>().finish, "");
}

#[test]
fn a_pvp_raid_that_times_out_with_nothing_sent_says_it_did_not_count() {
    pvp::live_for_tests_on_this_thread(true);
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, "2\tok\t0\t\t100,0\t");
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.world_mut().resource_mut::<Town>().gold = 600;
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(&mut sim, "match");
    net(&mut sim, &format!("{id}\tok\t1\t{RAID}\tBerry Hill\t1\t120\t24\t6\t5\t400\t400\t{PLAN}"));
    let id = until(&mut sim, "begin");
    net(&mut sim, &format!("{id}\tok\t1"));
    for _ in 0..400 {
        sim.run(1000.0);
        if hud_now(&sim).has_result {
            break;
        }
    }
    assert!(hud_now(&sim).has_result, "time ran out");
    let id = until(&mut sim, "finish");
    net(&mut sim, &format!("{id}\tok\tvoid"));
    assert_eq!(hud_now(&sim).toast, pvp::NOTHING_SENT);
    // That void was the day's one: the next begun raid's Surrender says it counts.
    assert!(pvp::void_spent(sim.world()), "the timeout's void is remembered");
    sim.post("home");
    sim.run(200.0);
    begin_another(&mut sim);
    assert!(hud_now(&sim).raid_void_spent);
}

/// Signed in with PvP, a match found and begun (scouting ran out), nothing sent.
fn begun_pvp_raid() -> Sim<Village> {
    pvp::live_for_tests_on_this_thread(true);
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, "2\tok\t0\t\t100,0\t");
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.world_mut().resource_mut::<Town>().gold = 600;
    begin_another(&mut sim);
    sim
}

fn begin_another(sim: &mut Sim<Village>) {
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(sim, "match");
    net(sim, &format!("{id}\tok\t1\t{RAID}\tBerry Hill\t1\t120\t24\t6\t5\t400\t400\t{PLAN}"));
    let id = until(sim, "begin");
    net(sim, &format!("{id}\tok\t1"));
    assert!(hud_now(sim).raiding && !hud_now(sim).raid_scouting);
}

#[test]
fn one_pvp_call_off_a_day_then_surrender_is_a_defeat_and_says_so() {
    let mut sim = begun_pvp_raid();
    assert!(!hud_now(&sim).raid_void_spent);
    sim.post("surrender");
    sim.run(200.0);
    assert!(!hud_now(&sim).has_result, "the first is called off");
    let kept = sim.take_messages();
    assert!(kept.iter().any(|m| m.starts_with("pvpvoid ")), "the page keeps when: {kept:?}");
    let id = until(&mut sim, "finish");
    net(&mut sim, &format!("{id}\tok\tvoid"));
    // The second, the same day: Surrender says it counts, and it is a defeat.
    begin_another(&mut sim);
    assert!(hud_now(&sim).raid_void_spent && hud_now(&sim).raid_sent == 0);
    sim.post("surrender");
    sim.run(2500.0);
    assert!(hud_now(&sim).has_result, "a defeat this time");
    let id = until(&mut sim, "finish");
    assert!(ask(&sim).contains("\"surrender\":true"));
    net(&mut sim, &format!("{id}\tok\t1\t0\t0\t0\t0\t-6\t0"));
    assert_eq!(sim.world().resource::<Pvp>().trophies, 94);
}

#[test]
fn the_page_kept_call_off_time_counts_after_a_reload() {
    pvp::live_for_tests_on_this_thread(true);
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.post(format!("pvpvoid {}", 1_795_850_000_000u64 - 3_600_000));
    sim.run(100.0);
    assert!(pvp::void_spent(sim.world()), "an hour ago: today's is used");
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.post(format!("pvpvoid {}", 1_795_850_000_000u64 - 25 * 3_600_000));
    sim.run(100.0);
    assert!(!pvp::void_spent(sim.world()), "25 hours ago: free again");
}

#[test]
fn a_call_off_the_server_scored_anyway_says_it_counted() {
    let mut sim = begun_pvp_raid();
    sim.post("surrender");
    sim.run(200.0);
    let id = until(&mut sim, "finish");
    // Another device used today's call-off: the server scores it (024).
    net(&mut sim, &format!("{id}\tok\t1\t0\t0\t0\t0\t-6\t0"));
    assert_eq!(hud_now(&sim).toast, pvp::LOSS_TODAY);
}

#[test]
fn end_or_surrender_while_scouting_sends_nothing_and_keeps_the_days_call_off() {
    pvp::live_for_tests_on_this_thread(true);
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, "2\tok\t0\t\t100,0\t");
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.world_mut().resource_mut::<Town>().gold = 600;
    for cmd in ["endraid", "surrender"] {
        sim.post("findmatch");
        sim.run(100.0);
        let id = until(&mut sim, "match");
        net(&mut sim, &format!("{id}\tok\t1\t{RAID}\tBerry Hill\t1\t120\t24\t6\t5\t400\t400\t{PLAN}"));
        assert!(hud_now(&sim).raid_scouting && !hud_now(&sim).raid_void_spent);
        let _ = sim.take_messages();
        sim.post(cmd);
        sim.run(200.0);
        assert!(!hud_now(&sim).raiding && !hud_now(&sim).has_result, "{cmd}: home, no result");
        // 024 counts every no-drop finish: a scouting exit sends none (the raid lapses).
        let kept = sim.take_messages();
        assert!(!kept.iter().any(|m| m.starts_with("pvpvoid ") || (m.starts_with("pvpkeep ") && m.len() > 8)), "{cmd}: {kept:?}");
        assert!(sim.world().resource::<Pvp>().finish.is_empty(), "{cmd}: no finish held");
        assert!(!ask(&sim).contains("\tfinish\t"), "{cmd}: {:?}", ask(&sim));
        assert!(!pvp::void_spent(sim.world()), "{cmd}: the day's call-off is still there");
    }
    // So the first begun raid's Surrender is still only a call-off.
    begin_another(&mut sim);
    assert!(!hud_now(&sim).raid_void_spent);
    sim.post("surrender");
    sim.run(200.0);
    assert!(!hud_now(&sim).has_result, "called off");
    assert!(pvp::void_spent(sim.world()));
    // Find a Match's search cost isn't given back, and the toast says so.
    assert_eq!(hud_now(&sim).toast, fight::CALLED_OFF_SEARCHED);
}

#[test]
fn raid_loot_that_storage_cannot_hold_is_said() {
    assert_eq!(pvp::loot_line((300, 200), (0, 0)), "⚔️ Raid loot: +300 🪙 +200 🌾");
    assert_eq!(pvp::loot_line((300, 0), (0, 1500)), "⚔️ Raid loot: +300 🪙 +0 🌾. Storage full: 1 500 grain didn't fit");
    assert_eq!(pvp::loot_line((0, 0), (40, 7)), "⚔️ Raid loot: +0 🪙 +0 🌾. Storage full: 40 gold and 7 grain didn't fit");
}

#[test]
fn revenge_loot_into_full_storage_says_how_much_did_not_fit() {
    let mut sim = new_sim();
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    let cap = sim.world().resource::<Town>().caps().0;
    sim.world_mut().resource_mut::<Town>().gold = cap - 100;
    pvp::apply_events(sim.world_mut(), &[(1, "loot_gold".into(), 400, RAID.into())]);
    assert_eq!(sim.world().resource::<Town>().gold, cap);
    assert_eq!(toast_now(&sim), "⚔️ Raid loot: +100 🪙 +0 🌾. Storage full: 300 gold didn't fit");
}

#[test]
fn the_result_card_lands_on_the_exact_loot_in_about_half_a_second() {
    // The verifier's case: the card read 17 992 while the toast said 18 000 (still counting).
    for to in [18_000u32, 600, 100, 1, 4_000_000] {
        let mut shown = 0;
        let mut ticks = 0;
        while shown != to {
            shown = roll_slow(shown, to);
            ticks += 1;
            assert!(shown <= to, "never past {to}");
        }
        assert!(ticks <= 32, "{to}: {ticks} ticks");
    }
}

/// A brand-new village signed in, not yet saved to the server, with troops and gold.
fn fresh_pvp() -> Sim<Village> {
    pvp::live_for_tests_on_this_thread(true);
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, "2\tok\t0\t\t100,0\t");
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.world_mut().resource_mut::<Town>().gold = 600;
    sim
}

/// The next request out: (id, kind), waiting up to `secs` seconds for one.
fn next_ask(sim: &mut Sim<Village>, secs: u32) -> (String, String) {
    for _ in 0..secs {
        let a = ask(sim);
        let mut f = a.split('\t');
        let (id, k) = (f.next().unwrap_or("").to_string(), f.next().unwrap_or("").to_string());
        if !k.is_empty() {
            return (id, k);
        }
        sim.run(1000.0);
    }
    (String::new(), String::new())
}

const SAVING: &str = "Saving your village… try again in a moment";

#[test]
fn a_new_villages_no_base_search_goes_again_once_its_first_save_lands() {
    // The verifier's case: Multiplayer before the first upload got "no base" and showed nothing.
    let mut sim = fresh_pvp();
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(&mut sim, "match");
    net(&mut sim, &format!("{id}\tok\t0\tno base\t0"));
    assert_ne!(hud_now(&sim).toast, SAVING, "quiet: the search goes again");
    assert!(hud_now(&sim).pvp_searching, "still searching meanwhile");
    let mut saved = false;
    for _ in 0..30 {
        let (id, k) = next_ask(&mut sim, 30);
        match k.as_str() {
            "save" => {
                net(&mut sim, &format!("{id}\tok\t1"));
                saved = true;
            }
            "match" => {
                assert!(saved, "the retry waits for the first save");
                net(&mut sim, &format!("{id}\tok\t1\t{RAID}\tBerry Hill\t1\t120\t24\t6\t5\t400\t400\t{PLAN}"));
                assert!(hud_now(&sim).raiding && hud_now(&sim).raid_scouting, "the match came");
                return;
            }
            "state" => net(&mut sim, &format!("{id}\tok\t2\t\t100,0\t")),
            other => panic!("unexpected ask {other:?}"),
        }
    }
    panic!("no second search");
}

#[test]
fn a_new_village_whose_first_save_is_refused_still_gets_an_answer() {
    // Skeptic: a refused first save (HTTP 422) must not leave Searching up for good.
    let mut sim = fresh_pvp();
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(&mut sim, "match");
    net(&mut sim, &format!("{id}\tok\t0\tno base\t0"));
    for _ in 0..60 {
        let (id, k) = next_ask(&mut sim, 30);
        match k.as_str() {
            "save" => net(&mut sim, &format!("{id}\terror\tHTTP 422")),
            "match" => {
                net(&mut sim, &format!("{id}\tok\t0\tno base\t0"));
                assert_eq!(hud_now(&sim).toast, SAVING);
                assert!(!hud_now(&sim).pvp_searching, "Searching closes");
                return;
            }
            other => panic!("unexpected ask {other:?}"),
        }
    }
    panic!("the search never went again");
}

#[test]
fn a_second_no_base_answer_says_the_village_is_saving() {
    let mut sim = begun_pvp_raid();
    sim.post("surrender");
    sim.run(200.0);
    let id = until(&mut sim, "finish");
    net(&mut sim, &format!("{id}\tok\tvoid"));
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(&mut sim, "match");
    net(&mut sim, &format!("{id}\tok\t0\tno base\t0"));
    // Saved already (version 2): the one retry goes at once, and a second "no base" is said.
    let id = until(&mut sim, "match");
    net(&mut sim, &format!("{id}\tok\t0\tno base\t0"));
    assert_eq!(hud_now(&sim).toast, SAVING);
    assert!(!hud_now(&sim).pvp_searching);
}
