//! ROADMAP step 5.5, walls: Clash's counts and costs per Keep, chain
//! placing, Select Row + Upgrade Row (one charge, all or nothing), ground
//! troops going round through a gap or breaking through, % ignoring walls,
//! and the save (round trip, old saves get none, the Keep's limit).
use exact_game::*;
use village_logic::battle::*;
use village_logic::economy::*;
use village_logic::*;

/// A bare village (Keep only) raised to Keep `th`, rich.
fn town_at(th: u8) -> Town {
    let mut t = Town::bare();
    for _ in 1..th {
        t.dev_town_hall(0);
    }
    t.gold = 5_000_000;
    t.buildings.push(Building { id: t.next_id, kind: Kind::GoldStorage, level: 11, x: 0, z: 0, ..Building::default() });
    t.next_id += 1;
    t.buildings.push(Building { id: t.next_id, kind: Kind::GoldStorage, level: 11, x: 40, z: 40, ..Building::default() });
    t.next_id += 1;
    t.gold = t.caps().0;
    t
}

/// Places a wall at (x, z) or panics.
fn wall(t: &mut Town, x: i32, z: i32) -> u32 {
    t.place(Kind::Wall, x, z, 0).unwrap_or_else(|e| panic!("wall at {x},{z}: {e}"))
}

#[test]
fn walls_per_keep_are_clashs() {
    let clash = [0, 25, 50, 75, 100, 125, 175, 225];
    for th in 1..=8u8 {
        assert_eq!(Kind::Wall.max_count(th), clash[usize::from(th) - 1], "Keep {th}");
    }
    // Keep 1 has none; Keep 2 allows 25 and the 26th is refused.
    let t = town_at(1);
    assert_eq!(t.can_buy(Kind::Wall), Err("Upgrade the Keep".into()));
    let mut t = town_at(2);
    let gold = t.gold;
    for i in 0..25 {
        wall(&mut t, 2 + i % 20, 30 + i / 20);
    }
    assert_eq!(t.gold, gold, "placing a wall is free");
    assert!(t.builders_busy() == 0 && t.buildings.iter().filter(|b| b.kind == Kind::Wall).all(|b| b.level == 1), "instant, no mason");
    assert!(t.can_buy(Kind::Wall).is_err(), "26th wall at Keep 2");
    assert!(t.place(Kind::Wall, 10, 36, 0).is_err());
    // Clash's per-level price, HP and Keep gate.
    assert_eq!(Kind::Wall.cost(2), (Res::Gold, 1000));
    assert_eq!(Kind::Wall.cost(8), (Res::Gold, 75000));
    assert_eq!(building_hp(Kind::Wall, 1), 100 * HP);
    assert_eq!(building_hp(Kind::Wall, 8), 3000 * HP);
    assert_eq!(Kind::Wall.max_level_at(2), 2);
    assert_eq!(Kind::Wall.max_level_at(5), 5);
}

#[test]
fn single_wall_upgrade_is_instant_and_needs_no_mason() {
    let mut t = town_at(3);
    let id = wall(&mut t, 5, 30);
    // Every mason busy: a wall still upgrades, at once.
    t.buildings[0].done_at = 1_000_000_000;
    t.buildings[0].started_at = 1;
    let gold = t.gold;
    t.upgrade(id, 0).unwrap();
    assert_eq!((t.get(id).unwrap().level, t.get(id).unwrap().busy(), t.gold), (2, false, gold - 1000));
    t.upgrade(id, 0).unwrap();
    assert_eq!(t.get(id).unwrap().level, 3);
    assert_eq!(t.can_upgrade(id), Err("Needs Keep level 4".into()));
}

