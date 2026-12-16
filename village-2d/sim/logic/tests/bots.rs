//! Bot villages (logic/src/bots.rs; ROADMAP owner 2026-12-02, MULTIPLAYER-SPEC
//! D2): 120 villages that obey a player's caps at their Keep, with valid,
//! reachable, varied layouts and no duplicates; and the server's first copy
//! in supabase/migrations/013_bots.sql matches their seed (`seed_bots`;
//! `BOTS_SQL_WRITE=1` rewrites its generated block instead). The layouts
//! they have now (025) are checked in tests/bases.rs.
use std::collections::BTreeMap;
use village_logic::battle::*;
use village_logic::bots::*;
use village_logic::economy::*;

#[test]
fn one_hundred_twenty_bots_about_fifteen_per_keep_extra_at_two_to_five() {
    let all = bots();
    assert_eq!(all.len(), BOT_COUNT);
    assert_eq!(BOT_COUNT, 120);
    let per: Vec<usize> = (1..=8u8).map(|k| all.iter().filter(|b| b.keep == k).count()).collect();
    assert_eq!(per, PER_KEEP.to_vec());
    for &n in &per {
        assert!((12..=18).contains(&n), "about 15 per Keep: {per:?}");
    }
    let low_band = [per[0], per[5], per[6], per[7]].into_iter().max().unwrap();
    for k in 1..=4 {
        assert!(per[k] > low_band, "Keep {} gets extra: {per:?}", k + 1);
    }
    for (i, b) in all.iter().enumerate() {
        assert_eq!(b.id as usize, i + 1, "ids run 1..=120");
    }
}

#[test]
fn player_types_and_styles_are_spread() {
    let all = bots();
    let mut personas: BTreeMap<Persona, usize> = BTreeMap::new();
    for b in &all {
        *personas.entry(b.persona).or_default() += 1;
    }
    assert_eq!(personas.len(), 5, "all five player types");
    for (p, &n) in &personas {
        assert!((20..=28).contains(&n), "{p:?}: {n} of 120 (about a fifth each)");
    }
    for s in STYLES {
        let n = all.iter().filter(|b| b.style == s).count();
        assert!((16..=24).contains(&n), "{}: {n} of 120", style_key(s));
    }
    for k in 1..=8u8 {
        let band: Vec<&Bot> = all.iter().filter(|b| b.keep == k).collect();
        let mut ps: Vec<Persona> = band.iter().map(|b| b.persona).collect();
        ps.sort();
        ps.dedup();
        assert_eq!(ps.len(), 5, "Keep {k}: every player type");
        let mut ss: Vec<&str> = band.iter().map(|b| style_key(b.style)).collect();
        ss.sort();
        ss.dedup();
        assert_eq!(ss.len(), 6, "Keep {k}: every style");
    }
    // Turned and mirrored every way.
    for turn in 0..4u8 {
        for mirror in [false, true] {
            assert!(all.iter().any(|b| b.turn == turn && b.mirror == mirror), "turn {turn} mirror {mirror}");
        }
    }
}

