//! The single-player map (ROADMAP 5.6 chunk B, village/CLASH-CAMPAIGN.md):
//! Clash's 42 goblin levels for Keep 1 to 8, loot paid once and taken as
//! its holders are damaged, unlocked by winning the level before.
use village_logic::battle::*;
use village_logic::economy::*;

/// Clash's loot table, levels 1 to 42 (Single_Player_Campaign rev 625835).
const LOOT: [(u32, u32); 42] = [
    (500, 500), (500, 500), (1500, 1500), (2500, 2500), (3000, 3000), (4000, 4000), (5000, 5000),
    (8000, 4000), (8000, 8000), (8000, 12000), (10000, 14000), (20000, 10000), (14000, 14000),
    (20000, 10000), (16000, 16000), (17000, 17000), (16000, 20000), (24000, 14000), (20000, 20000),
    (15000, 30000), (24000, 24000), (25000, 25000), (30000, 30000), (35000, 35000), (40000, 40000),
    (45000, 45000), (20000, 80000), (60000, 60000), (70000, 70000), (150000, 2000), (80000, 80000),
    (90000, 90000), (50000, 140000), (150000, 50000), (110000, 110000), (120000, 120000),
    (130000, 130000), (2000, 270000), (140000, 140000), (150000, 150000), (150000, 150000), (150000, 150000),
];
/// The Keep (Clash's TH column) of each level.
const KEEP: [u8; 42] = [
    1, 1, 2, 3, 3, 3, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7, 7, 7, 8, 8, 8, 8, 8,
    8, 8, 8,
];
/// Clash's own level names (never shipped).
const CLASH_NAMES: [&str; 42] = [
    "Payback", "Goblin Forest", "Goblin Outpost", "Rocky Fort", "Goblin Gauntlet", "Cannonball Run",
    "Two Smoking Barrels", "Gold Rush", "Maginot Line", "Rat Valley", "Brute Force", "Gobbotown",
    "M is for Mortar", "Megablaster", "Immovable Object", "Fort Knobs", "Watchtower", "Fool's Gold",
    "Thoroughfare", "Bouncy Castle", "Fikova", "Gobbo Campus", "Danny Boy", "Ommahha Beech", "Walls of Steel",
    "Sicilian Defense", "Obsidian Tower", "Arrow Head", "Red Carpet", "Natural Defense", "Steel Gauntlet",
    "Queen's Gambit", "Full Frontal", "Chimp in Armor", "Faulty Towers", "Point Man", "Triple A",
    "Goblin Picnic", "Bait 'n Switch", "Collateral Damage", "Choose Wisely", "Mega Evil",
];

#[test]
fn forty_two_levels_with_clash_loot_and_our_names() {
    assert_eq!(CAMPAIGN.len(), 42);
    assert_eq!(CAMP_COUNT, 42);
    for (n, l) in CAMPAIGN.iter().enumerate() {
        assert_eq!((l.gold, l.grain), LOOT[n], "level {}", n + 1);
        assert_eq!(l.keep, KEEP[n], "level {}", n + 1);
        if n > 0 {
            assert!(l.keep >= CAMPAIGN[n - 1].keep, "Keep never goes down");
        }
        assert!(
            !CLASH_NAMES.iter().any(|c| c.eq_ignore_ascii_case(l.name)),
            "{} is Clash's name",
            l.name
        );
    }
    let mut names: Vec<&str> = CAMPAIGN.iter().map(|l| l.name).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 42, "names are unique");
    // The old camps' names stay on levels 1 to 4 (old stars land on them).
    assert_eq!(
        CAMPAIGN[..4].iter().map(|l| l.name).collect::<Vec<_>>(),
        ["Bandit Camp", "Raider Outpost", "Rebel Fort", "Warlord's Citadel"]
    );
    // Totals by Keep band (CLASH-CAMPAIGN.md section a).
    let band = |k: u8| CAMPAIGN.iter().filter(|l| l.keep == k).fold((0, 0), |(g, e), l| (g + l.gold, e + l.grain));
    let want = [
        (1000, 1000),
        (1500, 1500),
        (9500, 9500),
        (39000, 43000),
        (127000, 101000),
        (234000, 249000),
        (670000, 572000),
        (952000, 1220000),
    ];
    for k in 1..=8u8 {
        assert_eq!(band(k), want[usize::from(k) - 1], "Keep {k} band");
    }
    let all = CAMPAIGN.iter().fold((0, 0), |(g, e), l| (g + l.gold, e + l.grain));
    assert_eq!(all, (2_034_000, 2_197_000));
    // The Keep-8 band has its own levels (35-42), not Keep 7's loot again.
    assert_eq!(CAMPAIGN.iter().filter(|l| l.keep == 8).count(), 8);
    assert_eq!(CAMPAIGN[34].gold, 110_000);
}

