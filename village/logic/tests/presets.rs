//! Ready-made layouts (owner 12-10): the Layouts window's styles lay out a
//! player's own village with `basegen` (layout.rs `Plan::preset`), open it in
//! edit mode, and change the village only on Save.
use exact_game::*;
use village_logic::basegen::{self, TEMPLATES};
use village_logic::bots::{bots, dev_village};
use village_logic::economy::*;
use village_logic::edit::{Edit, Preview};
use village_logic::layout::*;
use village_logic::*;

/// A bot's whole village at `keep`, as a player's town.
fn village(keep: u8) -> Town {
    let mut t = Town::new();
    dev_village(&mut t, keep, 0);
    assert!(t.valid(), "keep {keep} village is valid");
    assert_eq!(t.town_hall_level(), keep);
    t
}

/// The small village layout.rs's tests use: the Keep, a Roost, a trap, two walls of different levels.
fn small() -> Town {
    let mut t = Town::new();
    t.buildings[0].level = 5;
    for (kind, x, z, level) in [(Kind::Roost, 30, 30, 1), (Kind::Bomb, 5, 5, 1), (Kind::Wall, 10, 30, 1), (Kind::Wall, 11, 30, 2)] {
        let id = t.next_id;
        t.next_id += 1;
        t.buildings.push(Building { id, kind, level, x, z, ..Building::default() });
    }
    assert!(t.valid());
    t
}

/// Everything about a building but where it stands.
fn not_places(t: &Town) -> Vec<(u32, Kind, u8, u64, u64)> {
    t.buildings.iter().map(|b| (b.id, b.kind, b.level, b.done_at, b.banked_milli)).collect()
}

#[test]
fn every_style_places_every_piece_once_and_save_keeps_the_village_valid() {
    for t in [small(), Town::new(), village(3), village(7)] {
        let keep = t.town_hall_level();
        for style in TEMPLATES {
            for seed in 0..3 {
                let home = Plan::home(&t);
                let spots = home.preset(style, seed).unwrap_or_else(|| panic!("keep {keep} {style:?} seed {seed}: no layout"));
                // Every piece exactly once.
                let mut ids: Vec<u32> = spots.iter().map(|s| s.0).collect();
                ids.sort_unstable();
                let mut want: Vec<u32> = t.buildings.iter().map(|b| b.id).collect();
                want.sort_unstable();
                assert_eq!(ids, want, "keep {keep} {style:?}: each piece once");
                // The same answer every time (determinism).
                assert_eq!(Plan::home(&t).preset(style, seed), Some(spots.clone()));
                let mut plan = Plan::home(&t);
                plan.arrange(&spots).unwrap();
                assert!(plan.complete() && plan.dirty());
                assert_eq!(plan.check(&t), Ok(()));
                let mut after = t.clone();
                plan.apply(&mut after).unwrap();
                assert!(after.valid(), "keep {keep} {style:?} seed {seed}: valid after Save");
                assert_eq!(not_places(&after), not_places(&t), "only places change (levels too)");
                // A Clash-like base: nothing droppable inside the walls.
                let battle: Vec<village_logic::battle::Plan> = after
                    .buildings
                    .iter()
                    .map(|b| village_logic::battle::Plan { kind: b.kind, level: b.level, x: b.x, z: b.z, gold: 0, elixir: 0 })
                    .collect();
                assert_eq!(basegen::drop_holes(&battle), 0, "keep {keep} {style:?}");
                // The strongest walls stand nearest the Keep.
                let k = after.buildings.iter().find(|b| b.kind == Kind::TownHall).unwrap();
                let (kx, kz) = (2 * k.x + 4, 2 * k.z + 4);
                let mut walls: Vec<(i64, u8)> = after
                    .buildings
                    .iter()
                    .filter(|b| b.kind == Kind::Wall)
                    .map(|b| (i64::from(2 * b.x + 1 - kx).pow(2) + i64::from(2 * b.z + 1 - kz).pow(2), b.level))
                    .collect();
                walls.sort();
                assert!(walls.windows(2).all(|w| w[0].0 == w[1].0 || w[0].1 >= w[1].1), "keep {keep} {style:?}: wall levels by nearness");
                // One Undo goes back to the village as it stood.
                assert!(plan.undo());
                assert_eq!(plan, Plan::home(&t));
            }
            // Another seed, another variation.
            if keep >= 3 {
                assert_ne!(Plan::home(&t).preset(style, 0), Plan::home(&t).preset(style, 1), "keep {keep} {style:?}");
            }
        }
    }
}

