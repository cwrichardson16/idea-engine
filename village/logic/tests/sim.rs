use exact_game::*;
use village_logic::economy::*;
use village_logic::*;

/// The village with its art baked in memory: setup waits for `Game::ASSETS`
/// (the animated Footman), so a plain `Sim::new` never runs it. One call
/// site, so the bake runs once per test binary.
/// A world on the bare village (Keep only, trickle paused, 500/500), so these
/// tests count exactly what they add; never_stuck.rs checks the real start.
fn new_sim() -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    // Setup runs with the first tick; the bare village replaces its start after it.
    sim.run(1.0);
    sim.world_mut().insert_resource(Town::bare());
    sim
}


const S: u64 = 1000;
const MIN: u64 = 60 * S;
const HOUR: u64 = 60 * MIN;

fn town_with(gold: u32, elixir: u32) -> Town {
    let mut t = Town::bare();
    t.gold = gold;
    t.elixir = elixir;
    t
}

// ---- F1: the starting village ----

#[test]
fn starts_with_a_town_hall_in_the_middle_and_resources() {
    let t = Town::bare();
    // The Keep and one Mason's Lodge (its mason, step 5.6).
    assert_eq!(t.buildings.len(), 2);
    assert_eq!((t.buildings[1].kind, t.buildings[1].level), (Kind::BuilderHut, 1));
    let th = &t.buildings[0];
    assert_eq!((th.kind, th.level), (Kind::TownHall, 1));
    assert_eq!((th.x, th.z), (20, 20));
    assert_eq!((t.gold, t.elixir, t.gems, t.knowledge), (500, 500, 250, 0));
    assert_eq!(t.caps(), (1000, 1000));
    assert_eq!(t.builders(), 1);
}

#[test]
fn the_world_publishes_the_hud() {
    let mut sim = new_sim();
    sim.run(100.0);
    let w = sim.world();
    assert_eq!(w.resource::<Town>().gold, 500);
    let h = hud(w, now_ms(w), String::new());
    assert_eq!((h.gold, h.gold_cap, h.builders, h.town_hall), (500, 1000, 1, 1));
    assert_eq!(h.shop.len(), KINDS.len() - 1);
}

// ---- F2: shop and placement ----

#[test]
fn placing_takes_the_cost_and_a_builder() {
    let mut t = Town::bare();
    // A Granary (the first Farm would be free: never_stuck.rs).
    let id = t.place(Kind::ElixirStorage, 2, 2, 0).unwrap();
    assert_eq!(t.gold, 200);
    assert_eq!(t.builders_free(), 0);
    let b = t.get(id).unwrap();
    assert_eq!((b.level, b.busy()), (0, true));
}

#[test]
fn cannot_overlap_or_go_off_the_grid() {
    let mut t = town_with(900, 900);
    // The Town Hall covers 20..24 (the 44-tile map's middle).
    assert_eq!(t.can_place(Kind::GoldMine, 18, 18).unwrap_err(), "Something is in the way");
    assert_eq!(t.can_place(Kind::GoldMine, 42, 0).unwrap_err(), "Off the edge");
    assert_eq!(t.can_place(Kind::GoldMine, -1, 0).unwrap_err(), "Off the edge");
    assert!(t.can_place(Kind::GoldMine, 17, 17).is_ok());
    assert!(t.can_place(Kind::GoldMine, 41, 41).is_ok());
    t.place(Kind::BuilderHut, 0, 0, 0).unwrap();
    assert_eq!(t.can_place(Kind::GoldMine, 1, 1).unwrap_err(), "Something is in the way");
    assert!(t.can_place(Kind::GoldMine, 2, 0).is_ok());
}

#[test]
fn cannot_buy_without_resources() {
    let t = town_with(100, 100);
    assert_eq!(t.can_buy(Kind::GoldStorage).unwrap_err(), "Need 300 grain");
    let mut t = town_with(100, 100);
    assert!(t.place(Kind::GoldStorage, 0, 0, 0).is_err());
    assert_eq!((t.gold, t.elixir), (100, 100));
}

#[test]
fn town_hall_level_caps_how_many() {
    let mut t = town_with(1000, 1000);
    t.place(Kind::BuilderHut, 0, 0, 0).unwrap();
    t.place(Kind::GoldMine, 3, 0, 0).unwrap();
    t.settle(60 * S);
    assert_eq!(t.can_buy(Kind::GoldMine).unwrap_err(), "Upgrade the Keep");
    // Lodges as Clash's huts: the first free, then 500, 1,000, 2,000 Crowns.
    assert_eq!(t.can_buy(Kind::BuilderHut).unwrap_err(), "Need 500 Crowns");
    t.gems = 3500;
    for x in [6, 9, 12] {
        t.place(Kind::BuilderHut, x, 0, 60 * S).unwrap();
    }
    assert_eq!(t.gems, 0);
    assert_eq!(t.builders(), 5);
    assert_eq!(t.can_buy(Kind::BuilderHut).unwrap_err(), "Max built");
    assert_eq!(t.can_buy(Kind::TownHall).unwrap_err(), "Max built");
}

// ---- F3: production and collecting ----

#[test]
fn mines_produce_at_their_rate_up_to_their_cap() {
    let mut t = Town::bare();
    let id = t.place(Kind::GoldMine, 0, 0, 0).unwrap();
    // Built at 5 s; makes 200 gold an hour from then; holds 1,000 (Clash).
    t.settle(5 * S);
    assert_eq!(t.get(id).unwrap().waiting(5 * S), 0);
    assert_eq!(t.get(id).unwrap().waiting(5 * S + 36 * MIN), 120);
    assert_eq!(t.get(id).unwrap().waiting(5 * S + 36 * MIN + 499), 120);
    assert_eq!(t.get(id).unwrap().waiting(5 * S + 1000 * HOUR), 1000);
}

#[test]
fn collecting_moves_into_storage_and_overflow_stays() {
    let mut t = Town::bare();
    let id = t.place(Kind::GoldMine, 0, 0, 0).unwrap();
    t.gold = 950; // cap 1000
    let at = 5 * S + 12 * HOUR; // 12 h of 200/h = 2,400, held at 1,000
    let got = t.collect(id, at);
    assert_eq!(got, 50);
    assert_eq!(t.gold, 1000);
    assert_eq!(t.get(id).unwrap().waiting(at), 950);
    t.gold = 100;
    assert_eq!(t.collect(id, at), 900);
    assert_eq!(t.get(id).unwrap().waiting(at), 50);
}

#[test]
fn collecting_often_loses_nothing() {
    let mut a = Town::bare();
    let mut b = Town::bare();
    let ia = a.place(Kind::GoldMine, 0, 0, 0).unwrap();
    let ib = b.place(Kind::GoldMine, 0, 0, 0).unwrap();
    a.gold = 0;
    b.gold = 0;
    // a collects every 7.333 s for an hour; b once at the end.
    let mut t = 10 * S;
    while t < 10 * S + HOUR {
        a.collect(ia, t);
        t += 7_333;
    }
    a.collect(ia, 10 * S + HOUR);
    b.collect(ib, 10 * S + HOUR);
    assert_eq!(a.gold, 200);
    assert_eq!(b.gold, 200);
}

#[test]
fn storages_raise_the_cap_once_built() {
    let mut t = Town::bare();
    let id = t.place(Kind::GoldStorage, 0, 0, 0).unwrap();
    assert_eq!(t.caps().0, 1000);
    t.settle(15 * S);
    assert_eq!(t.get(id).unwrap().level, 1);
    assert_eq!(t.caps(), (2500, 1000));
}

// ---- F4: builders and timers ----

#[test]
fn one_builder_means_one_job_and_a_hut_adds_a_second() {
    let mut t = town_with(2000, 2000);
    t.place(Kind::GoldMine, 0, 0, 0).unwrap();
    assert_eq!(t.can_buy(Kind::ElixirCollector).unwrap_err(), "No free mason");
    // The hut is instant, needs no builder, and adds one.
    t.place(Kind::BuilderHut, 5, 0, 0).unwrap();
    assert_eq!((t.builders(), t.builders_free()), (2, 1));
    t.place(Kind::ElixirCollector, 8, 0, 0).unwrap();
    assert_eq!(t.builders_free(), 0);
    let th = t.buildings[0].id;
    assert_eq!(t.can_upgrade(th).unwrap_err(), "No free mason");
    assert_eq!(t.builders_busy(), 2);
}

#[test]
fn timers_finish_at_the_right_time_and_levels_matter() {
    let mut t = town_with(3000, 3000);
    let id = t.place(Kind::GoldMine, 0, 0, 0).unwrap();
    t.settle(4_999);
    assert_eq!(t.get(id).unwrap().level, 0);
    t.settle(5 * S);
    assert_eq!(t.get(id).unwrap().level, 1);
    // As in Clash, a Mint may run ahead of the Keep: level 2 at Keep 1 (15 s)...
    t.upgrade(id, 5 * S).unwrap();
    t.settle(20 * S);
    assert_eq!(t.get(id).unwrap().level, 2);
    // ...but level 3 needs Keep 2.
    assert_eq!(t.can_upgrade(id).unwrap_err(), "Needs Keep level 2");
    let th = t.buildings[0].id;
    t.upgrade(th, 20 * S).unwrap();
    assert_eq!(t.gold, 2000);
    t.settle(30 * S);
    assert_eq!(t.town_hall_level(), 2);
    assert_eq!(t.caps(), (2500, 2500));
    t.upgrade(id, 30 * S).unwrap();
    t.settle(90 * S);
    let b = t.get(id).unwrap();
    assert_eq!(b.level, 3);
    // It banked 10 s of 400/h (1.1) when the upgrade started and kept that;
    // level 3 adds 600 an hour.
    assert_eq!(b.waiting(90 * S + HOUR), 601);
}

#[test]
fn nothing_is_made_while_upgrading_but_banked_stays() {
    let mut t = town_with(3000, 3000);
    let th = t.buildings[0].id;
    t.upgrade(th, 0).unwrap();
    t.settle(60 * S);
    let id = t.place(Kind::GoldMine, 0, 0, 60 * S).unwrap();
    t.settle(65 * S);
    // 200 gold made in its first hour, then upgrading for 15 s.
    let up = 65 * S + HOUR;
    t.upgrade(id, up).unwrap();
    assert_eq!(t.get(id).unwrap().waiting(up + 10 * S), 200);
    t.settle(up + 15 * S);
    assert_eq!(t.get(id).unwrap().waiting(up + 15 * S), 200);
    assert_eq!(t.get(id).unwrap().waiting(up + 15 * S + HOUR), 600);
}

#[test]
fn max_level_stops_upgrades() {
    let mut t = town_with(100_000, 100_000);
    t.elixir = 100_000;
    let th = t.buildings[0].id;
    let mut now = 0;
    t.gold = 3_000_000;
    for _ in 0..7 {
        t.upgrade(th, now).unwrap();
        now += 100_000 * S;
        t.settle(now);
        // Storage caps stop gold from going above the cap; refill for the test.
        t.gold = 3_000_000;
    }
    assert_eq!(t.town_hall_level(), 8);
    assert_eq!(t.can_upgrade(th).unwrap_err(), "Max level");
}

