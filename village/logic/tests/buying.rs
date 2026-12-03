//! Step 5.6 chunk A: masons live in Mason's Lodges, buying what you're
//! missing (Crowns or Knowledge on Clash's resource curve), finish now in
//! Knowledge on Clash's time curve, the Store's fill offers, and the
//! masons-busy prompt (finish the soonest and start, one charge).
use exact_game::*;
use village_logic::economy::*;
use village_logic::*;

const S: u64 = 1000;

fn sim() -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(1.0);
    sim
}

// ---- the curves ----

#[test]
fn the_time_curve_at_its_anchors_and_between() {
    // Anchors: 1 min = 1, 1 h = 20, 1 day = 260, 1 week = 1,000; ≤ 246 s = 1.
    for (secs, want) in [(1, 1), (60, 1), (246, 1), (247, 2), (3600, 20), (86_400, 260), (604_800, 1000)] {
        assert_eq!(gems_for(secs), want, "{secs} s");
    }
    // Between anchors: straight lines (Clash's calculator).
    assert_eq!(gems_for(1800), 10);
    assert_eq!(gems_for(10_800), 40);
    assert_eq!(gems_for(43_200), 134);
    // Past a week the last slope goes on.
    assert!(gems_for(2 * 604_800) > 1000);
    assert_eq!(gems_for(0), 0);
}

#[test]
fn the_resource_curve_at_its_anchors_and_between() {
    for (n, want) in [(1, 1), (99, 1), (100, 1), (1_000, 5), (10_000, 25), (100_000, 125), (1_000_000, 600), (10_000_000, 3_000)] {
        assert_eq!(gems_for_resources(n), want, "{n}");
    }
    // Linear between, rounded to the nearest: 550 = 1 + 450 × 4/900 = 3;
    // 5,500 = 5 + 4,500 × 20/9,000 = 15; 55,000 = 25 + 45,000 × 100/90,000 = 75.
    assert_eq!(gems_for_resources(550), 3);
    assert_eq!(gems_for_resources(5_500), 15);
    assert_eq!(gems_for_resources(55_000), 75);
    assert_eq!(gems_for_resources(0), 0);
}

// ---- Mason's Lodges ----

#[test]
fn a_new_village_has_one_lodge_and_the_second_is_free() {
    let t = Town::new();
    assert_eq!(t.count(Kind::BuilderHut), 1);
    assert_eq!(t.builders(), 1, "one mason, in his Lodge; the Keep houses none");
    assert!(t.valid());
    assert_eq!(t.price(Kind::BuilderHut), (Res::Gold, 0), "the 2nd Lodge is free");
}

#[test]
fn lodges_cost_free_then_500_1000_2000_crowns_and_stop_at_five() {
    let mut t = Town::new();
    t.gems = 3500;
    let mut paid = Vec::new();
    for _ in 0..4 {
        let (r, n) = t.price(Kind::BuilderHut);
        paid.push(if r == Res::Gems { n } else { 0 });
        let (x, z) = t.free_spot(Kind::BuilderHut).unwrap();
        t.place(Kind::BuilderHut, x, z, 0).unwrap();
    }
    assert_eq!(paid, vec![0, 500, 1000, 2000]);
    assert_eq!(t.gems, 0);
    assert_eq!((t.count(Kind::BuilderHut), t.builders()), (5, 5));
    assert_eq!(t.can_buy(Kind::BuilderHut).unwrap_err(), "Max built");
}

#[test]
fn migration_v11_keeps_every_mason_and_loses_nothing() {
    // A v10 village (Keep 2) with two Lodges and two jobs running: three
    // masons (the Keep's and two Lodges'), all three... two of them busy.
    let v10 = "1200,800,40,7,8;1,0,2,20,20,0,0,0,0;2,5,1,10,10,0,0,0,0;3,5,1,13,10,0,0,0,0;\
               4,1,1,16,16,90000,1000,0,1000;5,2,1,26,20,60000,1000,0,1000#0,0,0,0#\
               #0,0,0,0#0,0,0,0#0,0,0,0,0,0,0,0,0,0#10,0##";
    let old = v10.to_string() + "#1,1,1";
    let t = Town::decode(&old).expect("migrated, not refused");
    assert_eq!(t.count(Kind::BuilderHut), 3, "one Lodge more, for the Keep's mason");
    assert_eq!((t.builders(), t.builders_busy(), t.builders_free()), (3, 2, 1));
    assert_eq!((t.gold, t.elixir, t.gems, t.knowledge), (1200, 800, 40, 7), "nothing spent or lost");
    assert_eq!(t.get(4).unwrap().done_at, 90_000, "jobs keep running");
    assert_eq!(t.get(5).unwrap().done_at, 60_000);
    let hut = t.buildings.iter().find(|b| b.kind == Kind::BuilderHut && b.id >= 8).expect("the new Lodge");
    assert_eq!((hut.id, hut.level, t.next_id), (8, 1, 9));
    assert!(t.valid());
    assert_eq!(Town::decode(&t.encode()).as_ref(), Some(&t), "and it saves as v11");
    // Four Lodges in v10 (five masons) become five: the most there are.
    let full = "500,500,40,0,8;1,0,2,20,20,0,0,0,0;2,5,1,10,10,0,0,0,0;3,5,1,13,10,0,0,0,0;4,5,1,10,13,0,0,0,0;5,5,1,13,13,0,0,0,0\
                #0,0,0,0##0,0,0,0#0,0,0,0#0,0,0,0,0,0,0,0,0,0#10,0###1,1,1";
    let t = Town::decode(full).expect("migrated");
    assert_eq!((t.count(Kind::BuilderHut), t.builders()), (5, 5));
}

