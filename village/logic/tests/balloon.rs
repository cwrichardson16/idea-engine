//! Keep 2-5 pack, piece 3: the first flyer and the anti-air defence.
//! The Balloonist (placeholder name; Clash's Balloon) at Barracks level 6
//! (Keep 4): flies over walls to the defences, drops 1.2-tile bombs every
//! 3 s and one more as it falls; the Ballista, the Trebuchet and every trap
//! are ground-only, the Watchtower hits both. The Skyguard (placeholder;
//! Clash's Air Defense) from Keep 4: air only, hard-hitting (CLASH-NUMBERS-
//! COMBAT.md 1.1, 1.4, 3.1-3.3, 4; CLASH-NUMBERS-ECONOMY.md 6, 8).
use exact_game::*;
use village_logic::battle::*;
use village_logic::economy::*;
use village_logic::*;

fn plan(kind: Kind, level: u8, x: i32, z: i32) -> Plan {
    Plan { kind, level, x, z, gold: 0, elixir: 0 }
}

/// A bare village at Keep `th` with full Granaries and Treasuries, a
/// Muster Ground and a Barracks at `barracks`.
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
    add(&mut t, Kind::GoldStorage, Kind::GoldStorage.max_level_at(th), 0, 5);
    add(&mut t, Kind::ArmyCamp, 1, 30, 30);
    add(&mut t, Kind::Barracks, barracks, 0, 40);
    (t.gold, t.elixir) = t.caps();
    t
}

fn reserve(t: Troop, n: u32) -> Vec<u32> {
    let mut r = vec![0; TROOPS.len()];
    r[t.index()] = n;
    r
}

#[test]
fn the_balloonist_unlocks_at_barracks_6_like_clashs_balloon() {
    let order: Vec<(Troop, u8)> = TROOPS.iter().map(|&t| (t, t.barracks_level())).collect();
    assert_eq!(order[5], (Troop::Balloon, 6));
    assert!(TROOPS.len() >= 6, "new troops only ever go at the end");
    // Barracks 6 is Keep 4's top (Clash TH4).
    assert_eq!(Kind::Barracks.max_level_at(3), 5);
    assert_eq!(Kind::Barracks.max_level_at(4), 6);
    let keep3 = town_with_barracks(3, 5);
    assert_eq!(keep3.can_train(Troop::Balloon), Err("Needs Barracks level 6".into()));
    assert!(keep3.can_train(Troop::Sapper).is_ok());
    let keep4 = town_with_barracks(4, 6);
    let ok: Vec<Troop> = TROOPS.into_iter().filter(|&k| keep4.can_train(k).is_ok()).collect();
    assert_eq!(ok, TROOPS[..6].to_vec(), "all six up to the Balloonist at Barracks 6");
    assert!(screens::unlocks(Kind::Barracks, 5).iter().any(|g| g == "New troop: Balloonist"), "{:?}", screens::unlocks(Kind::Barracks, 5));
}

#[test]
fn a_balloonist_trains_at_barracks_6() {
    let mut t = town_with_barracks(4, 6);
    let grain = t.elixir;
    t.train(Troop::Balloon, 0).unwrap();
    assert_eq!(t.elixir, grain - 1050);
    assert_eq!(t.queue, vec![Troop::Balloon]);
    assert_eq!(t.housing_used(), 5, "five spaces each");
    assert_eq!((Troop::Balloon.cost(1), Troop::Balloon.housing(), Troop::Balloon.train_secs()), (1050, 5, 120));
    assert_eq!((Troop::Balloon.key(), Troop::Balloon.name(), Troop::Balloon.plural()), ("balloon", "Balloonist", "Balloonists"));
    assert!(Troop::Balloon.flies());
    assert!(TROOPS.iter().filter(|t| t.flies()).eq([Troop::Balloon].iter()), "the only flyer");
}

