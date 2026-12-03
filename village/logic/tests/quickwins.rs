//! Owner quick wins 2026-12-03 (village/OWNER-FEEDBACK-2026-12-03.md): one
//! tap collects every Mint, the Build list's upgrades, see-through buildings
//! while placing, Rotate while a wall row floats, and grain jobs short of
//! grain covered with Crowns or Knowledge (just the shortfall).
use exact_game::*;
use village_logic::economy::*;
use village_logic::*;

const S: u64 = 1000;
const HOUR: u64 = 3600 * S;

fn sim_with(t: Town) -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(1440.0, 810.0);
    sim.run(1.0);
    sim.world_mut().insert_resource(t);
    sim.run(200.0);
    sim
}

fn add(t: &mut Town, kind: Kind, level: u8, x: i32, z: i32) -> u32 {
    let id = t.next_id;
    t.buildings.push(Building { id, kind, level, x, z, ..Building::default() });
    t.next_id += 1;
    id
}

fn hud_of(sim: &Sim<Village>) -> Hud {
    sim.world().resource::<Shown>().hud.clone()
}

/// #1: tapping one Mint (or its bubble) collects every Mint; the Farm keeps its grain.
#[test]
fn one_tap_collects_every_mint_and_only_mints() {
    let mut t = Town::bare();
    t.dev_town_hall(0);
    t.dev_town_hall(0);
    // The Keep's own trickle stays paused, so storage counts only collections.
    t.buildings[0].mark = TRICKLE_PAUSED;
    t.gold = 0;
    t.elixir = 0;
    let a = add(&mut t, Kind::GoldMine, 1, 8, 8);
    let b = add(&mut t, Kind::GoldMine, 1, 14, 8);
    let farm = add(&mut t, Kind::ElixirCollector, 1, 20, 8);
    let mut sim = sim_with(t);
    sim.post("away 3600");
    sim.run(100.0);
    let now = now_ms(sim.world());
    let (wa, wb, wf) = {
        let t = sim.world().resource::<Town>();
        let w = |id| u64::from(t.get(id).unwrap().waiting(now));
        (w(a), w(b), w(farm))
    };
    assert!(wa > 100 && wb > 100 && wf > 100, "an hour filled them all");
    sim.post(&format!("tapbuilding {a}"));
    sim.run(100.0);
    let t = sim.world().resource::<Town>().clone();
    let now = now_ms(sim.world());
    assert_eq!(t.get(a).unwrap().waiting(now), 0, "the tapped Mint is empty");
    assert_eq!(t.get(b).unwrap().waiting(now), 0, "the other Mint is empty too");
    assert!(u64::from(t.get(farm).unwrap().waiting(now)) >= wf, "the Farm still holds its grain");
    assert!(u64::from(t.gold) + 2 >= wa + wb, "both Mints' gold went into storage: {} of {}", t.gold, wa + wb);
    assert_eq!(t.elixir, 0);
    let h = hud_of(&sim);
    assert_eq!(h.flies.len(), 1, "one flight for the lot");
    assert_eq!(h.flies[0].n, t.gold);
}

/// #4: the Build list's upgrades: affordable, a mason free, the Keep allows.
#[test]
fn build_list_offers_the_upgrades_that_can_start_now() {
    let mut t = Town::bare();
    t.dev_town_hall(0);
    t.elixir = 5000.min(t.caps().1);
    t.gold = 5000.min(t.caps().0);
    let m1 = add(&mut t, Kind::GoldMine, 1, 8, 8);
    add(&mut t, Kind::GoldMine, 1, 14, 8);
    let mut sim = sim_with(t);
    let h = hud_of(&sim);
    let mint = h.ups.iter().find(|u| u.key == "goldmine").expect("the Mints can be upgraded");
    assert_eq!((mint.count, mint.level, mint.id), (2, 1, m1), "both Mints share a row");
    // The Keep at its top for Keep 2 is not offered while Keep 2 caps it.
    for u in &h.ups {
        let town = sim.world().resource::<Town>();
        assert!(town.can_upgrade(u.id).is_ok(), "{} offered but can't upgrade", u.name);
    }
    // No grain: the Mints (paid in grain) drop out.
    sim.world_mut().resource_mut::<Town>().elixir = 0;
    sim.run(100.0);
    assert!(hud_of(&sim).ups.iter().all(|u| u.key != "goldmine"), "short of grain: not offered");
    // `select` picks it without collecting, and Upgrade starts it.
    sim.world_mut().resource_mut::<Town>().elixir = 5000;
    sim.post(&format!("select {m1}"));
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().selected, m1);
    sim.post("upgrade");
    sim.run(100.0);
    assert!(sim.world().resource::<Town>().get(m1).unwrap().busy(), "the upgrade started");
    // The only mason is busy now: nothing that needs one is offered.
    let h = hud_of(&sim);
    let town = sim.world().resource::<Town>();
    assert!(h.ups.iter().all(|u| town.get(u.id).unwrap().kind.build_secs(u.level as u8 + 1) == 0), "no mason free: only instant upgrades");
}