// ---- buy what you're missing ----

#[test]
fn the_offer_prices_what_is_short_in_crowns_or_knowledge_alike() {
    let mut t = Town::bare();
    let keep = t.buildings[0].id;
    t.gold = 400; // the Keep's next level costs 1,000 gold
    let o = offer_for(&t, keep, &[], "upgrade").unwrap();
    assert_eq!((o.res.as_str(), o.n), ("gold", 600));
    assert_eq!(o.gems, gems_for_resources(600));
    assert_eq!(o.knowledge, o.gems, "1 Knowledge = 1 Crown");
    assert_eq!(o.reason, "");
    // Paid with Knowledge: exactly the shortfall arrives, the price leaves.
    t.knowledge = 100;
    let price = t.buy_resource(Res::Gold, 600, Pay::Knowledge).unwrap();
    assert_eq!((t.gold, t.knowledge, t.gems), (1000, 100 - price, 250));
    t.upgrade(keep, 0).unwrap();
}

#[test]
fn it_refuses_more_than_storage_can_hold_and_spends_nothing() {
    let mut t = Town::bare();
    t.gold = 900; // cap 1,000: room for 100
    let before = t.clone();
    let err = t.buy_resource(Res::Gold, 500, Pay::Gems).unwrap_err();
    assert!(err.starts_with("Storage can't hold 500 more gold (room for 100)"), "{err}");
    assert_eq!(t, before);
    // The popup says so too: an upgrade costing more than storage holds.
    t.gold = 0;
    t.dev_town_hall(0); // Keep 2 → 3 costs 4,000 gold; Keep 2 holds 2,500
    let keep = t.buildings[0].id;
    let o = offer_for(&t, keep, &[], "upgrade").unwrap();
    assert_eq!(o.n, 4000);
    assert!(o.reason.starts_with("Storage can't hold"), "{}", o.reason);
    // Crowns can't buy Crowns: the 3rd Lodge's price isn't offered.
    let mut t = Town::new();
    t.gems = 0;
    let (x, z) = t.free_spot(Kind::BuilderHut).unwrap();
    t.place(Kind::BuilderHut, x, z, 0).unwrap();
    let o = offer_for(&t, 0, &[], "builderhut").unwrap();
    assert_eq!(o.n, 0);
    assert!(o.reason.contains("Crowns"));
}

#[test]
fn tapping_need_then_paying_starts_the_upgrade() {
    let mut s = sim();
    let w = s.world_mut();
    let keep = w.resource::<Town>().buildings[0].id;
    {
        let mut t = w.resource_mut::<Town>();
        t.gold = 300;
        t.buildings[0].mark = TRICKLE_PAUSED;
    }
    command(w, "tap 21 21");
    assert_eq!(w.resource::<Ui>().selected, keep);
    command(w, "getfor upgrade");
    let h = hud(w, now_ms(w), String::new());
    assert_eq!((h.offer.n, h.offer.res.as_str()), (700, "gold"));
    let price = h.offer.gems;
    command(w, "getpay gems");
    let t = w.resource::<Town>();
    assert!(t.get(keep).unwrap().busy(), "the upgrade started");
    assert_eq!((t.gold, t.gems), (0, START_GEMS - price), "the 700 bought went straight into it");
    assert!(w.resource::<Ui>().get_for.is_empty(), "the popup closed");
}

#[test]
fn paying_for_a_build_list_row_lifts_the_new_building() {
    let mut s = sim();
    let w = s.world_mut();
    w.resource_mut::<Town>().gold = 100; // a Granary costs 300 gold
    command(w, "getfor elixirstorage");
    command(w, "getpay knowledge");
    assert_eq!(w.resource::<Ui>().get_for, "elixirstorage", "no Knowledge: still open");
    w.resource_mut::<Town>().knowledge = 50;
    command(w, "getpay knowledge");
    assert_eq!(w.resource::<Ui>().placing, "elixirstorage", "placement carries on");
    assert_eq!(w.resource::<Town>().gold, 300);
    assert_eq!(w.resource::<Town>().knowledge, 50 - gems_for_resources(200));
}

// ---- finish now ----