#[test]
fn the_balloonist_has_clashs_balloon_numbers() {
    // Balloon levels 1-5 (rev 2026-11-16): hit points, damage per attack
    // (one every 3 s), damage upon death.
    let hp = [150, 180, 216, 280, 390];
    let hit = [75, 96, 144, 216, 324];
    let death = [25, 32, 48, 72, 108];
    for l in 1..=5u8 {
        let (h, d, every, speed, reach) = troop_stats(Troop::Balloon, l);
        let i = usize::from(l - 1);
        assert_eq!((h, d, every), (hp[i] * HP, hit[i] * HP, 3 * TPS), "level {l}");
        assert_eq!(balloon_death_hit(l), death[i] * HP, "level {l}");
        // 10 in-game = 1.25 tiles a second; 0.5 tile reach.
        assert_eq!((speed, reach), (1250 / i64::from(TPS), 500));
    }
    assert_eq!(BALLOON_SPLASH, 1200, "1.2-tile bombs");
    let research: Vec<_> = (2..=5).map(|l| Troop::Balloon.research(l).unwrap()).collect();
    assert_eq!(research, [(100_000, 14_400, 2), (400_000, 21_600, 4), (720_000, 64_800, 5), (1_300_000, 86_400, 6)]);
    // Clash's per-Town-Hall cap: TH4 2, TH5 2, TH6 3, TH7 4, TH8 5.
    let caps: Vec<u8> = (4..=8).map(|k| Troop::Balloon.top_with_hall(Kind::Lab.max_level_at(k))).collect();
    assert_eq!(caps, [2, 2, 3, 4, 5]);
}

#[test]
fn the_skyguard_has_clashs_air_defense_numbers() {
    let per_keep = |f: &dyn Fn(u8) -> usize| (1..=8).map(f).collect::<Vec<_>>();
    let k = Kind::AirDefense;
    assert_eq!((k.key(), k.name(), k.size()), ("skyguard", "Skyguard", 3));
    assert_eq!(KINDS[16], k, "new kinds only ever go at the end");
    assert_eq!(per_keep(&|th| k.max_count(th)), [0, 0, 0, 1, 1, 2, 3, 3]);
    assert_eq!(per_keep(&|th| k.max_level_at(th) as usize), [0, 0, 0, 2, 3, 4, 5, 6]);
    assert_eq!(k.unlocks_at(), 4);
    let costs: Vec<(Res, u32, u64)> = (1..=6).map(|l| (k.cost(l).0, k.cost(l).1, k.build_secs(l))).collect();
    assert_eq!(
        costs,
        [
            (Res::Gold, 22_000, 3600),
            (Res::Gold, 90_000, 7200),
            (Res::Gold, 210_000, 21_600),
            (Res::Gold, 500_000, 43_200),
            (Res::Gold, 800_000, 64_800),
            (Res::Gold, 1_000_000, 86_400),
        ]
    );
    assert_eq!((1..=6).map(|l| building_hp(k, l) / HP).collect::<Vec<_>>(), [800, 850, 900, 950, 1000, 1050]);
    // 10 tiles, a shot a second: 80, 110, 140, 160, 190, 230.
    for (l, dmg) in (1..=6).zip([80, 110, 140, 160, 190, 230]) {
        assert_eq!(defense(k, l), Some((10_000, dmg * HP, TPS)), "level {l}");
    }
    assert!(k.is_defense() && k.hits_air() && !k.hits_ground());
    assert!(Kind::ArcherTower.hits_air() && Kind::ArcherTower.hits_ground());
    for ground in [Kind::Cannon, Kind::Mortar] {
        assert!(ground.hits_ground() && !ground.hits_air(), "{ground:?}");
    }
}

