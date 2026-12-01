//! ROADMAP step 5.5 chunk 2: traps (Powder Keg = Clash's Bomb, Snare =
//! Spring Trap, Great Keg = Giant Bomb) and the Trebuchet (Clash's Mortar),
//! with Clash's numbers: counts and levels per Keep, costs and times, hidden
//! until triggered, blast and fling, free re-arm, minimum range and splash,
//! camps defended per their Keep, the save, and determinism.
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
    t.buildings.push(Building { id: t.next_id, kind: Kind::GoldStorage, level: 11, x: 0, z: 0, ..Building::default() });
    t.next_id += 1;
    t.buildings.push(Building { id: t.next_id, kind: Kind::GoldStorage, level: 11, x: 40, z: 40, ..Building::default() });
    t.next_id += 1;
    t.gold = t.caps().0;
    t
}

#[test]
fn counts_levels_costs_and_times_per_keep_are_clashs() {
    let count = |k: Kind| (1..=8).map(|th| k.max_count(th)).collect::<Vec<_>>();
    let top = |k: Kind| (1..=8).map(|th| k.max_level_at(th)).collect::<Vec<_>>();
    assert_eq!(count(Kind::Mortar), [0, 0, 1, 1, 1, 2, 3, 4]);
    assert_eq!(count(Kind::Bomb), [0, 0, 2, 2, 4, 4, 6, 6]);
    assert_eq!(count(Kind::SpringTrap), [0, 0, 0, 2, 2, 4, 4, 6]);
    assert_eq!(count(Kind::GiantBomb), [0, 0, 0, 0, 0, 1, 2, 3]);
    assert_eq!(top(Kind::Mortar), [0, 0, 1, 2, 3, 4, 5, 6]);
    assert_eq!(top(Kind::Bomb), [0, 0, 2, 2, 3, 3, 4, 5]);
    assert_eq!(top(Kind::SpringTrap), [0, 0, 0, 1, 1, 1, 2, 3]);
    assert_eq!(top(Kind::GiantBomb), [0, 0, 0, 0, 0, 2, 2, 3]);
    // Unlocks: Trebuchet and Powder Keg at Keep 3, Snare 4, Great Keg 6.
    let unlock: Vec<u8> = [Kind::Mortar, Kind::Bomb, Kind::SpringTrap, Kind::GiantBomb].iter().map(|k| k.unlocks_at()).collect();
    assert_eq!(unlock, [3, 3, 4, 6]);
    // Clash's prices (Gold) and build times.
    assert_eq!((Kind::Mortar.cost(1), Kind::Mortar.build_secs(1)), ((Res::Gold, 5000), 1800));
    assert_eq!((Kind::Mortar.cost(6), Kind::Mortar.build_secs(6)), ((Res::Gold, 500_000), 28_800));
    assert_eq!((Kind::Bomb.cost(1), Kind::Bomb.build_secs(1)), ((Res::Gold, 400), 0));
    assert_eq!((Kind::Bomb.cost(2), Kind::Bomb.build_secs(2)), ((Res::Gold, 1000), 60));
    assert_eq!((Kind::SpringTrap.cost(1), Kind::SpringTrap.build_secs(1)), ((Res::Gold, 2000), 0));
    assert_eq!((Kind::GiantBomb.cost(1), Kind::GiantBomb.build_secs(1)), ((Res::Gold, 12_500), 0));
    assert_eq!((Kind::GiantBomb.cost(3), Kind::GiantBomb.build_secs(3)), ((Res::Gold, 220_000), 10_800));
    // Sizes: traps 1x1 (Great Keg 2x2), the Trebuchet 3x3.
    assert_eq!([Kind::Bomb, Kind::SpringTrap, Kind::GiantBomb, Kind::Mortar].map(|k| k.size()), [1, 1, 2, 3]);
    // Stats: Mortar HP and damage per hit; trap damage, radii and capacity.
    assert_eq!(building_hp(Kind::Mortar, 1), 400 * HP);
    assert_eq!(defense(Kind::Mortar, 1), Some((11 * MILLI, 20 * HP, 5 * TPS)));
    assert_eq!(defense(Kind::Mortar, 6), Some((11 * MILLI, 55 * HP, 5 * TPS)));
    assert_eq!(reach(Kind::Mortar), (4 * MILLI, 1500));
    assert_eq!(trap(Kind::Bomb, 1), Some((1500, 3000, 20 * HP, 0)));
    assert_eq!(trap(Kind::SpringTrap, 1), Some((1000, 0, 0, 10)));
    assert_eq!(trap(Kind::GiantBomb, 2), Some((2000, 3500, 200 * HP, 0)));
}

