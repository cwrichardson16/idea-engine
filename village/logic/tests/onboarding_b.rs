//! Onboarding slice B (ONBOARDING-SPEC B4, B8, C2 proof 2): the guided tour's
//! world pieces. The gift raid 3-stars Bandit Camp from anywhere on its edges;
//! `tut raid` runs once, only in the tour; the tap lock; `claimed` ends the
//! tour; the tour's ✓ selects what it placed; a tour job's end is announced.

use exact_game::*;
use village_logic::battle::*;
use village_logic::cloud::Cloud;
use village_logic::economy::*;
use village_logic::fight::Fight;
use village_logic::tut::{Tut, GIFT};
use village_logic::*;

fn new_sim() -> Sim<Village> {
    exact_game::sim_with_art!(Options::default()).unwrap()
}

fn net(sim: &mut Sim<Village>, line: &str) {
    sim.bind(
        &[Value::Number(7.0), Value::Bool(false), Value::Bool(false), Value::Number(1_795_850_000_000.0), Value::str(line)],
        None,
    )
    .unwrap();
    sim.run(100.0);
}

/// A new player's village after Play, with the tour on.
fn toured() -> Sim<Village> {
    let mut sim = new_sim();
    sim.viewport(844.0, 390.0);
    net(&mut sim, "");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.post("tut on");
    sim.run(100.0);
    sim
}

/// 45 s of battle ticks (30 a second).
const LIMIT: u32 = 45 * 30;

fn edge_tiles(b: &Battle) -> Vec<Vec<(i32, i32)>> {
    let last = GRID - 1;
    let sides: [Box<dyn Fn(i32) -> (i32, i32)>; 4] = [
        Box::new(|i| (i, 0)),
        Box::new(move |i| (i, last)),
        Box::new(|i| (0, i)),
        Box::new(move |i| (last, i)),
    ];
    sides
        .iter()
        .map(|f| (0..GRID).map(|i| f(i)).filter(|&(x, z)| b.can_deploy(Troop::Fighter, x, z).is_ok()).collect())
        .collect()
}

/// Runs one gift raid: `drops` (tick, x, z) in order, then steps to the end.
/// Returns (stars, ticks it took).
fn fight(drops: &[(u32, i32, i32)]) -> (u8, u32) {
    let mut b = Battle::level(0, (0, 0), vec![1; TROOPS.len()], GIFT.to_vec());
    let mut next = 0;
    let mut tick = 0u32;
    loop {
        while next < drops.len() && drops[next].0 <= tick {
            let (_, x, z) = drops[next];
            b.deploy(Troop::Fighter, x, z).unwrap_or_else(|e| panic!("drop on {x},{z}: {e}"));
            next += 1;
        }
        if (b.over && next >= drops.len()) || tick >= LIMIT * 2 {
            break;
        }
        b.step();
        tick += 1;
    }
    (b.stars(), tick)
}

