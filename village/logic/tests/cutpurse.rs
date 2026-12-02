//! Keep 2-5 pack, piece 1: troops unlock one per Barracks level (Clash), and
//! the Cutpurse (Clash's Goblin) at Barracks level 4: fast, fragile, goes for
//! resource buildings and hits them twice as hard (CLASH-NUMBERS-COMBAT.md
//! 1.1 and 1.4, CLASH-NUMBERS-ECONOMY.md 6 and 8).
use exact_game::*;
use village_logic::battle::*;
use village_logic::economy::*;
use village_logic::*;

fn plan(kind: Kind, x: i32, z: i32) -> Plan {
    Plan { kind, level: 1, x, z, gold: 0, elixir: 0 }
}

/// A bare village at Keep `th` with full Granaries, a Muster Ground and a
/// Barracks at `barracks`.
fn town_with_barracks(th: u8, barracks: u8) -> Town {
    let mut t = Town::bare();
    for _ in 1..th {
        t.dev_town_hall(0);
    }
    t.buildings[0].mark = TRICKLE_PAUSED;
    let add = |t: &mut Town, kind, level, x, z| {
        t.buildings.push(Building { id: t.next_id, kind, level, x, z, ..Building::default() });
        t.next_id += 1;
    };
    add(&mut t, Kind::ElixirStorage, Kind::ElixirStorage.max_level_at(th), 0, 0);
    add(&mut t, Kind::ArmyCamp, 1, 30, 30);
    add(&mut t, Kind::Barracks, barracks, 0, 40);
    t.elixir = t.caps().1;
    t
}

#[test]
fn troops_unlock_one_per_barracks_level_like_clash() {
    let order: Vec<(Troop, u8)> = TROOPS.iter().map(|&t| (t, t.barracks_level())).collect();
    assert_eq!(order[..4], [(Troop::Fighter, 1), (Troop::Archer, 2), (Troop::Brute, 3), (Troop::Looter, 4)]);
    // Clash's Barracks: top level 3, 4, ... 10 at Town Hall 1 to 8, and its
    // cost and time per level (Barracks rev 626620).
    let top: Vec<u8> = (1..=8).map(|th| Kind::Barracks.max_level_at(th)).collect();
    assert_eq!(top, [3, 4, 5, 6, 7, 8, 9, 10]);
    let costs: Vec<u32> = (1..=10).map(|l| Kind::Barracks.cost(l).1).collect();
    assert_eq!(costs, [100, 500, 2500, 5000, 20000, 120000, 270000, 600000, 1000000, 1400000]);
    let secs: Vec<u64> = (1..=10).map(|l| Kind::Barracks.build_secs(l)).collect();
    assert_eq!(secs, [10, 15, 120, 1800, 7200, 14400, 21600, 43200, 86400, 129600]);
    // So Keep 1 (Barracks 3) has the first three troops, and the Cutpurse
    // waits for Keep 2's Barracks 4.
    for (barracks, can) in [(1, 1), (2, 2), (3, 3), (4, 4)] {
        let t = town_with_barracks(2, barracks);
        let ok: Vec<Troop> = TROOPS.into_iter().filter(|&k| t.can_train(k).is_ok()).collect();
        assert_eq!(ok, TROOPS[..can].to_vec(), "Barracks {barracks}");
    }
    let keep1 = town_with_barracks(1, 3);
    assert_eq!(keep1.can_train(Troop::Looter), Err("Needs Barracks level 4".into()));
}

#[test]
fn a_cutpurse_trains_at_barracks_4() {
    let mut t = town_with_barracks(2, 4);
    let grain = t.elixir;
    t.train(Troop::Looter, 0).unwrap();
    assert_eq!(t.elixir, grain - 25);
    assert_eq!(t.queue, vec![Troop::Looter]);
    assert_eq!((Troop::Looter.housing(), Troop::Looter.train_secs()), (1, 30));
    assert_eq!((Troop::Looter.key(), Troop::Looter.name(), Troop::Looter.plural()), ("looter", "Cutpurse", "Cutpurses"));
}

#[test]
fn the_cutpurse_has_clashs_goblin_numbers() {
    // Goblin levels 1-5: hit points and damage per second (a hit a second).
    let hp = [25, 30, 36, 50, 65];
    let dps = [11, 14, 19, 24, 32];
    for l in 1..=5u8 {
        let (h, hit, every, speed, reach) = troop_stats(Troop::Looter, l);
        let i = usize::from(l - 1);
        assert_eq!((h, hit, every), (hp[i] * HP, dps[i] * HP, TPS), "level {l}");
        // 4 tiles a second, 0.4 tile reach: the fastest troop.
        assert_eq!((speed, reach), (4000 / i64::from(TPS), 400));
    }
    let fastest = TROOPS.iter().map(|&t| troop_stats(t, 1).3).max().unwrap();
    assert_eq!(troop_stats(Troop::Looter, 1).3, fastest);
    // Research (Goblin page): Grain, seconds, Scholar's Hall level.
    let research: Vec<_> = (2..=5).map(|l| Troop::Looter.research(l).unwrap()).collect();
    assert_eq!(research, [(45_000, 7200, 1), (100_000, 10_800, 3), (500_000, 21_600, 5), (700_000, 43_200, 6)]);
    assert_eq!(Troop::Looter.top_with_hall(0), 1);
    assert_eq!(Troop::Looter.top_with_hall(6), 5);
}