#[test]
fn a_village_too_crowded_gets_none_within_the_work_budget() {
    // Three Keep 8 sets (no real village is so big): the tries run into the cap.
    let mut kinds = vec![Kind::TownHall];
    let mut traps = Vec::new();
    for k in KINDS {
        if k == Kind::TownHall || k == Kind::Wall {
            continue;
        }
        for _ in 0..k.max_count(8) * 3 {
            if k.is_trap() { traps.push(k) } else { kinds.push(k) }
        }
    }
    for style in TEMPLATES {
        let (l, work) = basegen::layout_work(&kinds, WALL_COUNT[7] * 3, &traps, style, 0, basegen::BUDGET);
        assert!(l.is_none(), "{style:?}");
        assert!(work <= basegen::BUDGET + 3, "{style:?}: {work} units");
    }
    // A cap of 0 gives up at once, whatever the village.
    let t = village(3);
    let b: Vec<Kind> = t.buildings.iter().filter(|b| b.kind != Kind::Wall && !b.kind.is_trap()).map(|b| b.kind).collect();
    assert_eq!(basegen::layout_work(&b, 0, &[], TEMPLATES[0], 0, 0).0, None);
}

#[test]
fn arrange_refuses_a_bad_set_and_changes_nothing() {
    let t = small();
    let mut plan = Plan::home(&t);
    let spots = plan.preset(TEMPLATES[0], 0).unwrap();
    let before = plan.clone();
    // A piece missing, a piece twice, an overlap, off the map.
    let mut short = spots.clone();
    short.pop();
    let mut twice = spots.clone();
    twice.push(spots[0]);
    let mut over = spots.clone();
    over[1] = (over[1].0, over[0].1, over[0].2);
    let mut off = spots.clone();
    off[0] = (off[0].0, GRID, 0);
    for bad in [short, twice, over, off] {
        assert!(plan.arrange(&bad).is_err());
        assert_eq!(plan, before);
    }
}

// ---- In the world: Try, Save, Cancel ----

fn sim(t: Town) -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(1440.0, 810.0);
    sim.run(1.0);
    sim.post("load 9000 ");
    sim.run(3000.0);
    sim.world_mut().insert_resource(t);
    sim.run(100.0);
    sim
}

fn plan(sim: &Sim<Village>) -> Option<Plan> {
    sim.world().resource::<Edit>().plan.clone()
}

fn town(sim: &Sim<Village>) -> Town {
    sim.world().resource::<Town>().clone()
}

