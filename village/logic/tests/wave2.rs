//! QA wave 2 (village findings): a grown village sits below the top HUD (V-16),
//! a tap just off a wall still picks it (V-15), the Keep's storage row reads
//! plainly with a visible bar (V-20), and a saved layout may leave pieces in
//! storage while the village itself may not (V-07).
use exact_game::*;
use village_logic::economy::*;
use village_logic::layout::{self, Layout, Plan};
use village_logic::screens::*;
use village_logic::*;

/// V-16: at a phone's 844x390 the middle of a grown village's plot is below
/// the screen's middle (the top HUD covers the top), and every grid corner is
/// still on a 1440x810 screen (sim.rs's framing rule still holds).
#[test]
fn a_grown_village_sits_below_the_top_hud() {
    let view = Vec2::new(844.0, 390.0);
    let v = CamView { zoom: ZOOM_GROWN, view, ..CamView::home() };
    // The screen's middle shows a tile farther back than before (it was about (29, 29)).
    let (x, z) = tile_at(view, Vec2::new(422.0, 195.0), &v).expect("the plot is under the middle");
    assert!(x + z <= 55, "the screen's middle shows tile ({x}, {z})");
    // The far corner still shows below the top of the screen, the near one above the bottom.
    let mut far = None;
    let mut near = None;
    for sy in (0..390).step_by(2) {
        if let Some((tx, tz)) = tile_at(view, Vec2::new(422.0, sy as f32), &v) {
            if far.is_none() {
                far = Some((sy, tx + tz));
            }
            near = Some((sy, tx + tz));
        }
    }
    let (top, _) = far.expect("the plot shows");
    assert!(top >= 28, "the far corner is lower than before (row ~20 before V-16): row {top}");
    let (bottom, _) = near.unwrap();
    assert!(bottom >= 300, "the plot reaches down the screen: row {bottom}");
}

/// V-16: a new village (ZOOM_SMALL) is framed exactly as before the change
/// (so is the default zoom: tests/screens.rs, home_framing_equals_main).
#[test]
fn a_new_village_is_framed_as_before() {
    let v = CamView { zoom: ZOOM_SMALL, ..CamView::home() };
    let pose = camera_pose(&v);
    let slide = (9.5 * ZOOM_SMALL - 3.7).max(0.0);
    let look = Vec3::new(LOOK.x + slide, 0.0, LOOK.z + slide);
    let eye = look + (EYE - LOOK) * ZOOM_SMALL;
    assert!(pose.position.distance(eye) < 1e-4, "{:?} vs {:?}", pose.position, eye);
}

/// V-15: a tap a few pixels above a wall tile (on the wall's drawing, over the
/// empty tile behind it) picks that wall; a tap far from any wall picks none.
#[test]
fn a_tap_just_off_a_wall_picks_it() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(844.0, 390.0);
    sim.run(100.0);
    let id = {
        let world = sim.world_mut();
        let mut town = world.resource_mut::<Town>();
        let id = town.next_id;
        town.next_id += 1;
        town.buildings.push(Building { id, kind: Kind::Wall, level: 1, x: 22, z: 30, ..Building::default() });
        id
    };
    sim.run(200.0);
    let w = sim.world();
    let v = w.resource::<CamView>();
    let view = v.view;
    // The wall tile's middle on screen, found by walking the screen.
    let mut at = None;
    'find: for sy in (0..390).step_by(2) {
        for sx in (0..844).step_by(2) {
            if tile_at(view, Vec2::new(sx as f32, sy as f32), &v) == Some((22, 30)) {
                at = Some(Vec2::new(sx as f32 + 4.0, sy as f32 + 3.0));
                break 'find;
            }
        }
    }
    let at = at.expect("the wall's tile is on screen");
    assert_eq!(wall_near(w, at), Some(id), "a tap on the tile picks it");
    // A few pixels above the tile (over the wall's drawing): still the wall.
    assert_eq!(wall_near(w, at - Vec2::new(0.0, 10.0)), Some(id), "a tap just above picks it");
    // Far away: nothing.
    assert_eq!(wall_near(w, Vec2::new(40.0, 40.0)), None);
}

/// V-20: the Keep's storage row says what it is, and its bar is never an empty
/// slot while it holds something.
#[test]
fn the_keep_storage_row_reads_plainly_with_a_bar() {
    let rows = upgrade_rows(Kind::TownHall, 1);
    let storage = rows.iter().find(|r| r.label == "Gold and grain storage").expect("storage row");
    assert!(storage.now_pct >= 4, "a sliver at least: {}", storage.now_pct);
    assert!(storage.next_pct >= storage.now_pct);
    assert!(!rows.iter().any(|r| r.label == "Storage (each)"));
}

/// V-07: a layout slot saves with pieces still in storage (Clash allows partial
/// layouts); the village itself still has to place everything.
#[test]
fn a_layout_saves_partial_but_the_village_does_not() {
    let mut town = Town::new();
    let keep = town.buildings[0].id;
    let mut slot = Plan::from_layout(&town, &Layout::of(&town, "Layout 1"), layout::Target::Slot(0));
    slot.store(keep).unwrap();
    assert_eq!(slot.tray_count(), 1);
    assert_eq!(slot.check_for_save(&town), Ok(()), "a layout may leave the Keep in storage");
    let saved = slot.to_layout("Layout 1");
    assert!(!saved.spots.iter().any(|s| s.0 == keep));
    assert_eq!(saved.missing(&town), 1);
    town.layouts[0] = saved;
    let mut home = Plan::home(&town);
    home.store(keep).unwrap();
    assert!(home.check_for_save(&town).unwrap_err().starts_with("Place all first"), "the village places everything");
}