/// #10: while a building is placed or moved, the others are see-through.
#[test]
fn others_go_see_through_while_placing_and_come_back_after() {
    let mut t = Town::bare();
    add(&mut t, Kind::GoldMine, 1, 8, 8);
    let mut sim = sim_with(t);
    assert_eq!(hud_of(&sim).faded, 0);
    sim.post("buy goldstorage");
    sim.run(200.0);
    let n = sim.world().resource::<Town>().buildings.len() as u32;
    assert_eq!(hud_of(&sim).faded, n, "every building fades while placing");
    // A tap on another building while placing moves the ghost; it selects nothing.
    sim.post("tap 9 9");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().selected, 0);
    sim.post("cancel");
    sim.run(200.0);
    assert_eq!(hud_of(&sim).faded, 0, "back to solid");
    // Moving one: the others fade, the moved one does not.
    sim.post("tap 9 9");
    sim.run(100.0);
    sim.post("lift");
    sim.run(200.0);
    assert_eq!(hud_of(&sim).faded, n - 1);
    sim.post("cancel");
    sim.run(200.0);
    assert_eq!(hud_of(&sim).faded, 0);
}

fn wall_row(t: &mut Town, x0: i32, z: i32, n: i32) -> Vec<u32> {
    (0..n).map(|i| add(t, Kind::Wall, 1, x0 + i, z)).collect()
}

/// #11: Rotate while a lifted row floats: a quarter turn about its middle,
/// ✓ lands it turned; ✗ puts it back as it was.
#[test]
fn rotate_turns_a_floating_wall_row_about_its_middle() {
    let mut t = Town::bare();
    let ids = wall_row(&mut t, 10, 20, 3);
    let mut sim = sim_with(t);
    sim.post("tap 11 20");
    sim.run(100.0);
    sim.post("selectrow");
    sim.run(100.0);
    sim.post("lift");
    sim.run(100.0);
    assert!(hud_of(&sim).move_rotate, "Rotate shows for a lifted row");
    sim.post("rotatemove");
    sim.run(200.0);
    assert!(hud_of(&sim).place_reason.is_empty(), "the turned row fits");
    sim.post("place");
    sim.run(200.0);
    let t = sim.world().resource::<Town>().clone();
    let mut at: Vec<(i32, i32)> = ids.iter().map(|&id| (t.get(id).unwrap().x, t.get(id).unwrap().z)).collect();
    at.sort();
    assert_eq!(at, vec![(11, 19), (11, 20), (11, 21)], "upright now, about the middle wall");
    // Turned and then cancelled: nothing moved.
    sim.post("tap 11 20");
    sim.run(100.0);
    sim.post("selectrow");
    sim.post("lift");
    sim.post("rotatemove");
    sim.run(100.0);
    sim.post("cancel");
    sim.run(100.0);
    assert_eq!(*sim.world().resource::<Town>(), t, "✗ changes nothing");
}

/// #11: a turn onto a building greys ✓ with why; a turn off the map is refused.
#[test]
fn rotate_checks_where_the_row_would_land() {
    let mut t = Town::bare();
    let ids = wall_row(&mut t, 10, 20, 3);
    add(&mut t, Kind::GoldMine, 1, 11, 21);
    let mut sim = sim_with(t);
    sim.post("tap 10 20");
    sim.run(100.0);
    sim.post("selectrow");
    sim.post("lift");
    sim.post("rotatemove");
    sim.run(200.0);
    assert!(!hud_of(&sim).place_reason.is_empty(), "lands on the Mint: ✓ greyed");
    let before = sim.world().resource::<Town>().clone();
    sim.post("place");
    sim.run(100.0);
    assert_eq!(*sim.world().resource::<Town>(), before, "refused, nothing moved");
    sim.post("cancel");
    sim.run(100.0);
    // A row along the map's top edge can't turn off the map.
    let mut t = Town::bare();
    wall_row(&mut t, 10, 0, 5);
    let town = t.clone();
    let row: Vec<u32> = town.buildings.iter().filter(|b| b.kind == Kind::Wall).map(|b| b.id).collect();
    let a = row[0];
    let (x, z) = (town.get(a).unwrap().x, town.get(a).unwrap().z);
    assert_eq!(town.turn_row_spot(&row, a, x, z, 0), Err("Off the edge".into()));
    let _ = ids;
}