/// C2 proof 2 (gates slice B's raid): the gift 3-stars Bandit Camp within
/// 45 s from every legal tile along every edge: all on one tile, spread
/// along that edge, and one a second on one tile.
#[test]
fn the_gift_three_stars_bandit_camp_from_every_edge_tile() {
    let n = GIFT.iter().sum::<u32>() as usize;
    assert_eq!(GIFT[0] as usize, n, "the gift is Spearmen only");
    let probe = Battle::level(0, (0, 0), vec![1; TROOPS.len()], GIFT.to_vec());
    let mut failures = Vec::new();
    let mut cases = 0;
    let mut slowest = 0;
    for side in edge_tiles(&probe) {
        assert!(side.len() >= n, "too few legal tiles on an edge");
        for (k, &(x, z)) in side.iter().enumerate() {
            let one: Vec<_> = (0..n).map(|_| (0, x, z)).collect();
            // Spread: n tiles along the edge, every third tile from here (wrapping).
            let spread: Vec<_> = (0..n).map(|i| {
                let (sx, sz) = side[(k + i * 3) % side.len()];
                (0, sx, sz)
            }).collect();
            let trickle: Vec<_> = (0..n).map(|i| (i as u32 * 30, x, z)).collect();
            for (name, drops) in [("one tile", one), ("spread", spread), ("one a second", trickle)] {
                cases += 1;
                let (stars, ticks) = fight(&drops);
                slowest = slowest.max(ticks);
                if stars < 3 || ticks > LIMIT {
                    failures.push(format!("{name} from {x},{z}: {stars} stars in {:.1} s", ticks as f32 / 30.0));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} of {cases} cases failed (gift {GIFT:?}): {:?}", failures.len(), &failures[..failures.len().min(12)]);
    println!("gift {GIFT:?}: {cases} cases, all 3 stars, slowest {:.1} s", slowest as f32 / 30.0);
}

#[test]
fn tut_raid_is_refused_when_the_tour_is_off() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.post("tut raid");
    sim.run(100.0);
    assert!(sim.world().resource::<Fight>().battle.is_none(), "a raid started with the tour off");
}

#[test]
fn tut_raid_runs_once_pays_the_camp_once_and_never_twice() {
    let mut sim = toured();
    let (g0, e0) = {
        let t = sim.world().resource::<Town>();
        (t.gold, t.elixir)
    };
    sim.post("tut raid");
    sim.run(100.0);
    {
        let f = sim.world().resource::<Fight>();
        let b = f.battle.as_ref().expect("the tour's raid did not start");
        assert_eq!(b.camp, 0);
        assert_eq!(b.reserve, GIFT.to_vec());
    }
    // A second `tut raid` while raiding is refused (the raid in hand stays).
    sim.post("tut raid");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Fight>().battle.as_ref().unwrap().reserve, GIFT.to_vec());
    // Drop the gift on one edge tile and let it run.
    for _ in 0..GIFT[0] {
        sim.post("tap 22 0");
        sim.run(40.0);
    }
    sim.run(50_000.0);
    let stars = sim.world().resource::<Fight>().result.as_ref().map(|r| r.stars).expect("no result");
    assert_eq!(stars, 3);
    sim.post("home");
    sim.run(200.0);
    {
        let t = sim.world().resource::<Town>();
        assert_eq!(t.stars[0], 3);
        assert!(t.gold >= g0 + 250 && t.gold <= g0 + 510, "gold {} from {g0}", t.gold);
        assert!(t.elixir >= e0 + 250 && t.elixir <= e0 + 510, "grain {} from {e0}", t.elixir);
        assert_eq!(t.army.iter().sum::<u32>(), 0, "the gift is not the village's army");
    }
    // Once won, `tut raid` is refused: no second loot.
    let gold = sim.world().resource::<Town>().gold;
    sim.post("tut raid");
    sim.run(100.0);
    assert!(sim.world().resource::<Fight>().battle.is_none(), "a second tour raid started");
    assert_eq!(sim.world().resource::<Town>().gold, gold);
}

#[test]
fn the_tap_lock_lets_only_the_target_answer() {
    let mut sim = toured();
    let keep = sim.world().resource::<Town>().buildings.iter().find(|b| b.kind == Kind::TownHall).map(|b| (b.id, b.x, b.z)).unwrap();
    let mint = sim.world().resource::<Town>().buildings.iter().find(|b| b.kind == Kind::GoldMine).map(|b| (b.id, b.x, b.z)).unwrap();
    // Locked to everything (a HUD step): no tap selects anything.
    sim.post("tut lock all");
    sim.post(format!("tap {} {}", keep.1 + 1, keep.2 + 1));
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().selected, 0, "a locked tap selected the Keep");
    // Locked to the Mint: the Keep is refused, the Mint answers.
    sim.post("tut lock goldmine");
    sim.post(format!("tap {} {}", keep.1 + 1, keep.2 + 1));
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().selected, 0, "the Keep answered a Mint lock");
    sim.post(format!("tap {} {}", mint.1, mint.2));
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().selected, mint.0, "the Mint did not answer its lock");
    // Unlocked: the Keep answers again.
    sim.post("tut lock none");
    sim.post(format!("tap {} {}", keep.1 + 1, keep.2 + 1));
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().selected, keep.0);
    // The tour off: any lock left behind no longer applies.
    sim.post("tut lock all");
    sim.post("tut off");
    sim.post(format!("tap {} {}", mint.1, mint.2));
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().selected, mint.0);
}