/// A stable hash of a layout (FNV-1a over every field).
fn hash(plan: &[Plan]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in plan {
        for v in [p.kind as u64, u64::from(p.level), p.x as u64, p.z as u64, u64::from(p.gold), u64::from(p.elixir)] {
            for b in v.to_le_bytes() {
                h ^= u64::from(b);
                h = h.wrapping_mul(0x100_0000_01b3);
            }
        }
    }
    h
}

/// One hash per level: a layout change shows up here (then re-pin on purpose).
// Re-pinned 2026-12-02: camps copy Clash layouts (owner 2026-12-02; camps.rs sketches).
// Re-pinned 2026-12-02 (pack piece 3): every D is a 3x3 Skyguard, placed with the defences; Blackstone Spire's right AD box a row taller.
// Re-pinned 2026-12-02 (pack piece 4): every W is a Mage Tower (was a Trebuchet); only levels 27, 29, 34-36, 38, 40-42 moved.
// Re-pinned 2026-12-02 (camp walls): wall levels up to each Keep's cap, piece
// counts cut to the Keep's count (farthest from the Keep first), Skyguards
// past the Keep's count stand as huts. Every level but 1 moved.
// Re-pinned 2026-12-02 (camps-full): each camp holds its Clash map's exact
// buildings, walls and traps at their levels (camps::CAMPS), laid out our
// own way by style (no sketches). Every level moved.
const LAYOUTS: [u64; 42] = [
    0xc8a1e3885e637162, 0xc8bdb3b8f7e8ce4, 0x99a2161e6673f3f6, 0x948ac8d6c82cf33, 0x42cffa1d730d83a2, 0x100a2aedc7fbcb29,
    0x3425793aa4f88ae6, 0xe242fa4e4a08ba12, 0x7a9b9cdecfef45b0, 0x6ef5486170aa4404, 0xd2ad5647a653665e, 0x87b0266755f5f0b3,
    0x53309f38e94c9435, 0x9480cdbe450f3f65, 0xcbc6bfffeda9456e, 0x928a927f5422e00f, 0xf450cea2c377f61d, 0x88ad4d0e02143e7d,
    0x90b8325791edbdb7, 0xec83d5cf3b518ffe, 0x2df2e1701f334def, 0xa3db94b5a754e4c, 0x517fade1bf9b353b, 0x104d8e26ef338d27,
    0x232561d787f41b86, 0xf26a13ef0d97a6d8, 0x515445ee7e18c77c, 0xfd1d965588847f21, 0x775b5195623bb165, 0xac3e831631b28ac6,
    0x7fa4e280fe8f9e52, 0x1ff3939910f79484, 0x1bbb8b3f580e100e, 0xaa648d19bdbe29bb, 0x78016457cc64f1ca, 0xe24eddbd1016a6db,
    0x92bf415bb8f1c54, 0x117e36a6088baaac, 0x9ec8597a1352b70c, 0xb81f5e3d3d8977fc, 0xed44cc15d3e7516e, 0x2f096c64b661ca9b,
];

#[test]
fn every_layout_is_deterministic_and_pinned() {
    let got: Vec<u64> = (0..42).map(|n| hash(&level_plan(n))).collect();
    for n in 0..42 {
        assert_eq!(hash(&level_plan(n)), got[n], "level {} differs between calls", n + 1);
    }
    assert_eq!(got, LAYOUTS.to_vec(), "a layout moved: re-pin only on purpose: {got:#x?}");
}

