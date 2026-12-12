//! The Footman's feet (owner, after the footman release): drawn at 1.6 his Run
//! clip, timed for a 0.9 scale at walk rate 1.2, swept his feet about 1.78× faster
//! than he moved. His clip now plays at 1.2 × 0.9 / scale (the ART chat's rule);
//! every other troop's walk is untouched. Drawing only.
use village_logic::economy::{Troop, TROOPS};
use village_logic::fight::{troop_look, walk_rate, FOOTMAN_MODEL, FOOTMAN_RUN_SCALE};

#[test]
fn the_footman_runs_at_his_own_rate_and_no_other_troop_changes() {
    let (model, scale, clips) = troop_look(Troop::Fighter);
    assert_eq!(model, FOOTMAN_MODEL);
    assert_eq!(clips[1], "Run");
    let rate = walk_rate(model, scale);
    assert!((rate - 1.2 * FOOTMAN_RUN_SCALE / scale).abs() < 1e-6);
    let drawn = 1.6 * village_logic::fight::PHONE_READ;
    assert!((rate - 1.2 * FOOTMAN_RUN_SCALE / drawn).abs() < 1e-3, "at scale {drawn} the Run plays slower, got {rate}");
    // Ground swept per second by his feet, against the old 1.2 rate: 1.2 / 0.675 ≈ 1.78 too fast before.
    assert!((1.2 / rate - drawn / FOOTMAN_RUN_SCALE).abs() < 1e-3);
    for t in TROOPS.iter().copied().filter(|&t| t != Troop::Fighter) {
        let (m, s, _) = troop_look(t);
        assert_eq!(walk_rate(m, s), 1.2, "{t:?}'s walk changed");
    }
}
