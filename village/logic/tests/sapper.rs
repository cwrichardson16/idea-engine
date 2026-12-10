//! Keep 2-5 pack, piece 2: the Sapper (placeholder name; Clash's Wall
//! Breaker) at Barracks level 5 (Keep 3): runs for the wall in the way to
//! the nearest building, blows up on contact for 40x damage to walls in a
//! 2-tile blast, and dies doing it (CLASH-NUMBERS-COMBAT.md 1.1 and 1.4,
//! CLASH-NUMBERS-ECONOMY.md 6 and 8).
use exact_game::*;
use village_logic::battle::*;
use village_logic::economy::*;
use village_logic::*;

fn plan(kind: Kind, level: u8, x: i32, z: i32) -> Plan {
    Plan { kind, level, x, z, gold: 0, elixir: 0 }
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

/// A 3x3 store in the middle of a ring of walls at `wall` level.
fn walled(wall: u8) -> Vec<Plan> {
    let mut p = vec![plan(Kind::GoldStorage, 1, 20, 20)];
    for (x, z) in ring(16, 16, 26, 26) {
        p.push(plan(Kind::Wall, wall, x, z));
    }
    p
}

fn reserve(t: Troop, n: u32) -> Vec<u32> {
    let mut r = vec![0; TROOPS.len()];
    r[t.index()] = n;
    r
}

fn run(b: &mut Battle) -> Option<End> {
    for _ in 0..=SCOUT_TICKS + BATTLE_TICKS {
        if let Some(end) = b.step() {
            return Some(end);
        }
    }
    None
}

fn walls_down(b: &Battle) -> Vec<(i32, i32)> {
    b.targets.iter().filter(|t| t.kind == Kind::Wall && !t.alive()).map(|t| (t.x, t.z)).collect()
}

fn walls_hurt(b: &Battle) -> usize {
    b.targets.iter().filter(|t| t.kind == Kind::Wall && t.hp < t.max_hp).count()
}

/// Steps until the Sapper (unit 0) has blown up.
fn until_blown(b: &mut Battle) {
    for _ in 0..BATTLE_TICKS {
        if b.units[0].blew {
            return;
        }
        b.step();
    }
    panic!("the Sapper never blew up");
}

#[test]
fn the_sapper_unlocks_at_barracks_5_like_clashs_wall_breaker() {
    let order: Vec<(Troop, u8)> = TROOPS.iter().map(|&t| (t, t.barracks_level())).collect();
    assert_eq!(order[..5], [(Troop::Fighter, 1), (Troop::Archer, 2), (Troop::Brute, 3), (Troop::Looter, 4), (Troop::Sapper, 5)]);
    // Barracks 5 is Keep 3's top (Clash TH3): Keep 2 can't have Sappers.
    assert_eq!(Kind::Barracks.max_level_at(2), 4);
    assert_eq!(Kind::Barracks.max_level_at(3), 5);
    let keep2 = town_with_barracks(2, 4);
    assert_eq!(keep2.can_train(Troop::Sapper), Err("Needs Barracks level 5".into()));
    assert!(keep2.can_train(Troop::Looter).is_ok());
    let keep3 = town_with_barracks(3, 5);
    let ok: Vec<Troop> = TROOPS.into_iter().filter(|&k| keep3.can_train(k).is_ok()).collect();
    assert_eq!(ok, TROOPS[..5].to_vec(), "all five up to the Sapper at Barracks 5");
    // The Barracks 4 -> 5 upgrade window names it.
    assert!(screens::unlocks(Kind::Barracks, 4).iter().any(|g| g == "New troop: Sapper"), "{:?}", screens::unlocks(Kind::Barracks, 4));
}

#[test]
fn a_sapper_trains_at_barracks_5() {
    let mut t = town_with_barracks(3, 5);
    let grain = t.elixir;
    t.train(Troop::Sapper, 0).unwrap();
    assert_eq!(t.elixir, grain - 360);
    assert_eq!(t.queue, vec![Troop::Sapper]);
    assert_eq!(t.housing_used(), 2, "two spaces each");
    assert_eq!((Troop::Sapper.cost(1), Troop::Sapper.housing(), Troop::Sapper.train_secs()), (360, 2, 60));
    assert_eq!((Troop::Sapper.key(), Troop::Sapper.name(), Troop::Sapper.plural()), ("sapper", "Sapper", "Sappers"));
}

#[test]
fn the_sapper_has_clashs_wall_breaker_numbers() {
    // Wall Breaker levels 1-5 (rev 2026-11-21): hit points, damage, damage
    // when destroyed; walls take 40x.
    let hp = [20, 24, 29, 35, 53];
    let hit = [10, 20, 25, 30, 43];
    let death = [6, 9, 13, 16, 23];
    for l in 1..=5u8 {
        let (h, d, every, speed, reach) = troop_stats(Troop::Sapper, l);
        let i = usize::from(l - 1);
        assert_eq!((h, d, every), (hp[i] * HP, hit[i] * HP, TPS), "level {l}");
        assert_eq!(sapper_death_hit(l), death[i] * HP, "level {l}");
        // 3 tiles a second (24 in-game), 1 tile reach (melee).
        assert_eq!((speed, reach), (3000 / i64::from(TPS), 1000));
    }
    // Clash's "Damage vs. Walls" column is exactly 40x: 400, 800, 1,000, 1,200, 1,720.
    let vs_walls: Vec<i32> = hit.iter().map(|h| h * SAPPER_WALL_BONUS).collect();
    assert_eq!(vs_walls, [400, 800, 1000, 1200, 1720]);
    assert_eq!(SAPPER_SPLASH, 2000, "a 2-tile blast");
    // Research (Wall Breaker page): Grain, seconds, Scholar's Hall level.
    let research: Vec<_> = (2..=5).map(|l| Troop::Sapper.research(l).unwrap()).collect();
    assert_eq!(research, [(80_000, 10_800, 2), (200_000, 14_400, 4), (450_000, 43_200, 5), (1_000_000, 57_600, 6)]);
    // Clash's per-Town-Hall cap: TH3 1, TH4 2, TH5 2, TH6 3, TH7 4, TH8 5.
    let caps: Vec<u8> = (3..=8).map(|k| Troop::Sapper.top_with_hall(Kind::Lab.max_level_at(k))).collect();
    assert_eq!(caps, [1, 2, 2, 3, 4, 5]);
}

#[test]
fn a_sapper_runs_for_the_wall_in_the_way_to_a_building() {
    // A walled store and, nearer the drop, a lone ring with nothing in it:
    // it runs past the empty ring for the wall between it and the store.
    let mut layout = walled(1);
    for (x, z) in ring(4, 4, 8, 8) {
        layout.push(plan(Kind::Wall, 1, x, z));
    }
    let mut b = Battle::on(&layout, reserve(Troop::Sapper, 1), 0);
    b.deploy(Troop::Sapper, 2, 2).unwrap();
    b.step();
    let t = &b.targets[b.units[0].target.unwrap() as usize];
    assert_eq!(t.kind, Kind::Wall);
    assert!((16..=26).contains(&t.x) && (16..=26).contains(&t.z), "past the empty ring to the store's wall, got {},{}", t.x, t.z);
    // Of the store's ring it takes the piece in its way: dropped west of
    // it, a piece on the west side (x 16) facing the store (z 20 to 22).
    let mut b = Battle::on(&walled(1), reserve(Troop::Sapper, 1), 0);
    b.deploy(Troop::Sapper, 5, 21).unwrap();
    b.step();
    let t = &b.targets[b.units[0].target.unwrap() as usize];
    assert_eq!((t.kind, t.x), (Kind::Wall, 16));
    assert!((20..=22).contains(&t.z), "z {}", t.z);
    // A wall closing in nothing is still taken when it is all there is.
    let lone: Vec<Plan> = ring(4, 4, 8, 8).into_iter().map(|(x, z)| plan(Kind::Wall, 1, x, z)).chain([plan(Kind::Cannon, 1, 30, 30)]).collect();
    let mut b = Battle::on(&lone, reserve(Troop::Sapper, 1), 0);
    b.deploy(Troop::Sapper, 2, 2).unwrap();
    b.step();
    assert_eq!(b.targets[b.units[0].target.unwrap() as usize].kind, Kind::Wall);
    // No walls at all: the nearest building.
    let mut b = Battle::on(&[plan(Kind::Cannon, 1, 30, 30), plan(Kind::BuilderHut, 1, 4, 4)], reserve(Troop::Sapper, 1), 0);
    b.deploy(Troop::Sapper, 1, 1).unwrap();
    b.step();
    assert_eq!(b.units[0].target, Some(1));
}

#[test]
fn the_sappers_blast_breaks_walls_in_its_radius() {
    // Level 3 walls (400 hit points): a level 1 Sapper's 10 damage is 400 on a wall.
    let mut b = Battle::on(&walled(3), reserve(Troop::Sapper, 1), 0);
    b.deploy(Troop::Sapper, 5, 21).unwrap();
    until_blown(&mut b);
    let u = &b.units[0];
    assert!(!u.alive(), "it dies in its own blast");
    assert_eq!(b.blasts.len(), 1);
    assert_eq!(b.blasts[0].radius, 2000);
    // Every wall piece within 2 tiles of where it stood is down; none farther.
    let (bx, bz) = (u.x, u.z);
    for t in b.targets.iter().filter(|t| t.kind == Kind::Wall) {
        let (x0, z0) = (i64::from(t.x) * 1000, i64::from(t.z) * 1000);
        let dx = (x0 - bx).max(bx - (x0 + 1000)).max(0);
        let dz = (z0 - bz).max(bz - (z0 + 1000)).max(0);
        let inside = dx * dx + dz * dz <= 2000 * 2000;
        assert_eq!(!t.alive(), inside, "wall {},{}", t.x, t.z);
    }
    let down = walls_down(&b);
    assert!(down.len() >= 3, "a gap a few pieces wide: {down:?}");
    assert!(down.iter().all(|&(x, _)| x == 16), "all on the near side: {down:?}");
    // The store (2+ tiles in) is out of reach: untouched.
    assert_eq!(b.targets[0].hp, b.targets[0].max_hp);
    // A wall too strong for one blast loses exactly 40x the damage.
    let mut b = Battle::on(&walled(8), reserve(Troop::Sapper, 1), 0);
    b.deploy(Troop::Sapper, 5, 21).unwrap();
    until_blown(&mut b);
    let hit = troop_stats(Troop::Sapper, 1).1 * SAPPER_WALL_BONUS;
    let piece = b.targets.iter().find(|t| (t.kind, t.x, t.z) == (Kind::Wall, 16, 21)).unwrap();
    assert_eq!(piece.max_hp - piece.hp, hit);
    assert!(walls_down(&b).is_empty());
    // A building in the blast takes the plain damage.
    let mut b = Battle::on(&[plan(Kind::Cannon, 1, 10, 10)], reserve(Troop::Sapper, 1), 0);
    b.deploy(Troop::Sapper, 7, 11).unwrap();
    until_blown(&mut b);
    assert_eq!(b.targets[0].max_hp - b.targets[0].hp, troop_stats(Troop::Sapper, 1).1);
}

#[test]
fn a_sapper_shot_down_still_goes_off_weaker() {
    // Killed beside a level 8 wall before its blast: the smaller "when
    // destroyed" damage, 40x on the wall, once.
    let mut b = Battle::on(&walled(8), reserve(Troop::Sapper, 1), 0);
    // (Battle round 6: the wall's ring is no-drop, so it lands a tile
    // further out and is set beside the wall.)
    b.deploy(Troop::Sapper, 14, 21).unwrap();
    b.units[0].x += MILLI;
    b.units[0].hp = 0;
    b.step();
    let piece = b.targets.iter().find(|t| (t.kind, t.x, t.z) == (Kind::Wall, 16, 21)).unwrap();
    assert_eq!(piece.max_hp - piece.hp, sapper_death_hit(1) * SAPPER_WALL_BONUS);
    assert!(b.units[0].blew);
    let after = b.targets.clone();
    b.step();
    assert_eq!(b.targets, after, "it goes off once");
}

#[test]
fn troops_walk_through_the_gap_a_sapper_opens() {
    // Level 4 walls (800): Spearmen alone hack through a piece. With one
    // level 2 Sapper first (800 on a wall), they walk in through its gap
    // and never touch another wall, and take the store sooner.
    let spearmen = |sapper: bool| {
        let mut b = Battle::on(&walled(4), vec![4, 0, 0, 0, u32::from(sapper)], 0);
        b.troop_levels = vec![1, 1, 1, 1, 2];
        if sapper {
            b.deploy(Troop::Sapper, 5, 21).unwrap();
            until_blown(&mut b);
        }
        let opened = walls_down(&b);
        for i in 0..4 {
            b.deploy(Troop::Fighter, 5, 19 + i).unwrap();
        }
        let start = b.tick;
        let end = run(&mut b);
        let took = b.tick - start;
        (b, opened, end, took)
    };
    let (with, opened, end, took) = spearmen(true);
    assert_eq!(end, Some(End::Destroyed));
    assert!(!opened.is_empty(), "the Sapper opened a gap");
    assert_eq!(walls_hurt(&with), opened.len(), "no wall touched besides the blown ones");
    let (without, _, end2, took2) = spearmen(false);
    assert_eq!(end2, Some(End::Destroyed));
    assert!(walls_hurt(&without) >= 1, "without a Sapper they break a wall themselves");
    assert!(took < took2, "sooner through the gap: {took} vs {took2} ticks");
    // Deterministic: the same raid twice is the same raid.
    assert_eq!(spearmen(true).0, spearmen(true).0);
}

/// A Keep 3 village with a Barracks at level 5, a Muster Ground (30), a
/// Granary and a Treasury: the save the train-panel page test loads.
pub const KEEP3_BARRACKS5: &str = "3000,8000,500,0,7;1,0,3,20,20,0,0,0,0;2,6,5,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0#0,0,0,0,0,0##0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#0,0,0,0,0,0,0,0,0,0#14,0###1,1,1,1,1";

fn loaded(save: &str) -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.post(format!("load 9000 v2|5000|{save}@9000"));
    sim.run(100.0);
    sim
}