#[test]
fn select_row_and_upgrade_row_charge_once_all_or_nothing() {
    let mut t = town_at(4);
    // An L: five along x, three more down z from the first; one apart.
    let row: Vec<u32> = (0..5).map(|i| wall(&mut t, 10 + i, 30)).collect();
    let down: Vec<u32> = (1..4).map(|i| wall(&mut t, 10, 30 + i)).collect();
    let lone = wall(&mut t, 20, 30);
    assert_eq!(t.wall_row(row[2]), row, "the run along x");
    assert_eq!(t.wall_row(down[2]), [vec![row[0]], down.clone()].concat(), "the run along z");
    assert_eq!(t.wall_row(lone), vec![lone]);
    // A different level breaks the row (Clash selects same-level walls).
    t.upgrade(row[4], 0).unwrap();
    assert_eq!(t.wall_row(row[0]), row[..4].to_vec());
    // Upgrade Row: one charge for every piece; refused whole when short.
    let four = t.wall_row(row[0]);
    assert_eq!(t.row_cost(&four), Ok((Res::Gold, 4 * 1000)));
    t.gold = 3999;
    assert!(t.upgrade_row(&four).is_err());
    assert!(four.iter().all(|&id| t.get(id).unwrap().level == 1), "nothing upgraded when short");
    assert_eq!(t.gold, 3999, "nothing charged when short");
    t.gold = 10_000;
    t.upgrade_row(&four).unwrap();
    assert_eq!(t.gold, 6000, "charged once, 4 x 1000");
    assert!(row.iter().all(|&id| t.get(id).unwrap().level == 2));
    // A row of mixed levels is refused.
    assert!(t.row_cost(&[row[0], lone]).is_err());
    // Rotate Row turns the run a quarter about the tapped wall.
    let five = t.wall_row(row[0]);
    assert_eq!(five.len(), 5);
    assert!(t.rotated_row(&five, row[0]).is_err(), "blocked by the down run");
    assert!(t.rotated_row(&five, row[2]).is_ok());
    let mut t2 = town_at(4);
    let r: Vec<u32> = (0..3).map(|i| wall(&mut t2, 10 + i, 20)).collect();
    t2.rotate_row(&r, r[1]).unwrap();
    let at: Vec<(i32, i32)> = r.iter().map(|&id| (t2.get(id).unwrap().x, t2.get(id).unwrap().z)).collect();
    assert_eq!(at, vec![(11, 19), (11, 20), (11, 21)]);
}

fn new_sim() -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(1440.0, 810.0);
    sim.run(1.0);
    sim
}

#[test]
fn walls_keep_chaining_until_cancel_or_the_limit() {
    let mut sim = new_sim();
    sim.world_mut().insert_resource(town_at(2));
    sim.run(100.0);
    sim.post("buy wall");
    sim.run(100.0);
    sim.post("tap 5 30");
    sim.run(100.0);
    for _ in 0..3 {
        sim.post("place");
        sim.run(100.0);
    }
    let w = sim.world();
    let walls: Vec<(i32, i32)> = w.resource::<Town>().buildings.iter().filter(|b| b.kind == Kind::Wall).map(|b| (b.x, b.z)).collect();
    assert_eq!(walls, vec![(5, 30), (6, 30), (7, 30)], "each next wall offered beside the last, the way the line runs");
    assert_eq!(w.resource::<Ui>().placing, "wall", "still placing: the next one waits lifted");
    assert_eq!((w.resource::<Ui>().ghost_x, w.resource::<Ui>().ghost_z), (8, 30));
    // Turning the line: move the waiting piece below the last and place it;
    // the chain then runs that way.
    sim.post("tap 7 31");
    sim.run(100.0);
    sim.post("place");
    sim.run(100.0);
    assert_eq!((sim.world().resource::<Ui>().ghost_x, sim.world().resource::<Ui>().ghost_z), (7, 32));
    // ✗ stops the chain and places nothing more.
    sim.post("cancel");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().placing, "");
    assert_eq!(sim.world().resource::<Town>().count(Kind::Wall), 4);
    // At the Keep's limit the chain ends by itself.
    sim.post("buy wall");
    sim.run(100.0);
    sim.post("tap 5 36");
    sim.run(100.0);
    for _ in 0..30 {
        sim.post("place");
        sim.run(50.0);
    }
    assert_eq!(sim.world().resource::<Town>().count(Kind::Wall), 25);
    assert_eq!(sim.world().resource::<Ui>().placing, "", "the limit ends the chain");
}

#[test]
fn select_row_and_upgrade_row_from_the_buttons() {
    let mut sim = new_sim();
    let mut t = town_at(3);
    let ids: Vec<u32> = (0..6).map(|i| wall(&mut t, 8 + i, 32)).collect();
    let gold = t.gold;
    sim.world_mut().insert_resource(t);
    sim.run(100.0);
    sim.post("tap 10 32");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().selected, ids[2]);
    sim.post("selectrow");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().row, ids);
    sim.post("upgraderow");
    sim.run(100.0);
    let town = sim.world().resource::<Town>();
    assert!(ids.iter().all(|&id| town.get(id).unwrap().level == 2));
    assert_eq!(town.gold, gold - 6 * 1000);
}

/// A 3x3 store in the middle of a ring of walls (x0..x1, z0..z1), with a
/// gap at (gx, gz) if any.
fn walled(gap: Option<(i32, i32)>) -> Vec<Plan> {
    let mut plan = vec![Plan { kind: Kind::GoldStorage, level: 1, x: 20, z: 20, gold: 0, elixir: 0 }];
    for (x, z) in ring(16, 16, 26, 26) {
        if Some((x, z)) != gap {
            plan.push(Plan { kind: Kind::Wall, level: 1, x, z, gold: 0, elixir: 0 });
        }
    }
    plan
}