#[test]
fn a_skyguard_is_built_from_keep_4_one_at_a_time() {
    let keep3 = town_with_barracks(3, 5);
    assert!(keep3.can_buy(Kind::AirDefense).is_err());
    let mut t = town_with_barracks(4, 6);
    let gold = t.gold;
    let id = t.place(Kind::AirDefense, 20, 30, 0).unwrap();
    assert_eq!(t.gold, gold - 22_000);
    assert!(t.get(id).unwrap().busy(), "an hour's mason job");
    t.settle(3_600_000);
    assert_eq!(t.get(id).unwrap().level, 1);
    // Keep 4 allows one: the second is refused.
    assert!(t.can_buy(Kind::AirDefense).is_err());
    // It upgrades to level 2 at Keep 4 (Clash: AD 2 at TH4), not 3.
    t.gold = t.caps().0;
    t.upgrade(id, 3_600_000).unwrap();
    t.settle(3_600_000 + 7_200_000);
    assert_eq!(t.get(id).unwrap().level, 2);
    assert!(t.upgrade(id, 11_000_000).is_err());
    // It round-trips through the save.
    assert_eq!(Town::decode(&t.encode()), Some(t.clone()));
}

#[test]
fn a_save_with_too_many_skyguards_for_its_keep_is_clamped() {
    let mut t = town_with_barracks(4, 6);
    for x in [10, 20] {
        t.buildings.push(Building { id: t.next_id, kind: Kind::AirDefense, level: 1, x, z: 30, ..Building::default() });
        t.next_id += 1;
    }
    let back = Town::decode(&t.encode()).expect("clamped, not refused");
    assert_eq!(back.count(Kind::AirDefense), 1, "Keep 4 allows one");
}

#[test]
fn balloonists_fly_over_walls_straight_to_the_defences() {
    // A Ballista in a closed ring of level 8 walls (3,000 hit points): a
    // Balloonist flies straight over the ring, never stops at a wall.
    let mut layout = vec![plan(Kind::Cannon, 1, 20, 20), plan(Kind::GoldStorage, 1, 4, 20)];
    for (x, z) in ring(16, 16, 26, 26) {
        layout.push(plan(Kind::Wall, 8, x, z));
    }
    let mut b = Battle::on(&layout, reserve(Troop::Balloon, 1), 0);
    b.deploy(Troop::Balloon, 0, 21).unwrap();
    // It goes for the defence (Balloon: defences first), not the nearer store.
    b.step();
    assert_eq!(b.units[0].target, Some(0));
    let mut last_x = b.units[0].x;
    for _ in 0..BATTLE_TICKS {
        b.step();
        let u = &b.units[0];
        assert_eq!(u.wall, None, "it never sticks to a wall");
        assert!(u.x >= last_x, "it never turns back to walk round");
        last_x = u.x;
        if !b.targets[0].alive() {
            break;
        }
    }
    assert!(!b.targets[0].alive(), "the Ballista fell to its bombs");
    assert!(b.units[0].alive(), "the Ballista can't shoot it");
    assert_eq!(b.units[0].hp, troop_stats(Troop::Balloon, 1).0, "not a scratch");
}

#[test]
fn ground_defences_and_traps_never_touch_a_balloonist() {
    // A Ballista, a Trebuchet (stone splash), a Powder Keg, a Snare and a
    // Great Keg right under its path, and a Spearman beside it: the traps
    // stay armed, the Ballista and Trebuchet aim only at the Spearman.
    let layout = vec![
        plan(Kind::Cannon, 5, 20, 10),
        plan(Kind::Mortar, 4, 20, 30),
        plan(Kind::Bomb, 5, 10, 21),
        plan(Kind::SpringTrap, 3, 12, 21),
        plan(Kind::GiantBomb, 3, 14, 20),
        plan(Kind::BuilderHut, 1, 20, 20),
    ];
    let mut b = Battle::on(&layout, vec![0, 0, 0, 0, 0, 1, 0], 0);
    b.deploy(Troop::Balloon, 0, 21).unwrap();
    let full = b.units[0].hp;
    for _ in 0..40 * TPS {
        b.step();
    }
    assert_eq!(b.units[0].hp, full, "no ground defence or trap hurt it");
    for t in b.targets.iter().filter(|t| t.kind.is_trap()) {
        assert!(t.alive(), "{:?} never fired", t.kind);
    }
    assert_eq!(b.targets[0].aim, 0, "the Ballista never aimed at it");
    // A Spearman walking the same line sets them off (they're real traps).
    let mut b = Battle::on(&layout, vec![1, 0, 0, 0, 0, 0, 0], 0);
    b.deploy(Troop::Fighter, 0, 21).unwrap();
    for _ in 0..20 * TPS {
        b.step();
    }
    assert!(b.targets.iter().any(|t| t.kind.is_trap() && !t.alive()), "a trap fired on the Spearman");
}