/// Each quarter turn keeps the row's middle where it was (within half a
/// tile: an even row's middle falls between tiles); an odd row comes home
/// exactly after four.
#[test]
fn turns_keep_the_middle() {
    let centre = |v: &[(u32, i32, i32)]| {
        let n = v.len() as f32;
        (v.iter().map(|p| p.1 as f32).sum::<f32>() / n, v.iter().map(|p| p.2 as f32).sum::<f32>() / n)
    };
    for len in [3, 4, 5] {
        let mut t = Town::bare();
        let ids = wall_row(&mut t, 10, 20, len);
        let a = ids[1];
        let (mut x, mut z) = (11, 20);
        let mut turn = 0u8;
        let home = centre(&t.row_moved_turned(&ids, a, x, z, 0).unwrap());
        for _ in 0..4 {
            (x, z) = t.turn_row_spot(&ids, a, x, z, turn).unwrap();
            turn = (turn + 1) % 4;
            let c = centre(&t.row_moved_turned(&ids, a, x, z, turn).unwrap());
            assert!((c.0 - home.0).abs() <= 1.0 && (c.1 - home.1).abs() <= 1.0, "len {len}: middle {c:?} strayed from {home:?}");
        }
        if len % 2 == 1 {
            let mut at: Vec<(i32, i32)> = t.row_moved_turned(&ids, a, x, z, turn).unwrap().into_iter().map(|(_, x, z)| (x, z)).collect();
            at.sort();
            let want: Vec<(i32, i32)> = (0..len).map(|i| (10 + i, 20)).collect();
            assert_eq!(at, want, "an odd row comes home after four turns");
        }
    }
}

fn trainer() -> Town {
    let mut t = Town::bare();
    add(&mut t, Kind::ArmyCamp, 1, 30, 30);
    add(&mut t, Kind::Barracks, 1, 0, 40);
    t
}

/// Grain jobs short of grain: the shortfall maths (only what is missing,
/// priced on the game's own resource curve, Crowns = Knowledge).
#[test]
fn shortfall_covers_just_what_is_missing() {
    let mut t = trainer();
    let cost = t.train_cost(Troop::Fighter);
    t.elixir = cost - 7;
    let o = offer_for(&t, 0, &[], "train:fighter").unwrap();
    assert_eq!((o.n, o.res.as_str(), o.reason.as_str()), (7, "grain", ""));
    assert_eq!(o.gems, gems_for_resources(7));
    assert_eq!(o.knowledge, o.gems, "1 Knowledge = 1 Crown");
    // The curve: cheap for small gaps, rising with the amount.
    assert_eq!(gems_for_resources(50), 1);
    assert!(gems_for_resources(1_000) < gems_for_resources(10_000));
    // Pay with Knowledge: exactly the gap is bought, then the troop trains.
    t.knowledge = 10;
    let mut sim = sim_with(t);
    sim.post("getfor train:fighter");
    sim.post("getpay knowledge");
    sim.run(100.0);
    let t = sim.world().resource::<Town>().clone();
    assert_eq!(t.queue, vec![Troop::Fighter], "it trains");
    assert_eq!(t.elixir, 0, "the gap was all that was bought");
    assert_eq!(t.knowledge, 10 - gems_for_resources(7));
}

/// Both Crowns and Knowledge short: refused, nothing spent, nothing starts.
#[test]
fn shortfall_refused_when_crowns_and_knowledge_are_both_short() {
    let mut t = trainer();
    t.elixir = 0;
    t.gems = 0;
    t.knowledge = 0;
    let mut sim = sim_with(t.clone());
    sim.post("getfor train:fighter");
    sim.run(100.0);
    assert!(hud_of(&sim).offer.n > 0, "the popup opens");
    sim.post("getpay gems");
    sim.run(100.0);
    sim.post("getpay knowledge");
    sim.run(100.0);
    let after = sim.world().resource::<Town>().clone();
    assert_eq!((after.gems, after.knowledge, after.elixir), (0, 0, 0));
    assert!(after.queue.is_empty(), "nothing trains");
}

/// Blocked by something grain can't fix (research already running, a
/// Barracks too low): not for sale; it says why.
#[test]
fn shortfall_is_not_offered_when_something_else_blocks() {
    let mut t = trainer();
    t.elixir = 0;
    t.gems = 100;
    // The Archer needs Barracks level 2.
    let o = offer_for(&t, 0, &[], "train:archer").unwrap();
    assert_eq!(o.n, 0);
    assert!(o.reason.starts_with("Needs Barracks"), "{}", o.reason);
    let mut sim = sim_with(t);
    sim.post("getfor train:archer");
    sim.run(100.0);
    assert_eq!(hud_of(&sim).offer.n, 0, "no popup");
    let _ = HOUR;
}
