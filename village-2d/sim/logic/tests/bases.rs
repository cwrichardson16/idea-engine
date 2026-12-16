//! Better practice bases (owner 12-10): the 120 bots' layouts redone by
//! `basegen` (logic/src/basegen.rs). Each keeps everything but where its
//! pieces stand; each new layout is valid, has nothing droppable inside its
//! walls, keeps a drop edge and stays winnable by a fair army.
use village_logic::basegen::{self, Template, TEMPLATES};
use village_logic::battle::*;
use village_logic::bots::*;
use village_logic::economy::*;

fn json(all: &[Bot]) -> String {
    let rows: Vec<String> = all
        .iter()
        .map(|b| {
            let plan: Vec<String> = b.buildings.iter().map(|p| format!("[\"{}\",{},{},{},{},{}]", p.kind.key(), p.level, p.x, p.z, p.gold, p.elixir)).collect();
            let walls: Vec<String> = b.walls.iter().map(|w| format!("[{},{},{}]", w.0, w.1, w.2)).collect();
            let traps: Vec<String> = b.traps.iter().map(|t| format!("[\"{}\",{},{},{},{}]", t.0.key(), t.1, t.2, t.3, t.4)).collect();
            format!(
                "{{\"id\":{},\"keep\":{},\"name\":\"{}\",\"template\":\"{}\",\"plan\":[{}],\"walls\":[{}],\"traps\":[{}]}}",
                b.id,
                b.keep,
                b.name,
                b.template.map_or("", |t| t.name()),
                plan.join(","),
                walls.join(","),
                traps.join(",")
            )
        })
        .collect();
    format!("[\n{}\n]\n", rows.join(",\n"))
}

/// Writes the seed and new layouts as JSON to $BASES_DUMP (for the pictures).
#[test]
#[ignore]
fn dump_layouts() {
    let dir = std::env::var("BASES_DUMP").expect("BASES_DUMP");
    std::fs::write(format!("{dir}/seed.json"), json(&seed_bots())).unwrap();
    std::fs::write(format!("{dir}/new.json"), json(&bots())).unwrap();
}

