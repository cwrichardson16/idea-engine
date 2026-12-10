//! ROADMAP step 3 (readable battles): HP bars and shots are drawing only. For
//! fixed drops the result (stars, % destroyed, loot, end) must stay exactly
//! what battle.rs gave before the step. The expected values were captured from
//! the code at commit 98d011d, before any step-3 edit.
use village_logic::battle::*;
use village_logic::economy::*;

/// Runs to the end; also folds every tick's hit points into one number, so a
/// change in when any hit lands (not only the final result) shows up.
fn run(b: &mut Battle) -> (End, u64) {
    let mut trace: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |v: i64| {
        trace ^= v as u64;
        trace = trace.wrapping_mul(0x100_0000_01b3);
    };
    // (Single-player levels have no clock: room for a long fight.)
    for _ in 0..=4 * (SCOUT_TICKS + BATTLE_TICKS) {
        let end = b.step();
        for u in &b.units {
            mix(i64::from(u.hp));
        }
        for t in &b.targets {
            mix(i64::from(t.hp));
        }
        if let Some(end) = end {
            return (end, trace);
        }
    }
    panic!("the battle never ended");
}

/// (camp, keep, troop level, reserve, drops) → the battle after it ends.
fn fight(camp: usize, keep: u8, level: u8, reserve: [u32; 3], drops: &[(Troop, i32, i32)]) -> (Battle, (End, u64)) {
    let mut b = Battle::camp(camp, keep, level, reserve.to_vec(), 0);
    for &(t, x, z) in drops {
        b.deploy(t, x, z).unwrap();
    }
    let end = run(&mut b);
    (b, end)
}

/// `n` drops in a row going east from (x, z).
fn line(t: Troop, x: i32, z: i32, n: i32) -> Vec<(Troop, i32, i32)> {
    (0..n).map(|i| (t, x + i, z)).collect()
}

/// `n` drops in a column going south from (x, z).
fn column(t: Troop, x: i32, z: i32, n: i32) -> Vec<(Troop, i32, i32)> {
    (0..n).map(|i| (t, x, z + i)).collect()
}

fn summary(b: &Battle, (end, trace): (End, u64)) -> String {
    format!("{end:?} trace={trace:#x} stars={} pct={} gold={} elixir={} looted={:#b} tick={}", b.stars(), b.percent(), b.gold, b.elixir, b.looted_now(), b.tick)
}

fn cases() -> Vec<(&'static str, Battle, (End, u64))> {
    // Drops on the map's edges (kept free on every level since 5.6b).
    let mut out = Vec::new();
    // Bandit Camp (one Ballista): ten Spearmen and five Bowmen.
    let mut d = column(Troop::Fighter, 0, 14, 10);
    d.extend(line(Troop::Archer, 18, 0, 5));
    let (b, e) = fight(0, 1, 1, [10, 5, 0], &d);
    out.push(("bandit", b, e));
    // Raider Outpost (a Watchtower, a ring of walls): from the north.
    let mut d = line(Troop::Fighter, 16, 0, 6);
    d.extend(line(Troop::Archer, 24, 0, 4));
    let (b, e) = fight(1, 1, 1, [6, 4, 0], &d);
    out.push(("outpost", b, e));
    // Rebel Fort (two Ballistas): a mixed wave from two sides.
    let mut d = line(Troop::Brute, 20, 0, 2);
    d.extend(column(Troop::Fighter, 0, 16, 8));
    d.extend(column(Troop::Archer, 43, 16, 6));
    let (b, e) = fight(2, 1, 1, [8, 6, 2], &d);
    out.push(("fort", b, e));
    // Warlord's Citadel, troop level 2: a big wave.
    let mut d = line(Troop::Brute, 18, 0, 4);
    d.extend(column(Troop::Fighter, 0, 12, 12));
    d.extend(column(Troop::Archer, 43, 12, 10));
    let (b, e) = fight(3, 3, 2, [12, 10, 4], &d);
    out.push(("citadel", b, e));
    // Raider Outpost at troop level 4: a big wave wins.
    let mut d = line(Troop::Brute, 18, 43, 3);
    d.extend(column(Troop::Fighter, 0, 12, 15));
    d.extend(column(Troop::Archer, 43, 14, 12));
    let (b, e) = fight(1, 1, 4, [15, 12, 3], &d);
    out.push(("outpost-big", b, e));
    out
}

/// Captured from the code at 98d011d (before step 3), never edited to match
/// a drawing change; re-captured once at step 5.4, when the rules themselves
/// became Clash's (troop and defence stats, goblin loot, 44-tile map), and
/// for fort and citadel at step 5.5, when their Keeps got a ring of walls,
/// and for the citadel again at step 5.5 chunk 2, when its Keep 5 got a
/// Trebuchet and traps (this wave now loses: 40%, no stars). Re-captured at
/// step 5.6 chunk B: the four camps became the single-player map's first four
/// levels (new layouts, edge drops, no clock, loot taken as holders are hurt).
/// Re-captured 2026-12-02: camps copy Clash layouts (owner 2026-12-02),
/// so these four levels have Clash's buildings, walls and spots (wall
/// diagonals stepped square: fort and citadel traces).
/// Re-captured 2026-12-02 (camp walls): outpost, fort and citadel walls cut
/// to their Keep's count and raised to its level (outpost 20 L1, fort 25 L2,
/// citadel 50 at L1/L2); same stars and loot, fort 959 → 803 ticks,
/// citadel 879 → 913.
/// Re-captured 2026-12-02 (camps-full): each camp holds its Clash map's
/// exact buildings, walls and traps in our own layouts (camps::CAMPS);
/// same stars and loot everywhere, new traces and times.
/// Re-captured 2026-12-09 (battle round 6: a wall tile costs its crossing,
/// so troops walk a gap rather than hack a wall beside it): same stars and
/// loot, fort 792 → 824 ticks, citadel 1157 → 702, outpost-big's trace.
const BEFORE: [(&str, &str); 5] = [
    ("bandit", "Destroyed trace=0x89bb8b1eb5a0bd61 stars=3 pct=100 gold=500 elixir=500 looted=0b11 tick=466"),
    ("outpost", "Destroyed trace=0xdf0dc30663397d5b stars=3 pct=100 gold=500 elixir=500 looted=0b111 tick=838"),
    ("fort", "Destroyed trace=0x25e36feb5af459bd stars=3 pct=100 gold=1500 elixir=1500 looted=0b1111 tick=824"),
    ("citadel", "Destroyed trace=0x72e7be18bc560459 stars=3 pct=100 gold=2500 elixir=2500 looted=0b111111 tick=702"),
    ("outpost-big", "Destroyed trace=0xda858c11feb68f7f stars=3 pct=100 gold=500 elixir=500 looted=0b111 tick=260"),
];

#[test]
fn fixed_drops_give_the_same_stars_percent_and_loot_as_before_step_3() {
    let got: Vec<(&str, String)> = cases().into_iter().map(|(n, b, e)| (n, summary(&b, e))).collect();
    println!("now: {got:#?}");
    assert_eq!(got.len(), BEFORE.len());
    for ((name, now), (was_name, was)) in got.iter().zip(BEFORE) {
        assert_eq!(*name, was_name);
        assert_eq!(now, was, "{name}: the battle result changed");
    }
}