#[test]
fn a_cutpurse_goes_for_resources_first() {
    // A Ballista and a Ballista-side hut right by the drop; a Treasury far off.
    let layout = [plan(Kind::Cannon, 4, 4), plan(Kind::BuilderHut, 2, 8), plan(Kind::GoldStorage, 30, 30)];
    let mut b = Battle::on(&layout, vec![0, 0, 0, 1], 0);
    b.deploy(Troop::Looter, 1, 1).unwrap();
    b.step();
    assert_eq!(b.units[0].target, Some(2), "runs past the Ballista to the Treasury");
    // Keep, Mints, Farms and both storages all count as resources.
    for kind in [Kind::TownHall, Kind::GoldMine, Kind::ElixirCollector, Kind::GoldStorage, Kind::ElixirStorage] {
        assert!(kind.is_resource(), "{kind:?}");
    }
    for kind in [Kind::Cannon, Kind::ArcherTower, Kind::Mortar, Kind::Barracks, Kind::ArmyCamp, Kind::BuilderHut, Kind::Lab, Kind::Wall] {
        assert!(!kind.is_resource(), "{kind:?}");
    }
    // With no resource left it takes the nearest of anything.
    let mut b = Battle::on(&[plan(Kind::Cannon, 30, 30), plan(Kind::BuilderHut, 4, 4)], vec![0, 0, 0, 1], 0);
    b.deploy(Troop::Looter, 1, 1).unwrap();
    b.step();
    assert_eq!(b.units[0].target, Some(1));
}

#[test]
fn a_cutpurse_hits_resources_twice_as_hard() {
    let hit_on = |kind: Kind| {
        let mut b = Battle::on(&[plan(kind, 10, 10)], vec![0, 0, 0, 1], 0);
        b.deploy(Troop::Looter, 8, 10).unwrap();
        while b.targets[0].hp == b.targets[0].max_hp && !b.over {
            b.step();
        }
        b.targets[0].max_hp - b.targets[0].hp
    };
    let (_, hit, ..) = troop_stats(Troop::Looter, 1);
    assert_eq!(hit_on(Kind::GoldStorage), hit * LOOTER_BONUS);
    assert_eq!(hit_on(Kind::TownHall), hit * 2);
    assert_eq!(hit_on(Kind::GoldMine), hit * 2);
    assert_eq!(hit_on(Kind::Barracks), hit, "anything else: normal damage");
    // Other troops never get the bonus.
    let mut b = Battle::on(&[plan(Kind::GoldStorage, 10, 10)], vec![1, 0, 0, 0], 0);
    b.deploy(Troop::Fighter, 8, 10).unwrap();
    while b.targets[0].hp == b.targets[0].max_hp && !b.over {
        b.step();
    }
    assert_eq!(b.targets[0].max_hp - b.targets[0].hp, troop_stats(Troop::Fighter, 1).1);
}

#[test]
fn cutpurses_loot_a_campaign_level_faster_than_spearmen() {
    // Level 2 has a Ballista guarding its stores (Clash's Goblin rush): the
    // same 15 housing of Cutpurses take its loot sooner than Spearmen.
    let loot_ticks = |t: Troop| {
        let mut reserve = vec![0; TROOPS.len()];
        reserve[t.index()] = 15;
        let mut b = Battle::camp(1, 2, 1, reserve, 0);
        for i in 0..15 {
            b.deploy(t, 0, 16 + i).unwrap();
        }
        let all = CAMPAIGN[1].gold + CAMPAIGN[1].grain;
        let mut ticks = 0;
        while b.gold + b.elixir < all && !b.over {
            b.step();
            ticks += 1;
        }
        (b.gold + b.elixir, ticks)
    };
    let (thief, thief_ticks) = loot_ticks(Troop::Looter);
    let (spear, spear_ticks) = loot_ticks(Troop::Fighter);
    assert!(thief >= spear, "Cutpurses loot at least as much: {thief} vs {spear}");
    assert!(thief_ticks < spear_ticks, "and sooner: {thief_ticks} vs {spear_ticks} ticks");
}