#[test]
fn traps_place_at_once_upgrade_with_a_mason_and_keep_to_the_keeps_count() {
    let t = town_at(2);
    assert_eq!(t.can_buy(Kind::Bomb), Err("Upgrade the Keep".into()));
    assert_eq!(t.can_buy(Kind::Mortar), Err("Upgrade the Keep".into()));
    let mut t = town_at(3);
    let gold = t.gold;
    let a = t.place(Kind::Bomb, 10, 30, 0).unwrap();
    t.place(Kind::Bomb, 12, 30, 0).unwrap();
    assert_eq!(t.gold, gold - 800, "two Powder Kegs at 400 each");
    assert_eq!(t.builders_busy(), 0, "level 1 is placed at once, no mason");
    assert_eq!(t.get(a).unwrap().level, 1);
    assert!(t.armed(a), "a new trap is armed");
    assert!(t.can_buy(Kind::Bomb).is_err(), "a third at Keep 3");
    assert_eq!(t.can_buy(Kind::SpringTrap), Err("Upgrade the Keep".into()));
    // Level 2 takes a minute and a mason; level 3 needs Keep 5.
    t.upgrade(a, 0).unwrap();
    assert_eq!(t.builders_busy(), 1);
    t.settle(60_000);
    assert_eq!(t.get(a).unwrap().level, 2);
    assert_eq!(t.can_upgrade(a), Err("Needs Keep level 5".into()));
    // The Trebuchet: 5,000 gold and 30 minutes of a mason.
    let m = t.place(Kind::Mortar, 20, 30, 0).unwrap();
    assert_eq!((t.get(m).unwrap().level, t.builders_busy()), (0, 1));
    t.settle(1_800_000);
    assert_eq!(t.get(m).unwrap().level, 1);
    assert!(t.can_buy(Kind::Mortar).is_err(), "one at Keep 3");
}

/// A Keep far away (so troops have a goal) and the given extras.
fn plan_with(extra: &[Plan]) -> Vec<Plan> {
    let mut plan = vec![Plan { kind: Kind::TownHall, level: 1, x: 38, z: 38, gold: 0, elixir: 0 }];
    plan.extend_from_slice(extra);
    plan
}

fn at(kind: Kind, level: u8, x: i32, z: i32) -> Plan {
    Plan { kind, level, x, z, gold: 0, elixir: 0 }
}

/// Drops `n` of `t` somewhere legal, then puts them at (x, z) milli-tiles.
fn put(b: &mut Battle, t: Troop, n: usize, x: i64, z: i64) {
    for _ in 0..n {
        b.deploy(t, 2, 2).unwrap();
        let u = b.units.last_mut().unwrap();
        u.x = x;
        u.z = z;
    }
}

#[test]
fn a_powder_keg_is_hidden_until_a_troop_comes_near_then_blasts_once() {
    let plan = plan_with(&[at(Kind::Bomb, 1, 10, 10)]);
    let mut b = Battle::on(&plan, vec![3, 0, 0], 0);
    let (cx, cz) = b.targets[1].centre();
    assert!(b.targets[1].hidden(), "armed and hidden");
    // A trap never blocks a drop, and is no building to destroy.
    assert!(b.can_deploy(Troop::Fighter, 10, 10).is_ok());
    assert_eq!(b.buildings(), 1);
    // Two tiles out (trigger is 1.5): nothing happens.
    put(&mut b, Troop::Fighter, 1, cx + 3000, cz);
    put(&mut b, Troop::Fighter, 1, cx + 2000, cz + 1500);
    b.step();
    assert!(b.targets[1].hidden());
    assert!(b.units.iter().all(|u| u.hp == 45 * HP));
    // One walks within 1.5 tiles: it blasts every troop within 3 tiles for 20.
    put(&mut b, Troop::Fighter, 1, cx + 1200, cz);
    b.step();
    assert!(!b.targets[1].hidden(), "fired: seen now");
    assert!(!b.targets[1].alive());
    let hp: Vec<i32> = b.units.iter().map(|u| u.hp).collect();
    // The near ones (about 1.2 and 2.5 tiles) lost exactly 20; the one
    // about 3 tiles out, walking away toward the Keep, is outside the blast.
    assert_eq!(hp[2], 25 * HP);
    assert_eq!(hp[1], 25 * HP);
    assert_eq!(hp[0], 45 * HP);
    assert_eq!(b.blasts.len(), 1);
    // Fires once: no more damage after.
    b.step();
    b.step();
    assert_eq!(b.units[2].hp, 25 * HP);
    assert_eq!(b.sprung(), vec![1]);
    // Traps never count toward % or stars.
    assert_eq!(b.percent(), 0);
}

