//! Keep 2-5 pack, piece 4: the Mage Tower (placeholder name; Clash's
//! Wizard Tower) from Keep 5, a splash defence that hits ground and air
//! alike, and the Wizard (Clash's Wizard) at Barracks level 7 (Keep 5): a
//! ranged fireball whose 0.3-tile splash hurts the buildings and walls
//! round where it lands (CLASH-NUMBERS-COMBAT.md 1.1, 1.4, 3.1-3.3;
//! CLASH-NUMBERS-ECONOMY.md 6, 8).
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

/// Footprint distance (milli-tiles squared) from (x, z) to a target.
fn edge_d2(t: &village_logic::battle::Target, x: i64, z: i64) -> i64 {
    let (x0, z0) = (i64::from(t.x) * 1000, i64::from(t.z) * 1000);
    let s = i64::from(t.kind.size()) * 1000;
    let dx = (x0 - x).max(x - (x0 + s)).max(0);
    let dz = (z0 - z).max(z - (z0 + s)).max(0);
    dx * dx + dz * dz
}

#[test]
fn the_wizard_unlocks_at_barracks_7_like_clashs_wizard() {
    let order: Vec<(Troop, u8)> = TROOPS.iter().map(|&t| (t, t.barracks_level())).collect();
    assert_eq!(order[6], (Troop::Wizard, 7));
    assert_eq!(TROOPS.len(), 7, "new troops only ever go at the end");
    // Barracks 7 is Keep 5's top (Clash TH5).
    assert_eq!(Kind::Barracks.max_level_at(4), 6);
    assert_eq!(Kind::Barracks.max_level_at(5), 7);
    let keep4 = town_with_barracks(4, 6);
    assert_eq!(keep4.can_train(Troop::Wizard), Err("Needs Barracks level 7".into()));
    assert!(keep4.can_train(Troop::Balloon).is_ok());
    let keep5 = town_with_barracks(5, 7);
    let ok: Vec<Troop> = TROOPS.into_iter().filter(|&k| keep5.can_train(k).is_ok()).collect();
    assert_eq!(ok, TROOPS.to_vec(), "all seven at Barracks 7");
    assert!(screens::unlocks(Kind::Barracks, 6).iter().any(|g| g == "New troop: Wizard"), "{:?}", screens::unlocks(Kind::Barracks, 6));
}

#[test]
fn a_wizard_trains_at_barracks_7() {
    let mut t = town_with_barracks(5, 7);
    let grain = t.elixir;
    t.train(Troop::Wizard, 0).unwrap();
    assert_eq!(t.elixir, grain - 600);
    assert_eq!(t.queue, vec![Troop::Wizard]);
    assert_eq!(t.housing_used(), 4, "four spaces each");
    assert_eq!((Troop::Wizard.cost(1), Troop::Wizard.housing(), Troop::Wizard.train_secs()), (600, 4, 120));
    assert_eq!((Troop::Wizard.key(), Troop::Wizard.name(), Troop::Wizard.plural()), ("wizard", "Wizard", "Wizards"));
    assert!(!Troop::Wizard.flies());
    // Trained in 8 minutes.
    t.settle(480_000);
    assert_eq!(t.army[Troop::Wizard.index()], 1);
}

#[test]
fn the_wizard_has_clashs_wizard_numbers() {
    // Wizard levels 1-5 (rev 2026-11-16): hit points and damage per
    // attack (75, 105, 135, 187.5, 255; a fireball every 1.5 s).
    let hp = [75, 90, 108, 135, 165];
    let hit_tenths = [750, 1050, 1350, 1875, 2550];
    for l in 1..=5u8 {
        let (h, d, every, speed, reach) = troop_stats(Troop::Wizard, l);
        let i = usize::from(l - 1);
        assert_eq!((h, d, every), (hp[i] * HP, hit_tenths[i], TPS * 3 / 2), "level {l}");
        // 16 in-game = 2 tiles a second; 3 tiles' reach.
        assert_eq!((speed, reach), (2000 / i64::from(TPS), 3000));
    }
    assert_eq!(WIZARD_SPLASH, 300, "0.3-tile splash");
    let research: Vec<_> = (2..=5).map(|l| Troop::Wizard.research(l).unwrap()).collect();
    assert_eq!(research, [(120_000, 14_400, 3), (300_000, 18_000, 4), (600_000, 43_200, 5), (1_200_000, 64_800, 6)]);
    // Clash's per-Town-Hall cap: TH5 2, TH6 3, TH7 4, TH8 5.
    let caps: Vec<u8> = (5..=8).map(|k| Troop::Wizard.top_with_hall(Kind::Lab.max_level_at(k))).collect();
    assert_eq!(caps, [2, 3, 4, 5]);
}