// ---- F5: time away ----

#[test]
fn time_away_equals_playing_through() {
    let build = |t: &mut Town| {
        t.place(Kind::GoldMine, 0, 0, 0).unwrap();
        t.place(Kind::BuilderHut, 5, 0, 0).unwrap();
        t.place(Kind::ElixirCollector, 8, 0, 0).unwrap();
    };
    let mut a = town_with(1000, 1000);
    let mut b = town_with(1000, 1000);
    build(&mut a);
    build(&mut b);
    // a lives through every second; b jumps 10 minutes.
    for s in 0..=600 {
        a.settle(s * S);
    }
    b.settle(600 * S);
    a.collect_all(600 * S);
    b.collect_all(600 * S);
    assert_eq!(a.buildings, b.buildings);
    assert_eq!((a.gold, a.elixir), (b.gold, b.elixir));
}

#[test]
fn the_world_counts_time_away() {
    let mut sim = new_sim();
    sim.run(100.0);
    sim.post("buy goldmine");
    sim.run(100.0);
    sim.post("place");
    sim.run(100.0);
    let id = 3; // the first building after the Keep and the Lodge
    assert_eq!(sim.world().resource::<Town>().get(id).unwrap().level, 0);
    sim.post("away 3600");
    sim.run(100.0);
    let w = sim.world();
    let b = w.resource::<Town>().get(id).unwrap().clone();
    assert_eq!(b.level, 1);
    assert!(b.waiting(now_ms(w)) >= 190, "most of an hour at 200/h");
}

/// A collect bubble's tap ("tapbuilding <id>") is a tap on its building:
/// the coins go into storage and fly to the bar, the building is selected,
/// and the bubble is gone.
#[test]
fn tapping_a_collect_bubble_collects_like_tapping_the_building() {
    let mut sim = new_sim();
    sim.run(100.0);
    sim.post("buy goldmine");
    sim.run(100.0);
    sim.post("place");
    sim.run(100.0);
    let id = 3;
    sim.post("away 3600");
    sim.run(100.0);
    let gold = sim.world().resource::<Town>().gold;
    assert!(hud(sim.world(), now_ms(sim.world()), String::new()).bubbles.iter().any(|b| b.id == id), "an hour fills the Mint's bubble");
    sim.post(&format!("tapbuilding {id}"));
    sim.run(100.0);
    let w = sim.world();
    assert!(w.resource::<Town>().gold > gold + 150, "the bubble collected");
    assert_eq!(w.resource::<Ui>().selected, id);
    let h = hud(w, now_ms(w), String::new());
    assert!(h.bubbles.iter().all(|b| b.id != id), "the bubble is gone");
    assert!(h.flies.iter().any(|f| f.res == "gold"), "coins fly to the bar");
    // An unknown id does nothing.
    sim.post("tapbuilding 999");
    sim.run(100.0);
}

#[test]
fn a_save_restores_the_village() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(100.0);
    sim.post("buy goldmine");
    sim.run(100.0);
    sim.post("place");
    sim.run(500.0);
    let before = sim.world().resource::<Town>().buildings.clone();
    let save = sim.save().unwrap();
    let mut again: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    again.restore(&save).unwrap();
    assert_eq!(again.world().resource::<Town>().buildings, before);
}

// ---- F6: speed-ups ----

#[test]
fn skipping_costs_gems_or_knowledge_by_time_left() {
    let mut t = Town::bare();
    let id = t.place(Kind::GoldMine, 0, 0, 0).unwrap(); // 10 s
    assert_eq!(t.skip_cost(id, 0, Pay::Gems), Some(1));
    assert_eq!(t.skip_cost(id, 0, Pay::Knowledge), Some(1));
    assert_eq!(t.skip(id, 0, Pay::Knowledge).unwrap_err(), "Need 1 Knowledge");
    t.knowledge += 1;
    t.skip(id, 0, Pay::Knowledge).unwrap();
    assert_eq!((t.knowledge, t.get(id).unwrap().level), (0, 1));
    assert_eq!(t.builders_free(), 1);
    assert_eq!(t.skip_cost(id, 0, Pay::Gems), None);
}

#[test]
fn gem_skip_rounds_up() {
    let mut t = town_with(5000, 5000);
    let th = t.buildings[0].id;
    // Clash's gem curve: 1 up to 246 s, then lines through 1 min = 1,
    // 1 h = 20, 1 day = 260, 1 week = 1,000 (CLASH-NUMBERS-ECONOMY.md 12).
    let table = [(1, 1), (60, 1), (246, 1), (300, 2), (900, 5), (1800, 10), (3600, 20), (10_800, 40), (21_600, 72), (43_200, 134), (86_400, 260), (604_800, 1000)];
    for (secs, gems) in table {
        assert_eq!(gems_for(secs), gems, "{secs} s");
    }
    t.upgrade(th, 0).unwrap(); // 10 s
    assert_eq!(t.skip_cost(th, 0, Pay::Gems), Some(1));
    assert_eq!(t.skip_cost(th, 9_001, Pay::Gems), Some(1));
    assert_eq!(t.skip_cost(th, 0, Pay::Knowledge), Some(1), "1 Knowledge = 1 Crown, on the same curve");
    t.skip(th, 1000, Pay::Gems).unwrap();
    assert_eq!((t.gems, t.town_hall_level()), (249, 2));
}

#[test]
fn knowledge_only_comes_from_reviews_and_dev_needs_the_switch() {
    let mut sim = new_sim();
    sim.post("away 3600");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Town>().knowledge, 0);
    // Testers can't use the test review button: off until the hidden dev switch.
    sim.post("review");
    sim.post("dev rich");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Town>().knowledge, 0);
    assert!(sim.world().resource::<Town>().gold < 5000);
    sim.post("devmode on");
    for _ in 0..10 {
        sim.post("review");
    }
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Town>().knowledge, 10, "the dev review button pays 1 Knowledge");
}

// ---- Picking ----

#[test]
fn picking_finds_the_tile_under_the_middle_of_the_screen() {
    let view = Vec2::new(1440.0, 756.0);
    // The camera looks at LOOK slid toward it by 9.5 × zoom - 3.7 tiles (camera_pose),
    // the screen's centre: at zoom 1, x = z = -1.5 + 5.8 = 4.3 → tile (26, 26)
    // on the 44-tile plot (its middle is 22).
    assert_eq!(tile_at(view, view / 2.0, &CamView::home()), Some((26, 26)));
    // Corner-on view: left of centre is lower x; lower on screen is nearer the camera (higher x and z).
    let (lx, _) = tile_at(view, Vec2::new(500.0, 378.0), &CamView::home()).unwrap();
    assert!(lx < 26);
    let (nx, nz) = tile_at(view, Vec2::new(720.0, 600.0), &CamView::home()).unwrap();
    assert!(nx > 26 && nz > 26);
    // Ground past the plot (the far forest) is not a tile.
    let far = CamView { zoom: ZOOM_MAX, ..CamView::home() };
    assert_eq!(tile_at(view, Vec2::new(720.0, 2.0), &far), None);
}

#[test]
fn tapping_while_placing_moves_the_ghost_and_tapping_a_building_selects_it() {
    let mut sim = new_sim();
    sim.run(50.0);
    sim.post("buy goldmine");
    sim.run(50.0);
    sim.post("tap 3 3");
    sim.run(50.0);
    {
        let ui = sim.world().resource::<Ui>();
        assert_eq!((ui.ghost_x, ui.ghost_z), (2, 2));
    }
    sim.post("place");
    sim.run(50.0);
    sim.post("cancel");
    sim.post("tap 21 21");
    sim.run(50.0);
    let w = sim.world();
    let th = w.resource::<Town>().buildings[0].id;
    assert_eq!(w.resource::<Ui>().selected, th);
    assert_eq!(w.resource::<Town>().get(3).map(|b| (b.x, b.z)), Some((2, 2)));
}

#[test]
fn a_town_round_trips_through_its_save_text() {
    let mut t = town_with(1000, 1000);
    t.place(Kind::GoldMine, 0, 0, 0).unwrap();
    t.place(Kind::BuilderHut, 5, 0, 0).unwrap();
    t.apply_study("power", 2, 20_000, 0);
    t.apply_study("streak", 3, 20_000, 0);
    assert!(t.study.streak == 3 && t.study.power_until > 0);
    let text = t.encode();
    assert_eq!(Town::decode(&text).unwrap().study, t.study);
    let back = Town::decode(&text).unwrap();
    assert_eq!(back.encode(), text);
    assert_eq!(back.buildings, t.buildings);
    assert_eq!((back.gold, back.elixir, back.gems, back.knowledge, back.next_id), (t.gold, t.elixir, t.gems, t.knowledge, t.next_id));
    assert!(Town::decode("garbage").is_none());
    assert!(Town::decode("").is_none());
}

#[test]
fn the_world_saves_after_loading_and_a_reload_counts_time_away() {
    // First visit: nothing saved yet.
    let mut sim = new_sim();
    sim.post("load 1000000 ");
    sim.run(100.0);
    sim.post("buy goldmine");
    sim.run(100.0);
    sim.post("place");
    sim.run(500.0);
    let saved = sim.world().resource::<Shown>().last_save.clone();
    assert!(saved.starts_with("save v2|"), "{saved}");
    let id = 3; // the mine
    // The page keeps it stamped with the real time; come back 11 hours later.
    let kept = format!("{}@5000000", &saved["save ".len()..]);
    let mut again = new_sim();
    again.post(format!("load {} {kept}", 5_000_000 + 11 * HOUR));
    again.run(100.0);
    let w = again.world();
    let b = w.resource::<Town>().get(id).unwrap().clone();
    assert_eq!(b.level, 1, "the 5 s build finished while away");
    assert_eq!(b.waiting(now_ms(w)), 1000, "and the mine filled up (5 hours' worth)");
    assert_eq!(w.resource::<Town>().elixir, 500, "the first Mint is free (never_stuck.rs)");
}

#[test]
fn nothing_is_saved_before_the_load_arrives() {
    let mut sim = new_sim();
    sim.run(3000.0);
    assert_eq!(sim.world().resource::<Shown>().last_save, "");
}

#[test]
fn a_reload_after_no_time_adds_nothing_and_bad_saves_start_fresh() {
    let mut sim = new_sim();
    sim.post("load 1000 ");
    sim.post("buy goldmine");
    sim.run(100.0);
    sim.post("place");
    sim.run(2000.0);
    let saved = sim.world().resource::<Shown>().last_save.clone();
    let then: u64 = saved.split('|').nth(1).unwrap().parse().unwrap();
    let mut again = new_sim();
    again.post(format!("load 9000 {}@9000", &saved["save ".len()..]));
    again.run(34.0);
    let w = again.world();
    assert!(now_ms(w) >= then && now_ms(w) <= then + 100, "time continues, no jump");
    assert_eq!(w.resource::<Town>().builders_busy(), 1);
    for bad in ["load 9000 v1|5|garbage@1", "load 9000 v9|5|500,500,50,0,2;1,0,1,13,13,0,0,0,0@1", "load x"] {
        let mut s = new_sim();
        s.post(bad);
        s.run(100.0);
        assert_eq!(s.world().resource::<Town>().buildings.len(), 2, "{bad}");
        assert!(s.world().resource::<Ui>().loaded);
    }
    // Unreadable kept text plays fresh but never saves over it (failed_load_never_uploads).
    for bad in ["load 9000 v1|5|garbage@1", "load 9000 v9|5|500,500,50,0,2;1,0,1,13,13,0,0,0,0@1"] {
        let mut s = new_sim();
        s.post(bad);
        s.run(12_000.0);
        assert_eq!(s.world().resource::<Shown>().last_save, "", "{bad}");
    }
}