#[test]
fn every_layout_is_valid() {
    for n in 0..42 {
        let l = CAMPAIGN[n];
        let plan = level_plan(n);
        let name = format!("level {} {}", n + 1, l.name);
        // On the map, nothing overlapping (walls and traps too).
        let mut used = vec![false; (GRID * GRID) as usize];
        for p in &plan {
            let s = p.kind.size();
            assert!(p.x >= 0 && p.z >= 0 && p.x + s <= GRID && p.z + s <= GRID, "{name}: {p:?} off the map");
            for z in p.z..p.z + s {
                for x in p.x..p.x + s {
                    let i = (z * GRID + x) as usize;
                    assert!(!used[i], "{name}: {:?} overlaps at {x},{z}", p.kind);
                    used[i] = true;
                }
            }
        }
        assert_eq!(plan.iter().filter(|p| p.kind == Kind::TownHall).count(), 1, "{name}");
        assert_eq!(plan[0].kind, Kind::TownHall);
        assert_eq!(plan[0].level, village_logic::camps::CAMPS[n].hall, "{name}: the Keep at its map's level");
        // The loot is the level's, only in the Keep and the stores, which
        // come first (the holders: at most 7).
        let h = holders(n);
        assert!(h <= 7, "{name}");
        for (i, p) in plan.iter().enumerate() {
            let holder = matches!(p.kind, Kind::TownHall | Kind::GoldStorage | Kind::ElixirStorage);
            assert_eq!(holder, i < h, "{name}: holders first ({i} {:?})", p.kind);
            if !holder {
                assert_eq!((p.gold, p.elixir), (0, 0), "{name}: {:?} holds nothing", p.kind);
            }
        }
        let total = plan.iter().fold((0, 0), |(g, e), p| (g + p.gold, e + p.elixir));
        assert_eq!(total, (l.gold, l.grain), "{name}");
        // Buildings, then walls, then traps.
        let order: Vec<u8> = plan.iter().map(|p| if p.kind.scores() { 0 } else if p.kind == Kind::Wall { 1 } else { 2 }).collect();
        assert!(order.windows(2).all(|w| w[0] <= w[1]), "{name}: buildings, walls, traps");
        assert!(plan.iter().any(|p| p.kind.is_defense()), "{name} has defences");
    }
    // The 2,000 side of levels 30 and 38 sits only in the Keep.
    let p30 = level_plan(29);
    assert_eq!(p30[0].elixir, 2000);
    assert!(p30[1..].iter().all(|p| p.elixir == 0));
}

/// Every camp holds exactly its Clash map's buildings, walls and traps at
/// their levels: the table in `camps::CAMPS` (generated from
/// village/campaign-npc-data.md, the wiki winning for maps 1-14 and 35;
/// owner 2026-12-02). No Keep caps: Clash's maps don't follow them.
#[test]
fn every_camp_holds_its_table() {
    use std::collections::BTreeMap;
    for n in 0..42 {
        let table = &village_logic::camps::CAMPS[n];
        let mut want: BTreeMap<(u8, u8), usize> = BTreeMap::new();
        *want.entry((Kind::TownHall as u8, table.hall)).or_default() += 1;
        for &(k, level, count) in table.has {
            *want.entry((k as u8, level)).or_default() += usize::from(count);
        }
        let mut got: BTreeMap<(u8, u8), usize> = BTreeMap::new();
        for p in level_plan(n) {
            *got.entry((p.kind as u8, p.level)).or_default() += 1;
        }
        assert_eq!(got, want, "level {} {}: (kind, level) -> count", n + 1, CAMPAIGN[n].name);
    }
    // Spot checks against the wiki's text (Single_Player_Campaign rev 625835).
    let count = |n: usize, k: Kind, l: u8| level_plan(n).iter().filter(|p| p.kind == k && p.level == l).count();
    assert_eq!(count(0, Kind::Cannon, 1), 1, "Payback: one Cannon");
    assert_eq!(count(9, Kind::Bomb, 1), 26, "Rat Valley: 26 Bombs");
    assert_eq!((count(13, Kind::Cannon, 5), count(13, Kind::Cannon, 8), count(13, Kind::AirDefense, 1)), (2, 1, 1), "Megablaster");
    assert_eq!(
        (count(34, Kind::Cannon, 8), count(34, Kind::ArcherTower, 6), count(34, Kind::Mortar, 5), count(34, Kind::AirDefense, 3), count(34, Kind::MageTower, 2)),
        (3, 2, 1, 1, 3),
        "Faulty Towers"
    );
    // Every style is used, and each Keep band past the first two mixes them.
    for k in 3..=8u8 {
        let mut styles: Vec<&str> = CAMPAIGN.iter().filter(|l| l.keep == k).map(|l| l.style.name()).collect();
        styles.sort();
        styles.dedup();
        assert!(styles.len() >= 3, "Keep {k}: {styles:?}");
    }
}