/// The types look like what they are.
#[test]
fn each_player_type_looks_its_part() {
    let all = bots();
    // Share of the Keep's top level, per mille, over some pieces.
    let share = |b: &Bot, f: &dyn Fn(Kind) -> bool| -> u64 {
        let (mut got, mut top) = (0u64, 0u64);
        for p in b.upgraded(0).iter().filter(|p| f(p.kind) && p.kind != Kind::TownHall) {
            got += u64::from(p.level);
            top += u64::from(p.kind.max_level_at(b.keep));
        }
        for w in b.walls.iter().filter(|_| f(Kind::Wall)) {
            got += u64::from(w.0);
            top += u64::from(Kind::Wall.max_level_at(b.keep));
        }
        if top == 0 { 1000 } else { got * 1000 / top }
    };
    let avg = |p: Persona, f: &dyn Fn(&Bot) -> u64| -> u64 {
        let v: Vec<u64> = all.iter().filter(|b| b.persona == p && b.keep >= 3).map(f).collect();
        v.iter().sum::<u64>() / v.len() as u64
    };
    let defence = |b: &Bot| share(b, &|k: Kind| k.is_defense());
    let walls = |b: &Bot| share(b, &|k: Kind| k == Kind::Wall);
    let fill = |b: &Bot| {
        let (g, e) = b.capacity();
        u64::from(b.gold + b.grain) * 1000 / u64::from(g + e).max(1)
    };
    let wall_count = |b: &Bot| (b.walls.len() * 1000 / WALL_COUNT[usize::from(b.keep) - 1].max(1)) as u64;
    for b in all.iter().filter(|b| b.persona == Persona::Maxed) {
        assert!(b.buildings.iter().all(|p| p.level == if p.kind == Kind::TownHall { b.keep } else { p.kind.max_level_at(b.keep) }), "maxed bot {} at the top", b.id);
        assert!(b.walls.iter().all(|w| w.0 == Kind::Wall.max_level_at(b.keep)));
        assert_eq!(b.walls.len(), WALL_COUNT[usize::from(b.keep) - 1]);
        assert!(b.upgrades.is_empty(), "nothing left to upgrade");
    }
    assert!(avg(Persona::Rushed, &defence) < avg(Persona::HalfDone, &defence), "rushed defences lowest");
    assert!(avg(Persona::HalfDone, &defence) < avg(Persona::Maxed, &defence));
    assert!(avg(Persona::Farmer, &defence) < avg(Persona::Maxed, &defence));
    assert!(avg(Persona::WallLazy, &walls) < avg(Persona::HalfDone, &walls), "wall-lazy walls lowest");
    assert!(avg(Persona::WallLazy, &wall_count) < 700, "wall-lazy: few walls");
    for p in [Persona::Maxed, Persona::Rushed, Persona::HalfDone, Persona::WallLazy] {
        assert!(avg(Persona::Farmer, &fill) > avg(p, &fill), "farmers fullest ({p:?})");
        assert!(avg(Persona::Farmer, &|b: &Bot| u64::from(b.trophies)) < avg(p, &|b: &Bot| u64::from(b.trophies)), "farmers lowest trophies");
    }
}