#[test]
fn decode_rejects_villages_play_could_not_make() {
    let ok = "500,500,50,0,3;1,0,1,13,13,0,0,0,0;2,1,1,0,0,0,0,0,0";
    assert!(Town::decode(ok).is_some());
    for bad in [
        "500,500,50,0,1;1,0,1,13,13,0,0,0,0",                              // next_id not above ids
        "500,500,50,0,3;1,0,1,13,13,0,0,0,0;1,1,1,0,0,0,0,0,0",            // duplicate id
        "500,500,50,0,3;1,0,1,13,13,0,0,0,0;2,0,1,0,0,0,0,0,0",            // two town halls
        "500,500,50,0,3;1,0,1,13,13,0,0,0,0;2,1,1,12,12,0,0,0,0",          // overlap
        "500,500,50,0,3;1,0,1,13,13,0,0,0,0;2,1,1,38,0,0,0,0,0",           // off the grid (38 + 7 moved in, 3 wide)
        "500,500,50,0,4;1,0,1,13,13,0,0,0,0;2,1,0,0,0,9,0,0,0;3,2,0,5,0,9,0,0,0", // 2 busy, 1 builder
        "500,500,50,0,3;1,0,1,13,13,0,0,0,0;2,1,1,2147483647,0,0,0,0,0",   // huge x
        "500,500,50,0,3;1,0,1,13,13,0,0,0,0;2,99,1,0,0,0,0,0,0",           // unknown kind
        // Over max level, over the mine's cap and over storage are clamped now:
        // see decode_clamps_not_refuses (save.rs).
    ] {
        assert!(Town::decode(bad).is_none(), "{bad}");
    }
}

#[test]
fn a_double_click_on_place_spends_no_gems() {
    let mut sim = new_sim();
    sim.run(50.0);
    sim.post("buy goldmine");
    sim.run(50.0);
    sim.post("tap 3 3");
    sim.run(50.0);
    sim.post("place");
    sim.run(50.0);
    // The second click of a double-click lands where Place was.
    sim.post("skip gems");
    sim.run(50.0);
    let w = sim.world();
    assert_eq!(w.resource::<Ui>().selected, 0);
    let town = w.resource::<Town>();
    assert_eq!(town.gems, START_GEMS);
    assert!(town.get(3).unwrap().busy());
}

#[test]
fn picking_follows_the_camera_when_panned_and_zoomed() {
    let view = Vec2::new(1440.0, 756.0);
    let home = tile_at(view, view / 2.0, &CamView::home()).unwrap();
    let panned = CamView { pan_x: 5.0, pan_z: -3.0, ..CamView::home() };
    assert_eq!(tile_at(view, view / 2.0, &panned), Some((home.0 + 5, home.1 - 3)));
    // The look point slides with the zoom (9.5 tiles per unit on each axis:
    // six tiles back at ZOOM_MIN 0.38) and picking follows it.
    let close = CamView { zoom: ZOOM_MIN, ..CamView::home() };
    assert_eq!(tile_at(view, view / 2.0, &close), Some((home.0 - 6, home.1 - 6)));
    // Zoomed in, the same screen offset covers fewer tiles.
    let off = Vec2::new(900.0, 378.0);
    let far_x = tile_at(view, off, &CamView::home()).unwrap().0 - home.0;
    let near_x = tile_at(view, off, &close).unwrap().0 - (home.0 - 6);
    assert!(near_x < far_x, "{near_x} < {far_x}");
}

#[test]
fn the_whole_village_fits_the_screen_at_home_zoom() {
    let view = Vec2::new(1440.0, 810.0);
    // A grown village's home view, with the fit the game gives this screen's
    // shape (steer: narrower than FRAME_ASPECT steps back, wider never closer).
    let v = CamView { zoom: ZOOM_GROWN, fit: (FRAME_ASPECT / (1440.0 / 810.0)).max(1.0), ..CamView::home() };
    // A point just inside each grid corner is on screen: walk the screen and find all four.
    let mut seen = [false; 4];
    for sy in (0..810).step_by(6) {
        for sx in (0..1440).step_by(6) {
            if let Some((x, z)) = tile_at(view, Vec2::new(sx as f32, sy as f32), &v) {
                let e = GRID - 1;
                for (i, c) in [(0, 0), (e, 0), (0, e), (e, e)].iter().enumerate() {
                    if (x, z) == *c {
                        seen[i] = true;
                    }
                }
            }
        }
    }
    assert_eq!(seen, [true; 4]);
}

#[test]
fn the_camera_starts_close_and_eases_out_as_the_village_grows() {
    // A new village (Keep, Mint, Farm near the middle) starts close.
    let start = zoom_for(&Town::new());
    assert!(start < 0.7, "a new village starts close: {start}");
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(1440.0, 810.0);
    sim.run(100.0);
    assert_eq!(sim.world().resource::<CamView>().zoom, start);
    // Buildings out by the plot's edges: the camera eases out to the grown view.
    {
        let world = sim.world_mut();
        let mut town = world.resource_mut::<Town>();
        let far = Building { id: 90, kind: Kind::GoldMine, level: 1, x: 0, z: 0, ..Building::default() };
        town.buildings.push(far);
        let grown = zoom_for(&town);
        assert_eq!(grown, ZOOM_GROWN);
    }
    sim.run(300.0);
    let mid = sim.world().resource::<CamView>().zoom;
    assert!(mid > start && mid < ZOOM_GROWN, "easing, not a jump: {mid}");
    sim.run(3000.0);
    assert_eq!(sim.world().resource::<CamView>().zoom, ZOOM_GROWN);
    // Once the player zooms by hand, the camera stops following.
    sim.input(InputEvent::Wheel { dx: 0.0, dy: -100.0, at_ms: 3410.0, player: 0 });
    sim.run(100.0);
    let hand = sim.world().resource::<CamView>().zoom;
    assert!(hand != ZOOM_GROWN, "the wheel zoomed: {hand}");
    assert!(!sim.world().resource::<CamView>().auto);
    sim.run(1000.0);
    assert_eq!(sim.world().resource::<CamView>().zoom, hand);
}

#[test]
fn a_drag_keeps_the_ground_under_the_finger() {
    let view = Vec2::new(1440.0, 810.0);
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(view.x, view.y);
    sim.run(100.0);
    // Empty ground (a press on a building carries the building instead).
    let start = Vec2::new(300.0, 300.0);
    // Short enough to stay inside the pan limit.
    let end = Vec2::new(450.0, 380.0);
    let before = ground_at(view, start, &sim.world().resource::<CamView>()).unwrap();
    let mut t = 100.0;
    let send = |sim: &mut Sim<Village>, phase, at: Vec2, d: Vec2, t: f64| {
        sim.input(InputEvent::Pointer {
            id: 1, phase, x: at.x, y: at.y, dx: d.x, dy: d.y, buttons: 1, at_ms: t, player: 0,
        });
    };
    send(&mut sim, PointerPhase::Down, start, Vec2::ZERO, t);
    sim.run(34.0);
    let step = (end - start) / 10.0;
    for i in 1..=10 {
        t += 34.0;
        send(&mut sim, PointerPhase::Move, start + step * i as f32, step, t);
        sim.run(34.0);
    }
    t += 34.0;
    send(&mut sim, PointerPhase::Up, end, Vec2::ZERO, t);
    sim.run(100.0);
    let after = ground_at(view, end, &sim.world().resource::<CamView>()).unwrap();
    let off = (after - before).length();
    assert!(off < 1.0, "the ground slipped {off} m under the finger");
}

/// A slice-1 save, captured before slice 2 changed anything. It must always load.
const V1_SAVE: &str = "v1|200|500,350,50,0,3;1,0,1,13,13,0,0,0,0;2,1,0,9,9,10200,200,0,200";

#[test]
fn a_slice_one_save_still_loads_with_an_empty_army() {
    let mut sim = new_sim();
    sim.post(format!("load 9000 {V1_SAVE}@9000"));
    sim.run(100.0);
    let town = sim.world().resource::<Town>();
    // Migration v11 adds a Lodge for the Keep's old mason.
    assert_eq!(town.buildings.len(), 3);
    assert_eq!(town.buildings[1].kind, Kind::GoldMine);
    assert_eq!(town.buildings[2].kind, Kind::BuilderHut);
    assert_eq!(town.army, vec![0, 0, 0, 0, 0, 0, 0]);
    assert!(town.queue.is_empty());
}

fn army_town() -> Town {
    let mut t = town_with(1000, 1000);
    let now = 0;
    let b = t.place(Kind::Barracks, 0, 0, now).unwrap();
    t.skip(b, now, Pay::Gems).unwrap();
    let c = t.place(Kind::ArmyCamp, 5, 0, now).unwrap();
    t.skip(c, now, Pay::Gems).unwrap();
    t.elixir = 1000;
    t
}

#[test]
fn new_kinds_go_at_the_end_so_old_saves_keep_their_buildings() {
    assert_eq!(&KINDS[..6], &[
        Kind::TownHall, Kind::GoldMine, Kind::ElixirCollector,
        Kind::GoldStorage, Kind::ElixirStorage, Kind::BuilderHut,
    ]);
}

#[test]
fn training_needs_a_barracks_costs_elixir_and_takes_time() {
    let mut t = town_with(1000, 1000);
    assert_eq!(t.can_train(Troop::Fighter), Err("Build a Barracks".into()));
    let mut t2 = army_town();
    assert_eq!(t2.housing_cap(), 20);
    t2.train(Troop::Fighter, 0).unwrap();
    t2.train(Troop::Fighter, 0).unwrap();
    // Classic Clash: a Barbarian costs 15 Elixir and trains in 20 s.
    assert_eq!(t2.elixir, 970);
    assert_eq!(t2.training_left(0), 20);
    t2.settle(19_999);
    assert_eq!(t2.trained(Troop::Fighter), 0);
    t2.settle(20_000);
    assert_eq!(t2.trained(Troop::Fighter), 1);
    t2.settle(40_000);
    assert_eq!(t2.trained(Troop::Fighter), 2);
    assert!(t2.queue.is_empty());
    // Clash's Barracks levels: Archers at 2, Giants (Lancers) at 3.
    assert_eq!(t2.can_train(Troop::Archer), Err("Needs Barracks level 2".into()));
    assert_eq!(t2.can_train(Troop::Brute), Err("Needs Barracks level 3".into()));
    t.gold = 0;
}