#[test]
fn core_defences_sit_inside_the_walls_and_traps_lie_outside_the_keeps() {
    // The Keep's own area (tiles it reaches without crossing a wall) is
    // shut on a camp whose walls close a square; its splash defences stand
    // nearer the Keep than its huts.
    for n in 0..42 {
        let plan = level_plan(n);
        let keep = plan[0];
        let mid = |p: &Plan| (2 * p.x + p.kind.size(), 2 * p.z + p.kind.size());
        let d = |p: &Plan| {
            let (a, b) = (mid(p), mid(&keep));
            (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)
        };
        let near = |k: Kind| plan.iter().filter(|p| p.kind == k).map(d).max();
        let huts = plan.iter().filter(|p| p.kind == Kind::BuilderHut).map(d).min();
        for k in [Kind::Mortar, Kind::MageTower] {
            if let (Some(a), Some(b)) = (near(k), huts) {
                assert!(a <= b, "level {} {}: a {k:?} farther out than a hut", n + 1, CAMPAIGN[n].name);
            }
        }
        for p in plan.iter().filter(|p| p.kind.is_trap()) {
            let inside_keep = p.x >= keep.x && p.x < keep.x + 4 && p.z >= keep.z && p.z < keep.z + 4;
            assert!(!inside_keep, "level {}: trap under the Keep", n + 1);
        }
    }
}

/// Steps a battle to its end (a cap so a stuck one can't hang the test).
fn run(b: &mut Battle) -> End {
    for _ in 0..20 * BATTLE_TICKS {
        if let Some(end) = b.step() {
            return end;
        }
    }
    b.surrender();
    End::Surrender
}

/// The whole army dropped in three groups on the map's left edge (left
/// free on every level), Brutes first.
fn drop_all(b: &mut Battle, army: [u32; 3]) {
    drop_on(b, army, 0);
}