#[test]
fn the_page_tests_village_is_keep_3_with_barracks_5() {
    let t = Town::decode(KEEP3_BARRACKS5).expect("a village");
    assert_eq!((t.town_hall_level(), t.barracks_level(), t.housing_cap()), (3, 5, 30));
    // Written in contract 14; since piece 3 (v15) it reads through the
    // v14 -> v15 migration (no Balloonists) and round-trips in today's format.
    assert!(KEEP3_BARRACKS5.ends_with("#14,0###1,1,1,1,1"));
    assert_eq!(t.army, vec![0; TROOPS.len()]);
    assert_eq!(Town::decode(&t.encode()), Some(t.clone()));
    let mut sim = loaded(KEEP3_BARRACKS5);
    assert!(!sim.world().resource::<Ui>().load_failed);
    let h = { let w = sim.world(); hud(w, now_ms(w), String::new()) };
    let row = h.army.iter().find(|r| r.key == "sapper").cloned().unwrap();
    assert_eq!((row.name.as_str(), row.locked, row.housing, row.cost), ("Sapper", false, 2, 360));
    sim.post("train sapper");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Town>().queue, vec![Troop::Sapper]);
}

/// The same village with 10 Spearmen and 4 Sappers trained and levels 1 to
/// 3 won, so the map opens on level 4 (Warlord's Citadel, walled): the
/// raid page test's save.
pub const KEEP3_SAPPERS: &str = "3000,8000,500,0,7;1,0,3,20,20,0,0,0,0;2,6,5,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0#10,0,0,0,4,0##3,3,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#0,0,0,0,0,0,0,0,0,0#14,0###1,1,1,1,1";