/// Hurry training (owner 2026-12-02): "Finish now" trains the whole queue at
/// once for Crowns or Knowledge, on the buildings' finish-now curve.
#[test]
fn finish_now_trains_the_whole_queue_for_crowns_or_knowledge() {
    let mut t = army_town();
    assert_eq!(t.train_skip_cost(0), None, "nothing queued, nothing to finish");
    assert_eq!(t.finish_training(0, Pay::Gems), Err("Nothing training".into()));
    for _ in 0..20 {
        t.train(Troop::Fighter, 0).unwrap();
    }
    // 20 Footmen × 20 s = 400 s; 5 s in, 395 s are left.
    assert_eq!(t.queue_left(5_000), 395);
    assert_eq!(t.train_skip_cost(5_000), Some(gems_for(395)));
    let price = gems_for(395);
    assert!(price >= 2, "past 246 s it costs more than 1");
    // Too few Crowns: refused, nothing changes.
    t.gems = price - 1;
    t.knowledge = 0;
    assert_eq!(t.finish_training(5_000, Pay::Gems), Err(format!("Need {price} Crowns")));
    assert_eq!(t.finish_training(5_000, Pay::Knowledge), Err(format!("Need {price} Knowledge")));
    assert_eq!(t.queue.len(), 20);
    // With Knowledge: every queued troop joins the army now.
    t.knowledge = price + 3;
    t.finish_training(5_000, Pay::Knowledge).unwrap();
    assert_eq!((t.knowledge, t.gems), (3, price - 1));
    assert_eq!(t.trained(Troop::Fighter), 20);
    assert!(t.queue.is_empty());
    assert_eq!(t.queue_left(5_000), 0);
    // One troop left: the 1-Crown floor, paid in Crowns.
    t.army = vec![19, 0, 0];
    t.train(Troop::Fighter, 10_000).unwrap();
    assert_eq!(t.train_skip_cost(10_000), Some(1));
    t.finish_training(10_000, Pay::Gems).unwrap();
    assert_eq!((t.gems, t.trained(Troop::Fighter)), (price - 2, 20));
}

#[test]
fn housing_counts_queued_troops_and_cancelling_refunds_in_full() {
    let mut t = army_town();
    // The queue holds a whole army: only housing (20) limits it, and queued troops count.
    for _ in 0..20 {
        t.train(Troop::Fighter, 0).unwrap();
    }
    assert_eq!(t.housing_used(), 20);
    assert_eq!(t.can_train(Troop::Fighter), Err("Muster Ground full".into()));
    t.settle(400_000);
    assert_eq!(t.trained(Troop::Fighter), 20);
    assert_eq!(t.can_train(Troop::Fighter), Err("Muster Ground full".into()));
    assert!(QUEUE_MAX as u32 >= Kind::ArmyCamp.housing(MAX_LEVEL) * Kind::ArmyCamp.max_count(MAX_LEVEL) as u32);
    let mut q = army_town();
    q.train(Troop::Fighter, 0).unwrap();
    q.train(Troop::Fighter, 0).unwrap();
    let before = q.elixir;
    q.cancel_training(0, 3_000).unwrap();
    assert_eq!(q.elixir, before + 15);
    assert_eq!(q.training_left(3_000), 20, "the next one starts from the cancel");
}

#[test]
fn training_finishes_while_away() {
    let mut sim = new_sim();
    sim.run(50.0);
    {
        let mut town = sim.world_mut().resource_mut::<Town>();
        *town = army_town();
    }
    sim.post("train fighter");
    sim.post("train fighter");
    sim.post("train fighter");
    sim.run(50.0);
    sim.post("away 60");
    sim.run(50.0);
    assert_eq!(sim.world().resource::<Town>().trained(Troop::Fighter), 3);
}

#[test]
fn the_army_round_trips_through_the_save_text() {
    let mut t = army_town();
    t.train(Troop::Fighter, 0).unwrap();
    t.settle(5_000);
    t.train(Troop::Fighter, 5_000).unwrap();
    let back = Town::decode(&t.encode()).unwrap();
    assert_eq!(back, t);
    // Army parts that aren't troops are refused; a missing or extra troop
    // count is padded or truncated, and an army over its housing is trimmed.
    let text = t.encode();
    let (head, _) = text.split_once('#').unwrap();
    for bad in ["#0,0,0,0#7", "#0,x,0,0#", "#0,0,0,0#0,9"] {
        assert!(Town::decode(&format!("{head}{bad}")).is_none(), "{bad}");
    }
    assert_eq!(Town::decode(&format!("{head}#1,2#0")).unwrap().army, vec![1, 0, 0, 0, 0, 0, 0]);
    assert_eq!(Town::decode(&format!("{head}#1,1,1,4,2,0,0,3,5#0")).unwrap().army, vec![1, 1, 1, 4, 2, 0, 0]);
    let over = Town::decode(&format!("{head}#99,0,0,0#")).unwrap();
    assert_eq!((over.army[0], over.housing_used()), (20, 20));
}

#[test]
fn dev_shortcuts_fill_storage_and_raise_the_town_hall() {
    let mut t = Town::bare();
    t.dev_rich();
    assert_eq!((t.gold, t.elixir), t.caps());
    t.dev_town_hall(0);
    assert_eq!(t.town_hall_level(), 2);
    assert_eq!(Kind::ArcherTower.max_count(t.town_hall_level()), 1);
}

// ---- Raids (SPEC-2 G5/G6) ----

fn raid_world() -> Sim<Village> {
    let mut sim = new_sim();
    sim.run(50.0);
    let mut t = army_town();
    t.army = vec![8, 0, 0];
    *sim.world_mut().resource_mut::<Town>() = t;
    sim
}

#[test]
fn a_raid_needs_troops() {
    let mut sim = new_sim();
    sim.run(50.0);
    command(sim.world_mut(), "attack 0");
    assert!(!fight::active(sim.world()));
    assert_eq!(sim.world().resource::<Ui>().toast, "Train troops first: tap Army (the helmet)");
}

#[test]
fn a_whole_raid_takes_troops_brings_loot_home_and_keeps_stars() {
    let mut sim = raid_world();
    let gold_before = sim.world().resource::<Town>().gold;
    command(sim.world_mut(), "attack 0");
    assert!(fight::active(sim.world()));
    // Inside the red border (round the Bandit Camp's Keep) is refused and takes nothing.
    let keep = village_logic::battle::level_plan(0)[0];
    command(sim.world_mut(), &format!("tap {} {}", keep.x + 1, keep.z + 1));
    assert_eq!(sim.world().resource::<Town>().army[0], 8);
    for x in 0..8 {
        command(sim.world_mut(), &format!("tap {x} 0"));
    }
    assert_eq!(sim.world().resource::<Town>().army[0], 0, "dropped troops leave the army at once");
    // Village commands do nothing mid-raid.
    let gems = sim.world().resource::<Town>().gems;
    command(sim.world_mut(), "skip gems");
    command(sim.world_mut(), "buy goldmine");
    assert_eq!(sim.world().resource::<Town>().gems, gems);
    assert!(sim.world().resource::<Ui>().placing.is_empty());
    // Fight it out (3 minutes at most).
    sim.run(190_000.0);
    let r = sim.world().resource::<fight::Fight>().result.clone().expect("the raid ended");
    assert_eq!((r.stars, r.percent, r.used), (3, 100, 8));
    let town = sim.world().resource::<Town>();
    assert_eq!(town.gold, gold_before + r.gold);
    assert_eq!((town.stars[0], town.taken_gold[0], town.taken_grain[0]), (3, 500, 500));
    drop(town);
    let hud = hud(sim.world(), now_ms(sim.world()), String::new());
    assert!(hud.has_result && hud.result_stars == 3);
    command(sim.world_mut(), "home");
    assert!(!fight::active(sim.world()));
    assert_eq!(hud_after(&sim).campaign[0].stars, 3);
}

/// The Footman is its animated model (t1a): it runs to its target, then swings.
#[test]
fn a_dropped_footman_runs_then_swings() {
    let mut sim = raid_world();
    command(sim.world_mut(), "attack 0");
    command(sim.world_mut(), "tap 0 0");
    sim.run(200.0);
    let clip_of = |sim: &Sim<Village>| {
        let w = sim.world();
        let e = w.resource::<fight::Fight>().units[0];
        assert_eq!(w.get::<Mesh>(e).map(|m| m.clone()), Some(Mesh::asset(fight::FOOTMAN_MODEL)));
        w.get::<Animation>(e).map(|a| a.clip.clone()).unwrap_or_default()
    };
    assert_eq!(clip_of(&sim), "Run");
    let mut seen_stab = false;
    for _ in 0..120 {
        sim.run(500.0);
        if clip_of(&sim) == "Attack" {
            seen_stab = true;
            break;
        }
    }
    assert!(seen_stab, "the Footman reached a building and swung");
}

/// The Ballista in two (ART chat 2026-12-09): in a raid only its crossbow (ballista_top)
/// turns, through more than one aim, while every platform (ballista_base)
/// stays exactly where it was drawn, unturned.
#[test]
fn in_a_raid_only_the_ballistas_crossbow_turns() {
    let mut sim = raid_world();
    command(sim.world_mut(), "attack 0");
    for _ in 0..4 {
        command(sim.world_mut(), "tap 0 0");
    }
    for _ in 0..4 {
        command(sim.world_mut(), "tap 0 39");
    }
    let mesh = |sim: &Sim<Village>, e: Entity| sim.world().get::<Mesh>(e).map(|m| m.clone());
    let mut bases: Vec<(Entity, Transform)> = Vec::new();
    let (mut yaws, mut frames) = (Vec::<f32>::new(), 0);
    for frame in 0..(30 * 30) {
        sim.run(1000.0 / 30.0);
        let w = sim.world();
        let now: Vec<(Entity, Transform)> = w
            .query::<&Mesh>()
            .iter()
            .filter(|(_, m)| matches!(m, Mesh::Asset(n) if n == "kit_cannon_base.model"))
            .map(|(e, _)| (e, *w.get::<Transform>(e).unwrap()))
            .collect();
        for (e, t) in now {
            assert_eq!(t.rotation, Quat::IDENTITY, "frame {frame}: a Ballista's platform turned");
            match bases.iter().find(|(b, _)| *b == e) {
                Some((_, was)) => assert_eq!(*was, t, "frame {frame}: a Ballista's platform moved"),
                None => bases.push((e, t)),
            }
        }
        let f = w.resource::<fight::Fight>();
        let Some(b) = f.battle.as_ref() else { continue };
        for t in f.turrets.iter().filter(|t| b.targets[t.index as usize].kind == Kind::Cannon) {
            frames += 1;
            assert_eq!(t.parts.len(), 1);
            let top = mesh(&sim, t.parts[0]);
            assert!(matches!(&top, Some(Mesh::Asset(n)) if n.starts_with("kit_cannon_") && n != "kit_cannon_base.model"), "frame {frame}: the turret turns {top:?}");
            if yaws.iter().all(|y| (y - t.yaw).abs() > 0.2) {
                yaws.push(t.yaw);
            }
        }
    }
    assert!(!bases.is_empty(), "the camp has no Ballista drawn");
    assert!(frames > 0, "no Ballista was a turret");
    assert!(yaws.len() >= 2, "the crossbow never aimed two ways: {yaws:?}");
}