#[test]
fn the_watchtower_and_the_skyguard_shoot_it_down() {
    // A level 1 Watchtower hits air: the Balloonist loses 5.5 a shot.
    let mut b = Battle::on(&[plan(Kind::ArcherTower, 1, 20, 20)], reserve(Troop::Balloon, 1), 0);
    b.deploy(Troop::Balloon, 12, 21).unwrap();
    let full = b.units[0].hp;
    for _ in 0..2 * TPS {
        b.step();
    }
    assert!(b.units[0].hp < full, "the Watchtower hit it");
    assert_eq!((full - b.units[0].hp) % 55, 0, "in 5.5 hits");
    assert!(b.shots.is_empty() || b.shots.iter().all(|s| s.air));
    // A level 1 Skyguard: 80 a second, two shots and a bit kill a level 1
    // Balloonist (150).
    let layout = [plan(Kind::AirDefense, 1, 20, 20), plan(Kind::BuilderHut, 1, 40, 40)];
    let mut b = Battle::on(&layout, vec![1, 0, 0, 0, 0, 1, 0], 0);
    b.deploy(Troop::Balloon, 12, 21).unwrap();
    b.deploy(Troop::Fighter, 13, 25).unwrap();
    let mut air_shots = 0;
    for _ in 0..4 * TPS {
        b.step();
        air_shots += b.shots.iter().filter(|s| s.air).count();
        assert!(b.shots.iter().all(|s| s.air), "the Skyguard never shoots the ground");
    }
    assert!(!b.units[0].alive(), "two Skyguard shots kill a level 1 Balloonist");
    assert_eq!(air_shots, 2);
    let (spear_hp, ..) = troop_stats(Troop::Fighter, 1);
    assert_eq!(b.units[1].hp, spear_hp, "the Spearman beside it is never shot");
}

#[test]
fn its_bombs_splash_buildings_and_walls() {
    // It bombs from over its target's centre (2026-12-03), so the 1.2-tile
    // splash reaches past the edge of a 2x2 Lodge (1 tile from its centre):
    // a Lodge and a wall piece touching it, one Lodge farther off. One bomb
    // hits the near ones, the full damage each.
    let layout = [
        plan(Kind::BuilderHut, 1, 20, 20),
        plan(Kind::BuilderHut, 1, 18, 20),
        plan(Kind::Wall, 3, 22, 20),
        plan(Kind::BuilderHut, 1, 30, 30),
    ];
    let mut b = Battle::on(&layout, reserve(Troop::Balloon, 1), 0);
    b.deploy(Troop::Balloon, 14, 21).unwrap();
    let mut bombed = false;
    for _ in 0..30 * TPS {
        b.step();
        if b.targets[0].hp < b.targets[0].max_hp {
            bombed = true;
            break;
        }
    }
    assert!(bombed, "it reached the Lodges and bombed them");
    let hit = troop_stats(Troop::Balloon, 1).1;
    let (x, z) = (b.units[0].x, b.units[0].z);
    let within = |t: &village_logic::battle::Target| {
        let (x0, z0) = (i64::from(t.x) * 1000, i64::from(t.z) * 1000);
        let s = i64::from(t.kind.size()) * 1000;
        let dx = (x0 - x).max(x - (x0 + s)).max(0);
        let dz = (z0 - z).max(z - (z0 + s)).max(0);
        dx * dx + dz * dz <= BALLOON_SPLASH * BALLOON_SPLASH
    };
    for t in &b.targets {
        let lost = t.max_hp - t.hp;
        if within(t) {
            assert_eq!(lost, hit.min(t.max_hp), "{:?} at {},{} in the splash", t.kind, t.x, t.z);
        } else {
            assert_eq!(lost, 0, "{:?} at {},{} out of it", t.kind, t.x, t.z);
        }
    }
    assert!(b.targets.iter().filter(|t| within(t)).count() >= 2, "a splash, not one target");
    assert!(b.targets[3].hp == b.targets[3].max_hp);
    assert_eq!(b.blasts.last().map(|x| x.radius), Some(BALLOON_SPLASH));
}