/// Every bot obeys a player's caps at its Keep (also after every slow
/// upgrade), sits on the map without overlaps, leaves the edge free to drop
/// on, and holds no more loot than its own stores and Mints can.
#[test]
fn every_bot_obeys_the_keep_caps_and_is_a_valid_layout() {
    for b in bots() {
        let name = format!("bot {} {} (Keep {}, {}, {})", b.id, b.name, b.keep, b.persona.key(), style_key(b.style));
        assert_eq!(b.missing, 0, "{name}: every piece found room");
        for n in [0, b.upgrades.len()] {
            let mut plan = b.upgraded(n);
            plan.extend(b.plan().into_iter().filter(|p| !p.kind.scores()));
            let mut counts: BTreeMap<u8, usize> = BTreeMap::new();
            for p in &plan {
                *counts.entry(p.kind as u8).or_default() += 1;
                assert!(p.level >= 1 && p.level <= p.kind.max_level_at(b.keep), "{name}: {:?} L{} over the Keep's top", p.kind, p.level);
            }
            for k in KINDS {
                let n = counts.get(&(k as u8)).copied().unwrap_or(0);
                assert!(n <= k.max_count(b.keep), "{name}: {n} {k:?}, the Keep allows {}", k.max_count(b.keep));
            }
            assert_eq!(counts.get(&(Kind::TownHall as u8)), Some(&1), "{name}");
        }
        assert_eq!(b.buildings[0].kind, Kind::TownHall);
        assert_eq!(b.buildings[0].level, b.keep, "{name}: the Keep at the bot's Keep level");
        // Upgrades: one level at a time, never the Keep.
        let mut levels: Vec<u8> = b.buildings.iter().map(|p| p.level).collect();
        for &(i, l) in &b.upgrades {
            assert_ne!(b.buildings[i].kind, Kind::TownHall);
            assert_eq!(l, levels[i] + 1, "{name}: one level per upgrade");
            levels[i] = l;
        }
        // On the map, the edge kept clear, nothing overlapping.
        let plan = b.plan();
        let mut used = vec![false; (GRID * GRID) as usize];
        for p in &plan {
            let s = p.kind.size();
            assert!(p.x >= EDGE && p.z >= EDGE && p.x + s <= GRID - EDGE && p.z + s <= GRID - EDGE, "{name}: {p:?} in the edge");
            for z in p.z..p.z + s {
                for x in p.x..p.x + s {
                    let i = (z * GRID + x) as usize;
                    assert!(!used[i], "{name}: {:?} overlaps at {x},{z}", p.kind);
                    used[i] = true;
                }
            }
        }
        // Loot: within its own stores and Keep, Mints and Farms within holds.
        let (cg, ce) = b.capacity();
        assert!(b.gold <= cg && b.grain <= ce, "{name}: loot {} / {} over capacity {cg} / {ce}", b.gold, b.grain);
        assert!(b.gold > 0 && b.grain > 0, "{name}: something to raid");
        let (mut rg, mut re) = (0, 0);
        for p in &b.buildings {
            match p.kind.production(p.level) {
                Some((_, rate, holds)) => {
                    assert!(u64::from(p.gold.max(p.elixir)) <= holds, "{name}: a Mint over its hold");
                    if p.kind == Kind::GoldMine {
                        rg += rate as u32;
                        assert_eq!(p.elixir, 0);
                    } else {
                        re += rate as u32;
                        assert_eq!(p.gold, 0);
                    }
                }
                None => assert_eq!((p.gold, p.elixir), (0, 0), "{name}: only Mints and Farms hold loot in the plan"),
            }
        }
        assert_eq!((b.refill_gold, b.refill_grain), (rg, re), "{name}: refill = its own Mints' and Farms' output per hour");
        // Trap ids distinct.
        let mut ids: Vec<u32> = b.traps.iter().map(|t| t.4).collect();
        ids.dedup();
        assert_eq!(ids.len(), b.traps.len());
    }
}

/// The Keep can be reached: troops can be dropped on every side, a walk
/// from the edge to the Keep crosses only walls (breakable), and a strong
/// army really destroys it.
#[test]
fn every_keep_is_reachable() {
    for b in bots() {
        let name = format!("bot {} (Keep {}, {})", b.id, b.keep, style_key(b.style));
        let plan = b.plan();
        let mut battle = Battle::on(&plan, vec![0, 0, 400, 0, 40, 0, 0], 0);
        battle.troop_levels = vec![TROOP_TOP; TROOPS.len()];
        battle.untimed = true;
        for (x, z) in [(0, MID_T), (GRID - 1, MID_T), (MID_T, 0), (MID_T, GRID - 1)] {
            battle.can_deploy(Troop::Brute, x, z).unwrap_or_else(|e| panic!("{name}: can't drop at {x},{z}: {e}"));
        }
        // Fewest walls crossed from the edge to a tile beside the Keep.
        let mut wall = vec![false; (GRID * GRID) as usize];
        for &(_, x, z) in &b.walls {
            wall[(z * GRID + x) as usize] = true;
        }
        let mut cost = vec![u32::MAX; (GRID * GRID) as usize];
        let mut dq = std::collections::VecDeque::new();
        for i in 0..GRID {
            for (x, z) in [(i, 0), (i, GRID - 1), (0, i), (GRID - 1, i)] {
                cost[(z * GRID + x) as usize] = 0;
                dq.push_back((x, z));
            }
        }
        while let Some((x, z)) = dq.pop_front() {
            let c = cost[(z * GRID + x) as usize];
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, nz) = (x + dx, z + dz);
                if !(0..GRID).contains(&nx) || !(0..GRID).contains(&nz) {
                    continue;
                }
                let k = (nz * GRID + nx) as usize;
                let nc = c + u32::from(wall[k]);
                if nc < cost[k] {
                    cost[k] = nc;
                    if wall[k] { dq.push_back((nx, nz)) } else { dq.push_front((nx, nz)) }
                }
            }
        }
        let keep = b.buildings[0];
        let near = (keep.z - 1..=keep.z + 4)
            .flat_map(|z| (keep.x - 1..=keep.x + 4).map(move |x| (x, z)))
            .filter(|&(x, z)| !wall[(z * GRID + x) as usize])
            .map(|(x, z)| cost[(z * GRID + x) as usize])
            .min()
            .unwrap();
        assert!(near <= 5, "{name}: {near} walls deep");
        // A strong army from all four sides takes the Keep down.
        for side in 0..4 {
            for k in 0..100 {
                let a = 10 + (k % 24);
                let (x, z) = match side {
                    0 => (0, a),
                    1 => (a, 0),
                    2 => (GRID - 1, a),
                    _ => (a, GRID - 1),
                };
                battle.deploy(Troop::Brute, x, z).unwrap();
                if k < 10 {
                    battle.deploy(Troop::Sapper, x, z).unwrap();
                }
            }
        }
        for _ in 0..20 * BATTLE_TICKS {
            if battle.town_hall_down() || battle.step().is_some() {
                break;
            }
        }
        assert!(battle.town_hall_down(), "{name}: the Keep stood ({}%)", battle.percent());
    }
}