/// Clash's border (owner, art 1b): the no-drop mask shows until the first
/// drop, fades out over half a second, comes back whole on a refused drop for
/// two seconds (each refusal starts that again), then fades out again.
#[test]
fn the_no_drop_border_shows_before_the_first_drop_and_on_a_refused_one() {
    assert_eq!(mask_alpha(5_000, 0, 0), 1.0);
    assert_eq!(mask_alpha(5_000, 5_000, 0), 1.0);
    assert!((mask_alpha(5_250, 5_000, 0) - 0.5).abs() < 1e-6);
    assert_eq!(mask_alpha(5_500, 5_000, 0), 0.0);
    assert_eq!(mask_alpha(8_000, 5_000, 6_000), 1.0);
    assert!((mask_alpha(8_250, 5_000, 6_000) - 0.5).abs() < 1e-6);
    assert_eq!(mask_alpha(8_600, 5_000, 6_000), 0.0);

    let mut sim = raid_world();
    command(sim.world_mut(), "attack 0");
    sim.run(300.0);
    let alpha = |sim: &Sim<Village>| hud_after(sim).raid_mask_alpha;
    assert!(hud_after(&sim).raid_mask > 0);
    assert_eq!(alpha(&sim), 1.0, "shown before the first drop");
    let drawn = |sim: &Sim<Village>| sim.world().resource::<Shown>().mask.len();
    assert!(drawn(&sim) > 0);
    command(sim.world_mut(), "tap 0 0");
    sim.run(1_000.0);
    assert!(!sim.world().resource::<fight::Fight>().battle.as_ref().unwrap().units.is_empty(), "the drop landed");
    assert_eq!(alpha(&sim), 0.0, "faded out a second after the first drop");
    assert_eq!(drawn(&sim), 0);
    assert!(hud_after(&sim).raid_mask > 0, "the mask itself is unchanged (drops are still refused in it)");
    // A drop on the Keep (the middle) is refused: the border shows whole again.
    command(sim.world_mut(), "tap 20 20");
    assert!(sim.world().resource::<Ui>().toast.starts_with("Too close"), "{}", sim.world().resource::<Ui>().toast);
    sim.run(100.0);
    assert_eq!(alpha(&sim), 1.0, "back on a refused drop");
    assert!(drawn(&sim) > 0);
    sim.run(1_500.0);
    assert_eq!(alpha(&sim), 1.0, "held for two seconds");
    sim.run(1_500.0);
    assert_eq!(alpha(&sim), 0.0, "faded out again");
    assert_eq!(drawn(&sim), 0);
}

fn hud_after(sim: &Sim<Village>) -> Hud {
    hud(sim.world(), now_ms(sim.world()), String::new())
}

/// A release (production-trust) build never turns dev shortcuts on, whatever
/// the page sends: `devHarness` in a player's storage only posts `devmode on`.
/// `test-rust` builds with development trust (dev mode works);
/// tools/check-release-dev.sh builds this test with production trust, as the
/// release build is made, and sets STONEHAVEN_EXPECT_RELEASE=1: then nothing
/// the page sends turns dev mode on, and no dev command does anything.
#[test]
fn devmode_is_ignored_in_a_release_build() {
    assert!(release_trust(Some("production")));
    for t in [None, Some("development"), Some("prod"), Some("productionx"), Some("")] {
        assert!(!release_trust(t), "{t:?} is not a release build");
    }
    assert!(!dev_allowed(true, true), "a release build ignores devmode on");
    assert!(dev_allowed(false, true) && !dev_allowed(false, false));
    let expect_release = std::env::var("STONEHAVEN_EXPECT_RELEASE").as_deref() == Ok("1");
    assert_eq!(RELEASE, expect_release, "the build's trust is the one this run asked for");
    let mut sim = new_sim();
    let th = sim.world().resource::<Town>().town_hall_level();
    sim.post("devmode on");
    sim.run(100.0);
    sim.post("dev th");
    sim.post("review");
    sim.run(100.0);
    let h = hud_after(&sim);
    assert_eq!(h.dev, !RELEASE);
    if RELEASE {
        assert_eq!(sim.world().resource::<Town>().town_hall_level(), th, "dev th does nothing");
        assert_eq!(sim.world().resource::<Town>().knowledge, 0, "review does nothing");
    } else {
        assert_eq!(sim.world().resource::<Town>().knowledge, 1, "the dev review pays 1 Knowledge");
    }
}

#[test]
fn surrender_ends_the_raid_with_what_was_won() {
    let mut sim = raid_world();
    command(sim.world_mut(), "attack 0");
    command(sim.world_mut(), "tap 0 0");
    command(sim.world_mut(), "surrender");
    sim.run(100.0);
    let r = sim.world().resource::<fight::Fight>().result.clone().unwrap();
    assert_eq!((r.stars, r.used), (0, 1));
    assert_eq!(sim.world().resource::<Town>().army[0], 7);
}

#[test]
fn time_away_does_not_move_the_raid_clock() {
    let mut sim = raid_world();
    command(sim.world_mut(), "attack 0");
    command(sim.world_mut(), "tap 0 0");
    let before = sim.world().resource::<fight::Fight>().battle.as_ref().unwrap().tick;
    away(sim.world_mut(), 3_600_000);
    let after = sim.world().resource::<fight::Fight>().battle.as_ref().unwrap().tick;
    assert_eq!(before, after);
    // Every published raid number is sane.
    let h = hud_after(&sim);
    assert!(h.raiding && h.raid_secs <= 180 && h.raid_percent <= 100 && h.raid_stars <= 3);
}

#[test]
fn a_save_mid_raid_keeps_the_army_reduced_and_brings_no_loot() {
    let mut sim = raid_world();
    command(sim.world_mut(), "attack 0");
    command(sim.world_mut(), "tap 0 0");
    command(sim.world_mut(), "tap 1 0");
    let text = sim.world().resource::<Town>().encode();
    let back = Town::decode(&text).unwrap();
    assert_eq!(back.army[0], 6);
    assert_eq!(back.stars[0], 0);
}


// ---- Study (SPEC-3 T2) ----

const DAY: u32 = 20_000;
const H: u64 = 3_600_000;

#[test]
fn server_study_events_pay_exactly_what_they_say() {
    let mut t = town_with(0, 0);
    // Knowledge: the server's number, no local maths.
    assert_eq!(t.apply_study("knowledge", 30, DAY, 0), "📚 +30 Knowledge from Anki");
    assert_eq!(t.knowledge, 30);
    // Chests 1 to 4 are the 10/30/60/90-minute tiers; 5 (queue cleared) pays like tier 2.
    let th = u32::from(t.town_hall_level());
    let g = t.gold;
    assert!(t.apply_study("chest", 1, DAY, 0).contains("10-minute chest"));
    assert_eq!(t.gold - g, CHEST_PAY[0] * th);
    let g = t.gold;
    assert!(t.apply_study("chest", 5, DAY, 0).contains("Queue-cleared chest"));
    assert_eq!(t.gold - g, CHEST_PAY[1] * th);
    // Out-of-range chests and unknown kinds pay nothing.
    let g = t.gold;
    assert_eq!(t.apply_study("chest", 6, DAY, 0), "");
    assert_eq!(t.apply_study("chest", 0, DAY, 0), "");
    assert_eq!(t.apply_study("review", 50, DAY, 0), "");
    assert_eq!((t.gold, t.knowledge), (g, 30));
    // 4 am local rollover: 03:59 and 04:00 on the same UTC date are different review days.
    let midnight = 1_764_288_000_000u64; // 2025-11-28 00:00 UTC
    assert_eq!(review_day(midnight + 4 * H - 60_000, 0) + 1, review_day(midnight + 4 * H, 0));
    // Offsets move it: 04:00 in UTC-7 is 11:00 UTC.
    assert_eq!(review_day(midnight + 11 * H, -420), review_day(midnight + 4 * H, 0));
}

#[test]
fn the_streak_is_the_servers_and_raises_chests_and_week_chests_pay_once_each() {
    let mut t = town_with(0, 0);
    assert_eq!(t.apply_study("streak", 6, DAY + 5, 0), "🔥 6-day study streak");
    assert_eq!(t.study.streak_on(DAY + 5), 6);
    // The streak bonus: +10% a day on chests.
    let th = u32::from(t.town_hall_level());
    let g = t.gold;
    t.apply_study("chest", 1, DAY + 5, 0);
    let base = CHEST_PAY[0] * th;
    assert_eq!(t.gold - g, base + base * 6 / 10);
    let gems = t.gems;
    assert!(t.apply_study("week_chest", 7, DAY + 6, 0).contains("Week chest"));
    assert_eq!(t.gems, gems + 25);
    // A broken streak (the server sends 0) says nothing and shows 0.
    assert_eq!(t.apply_study("streak", 0, DAY + 8, 0), "");
    assert_eq!(t.study.streak_on(DAY + 8), 0);
}

#[test]
fn power_hours_double_production_and_capacity_then_expire() {
    let mut t = town_with(1000, 1000);
    let id = t.place(Kind::GoldMine, 0, 0, 0).unwrap();
    t.settle(20_000);
    let mark = t.get(id).unwrap().mark;
    // One power hour starting now.
    t.apply_study("power", 1, DAY, mark);
    assert!(t.study.powered(mark) && !t.study.powered(mark + H));
    let b = t.get(id).unwrap().clone();
    // Level 1 makes 200/h and holds 1,000: in power it makes 400/h and holds 2,000.
    assert_eq!(b.waiting_in(mark + 30 * MIN, t.power()), 200);
    assert_eq!(b.waiting_in(mark + 20 * HOUR, t.power()), 2000);
    assert_eq!(b.waiting(mark + 20 * HOUR), 1000, "without the window: normal cap");
    // More hours extend the running window; one event adds at most 4.
    t.apply_study("power", 9, DAY, mark);
    assert_eq!(t.study.power_until, mark + 5 * H);
}

#[test]
fn training_is_twice_as_fast_in_a_power_hour() {
    let mut t = army_town();
    let normal = t.train_ms(Troop::Fighter, 0);
    t.apply_study("power", 1, DAY, 0);
    assert_eq!(t.train_ms(Troop::Fighter, 0) * 2, normal);
    assert_eq!(t.train_ms(Troop::Fighter, H), normal);
}

#[test]
fn a_save_without_study_still_loads_and_bad_study_is_refused() {
    let t = town_with(500, 500);
    let text = t.encode();
    let old: Vec<&str> = text.split('#').collect();
    let pre_study = old[..5].join("#");
    assert_eq!(Town::decode(&pre_study).unwrap().study, Study::default());
    assert!(Town::decode(&format!("{pre_study}#1,2,3")).is_none());
    assert!(Town::decode(&format!("{pre_study}#1,2,3,4,5,6,7,8,x")).is_none());
}