#[test]
fn the_tours_ballista_lifts_beside_the_keep_is_selected_when_placed_and_announced_when_done() {
    let mut sim = toured();
    sim.post("tut spot 25 21");
    sim.post("tut lock place");
    sim.post("buy cannon");
    sim.run(100.0);
    {
        let ui = sim.world().resource::<Ui>();
        assert_eq!(ui.placing, "cannon");
        assert_eq!((ui.ghost_x, ui.ghost_z), (25, 21), "the Ballista did not lift on its preset tile");
    }
    // ✗ is refused while the tour locks the ✓ step, and a tap doesn't move the ghost.
    sim.post("cancel");
    sim.post("tap 5 5");
    sim.run(100.0);
    {
        let ui = sim.world().resource::<Ui>();
        assert_eq!(ui.placing, "cannon", "✗ cancelled the tour's Ballista");
        assert_eq!((ui.ghost_x, ui.ghost_z), (25, 21));
    }
    let gold = sim.world().resource::<Town>().gold;
    sim.post("place");
    sim.run(100.0);
    let id = {
        let w = sim.world();
        let t = w.resource::<Town>();
        let b = t.buildings.iter().find(|b| b.kind == Kind::Cannon).expect("no Ballista");
        assert!(b.busy());
        assert_eq!(t.gold, gold - 250);
        assert_eq!(w.resource::<Ui>().selected, b.id, "the tour's ✓ must select what it placed");
        b.id
    };
    assert_eq!(sim.world().resource::<Tut>().busy.len(), 1);
    sim.take_messages();
    let gems = sim.world().resource::<Town>().gems;
    sim.post(format!("finish {id}"));
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Town>().gems, gems - 1, "a tour Finish costs 1 Crown");
    let said = sim.take_messages();
    assert!(said.iter().any(|m| m == "tut done cannon"), "no `tut done cannon`: {said:?}");
    let h = hud(sim.world(), now_ms(sim.world()), String::new());
    assert_eq!(h.tut.ballista, 2);
    assert!(h.tut.on);
}

#[test]
fn without_the_tour_placing_selects_nothing_as_before() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.post("buy cannon");
    sim.run(100.0);
    sim.post("place");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Ui>().selected, 0);
}

#[test]
fn a_claimed_restore_code_ends_the_tour() {
    let mut sim = toured();
    sim.post("tut lock all");
    sim.run(100.0);
    assert!(sim.world().resource::<Tut>().active);
    // Wait for the new account's join to settle, then claim a code.
    sim.post("restore ABCD2345");
    for _ in 0..40 {
        sim.run(100.0);
        let a = sim.world().resource::<Cloud>().ask.clone();
        if a.contains("\tclaim\t") {
            let id = a.split('\t').next().unwrap().to_string();
            net(&mut sim, &format!("{id}\tok\tme@players.invalid\tpw"));
            break;
        }
        if let Some(id) = a.split('\t').next().filter(|s| !s.is_empty()).map(str::to_string) {
            net(&mut sim, &format!("{id}\terror\tbusy"));
        }
    }
    let said = sim.take_messages();
    assert!(said.iter().any(|m| m == "claimed"), "no claim went through: {said:?}");
    let t = sim.world().resource::<Tut>();
    assert!(!t.active && t.lock.is_empty(), "`claimed` must end the tour");
}

#[test]
fn tut_messages_are_not_player_actions() {
    let mut sim = toured();
    sim.post("tut lock all");
    sim.post("tut focus cannon");
    sim.run(100.0);
    assert!(!sim.world().resource::<Ui>().actions.iter().any(|a| a == "tut"));
}

#[test]
fn the_taunt_runs_and_ends_by_itself_leaving_the_village_untouched() {
    let mut sim = toured();
    let before = sim.world().resource::<Town>().encode();
    sim.post("tut taunt");
    sim.run(1_500.0);
    assert_eq!(sim.world().resource::<Tut>().thieves.len(), 3, "three thieves");
    assert!(hud(sim.world(), now_ms(sim.world()), String::new()).tut.taunt);
    sim.run(7_000.0);
    assert!(sim.world().resource::<Tut>().thieves.is_empty());
    assert_eq!(sim.world().resource::<Tut>().taunt_from, 0);
    // Only the clocks move (the Keep's trickle): no building, army or star changes.
    let after = sim.world().resource::<Town>().encode();
    let shape = |s: &str| s.split('#').skip(1).collect::<Vec<_>>().join("#");
    assert_eq!(shape(&before), shape(&after));
}

#[test]
fn slice_b_keeps_the_save_contract_at_23() {
    assert_eq!(SAVE_CONTRACT, 23);
}
