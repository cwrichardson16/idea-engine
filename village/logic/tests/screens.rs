//! ROADMAP step 5.3 (Clash screens): what the card, the upgrade window, the
//! Build list and the construction labels read, and the projection the
//! collect flight starts from.
use exact_game::*;
use village_logic::economy::*;
use village_logic::screens::*;
use village_logic::*;

#[test]
fn upgrade_rows_show_before_and_after() {
    let rows = upgrade_rows(Kind::TownHall, 1);
    let storage = rows.iter().find(|r| r.label == "Storage (each)").expect("storage row");
    assert_eq!(storage.now, num(u64::from(Kind::TownHall.holds(1).0)));
    assert_eq!(storage.next, num(u64::from(Kind::TownHall.holds(2).0)));
    assert!(rows.iter().any(|r| r.label == "Hit points"));
    let mint = upgrade_rows(Kind::GoldMine, 1);
    assert!(mint.iter().any(|r| r.label == "Makes per hour" && !r.next.is_empty()));
    let ballista = info_rows(Kind::Cannon, 1);
    assert!(ballista.iter().any(|r| r.label == "Damage per second"));
    // The Keep's next level opens new buildings.
    assert!(!unlocks(Kind::TownHall, 1).is_empty());
    assert!(unlocks(Kind::Barracks, 1).iter().any(|u| u.contains("New troop")));
}

#[test]
fn build_list_says_built_counts_and_why_not() {
    let town = Town::new();
    assert_eq!(built_status(&town, Kind::GoldStorage), (true, "0/1 built".to_string()));
    assert_eq!(built_status(&town, Kind::GoldMine), (false, "Needs Keep 2".to_string()));
    assert_eq!(num(1_234_567), "1 234 567");
}

#[test]
fn jobs_list_the_site_and_finish_pays_crowns() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(100.0);
    let w = sim.world_mut();
    command(w, "buy goldstorage");
    command(w, "place");
    let now = now_ms(w);
    let jobs = jobs(&w.resource::<Town>(), now);
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].name, "Treasury");
    assert!(jobs[0].left > 0 && jobs[0].skip_gems >= 1);
    // The Lodge's mason is busy now: nobody sleeps.
    assert!(idle_masons(&w.resource::<Town>()).is_empty());
    let gems = w.resource::<Town>().gems;
    let id = jobs[0].id;
    command(w, &format!("finish {id}"));
    assert_eq!(w.resource::<Town>().gems, gems - jobs[0].skip_gems);
    assert!(!w.resource::<Town>().get(id).unwrap().busy());
    assert_eq!(idle_masons(&w.resource::<Town>()).len(), 1);
}

#[test]
fn screen_at_inverts_ground_at() {
    let view = Vec2::new(844.0, 390.0);
    let v = CamView::home();
    let p = Vec2::new(300.0, 200.0);
    let ground = ground_at(view, p, &v).unwrap();
    let back = screen_at(view, ground, &v).unwrap();
    assert!(back.distance(p) < 0.5, "{back:?} vs {p:?}");
}

/// A raid frames its camp exactly as main did, phones too (fit x 0.92, no
/// phone closeness): at 844x390 and 667x375 the edge defences stay clear of
/// the troop tray and the info panel. Only home sits closer on a phone.
#[test]
fn raid_framing_is_unchanged_on_phones() {
    for fit in [0.3_f32, 0.6, 1.0, 1.4, 2.2] {
        for view in [Vec2::new(844.0, 390.0), Vec2::new(667.0, 375.0), Vec2::new(1440.0, 900.0)] {
            assert_eq!(frame_target(Some(fit), 1.0, 0.8, view), fit * 0.92, "raid at {view:?}");
        }
    }
    assert_eq!(frame_target(None, 1.2, 0.9, Vec2::new(844.0, 390.0)), 0.9, "home uses its phone framing on a phone");
    assert_eq!(frame_target(None, 1.2, 0.9, Vec2::new(1440.0, 900.0)), 1.2, "home unchanged at 1440");
}

/// On the grown village at 844x390 and 667x375, home's framing keeps every
/// building's footprint centre out from under the top and bottom HUD, and is
/// no further out than main's (the village's own zoom); 1440 is main's.
#[test]
fn the_grown_village_clears_the_hud_on_phones() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/fixtures/grown-village.txt")).unwrap();
    let (_, _, town) = read_kept(text.trim().split_once(' ').unwrap().1).expect("the grown village loads");
    assert!(town.buildings.len() > 40);
    for view in [Vec2::new(844.0, 390.0), Vec2::new(667.0, 375.0)] {
        let (z, shift) = home_frame(&town, view);
        assert!(z <= zoom_for(&town), "{view:?}: no further out than main");
        let v = CamView { zoom: z, fit: fit_for(view), shift, ..CamView::home() };
        let under = under_home_hud(&town, view, &v);
        assert!(under.is_empty(), "{view:?} at zoom {z} shift {shift} (main {}): under the HUD {under:?}", zoom_for(&town));
        println!("{view:?}: home zoom {z} shift {shift} (main {})", zoom_for(&town));
    }
    assert_eq!(home_frame(&town, Vec2::new(1440.0, 900.0)), (zoom_for(&town), 0.0));
}

