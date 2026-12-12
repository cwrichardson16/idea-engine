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
    let storage = rows.iter().find(|r| r.label == "Gold and grain storage").expect("storage row");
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

/// A raid frames its camp exactly as main did, phones too (fit x 0.92): at
/// 844x390 and 667x375 the edge defences stay clear of the troop tray and the
/// info panel.
#[test]
fn raid_framing_is_unchanged_on_phones() {
    for fit in [0.3_f32, 0.6, 1.0, 1.4, 2.2] {
        for view in [Vec2::new(844.0, 390.0), Vec2::new(667.0, 375.0), Vec2::new(1440.0, 900.0)] {
            assert_eq!(frame_target(Some(fit), 1.0, view), fit * 0.92, "raid at {view:?}");
        }
    }
}

/// Home framing is main's on a desktop and on a 667-wide phone. A wide
/// landscape phone (844×390) pulls a small village in (`PHONE_CLOSE`) and
/// leaves a grown one on `zoom_for`, so a full base still fits.
#[test]
fn home_framing_equals_main() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/fixtures/grown-village.txt")).unwrap();
    let (_, _, grown) = read_kept(text.trim().split_once(' ').unwrap().1).expect("the grown village loads");
    for town in [grown.clone(), Town::new()] {
        for view in [Vec2::new(667.0, 375.0), Vec2::new(1440.0, 900.0)] {
            assert_eq!(frame_target(None, zoom_for(&town), view), zoom_for(&town), "home at {view:?}");
        }
        let phone = Vec2::new(844.0, 390.0);
        let home = zoom_for(&town);
        let t = ((home - ZOOM_SMALL) / (ZOOM_GROWN - ZOOM_SMALL)).clamp(0.0, 1.0);
        let want = PHONE_CLOSE + (home - PHONE_CLOSE) * t;
        assert!((frame_target(None, home, phone) - want).abs() < 1e-4, "phone {home} -> {want}");
    }
    // A new village uses the close phone framing. A village that already
    // fills the plot (zoom_for == ZOOM_GROWN) is not pulled in.
    let phone = Vec2::new(844.0, 390.0);
    assert!((frame_target(None, zoom_for(&Town::new()), phone) - PHONE_CLOSE).abs() < 1e-4);
    assert!((frame_target(None, ZOOM_GROWN, phone) - ZOOM_GROWN).abs() < 1e-4);
    // Main's camera at its default pose (pan 0, zoom 1, fit 1) looks where main's did.
    let pose = camera_pose(&CamView::home());
    let slide = (9.5f32 - 3.7).max(0.0);
    let look = Vec3::new(LOOK.x + slide, 0.0, LOOK.z + slide);
    let eye = look + (EYE - LOOK);
    assert!(pose.position.distance(eye) < 1e-4, "{:?} vs {eye:?}", pose.position);
}