/// The whole army in three groups along one edge: 0 left, 1 top, 2 right,
/// 3 bottom (the map's edge tiles stay free on every level).
fn drop_on(b: &mut Battle, army: [u32; 3], side: u8) {
    let spots = [14, 22, 30];
    for (g, &along) in spots.iter().enumerate() {
        for t in [Troop::Brute, Troop::Fighter, Troop::Archer] {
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

/// A wiki-style full army at Keep `keep`: every Muster Ground the Keep
/// allows at its top level, troops at the level research reaches there,
/// and the classic mix of the day: a quarter in Lancers (Giants), a few
/// Sappers (Wall Breakers) from Keep 3, a fifth in Wizards from Keep 5,
/// the rest Spearmen and Bowmen; Thunderbolts filling the Chapel.
fn real_army(keep: u8) -> (Vec<u32>, Vec<u32>) {
    let housing = Kind::ArmyCamp.max_count(keep) as u32 * Kind::ArmyCamp.housing(Kind::ArmyCamp.max_level_at(keep));
    let barracks = Kind::Barracks.max_level_at(keep);
    let has = |t: Troop| barracks >= t.barracks_level();
    let mut army = vec![0u32; TROOPS.len()];
    let mut left = housing;
    let mut take = |t: Troop, n: u32| {
        let n = n.min(left / t.housing());
        army[t.index()] += n;
        left -= n * t.housing();
        left
    };
    if has(Troop::Brute) {
        take(Troop::Brute, (housing / 4 / 5).max(2));
    }
    if has(Troop::Sapper) {
        take(Troop::Sapper, if keep >= 5 { 6 } else { 4 });
    }
    let rest = take(Troop::Wizard, if has(Troop::Wizard) { housing / 5 / 4 } else { 0 });
    let rest = take(Troop::Archer, rest / 2);
    take(Troop::Fighter, rest);
    let chapel = Kind::Chapel.max_level_at(keep);
    let spells = vec![Kind::Chapel.spell_space(chapel) / Spell::Lightning.housing()];
    (army, spells)
}

/// One raid with `real_army` from `side` (0 left, 1 top, 2 right, 3
/// bottom): Thunderbolts on the first Mage Tower, Trebuchet or Skyguard,
/// the Lancers first, Sappers after them, then everyone else.
fn real_raid(n: usize, side: u8) -> (u8, u32) {
    let keep = CAMPAIGN[n].keep;
    let hall = Kind::Lab.max_level_at(keep);
    let levels: Vec<u8> = TROOPS.iter().map(|t| t.top_with_hall(hall)).collect();
    let (army, spells) = real_army(keep);
    let spell_levels: Vec<u8> = SPELLS.iter().map(|s| s.top_with_hall(hall)).collect();
    let mut b = Battle::level(n, (0, 0), levels, army.clone()).with_spells(spells.clone(), spell_levels);
    let spot = |along: i32| match side {
        0 => (0, along),
        1 => (along, 0),
        2 => (GRID - 1, along),
        _ => (along, GRID - 1),
    };
    let wave = |b: &mut Battle, t: Troop, count: u32| {
        for k in 0..count {
            let (x, z) = spot([14, 22, 30][(k % 3) as usize] + (k / 3 % 3) as i32 - 1);
            b.deploy(t, x, z).unwrap_or_else(|e| panic!("drop at {x},{z}: {e}"));
        }
    };
    let plan = level_plan(n);
    if let Some(t) = [Kind::MageTower, Kind::Mortar, Kind::AirDefense].iter().find_map(|&k| plan.iter().find(|p| p.kind == k)) {
        let s = t.kind.size();
        for _ in 0..spells[0] {
            b.cast(Spell::Lightning, t.x + s / 2, t.z + s / 2).unwrap();
        }
    }
    wave(&mut b, Troop::Brute, army[Troop::Brute.index()]);
    for _ in 0..3 * TPS {
        b.step();
    }
    wave(&mut b, Troop::Sapper, army[Troop::Sapper.index()]);
    for _ in 0..TPS {
        b.step();
    }
    for t in [Troop::Wizard, Troop::Archer, Troop::Fighter] {
        wave(&mut b, t, army[t.index()]);
    }
    run(&mut b);
    (b.stars(), b.percent())
}

/// Each camp raided with a realistic army for its Keep, from the best of
/// the four sides; the outcomes are printed, not tuned (owner 2026-12-02:
/// copy Clash's maps, report how they play). Camps whose Clash map is
/// stronger than its recommended Keep's army may hold.
#[test]
fn realistic_armies_against_every_camp() {
    let mut report = Vec::new();
    println!("camp | name | Keep | style | army (per TROOPS) spells | best side | worst side");
    for n in 0..42 {
        let sides: Vec<(u8, u32)> = (0..4u8).map(|side| real_raid(n, side)).collect();
        let (best, worst) = (*sides.iter().max().unwrap(), *sides.iter().min().unwrap());
        let l = CAMPAIGN[n];
        let (army, spells) = real_army(l.keep);
        println!("{} | {} | {} | {} | {army:?} {spells:?} | {}* {}% | {}* {}%", n + 1, l.name, l.keep, l.style.name(), best.0, best.1, worst.0, worst.1);
        report.push((n + 1, best));
    }
    let three = report.iter().filter(|r| r.1 .0 == 3).count();
    println!("3 stars: {three} of 42");
    // Clash's first maps stay beatable with the opening armies.
    assert!(report[..3].iter().all(|r| r.1 .0 >= 1), "{report:?}");
}

#[test]
fn level_one_falls_to_the_opening_army() {
    // A new village's first army: one Muster Ground's 20 housing of Spearmen.
    let mut b = Battle::level(0, (0, 0), vec![1; 3], vec![20, 0, 0]);
    drop_all(&mut b, [20, 0, 0]);
    run(&mut b);
    assert!(b.stars() >= 1, "{} stars, {}%", b.stars(), b.percent());
}

#[test]
fn campaign_battles_have_no_scout_and_no_clock() {
    let mut b = Battle::level(4, (0, 0), vec![1; 3], vec![2, 0, 0]);
    assert!(!b.scouting(), "no scouting at tick 0");
    b.deploy(Troop::Fighter, 0, 0).unwrap();
    // A Spearman parked far away (nothing near): it lives past 3 minutes.
    let mut ended = None;
    for _ in 0..BATTLE_TICKS + 1 {
        ended = ended.or(b.step());
    }
    assert!(ended.is_none() || !b.units.iter().any(|u| u.alive()), "the clock never ends a campaign battle");
    // Every troop down and none left to drop: over.
    let mut b = Battle::level(0, (0, 0), vec![1; 3], vec![1, 0, 0]);
    b.deploy(Troop::Fighter, 22, 2).unwrap();
    b.units[0].hp = 0;
    assert_eq!(b.step(), Some(End::Wiped));
}

#[test]
fn loot_is_taken_as_holders_are_damaged_and_pays_once() {
    let mut t = Town::bare();
    t.gold = 0;
    t.elixir = 0;
    // A full sweep of level 1 takes all of it.
    let mut b = Battle::level(0, (0, 0), vec![1; 3], vec![20, 0, 0]);
    drop_all(&mut b, [20, 0, 0]);
    run(&mut b);
    assert_eq!(b.stars(), 3);
    assert_eq!((b.gold, b.elixir), (500, 500), "every holder paid its share");
    let kept = t.record_raid(0, b.stars(), b.gold, b.elixir);
    assert_eq!(kept, (500, 500));
    assert_eq!(t.loot_left(0), (0, 0));
    // A replay pays nothing, and still counts stars.
    let left = (t.taken_gold[0], t.taken_grain[0]);
    let mut b = Battle::level(0, left, vec![1; 3], vec![20, 0, 0]);
    assert_eq!(b.loot_left(), (0, 0));
    drop_all(&mut b, [20, 0, 0]);
    run(&mut b);
    assert_eq!((b.gold, b.elixir, b.stars()), (0, 0, 3));
    assert_eq!(t.record_raid(0, 3, b.gold, b.elixir), (0, 0));
    assert_eq!(t.stars[0], 3);
}

#[test]
fn a_damaged_holder_pays_in_proportion_and_the_rest_stays_for_later() {
    // A lone Keep holding 1,000 gold and 600 grain: Spearmen hurt it about
    // half way, then the raid ends.
    let keep = Plan { kind: Kind::TownHall, level: 1, x: 20, z: 20, gold: 1000, elixir: 600 };
    let mut b = Battle::on(&[keep], vec![3, 0, 0], 0);
    for _ in 0..3 {
        b.deploy(Troop::Fighter, 18, 21).unwrap();
    }
    while b.targets[0].hp * 2 > b.targets[0].max_hp {
        b.step();
    }
    b.surrender();
    let t = &b.targets[0];
    let lost = (t.max_hp - t.hp) as u64;
    assert!(t.alive(), "half, not all");
    assert_eq!(b.gold, (1000 * lost / t.max_hp as u64) as u32, "paid in proportion to the hit points lost");
    assert_eq!(b.elixir, (600 * lost / t.max_hp as u64) as u32);
    assert!(b.gold >= 500 && b.gold < 1000);
    assert_eq!(b.loot_left(), (1000 - b.gold, 600 - b.elixir));
    // On a level: what was taken is gone; the next try starts repaired,
    // holding exactly what is left.
    let n = 6;
    let mut town = Town::bare();
    town.record_raid(n, 0, b.gold, b.elixir);
    let (gl, el) = town.loot_left(n);
    assert_eq!((gl, el), (CAMPAIGN[n].gold - b.gold, CAMPAIGN[n].grain - b.elixir));
    let again = Battle::level(n, (town.taken_gold[n], town.taken_grain[n]), vec![1; 3], vec![1, 0, 0]);
    assert_eq!(again.loot_left(), (gl, el));
    assert!(again.targets.iter().all(|t| t.hp == t.max_hp), "repaired");
}

#[test]
fn ten_raids_never_take_more_than_the_level_holds() {
    let n = 8;
    let mut t = Town::bare();
    t.gold = 0;
    t.elixir = 0;
    let (mut got_g, mut got_e) = (0, 0);
    for raid in 0..10u32 {
        let mut b = Battle::level(n, (t.taken_gold[n], t.taken_grain[n]), vec![2; 3], vec![10 + raid, 6, 1]);
        drop_all(&mut b, [10 + raid, 6, 1]);
        run(&mut b);
        // Credit everything (room aside): count what the level gave up.
        let before = (t.taken_gold[n], t.taken_grain[n]);
        t.record_raid(n, b.stars(), b.gold, b.elixir);
        got_g += t.taken_gold[n] - before.0;
        got_e += t.taken_grain[n] - before.1;
        assert!(t.taken_gold[n] <= CAMPAIGN[n].gold && t.taken_grain[n] <= CAMPAIGN[n].grain);
    }
    assert!(got_g <= CAMPAIGN[n].gold && got_e <= CAMPAIGN[n].grain);
    // A raid claiming more than is left is cut to what is left.
    let mut t = Town::bare();
    t.record_raid(0, 1, 9999, 9999);
    assert_eq!((t.taken_gold[0], t.taken_grain[0]), (500, 500));
}

#[test]
fn winning_unlocks_the_next_level_and_best_stars_stay() {
    let mut t = Town::bare();
    assert!(t.unlocked(0));
    assert!((1..42).all(|n| !t.unlocked(n)), "only level 1 opens a new village");
    assert_eq!(t.next_level(), 0);
    t.record_raid(0, 0, 0, 0);
    assert!(!t.unlocked(1), "a loss opens nothing");
    t.record_raid(0, 2, 0, 0);
    assert!(t.unlocked(1) && !t.unlocked(2));
    assert_eq!(t.next_level(), 1);
    t.record_raid(0, 1, 0, 0);
    assert_eq!(t.stars[0], 2, "best stars stay");
    t.record_raid(0, 3, 0, 0);
    assert_eq!(t.stars[0], 3);
    // A level won out of order (an old save) stays open, and opens the next.
    t.stars[10] = 1;
    assert!(t.unlocked(10) && t.unlocked(11) && !t.unlocked(12));
    // The Keep never blocks: a Keep-1 village may raid a Keep-8 level once open.
    t.stars[39] = 1;
    assert!(t.unlocked(40) && t.town_hall_level() == 1);
}

#[test]
fn the_taken_loot_round_trips_and_decode_clamps_it() {
    let mut t = Town::bare();
    t.record_raid(3, 2, 1200, 700);
    let back = Town::decode(&t.encode()).unwrap();
    assert_eq!(back, t);
    assert_eq!(back.loot_left(3), (1300, 1800));
    // More taken than a level holds (a hand-edited save) is clamped, not refused.
    let text = t.encode().replacen("1200.700", "999999.999999", 1);
    let c = Town::decode(&text).expect("clamped, not refused");
    assert_eq!((c.taken_gold[3], c.taken_grain[3]), (2500, 2500));
    // A short list (fewer levels) pads to 42.
    let short = t.encode().replacen(&format!("#{}#", t.stars.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",")), "#3,1#", 1);
    let s = Town::decode(&short).expect("padded");
    assert_eq!((s.stars.len(), s.stars[0], s.stars[1]), (42, 3, 1));
}

/// Draws every layout as text (`cargo test --test campaign -- --ignored --nocapture draw`).
#[test]
#[ignore]
fn draw_every_layout() {
    for n in 0..42 {
        let mut g = vec![b'.'; (GRID * GRID) as usize];
        for p in level_plan(n) {
            let ch = match p.kind {
                Kind::TownHall => b'K',
                Kind::GoldStorage => b'G',
                Kind::ElixirStorage => b'E',
                Kind::Cannon => b'B',
                Kind::ArcherTower => b'A',
                Kind::Mortar => b'M',
                Kind::BuilderHut => b'H',
                Kind::Wall => b'#',
                Kind::Bomb => b'x',
                Kind::SpringTrap => b's',
                Kind::GiantBomb => b'g',
                Kind::AirDefense => b'D',
                Kind::MageTower => b'W',
                _ => b'?',
            };
            for z in p.z..p.z + p.kind.size() {
                for x in p.x..p.x + p.kind.size() {
                    g[(z * GRID + x) as usize] = ch;
                }
            }
        }
        let walls = level_plan(n).iter().filter(|p| p.kind == Kind::Wall).count();
        println!("== {} {} ({}, walls {walls})", n + 1, CAMPAIGN[n].name, CAMPAIGN[n].style.name());
        for z in 0..GRID {
            println!("{}", String::from_utf8_lossy(&g[(z * GRID) as usize..((z + 1) * GRID) as usize]));
        }
    }
}

/// Prints each camp's walls and defences against its Keep's caps
/// (`cargo test --test campaign -- --ignored --nocapture wall_table`).
#[test]
#[ignore]
fn wall_table() {
    for n in 0..42 {
        let l = CAMPAIGN[n];
        let plan = level_plan(n);
        let mut levels: Vec<(u8, usize)> = Vec::new();
        for p in plan.iter().filter(|p| p.kind == Kind::Wall) {
            match levels.iter_mut().find(|x| x.0 == p.level) {
                Some(x) => x.1 += 1,
                None => levels.push((p.level, 1)),
            }
        }
        levels.sort();
        let walls = plan.iter().filter(|p| p.kind == Kind::Wall).count();
        let mut defs = String::new();
        for k in [Kind::Cannon, Kind::ArcherTower, Kind::Mortar, Kind::AirDefense, Kind::MageTower, Kind::Bomb, Kind::SpringTrap, Kind::GiantBomb] {
            let c: Vec<u8> = plan.iter().filter(|p| p.kind == k).map(|p| p.level).collect();
            if !c.is_empty() {
                defs += &format!(" {:?}{}/{}@{}<={}", k, c.len(), k.max_count(l.keep), c.iter().max().unwrap(), k.max_level_at(l.keep));
            }
        }
        println!(
            "| {} | {} | {} | huts {} | {walls}/{} | {:?} cap L{} |{defs}",
            n + 1,
            l.name,
            l.keep,
            plan.iter().filter(|p| p.kind == Kind::BuilderHut).count(),
            Kind::Wall.max_count(l.keep),
            levels,
            Kind::Wall.max_level_at(l.keep)
        );
    }
}

#[test]
fn dev_drop_finds_a_legal_tile_on_every_camp() {
    // Dev drop (page tests) lands every troop kind on all 42 camps: on
    // the map's middle when that's free, else the free tile nearest it.
    use village_logic::fight::{dev_drop_tile, DEV_DROP};
    for n in 0..CAMPAIGN.len() {
        for t in TROOPS {
            let mut reserve = vec![0; TROOPS.len()];
            reserve[t.index()] = 1;
            let mut b = Battle::level(n, (0, 0), vec![1; TROOPS.len()], reserve);
            let (x, z) = dev_drop_tile(&b, t).unwrap_or_else(|| panic!("camp {}: no tile for {t:?}", n + 1));
            if b.can_deploy(t, DEV_DROP.0, DEV_DROP.1).is_ok() {
                assert_eq!((x, z), DEV_DROP, "camp {}: the first choice when free", n + 1);
            }
            b.deploy(t, x, z).unwrap_or_else(|why| panic!("camp {}: {t:?} at ({x}, {z}): {why}", n + 1));
            assert_eq!(b.units.len(), 1, "camp {}: one {t:?} dropped", n + 1);
        }
    }
    // With none left there is nowhere to drop (the tap then says why).
    let b = Battle::level(0, (0, 0), vec![1; TROOPS.len()], vec![0; TROOPS.len()]);
    assert_eq!(dev_drop_tile(&b, TROOPS[0]), None);
}