#[test]
fn a_raid_sapper_from_the_left_edge_opens_warlords_citadel() {
    // (Dropped at (0, 22) instead, the cheapest way in runs past a Ballista,
    // which shoots it down short of the wall: its weaker blast hits nothing.)
    let t = Town::decode(KEEP3_SAPPERS).expect("a village");
    // Contract 14, read through the v14 -> v15 migration (see above).
    assert_eq!(Town::decode(&t.encode()), Some(t.clone()));
    assert_eq!((t.army.clone(), t.next_level()), (vec![10, 0, 0, 0, 4, 0, 0], 3));
    // What the page test does: attack the level the map opens on, pick the
    // Sapper (deploy row 4) and drop one on tile (0, 10) (Dev edge): it
    // runs for the wall in front of the camp's north-west huts.
    let mut sim = loaded(KEEP3_SAPPERS);
    sim.post("attack 3");
    sim.run(100.0);
    sim.post(format!("troop {}", Troop::Sapper.index()));
    sim.post("tap 0 10");
    sim.run(100.0);
    let down = |sim: &Sim<Village>| {
        let w = sim.world();
        hud(w, now_ms(w), String::new()).raid_walls_down
    };
    assert_eq!(down(&sim), 0);
    // Camps-full (2026-12-02) put Warlord's Citadel's walls nearer the edge;
    // battle round 6's way in (a wall tile costs its crossing) takes it to
    // a nearer piece: at 1 s (the page test's look) it is still running
    // and nothing is down yet.
    sim.run(900.0);
    assert_eq!(down(&sim), 0, "still running at 1 s");
    let mut blew_at = 0;
    for k in 1..=70 {
        sim.run(100.0);
        if blew_at == 0 && down(&sim) > 0 {
            blew_at = 1000 + 100 * k;
        }
    }
    println!("the Sapper's gap opens by {blew_at} ms");
    let w = sim.world();
    let b = w.resource::<fight::Fight>().battle.clone().expect("raiding");
    assert_eq!(b.units[0].troop, Troop::Sapper);
    assert!(b.units[0].blew, "it reached a wall and blew up");
    assert!(down(&sim) >= 3, "a gap of 3+ pieces: {}", down(&sim));
    assert_eq!(w.resource::<Town>().army[Troop::Sapper.index()], 3, "one dropped");
}