fn run(b: &mut Battle) -> End {
    for _ in 0..=SCOUT_TICKS + BATTLE_TICKS {
        if let Some(end) = b.step() {
            return end;
        }
    }
    panic!("the battle never ended");
}

fn walls_hurt(b: &Battle) -> usize {
    b.targets.iter().filter(|t| t.kind == Kind::Wall && t.hp < t.max_hp).count()
}

#[test]
fn troops_go_round_through_a_gap_or_break_through() {
    // A gap a few tiles round from where they land: they walk in through it.
    let mut b = Battle::on(&walled(Some((21, 16))), vec![3, 0, 0], 0);
    for i in 0..3 {
        b.deploy(Troop::Fighter, 17 + i, 10).unwrap();
    }
    assert_eq!(run(&mut b), End::Destroyed);
    assert_eq!(walls_hurt(&b), 0, "through the gap, no wall touched");
    // No gap: they break a wall in their way, then take the store.
    let mut b = Battle::on(&walled(None), vec![3, 0, 0], 0);
    for i in 0..3 {
        b.deploy(Troop::Fighter, 17 + i, 10).unwrap();
    }
    assert_eq!(run(&mut b), End::Destroyed);
    assert!(b.targets.iter().any(|t| t.kind == Kind::Wall && !t.alive()), "a wall broken");
    // A gap on the far side (much longer round): they break through instead.
    let mut b = Battle::on(&walled(Some((21, 26))), vec![1, 0, 0], 0);
    b.deploy(Troop::Fighter, 21, 10).unwrap();
    run(&mut b);
    assert!(b.targets.iter().any(|t| t.kind == Kind::Wall && (t.z, t.alive()) == (16, false)), "broke the near wall");
    // The same battle twice is the same battle (deterministic).
    let play = || {
        let mut b = Battle::on(&walled(Some((26, 21))), vec![4, 2, 0], 0);
        for i in 0..4 {
            b.deploy(Troop::Fighter, 10 + i, 10).unwrap();
        }
        b.deploy(Troop::Archer, 30, 30).unwrap();
        b.deploy(Troop::Archer, 31, 30).unwrap();
        run(&mut b);
        b
    };
    assert_eq!(play(), play());
}

#[test]
fn destruction_ignores_walls() {
    let mut b = Battle::on(&walled(None), vec![0, 0, 0], 0);
    assert_eq!((b.buildings(), b.percent()), (1, 0));
    // Every wall down: still 0%, no star.
    for t in b.targets.iter_mut().filter(|t| t.kind == Kind::Wall) {
        t.hp = 0;
    }
    assert_eq!((b.percent(), b.stars()), (0, 0));
    b.targets[0].hp = 0;
    assert_eq!((b.percent(), b.stars()), (100, 2), "the store is everything: 50% and 100%");
    assert_eq!(b.looted_now(), 1, "walls never in the looted mask");
    // Battle round 6 (owner 12-09): a standing wall has the red ring round
    // it too: not on it, not beside it, two out is fine.
    let b = Battle::on(&walled(None), vec![1, 0, 0], 0);
    assert!(b.can_deploy(Troop::Fighter, 18, 14).is_ok());
    assert!(b.can_deploy(Troop::Fighter, 18, 15).is_err());
    assert!(b.can_deploy(Troop::Fighter, 18, 16).is_err());
    // Raider Outpost rings its Keep; the Bandit Camp is open.
    assert!(level_plan(1).iter().any(|p| p.kind == Kind::Wall));
    assert!(level_plan(0).iter().all(|p| p.kind != Kind::Wall));
}