#[test]
fn every_bot_gets_a_new_layout_with_nothing_droppable_inside_its_walls() {
    let (seeds, all) = (seed_bots(), bots());
    let mut bad = Vec::new();
    for (s, b) in seeds.iter().zip(&all) {
        if b.missing != 0 {
            bad.push(format!("bot {} (Keep {}, {} walls): no layout", b.id, b.keep, s.walls.len()));
            continue;
        }
        let plan = b.plan();
        let holes = basegen::drop_holes(&plan);
        let comp = basegen::compartments(&plan);
        println!("bot {:3} Keep {} {:12} walls {:3} compartments {} holes {}", b.id, b.keep, b.template.map_or("-", |t| t.name()), b.walls.len(), comp, holes);
        if holes != 0 || !basegen::valid(&plan) {
            bad.push(format!("bot {}: {holes} holes", b.id));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Each bot keeps everything but where its pieces stand: the same
/// buildings in the same order (kind, level, loot), the same wall levels,
/// the same traps (kind, level, id), name, Keep, loot and upgrades.
#[test]
fn only_the_places_change() {
    for (s, b) in seed_bots().iter().zip(&bots()) {
        let who = format!("bot {}", b.id);
        assert_eq!((b.id, &b.name, b.keep, b.persona, b.style), (s.id, &s.name, s.keep, s.persona, s.style), "{who}");
        assert_eq!((b.trophies, b.gold, b.grain, b.refill_gold, b.refill_grain), (s.trophies, s.gold, s.grain, s.refill_gold, s.refill_grain), "{who}");
        assert_eq!(b.upgrades, s.upgrades, "{who}");
        assert_eq!(b.buildings.len(), s.buildings.len(), "{who}");
        for (p, q) in b.buildings.iter().zip(&s.buildings) {
            assert_eq!((p.kind, p.level, p.gold, p.elixir), (q.kind, q.level, q.gold, q.elixir), "{who}");
        }
        let lv = |w: &[(u8, i32, i32)]| {
            let mut v: Vec<u8> = w.iter().map(|w| w.0).collect();
            v.sort_unstable();
            v
        };
        assert_eq!(lv(&b.walls), lv(&s.walls), "{who}: wall levels");
        assert_eq!(b.traps.iter().map(|t| (t.0, t.1, t.4)).collect::<Vec<_>>(), s.traps.iter().map(|t| (t.0, t.1, t.4)).collect::<Vec<_>>(), "{who}: traps");
        // The strongest walls nearest the Keep.
        let k = b.buildings[0];
        let d = |w: &(u8, i32, i32)| (2 * w.1 + 1 - 2 * k.x - 4).pow(2) + (2 * w.2 + 1 - 2 * k.z - 4).pow(2);
        let mut by: Vec<&(u8, i32, i32)> = b.walls.iter().collect();
        by.sort_by_key(|w| (d(w), w.2, w.1));
        assert!(by.windows(2).all(|p| p[0].0 >= p[1].0 || d(p[0]) == d(p[1])), "{who}: walls strongest nearest the Keep");
    }
}

/// Clash-like: the Keep at the middle, the defences and stores inside the
/// walls, 2-5 compartments once a bot has most of its Keep's walls, Mints,
/// Farms and Lodges outside, the drop edge free all round, every Keep with
/// at least three styles.
#[test]
fn the_new_bases_look_like_clash_bases() {
    for b in bots() {
        let who = format!("bot {} Keep {} {:?} {} walls", b.id, b.keep, b.template, b.walls.len());
        let plan = b.plan();
        let k = b.buildings[0];
        assert_eq!(k.kind, Kind::TownHall);
        let (kx, kz) = (k.x + 2, k.z + 2);
        assert!((kx - GRID / 2).abs() <= 4 && (kz - GRID / 2).abs() <= 4, "{who}: Keep at {kx},{kz}");
        let mut wall = vec![false; (GRID * GRID) as usize];
        for w in &b.walls {
            wall[(w.2 * GRID + w.1) as usize] = true;
        }
        let comp = basegen::compartments(&plan);
        assert!(comp <= 5, "{who}: {comp} compartments");
        let full = WALL_COUNT[usize::from(b.keep) - 1];
        if b.keep >= 4 && b.walls.len() * 10 >= full * 8 {
            assert!(comp >= 2, "{who}: one big compartment");
        }
        // Inside: whether a building's middle tile is walled in.
        let inside = |p: &Plan| {
            let (x, z) = (p.x + p.kind.size() / 2, p.z + p.kind.size() / 2);
            let mut seen = vec![false; (GRID * GRID) as usize];
            let mut stack = vec![(x, z)];
            seen[(z * GRID + x) as usize] = true;
            while let Some((x, z)) = stack.pop() {
                if x == 0 || z == 0 || x == GRID - 1 || z == GRID - 1 {
                    return false;
                }
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let i = ((z + dz) * GRID + x + dx) as usize;
                    if !wall[i] && !seen[i] {
                        seen[i] = true;
                        stack.push((x + dx, z + dz));
                    }
                }
            }
            true
        };
        if b.keep >= 2 && b.walls.len() >= 20 {
            assert!(inside(&k), "{who}: the Keep outside the walls");
        }
        for p in &b.buildings {
            if matches!(p.kind, Kind::GoldMine | Kind::ElixirCollector | Kind::BuilderHut | Kind::ArmyCamp | Kind::Barracks) {
                assert!(!inside(p), "{who}: {:?} inside the walls", p.kind);
            }
        }
        if b.walls.len() * 10 >= full * 8 && b.keep >= 4 {
            let (n, ins) = b
                .buildings
                .iter()
                .filter(|p| p.kind.is_defense() || matches!(p.kind, Kind::GoldStorage | Kind::ElixirStorage))
                .fold((0, 0), |(n, i), p| (n + 1, i + usize::from(inside(p))));
            assert!(ins * 10 >= n * 6, "{who}: only {ins} of {n} defences and stores inside");
        }
        // The drop edge: nothing within two tiles of the map's edge.
        let closed = basegen::no_drop(&plan);
        for i in 0..GRID {
            for (x, z) in [(i, 0), (i, GRID - 1), (0, i), (GRID - 1, i), (i, 1), (1, i), (i, GRID - 2), (GRID - 2, i)] {
                assert!(!closed[(z * GRID + x) as usize], "{who}: edge tile {x},{z} closed");
            }
        }
    }
    let all = bots();
    for k in 1..=8u8 {
        let mut t: Vec<Template> = all.iter().filter(|b| b.keep == k).filter_map(|b| b.template).collect();
        t.sort();
        t.dedup();
        assert!(t.len() >= 3, "Keep {k}: styles {t:?}");
    }
}

/// Works on any village, not just the bots': every Keep's full set (Dragon
/// Roost too), half sets, a bare Keep, with any wall count up to the top.
#[test]
fn any_village_gets_a_layout() {
    use village_logic::economy::KINDS;
    for th in 1..=8u8 {
        for share in [100usize, 50, 0] {
            let mut kinds = vec![Kind::TownHall];
            let mut traps = Vec::new();
            for k in KINDS {
                if k == Kind::TownHall || k == Kind::Wall {
                    continue;
                }
                let n = (k.max_count(th) * share).div_ceil(100);
                for _ in 0..n {
                    if k.is_trap() {
                        traps.push(k)
                    } else {
                        kinds.push(k)
                    }
                }
            }
            let walls = WALL_COUNT[usize::from(th) - 1] * share / 100;
            for t in TEMPLATES {
                for seed in 0..3 {
                    let l = basegen::layout(&kinds, walls, &traps, t, seed).unwrap_or_else(|| panic!("Keep {th} {share}% {t:?} seed {seed}: no layout"));
                    assert_eq!(l, basegen::layout(&kinds, walls, &traps, t, seed).unwrap(), "deterministic");
                    assert_eq!((l.buildings.len(), l.walls.len(), l.traps.len()), (kinds.len(), walls, traps.len()));
                    let plan = basegen::plan_of(&kinds, &l.buildings, &l.walls, &traps, &l.traps);
                    assert!(basegen::valid(&plan), "Keep {th} {share}% {t:?}: overlaps");
                    assert_eq!(basegen::drop_holes(&plan), 0, "Keep {th} {share}% {t:?}: droppable inside");
                }
            }
        }
    }
    // A plan in, the same pieces out.
    let b = &seed_bots()[100];
    let l = basegen::layout_plan(&b.plan(), Template::Ring, 7).unwrap();
    let moved = basegen::apply(&b.plan(), &l);
    assert_eq!(moved.len(), b.plan().len());
    assert!(basegen::valid(&moved) && basegen::drop_holes(&moved) == 0);
    assert_eq!(Template::Compartments.name(), "Compartments");
}

// ----- A fair army against the old and new layouts -----

/// A fair army for Keep `keep`: its full camps, its Barracks' troops (a
/// fifth Lancers, some Sappers and Wizards once trained), its Hall's levels.
fn fair_army(keep: u8) -> (Vec<u32>, Vec<u8>) {
    let housing: u32 = Kind::ArmyCamp.max_count(keep) as u32 * Kind::ArmyCamp.housing(Kind::ArmyCamp.max_level_at(keep));
    let barracks = Kind::Barracks.max_level_at(keep);
    let has = |t: Troop| barracks >= t.barracks_level();
    let mut army = vec![0u32; TROOPS.len()];
    let mut left = housing;
    for (t, share) in [(Troop::Brute, 20), (Troop::Sapper, 8), (Troop::Wizard, 15)] {
        if has(t) {
            let n = housing * share / 100 / t.housing();
            army[t.index()] = n;
            left -= n * t.housing();
        }
    }
    army[Troop::Archer.index()] = left / 2;
    army[Troop::Fighter.index()] = left - left / 2;
    let hall = Kind::Lab.max_level_at(keep);
    let levels = TROOPS.iter().map(|t| if Kind::Lab.max_count(keep) > 0 { t.top_with_hall(hall) } else { 1 }).collect();
    (army, levels)
}

/// One raid: the army in three groups on side `seed % 4`, tanks first.
fn raid(plan: &[Plan], keep: u8, seed: u64) -> (u8, u32) {
    let (army, levels) = fair_army(keep);
    let mut b = Battle::on(plan, army.clone(), 0);
    b.troop_levels = levels;
    let side = seed % 4;
    let last = GRID - 1;
    let mut r = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let mut next = |n: i32| {
        r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((r >> 33) % n as u64) as i32
    };
    for (g, off) in [-8, 0, 8].into_iter().enumerate() {
        let along = (GRID / 2 + off + next(5) - 2).clamp(0, last);
        let (x, z) = match side {
            0 => (0, along),
            1 => (last, along),
            2 => (along, 0),
            _ => (along, last),
        };
        for t in [Troop::Brute, Troop::Sapper, Troop::Fighter, Troop::Wizard, Troop::Archer] {
            let n = army[t.index()];
            let share = n / 3 + u32::from((g as u32) < n % 3);
            for _ in 0..share {
                'near: for rr in 0..GRID {
                    for dz in -rr..=rr {
                        for dx in -rr..=rr {
                            if dx.abs().max(dz.abs()) == rr && b.deploy(t, x + dx, z + dz).is_ok() {
                                break 'near;
                            }
                        }
                    }
                }
            }
        }
    }
    for _ in 0..=SCOUT_TICKS + BATTLE_TICKS {
        if b.step().is_some() {
            break;
        }
    }
    (b.stars(), b.percent())
}

/// Stars by Keep: (raids, raids by stars 0-3, summed %).
fn stars(all: &[Bot]) -> Vec<(u32, [u32; 4], u32)> {
    let mut out = vec![(0u32, [0u32; 4], 0u32); 8];
    for b in all {
        let plan = b.plan();
        for seed in 0..8 {
            let (s, p) = raid(&plan, b.keep, u64::from(b.id) * 16 + seed);
            let e = &mut out[usize::from(b.keep) - 1];
            e.0 += 1;
            e.1[usize::from(s)] += 1;
            e.2 += p;
        }
    }
    out
}

/// The new layouts are about as hard as the old or a little harder, never
/// impossible: a fair army still wins most raids at every Keep and
/// 3-stars some wherever it did before.
#[test]
fn a_fair_army_still_wins_and_sometimes_three_stars() {
    let (old, new) = (stars(&seed_bots()), stars(&bots()));
    // By style at Keep 6-8 (where the old bases were hardest).
    for t in TEMPLATES {
        let some: Vec<Bot> = bots().into_iter().filter(|b| b.keep >= 6 && b.template == Some(t)).collect();
        let e = stars(&some).iter().fold((0u32, 0u32, 0u32), |a, e| (a.0 + e.0, a.1 + e.1[3], a.2 + e.1[0]));
        println!("Keep 6-8 {:12}: {} raids, 3-star {:.0}%, 0-star {:.0}%", t.name(), e.0, 100.0 * f64::from(e.1) / f64::from(e.0.max(1)), 100.0 * f64::from(e.2) / f64::from(e.0.max(1)));
    }
    let mut bad = Vec::new();
    for k in 0..8 {
        let line = |e: &(u32, [u32; 4], u32)| {
            let avg = f64::from(e.1[1] + 2 * e.1[2] + 3 * e.1[3]) / f64::from(e.0);
            format!(
                "avg {avg:.2} stars, 3-star {:3.0}%, 0-star {:3.0}%, avg {:3.0}%",
                100.0 * f64::from(e.1[3]) / f64::from(e.0),
                100.0 * f64::from(e.1[0]) / f64::from(e.0),
                f64::from(e.2) / f64::from(e.0)
            )
        };
        println!("Keep {}: old {} | new {}  ({} raids each)", k + 1, line(&old[k]), line(&new[k]), new[k].0);
        let (o, n) = (&old[k], &new[k]);
        if n.1[3] == 0 && o.1[3] > 0 {
            bad.push(format!("Keep {}: never 3-starred now", k + 1));
        }
        if n.1[0] * 2 > n.0 {
            bad.push(format!("Keep {}: lost most raids", k + 1));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

// ----- The server's copy (supabase/migrations/025_bot_layouts.sql) -----

const BEGIN: &str = "-- BEGIN GENERATED by logic/tests/bases.rs (do not edit by hand)\n";
const END: &str = "-- END GENERATED\n";

fn generated() -> String {
    let rows: Vec<String> = bots()
        .iter()
        .map(|b| {
            let plan: Vec<String> = b.buildings.iter().map(|p| format!("[\"{}\",{},{},{},{},{}]", p.kind.key(), p.level, p.x, p.z, p.gold, p.elixir)).collect();
            let walls: Vec<String> = b.walls.iter().map(|w| format!("[{},{},{}]", w.0, w.1, w.2)).collect();
            let traps: Vec<String> = b.traps.iter().map(|t| format!("[\"{}\",{},{},{},{}]", t.0.key(), t.1, t.2, t.3, t.4)).collect();
            format!("({},\n   '[{}]',\n   '[{}]',\n   '[{}]')", b.id, plan.join(","), walls.join(","), traps.join(","))
        })
        .collect();
    format!("insert into bot_layouts_025 (id, plan, walls, traps) values\n  {};\n", rows.join(",\n  "))
}

#[test]
fn sql_layouts_match_the_generator() {
    assert!(bots().iter().all(|b| b.missing == 0));
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../supabase/migrations/025_bot_layouts.sql");
    let sql = std::fs::read_to_string(path).expect("025_bot_layouts.sql");
    let start = sql.find(BEGIN).expect("generated block start") + BEGIN.len();
    let end = start + sql[start..].find(END).expect("generated block end");
    let want = generated();
    if std::env::var("BASES_SQL_WRITE").is_ok() {
        std::fs::write(path, format!("{}{}{}", &sql[..start], want, &sql[end..])).unwrap();
        return;
    }
    assert!(sql[start..end] == want, "025_bot_layouts.sql drifted from bots(); rerun with BASES_SQL_WRITE=1");
}