#[test]
fn a_balloonist_shot_down_drops_its_last_bomb_once() {
    let layout = [plan(Kind::BuilderHut, 1, 20, 20), plan(Kind::Cannon, 1, 30, 30)];
    let mut b = Battle::on(&layout, reserve(Troop::Balloon, 1), 0);
    b.deploy(Troop::Balloon, 10, 10).unwrap();
    // Shot down right beside the hut (0.5 tile off its edge).
    (b.units[0].x, b.units[0].z) = (19_500, 21_000);
    b.units[0].hp = 0;
    b.step();
    assert_eq!(b.targets[0].max_hp - b.targets[0].hp, balloon_death_hit(1));
    assert!(b.units[0].blew);
    let after = b.targets.clone();
    b.step();
    assert_eq!(b.targets, after, "once");
}

/// A Keep 4 village with Barracks 6, a Muster Ground (30 spaces), a
/// Granary and a Treasury: the page tests' train-panel save (v15).
pub const KEEP4_BARRACKS6: &str = "3000,8000,500,0,7;1,0,4,20,20,0,0,0,0;2,6,6,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0#0,0,0,0,0,0,0##0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#0,0,0,0,0,0,0,0,0,0#15,0###1,1,1,1,1,1";

fn loaded(save: &str) -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.post(format!("load 9000 v2|5000|{save}@9000"));
    sim.run(100.0);
    sim
}

#[test]
fn the_page_tests_village_is_keep_4_with_barracks_6() {
    let t = Town::decode(KEEP4_BARRACKS6).expect("a village");
    assert_eq!((t.town_hall_level(), t.barracks_level(), t.housing_cap()), (4, 6, 30));
    // Written in contract 15; since piece 4 (v16) it reads through the
    // v15 -> v16 migration (no Wizards) and round-trips in today's format.
    assert!(KEEP4_BARRACKS6.ends_with("#15,0###1,1,1,1,1,1"));
    assert_eq!(t.army, vec![0; TROOPS.len()]);
    assert_eq!(Town::decode(&t.encode()), Some(t.clone()));
    let mut sim = loaded(KEEP4_BARRACKS6);
    assert!(!sim.world().resource::<Ui>().load_failed);
    let h = { let w = sim.world(); hud(w, now_ms(w), String::new()) };
    let row = h.army.iter().find(|r| r.key == "balloon").cloned().unwrap();
    assert_eq!((row.name.as_str(), row.locked, row.housing, row.cost), ("Balloonist", false, 5, 1050));
    let shop = h.shop.iter().find(|r| r.key == "skyguard").cloned().unwrap();
    assert_eq!((shop.name.as_str(), shop.owned, shop.max, shop.cost), ("Skyguard", 0, 1, 22_000));
    sim.post("train balloon");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Town>().queue, vec![Troop::Balloon]);
}

/// The same village with 4 Balloonists trained and levels 1 to 3 won: the
/// map opens on level 4 (Warlord's Citadel, walled): the raid page test's save.
pub const KEEP4_BALLOONS: &str = "3000,8000,500,0,7;1,0,4,20,20,0,0,0,0;2,6,6,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0#0,0,0,0,0,4,0##3,3,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#0,0,0,0,0,0,0,0,0,0#15,0###1,1,1,1,1,1";

