//! The chunky-toy look pass: kit models stay small, a wide phone frames a new
//! village closer, daylight is warm, and `demo fullbase` shows a full base
//! without becoming the default start or writing a save.
use exact_game::*;
use std::path::PathBuf;
use village_logic::economy::{Kind, Town, Troop, TROOPS};
use village_logic::*;

fn village() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn kit_models_are_small_and_load() {
    let dir = village().join("art/kit");
    let mut n = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("glb") {
            continue;
        }
        let bytes = std::fs::metadata(&path).unwrap().len();
        assert!(bytes < 150_000, "{} is {bytes} bytes", path.display());
        n += 1;
    }
    assert!(n >= 15, "the kit is missing models ({n})");
    let sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    let names: Vec<&str> = sim.presentation_models().map(|(name, _)| name).collect();
    for model in ["kit_keep_1.model", "kit_tower_1.model", "kit_cannon_1.model", "kit_wall_run.model", "kit_hut.model"] {
        assert!(names.contains(&model), "{model} did not bake");
    }
    let env = sim.world().resource::<Environment>();
    assert!(env.exposure > 1.0, "daylight exposure {}", env.exposure);
}

#[test]
fn a_new_game_stays_new_until_the_full_base_preview() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(30.0);
    assert_eq!(sim.world().resource::<Town>().buildings.len(), 4, "the starter village");
    assert!(!sim.world().resource::<FullBaseDemo>().on);
    sim.world_mut().resource_mut::<Ui>().loaded = true;
    command(sim.world_mut(), "demo fullbase");
    sim.run(40.0);
    let w = sim.world();
    let town = w.resource::<Town>();
    assert!(town.buildings.iter().filter(|b| b.kind == Kind::Wall).count() > 20, "a walled base");
    assert!(town.buildings.iter().any(|b| b.kind == Kind::TownHall && b.level >= 7));
    assert!(town.buildings.iter().any(|b| b.kind == Kind::ArcherTower));
    assert!(town.buildings.iter().any(|b| b.kind == Kind::Cannon));
    let demo = w.resource::<FullBaseDemo>();
    assert!(demo.on);
    assert_eq!(demo.units.len(), TROOPS.len() + 1, "the hero and every troop");
    assert!(demo.hero.is_some());
    assert!(w.resource::<Shown>().last_save.is_empty(), "the preview must not save");
    let (_, scale, _) = fight::troop_look(Troop::Fighter);
    assert!((scale - 1.6 * fight::PHONE_READ).abs() < 1e-4);
}