#[test]
fn the_mage_tower_has_clashs_wizard_tower_numbers() {
    let per_keep = |f: &dyn Fn(u8) -> usize| (1..=8).map(f).collect::<Vec<_>>();
    let k = Kind::MageTower;
    assert_eq!((k.key(), k.name(), k.size()), ("magetower", "Mage Tower", 3));
    // New kinds only ever go at the end (the Chapel and Sky Keg came after it in piece 5).
    assert_eq!(KINDS[17], k, "new kinds only ever go at the end");
    // Clash: 1 at TH5, 2 at TH6-7, 3 at TH8; top level 2, 3, 4, 6.
    assert_eq!(per_keep(&|th| k.max_count(th)), [0, 0, 0, 0, 1, 2, 2, 3]);
    assert_eq!(per_keep(&|th| k.max_level_at(th) as usize), [0, 0, 0, 0, 2, 3, 4, 6]);
    assert_eq!(k.unlocks_at(), 5);
    let costs: Vec<(Res, u32, u64)> = (1..=6).map(|l| (k.cost(l).0, k.cost(l).1, k.build_secs(l))).collect();
    assert_eq!(
        costs,
        [
            (Res::Gold, 100_000, 3600),
            (Res::Gold, 150_000, 5400),
            (Res::Gold, 250_000, 14_400),
            (Res::Gold, 400_000, 28_800),
            (Res::Gold, 550_000, 36_000),
            (Res::Gold, 660_000, 43_200),
        ]
    );
    assert_eq!((1..=6).map(|l| building_hp(k, l) / HP).collect::<Vec<_>>(), [620, 650, 680, 730, 840, 960]);
    // 7 tiles, a shot every 1.3 s: 14.3, 16.9, 20.8, 26, 31.2, 41.6.
    for (l, dmg) in (1..=6).zip([143, 169, 208, 260, 312, 416]) {
        assert_eq!(defense(k, l), Some((7000, dmg, 39)), "level {l}");
    }
    assert_eq!(reach(k), (0, 1000), "no blind spot, 1-tile splash");
    assert!(k.is_defense() && k.hits_air() && k.hits_ground() && k.keep_limited());
}

#[test]
fn a_mage_tower_is_built_from_keep_5() {
    let keep4 = town_with_barracks(4, 6);
    assert!(keep4.can_buy(Kind::MageTower).is_err());
    let mut t = town_with_barracks(5, 7);
    let gold = t.gold;
    let id = t.place(Kind::MageTower, 20, 30, 0).unwrap();
    assert_eq!(t.gold, gold - 100_000);
    assert!(t.get(id).unwrap().busy(), "an hour's mason job");
    t.settle(3_600_000);
    assert_eq!(t.get(id).unwrap().level, 1);
    // Keep 5 allows one: the second is refused.
    assert!(t.can_buy(Kind::MageTower).is_err());
    // It upgrades to level 2 at Keep 5 (Clash: WT 2 at TH5), not 3.
    t.gold = t.caps().0;
    t.upgrade(id, 3_600_000).unwrap();
    t.settle(3_600_000 + 5_400_000);
    assert_eq!(t.get(id).unwrap().level, 2);
    assert!(t.upgrade(id, 10_000_000).is_err());
    assert_eq!(Town::decode(&t.encode()), Some(t.clone()));
    // Keep 6 allows a second.
    t.dev_town_hall(10_000_000);
    assert!(t.can_buy(Kind::MageTower).is_ok());
}

#[test]
fn a_save_with_too_many_mage_towers_for_its_keep_is_clamped() {
    let mut t = town_with_barracks(5, 7);
    for x in [10, 20] {
        t.buildings.push(Building { id: t.next_id, kind: Kind::MageTower, level: 1, x, z: 30, ..Building::default() });
        t.next_id += 1;
    }
    let back = Town::decode(&t.encode()).expect("clamped, not refused");
    assert_eq!(back.count(Kind::MageTower), 1, "Keep 5 allows one");
}