#[test]
fn a_raid_balloonist_flies_over_warlords_citadels_walls() {
    let t = Town::decode(KEEP4_BALLOONS).expect("a village");
    // Contract 15, read through the v15 -> v16 migration (see above).
    assert_eq!(Town::decode(&t.encode()), Some(t.clone()));
    assert_eq!((t.army.clone(), t.next_level()), (vec![0, 0, 0, 0, 0, 4, 0], 3));
    // What the page test does: attack level 4, pick the Balloonist (row 5)
    // and drop one at the left edge (Dev edge, tile 0,10).
    let mut sim = loaded(KEEP4_BALLOONS);
    sim.post("attack 3");
    sim.run(100.0);
    sim.post(format!("troop {}", Troop::Balloon.index()));
    sim.post("tap 0 10");
    sim.run(100.0);
    let hud_now = |sim: &Sim<Village>| {
        let w = sim.world();
        hud(w, now_ms(w), String::new())
    };
    // The page test's checks: still outside after 4 s, inside the wall
    // line by 14 s with no wall down.
    sim.run(4000.0);
    assert_eq!(hud_now(&sim).raid_over_walls, 0, "still outside");
    sim.run(10_000.0);
    let h = hud_now(&sim);
    assert_eq!((h.raid_over_walls, h.raid_walls_down), (1, 0), "over the walls, none broken");
    let b = sim.world().resource::<fight::Fight>().battle.clone().expect("raiding");
    assert!(b.units[0].alive(), "no Watchtower or Skyguard there: nothing can hit it");
    assert_eq!(b.units[0].wall, None);
    assert_eq!(sim.world().resource::<Town>().army[Troop::Balloon.index()], 3, "one dropped");
}

/// A Keep `keep` army of Balloonists only (every Muster Ground at its top).
fn balloon_army(keep: u8) -> Vec<u32> {
    let housing = Kind::ArmyCamp.max_count(keep) as u32 * Kind::ArmyCamp.housing(Kind::ArmyCamp.max_level_at(keep));
    reserve(Troop::Balloon, housing / Troop::Balloon.housing())
}

#[test]
fn the_camps_skyguards_stand_where_clashs_air_defenses_are_and_shoot_balloonists() {
    // A camp has as many Skyguards as Clash's map has Air Defenses
    // (camps::CAMPS, 2026-12-02 camps-full); Thunder Ridge's is level 1
    // and Leaning Towers' level 3 (the wiki's).
    for n in 0..42 {
        let want = count_of(n, Kind::AirDefense);
        let got = level_plan(n).iter().filter(|p| p.kind == Kind::AirDefense).count();
        assert_eq!(got, want, "level {} {}", n + 1, CAMPAIGN[n].name);
        if n < 13 {
            assert_eq!(want, 0, "none before level 14");
        }
    }
    let air = |n: usize| level_plan(n).iter().filter(|p| p.kind == Kind::AirDefense).map(|p| p.level).collect::<Vec<_>>();
    assert_eq!(air(13), [1]);
    assert_eq!(air(34), [3]);
    // A Keep 5 army of Balloonists on Thunder Ridge (level 14): the
    // Skyguard shoots them, so more fall than on the same camp with its
    // Skyguard swapped for a hut (as it was before).
    let n = 13;
    let army = balloon_army(5);
    let levels: Vec<u8> = TROOPS.iter().map(|t| t.top_with_hall(Kind::Lab.max_level_at(5))).collect();
    let raid = |plan: &[Plan]| {
        let mut b = Battle::on(plan, army.clone(), 0);
        b.troop_levels = levels.clone();
        b.untimed = true;
        for k in 0..army[Troop::Balloon.index()] {
            b.deploy(Troop::Balloon, 0, 8 + (k as i32 * 2) % 28).unwrap();
        }
        let mut shot = 0;
        for _ in 0..20 * BATTLE_TICKS {
            shot += b.shots.iter().filter(|s| s.air && plan.iter().any(|p| p.kind == Kind::AirDefense && {
                let half = 1500;
                (i64::from(p.x) * 1000 + half, i64::from(p.z) * 1000 + half) == (s.from_x, s.from_z)
            })).count();
            if b.step().is_some() {
                break;
            }
        }
        (b.units.iter().filter(|u| !u.alive()).count(), shot, b.percent())
    };
    let with = level_plan(n);
    let without: Vec<Plan> = with.iter().map(|p| if p.kind == Kind::AirDefense { Plan { kind: Kind::BuilderHut, level: 1, ..*p } } else { *p }).collect();
    let (dead_with, shots_with, _) = raid(&with);
    let (dead_without, shots_without, _) = raid(&without);
    assert!(shots_with > 0, "the Skyguard fired at the Balloonists");
    assert_eq!(shots_without, 0);
    assert!(dead_with > dead_without, "more Balloonists fall to a Skyguard: {dead_with} vs {dead_without}");
}

