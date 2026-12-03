//! ROADMAP step 4.5 "never stuck": a new village starts with a Mint and a
//! Farm, the Keep trickles a little Gold and Grain forever, the first Mint or
//! Farm is free when the village owns none, and whatever order a player
//! spends the starting resources in, a troop can be trained within 10 minutes.
use exact_game::*;
use village_logic::economy::*;
use village_logic::*;

const MIN: u64 = 60_000;

/// Everything a new village could buy at Keep 1, with repeats up to its limit.
fn buyable() -> Vec<Kind> {
    let t = Town::new();
    let mut out = Vec::new();
    for &k in KINDS.iter().filter(|k| **k != Kind::TownHall) {
        for _ in t.count(k)..k.max_count(1) {
            out.push(k);
        }
    }
    out
}

fn permutations(items: &[Kind]) -> Vec<Vec<Kind>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        if items[..i].contains(&items[i]) {
            continue; // the same kind twice: one order is enough
        }
        let mut rest = items.to_vec();
        let k = rest.remove(i);
        for mut p in permutations(&rest) {
            p.insert(0, k);
            out.push(p);
        }
    }
    out
}

/// Plays a spender who buys, every few seconds, the first thing in `order`
/// they can afford (spending the start in that order, wanted or not), collects
/// everything, and trains a Spearman as soon as one can be queued. Returns when
/// a Spearman stood in the army, if it did within `limit`.
fn first_troop(order: &[Kind], limit: u64) -> Option<u64> {
    let mut t = Town::new();
    let mut now = 0;
    while now <= limit {
        t.settle(now);
        t.collect_all(now);
        if t.trained(Troop::Fighter) > 0 {
            return Some(now);
        }
        if t.can_train(Troop::Fighter).is_ok() {
            t.train(Troop::Fighter, now).unwrap();
        }
        for &k in order {
            if t.count(k) >= k.max_count(t.town_hall_level()) || t.can_buy(k).is_err() {
                continue;
            }
            if let Some((x, z)) = t.free_spot(k) {
                t.place(k, x, z, now).unwrap();
                break;
            }
        }
        now += 5_000;
    }
    None
}

#[test]
fn never_stuck() {
    let items = buyable();
    assert!(items.contains(&Kind::Barracks) && items.contains(&Kind::ArmyCamp), "{items:?}");
    let orders = permutations(&items);
    assert!(orders.len() >= 100, "only {} spend orders", orders.len());
    let mut worst = 0;
    for order in &orders {
        let at = first_troop(order, 10 * MIN)
            .unwrap_or_else(|| panic!("spending in the order {order:?} leaves no troop after 10 minutes"));
        worst = worst.max(at);
    }
    println!("{} spend orders; slowest first troop at {} s", orders.len(), worst / 1000);
}

#[test]
fn a_new_village_has_a_working_mint_and_farm() {
    let t = Town::new();
    let kinds: Vec<(Kind, u8)> = t.buildings.iter().map(|b| (b.kind, b.level)).collect();
    assert_eq!(kinds, vec![(Kind::TownHall, 1), (Kind::GoldMine, 1), (Kind::ElixirCollector, 1), (Kind::BuilderHut, 1)]);
    assert!(t.valid());
    assert_eq!(Town::decode(&t.encode()), Some(t.clone()));
    let mut t = t;
    t.settle(60 * MIN);
    assert!(t.buildings[1].waiting(60 * MIN) > 0 && t.buildings[2].waiting(60 * MIN) > 0);
}

#[test]
fn the_keep_trickles_gold_and_grain_forever_up_to_the_caps() {
    let mut t = Town::new();
    t.gold = 0;
    t.elixir = 0;
    t.settle(10 * MIN);
    let per10 = (KEEP_TRICKLE_PER_HOUR / 6) as u32;
    assert_eq!((t.gold, t.elixir), (per10, per10));
    // Collecting or settling often loses nothing.
    for m in 11..=20 {
        t.settle(m * MIN);
    }
    assert_eq!((t.gold, t.elixir), (2 * per10, 2 * per10));
    // A year away fills storage and no more.
    t.settle(365 * 24 * 60 * MIN);
    assert_eq!((t.gold, t.elixir), t.caps());
    // Upgrading the Keep doesn't pay the trickle twice.
    let mut t = Town::new();
    t.gold = 1000;
    t.elixir = 0;
    let keep = t.buildings[0].id;
    t.upgrade(keep, 0).unwrap();
    t.settle(5 * MIN);
    assert_eq!(t.elixir, (KEEP_TRICKLE_PER_HOUR / 12) as u32);
}

#[test]
fn the_first_mint_or_farm_is_free_when_the_village_owns_none() {
    // Conner's soft-lock (11-30): no Farm, no grain, Mint costs grain.
    let mut t = Town::new();
    t.buildings.retain(|b| matches!(b.kind, Kind::TownHall | Kind::BuilderHut));
    t.gold = 0;
    t.elixir = 0;
    assert_eq!(t.price(Kind::ElixirCollector), (Res::Gold, 0));
    assert_eq!(t.price(Kind::GoldMine), (Res::Elixir, 0));
    let (x, z) = t.free_spot(Kind::ElixirCollector).unwrap();
    t.place(Kind::ElixirCollector, x, z, 0).unwrap();
    // One mason: the Mint waits for the Farm.
    t.settle(60_000);
    let (x, z) = t.free_spot(Kind::GoldMine).unwrap();
    t.place(Kind::GoldMine, x, z, 60_000).unwrap();
    // The second of each costs again.
    assert_eq!(t.price(Kind::ElixirCollector), Kind::ElixirCollector.cost(1));
    assert_eq!(t.price(Kind::GoldMine), Kind::GoldMine.cost(1));
}

#[test]
fn the_world_starts_with_the_mint_and_farm_and_sells_neither_as_a_first() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(100.0);
    let w = sim.world();
    let t = w.resource::<Town>();
    assert_eq!((t.count(Kind::GoldMine), t.count(Kind::ElixirCollector)), (1, 1));
    let h = hud(w, now_ms(w), String::new());
    let mint = h.shop.iter().find(|r| r.key == "goldmine").unwrap();
    assert_eq!((mint.cost, mint.reason.as_str()), (150, "Upgrade the Keep"));
}