#[test]
fn the_mage_towers_bolt_hits_every_troop_near_its_target_ground_and_air() {
    // A level 1 Mage Tower; a clump of three Spearmen and a Balloonist
    // within 1 tile of each other, and one Spearman 2 tiles off.
    let layout = [plan(Kind::MageTower, 1, 20, 20), plan(Kind::BuilderHut, 1, 40, 40)];
    let mut b = Battle::on(&layout, vec![4, 0, 0, 0, 0, 1, 0], 0);
    for _ in 0..4 {
        b.deploy(Troop::Fighter, 10, 10).unwrap();
    }
    b.deploy(Troop::Balloon, 10, 10).unwrap();
    // Put them in range, standing still: the clump at (16.5, 21.5), the
    // straggler 2 tiles further out.
    let spots = [(16_500, 21_500), (16_700, 21_500), (16_500, 21_800), (14_500, 21_500), (16_600, 21_600)];
    for (u, &(x, z)) in b.units.iter_mut().zip(spots.iter()) {
        (u.x, u.z) = (x, z);
    }
    let full: Vec<i32> = b.units.iter().map(|u| u.hp).collect();
    // One battle tick: the tower fires at the nearest troop.
    let mut fired = None;
    for _ in 0..3 {
        let before: Vec<(i64, i64)> = b.units.iter().map(|u| (u.x, u.z)).collect();
        b.step();
        if let Some(s) = b.shots.iter().find(|s| s.magic == 1) {
            fired = Some((*s, before));
            break;
        }
    }
    let (shot, before) = fired.expect("the Mage Tower fired");
    let hit = defense(Kind::MageTower, 1).unwrap().1;
    let mut hurt = 0;
    for (i, u) in b.units.iter().enumerate() {
        let (x, z) = before[i];
        let near = (x - shot.to_x).pow(2) + (z - shot.to_z).pow(2) <= MAGE_SPLASH * MAGE_SPLASH;
        // (Troops walk a little the same tick; the splash is round where they stood.)
        let lost = full[i] - u.hp;
        if near {
            assert_eq!(lost, hit, "troop {i} ({:?}) in the splash", u.troop);
            hurt += 1;
        } else {
            assert_eq!(lost, 0, "troop {i} out of it");
        }
    }
    assert!(hurt >= 4, "a splash, not one target: {hurt}");
    assert!(full[4] > b.units[4].hp, "the Balloonist in the clump was hit too");
    assert_eq!(b.units[3].hp, full[3], "the straggler 2 tiles off wasn't");
    assert!(b.blasts.iter().any(|x| x.kind == Kind::MageTower && x.radius == MAGE_SPLASH));
}

#[test]
fn the_mage_tower_reaches_7_tiles_and_shoots_a_lone_balloonist() {
    // A Balloonist 8 tiles from its centre: out of range; at 6: shot.
    let layout = [plan(Kind::MageTower, 2, 20, 20), plan(Kind::BuilderHut, 1, 40, 40)];
    let mut b = Battle::on(&layout, reserve(Troop::Balloon, 1), 0);
    b.deploy(Troop::Balloon, 10, 10).unwrap();
    (b.units[0].x, b.units[0].z) = (21_500 - 8_000, 21_500);
    b.units[0].target = Some(1);
    // Pin it out of range: move it back each tick.
    for _ in 0..3 * TPS {
        (b.units[0].x, b.units[0].z) = (21_500 - 8_000, 21_500);
        b.step();
        assert!(b.shots.iter().all(|s| s.magic != 1), "out of range at 8 tiles");
    }
    let full = b.units[0].hp;
    let mut shots = 0;
    for _ in 0..3 * TPS {
        (b.units[0].x, b.units[0].z) = (21_500 - 6_000, 21_500);
        b.step();
        shots += b.shots.iter().filter(|s| s.magic == 1 && s.air).count();
    }
    assert!(shots >= 2, "shot at 6 tiles: {shots}");
    assert_eq!(full - b.units[0].hp, shots as i32 * defense(Kind::MageTower, 2).unwrap().1);
}