#[test]
fn a_snare_flings_up_to_its_capacity_biggest_first() {
    // Twelve Spearmen on a level-1 Snare (capacity 10): ten fly off, two stay.
    let plan = plan_with(&[at(Kind::SpringTrap, 1, 10, 10)]);
    let mut b = Battle::on(&plan, vec![12, 0, 3], 0);
    let (cx, cz) = b.targets[1].centre();
    put(&mut b, Troop::Fighter, 12, cx, cz);
    b.step();
    let flung = b.units.iter().filter(|u| u.flung > 0).count();
    assert_eq!(flung, 10);
    assert!(b.units.iter().filter(|u| u.flung > 0).all(|u| !u.alive()));
    assert_eq!(b.units.iter().filter(|u| u.alive()).count(), 2);
    assert!(!b.targets[1].alive(), "sprung");
    // Three Lancers (housing 5 each): the two biggest that fit go; one stays unhurt (level 1 does no damage).
    let plan = plan_with(&[at(Kind::SpringTrap, 1, 10, 10)]);
    let mut b = Battle::on(&plan, vec![1, 0, 3], 0);
    let (cx, cz) = b.targets[1].centre();
    put(&mut b, Troop::Fighter, 1, cx + 300, cz);
    put(&mut b, Troop::Brute, 3, cx, cz);
    b.step();
    let gone: Vec<Troop> = b.units.iter().filter(|u| u.flung > 0).map(|u| u.troop).collect();
    assert_eq!(gone, vec![Troop::Brute, Troop::Brute], "Lancers first, up to 10 housing");
    let (lance_hp, ..) = troop_stats(Troop::Brute, 1);
    assert!(b.units.iter().any(|u| u.troop == Troop::Brute && u.hp == lance_hp));
    assert!(b.units.iter().any(|u| u.troop == Troop::Fighter && u.alive()));
}

#[test]
fn the_trebuchet_is_blind_inside_four_tiles() {
    // A Spearman hacking at the Trebuchet stands inside its 4-tile blind
    // ring: it is never fired at.
    let plan = plan_with(&[at(Kind::Mortar, 1, 20, 20)]);
    let mut b = Battle::on(&plan, vec![1, 0, 0], 0);
    let (cx, cz) = b.targets[1].centre();
    put(&mut b, Troop::Fighter, 1, cx + 1900, cz);
    let mut fired = 0;
    for _ in 0..300 {
        b.step();
        fired += b.shots.len();
    }
    assert!(b.shells.is_empty() && fired == 0, "never fires at a troop inside 4 tiles");
    assert_eq!(b.units[0].hp, 45 * HP);
    assert!(b.targets[1].hp < b.targets[1].max_hp, "the Spearman was hitting it");
}

#[test]
fn a_trebuchet_stone_is_lobbed_lands_later_and_splashes() {
    let plan = plan_with(&[at(Kind::Mortar, 1, 20, 20)]);
    let mut b = Battle::on(&plan, vec![2, 0, 0], 0);
    let (cx, cz) = b.targets[1].centre();
    // A Spearman 7 tiles out: in range (4 to 11).
    put(&mut b, Troop::Fighter, 1, cx + 7000, cz);
    b.step();
    assert_eq!(b.shots.len(), 1, "it fires at once");
    let s = b.shots[0];
    // (The Spearman stepped toward it first, so it is a little under 7 tiles.)
    assert!(s.lob && s.ball && s.ticks == lob_ticks(s.to_x - s.from_x) && s.ticks >= 30, "a lobbed stone, {} ticks", s.ticks);
    assert_eq!(b.shells.len(), 1);
    assert_eq!(b.units[0].hp, 45 * HP, "no damage until it lands");
    // The stone lands where the troop stood: on its own it hits whoever is
    // within 1.5 tiles of there then (here: someone we put on the spot).
    let (lx, lz, land) = (b.shells[0].x, b.shells[0].z, b.shells[0].land);
    put(&mut b, Troop::Fighter, 1, 0, 0);
    while b.tick + 1 < land {
        b.units[1].x = lx + 1000;
        b.units[1].z = lz;
        b.step();
    }
    b.units[1].x = lx + 1000;
    b.units[1].z = lz;
    b.step();
    assert!(b.shells.is_empty(), "landed");
    assert_eq!(b.units[1].hp, 25 * HP, "1 tile from the landing spot: 20 damage");
    assert!(b.blasts.iter().any(|x| x.kind == Kind::Mortar));
    // Splash: three on the spot and one 2 tiles away; one stone hits three.
    let plan = plan_with(&[at(Kind::Mortar, 1, 20, 20)]);
    let mut b = Battle::on(&plan, vec![4, 0, 0], 0);
    put(&mut b, Troop::Fighter, 4, 0, 0);
    b.shells.push(Shell { x: 5000, z: 5000, land: 1, damage: 20 * HP, splash: 1500 });
    let spots = [(5000, 5000), (5000, 6400), (6000, 5000), (7000, 5000)];
    for (u, &(x, z)) in b.units.iter_mut().zip(&spots) {
        u.x = x;
        u.z = z;
    }
    b.step();
    let hurt: Vec<bool> = b.units.iter().map(|u| u.hp < 45 * HP).collect();
    assert_eq!(hurt, [true, true, true, false]);
}