#[test]
fn walls_save_compactly_and_old_saves_have_none() {
    let mut t = Town::bare();
    t.dev_town_hall(0);
    t.dev_town_hall(0);
    t.gold = 3000;
    for i in 0..10 {
        wall(&mut t, 4 + i, 33);
    }
    let id = t.wall_row(t.buildings.last().unwrap().id)[0];
    t.upgrade(id, 0).unwrap();
    let text = t.encode();
    let walls = text.split('#').nth(7).unwrap();
    assert_eq!(walls.split(',').count(), 10);
    assert!(walls.len() < 10 * 14, "a few characters a wall: {walls}");
    let back = Town::decode(&text).expect("reads back");
    assert_eq!(back.encode(), text);
    assert_eq!(back.count(Kind::Wall), 10);
    assert_eq!(back.get(id).unwrap().level, 2);
    // A v7 save (before walls) has none and reads in.
    let v7 = "1900,1500,40,52,6;1,0,2,20,20,0,0,0,0;2,6,2,7,7,0,0,0,25000#4,3,1,61000#0,0#3,2,0,0#31,7,0,0#20000,260,3,2,0,1,20000,72000000,79200000,5#7,20001";
    let old = Town::decode(v7).unwrap();
    assert_eq!(old.count(Kind::Wall), 0);
    assert!(old.encode().contains(&format!("#{SAVE_CONTRACT},20001##")));
    // A walls section in a pre-8 save isn't a village.
    assert!(Town::decode(&format!("{v7}#5.1.1.1")).is_none());
    // More walls than the Keep allows (Keep 2: 25): the newest go, never refused.
    let mut many = Town::decode(&text).unwrap();
    many.buildings[0].level = 2;
    let first = many.next_id;
    for i in 0..30 {
        many.buildings.push(Building { id: first + i, kind: Kind::Wall, level: 1, x: 4 + i as i32, z: 40, ..Building::default() });
    }
    many.next_id += 30;
    let clamped = Town::decode(&many.encode()).expect("clamped, not refused");
    assert_eq!(clamped.count(Kind::Wall), 25);
    assert!(clamped.get(id).is_some(), "the oldest walls stay");
    assert!(clamped.get(first + 29).is_none(), "the newest go");
    assert!(clamped.valid());
}

#[test]
fn a_selected_row_moves_as_one_piece_all_or_nothing() {
    let mut t = town_at(3);
    let ids: Vec<u32> = (0..5).map(|i| wall(&mut t, 8 + i, 30)).collect();
    let rock = wall(&mut t, 11, 26); // stands where the row's 4th wall would land
    // Every wall must fit: one overlap refuses the lot, and nothing moves.
    let before = t.clone();
    assert_eq!(t.move_row(&ids, ids[0], 8, 26).unwrap_err(), "Something is in the way");
    assert_eq!(t, before);
    // Off the map by one wall: refused too.
    assert!(t.move_row(&ids, ids[0], GRID - 4, 10).is_err());
    // Its own tiles count as free: one tile along is fine.
    t.move_row(&ids, ids[0], 9, 30).unwrap();
    let at: Vec<(i32, i32)> = ids.iter().map(|&id| t.get(id).map(|b| (b.x, b.z)).unwrap()).collect();
    assert_eq!(at, (0..5).map(|i| (9 + i, 30)).collect::<Vec<_>>(), "all of it, in shape");
    t.move_row(&ids, ids[2], 20, 10).unwrap();
    let at: Vec<(i32, i32)> = ids.iter().map(|&id| t.get(id).map(|b| (b.x, b.z)).unwrap()).collect();
    assert_eq!(at, (0..5).map(|i| (18 + i, 10)).collect::<Vec<_>>());
    assert_eq!(t.get(rock).map(|b| (b.x, b.z)), Some((11, 26)));
    assert_eq!(t.count(Kind::Wall), 6);
}

#[test]
fn move_after_select_row_lifts_the_whole_row_and_cancel_puts_it_back() {
    let mut sim = new_sim();
    let mut t = town_at(3);
    let ids: Vec<u32> = (0..4).map(|i| wall(&mut t, 8 + i, 32)).collect();
    sim.world_mut().insert_resource(t);
    sim.run(100.0);
    sim.post("tap 9 32");
    sim.run(100.0);
    sim.post("selectrow");
    sim.run(100.0);
    sim.post("lift");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().move_row, ids);
    assert_eq!(sim.world().resource::<Ui>().moving, ids[1]);
    // A tap on the ground carries it there; ✗ puts every wall back.
    sim.post("tap 21 12");
    sim.run(100.0);
    sim.post("cancel");
    sim.run(100.0);
    let town = sim.world().resource::<Town>();
    assert!(ids.iter().enumerate().all(|(i, &id)| town.get(id).map(|b| (b.x, b.z)) == Some((8 + i as i32, 32))));
    drop(town);
    assert!(sim.world().resource::<Ui>().move_row.is_empty());
    // Again (still selected), and ✓ places all four, still a row.
    assert_eq!(sim.world().resource::<Ui>().selected, ids[1]);
    sim.post("selectrow");
    sim.run(100.0);
    sim.post("lift");
    sim.run(100.0);
    sim.post("tap 21 12");
    sim.run(100.0);
    sim.post("place");
    sim.run(100.0);
    let town = sim.world().resource::<Town>();
    let at: Vec<(i32, i32)> = ids.iter().map(|&id| town.get(id).map(|b| (b.x, b.z)).unwrap()).collect();
    assert_eq!(at, vec![(20, 12), (21, 12), (22, 12), (23, 12)]);
    drop(town);
    assert_eq!(sim.world().resource::<Ui>().moving, 0);
}