#[test]
fn a_wizards_fireball_splashes_the_buildings_and_walls_beside_its_target() {
    // A hut with two wall pieces touching its bottom-left corner, and a
    // hut well away. A Wizard walking in from the bottom left casts at the
    // hut's corner: the walls beside it take the fireball too.
    let layout = [
        plan(Kind::BuilderHut, 1, 20, 20),
        plan(Kind::Wall, 3, 19, 21),
        plan(Kind::Wall, 3, 20, 22),
        plan(Kind::BuilderHut, 1, 35, 35),
    ];
    let mut b = Battle::on(&layout, reserve(Troop::Wizard, 1), 0);
    b.deploy(Troop::Wizard, 14, 26).unwrap();
    let mut fired = None;
    for _ in 0..20 * TPS {
        b.step();
        if let Some(s) = b.shots.iter().find(|s| s.magic == 2) {
            fired = Some(*s);
            break;
        }
    }
    let s = fired.expect("the Wizard cast");
    let hit = troop_stats(Troop::Wizard, 1).1;
    let ti = b.units[0].target.unwrap() as usize;
    // The fireball lands on the target's nearest edge to the Wizard.
    let t = &b.targets[ti];
    let (x0, z0) = (i64::from(t.x) * 1000, i64::from(t.z) * 1000);
    let size = i64::from(t.kind.size()) * 1000;
    let (hx, hz) = (s.from_x.clamp(x0, x0 + size), s.from_z.clamp(z0, z0 + size));
    let mut splashed = 0;
    for t in &b.targets {
        let lost = t.max_hp - t.hp;
        if edge_d2(t, hx, hz) <= WIZARD_SPLASH * WIZARD_SPLASH {
            assert_eq!(lost, hit.min(t.max_hp), "{:?} at {},{} in the splash", t.kind, t.x, t.z);
            splashed += 1;
        } else {
            assert_eq!(lost, 0, "{:?} at {},{} out of it", t.kind, t.x, t.z);
        }
    }
    assert_eq!(splashed, 3, "the hut and both walls");
    assert_eq!(b.targets[3].hp, b.targets[3].max_hp, "the far hut is untouched");
    // It cast from range (3 tiles + half the target), not in melee.
    let (cx, cz) = b.targets[ti].centre();
    let d = ((s.from_x - cx).pow(2) + (s.from_z - cz).pow(2)).isqrt();
    assert!(d > 1500, "cast from {d} milli-tiles");
    // 1.5 s later, the next fireball.
    let mut next = 0;
    for k in 1..=2 * TPS {
        b.step();
        if b.shots.iter().any(|s| s.magic == 2) {
            next = k;
            break;
        }
    }
    assert_eq!(next, TPS * 3 / 2 + 1);
}

#[test]
fn wizards_clear_a_cluster_faster_than_bowmen_of_the_same_space() {
    // Six huts packed in a block: the Wizards' splash pays off against
    // the same housing of Bowmen (4 Bowmen per Wizard).
    let mut layout = Vec::new();
    for i in 0..3 {
        for j in 0..2 {
            layout.push(plan(Kind::BuilderHut, 1, 20 + 2 * i, 20 + 2 * j));
        }
    }
    let ticks = |t: Troop, n: u32| {
        let mut b = Battle::on(&layout, reserve(t, n), 0);
        for _ in 0..n {
            b.deploy(t, 12, 21).unwrap();
        }
        for k in 0..BATTLE_TICKS {
            if b.step().is_some() {
                return (k, b.percent());
            }
        }
        (BATTLE_TICKS, b.percent())
    };
    let (wiz, wp) = ticks(Troop::Wizard, 3);
    let (bow, bp) = ticks(Troop::Archer, 12);
    assert_eq!((wp, bp), (100, 100));
    assert!(wiz < bow, "Wizards {wiz} ticks vs Bowmen {bow}");
}

#[test]
fn the_camps_mage_towers_stand_where_clashs_wizard_towers_are() {
    // Every Clash Wizard Tower is a Mage Tower and every Mortar a
    // Trebuchet (camps::CAMPS, 2026-12-02 camps-full): camps 27, 29, 34-36,
    // 38, 40-42 have Mage Towers. Leaning Towers' three are level 2 (the wiki's).
    let mut with = Vec::new();
    for n in 0..42 {
        let want = count_of(n, Kind::MageTower);
        let plan = level_plan(n);
        let got = plan.iter().filter(|p| p.kind == Kind::MageTower).count();
        assert_eq!(got, want, "level {} {}", n + 1, CAMPAIGN[n].name);
        assert_eq!(plan.iter().filter(|p| p.kind == Kind::Mortar).count(), count_of(n, Kind::Mortar), "level {}", n + 1);
        if want > 0 {
            with.push(n + 1);
        }
    }
    assert_eq!(with, [27, 29, 34, 35, 36, 38, 40, 41, 42]);
    let mage = |n: usize| level_plan(n).iter().filter(|p| p.kind == Kind::MageTower).map(|p| p.level).collect::<Vec<_>>();
    assert_eq!(mage(34), [2, 2, 2]);
    // Loot is unchanged: the holders and their shares didn't move.
    for n in 0..42 {
        let total = level_plan(n).iter().fold((0, 0), |(g, e), p| (g + p.gold, e + p.elixir));
        assert_eq!(total, (CAMPAIGN[n].gold, CAMPAIGN[n].grain));
    }
}

