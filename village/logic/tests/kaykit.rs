//! The KayKit trial (KAYKIT-PLAN.md): off unless the page asks (`?art=kaykit`
//! sends `art kaykit`), never in a release; on, the converted kinds, walls,
//! trees and rocks draw KayKit models, villagers walk round the Keep, and
//! the trial's characters carry the clips the game plays.
use exact_game::*;
use village_logic::economy::*;
use village_logic::*;

fn meshes(w: &World) -> Vec<String> {
    w.entities()
        .filter_map(|e| match w.get::<Mesh>(e).as_deref() {
            Some(Mesh::Asset(n)) => Some(n.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn off_by_default_and_never_in_a_release() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(500.0);
    assert!(!kaykit::on(sim.world()));
    assert!(!meshes(sim.world()).iter().any(|n| n.starts_with("kk_")), "nothing KayKit drawn while off");
    assert!(!dev_allowed(true, true), "a release build ignores `art kaykit`");
    assert!(!Village::STREAMED.is_empty());
    for m in kaykit::MODELS {
        assert!(!MODELS.contains(m), "{m} must not be in the release stream list");
        assert!(DEV_STREAMED.contains(m), "{m} streams in dev");
    }
    for m in kaykit::ANIMATED {
        assert!(!ANIMATED.contains(m) && DEV_ANIMATED.contains(m), "{m}: dev ASSETS only");
    }
}

#[test]
fn on_it_draws_kaykit_buildings_scenery_and_villagers_and_off_again_restores() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(500.0);
    let before = meshes(sim.world());
    sim.post("art kaykit");
    sim.run(500.0);
    let w = sim.world();
    assert!(kaykit::on(w));
    let on = meshes(w);
    assert!(on.iter().any(|n| n.starts_with("kk_keep_")), "the Keep is KayKit: {on:?}");
    assert!(on.iter().any(|n| n.starts_with("kk_tree_")), "trees swapped");
    assert!(!on.iter().any(|n| n == "tree_1.model" || n == "tree_2.model" || n == "tree_3.model"), "no set tree left");
    for (m, ..) in kaykit::FOLK {
        assert!(on.iter().any(|n| n == m), "villager {m} walks");
    }
    // Every KayKit name drawn is one the game streams or declares.
    for n in on.iter().filter(|n| n.starts_with("kk_")) {
        assert!(Village::STREAMED.contains(&n.as_str()) || Village::ASSETS.contains(&n.as_str()), "{n} undeclared");
    }
    sim.post("art paint");
    sim.run(500.0);
    let mut after = meshes(sim.world());
    let mut before = before;
    after.sort();
    before.sort();
    assert_eq!(after, before, "off again: exactly main's look");
}

#[test]
fn converted_kinds_fill_their_footprint() {
    for kind in [Kind::TownHall, Kind::ElixirCollector, Kind::GoldMine, Kind::GoldStorage, Kind::Barracks, Kind::ArcherTower] {
        for level in 1..=kind.max_level() {
            let (name, _, _, k) = kaykit::building(kind, level, false).unwrap();
            let (red, ..) = kaykit::building(kind, level, true).unwrap();
            assert!(kaykit::MODELS.contains(&name) && kaykit::MODELS.contains(&red), "{name} / {red}");
            assert!(red.ends_with("_red.model"), "a raid camp is red: {red}");
            assert!(k > 0.5 && k < 3.0, "{name} scale {k}");
        }
    }
    assert_eq!(kaykit::building(Kind::Cannon, 1, false), None, "the Ballista stays as it is");
    assert_ne!(kaykit::building(Kind::TownHall, 1, false), kaykit::building(Kind::TownHall, 2, false), "Keep 1 and 2 differ");
    assert_ne!(kaykit::building(Kind::TownHall, 2, false), kaykit::building(Kind::TownHall, 3, false), "Keep 2 and 3 differ");
}

#[test]
fn the_trial_characters_have_the_clips_the_game_plays() {
    let sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    for &name in kaykit::ANIMATED {
        let (_, m) = sim.presentation_models().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("{name} loads before setup"));
        let mut clips: Vec<&str> = m.clips.iter().map(|c| c.name.as_str()).collect();
        clips.sort();
        let mut want = KNIGHT_CLIPS.to_vec();
        want.sort();
        assert_eq!(clips, want, "{name}");
    }
}

#[test]
fn the_roost_wander_is_unchanged_by_the_shared_helper() {
    // area() is area_near(Roost, REACH): the Dragon Knight's tiles stay his.
    let mut t = Town::bare();
    for _ in 1..4 {
        t.dev_town_hall(0);
    }
    t.gold = 20_000.min(t.caps().0);
    let (x, z) = t.free_spot(Kind::Roost).unwrap();
    t.place(Kind::Roost, x, z, 0).unwrap();
    assert_eq!(roost::area(&t), roost::area_near(&t, Kind::Roost, roost::REACH));
    assert!(!roost::area_near(&t, Kind::TownHall, kaykit::FOLK_REACH).is_empty(), "free tiles round the Keep");
}
