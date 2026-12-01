//! A grown village for screenshots (never shipped to players): the page tests
//! and tools/shots load `tools/fixtures/grown-village.txt` by posting it to the
//! world as a `load` message, the way the page loads a kept save.
//!
//! Regenerate after a save-format change: `GROWN_WRITE=1 bun exact.mjs test-rust`.
use village_logic::economy::*;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/fixtures/grown-village.txt");

/// A Keep 7 village with every building it may have, kinds mixed, packed in
/// from the middle with a tile between neighbours, all finished at level 6.
fn grown() -> Town {
    let mut t = Town::new();
    t.buildings.truncate(1);
    t.buildings[0].level = 7;
    let th = 7;
    // Round-robin over the kinds, so neighbours differ (a mixed village like
    // the target, not rows of identical copies).
    let mut left: Vec<(Kind, usize)> = KINDS.iter().filter(|&&k| !matches!(k, Kind::TownHall | Kind::Wall)).map(|&k| (k, k.max_count(th))).collect();
    let mut want: Vec<Kind> = Vec::new();
    while left.iter().any(|&(_, n)| n > 0) {
        for (k, n) in left.iter_mut() {
            if *n > 0 {
                want.push(*k);
                *n -= 1;
            }
        }
    }
    let mid = GRID as f32 / 2.0;
    for kind in want {
        let s = kind.size();
        let mut spots: Vec<(i32, i32)> = (1..GRID - s).flat_map(|x| (1..GRID - s).map(move |z| (x, z))).collect();
        spots.sort_by(|a, b| {
            let d = |&(x, z): &(i32, i32)| {
                let (cx, cz) = (x as f32 + s as f32 / 2.0 - mid, z as f32 + s as f32 / 2.0 - mid);
                cx.abs().max(cz.abs())
            };
            d(a).partial_cmp(&d(b)).unwrap().then(a.cmp(b))
        });
        let free = |x: i32, z: i32| {
            !t.buildings.iter().any(|b| {
                let bs = b.kind.size();
                x - 1 < b.x + bs && b.x < x + s + 1 && z - 1 < b.z + bs && b.z < z + s + 1
            })
        };
        let Some(&(x, z)) = spots.iter().find(|&&(x, z)| free(x, z)) else {
            continue;
        };
        let id = t.next_id;
        t.next_id += 1;
        let level = 6.min(kind.max_level_at(th)).max(1);
        t.buildings.push(Building { id, kind, level, x, z, ..Building::default() });
    }
    // A ring of walls round the whole village, a tile out (step 5.5), up
    // to the Keep's allowance.
    let x0 = t.buildings.iter().map(|b| b.x).min().unwrap_or(0) - 2;
    let z0 = t.buildings.iter().map(|b| b.z).min().unwrap_or(0) - 2;
    let x1 = t.buildings.iter().map(|b| b.x + b.kind.size()).max().unwrap_or(0) + 1;
    let z1 = t.buildings.iter().map(|b| b.z + b.kind.size()).max().unwrap_or(0) + 1;
    for (x, z) in village_logic::battle::ring(x0, z0, x1, z1).into_iter().take(Kind::Wall.max_count(th)) {
        let id = t.next_id;
        t.next_id += 1;
        t.buildings.push(Building { id, kind: Kind::Wall, level: 6, x, z, ..Building::default() });
    }
    t.dev_rich();
    t
}

#[test]
fn the_grown_village_fixture_is_a_valid_full_village() {
    let town = grown();
    assert!(town.valid(), "the grown village breaks the rules");
    assert!(town.buildings.len() >= 30, "only {} buildings", town.buildings.len());
    let text = format!("0 v2|0|{}@0", town.encode());
    if std::env::var("GROWN_WRITE").is_ok() {
        std::fs::create_dir_all(std::path::Path::new(FIXTURE).parent().unwrap()).unwrap();
        std::fs::write(FIXTURE, format!("{text}\n")).unwrap();
    }
    let kept = std::fs::read_to_string(FIXTURE).expect("tools/fixtures/grown-village.txt: run with GROWN_WRITE=1");
    assert_eq!(kept.trim(), text, "the fixture is stale: regenerate with GROWN_WRITE=1");
    let (_, _, back) = village_logic::read_kept(kept.trim().split_once(' ').unwrap().1).expect("the fixture loads");
    assert_eq!(back.buildings.len(), town.buildings.len());
}