#[test]
fn over_the_walls_is_zero_at_a_camp_without_walls() {
    // Bandit Camp (level 1) has no walls: the HUD count must not overflow.
    let mut sim = loaded(KEEP4_BALLOONS);
    sim.post("attack 0");
    sim.run(100.0);
    sim.post(format!("troop {}", Troop::Balloon.index()));
    sim.post("tap 0 10");
    sim.run(2000.0);
    let w = sim.world();
    assert_eq!(hud(w, now_ms(w), String::new()).raid_over_walls, 0);
}

/// The Balloonist flies right over its target, centred on it, and drops its
/// first bomb one bomb interval (3 s) after it arrives (Clash's Balloon;
/// TROOP-STATS-AUDIT-2026-12-03.md items 5-6). Until 2026-12-03 it stopped
/// 0.5 tile beside the target's edge and bombed at once.
#[test]
fn a_balloonist_hovers_over_its_target_and_bombs_after_one_interval() {
    let layout = [plan(Kind::Cannon, 1, 20, 20)];
    let mut b = Battle::on(&layout, reserve(Troop::Balloon, 1), 0);
    b.deploy(Troop::Balloon, 10, 21).unwrap();
    let (cx, cz) = b.targets[0].centre();
    let (_, hit, every, ..) = troop_stats(Troop::Balloon, 1);
    let mut last = (b.units[0].x, b.units[0].z);
    let mut arrived = None;
    let mut first_bomb = None;
    for tick in 1..=60 * TPS {
        b.step();
        let u = &b.units[0];
        let now = (u.x, u.z);
        if arrived.is_none() && now == last {
            arrived = Some(tick);
        }
        if arrived.is_some() {
            assert_eq!(now, last, "it stays put while it bombs");
        }
        last = now;
        if b.targets[0].hp < b.targets[0].max_hp {
            first_bomb = Some(tick);
            break;
        }
    }
    let (arrived, first_bomb) = (arrived.expect("it arrived"), first_bomb.expect("it bombed"));
    // Over the centre (to whole-number rounding), not 0.5 tile off the edge.
    let off = (last.0 - cx).abs().max((last.1 - cz).abs());
    assert!(off <= 5, "hovers over the centre: {last:?} vs {:?}", (cx, cz));
    let blast = b.blasts.last().expect("a bomb");
    assert_eq!((blast.x, blast.z, blast.radius), (last.0, last.1, BALLOON_SPLASH), "the bomb falls under it, on the target");
    assert_eq!(first_bomb - arrived, every, "one bomb interval (3 s) after it arrives, not at once");
    assert_eq!(b.targets[0].max_hp - b.targets[0].hp, hit, "a full bomb");
}