#[test]
fn a_power_hour_bank_above_the_normal_cap_survives_save_and_reload() {
    let mut t = town_with(1000, 1000);
    let id = t.place(Kind::GoldMine, 0, 0, 0).unwrap();
    t.settle(20_000);
    let mark = t.get(id).unwrap().mark;
    t.apply_study("power", 1, DAY, mark);
    // A second power hour banks every mine at its doubled cap.
    t.apply_study("power", 1, DAY, mark + 20 * HOUR);
    assert_eq!(t.get(id).unwrap().banked_milli, 2_000_000);
    let back = Town::decode(&t.encode()).expect("a power-hour bank must reload");
    assert_eq!(back.get(id).unwrap().banked_milli, 2_000_000);
}

// ---- Cloud save (SPEC-3 T3) ----

fn net(sim: &mut Sim<Village>, line: &str) {
    sim.bind(
        &[Value::Number(7.0), Value::Bool(false), Value::Bool(false), Value::Number(1_795_850_000_000.0), Value::str(line)],
        None,
    )
    .unwrap();
    sim.run(100.0);
}

fn ask(sim: &Sim<Village>) -> String {
    sim.world().resource::<village_logic::cloud::Cloud>().ask.clone()
}

/// Accepts any save going up now (the Keep's trickle changes the village
/// once a minute, so a save can come just before a poll).
fn accept_saves(sim: &mut Sim<Village>, version: u32) {
    while ask(sim).contains("\tsave\t") {
        let id = ask(sim).split('\t').next().unwrap().to_string();
        net(sim, &format!("{id}\tok\t{version}"));
    }
}

#[test]
fn cloud_joins_signs_in_counts_anki_reviews_once_and_uploads_with_its_version() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    assert!(ask(&sim).starts_with("1\tjoin"), "{:?}", ask(&sim));
    net(&mut sim, "1\tok\tp@players.invalid\tsecret");
    assert_eq!(ask(&sim), "2\tsignin\t\tp@players.invalid\tsecret");
    net(&mut sim, "2\tok\tTOKEN");
    assert!(ask(&sim).starts_with("3\tstate\tTOKEN"));
    // No cloud save yet, and 12 Knowledge from Anki waiting (event 5).
    let k = sim.world().resource::<Town>().knowledge;
    net(&mut sim, "3\tok\t0\t5:knowledge:12:20000\t");
    assert_eq!(sim.world().resource::<Town>().knowledge, k + 12);
    assert_eq!(sim.world().resource::<Town>().study.last_event, 5);
    // The same event again (say after a reload before the server heard) counts nothing.
    sim.run(6000.0);
    let up = ask(&sim);
    assert!(up.starts_with(&format!("4\tsave\tTOKEN\t0\t{SAVE_CONTRACT}\t5\tv2|")) && up.ends_with("\t0"), "{up:?}");
    net(&mut sim, "4\tok\t1");
    {
        let c = sim.world().resource::<village_logic::cloud::Cloud>();
        assert_eq!((c.version, c.applied.len()), (1, 0));
    }
    // Nothing changed: nothing more goes up.
    sim.run(12_000.0);
    assert_eq!(ask(&sim), "");
}

#[test]
fn a_cloud_conflict_loads_the_other_devices_save() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    assert!(ask(&sim).starts_with("1\tsignin"));
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, "2\tok\t0\t\t");
    sim.post("devmode on");
    sim.post("dev rich");
    sim.run(6000.0);
    assert!(ask(&sim).starts_with("3\tsave\tTOKEN\t0\t"));
    // Another device saved a village with 777 gold first.
    let mut other = Town::bare();
    other.gold = 777;
    let text = format!("v2|5000|{}@1795850001000", other.encode());
    net(&mut sim, &format!("3\tconflict\t4\t{text}"));
    // A conflict fetches the cloud save again and takes it, whatever its time.
    assert!(ask(&sim).starts_with("4\tstate\tTOKEN"), "{:?}", ask(&sim));
    net(&mut sim, &format!("4\tok\t4\t\t{text}"));
    assert_eq!(sim.world().resource::<Town>().gold, 777);
    assert_eq!(sim.world().resource::<village_logic::cloud::Cloud>().version, 4);
}

#[test]
fn a_conflict_during_a_raid_waits_and_never_overwrites_the_newer_save() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, "2\tok\t0\t\t");
    let mut t = army_town();
    t.army = vec![8, 0, 0];
    *sim.world_mut().resource_mut::<Town>() = t;
    sim.run(6000.0);
    assert!(ask(&sim).starts_with("3\tsave"));
    sim.post("attack 0");
    sim.run(100.0);
    net(&mut sim, "3\tconflict\t9\tv2|1|x@1");
    // Mid-raid: no fetch, and above all no save over version 9.
    sim.run(20_000.0);
    assert_eq!(ask(&sim), "");
    assert!(village_logic::fight::active(sim.world()));
    sim.post("surrender");
    sim.run(200.0);
    sim.post("home");
    sim.run(200.0);
    assert!(ask(&sim).starts_with("4\tstate"), "{:?}", ask(&sim));
}

#[test]
fn anki_reviews_lost_to_a_conflict_are_counted_from_the_winning_save() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    let k = sim.world().resource::<Town>().knowledge;
    net(&mut sim, "2\tok\t3\t5:knowledge:10:20000\t");
    assert_eq!(sim.world().resource::<Town>().knowledge, k + 10);
    sim.run(6000.0);
    assert!(ask(&sim).starts_with(&format!("3\tsave\tTOKEN\t3\t{SAVE_CONTRACT}\t5\t")), "{:?}", ask(&sim));
    // Another device won with a save that never counted event 5.
    let other = Town::bare();
    let text = format!("v2|5000|{}@1795850001000", other.encode());
    net(&mut sim, &format!("3\tconflict\t4\t{text}"));
    net(&mut sim, &format!("4\tok\t4\t5:knowledge:10:20000\t{text}"));
    assert_eq!(sim.world().resource::<Town>().knowledge, 10, "event 5 counted into the adopted save");
    sim.run(6000.0);
    assert!(ask(&sim).starts_with(&format!("5\tsave\tTOKEN\t4\t{SAVE_CONTRACT}\t5\t")), "{:?}", ask(&sim));
}

fn signed_in(sim: &mut Sim<Village>) {
    net(sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("tz -420");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(sim, "1\tok\tTOKEN");
    assert_eq!(ask(sim), "2\tstate\tTOKEN\t-420", "get_state carries the UTC offset (visits)");
    net(sim, "2\tok\t0\t\t");
}

#[test]
fn every_study_event_pays_once_even_across_a_reload() {
    let mut sim = new_sim();
    signed_in(&mut sim);
    sim.run(6000.0);
    let up = ask(&sim);
    assert!(up.starts_with("3\tsave\tTOKEN\t0\t") && up.ends_with("\t-420"), "{up:?}");
    net(&mut sim, "3\tok\t1");
    let (k, g) = (sim.world().resource::<Town>().knowledge, sim.world().resource::<Town>().gold);
    // The 60 s poll brings Knowledge, a chest, a power hour and the streak.
    sim.run(61_000.0);
    accept_saves(&mut sim, 1);
    assert!(ask(&sim).contains("\tstate\tTOKEN"), "{:?}", ask(&sim));
    let id = ask(&sim).split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\tok\t1\t11:streak:2:20000,12:knowledge:30:20000,13:chest:1:20000,14:power:1:20000\t"));
    {
        let t = sim.world().resource::<Town>();
        assert_eq!((t.knowledge, t.study.streak, t.study.last_event), (k + 30, 2, 14));
        assert!(t.gold > g);
    }
    assert!(sim.world().resource::<Ui>().toast.contains("+30 Knowledge"));
    // The same events again (the server hadn't heard yet): nothing pays twice, and they get marked applied.
    let (k, g) = (sim.world().resource::<Town>().knowledge, sim.world().resource::<Town>().gold);
    let keep = sim.world().resource::<Town>().encode();
    sim.world_mut().resource_mut::<village_logic::cloud::Cloud>().applied.clear();
    sim.world_mut().resource_mut::<village_logic::cloud::Cloud>().step = village_logic::cloud::Step::Fetch;
    sim.run(100.0);
    let id = ask(&sim).split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\tok\t1\t11:streak:2:20000,12:knowledge:30:20000,13:chest:1:20000,14:power:1:20000\t"));
    assert_eq!((sim.world().resource::<Town>().knowledge, sim.world().resource::<Town>().gold), (k, g));
    assert_eq!(sim.world().resource::<village_logic::cloud::Cloud>().applied, vec![11, 12, 13, 14]);
    // A reloaded save keeps the newest event counted.
    assert_eq!(Town::decode(&keep).unwrap().study.last_event, 14);
}

#[test]
fn the_poll_waits_out_a_raid() {
    let mut sim = new_sim();
    signed_in(&mut sim);
    let mut t = army_town();
    t.army = vec![8, 0, 0];
    *sim.world_mut().resource_mut::<Town>() = t;
    sim.run(6000.0);
    let id = ask(&sim).split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\tok\t1"));
    sim.post("attack 0");
    sim.run(100.0);
    sim.run(70_000.0);
    assert_eq!(ask(&sim), "", "no fetch mid-raid");
    sim.post("surrender");
    sim.run(200.0);
    sim.post("home");
    sim.run(6_000.0);
    assert!(ask(&sim).contains("\tstate\t") || ask(&sim).contains("\tsave\t"), "{:?}", ask(&sim));
}

#[test]
fn a_state_reply_landing_mid_raid_waits_for_the_raid_to_end() {
    let mut sim = new_sim();
    signed_in(&mut sim);
    let mut t = army_town();
    t.army = vec![8, 0, 0];
    *sim.world_mut().resource_mut::<Town>() = t;
    sim.run(6000.0);
    let id = ask(&sim).split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\tok\t1"));
    // The 60 s refresh goes out, then a raid starts before its answer lands.
    sim.run(61_000.0);
    let id = ask(&sim).split('\t').next().unwrap().to_string();
    assert!(ask(&sim).contains("\tstate\t"), "{:?}", ask(&sim));
    sim.post("attack 0");
    sim.run(100.0);
    assert!(village_logic::fight::active(sim.world()));
    let (gold, k) = (sim.world().resource::<Town>().gold, sim.world().resource::<Town>().knowledge);
    // Another device saved a newer village (777 gold), and 25 Knowledge waits.
    let mut other = Town::bare();
    other.gold = 777;
    let text = format!("v2|5000|{}@1795850001000", other.encode());
    let reply = format!("\tok\t5\t21:knowledge:25:20000\t{text}");
    net(&mut sim, &format!("{id}{reply}"));
    sim.run(20_000.0);
    {
        let w = sim.world();
        assert!(village_logic::fight::active(w), "the raid goes on");
        assert_eq!((w.resource::<Town>().gold, w.resource::<Town>().knowledge), (gold, k), "nothing applied mid-raid");
        let c = w.resource::<village_logic::cloud::Cloud>();
        assert_eq!(c.version, 1);
        assert!(c.applied.is_empty());
        assert!(!c.ask.contains("\tstate\t"), "no fetch mid-raid: {:?}", c.ask);
    }
    sim.post("surrender");
    sim.run(200.0);
    sim.post("home");
    sim.run(200.0);
    // Right after the raid: the fetch goes again, and its answer applies.
    assert!(ask(&sim).contains("\tstate\t"), "{:?}", ask(&sim));
    let id = ask(&sim).split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}{reply}"));
    let w = sim.world();
    assert_eq!(w.resource::<Town>().gold, 777);
    assert_eq!(w.resource::<Town>().knowledge, other.knowledge + 25);
    let c = w.resource::<village_logic::cloud::Cloud>();
    assert_eq!((c.version, c.applied.clone()), (5, vec![21]));
}