/// A Keep 2 village with a Barracks at level 4, a Muster Ground (30), a
/// Granary and a Treasury: the same save the page test loads
/// (app.test.contract "Train panel: ...").
pub const KEEP2_BARRACKS4: &str = "3000,8000,500,0,7;1,0,2,20,20,0,0,0,0;2,6,4,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0#0,0,0,0,0##0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#0,0,0,0,0,0,0,0,0,0#13,0###1,1,1,1";

fn loaded() -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.post(format!("load 9000 v2|5000|{KEEP2_BARRACKS4}@9000"));
    sim.run(100.0);
    sim
}

#[test]
fn the_page_tests_village_is_keep_2_with_barracks_4() {
    let t = Town::decode(KEEP2_BARRACKS4).expect("a village");
    assert_eq!((t.town_hall_level(), t.barracks_level(), t.housing_cap()), (2, 4, 30));
    // Written in contract 13; since piece 2 (v14) it reads through the
    // v13 -> v14 migration (no Sappers) and round-trips in today's format.
    assert!(KEEP2_BARRACKS4.ends_with("#13,0###1,1,1,1"));
    assert_eq!(t.army, vec![0; TROOPS.len()]);
    assert_eq!(Town::decode(&t.encode()), Some(t.clone()));
    let sim = loaded();
    assert!(!sim.world().resource::<Ui>().load_failed);
    assert_eq!(sim.world().resource::<Town>().barracks_level(), 4);
}

#[test]
fn the_train_panel_greys_a_troop_until_its_barracks_level() {
    // Keep 1's Barracks 3: the Cutpurse row is locked with "Barracks level 4".
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(1.0);
    sim.world_mut().insert_resource(town_with_barracks(1, 3));
    sim.run(100.0);
    let h0 = { let w = sim.world(); hud(w, now_ms(w), String::new()) };
    let row = |hud: &Hud, key: &str| hud.army.iter().find(|r| r.key == key).cloned().unwrap();
    let thief = row(&h0, "looter");
    assert_eq!((thief.name.as_str(), thief.locked, thief.unlock), ("Cutpurse", true, 4));
    assert!(!row(&h0, "brute").locked);
    // At Barracks 4 it trains through the page's command.
    let mut sim = loaded();
    let h = { let w = sim.world(); hud(w, now_ms(w), String::new()) };
    assert!(!row(&h, "looter").locked);
    sim.post("train looter");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Town>().queue, vec![Troop::Looter]);
}

/// A drop tile on the map's edge where the nearest building is not a
/// resource building but a Cutpurse still heads for a Treasury or Granary.
fn storage_tile(level: usize) -> (i32, i32) {
    let plan = level_plan(level);
    let edge = (0..GRID).flat_map(|i| [(i, 0), (i, GRID - 1), (0, i), (GRID - 1, i)]);
    for (x, z) in edge {
        let mut b = Battle::level(level, (0, 0), vec![1; TROOPS.len()], vec![0, 0, 0, 1]);
        if b.deploy(Troop::Looter, x, z).is_err() {
            continue;
        }
        let (ux, uz) = (b.units[0].x, b.units[0].z);
        let nearest = (0..plan.len())
            .filter(|&i| plan[i].kind.scores())
            .min_by_key(|&i| {
                let (cx, cz) = b.targets[i].centre();
                (ux - cx).pow(2) + (uz - cz).pow(2)
            })
            .unwrap();
        b.step();
        let to = b.units[0].target.map(|t| plan[t as usize].kind);
        if !plan[nearest].kind.is_resource() && matches!(to, Some(Kind::GoldStorage | Kind::ElixirStorage)) {
            return (x, z);
        }
    }
    panic!("no such tile on level {}", level + 1);
}

#[test]
fn a_raid_cutpurse_runs_past_a_nearer_building_to_a_storage() {
    // Level 8 (Miser's Hoard) has a Treasury. Drop a Cutpurse where a
    // non-resource building is nearer: it still goes for a storage first.
    let level = 7;
    assert!(level_plan(level).iter().any(|p| p.kind == Kind::GoldStorage));
    let (x, z) = storage_tile(level);
    let mut sim = loaded();
    {
        let w = sim.world_mut();
        let mut t = w.resource_mut::<Town>();
        t.army[Troop::Looter.index()] = 5;
        t.dev_camps();
    }
    sim.post(format!("attack {level}"));
    sim.run(100.0);
    sim.post(format!("troop {}", Troop::Looter.index()));
    sim.post(format!("tap {x} {z}"));
    sim.run(200.0);
    let w = sim.world();
    let b = w.resource::<fight::Fight>().battle.clone().expect("raiding");
    let u = &b.units[0];
    assert_eq!(u.troop, Troop::Looter);
    let kind = b.targets[u.target.unwrap() as usize].kind;
    assert!(matches!(kind, Kind::GoldStorage | Kind::ElixirStorage), "went for {kind:?}");
    assert_eq!(w.resource::<Town>().army[Troop::Looter.index()], 4, "one dropped");
}
