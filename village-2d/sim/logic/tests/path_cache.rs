//! The way-in cache (`battle::PathCache`) is a speed-up only: every raid
//! played with it ends byte for byte in the battle played working every
//! way in out afresh each tick (`Battle::uncached`, the old behaviour).
//! All 42 camps, four armies each (walls broken by Sappers, Wizards and
//! fists; troops trickled in so walls fall while others are pathing), timed
//! and untimed, compared every second of battle and at the end; halfway
//! the cached battle is also cloned (a clone starts with an empty cache).
use exact_game::bin;
use village_logic::battle::*;
use village_logic::economy::*;

/// Border tiles a ground troop may land on, walking round the map.
fn border(b: &Battle) -> Vec<(i32, i32)> {
    let mut ring = Vec::new();
    for i in 0..GRID {
        ring.push((i, 0));
    }
    for i in 0..GRID {
        ring.push((GRID - 1, i));
    }
    for i in (0..GRID).rev() {
        ring.push((i, GRID - 1));
    }
    for i in (0..GRID).rev() {
        ring.push((0, i));
    }
    ring.into_iter().filter(|&(x, z)| b.can_deploy(Troop::Fighter, x, z).is_ok()).collect()
}

/// Counts per `TROOPS` index.
fn army(mix: &[(Troop, u32)]) -> Vec<u32> {
    let mut a = vec![0; TROOPS.len()];
    for &(t, n) in mix {
        a[t.index()] += n;
    }
    a
}

/// Drops every troop of `army` round the border, one every `gap` steps,
/// and casts the spells on the middle early on.
fn drops(b: &Battle, army: &[u32], gap: u32) -> Vec<(u32, Option<Troop>, i32, i32)> {
    let ring = border(b);
    assert!(!ring.is_empty());
    let mut out = Vec::new();
    let mut n = 0u32;
    for (i, &count) in army.iter().enumerate() {
        for _ in 0..count {
            let (x, z) = ring[(n as usize * 7) % ring.len()];
            out.push((n * gap, Some(TROOPS[i]), x, z));
            n += 1;
        }
    }
    for k in 0..3u32 {
        out.push((20 + k * 40, None, 18 + k as i32 * 3, 21));
    }
    out.sort_by_key(|d| d.0);
    out
}

/// Plays `cached` and `plain` side by side through the same drops; checks
/// their bytes every 30 steps and at the end. Returns the steps run.
fn same(name: &str, cached: Battle, army: &[u32], gap: u32) -> u32 {
    let plain = cached.clone().uncached();
    let mut cached = cached;
    let mut plain = plain;
    let plan = drops(&cached, army, gap);
    let mut next = 0;
    let mut steps = 0u32;
    while !cached.over && steps < SCOUT_TICKS + BATTLE_TICKS + 10 {
        while let Some(&(at, t, x, z)) = plan.get(next).filter(|d| d.0 <= steps) {
            let (a, b) = match t {
                Some(t) => (cached.deploy(t, x, z), plain.deploy(t, x, z)),
                None => (cached.cast(SPELLS[0], x, z), plain.cast(SPELLS[0], x, z)),
            };
            assert_eq!(a, b, "{name}: drop {next} at {at}");
            next += 1;
        }
        let (a, b) = (cached.step(), plain.step());
        assert_eq!(a, b, "{name}: end at step {steps}");
        steps += 1;
        if steps % 30 == 0 {
            assert!(bin::to_vec(&cached) == bin::to_vec(&plain), "{name}: battles differ at step {steps}");
        }
        if steps == 1500 {
            cached = cached.clone();
        }
    }
    // An untimed level whose troops all stand stuck (a Balloonist with
    // nothing it can hit) runs to the cap; both the same either way.
    assert_eq!(cached.over, plain.over, "{name}: ended");
    assert!(bin::to_vec(&cached) == bin::to_vec(&plain), "{name}: final battles differ");
    assert_eq!(cached, plain, "{name}");
    steps
}

#[test]
fn cached_ways_in_change_nothing() {
    let armies: [(&str, Vec<u32>, u32); 4] = [
        ("fighters", army(&[(Troop::Fighter, 40)]), 3),
        (
            "mixed",
            army(&[(Troop::Brute, 8), (Troop::Archer, 10), (Troop::Sapper, 6), (Troop::Balloon, 3), (Troop::Wizard, 6), (Troop::Looter, 10), (Troop::Fighter, 10)]),
            2,
        ),
        ("sappers", army(&[(Troop::Sapper, 16), (Troop::Fighter, 24), (Troop::Wizard, 4)]), 4),
        ("trickle", army(&[(Troop::Fighter, 24), (Troop::Archer, 12)]), 90),
    ];
    let mut raids = 0;
    let mut walled = 0;
    let mut total = 0u64;
    for c in 0..CAMPAIGN.len() {
        let keep = CAMPAIGN[c].keep;
        let levels: Vec<u8> = TROOPS.iter().map(|t| t.top_with_hall(keep)).collect();
        let plan = campaign_plan(c, 0, 0);
        if plan.iter().any(|p| p.kind == Kind::Wall) {
            walled += 1;
        }
        for (k, (name, a, gap)) in armies.iter().enumerate() {
            // Untimed (a campaign level) and timed (a raid on the same
            // layout, scouting first), alternately.
            let b = if k % 2 == 0 {
                Battle::level(c, (0, 0), levels.clone(), a.clone()).with_spells(vec![3], vec![SPELL_TOP])
            } else {
                let mut b = Battle::on(&plan, a.clone(), 0).with_spells(vec![3], vec![SPELL_TOP]);
                b.troop_levels = levels.clone();
                b
            };
            total += u64::from(same(&format!("L{} {name}", c + 1), b, a, *gap));
            raids += 1;
        }
    }
    assert_eq!(raids, 168);
    assert!(walled >= 30, "most camps have walls ({walled})");
    println!("{raids} raids, {total} steps: cached and uncached byte-equal");
}