const MID_T: i32 = GRID / 2;

#[test]
fn no_two_layouts_are_duplicates() {
    let all = bots();
    let canon: Vec<Vec<(u8, i32, i32)>> = all.iter().map(|b| canonical(&b.plan())).collect();
    for i in 0..all.len() {
        assert_ne!(footprint(&all[i].plan()), Vec::new());
        for j in i + 1..all.len() {
            assert_ne!(canon[i], canon[j], "bots {} and {} share a layout (up to turns and mirrors)", all[i].id, all[j].id);
            // Not even nearly: at most 80% of the same-Keep pieces in the same tiles.
            if all[i].keep == all[j].keep {
                let (a, bb) = (footprint(&all[i].plan()), footprint(&all[j].plan()));
                let same = a.iter().filter(|p| bb.binary_search(p).is_ok()).count();
                assert!(same * 10 < a.len().max(bb.len()) * 9, "bots {} and {} nearly the same ({same} of {})", all[i].id, all[j].id, a.len());
            }
        }
    }
    // And none copies a single-player camp.
    for n in 0..CAMPAIGN.len() {
        let c = canonical(&level_plan(n));
        assert!(canon.iter().all(|b| *b != c), "camp {} copied", n + 1);
    }
}

#[test]
fn names_trophies_and_loot_vary_and_never_say_bot() {
    let all = bots();
    let mut names: Vec<&str> = all.iter().map(|b| b.name.as_str()).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), all.len(), "names unique");
    for b in &all {
        let l = b.name.to_lowercase();
        for word in ["bot", "npc", "ai ", "test", "fake"] {
            assert!(!l.contains(word), "{} gives it away", b.name);
        }
        assert!(b.name.len() <= 24 && !b.name.contains('\'') && !b.name.contains('"'));
    }
    let residents = all.iter().filter(|b| b.name.starts_with("Resident ")).count();
    if HANDLES {
        assert!((10..=45).contains(&residents), "some keep the starting name like real players: {residents}");
    } else {
        // Players can't rename yet: every real one is "Resident NNNN", so every bot is too.
        assert_eq!(residents, all.len(), "bots named as players are");
        for b in &all {
            let n: u32 = b.name["Resident ".len()..].parse().expect("Resident + a number");
            assert!((1000..=9999).contains(&n), "{}", b.name);
        }
    }
    for k in 1..=8u8 {
        let mut t: Vec<u32> = all.iter().filter(|b| b.keep == k).map(|b| b.trophies).collect();
        t.sort();
        t.dedup();
        assert!(t.len() >= 8, "Keep {k}: varied trophies {t:?}");
        let mut g: Vec<u32> = all.iter().filter(|b| b.keep == k).map(|b| b.gold).collect();
        g.sort();
        g.dedup();
        assert!(g.len() >= 10, "Keep {k}: varied loot");
    }
}

