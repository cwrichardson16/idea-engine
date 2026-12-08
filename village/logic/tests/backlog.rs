//! Small fixes after the Keep 2-5 pack (STATE 12-02, camp walls run): the
//! training count, a locked troop's count, no Muster Ground, the last spell,
//! loot that storage had no room for.
use exact_game::*;
use village_logic::economy::*;
use village_logic::*;

const STARS3: &str = "3,3,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0";
const LOOT0: &str = "0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0";

/// tests/spells.rs's Keep 5 village (Barracks 7, a Chapel, a Scholar's
/// Hall) with `army` trained, levels 1 to 3 won and `spells`.
fn keep5(army: &str, spells: &str) -> String {
    format!(
        "3000,90000,500,0,9;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0;7,18,1,14,24,0,0,0,0;8,15,3,2,2,0,0,0,0#{army},0##{STARS3}#{LOOT0}#0,0,0,0,0,0,0,0,0,0#17,0###1,1,1,1,1,1,1#{spells}"
    )
}

fn loaded(save: &str) -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.post(format!("load 9000 v2|5000|{save}@9000"));
    sim.run(100.0);
    assert!(!sim.world().resource::<Ui>().load_failed, "the save loads");
    sim
}

fn hud_of(sim: &Sim<Village>) -> Hud {
    let w = sim.world();
    hud(w, now_ms(w), String::new())
}

#[test]
fn the_training_count_is_troops_not_spaces() {
    let mut sim = loaded(&keep5("0,0,0,0,0,0,0", "0;0;;1"));
    // Two Wizards take 4 spaces each: "(2 training)", not 8.
    sim.post("train wizard");
    sim.post("train wizard");
    sim.run(100.0);
    let h = hud_of(&sim);
    assert_eq!(h.queue.len(), 2, "{:?}", h.army.iter().map(|r| r.reason.clone()).collect::<Vec<_>>());
    assert_eq!(h.army_training, 2);
}

#[test]
fn a_locked_troop_an_old_save_holds_keeps_its_count() {
    // An old save: a Lancer trained, the Barracks at level 2 (Lancers need 3).
    let save = keep5("0,0,1,0,0,0,0", "0;0;;1").replacen("2,6,7,7,7", "2,6,2,7,7", 1);
    let sim = loaded(&save);
    let h = hud_of(&sim);
    let row = h.army.iter().find(|r| r.key == "brute").cloned().unwrap();
    assert!(row.locked, "greyed: the Barracks is below level 3");
    assert_eq!(row.count, 1, "the count it holds is still shown");
}

#[test]
fn no_muster_ground_says_build_one_not_full() {
    let mut t = Town::decode(&keep5("0,0,0,0,0,0,0", "0;0;;1")).unwrap();
    assert_eq!(t.can_train(Troop::Fighter), Ok(()));
    t.buildings.retain(|b| b.kind != Kind::ArmyCamp);
    assert_eq!(t.housing_cap(), 0);
    assert_eq!(t.can_train(Troop::Fighter), Err("Build a Muster Ground".into()));
}

#[test]
fn after_the_last_spell_a_stray_tap_drops_nothing() {
    let mut sim = loaded(&keep5("0,0,0,0,0,0,4", "2;0;;1"));
    sim.post("attack 3");
    sim.run(100.0);
    let spell = TROOPS.len();
    sim.post(format!("troop {spell}"));
    sim.post("tap 22 21");
    sim.post("tap 22 21");
    sim.run(100.0);
    let h = hud_of(&sim);
    assert_eq!(h.raid_cast, 2, "both spells cast");
    let sel: Vec<_> = h.deploy.iter().filter(|d| d.selected).cloned().collect();
    assert_eq!(sel.len(), 1);
    assert!(sel[0].spell && sel[0].count == 0, "the spent spell stays picked, greyed: {sel:?}");
    // A third tap (on the map's edge, where a troop could drop): nothing happens.
    sim.post("tap 0 10");
    sim.run(100.0);
    let b = sim.world().resource::<fight::Fight>().battle.clone().unwrap();
    assert!(b.units.is_empty(), "no troop dropped");
    assert_eq!(b.reserve[Troop::Wizard.index()], 4);
    // Picking a troop drops it as before.
    sim.post(format!("troop {}", Troop::Wizard.index()));
    sim.post("tap 0 10");
    sim.run(100.0);
    let b = sim.world().resource::<fight::Fight>().battle.clone().unwrap();
    assert_eq!(b.units.len(), 1);
}

#[test]
fn a_result_with_full_storage_says_so() {
    // Grain at its cap: the camp's grain has nowhere to go.
    let save = keep5("0,0,0,0,0,0,4", "0;0;;1");
    let cap = Town::decode(&save).unwrap().caps().1;
    let save = save.replacen("3000,90000,", &format!("3000,{cap},"), 1);
    let mut sim = loaded(&save);
    sim.post("attack 0");
    sim.run(100.0);
    sim.post(format!("troop {}", Troop::Wizard.index()));
    for _ in 0..4 {
        sim.post("tap 0 22");
    }
    for _ in 0..200 {
        sim.run(1000.0);
        if hud_of(&sim).has_result {
            break;
        }
    }
    let h = hud_of(&sim);
    assert!(h.has_result);
    assert!(h.result_stars > 0, "the raid won something");
    assert_eq!(h.result_elixir, 0, "no room for grain");
    assert!(h.result_gold > 0, "gold had room");
    assert!(h.result_capped, "the result says storage was full");
    assert!(h.result_lost_elixir > 0 && h.result_lost_gold == 0, "it says how much grain didn't fit");
    // A raid with room says nothing.
    let mut sim = loaded(&keep5("0,0,0,0,0,0,4", "0;0;;1"));
    sim.post("attack 0");
    sim.run(100.0);
    sim.post(format!("troop {}", Troop::Wizard.index()));
    for _ in 0..4 {
        sim.post("tap 0 22");
    }
    for _ in 0..200 {
        sim.run(1000.0);
        if hud_of(&sim).has_result {
            break;
        }
    }
    let h = hud_of(&sim);
    assert!(h.has_result && h.result_elixir > 0 && !h.result_capped);
    assert_eq!((h.result_lost_gold, h.result_lost_elixir), (0, 0));
}