/// A full army at Keep `keep` (as tests/campaign.rs builds it: every Muster
/// Ground at its top, a fifth in Lancers, the rest Spearmen and Bowmen),
/// with `sappers` Sappers in place of Spearmen (2 spaces each).
fn army_with_sappers(keep: u8, sappers: u32) -> Vec<u32> {
    let housing = Kind::ArmyCamp.max_count(keep) as u32 * Kind::ArmyCamp.housing(Kind::ArmyCamp.max_level_at(keep));
    let brutes = housing / 5 / Troop::Brute.housing();
    let rest = housing - brutes * Troop::Brute.housing();
    let archers = rest / 2;
    let fighters = rest - archers - sappers * Troop::Sapper.housing();
    vec![fighters, archers, brutes, 0, sappers, 0, 0]
}

/// The army in three groups along one edge (0 left, 1 top, 2 right, 3
/// bottom), Sappers first in each group, as tests/campaign.rs drops it.
fn drop_army(b: &mut Battle, army: &[u32], side: u8) {
    for (g, &along) in [14, 22, 30].iter().enumerate() {
        for t in [Troop::Sapper, Troop::Brute, Troop::Fighter, Troop::Archer] {
            let n = army[t.index()];
            let share = n / 3 + u32::from((g as u32) < n % 3);
            for k in 0..share {
                let a = along + (k as i32 % 3) - 1;
                let (x, z) = match side {
                    0 => (0, a),
                    1 => (a, 0),
                    2 => (GRID - 1, a),
                    _ => (a, GRID - 1),
                };
                b.deploy(t, x, z).unwrap_or_else(|e| panic!("drop at {x},{z}: {e}"));
            }
        }
    }
}