#[test]
fn re_arming_is_free_and_sprung_traps_survive_a_save() {
    let mut t = town_at(4);
    let a = t.place(Kind::Bomb, 10, 30, 0).unwrap();
    let s = t.place(Kind::SpringTrap, 12, 30, 0).unwrap();
    let plan_traps = |t: &Town| plans_from_town(t).iter().filter(|p| p.kind.is_trap()).count();
    assert_eq!(plan_traps(&t), 2, "armed traps defend");
    t.spring_traps(&[a]);
    assert!(!t.armed(a) && t.armed(s));
    assert_eq!(plan_traps(&t), 1, "a sprung trap doesn't fire again until re-armed");
    // The sprung list is saved.
    let back = Town::decode(&t.encode()).unwrap();
    assert_eq!(back.sprung, vec![a]);
    assert!(!back.armed(a) && back.armed(s));
    // Re-arm all: free, every trap armed again.
    let (gold, elixir, gems) = (t.gold, t.elixir, t.gems);
    assert_eq!(t.rearm_all(), 1);
    assert!(t.armed(a) && t.sprung.is_empty());
    assert_eq!((t.gold, t.elixir, t.gems), (gold, elixir, gems));
    assert_eq!(plan_traps(&t), 2);
    // A sprung id that isn't a trap (or is gone) is dropped on load.
    let mut bad = t.clone();
    bad.sprung = vec![1, 999, s, s];
    let read = Town::decode(&bad.encode()).expect("clamped, not refused");
    assert_eq!(read.sprung, vec![s]);
}

#[test]
fn decode_clamps_traps_and_trebuchets_to_the_keep_and_refunds_them() {
    let mut t = town_at(3);
    t.place(Kind::Bomb, 10, 30, 0).unwrap();
    t.place(Kind::Bomb, 12, 30, 0).unwrap();
    // Two more Kegs and a second Trebuchet than Keep 3 allows (a hand-edited save).
    for x in [14, 16] {
        t.buildings.push(Building { id: t.next_id, kind: Kind::Bomb, level: 1, x, z: 30, ..Building::default() });
        t.next_id += 1;
    }
    for x in [20, 25] {
        t.buildings.push(Building { id: t.next_id, kind: Kind::Mortar, level: 1, x, z: 30, ..Building::default() });
        t.next_id += 1;
    }
    let newest = t.next_id - 1;
    t.gold = 1000;
    assert!(!t.valid());
    let read = Town::decode(&t.encode()).expect("clamped, not refused");
    assert_eq!((read.count(Kind::Bomb), read.count(Kind::Mortar)), (2, 1));
    assert!(read.get(newest).is_none(), "the newest go");
    assert_eq!(read.gold, 1000 + 2 * 400 + 5000, "what they cost comes back");
    assert!(read.valid());
}

#[test]
fn a_trim_refund_over_storage_is_paid_in_crowns_not_lost() {
    // Load once so the storages sit at what Keep 3 allows.
    let mut t = Town::decode(&town_at(3).encode()).unwrap();
    // Two Trebuchets where Keep 3 allows one, with Gold 1,000 short of full.
    for x in [20, 25] {
        t.buildings.push(Building { id: t.next_id, kind: Kind::Mortar, level: 1, x, z: 30, ..Building::default() });
        t.next_id += 1;
    }
    let cap = t.caps().0;
    t.gold = cap - 1000;
    let gems = t.gems;
    let read = Town::decode(&t.encode()).expect("clamped, not refused");
    assert_eq!(read.count(Kind::Mortar), 1);
    assert_eq!(read.gold, cap, "storage fills first");
    // The other 4,000 of the 5,000 refund comes back as Crowns.
    assert_eq!(read.gems, gems + gems_for_resources(4000));
    assert!(gems_for_resources(4000) > 0);
    assert!(read.valid());
}