/// Centred over a 3x3 defence, its bomb lands 1.5 tiles from every edge, so
/// the 1.2-tile splash stays on the defence: a Lodge and a wall touching it
/// take nothing (before 2026-12-03 it bombed from beside the edge and hit
/// what stood on its side).
#[test]
fn a_centred_bomb_on_a_3x3_defence_misses_its_neighbours() {
    let layout = [
        plan(Kind::Cannon, 1, 20, 20),
        plan(Kind::BuilderHut, 1, 18, 20),
        plan(Kind::Wall, 3, 23, 21),
        plan(Kind::Wall, 3, 21, 19),
    ];
    let mut b = Battle::on(&layout, reserve(Troop::Balloon, 1), 0);
    b.deploy(Troop::Balloon, 10, 21).unwrap();
    let mut bombs = 0;
    for _ in 0..60 * TPS {
        let before = b.targets[0].hp;
        b.step();
        if b.targets[0].hp < before {
            bombs += 1;
        }
        if bombs == 2 {
            break;
        }
    }
    assert_eq!(bombs, 2, "it bombed the Ballista twice");
    for t in &b.targets[1..] {
        assert_eq!(t.hp, t.max_hp, "{:?} at {},{} touching the Ballista: untouched", t.kind, t.x, t.z);
    }
}

/// Shot down while it hovers over its target, it still drops its last bomb
/// there, once.
#[test]
fn shot_down_over_its_target_it_still_drops_its_death_bomb() {
    let layout = [plan(Kind::Cannon, 1, 20, 20)];
    let mut b = Battle::on(&layout, reserve(Troop::Balloon, 1), 0);
    b.deploy(Troop::Balloon, 10, 21).unwrap();
    let (cx, cz) = b.targets[0].centre();
    let mut last = (b.units[0].x, b.units[0].z);
    loop {
        b.step();
        let now = (b.units[0].x, b.units[0].z);
        if now == last {
            break;
        }
        last = now;
    }
    assert!((last.0 - cx).abs() <= 5 && (last.1 - cz).abs() <= 5, "over the Ballista");
    assert_eq!(b.targets[0].hp, b.targets[0].max_hp, "no bomb yet");
    b.units[0].hp = 0;
    b.step();
    assert_eq!(b.targets[0].max_hp - b.targets[0].hp, balloon_death_hit(1));
    assert!(b.units[0].blew);
    let after = b.targets.clone();
    b.step();
    assert_eq!(b.targets, after, "once");
}

/// A battle check: one level 1 Balloonist alone against a level 1 Ballista
/// (which can't shoot air) flies about 11 tiles in about 9 s, then needs
/// ceil(HP / 75) bombs 3 s apart, the first 3 s after it arrives.
#[test]
fn a_balloonist_destroys_a_defence_in_a_sensible_time() {
    let layout = [plan(Kind::Cannon, 1, 20, 20)];
    let mut b = Battle::on(&layout, reserve(Troop::Balloon, 1), 0);
    b.deploy(Troop::Balloon, 10, 21).unwrap();
    let (cx, cz) = b.targets[0].centre();
    let (x0, z0) = (b.units[0].x, b.units[0].z);
    let mut ticks = 0;
    while b.targets[0].alive() && ticks < BATTLE_TICKS {
        b.step();
        ticks += 1;
    }
    assert!(!b.targets[0].alive(), "the Ballista fell");
    assert!(b.units[0].alive());
    let (_, hit, every, speed, _) = troop_stats(Troop::Balloon, 1);
    let bombs = (building_hp(Kind::Cannon, 1) + hit - 1) / hit;
    let dist = ((cx - x0) * (cx - x0) + (cz - z0) * (cz - z0)).isqrt();
    let fly = (dist + speed - 1) / speed;
    // Bombs fall `every` + 1 ticks apart once it bombs (the cooldown tick
    // counts too, as for every troop); the first `every` after it arrives.
    let want = fly as u32 + every + (bombs as u32 - 1) * (every + 1);
    // Within 2% (whole-number steps on a slant fly a touch slower).
    assert!(ticks.abs_diff(want) <= want / 50 + 3, "{ticks} ticks, about {want} expected ({bombs} bombs)");
    assert!(ticks < 45 * TPS, "well inside a 3-minute battle: {} s", ticks / TPS);
}
