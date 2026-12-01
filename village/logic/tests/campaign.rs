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
const LAYOUTS: [u64; 42] = [
    0xc0d82e54557ea82, 0xf4ea248bec9b641, 0x1f1177a11a32fb48, 0xfc38fe7f3f69df16, 0x9d0299b7b36f8ecd, 0xbf7bf47a1484b77b,
    0x5ef0e0aa75d16f15, 0x6e61117348f43a86, 0x7dcaccb1c093d407, 0x817c3b198dcbf611, 0x582923d7550c37dc, 0x657faf7dadf47c5,
    0xc4244426a9d64a04, 0x4efee8cb43c96717, 0x413941772d59bee, 0x48fc00a12c35dae9, 0x821a53dda0ea3f38, 0xa42456a2d21268f4,
    0x7d0288a3520462a7, 0x3ec7f6c0e33db9b5, 0xa0c1469f1e4c029e, 0x2c9399cd0f05c361, 0xc87bc4785f511e56, 0x33db76beeb198bfc,
    0xa917997664f000b7, 0x49d777629ec3415a, 0xd4a87a481dba3cd9, 0xb95189fe2cae7ad5, 0xd14de38793297f25, 0x2507c02b842b129e,
    0xa9218d375b6f1487, 0xca2bd73f29f8cd9, 0x8aeac8569d0a9e6d, 0xca7ba0d94033fd3e, 0xc8292e3455545ee9, 0xe7c3bbf3e8f982dd,
    0x43024e659f446538, 0x3b0209dd294edc7a, 0x2b8b8e5067d3fa78, 0x9f772a6eb7cfa883, 0xf467b8203c720825, 0xef1334caf7f6464f,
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
        assert_eq!(plan[0].level, l.keep, "{name}: the Keep at the level's Keep");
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
        // Levels 1 to 14: exactly their own defences.
        if let Some(def) = l.def {
            let mut want: Vec<(Kind, u8)> = def.to_vec();
            let mut got: Vec<(Kind, u8)> = plan.iter().filter(|p| p.kind.is_defense()).map(|p| (p.kind, p.level)).collect();
            want.sort_by_key(|&(k, lv)| (k as u8, lv));
            got.sort_by_key(|&(k, lv)| (k as u8, lv));
            assert_eq!(got, want, "{name}");
        }
        if let Some((kegs, snares)) = l.traps {
            assert_eq!(plan.iter().filter(|p| p.kind == Kind::Bomb).count(), usize::from(kegs), "{name} kegs");
            assert_eq!(plan.iter().filter(|p| p.kind == Kind::SpringTrap).count(), usize::from(snares), "{name} snares");
        }
        assert_eq!(plan.iter().any(|p| p.kind == Kind::Wall), l.shape != Shape::Open, "{name} walls");
        assert!(plan.iter().any(|p| p.kind.is_defense()), "{name} has defences");
    }
    // The 2,000 side of levels 30 and 38 sits only in the Keep.
    let p30 = level_plan(29);
    assert_eq!(p30[0].elixir, 2000);
    assert!(p30[1..].iter().all(|p| p.elixir == 0));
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
    let spots = [14, 22, 30];
    for (g, &z) in spots.iter().enumerate() {
        for t in [Troop::Brute, Troop::Fighter, Troop::Archer] {
            let n = army[t.index()];
            let share = n / 3 + u32::from((g as u32) < n % 3);
            for k in 0..share {
                let z = z + (k as i32 % 3) - 1;
                b.deploy(t, 0, z).unwrap_or_else(|e| panic!("drop at 0,{z}: {e}"));
            }
        }
    }
}

/// A full army at Keep `keep`: every Muster Ground it allows at their top
/// level, a fifth in Brutes once its Barracks trains them, the rest split.
fn army_at(keep: u8) -> [u32; 3] {
    let housing = Kind::ArmyCamp.max_count(keep) as u32 * Kind::ArmyCamp.housing(Kind::ArmyCamp.max_level_at(keep));
    let barracks = Kind::Barracks.max_level_at(keep);
    let brutes = if barracks >= Troop::Brute.barracks_level() { housing / 5 / Troop::Brute.housing() } else { 0 };
    let rest = housing - brutes * Troop::Brute.housing();
    let archers = rest / 2;
    [rest - archers, archers, brutes]
}

/// Troop levels research reaches at Keep `keep` (its Hall at the top level).
fn research_at(keep: u8) -> Vec<u8> {
    let hall = Kind::Lab.max_level_at(keep);
    TROOPS.iter().map(|t| t.top_with_hall(hall)).collect()
}

#[test]
fn every_level_is_winnable_at_its_keep() {
    let mut report = Vec::new();
    for n in 0..42 {
        let keep = CAMPAIGN[n].keep;
        let army = army_at(keep);
        let mut b = Battle::level(n, (0, 0), research_at(keep), army.to_vec());
        drop_all(&mut b, army);
        run(&mut b);
        report.push((n + 1, b.stars(), b.percent()));
    }
    let fails: Vec<_> = report.iter().filter(|r| r.1 == 0).collect();
    assert!(fails.is_empty(), "levels with no star at their Keep: {fails:?}\nall: {report:?}");
    // Each band's first level is a clean sweep.
    for k in 1..=8u8 {
        let first = CAMPAIGN.iter().position(|l| l.keep == k).unwrap();
        assert_eq!(report[first].1, 3, "Keep {k}'s first level, {}: {report:?}", CAMPAIGN[first].name);
    }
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