/// (stars, percent, battle ticks at the end) of a raid on `level` from `side`.
fn raid(level: usize, army: &[u32], side: u8) -> (u8, u32, u32) {
    let keep = CAMPAIGN[level].keep;
    let hall = Kind::Lab.max_level_at(keep);
    let levels: Vec<u8> = TROOPS.iter().map(|t| t.top_with_hall(hall)).collect();
    let mut b = Battle::level(level, (0, 0), levels, army.to_vec());
    drop_army(&mut b, army, side);
    for _ in 0..20 * BATTLE_TICKS {
        if b.step().is_some() {
            break;
        }
    }
    (b.stars(), b.percent(), b.tick)
}


#[test]
fn sappers_win_keep_3s_most_walled_camp_sooner() {
    // The Keep 3 camp with the most wall pieces (Clash's maps, camps::CAMPS:
    // Warlord's Citadel, 78 at levels 1 and 2). A full Keep 3 army (70
    // spaces) with 2 Sappers in place of 4 Spearmen still takes 3 stars
    // from every side, and sooner over the four sides than without them.
    let walls = |n: usize| level_plan(n).iter().filter(|p| p.kind == Kind::Wall).count();
    let level = (0..42).filter(|&n| CAMPAIGN[n].keep == 3).max_by_key(|&n| (walls(n), std::cmp::Reverse(n))).unwrap();
    assert_eq!((CAMPAIGN[level].name, walls(level), wall_level(level)), ("Warlord's Citadel", 78, 2));
    assert_eq!(sooner_with_sappers(level, 2), (3, 3));
}