#[test]
fn link_anki_shows_a_code_and_the_study_panel_reads_the_servers_state() {
    let mut sim = new_sim();
    signed_in(&mut sim);
    sim.run(6000.0);
    net(&mut sim, "3\tok\t1");
    sim.post("study open");
    sim.run(100.0);
    assert_eq!(ask(&sim), "4\tanki\tTOKEN");
    net(&mut sim, "4\tok\t0");
    assert!(!hud_after(&sim).anki_linked && hud_after(&sim).anki_fetched);
    sim.post("anki link");
    sim.run(100.0);
    assert_eq!(ask(&sim), "5\tankicode\tTOKEN");
    net(&mut sim, "5\tok\tABCD2345");
    assert_eq!(hud_after(&sim).anki_code, "ABCD2345");
    // While the code shows, the panel checks every 5 s (still unpaired)...
    sim.run(5_100.0);
    accept_saves(&mut sim, 1);
    let a = ask(&sim);
    assert!(a.contains("\tanki\t"), "a 5 s pairing check: {a:?}");
    let id = a.split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\tok\t0"));
    assert_eq!(hud_after(&sim).anki_code, "ABCD2345");
    // ...and 5 s later the add-on has paired: linked, with today's numbers.
    sim.run(5_100.0);
    accept_saves(&mut sim, 1);
    let a = ask(&sim);
    assert!(a.contains("\tanki\t"), "{a:?}");
    let id = a.split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\tok\t1\t12\t15\t60\t0\t20\t4\t3\tNot counted: answers under 1.5 seconds (9)"));
    let h = hud_after(&sim);
    assert!(h.anki_linked);
    assert_eq!(h.anki_code, "");
    assert_eq!(h.anki_counted, "counted 12 of 15 minutes");
    assert_eq!(h.anki_queue, "4 of 20 due cards left");
    assert_eq!(h.anki_gap, "Not counted: answers under 1.5 seconds (9)");
    // Same cycle: the panel's state is followed at once by the events fetch.
    sim.run(100.0);
    accept_saves(&mut sim, 1);
    assert!(ask(&sim).contains("\tstate\t"), "events right after the panel's state: {:?}", ask(&sim));
    // Linked: back to the 60 s refresh (no 5 s checks).
    let id = ask(&sim).split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\tok\t1\t\t"));
    sim.run(10_000.0);
    accept_saves(&mut sim, 1);
    assert!(!ask(&sim).contains("\tanki\t"), "{:?}", ask(&sim));
    // Closed: no more state reads.
    sim.post("study close");
    sim.run(100.0);
    assert!(!sim.world().resource::<village_logic::cloud::Cloud>().anki_watch);
}

#[test]
fn a_qr_link_claim_goes_once_signed_in_and_says_so() {
    let mut sim = new_sim();
    // The page's arguments first (as a real page binds them before any message): the first bind
    // changes `seed`, which rebuilds the world, so a message posted before it would be wiped.
    net(&mut sim, "");
    // The page asked first ("Link this Anki to your village?" → Link), before sign-in finished.
    sim.post("anki claim AbCdEfGhIjKlMnOpQrStUv");
    signed_in(&mut sim);
    sim.run(100.0);
    let a = ask(&sim);
    assert!(a.ends_with("\tankiqr\tTOKEN\tAbCdEfGhIjKlMnOpQrStUv"), "{a:?}");
    let id = a.split('\t').next().unwrap().to_string();
    // The token expired: the player is told, nothing else changes.
    net(&mut sim, &format!("{id}\terror\tThat Anki link has expired or was already used. Scan the fresh QR code Anki shows."));
    assert_eq!(hud_after(&sim).anki_error, "That Anki link has expired or was already used. Scan the fresh QR code Anki shows.");
    // A fresh scan: claimed, and the toast says Anki finishes linking.
    sim.post("anki claim ZZZZ_-1234567890123456");
    sim.run(6000.0);
    accept_saves(&mut sim, 1);
    let a = ask(&sim);
    assert!(a.contains("\tankiqr\tTOKEN\tZZZZ_-1234567890123456"), "{a:?}");
    let id = a.split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\tok"));
    let h = hud_after(&sim);
    assert_eq!(h.anki_error, "");
    assert!(h.toast.contains("Anki is linking to this village"), "{:?}", h.toast);
    // Sent once: no second claim.
    sim.run(6000.0);
    accept_saves(&mut sim, 1);
    assert!(!ask(&sim).contains("ankiqr"), "{:?}", ask(&sim));
    // Junk in the link is dropped before it reaches the server.
    sim.post("anki claim <script>");
    sim.run(100.0);
    let c = sim.world().resource::<village_logic::cloud::Cloud>();
    // Queued, or already out (signed in and idle): either way only the clean token.
    assert!(c.anki_claim == "script" || c.anki_claim_sent == "script", "{:?} {:?}", c.anki_claim, c.anki_claim_sent);
}

#[test]
fn offline_keeps_playing_and_retries() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\toffline");
    assert_eq!(ask(&sim), "");
    assert!(sim.world().resource::<village_logic::cloud::Cloud>().status.contains("offline"));
    sim.run(16_000.0);
    assert!(ask(&sim).starts_with("2\tjoin"));
}

#[test]
fn signing_in_again_after_the_token_expires_keeps_newer_local_play() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, "2\tok\t0\t\t");
    sim.post("devmode on");
    sim.post("dev rich");
    sim.run(6000.0);
    let up = ask(&sim);
    let sent_text = up.split('\t').nth(6).unwrap().to_string();
    net(&mut sim, "3\tok\t1");
    // More play, then the token expires on the next upload.
    sim.post("dev army");
    sim.run(6000.0);
    assert!(ask(&sim).starts_with("4\tsave"));
    net(&mut sim, "4\tauth");
    net(&mut sim, "5\tok\tTOKEN2");
    // The cloud still holds this device's own upload (version 1): keep playing on the newer local village.
    let army_before = sim.world().resource::<Town>().army.clone();
    net(&mut sim, &format!("6\tok\t1\t\t{sent_text}"));
    assert_eq!(sim.world().resource::<Town>().army, army_before);
    sim.run(6000.0);
    assert!(ask(&sim).starts_with("7\tsave\tTOKEN2\t1\t"), "{:?}", ask(&sim));
}

#[test]
fn a_restore_code_moves_the_village_to_this_device() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred new@players.invalid pw");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, "2\tok\t0\t\t");
    // Bad codes never leave the device.
    sim.post("restore AB");
    sim.run(100.0);
    assert_eq!(ask(&sim), "");
    sim.post("restore abcd-2345");
    sim.run(100.0);
    assert_eq!(ask(&sim), "3\tclaim\t\tABCD2345");
    net(&mut sim, "3\terror\tno account has that code");
    assert!(sim.world().resource::<Ui>().toast.contains("no account has that code"));
    sim.post("restore ABCD2345");
    sim.run(100.0);
    net(&mut sim, "4\tok\told@players.invalid\tNEW/pw=");
    assert_eq!(ask(&sim), "5\tsignin\t\told@players.invalid\tNEW/pw=");
    net(&mut sim, "5\tok\tTOKEN2");
    // The other device's village (older than this one) still wins.
    let mut other = Town::bare();
    other.gold = 888;
    let text = format!("v2|5000|{}@1000", other.encode());
    net(&mut sim, &format!("6\tok\t7\t\t{text}"));
    assert_eq!(sim.world().resource::<Town>().gold, 888);
    assert_eq!(sim.world().resource::<village_logic::cloud::Cloud>().version, 7);
}

#[test]
fn the_restore_code_shows_once_made() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid pw");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.post("restorecode");
    net(&mut sim, "1\tok\tTOKEN");
    assert_eq!(ask(&sim), "2\tmkcode\tTOKEN");
    net(&mut sim, "2\tok\tQRST6789");
    assert_eq!(sim.world().resource::<village_logic::cloud::Cloud>().code, "QRST6789");
    assert_eq!(hud_after(&sim).restore_code, "QRST6789");
    assert!(ask(&sim).starts_with("3\tstate"));
}

#[test]
fn a_device_whose_village_moved_stops_saving_and_never_makes_a_copy() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred old@players.invalid pw");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, "2\tok\t3\t\t");
    sim.post("devmode on");
    sim.post("dev rich");
    sim.run(6000.0);
    assert!(ask(&sim).starts_with("3\tsave"));
    // The server refuses the save (moved), and the old password no longer signs in.
    net(&mut sim, "3\tauth");
    assert!(ask(&sim).starts_with("4\tsignin"));
    net(&mut sim, "4\tauth");
    sim.run(30_000.0);
    assert_eq!(ask(&sim), "", "no join, no upload");
    assert!(sim.world().resource::<village_logic::cloud::Cloud>().status.contains("moved"));
    // A code can still bring a village here.
    sim.post("restore ABCD2345");
    sim.run(100.0);
    assert!(ask(&sim).starts_with("5\tclaim"));
}

/// A signed-in device (ask 1 was its sign-in) with a fresh village loaded.
fn signed_in_sim() -> Sim<Village> {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("cred p@players.invalid pw");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim
}

fn cloud_of(sim: &Sim<Village>) -> impl std::ops::Deref<Target = village_logic::cloud::Cloud> + '_ {
    sim.world().resource::<village_logic::cloud::Cloud>()
}

#[test]
fn feedback_goes_up_with_its_context_and_the_save_once_signed_in() {
    let mut sim = signed_in_sim();
    sim.post("tap 3 4");
    sim.post("restore ABCD2345");
    sim.post("feedback idea 844x390 mid village more\twalls,\nplease \"now\"");
    sim.run(100.0);
    assert_eq!(cloud_of(&sim).feedback.len(), 1, "queued before sign-in finishes");
    net(&mut sim, "1\tok\tTOKEN");
    // The restore claim goes first (it was asked first), then the feedback.
    assert!(ask(&sim).contains("\tclaim\t"), "{}", ask(&sim));
    let id = ask(&sim).split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\terror\tno account has that code"));
    let up = ask(&sim);
    let f: Vec<&str> = up.split('\t').collect();
    assert_eq!(&f[1..5], ["feedback", "TOKEN", "idea", "more walls, please \"now\""], "{up:?}");
    let meta = f[5];
    assert!(meta.starts_with("{\"build\":\"dev\",\"keep\":1,\"screen\":\"village\",\"gpu_tier\":\"mid\",\"screen_size\":\"844x390\","), "{meta}");
    assert!(meta.contains(&format!("\"save_contract\":{SAVE_CONTRACT}")), "{meta}");
    assert!(meta.ends_with("\"actions\":[\"tap\",\"restore\"]}"), "{meta}");
    assert!(!meta.contains("ABCD2345") && !meta.contains("walls"), "names only, never arguments or text: {meta}");
    assert!(f[6].starts_with("v2|"), "the save goes along: {:?}", f[6]);
    assert_eq!(hud(sim.world(), now_ms(sim.world()), String::new()).feedback_waiting, 1);
    // Accepted: counted, nothing left waiting, no note.
    net(&mut sim, &format!("{}\tok\t41", f[0]));
    assert_eq!((cloud_of(&sim).feedback_sent, cloud_of(&sim).feedback.len()), (1, 0));
    let hud = hud(sim.world(), now_ms(sim.world()), String::new());
    assert_eq!((hud.feedback_waiting, hud.feedback_sent, hud.feedback_note.as_str()), (0, 1, ""));
}