#[test]
fn camps_get_a_trebuchet_and_traps_by_their_keep_without_overlaps() {
    for keep in 1..=8u8 {
        for camp in 0..CAMPS.len() {
            let plan = camp_plan(camp, keep);
            let camp_keep = plan.iter().find(|p| p.kind == Kind::TownHall).unwrap().level;
            for kind in [Kind::Mortar, Kind::Bomb, Kind::SpringTrap, Kind::GiantBomb] {
                let n = plan.iter().filter(|p| p.kind == kind).count();
                assert_eq!(n, kind.max_count(camp_keep), "camp {camp} raider Keep {keep}: {kind:?}");
                assert!(plan.iter().filter(|p| p.kind == kind).all(|p| p.level >= 1 && p.level <= kind.max_level_at(camp_keep)));
            }
            // Nothing overlaps; buildings come first, then walls, then traps.
            for (i, a) in plan.iter().enumerate() {
                for b in &plan[..i] {
                    let (sa, sb) = (a.kind.size(), b.kind.size());
                    let hit = a.x < b.x + sb && b.x < a.x + sa && a.z < b.z + sb && b.z < a.z + sa;
                    assert!(!hit, "camp {camp} Keep {keep}: {:?} on {:?}", a.kind, b.kind);
                }
            }
            let order: Vec<u8> = plan.iter().map(|p| if p.kind.scores() { 0 } else if p.kind == Kind::Wall { 1 } else { 2 }).collect();
            assert!(order.windows(2).all(|w| w[0] <= w[1]), "camp {camp} Keep {keep} order");
        }
    }
    // A Keep 3 raider meets the Citadel at its Keep 5: a Trebuchet, 4 Kegs, 2 Snares.
    let c = camp_plan(3, 3);
    assert_eq!([Kind::Mortar, Kind::Bomb, Kind::SpringTrap].map(|k| c.iter().filter(|p| p.kind == k).count()), [1, 4, 2]);
    // Keep 1's first camp is still bare.
    assert!(camp_plan(0, 1).iter().all(|p| !p.kind.is_trap() && p.kind != Kind::Mortar));
}

#[test]
fn a_battle_with_traps_and_a_trebuchet_replays_exactly() {
    let go = || {
        let mut b = Battle::camp(3, 4, 1, vec![30, 30, 4], 0);
        for i in 0..30 {
            let _ = b.deploy(Troop::Fighter, 2 + i % 10, 2);
            let _ = b.deploy(Troop::Archer, 2, 3 + i % 10);
        }
        for i in 0..4 {
            let _ = b.deploy(Troop::Brute, 20 + i, 1);
        }
        let mut log = Vec::new();
        for _ in 0..BATTLE_TICKS {
            let end = b.step();
            log.push((b.units.iter().map(|u| i64::from(u.hp) + u.x * 7 + u.z * 13).sum::<i64>(), b.shells.len(), b.blasts.len()));
            if end.is_some() {
                break;
            }
        }
        (log, b.stars(), b.percent(), b.sprung(), b.units.iter().filter(|u| u.flung > 0).count())
    };
    let first = go();
    assert_eq!(first, go());
    // Something fired: traps sprang or stones landed.
    assert!(first.0.iter().any(|&(_, _, blasts)| blasts > 0));
}

#[test]
fn the_world_re_arms_all_and_dev_springs_only_in_dev_mode() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(1.0);
    let mut t = town_at(3);
    let id = t.place(Kind::Bomb, 10, 30, 0).unwrap();
    sim.world_mut().insert_resource(t);
    sim.post("dev spring".to_string());
    sim.run(100.0);
    assert!(sim.world().resource::<Town>().armed(id), "dev needs dev mode");
    sim.post("devmode on".to_string());
    sim.post("dev spring".to_string());
    sim.run(100.0);
    assert!(!sim.world().resource::<Town>().armed(id));
    assert_eq!(hud(sim.world(), now_ms(sim.world()), String::new()).sprung, 1);
    let gold = sim.world().resource::<Town>().gold;
    sim.post("rearm".to_string());
    sim.run(100.0);
    let t = sim.world().resource::<Town>();
    assert!(t.armed(id) && t.sprung.is_empty());
    assert_eq!(t.gold, gold, "free");
}