/// Raids `level` from all four sides with its Keep's full army, with and
/// without `sappers` Sappers in the same space; every raid must take 3
/// stars, and the Sapper army must finish sooner over the four. Returns
/// (stars without, stars with) from the slowest side.
fn sooner_with_sappers(level: usize, sappers: u32) -> (u8, u8) {
    let keep = CAMPAIGN[level].keep;
    let plain = army_with_sappers(keep, 0);
    let sapped = army_with_sappers(keep, sappers);
    let housing = |a: &[u32]| TROOPS.iter().map(|t| a[t.index()] * t.housing()).sum::<u32>();
    assert_eq!(housing(&plain), housing(&sapped), "the same army space");
    let mut total = (0, 0);
    let mut stars = (3, 3);
    for side in 0..4u8 {
        let (s0, _, t0) = raid(level, &plain, side);
        let (s1, _, t1) = raid(level, &sapped, side);
        stars = (stars.0.min(s0), stars.1.min(s1));
        total = (total.0 + t0, total.1 + t1);
    }
    println!("level {} with {sappers} Sappers: {} ticks over four raids, without {}", level + 1, total.1, total.0);
    assert!(total.1 < total.0, "level {}: with Sappers {} ticks over four raids, without {}", level + 1, total.1, total.0);
    stars
}

#[test]
fn sappers_matter_on_keep_5_camps_with_real_walls() {
    // Clash's maps (camps::CAMPS): Thunder Ridge (level 14) has 123 pieces
    // at levels 1 and 2, Lookout Crag (level 17) 73 at 1 to 3. A full Keep 5 army (135
    // spaces) with 6 Sappers (Thunder Ridge) or 4 (Lookout Crag) in place
    // of Spearmen wins every side; at Lookout Crag at least 5% sooner over
    // the four than the same space without them (see below for Thunder Ridge).
    for (level, sappers, name) in [(13, 6, "Thunder Ridge"), (16, 4, "Lookout Crag")] {
        assert_eq!((CAMPAIGN[level].name, CAMPAIGN[level].keep), (name, 5));
        let walls = level_plan(level).iter().filter(|p| p.kind == Kind::Wall).count();
        assert_eq!((walls, wall_level(level)), [(123, 2), (73, 3)][usize::from(level == 16)]);
        let keep = 5;
        let (plain, sapped) = (army_with_sappers(keep, 0), army_with_sappers(keep, sappers));
        let (mut t0, mut t1) = (0, 0);
        for side in 0..4u8 {
            let a = raid(level, &plain, side);
            let b = raid(level, &sapped, side);
            assert_eq!((a.0, b.0), (3, 3), "{name} side {side}");
            t0 += a.2;
            t1 += b.2;
        }
        println!("{name}: with {sappers} Sappers {t1} ticks over four raids, without {t0}");
        // Battle round 6: troops now walk the gaps Thunder Ridge's walls
        // leave instead of hacking through (its plain army went from 3758
        // to 3048 ticks over the four sides, breaking 4 pieces instead of
        // 49 from side 2), and from side 2 the Sappers' gap funnels the
        // army onto its traps, so there only the 3 stars are required.
        if name == "Lookout Crag" {
            assert!(t1 * 100 <= t0 * 95, "{name}: with {sappers} Sappers {t1} ticks over four raids, without {t0}");
        }
    }
}