#[test]
fn feedback_offline_waits_and_retries_by_itself_without_stopping_saves() {
    let mut sim = signed_in_sim();
    sim.post("feedback broken 1440x900 high raid the shop froze");
    net(&mut sim, "1\tok\tTOKEN");
    let up = ask(&sim);
    assert!(up.starts_with("2\tfeedback\tTOKEN\tbroken\tthe shop froze\t"), "{up:?}");
    net(&mut sim, "2\toffline");
    assert_eq!(cloud_of(&sim).feedback_note, village_logic::cloud::FEEDBACK_WAITING);
    assert_eq!(hud(sim.world(), now_ms(sim.world()), String::new()).feedback_waiting, 1);
    // The save loop carries on meanwhile (the village fetch goes out).
    assert!(ask(&sim).contains("\tstate\t"), "{}", ask(&sim));
    let id = ask(&sim).split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\tok\t0\t\t"));
    // 15 s later it tries again (a save may go first: accept it).
    sim.run(16_000.0);
    accept_saves(&mut sim, 1);
    let again = ask(&sim);
    assert!(again.contains("\tfeedback\tTOKEN\tbroken\tthe shop froze\t"), "{again:?}");
    let id = again.split('\t').next().unwrap().to_string();
    // A server error (5xx) is retried too.
    net(&mut sim, &format!("{id}\terror\tHTTP 503"));
    sim.run(16_000.0);
    accept_saves(&mut sim, 2);
    let third = ask(&sim);
    assert!(third.contains("\tfeedback\t"), "{third:?}");
    let id = third.split('\t').next().unwrap().to_string();
    net(&mut sim, &format!("{id}\tok\t9"));
    assert_eq!((cloud_of(&sim).feedback_sent, cloud_of(&sim).feedback_note.as_str()), (1, ""));
}

#[test]
fn feedback_refused_by_the_server_says_why_and_is_not_resent() {
    let mut sim = signed_in_sim();
    sim.post("feedback better 844x390 mid army bigger buttons");
    net(&mut sim, "1\tok\tTOKEN");
    assert!(ask(&sim).starts_with("2\tfeedback\t"));
    net(&mut sim, "2\terror\tThat's 10 reports today. Thank you! Send more tomorrow.");
    assert_eq!(sim.world().resource::<Ui>().toast, "Couldn't send your feedback: That's 10 reports today. Thank you! Send more tomorrow.");
    sim.run(30_000.0);
    assert!(!ask(&sim).contains("\tfeedback\t"));
    assert_eq!(cloud_of(&sim).feedback.len(), 0);
}

#[test]
fn feedback_needs_words_a_known_kind_and_at_most_five_waiting() {
    let mut sim = new_sim();
    sim.post("feedback idea 844x390 mid village    ");
    sim.post("feedback nonsense 844x390 mid village hello");
    sim.post("feedback idea");
    sim.run(100.0);
    assert_eq!(cloud_of(&sim).feedback.len(), 0);
    for i in 0..4 {
        sim.post(&format!("feedback idea 844x390 mid village idea {i}"));
    }
    sim.run(100.0);
    // Four waiting: not full yet; the page may still send (and thank).
    assert!(!hud(sim.world(), now_ms(sim.world()), String::new()).feedback_full);
    let mut sim = new_sim();
    for i in 0..6 {
        sim.post(&format!("feedback idea 844x390 mid village idea {i}"));
    }
    sim.run(100.0);
    assert_eq!(cloud_of(&sim).feedback.len(), 5);
    assert_eq!(sim.world().resource::<Ui>().toast, "Hold on: your earlier feedback is still sending");
    // Full: the HUD says so, so the page keeps the draft instead of thanking.
    assert!(hud(sim.world(), now_ms(sim.world()), String::new()).feedback_full);
    // 2,000 characters at most.
    let mut sim = new_sim();
    sim.post(&format!("feedback idea 844x390 mid village {}", "w".repeat(2500)));
    sim.run(100.0);
    assert_eq!(cloud_of(&sim).feedback[0].text.len(), 2000);
}

#[test]
fn the_action_log_keeps_the_last_twenty_names_only() {
    let mut sim = new_sim();
    sim.post("cred secret@players.invalid hunter2");
    sim.post("tz -420");
    for i in 0..25 {
        sim.post(&format!("tap {i} {i}"));
    }
    sim.post("buy goldmine");
    sim.post("bug my password is hunter2");
    sim.run(100.0);
    let ui = sim.world().resource::<Ui>();
    let log = &ui.actions;
    assert_eq!(log.len(), ACTIONS_KEPT);
    assert_eq!(log[log.len() - 2..], ["buy".to_string(), "bug".to_string()]);
    assert!(log.iter().all(|a| a.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')));
    assert!(!log.iter().any(|a| a == "cred" || a == "tz"), "the page's own messages aren't player actions");
    // The old Settings box still files a broken report, without its words in the meta.
    let c = cloud_of(&sim);
    let q = &c.feedback;
    assert_eq!((q[0].kind.as_str(), q[0].text.as_str()), ("broken", "my password is hunter2"));
    assert!(q[0].meta.contains("\"screen\":\"settings\"") && !q[0].meta.contains("hunter2"), "{}", q[0].meta);
}

#[test]
fn durations_read_as_people_say_them() {
    for (secs, text) in [
        (0, "0s"), (45, "45s"), (60, "1m"), (150, "2m 30s"), (599, "9m 59s"), (720, "12m"), (3599, "59m"),
        (3600, "1h"), (4800, "1h 20m"), (86_399, "23h 59m"), (86_400, "1d"), (183_600, "2d 3h"),
    ] {
        assert_eq!(duration(secs), text, "{secs}");
    }
    // The HUD shows them: a Keep upgrade is hours, not raw seconds.
    let mut sim = new_sim();
    sim.run(50.0);
    let th = sim.world().resource::<Town>().buildings[0].id;
    sim.world_mut().resource_mut::<Ui>().selected = th;
    sim.world_mut().resource_mut::<Town>().buildings[0].level = 6;
    let h = hud_after(&sim);
    assert_eq!(h.selected.upgrade_time, duration(Kind::TownHall.build_secs(7)));
    assert!(h.selected.upgrade_time.contains('h'), "{}", h.selected.upgrade_time);
    assert_eq!(h.shop.iter().find(|r| r.key == "goldmine").unwrap().time, "5s");
}

// ---- ROADMAP step 3: readable battles (drawing only) ----

/// Every damaged, standing troop and building has an HP bar whose fill is its
/// battle.rs HP fraction (±5%); full and dead ones have none; cannon shots and
/// Archer arrows fly, Footman swings don't.
#[test]
fn damaged_things_show_hp_bars_and_ranged_hits_fly() {
    let mut sim = raid_world();
    // The Bandit Camp has one Ballista: Footmen and Archers from all four sides.
    sim.world_mut().resource_mut::<Town>().army = vec![5, 4, 0];
    command(sim.world_mut(), "attack 0");
    for (x, z) in [(0, 22), (43, 22), (22, 0), (22, 43), (0, 10)] {
        command(sim.world_mut(), &format!("tap {x} {z}"));
    }
    command(sim.world_mut(), "troop 1");
    for (x, z) in [(0, 30), (43, 30), (30, 0), (30, 43)] {
        command(sim.world_mut(), &format!("tap {x} {z}"));
    }
    let (mut balls, mut arrows, mut checked) = (0, 0, 0);
    for _ in 0..240 {
        sim.run(1000.0 / 30.0);
        let w = sim.world();
        let f = w.resource::<fight::Fight>();
        let Some(b) = &f.battle else { break };
        if b.over {
            break;
        }
        for s in &b.shots {
            if s.ball { balls += 1 } else { arrows += 1 }
        }
        let wanted = fight::wanted_bars(b);
        assert_eq!(f.bars.len(), wanted.len(), "one bar per damaged thing");
        for bar in &f.bars {
            let want = wanted.iter().find(|x| x.0 == bar.unit && x.1 == bar.index).expect("bar for a damaged thing");
            let hp = if bar.unit {
                let u = &b.units[bar.index as usize];
                assert!(u.alive());
                u.hp as f32 / village_logic::battle::troop_stats(u.troop, b.level_of(u.troop)).0 as f32
            } else {
                let t = &b.targets[bar.index as usize];
                assert!(t.alive() && t.hp < t.max_hp);
                t.hp as f32 / t.max_hp as f32
            };
            assert!((want.5 - hp).abs() < 1e-6);
            let fill = w.get::<Transform>(bar.fill).unwrap().scale.x;
            assert!((fill - hp).abs() <= 0.05, "fill {fill} vs hp {hp}");
            checked += 1;
        }
        // In-flight shots are drawn entities.
        for fly in &f.flying {
            assert!(w.get::<Transform>(fly.entity).is_some());
        }
    }
    assert!(checked > 0, "some bar was checked");
    assert!(balls > 0, "the cannon fired");
    assert!(arrows > 0, "the Archers fired");
    let h = hud(sim.world(), now_ms(sim.world()), String::new());
    assert!(h.raid_shots_drawn as usize >= balls + arrows - 1);
}

/// Footmen alone swing: no shot is ever drawn when nothing ranged fights.
#[test]
fn melee_draws_no_shots() {
    let mut sim = raid_world();
    command(sim.world_mut(), "attack 0");
    // From the edge across the Keep from the Ballista, out of its reach
    // while they hit the Keep.
    let plan = village_logic::battle::level_plan(0);
    let ballista = plan.iter().find(|p| p.kind == Kind::Cannon).unwrap();
    let z = if ballista.z > plan[0].z { 1 } else { 42 };
    let x0 = if ballista.x > plan[0].x { 2 } else { 36 };
    for x in x0..x0 + 6 {
        command(sim.world_mut(), &format!("tap {x} {z}"));
    }
    sim.run(12_000.0);
    let f = sim.world().resource::<fight::Fight>();
    assert_eq!(f.shots_drawn, 0);
    assert!(f.battle.as_ref().unwrap().targets.iter().any(|t| t.hp < t.max_hp), "they did hit");
}
