//! Training prices rise with troop level, at classic Clash's ratios, and the
//! Balloonist and Wizard train in 2 minutes (owner 2026-12-03, "make sure
//! stats line up on all troops with Clash"; TROOP-STATS-AUDIT-2026-12-03.md
//! "Training: proposed replacement numbers").
use village_logic::economy::*;
use village_logic::*;

/// A Keep 5 village with full Granaries, a Barracks 7 (every troop) and a
/// Muster Ground.
fn trainer() -> Town {
    let mut t = Town::bare();
    for _ in 1..5 {
        t.dev_town_hall(0);
    }
    t.buildings[0].mark = TRICKLE_PAUSED;
    let add = |t: &mut Town, kind: Kind, level, x, z| {
        t.buildings.push(Building { id: t.next_id, kind, level, x, z, ..Building::default() });
        t.next_id += 1;
    };
    add(&mut t, Kind::ElixirStorage, Kind::ElixirStorage.max_level_at(5), 0, 0);
    add(&mut t, Kind::ArmyCamp, Kind::ArmyCamp.max_level_at(5), 30, 30);
    add(&mut t, Kind::Barracks, 7, 0, 40);
    add(&mut t, Kind::Lab, 3, 10, 10);
    (t.gold, t.elixir) = t.caps();
    t
}

#[test]
fn the_training_price_table_is_classic_clash_per_level() {
    let want: [(Troop, [u32; 5]); 7] = [
        (Troop::Fighter, [15, 30, 36, 60, 90]),
        (Troop::Archer, [30, 60, 72, 120, 180]),
        (Troop::Brute, [150, 300, 750, 1_500, 2_250]),
        (Troop::Looter, [15, 24, 36, 48, 60]),
        (Troop::Sapper, [360, 480, 600, 720, 840]),
        (Troop::Balloon, [1_050, 1_350, 1_650, 2_100, 2_400]),
        (Troop::Wizard, [600, 840, 1_080, 1_320, 1_560]),
    ];
    assert_eq!(want.len(), TROOPS.len(), "a row for every troop");
    for (t, row) in want {
        let got: Vec<u32> = (1..=TROOP_TOP).map(|l| t.cost(l)).collect();
        assert_eq!(got, row, "{t:?}");
        assert!(got.windows(2).all(|w| w[0] < w[1]), "{t:?} rises with every level");
        assert_eq!((t.cost(0), t.cost(TROOP_TOP + 3)), (row[0], row[4]), "{t:?} clamps out-of-range levels");
    }
    // The wiki-confirmed classic values (CLASH-NUMBERS-COMBAT.md 1.2).
    assert_eq!((Troop::Fighter.cost(1), Troop::Fighter.cost(2)), (15, 30));
    assert_eq!((Troop::Archer.cost(1), Troop::Archer.cost(2)), (30, 60));
    assert_eq!((1..=4).map(|l| Troop::Brute.cost(l)).collect::<Vec<_>>(), [150, 300, 750, 1_500]);
}

#[test]
fn training_times_keep_clashs_last_classic_ratios() {
    let secs: Vec<u64> = TROOPS.iter().map(|t| t.train_secs()).collect();
    // Spearman, Bowman, Lancer, Cutpurse, Sapper, Balloonist, Wizard.
    assert_eq!(secs, [20, 24, 120, 30, 60, 120, 120]);
    assert_eq!(Troop::Balloon.train_secs(), Troop::Brute.train_secs(), "Clash had the Balloon and Giant equal");
    assert_eq!(Troop::Wizard.train_secs(), Troop::Brute.train_secs());
}

#[test]
fn training_charges_and_refunds_the_price_for_the_troops_level() {
    let mut t = trainer();
    let full = t.elixir;
    t.troop_levels[Troop::Balloon.index()] = 3;
    assert_eq!(t.train_cost(Troop::Balloon), 1_650);
    assert_eq!(t.train_cost(Troop::Wizard), 600, "level 1");
    t.train(Troop::Balloon, 0).unwrap();
    t.train(Troop::Wizard, 0).unwrap();
    assert_eq!(t.elixir, full - 1_650 - 600);
    // The Grain popup and the train panel quote the same price.
    assert_eq!(grain_job_cost(&t, "train:balloon"), Some(1_650));
    assert_eq!(grain_job_cost(&t, "train:wizard"), Some(600));
    t.cancel_training(0, 1).unwrap();
    t.cancel_training(0, 1).unwrap();
    assert_eq!(t.elixir, full, "refunded in full");
    // Short of the level's price, it can't train.
    t.elixir = 1_649;
    assert!(t.can_train(Troop::Balloon).is_err());
    t.elixir = 1_650;
    assert!(t.can_train(Troop::Balloon).is_ok());
}