#[test]
fn bots_are_deterministic() {
    let (a, b) = (bots(), bots());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x.snapshot(), y.snapshot());
        assert_eq!((&x.name, x.trophies, &x.upgrades), (&y.name, y.trophies, &y.upgrades));
    }
}

// ----- The server's copy -----

const BEGIN: &str = "-- BEGIN GENERATED by logic/tests/bots.rs (do not edit by hand)\n";
const END: &str = "-- END GENERATED\n";

fn generated() -> String {
    let rows: Vec<String> = seed_bots()
        .iter()
        .map(|b| {
            let plan: Vec<String> =
                b.buildings.iter().map(|p| format!("[\"{}\",{},{},{},{},{}]", p.kind.key(), p.level, p.x, p.z, p.gold, p.elixir)).collect();
            let walls: Vec<String> = b.walls.iter().map(|w| format!("[{},{},{}]", w.0, w.1, w.2)).collect();
            let traps: Vec<String> = b.traps.iter().map(|t| format!("[\"{}\",{},{},{},{}]", t.0.key(), t.1, t.2, t.3, t.4)).collect();
            let ups: Vec<String> = b.upgrades.iter().map(|u| format!("[{},{}]", u.0, u.1)).collect();
            format!(
                "({}, '{}', {}, '{}', '{}', {}, {}, {}, {}, {},\n   '[{}]',\n   '[{}]',\n   '[{}]',\n   '[{}]')",
                b.id,
                b.name,
                b.keep,
                b.persona.key(),
                style_key(b.style),
                b.trophies,
                b.gold,
                b.grain,
                b.refill_gold,
                b.refill_grain,
                plan.join(","),
                walls.join(","),
                traps.join(","),
                ups.join(",")
            )
        })
        .collect();
    format!(
        "insert into public.bots (id, name, keep, persona, style, trophies, gold, grain, refill_gold, refill_grain, plan, walls, traps, upgrades) values\n  {};\n",
        rows.join(",\n  ")
    )
}

#[test]
fn sql_bots_match_the_generator() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../supabase/migrations/013_bots.sql");
    let sql = std::fs::read_to_string(path).expect("013_bots.sql");
    let start = sql.find(BEGIN).expect("generated block start") + BEGIN.len();
    let end = start + sql[start..].find(END).expect("generated block end");
    let want = generated();
    if std::env::var("BOTS_SQL_WRITE").is_ok() {
        std::fs::write(path, format!("{}{}{}", &sql[..start], want, &sql[end..])).unwrap();
        return;
    }
    assert!(sql[start..end] == want, "013_bots.sql's bots drifted from logic/src/bots.rs; rerun with BOTS_SQL_WRITE=1");
}

/// Prints every bot's layout (`cargo test --test bots -- --ignored --nocapture draw`).
#[test]
#[ignore]
fn draw_every_bot() {
    for b in bots() {
        let mut g = vec![b'.'; (GRID * GRID) as usize];
        for p in b.plan() {
            let ch = match p.kind {
                Kind::TownHall => b'K',
                Kind::GoldStorage => b'G',
                Kind::ElixirStorage => b'E',
                Kind::GoldMine => b'm',
                Kind::ElixirCollector => b'f',
                Kind::Cannon => b'B',
                Kind::ArcherTower => b'A',
                Kind::Mortar => b'M',
                Kind::BuilderHut => b'H',
                Kind::Wall => b'#',
                Kind::AirDefense => b'D',
                Kind::MageTower => b'W',
                Kind::Barracks => b'R',
                Kind::ArmyCamp => b'C',
                Kind::Lab => b'L',
                Kind::Chapel => b'P',
                _ => b'x',
            };
            for z in p.z..p.z + p.kind.size() {
                for x in p.x..p.x + p.kind.size() {
                    g[(z * GRID + x) as usize] = ch;
                }
            }
        }
        println!("== {} {} keep {} {} {} turn {} mirror {}", b.id, b.name, b.keep, b.persona.key(), style_key(b.style), b.turn, b.mirror);
        for z in 0..GRID {
            println!("{}", String::from_utf8_lossy(&g[(z * GRID) as usize..((z + 1) * GRID) as usize]));
        }
    }
}
