//! The style-B Army and Research windows (owner 2026-12-03 #6, #15, #17):
//! the training queue shown as runs with a cancel each, and the Crowns
//! price a card shows for buying its Grain shortfall. Display only: the
//! rules underneath (train, cancel_training, resource_offer) are unchanged.
use village_logic::economy::*;
use village_logic::screens::{queue_rows, short_gems};
use village_logic::*;

/// A Keep 5 village with full Granaries, a Barracks 7 and a Muster Ground.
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
fn the_queue_shows_runs_of_one_troop_with_the_index_a_cancel_takes() {
    let mut t = trainer();
    for troop in [Troop::Fighter, Troop::Fighter, Troop::Archer, Troop::Fighter, Troop::Fighter, Troop::Fighter] {
        t.train(troop, 0).unwrap();
    }
    let rows = queue_rows(&t, 5_000);
    let runs: Vec<(&str, u32, u32)> = rows.iter().map(|r| (r.key.as_str(), r.count, r.last)).collect();
    assert_eq!(runs, [("fighter", 2, 1), ("archer", 1, 2), ("fighter", 3, 5)]);
    assert_eq!(rows[0].name, "Spearman");
    // The first Spearman trains in 20 s: a quarter done at 5 s; later runs show no bar.
    assert_eq!((rows[0].pct, rows[1].pct, rows[2].pct), (25, 0, 0));
    // Each run's time is until its last troop is done: 2 × 20 s from 0, less the 5 s gone.
    assert_eq!(rows[0].left, duration(35));
    assert_eq!(rows[1].left, duration(40 + 24 - 5));
    assert_eq!(rows[2].left, duration(t.queue_left(5_000)));

    // ✕ on a run takes off its last troop and refunds what it cost.
    let grain = t.elixir;
    t.cancel_training(rows[1].last as usize, 5_000).unwrap();
    assert_eq!(t.elixir, grain + Troop::Archer.cost(1));
    let merged = queue_rows(&t, 5_000);
    let runs: Vec<(&str, u32, u32)> = merged.iter().map(|r| (r.key.as_str(), r.count, r.last)).collect();
    assert_eq!(runs, [("fighter", 5, 4)], "the Spearmen either side join into one run");
    assert!(queue_rows(&Town::bare(), 0).is_empty());
}

#[test]
fn a_cards_shortfall_price_is_the_get_grain_popups() {
    let mut t = trainer();
    let cost = Troop::Fighter.research(2).unwrap().0;
    t.elixir = cost - 1_050;
    // The reason the card shows uses the HUD's number format.
    assert_eq!(t.can_research(Troop::Fighter), Err("Need 10 000 grain".into()));
    let short = cost - t.elixir;
    assert_eq!(short_gems(&t, short), t.resource_offer(Res::Elixir, short).unwrap());
    assert!(short_gems(&t, short) > 0);
    assert_eq!(short_gems(&t, 0), 0, "nothing short, nothing to buy");
    // More than the Granaries hold can't be bought: no price (the popup says why).
    assert_eq!(short_gems(&t, u32::MAX / 2), 0);
    // The research rows carry it.
    let rows = screens::research_rows(&t);
    let fighter = rows.iter().find(|r| r.key == "fighter").unwrap();
    assert_eq!((fighter.short, fighter.short_gems), (short, short_gems(&t, short)));
}