#[test]
fn try_opens_edit_mode_save_applies_cancel_leaves_the_village() {
    let t = village(7);
    let mut sim = sim(t.clone());
    sim.post("edit");
    sim.post("layout presets");
    sim.run(100.0);
    // Each card's map is the next try.
    let rows = hud(sim.world(), 0, String::new()).presets;
    assert_eq!(rows.len(), 4);
    assert!(rows.iter().all(|r| r.ready && r.fits && !r.walls.is_empty() && !r.keep.is_empty()), "{rows:?}");
    assert_eq!(rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["Ring", "Compartments", "Diamond", "Vault"]);
    for i in 1..=4usize {
        let want = Plan::home(&t).preset(TEMPLATES[i - 1], 0).unwrap();
        sim.post(format!("layout try {i}"));
        sim.run(100.0);
        let p = plan(&sim).expect("edit mode");
        assert_eq!(p.target, village_logic::layout::Target::Home);
        assert_eq!(p.spots().len(), t.buildings.len());
        for &(id, x, z) in &want {
            assert_eq!(p.piece(id).unwrap().at, Some((x, z)), "style {i}: the card's layout");
        }
        assert_eq!(town(&sim), t, "nothing changes before Save");
        assert!(sim.world().resource::<Ui>().toast.contains("Save"), "{}", sim.world().resource::<Ui>().toast);
    }
    // A second Try of a style: another variation, and one Undo back per Try.
    let first = plan(&sim).unwrap().spots();
    sim.post("layout try 4");
    sim.run(100.0);
    let second = plan(&sim).unwrap().spots();
    assert_ne!(first, second);
    let mut want2 = Plan::home(&t);
    want2.arrange(&Plan::home(&t).preset(TEMPLATES[3], 1).unwrap()).unwrap();
    assert_eq!(second, want2.spots());
    sim.post("edit undo");
    sim.run(100.0);
    assert_eq!(plan(&sim).unwrap().spots(), first);
    // Cancel: the village as it was.
    sim.post("edit cancel");
    sim.run(100.0);
    assert!(plan(&sim).is_none());
    assert_eq!(town(&sim), t);
    // Try then Save: the village takes it, valid, only places changed.
    sim.post("edit");
    sim.post("layout try 2");
    sim.run(100.0);
    let want = plan(&sim).unwrap().spots();
    sim.post("edit save");
    sim.run(100.0);
    assert!(plan(&sim).is_none());
    let after = town(&sim);
    assert!(after.valid());
    assert_eq!(not_places(&after), not_places(&t));
    for (id, x, z) in want {
        let b = after.get(id).unwrap();
        assert_eq!((b.x, b.z), (x, z));
    }
    // It survives a save and a load.
    let mut back = Town::decode(&after.encode()).unwrap().buildings;
    let mut now = after.buildings.clone();
    back.sort_by_key(|b| b.id);
    now.sort_by_key(|b| b.id);
    assert_eq!(back, now);
}

#[test]
fn a_try_with_no_fit_says_so_and_changes_nothing() {
    let t = village(3);
    let mut sim = sim(t.clone());
    sim.post("edit");
    sim.run(100.0);
    let before = plan(&sim).unwrap();
    // The generator found nothing for this style's next try (as on a very crowded village).
    let of: Vec<(u32, Kind, u8)> = before.pieces.iter().map(|p| (p.id, p.kind, p.level)).collect();
    sim.world_mut().resource_mut::<Edit>().previews.push(Preview { of, style: 2, seed: 0, spots: None });
    let rows = hud(sim.world(), 0, String::new()).presets;
    assert!(rows[2].ready && !rows[2].fits);
    sim.post("layout try 3");
    sim.run(100.0);
    assert_eq!(plan(&sim).unwrap(), before, "the plan in hand is untouched");
    assert_eq!(town(&sim), t);
    assert!(sim.world().resource::<Ui>().toast.contains("too crowded"), "{}", sim.world().resource::<Ui>().toast);
    // The next try is another seed, which fits.
    sim.post("layout try 3");
    sim.run(100.0);
    assert!(plan(&sim).unwrap().dirty());
    assert_eq!(town(&sim), t);
}

#[test]
fn a_try_keeps_moves_made_before_it_one_undo_away() {
    let t = small();
    let mut sim = sim(t.clone());
    sim.post("edit");
    sim.run(100.0);
    let keep = t.buildings[0].id;
    sim.world_mut().resource_mut::<Edit>().plan.as_mut().unwrap().put(keep, 36, 2).unwrap();
    let moved = plan(&sim).unwrap();
    sim.post("layout try 1");
    sim.run(100.0);
    assert_ne!(plan(&sim).unwrap().spots(), moved.spots());
    sim.post("edit undo");
    sim.run(100.0);
    assert_eq!(plan(&sim).unwrap().spots(), moved.spots());
    // Not editing a layout slot with changes in hand: Try asks to save or cancel first.
    sim.post("edit cancel");
    sim.post("layout copy 1");
    sim.post("layout edit 1");
    sim.run(100.0);
    sim.world_mut().resource_mut::<Edit>().plan.as_mut().unwrap().put(keep, 36, 2).unwrap();
    let slot = plan(&sim).unwrap();
    sim.post("layout try 1");
    sim.run(100.0);
    assert_eq!(plan(&sim).unwrap(), slot);
    assert!(sim.world().resource::<Ui>().toast.contains("Save or cancel"));
    // (Copy filled slot 1; the village itself never moved.)
    assert_eq!(town(&sim).buildings, t.buildings);
}