/// The grain mint the reviewer found (2026-12-03): queue at level 1, finish
/// the level 2 research with Crowns, cancel. The refund is what was paid,
/// never the new level's price.
#[test]
fn queue_then_research_then_cancel_refunds_exactly_what_was_paid() {
    let mut t = trainer();
    t.gems = 100_000;
    let start = t.elixir;
    for _ in 0..3 {
        t.train(Troop::Brute, 0).unwrap();
    }
    assert_eq!(t.queue_paid, vec![150, 150, 150]);
    t.start_research(Troop::Brute, 0).unwrap();
    let research = start - 450 - t.elixir;
    assert_eq!(research, 40_000);
    t.finish_research(0).unwrap();
    assert_eq!(t.troop_level(Troop::Brute), 2);
    assert_eq!(t.train_cost(Troop::Brute), 300, "the new level's price");
    t.train(Troop::Brute, 0).unwrap();
    assert_eq!(t.queue_paid, vec![150, 150, 150, 300]);
    // Survives a save and load.
    let mut t = Town::decode(&t.encode()).unwrap();
    assert_eq!(t.queue_paid, vec![150, 150, 150, 300]);
    while !t.queue.is_empty() {
        t.cancel_training(0, 0).unwrap();
    }
    assert!(t.queue_paid.is_empty());
    assert_eq!(t.elixir, start - research, "every Grain paid came back, not one more");
    // Training to the end keeps the two lists together.
    t.train(Troop::Brute, 0).unwrap();
    t.train(Troop::Fighter, 0).unwrap();
    t.settle_training(120_000);
    assert_eq!((t.queue.len(), t.queue_paid.clone()), (1, vec![t.train_cost(Troop::Fighter)]));
    t.finish_training(120_000, Pay::Gems).unwrap();
    assert!(t.queue.is_empty() && t.queue_paid.is_empty());
}

#[test]
fn a_saved_village_with_troop_levels_and_a_queue_still_loads() {
    // The queue, its prices and the levels read back as written.
    let mut t = trainer();
    // A Lancer at level 2 (it needs a Hall 2; this one is 3, so decode keeps it).
    t.troop_levels[Troop::Brute.index()] = 2;
    t.train(Troop::Brute, 0).unwrap();
    t.train(Troop::Balloon, 0).unwrap();
    let back = Town::decode(&t.encode()).expect("loads");
    assert_eq!(back, t);
    assert_eq!(back.queue, vec![Troop::Brute, Troop::Balloon]);
    assert_eq!(back.train_cost(Troop::Brute), 300);
    assert!(SAVE_CONTRACT >= 20, "the queue keeps what was paid since v20");
}

/// The page test's save (app.test.contract "Train panel: each troop's price
/// is its level's"): Keep 4, Barracks 6, a Scholar's Hall 2, 8,000 Grain,
/// Spearman, Lancer and Balloonist at level 2 (a contract-15 save).
pub const LEVELLED_TRAINER: &str = "3000,8000,500,0,8;1,0,4,20,20,0,0,0,0;2,6,6,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0;7,15,2,8,30,0,0,0,0#0,0,0,0,0,0,0##0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#0,0,0,0,0,0,0,0,0,0#15,0###2,1,2,1,1,2";

#[test]
fn the_page_tests_levelled_village_keeps_its_levels_and_prices() {
    let t = Town::decode(LEVELLED_TRAINER).expect("a village");
    assert_eq!((t.town_hall_level(), t.barracks_level(), t.hall_level(), t.elixir), (4, 6, 2, 8000));
    assert_eq!(t.troop_levels, vec![2, 1, 2, 1, 1, 2, 1], "kept, not clamped (a Wizard added at level 1)");
    let price: Vec<u32> = TROOPS[..6].iter().map(|&k| t.train_cost(k)).collect();
    assert_eq!(price, [30, 30, 300, 15, 360, 1_350]);
    assert!(t.can_train(Troop::Balloon).is_ok());
}
