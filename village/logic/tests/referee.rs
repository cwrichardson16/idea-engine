//! MULTIPLAYER-SPEC slice S0: the referee's replay (`referee::replay`, from
//! the layout, army and timed drop log alone) ends in exactly the battle the
//! game played through its world (taps handled as commands, `fight::step`
//! on the 30 Hz tick), for three recorded raids.
use exact_game::*;
use village_logic::battle::*;
use village_logic::economy::*;
use village_logic::referee::{self, Act, Drop, Raid};
use village_logic::*;

const STARS3: &str = "3,3,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0";
const LOOT0: &str = "0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0";

/// spells.rs's Keep 5 village with `army` trained, levels 1 to 3 won and
/// `spells` (the spells section).
fn keep5(army: &str, spells: &str) -> String {
    format!(
        "3000,90000,500,0,9;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0;7,18,1,14,24,0,0,0,0;8,15,3,2,2,0,0,0,0#{army},0##{STARS3}#{LOOT0}#0,0,0,0,0,0,0,0,0,0#17,0###1,1,1,1,1,1,1#{spells}"
    )
}

fn battle(sim: &Sim<Village>) -> Battle {
    sim.world().resource::<fight::Fight>().battle.clone().expect("a raid")
}

/// One tap of the recording: `troop` is a `TROOPS` index, or from
/// `TROOPS.len()` on a spell; None surrenders. `wait` ms pass after it.
struct Tap {
    troop: Option<usize>,
    x: i32,
    z: i32,
    wait: f64,
}
fn tap(troop: usize, x: i32, z: i32, wait: f64) -> Tap {
    Tap { troop: Some(troop), x, z, wait }
}

/// Plays a raid on `camp` through the world, recording each tap with the
/// steps the battle had run when it was handled; then replays the
/// recording through the referee and checks both end the same.
fn record_and_replay(save: &str, camp: usize, taps: &[Tap]) -> referee::Outcome {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.post(format!("load 9000 v2|5000|{save}@9000"));
    sim.run(100.0);
    assert!(!sim.world().resource::<Ui>().load_failed);
    sim.post(format!("attack {camp}"));
    sim.run(40.0);
    // The army as the raid began (nothing dropped yet).
    let start = battle(&sim);
    assert_eq!(start.deployed, 0);
    let mut drops = Vec::new();
    for t in taps {
        // Taps are handled before `fight::step` in the next tick, so the
        // battle has run exactly the steps it shows now.
        let b = battle(&sim);
        let at = b.scout + b.tick;
        let act = match t.troop {
            None => {
                sim.post("surrender");
                Act::Surrender
            }
            Some(i) => {
                sim.post(format!("troop {i}"));
                sim.post(format!("tap {} {}", t.x, t.z));
                match TROOPS.get(i) {
                    Some(&tr) => Act::Troop(tr, t.x, t.z),
                    None => Act::Spell(SPELLS[i - TROOPS.len()], t.x, t.z),
                }
            }
        };
        drops.push(Drop { at, act });
        sim.run(t.wait);
    }
    // Let the world finish the raid (an untimed level ends at 100% or wiped).
    for _ in 0..400 {
        if battle(&sim).over {
            break;
        }
        sim.run(1000.0);
    }
    let live = battle(&sim);
    assert!(live.over, "the raid ended in the world");

    // The referee's inputs: what the server holds (layout, the attacker's
    // army and levels) and the drop log, nothing from the played battle.
    let raid = Raid {
        plan: campaign_plan(camp, 0, 0),
        looted: 0,
        army: start.reserve.clone(),
        troop_levels: start.troop_levels.clone(),
        spells: start.spells.clone(),
        spell_levels: start.spell_levels.clone(),
        untimed: true,
        camp: camp as u32,
        drops,
    };
    let s0 = referee::start(&raid);
    let layout = |b: &Battle| b.targets.iter().map(|t| (t.kind, t.level, t.x, t.z, t.max_hp, t.gold, t.elixir)).collect::<Vec<_>>();
    assert_eq!((layout(&s0), &s0.reserve, s0.untimed, s0.camp), (layout(&start), &start.reserve, start.untimed, start.camp));
    let (replayed, out) = referee::replay(&raid);
    assert_eq!(replayed, live, "the referee's battle ends exactly as the game's");
    assert_eq!(out, referee::outcome(&live, out.steps, out.refused));
    assert_eq!((out.percent, out.stars), (live.percent(), live.stars()));
    out
}

#[test]
fn a_raid_with_every_troop_and_two_thunderbolts_replays_the_same() {
    let spell = TROOPS.len();
    let taps = [
        tap(0, 0, 10, 100.0),
        tap(1, 0, 12, 100.0),
        tap(2, 1, 30, 300.0),
        tap(3, 43, 20, 100.0),
        tap(4, 2, 2, 100.0),
        tap(5, 20, 43, 500.0),
        tap(6, 43, 43, 200.0),
        tap(spell, 22, 21, 1000.0),
        tap(spell, 18, 18, 100.0),
    ];
    let out = record_and_replay(&keep5("1,1,1,1,1,1,1", "2;0;;1"), 3, &taps);
    println!("raid 1: {out:?}");
}

#[test]
fn a_wizard_raid_with_a_refused_drop_replays_the_same() {
    // Four Wizards one by one, one tapped on the Keep itself (refused).
    let taps = [tap(6, 0, 0, 2000.0), tap(6, 22, 21, 100.0), tap(6, 43, 0, 4000.0), tap(6, 0, 43, 100.0), tap(6, 43, 43, 100.0)];
    let out = record_and_replay(&keep5("0,0,0,0,0,0,4", "0;0;;1"), 3, &taps);
    assert!(out.refused >= 1, "{out:?}");
    println!("raid 2: {out:?}");
}

#[test]
fn a_surrendered_raid_replays_the_same() {
    // Every troop in, then End Battle 40 s later with the camp half standing.
    let taps = [
        tap(0, 0, 10, 100.0),
        tap(1, 0, 12, 100.0),
        tap(2, 1, 30, 100.0),
        tap(3, 43, 20, 100.0),
        tap(4, 2, 2, 100.0),
        tap(5, 20, 43, 100.0),
        tap(6, 43, 43, 40000.0),
        Tap { troop: None, x: 0, z: 0, wait: 100.0 },
    ];
    let out = record_and_replay(&keep5("1,1,1,1,1,1,1", "0;0;;1"), 3, &taps);
    assert!(out.destroyed > 0 && out.stars < 3, "{out:?}");
    println!("raid 3: {out:?}");
}

#[test]
fn a_raid_dropped_only_in_the_strip_round_the_plot_replays_the_same() {
    // Drop strip (owner 12-10): every troop and both spells land 1 to 3 tiles
    // off the plot, on all four sides and a corner; none is refused.
    let spell = TROOPS.len();
    let taps = [
        tap(0, -1, 10, 100.0),
        tap(1, -3, 12, 100.0),
        tap(2, 21, -2, 300.0),
        tap(3, GRID + 2, 20, 100.0),
        tap(4, GRID, 30, 100.0),
        tap(5, 20, GRID + 1, 500.0),
        tap(6, -3, -3, 200.0),
        tap(spell, GRID + 2, 21, 1000.0),
        tap(spell, -2, 18, 100.0),
    ];
    let out = record_and_replay(&keep5("1,1,1,1,1,1,1", "2;0;;1"), 3, &taps);
    assert_eq!(out.refused, 0, "{out:?}");
    assert!(out.destroyed > 0, "{out:?}");
    println!("strip raid: {out:?}");
}