/// A Keep 5 village with Barracks 7, a Muster Ground (30 spaces), a
/// Granary and a Treasury: the page tests' train-panel save (v16).
pub const KEEP5_BARRACKS7: &str = "3000,8000,500,0,7;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0#0,0,0,0,0,0,0,0##0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#0,0,0,0,0,0,0,0,0,0#16,0###1,1,1,1,1,1,1";

/// A contract 16 save as contract 17 writes it back: the same, with no
/// spells (Keep 2-5 pack piece 5).
/// A v16 save as today's format writes it: contract 17's spells section
/// (none, level 1) and contract 18's per-raid guard (empty).
fn v17(save: &str) -> String {
    format!("{}#0;0;;1##0,0;##;;", save.replacen("#16,0#", &format!("#{SAVE_CONTRACT},0#"), 1))
}

/// A Keep 5 save read today: migration v22 adds its free Dragon Roost (the
/// next id, where the decoded village put it), so the text gains that one building.
fn roost_added(text: &str, t: &Town) -> String {
    let r = t.buildings.iter().find(|b| b.kind == Kind::Roost).expect("a free Roost");
    let (head, rest) = text.split_once('#').unwrap();
    let (nums, buildings) = head.split_once(';').unwrap();
    let mut f: Vec<String> = nums.split(',').map(str::to_string).collect();
    let next: u32 = f[4].parse().unwrap();
    assert_eq!(r.id, next);
    f[4] = (next + 1).to_string();
    format!("{};{buildings};{},20,1,{},{},0,0,0,0#{rest}", f.join(","), r.id, r.x, r.z)
}

fn loaded(save: &str) -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.post(format!("load 9000 v2|5000|{save}@9000"));
    sim.run(100.0);
    sim
}

#[test]
fn the_page_tests_village_is_keep_5_with_barracks_7() {
    let t = Town::decode(KEEP5_BARRACKS7).expect("a village");
    assert_eq!((t.town_hall_level(), t.barracks_level(), t.housing_cap()), (5, 7, 30));
    assert_eq!(t.encode(), roost_added(&v17(KEEP5_BARRACKS7), &t), "nothing clamped (contract 17 adds no spells; v22 adds the free Roost)");
    let mut sim = loaded(KEEP5_BARRACKS7);
    assert!(!sim.world().resource::<Ui>().load_failed);
    let h = { let w = sim.world(); hud(w, now_ms(w), String::new()) };
    let row = h.army.iter().find(|r| r.key == "wizard").cloned().unwrap();
    assert_eq!((row.name.as_str(), row.locked, row.housing, row.cost), ("Wizard", false, 4, 600));
    let shop = h.shop.iter().find(|r| r.key == "magetower").cloned().unwrap();
    assert_eq!((shop.name.as_str(), shop.owned, shop.max, shop.cost), ("Mage Tower", 0, 1, 100_000));
    sim.post("train wizard");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Town>().queue, vec![Troop::Wizard]);
}

/// The same village with 4 Wizards trained and levels 1 to 3 won: the
/// map opens on level 4 (Warlord's Citadel): the raid page test's save.
pub const KEEP5_WIZARDS: &str = "3000,8000,500,0,7;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0#0,0,0,0,0,0,4,0##3,3,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#0,0,0,0,0,0,0,0,0,0#16,0###1,1,1,1,1,1,1";

#[test]
fn a_raid_with_wizards_burns_through_warlords_citadel() {
    let t = Town::decode(KEEP5_WIZARDS).expect("a village");
    assert_eq!(t.encode(), roost_added(&v17(KEEP5_WIZARDS), &t), "nothing clamped (contract 17 adds no spells; v22 adds the free Roost)");
    assert_eq!((t.army.clone(), t.next_level()), (vec![0, 0, 0, 0, 0, 0, 4], 3));
    // What the page test does: attack level 4, pick the Wizard (row 6)
    // and drop all four at the left edge (Dev edge, tile 0,10).
    let mut sim = loaded(KEEP5_WIZARDS);
    sim.post("attack 3");
    sim.run(100.0);
    sim.post(format!("troop {}", Troop::Wizard.index()));
    for _ in 0..4 {
        sim.post("tap 0 10");
    }
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Town>().army[Troop::Wizard.index()], 0, "all four dropped");
    sim.run(20_000.0);
    let h = { let w = sim.world(); hud(w, now_ms(w), String::new()) };
    assert!(h.raid_percent > 0, "they burned something: {}%", h.raid_percent);
    let b = sim.world().resource::<fight::Fight>().battle.clone().expect("raiding");
    assert!(b.targets.iter().any(|t| t.hp < t.max_hp), "fireballs landed");
}
