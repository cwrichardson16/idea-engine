//! S0 measurement: builds worst-case 3-minute raids on Keep 8 layouts with
//! a full Keep 8 army at its top levels, times the native replay and writes
//! each raid's JSON (and the native verdict) to `<out dir>` for the wasm
//! hosts to replay. `cargo run --release --example worst -- <out dir>`.

use std::time::Instant;
use village_logic::battle::{campaign_plan, Battle, Plan, CAMPAIGN};
use village_logic::economy::{Kind, Troop, GRID, SPELLS, SPELL_TOP, TROOPS};
use village_logic::referee::{replay, start, Act, Drop, Raid};
use village_referee::{outcome_to_json, raid_to_json, replay_json};

/// Housing and spell space of a maxed Keep 8.
fn keep8_space() -> (u32, u32) {
    let camp = Kind::ArmyCamp;
    let chapel = Kind::Chapel;
    (
        (camp.max_count(8) as u32) * camp.housing(camp.max_level_at(8)),
        (chapel.max_count(8) as u32) * chapel.spell_space(chapel.max_level_at(8)),
    )
}

/// Border tiles a troop may land on in `plan`, walking round the map.
fn border(plan: &[Plan]) -> Vec<(i32, i32)> {
    let probe = Battle::on(plan, vec![1; TROOPS.len()], 0);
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
    ring.into_iter().filter(|&(x, z)| probe.can_deploy(Troop::Fighter, x, z).is_ok()).collect()
}

/// A raid on `plan` with `army` (counts per TROOPS index), every troop
/// dropped round the border, one every `gap` steps from step 0, and every
/// spell cast on the middle in the first seconds.
fn raid(plan: Vec<Plan>, army: Vec<u32>, gap: u32) -> Raid {
    let ring = border(&plan);
    let (_, spell_space) = keep8_space();
    let spells = vec![spell_space / SPELLS[0].housing()];
    let mut drops = Vec::new();
    let mut n = 0u32;
    for (i, &count) in army.iter().enumerate() {
        for _ in 0..count {
            let (x, z) = ring[(n as usize * 7) % ring.len()];
            drops.push(Drop { at: n * gap, act: Act::Troop(TROOPS[i], x, z) });
            n += 1;
        }
    }
    for k in 0..spells[0] {
        drops.push(Drop { at: 30 + k * 15, act: Act::Spell(SPELLS[0], 20 + (k as i32 % 3), 20) });
    }
    drops.sort_by_key(|d| d.at);
    Raid {
        plan,
        looted: 0,
        army,
        troop_levels: TROOPS.iter().map(|t| t.top_with_hall(8)).collect(),
        spells,
        spell_levels: vec![SPELL_TOP],
        untimed: false,
        camp: 0,
        drops,
    }
}

fn army_of(housing: u32, mix: &[(Troop, u32)]) -> Vec<u32> {
    // Fill `housing` by the weights in `mix`.
    let mut army = vec![0u32; TROOPS.len()];
    let total: u32 = mix.iter().map(|(_, w)| w).sum();
    let mut used = 0;
    for &(t, w) in mix {
        let room = housing * w / total;
        let n = room / t.housing();
        army[t.index()] += n;
        used += n * t.housing();
    }
    army[Troop::Fighter.index()] += housing - used;
    army
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "worst".into());
    std::fs::create_dir_all(&out).unwrap();
    let (housing, spell_space) = keep8_space();
    println!("Keep 8 army: {housing} housing, {spell_space} spell space");
    let keep8: Vec<usize> = (0..CAMPAIGN.len()).filter(|&i| CAMPAIGN[i].keep == 8).collect();
    let weak = |mut p: Vec<Plan>| {
        // Defences at level 1 and no traps: troops live longest (more work).
        for b in &mut p {
            if b.kind.is_defense() {
                b.level = 1;
            }
        }
        p.retain(|b| !b.kind.is_trap());
        p
    };
    let all = |t: Troop| army_of(housing, &[(t, 1)]);
    let mixed = army_of(housing, &[(Troop::Brute, 3), (Troop::Wizard, 3), (Troop::Archer, 2), (Troop::Sapper, 1), (Troop::Balloon, 1), (Troop::Fighter, 2)]);
    let mut cases: Vec<(String, Raid)> = Vec::new();
    for &c in &keep8 {
        let plan = campaign_plan(c, 0, 0);
        cases.push((format!("L{}-fighters-rush", c + 1), raid(plan.clone(), all(Troop::Fighter), 1)));
        cases.push((format!("L{}-archers-rush", c + 1), raid(plan.clone(), all(Troop::Archer), 1)));
        cases.push((format!("L{}-mixed-rush", c + 1), raid(plan.clone(), mixed.clone(), 2)));
        cases.push((format!("L{}-fighters-trickle", c + 1), raid(plan.clone(), all(Troop::Fighter), 5400 / housing)));
        cases.push((format!("L{}-weak-fighters", c + 1), raid(weak(plan.clone()), all(Troop::Fighter), 1)));
        cases.push((format!("L{}-weak-mixed", c + 1), raid(weak(plan.clone()), mixed.clone(), 2)));
    }
    let mut worst = (0f64, String::new());
    let mut index = Vec::new();
    for (name, r) in &cases {
        let b0 = start(r);
        assert!(!b0.untimed);
        // Warm once, then take the best of 5 (the CPU the work needs).
        let (_, o) = replay(r);
        let mut best = f64::MAX;
        for _ in 0..5 {
            let t = Instant::now();
            let (_, o2) = replay(r);
            best = best.min(t.elapsed().as_secs_f64() * 1000.0);
            assert_eq!(o, o2, "deterministic");
        }
        let json = raid_to_json(r);
        let t = Instant::now();
        let via_json = replay_json(&json);
        let json_ms = t.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(via_json, outcome_to_json(&o), "the JSON door gives the same verdict");
        println!(
            "{name:28} units {:3} plan {:3} steps {:4} {}% {}* refused {:2}  native {best:7.2} ms (json door {json_ms:7.2} ms)",
            r.army.iter().sum::<u32>(),
            r.plan.len(),
            o.steps,
            o.percent,
            o.stars,
            o.refused
        );
        if best > worst.0 {
            worst = (best, name.clone());
        }
        std::fs::write(format!("{out}/{name}.json"), &json).unwrap();
        index.push(format!("{{\"name\":\"{name}\",\"native_ms\":{best:.3},\"expect\":{}}}", outcome_to_json(&o)));
    }
    std::fs::write(format!("{out}/index.json"), format!("[{}]", index.join(","))).unwrap();
    println!("worst native: {:.2} ms ({})", worst.0, worst.1);
}
