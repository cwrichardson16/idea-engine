//! The cases the measure runs (shared by the native example and the wasm
//! export `case(i) -> work`, which runs case `i` with no cap and returns
//! the work it did, or `u64::MAX` past the last case).
use village_logic::basegen::{layout_work, Template, BUDGET, TEMPLATES};
use village_logic::bots::seed_bots;
use village_logic::economy::{Kind, KINDS, WALL_COUNT};

pub const SEEDS: u64 = 3;
const SHARES: [usize; 5] = [100, 75, 50, 25, 0];

/// One village to lay out: what it owns, a style and a seed.
pub struct Case {
    pub label: String,
    pub kinds: Vec<Kind>,
    pub walls: usize,
    pub traps: Vec<Kind>,
    pub t: Template,
    pub seed: u64,
    /// The work cap: none for real villages, `BUDGET` for the stress ones.
    pub cap: u64,
}

/// Every Keep 1-8 at each share of its buildings and (separately) of its
/// walls, every style, `SEEDS` seeds; then the 120 bots' own tries.
pub fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    for th in 1..=8u8 {
        for share in SHARES {
            for wshare in SHARES {
                let mut kinds = vec![Kind::TownHall];
                let mut traps = Vec::new();
                for k in KINDS {
                    if k == Kind::TownHall || k == Kind::Wall {
                        continue;
                    }
                    for _ in 0..(k.max_count(th) * share).div_ceil(100) {
                        if k.is_trap() { traps.push(k) } else { kinds.push(k) }
                    }
                }
                let walls = WALL_COUNT[usize::from(th) - 1] * wshare / 100;
                for t in TEMPLATES {
                    for seed in 0..SEEDS {
                        out.push(Case { label: format!("keep{th} b{share}% w{wshare}% {} s{seed}", t.name()), kinds: kinds.clone(), walls, traps: traps.clone(), t, seed, cap: u64::MAX });
                    }
                }
            }
        }
    }
    for b in seed_bots() {
        let kinds: Vec<Kind> = b.buildings.iter().map(|p| p.kind).collect();
        let traps: Vec<Kind> = b.traps.iter().map(|t| t.0).collect();
        for t in TEMPLATES {
            for k in 0..4u64 {
                out.push(Case { label: format!("bot{} keep{} {} k{k}", b.id, b.keep, t.name()), kinds: kinds.clone(), walls: b.walls.len(), traps: traps.clone(), t, seed: u64::from(b.id) * 1000 + k, cap: u64::MAX });
            }
        }
    }
    // Stress: more than any village can own (two and three Keep 8 sets,
    // every wall), so the tries run to the cap.
    for times in [2usize, 3] {
        let mut kinds = vec![Kind::TownHall];
        let mut traps = Vec::new();
        for k in KINDS {
            if k == Kind::TownHall || k == Kind::Wall {
                continue;
            }
            for _ in 0..k.max_count(8) * times {
                if k.is_trap() { traps.push(k) } else { kinds.push(k) }
            }
        }
        for t in TEMPLATES {
            for seed in 0..2 {
                out.push(Case { label: format!("stress x{times} {} s{seed}", t.name()), kinds: kinds.clone(), walls: WALL_COUNT[7] * times, traps: traps.clone(), t, seed, cap: BUDGET });
            }
        }
    }
    out
}

/// Case `i` with no cap: (found a layout, work).
pub fn run(c: &Case) -> (bool, u64) {
    let (l, w) = layout_work(&c.kinds, c.walls, &c.traps, c.t, c.seed, c.cap);
    (l.is_some(), w)
}

thread_local! {
    static CASES: Vec<Case> = cases();
}

/// Wasm: case `i`'s work (high bit set when no layout), u64::MAX past the end.
#[no_mangle]
pub extern "C" fn case(i: u32) -> u64 {
    CASES.with(|cs| match cs.get(i as usize) {
        Some(c) => {
            let (ok, w) = run(c);
            if ok { w } else { w | (1 << 62) }
        }
        None => u64::MAX,
    })
}