#[test]
fn finish_now_in_knowledge_is_on_the_time_curve() {
    // A short timer: Keep 1 → 2 is 10 s, 1 Knowledge.
    let mut t = Town::bare();
    t.gold = 1000;
    let keep = t.buildings[0].id;
    t.upgrade(keep, 0).unwrap();
    assert_eq!(t.skip_cost(keep, 0, Pay::Knowledge), Some(1));
    // A long timer: Keep 2 → 3 is 30 minutes.
    let mut t3 = Town::bare();
    t3.dev_town_hall(0);
    t3.buildings.push(Building { id: 3, kind: Kind::GoldStorage, level: 2, x: 0, z: 0, ..Building::default() });
    t3.next_id = 4;
    t3.gold = 4000;
    t3.upgrade(keep, 0).unwrap();
    for (now, left) in [(0, 1800), (600 * S, 1200), (1500 * S, 300)] {
        assert_eq!(t3.skip_cost(keep, now, Pay::Knowledge), Some(gems_for(left)), "{left} s left");
        assert_eq!(t3.skip_cost(keep, now, Pay::Knowledge), t3.skip_cost(keep, now, Pay::Gems));
    }
    t3.knowledge = 10;
    t3.skip(keep, 0, Pay::Knowledge).unwrap();
    assert_eq!((t3.knowledge, t3.town_hall_level()), (0, 3), "30 min = 10 Knowledge");
}

// ---- the Store's Resources tab ----

#[test]
fn store_fill_offers_and_their_limits() {
    let mut t = Town::bare(); // cap 1,000 each
    t.gold = 500;
    assert_eq!(t.fill_amount(Res::Gold, 10), Ok(100));
    assert_eq!(t.fill_amount(Res::Gold, 50), Ok(500));
    assert_eq!(t.fill_amount(Res::Gold, 100), Ok(500));
    t.gold = 950;
    assert_eq!(t.fill_amount(Res::Gold, 10), Err("Not that much room".into()));
    assert_eq!(t.fill_amount(Res::Gold, 100), Ok(50));
    t.gold = 1000;
    assert_eq!(t.fill_amount(Res::Gold, 100), Err("Storage full".into()));
    // Through the world: Fill 10% of grain for Crowns.
    let mut s = sim();
    let w = s.world_mut();
    w.resource_mut::<Town>().elixir = 0;
    let cap = w.resource::<Town>().caps().1;
    let h = hud(w, now_ms(w), String::new());
    let row = h.fills.iter().find(|f| f.id == "grain-10").unwrap().clone();
    assert_eq!((row.n, row.price), (cap / 10, gems_for_resources(u64::from(cap / 10))));
    assert_eq!(h.fills.len(), 6);
    command(w, "fill grain gems 10");
    assert_eq!(w.resource::<Town>().elixir, cap / 10);
    assert_eq!(w.resource::<Town>().gems, START_GEMS - row.price);
}

// ---- all masons busy ----

#[test]
fn all_busy_finishes_the_soonest_and_starts_the_new_job_for_one_charge() {
    let mut t = Town::bare(); // one mason
    t.gold = 1000;
    t.elixir = 1000;
    let store = t.place(Kind::GoldStorage, 0, 0, 0).unwrap(); // 10 s, 300 grain
    assert_eq!(t.builders_free(), 0);
    let keep = t.buildings[0].id;
    assert_eq!(t.can_upgrade(keep).unwrap_err(), "No free mason");
    let cost = t.skip_cost(store, 2 * S, Pay::Gems).unwrap();
    let gems = t.gems;
    t.finish_soonest_then(2 * S, Pay::Gems, |t| t.upgrade(keep, 2 * S)).unwrap();
    assert_eq!(t.gems, gems - cost, "charged once, for the finish");
    assert_eq!(t.get(store).unwrap().level, 1);
    assert!(t.get(keep).unwrap().busy(), "and the new job started");
    assert_eq!(t.gold, 0);
    // If the start can't happen, nothing is charged or finished.
    let mut t = Town::bare();
    t.elixir = 1000;
    t.gold = 0;
    let store = t.place(Kind::GoldStorage, 0, 0, 0).unwrap();
    let before = t.clone();
    let err = t.finish_soonest_then(0, Pay::Knowledge, |t| t.upgrade(keep, 0)).unwrap_err();
    assert!(err.starts_with("Need"), "{err}");
    assert_eq!(t, before);
    assert!(t.get(store).unwrap().busy());
    // Paid in Knowledge, through the world's command.
    let mut s = sim();
    let w = s.world_mut();
    command(w, "buy goldstorage");
    command(w, "place");
    command(w, "tap 21 21");
    w.resource_mut::<Town>().knowledge = 5;
    w.resource_mut::<Town>().gold = 1000;
    let keep = w.resource::<Ui>().selected;
    command(w, "busystart upgrade knowledge");
    let t = w.resource::<Town>();
    assert_eq!(t.knowledge, 4);
    assert!(t.get(keep).unwrap().busy());
    assert_eq!(t.builders_busy(), 1);
}
