//! QA wave 1 (village and fight findings): a new building lands in view
//! (V-02), Collect at the cap says "Storage full" and Collect all hides (V-08),
//! an offer that can't be bought says why at once (V-11), no Attack while a
//! building floats (V-12), and the battle bar lists only troops brought (F-03).
use exact_game::*;
use village_logic::economy::*;
use village_logic::*;

const STARS3: &str = "3,3,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0";
const LOOT0: &str = "0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0";

/// tests/backlog.rs's Keep 5 village with `army` trained, plus a Mint and a Farm.
fn keep5(army: &str) -> String {
    format!(
        "3000,90000,500,0,11;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0;7,18,1,14,24,0,0,0,0;8,15,3,2,2,0,0,0,0;9,1,1,10,30,0,0,0,0;10,2,1,16,30,0,0,0,0#{army},0##{STARS3}#{LOOT0}#0,0,0,0,0,0,0,0,0,0#17,0###1,1,1,1,1,1,1#0;0;;1"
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

fn select(sim: &mut Sim<Village>, kind: Kind) -> u32 {
    let id = sim.world().resource::<Town>().buildings.iter().find(|b| b.kind == kind).unwrap().id;
    sim.world_mut().resource_mut::<Ui>().selected = id;
    sim.run(50.0);
    id
}

#[test]
fn collect_at_the_cap_says_storage_full_and_collect_all_hides() {
    let mut sim = loaded(&keep5("0,0,0,0,0,0,0"));
    sim.post("away 7200");
    sim.run(100.0);
    assert!(hud_of(&sim).ready >= 1, "something to collect with room");
    // Gold at its cap: the Mint's coins have nowhere to go.
    let cap = sim.world().resource::<Town>().caps().0;
    sim.world_mut().resource_mut::<Town>().gold = cap;
    sim.run(50.0);
    let mint = select(&mut sim, Kind::GoldMine);
    let now = now_ms(sim.world());
    let waiting = sim.world().resource::<Town>().get(mint).unwrap().waiting(now);
    assert!(waiting > 0, "the Mint holds coins");
    sim.post("collect");
    sim.run(50.0);
    let h = hud_of(&sim);
    assert!(h.toast.starts_with("Storage full"), "toast: {:?}", h.toast);
    assert_eq!(sim.world().resource::<Town>().gold, cap);
    // Collect all only counts what has room: with the Farm's grain at its cap too, none.
    let ecap = sim.world().resource::<Town>().caps().1;
    sim.world_mut().resource_mut::<Town>().elixir = ecap;
    sim.run(50.0);
    assert_eq!(hud_of(&sim).ready, 0, "Collect all would do nothing");
    sim.world_mut().resource_mut::<Ui>().selected = 0;
    sim.post("collectall");
    sim.run(50.0);
    assert!(hud_of(&sim).toast.starts_with("Storage full"), "{:?}", hud_of(&sim).toast);
}

#[test]
fn an_offer_storage_cannot_hold_says_why_and_opens_nothing() {
    let mut sim = loaded(&keep5("0,0,0,0,0,0,0"));
    let keep = select(&mut sim, Kind::TownHall);
    let (gcap, level) = {
        let t = sim.world().resource::<Town>();
        (t.caps().0, t.get(keep).unwrap().level)
    };
    let (res, cost) = Kind::TownHall.cost(level + 1);
    assert_eq!(res, Res::Gold);
    assert!(cost > gcap, "this test needs a Keep upgrade bigger than the Treasury: {cost} vs {gcap}");
    sim.world_mut().resource_mut::<Town>().gold = 0;
    sim.post("getfor upgrade");
    sim.run(50.0);
    assert!(sim.world().resource::<Ui>().get_for.is_empty(), "the Get popup opened for an offer that can't be bought");
    let h = hud_of(&sim);
    assert!(h.toast.starts_with("Storage can't hold"), "toast: {:?}", h.toast);
    assert_eq!(h.offer.n, 0);
}

#[test]
fn no_attack_while_a_building_floats() {
    let mut sim = loaded(&keep5("10,0,0,0,0,0,0"));
    select(&mut sim, Kind::GoldMine);
    sim.post("lift");
    sim.run(50.0);
    assert_ne!(sim.world().resource::<Ui>().moving, 0, "the Mint lifted");
    sim.post("attack 0");
    sim.run(100.0);
    assert!(!fight::active(sim.world()), "a raid began with a building floating");
    assert!(hud_of(&sim).toast.contains("first"), "{:?}", hud_of(&sim).toast);
    // Put down, the raid goes.
    sim.post("cancel");
    sim.run(50.0);
    sim.post("attack 0");
    sim.run(100.0);
    assert!(fight::active(sim.world()));
}

#[test]
fn the_battle_bar_lists_only_troops_brought_along() {
    // Ten Footmen and two Wizards; no Bowmen, Lancers, Cutpurses or Sappers.
    let mut sim = loaded(&keep5("10,0,0,0,0,0,2"));
    sim.post("attack 0");
    sim.run(100.0);
    let h = hud_of(&sim);
    let troops: Vec<(String, u32)> = h.deploy.iter().filter(|d| d.tid.starts_with("troop-")).map(|d| (d.name.clone(), d.count)).collect();
    assert_eq!(troops.len(), 2, "{troops:?}");
    assert!(troops.iter().all(|(_, n)| *n > 0), "{troops:?}");
    // All the Wizards dropped: the row stays (greyed, 0 left), as Clash keeps a used-up card.
    sim.post(format!("troop {}", Troop::Wizard.index()));
    sim.post("tap 0 22");
    sim.post("tap 0 21");
    sim.run(100.0);
    let h = hud_of(&sim);
    let wiz = h.deploy.iter().find(|d| d.tid == format!("troop-{}", Troop::Wizard.index())).expect("the used-up Wizards keep their card");
    assert_eq!(wiz.count, 0);
    assert_eq!(h.deploy.iter().filter(|d| d.tid.starts_with("troop-")).count(), 2);
}

#[test]
fn a_new_building_lands_where_the_screen_looks() {
    let mut sim = loaded(&keep5("0,0,0,0,0,0,0"));
    sim.viewport(844.0, 390.0);
    sim.run(200.0);
    // Look far to one side: the grid's middle is off screen there.
    {
        let mut v = sim.world_mut().resource_mut::<CamView>();
        v.pan_x = 9.0;
        v.pan_z = -9.0;
    }
    sim.run(100.0);
    let (gcap, ecap) = sim.world().resource::<Town>().caps();
    sim.world_mut().resource_mut::<Town>().gold = gcap;
    sim.world_mut().resource_mut::<Town>().elixir = ecap;
    sim.post("buy goldstorage");
    sim.run(200.0);
    let ui = sim.world().resource::<Ui>();
    assert_eq!(ui.placing, "goldstorage", "the Treasury floats");
    // Its ✓/✗ spot is in the middle part of the screen, not at an edge or under the HUD.
    let (x, y) = (ui.place_x as f32, ui.place_y as f32);
    assert!((844.0 * 0.15..=844.0 * 0.85).contains(&x), "x {x}");
    assert!((390.0 * 0.2..=390.0 * 0.8).contains(&y), "y {y}");
    // And the drawn camera moved with the view the ✓/✗ and taps use.
    let pose = camera_pose(&sim.world().resource::<CamView>());
    let cam = sim.world().require::<Transform>("camera");
    assert!((cam.position - pose.position).length() < 1e-3, "camera {:?} vs view {:?}", cam.position, pose.position);
}

#[test]
fn move_never_pans_the_camera() {
    // Batch A5 (owner 12-10): Move lifts the building where it stands; the
    // camera stays exactly where the player left it (it used to recentre, V-02).
    let mut sim = loaded(&keep5("0,0,0,0,0,0,0"));
    sim.viewport(844.0, 390.0);
    sim.run(200.0);
    {
        let mut v = sim.world_mut().resource_mut::<CamView>();
        v.pan_x = 9.0;
        v.pan_z = -9.0;
    }
    // Let the home zoom finish easing in (about a second) so only Move could move it.
    sim.run(3000.0);
    let before = sim.world().require::<Transform>("camera").position;
    let pan0 = { let v = sim.world().resource::<CamView>(); (v.pan_x, v.pan_z) };
    select(&mut sim, Kind::GoldMine);
    sim.post("lift");
    sim.run(50.0);
    let pose = camera_pose(&sim.world().resource::<CamView>());
    let cam = sim.world().require::<Transform>("camera").position;
    assert_ne!(sim.world().resource::<Ui>().moving, 0, "the Mint lifted");
    let pan1 = { let v = sim.world().resource::<CamView>(); (v.pan_x, v.pan_z) };
    assert_eq!(pan0, pan1, "Move changed the pan");
    assert!((cam - before).length() < 1e-4, "Move panned the camera: {before:?} -> {cam:?}");
    assert!((cam - pose.position).length() < 1e-3, "drawn camera {cam:?} vs view {:?}", pose.position);}

/// wave1.test.contract's Keep 8 village (several sites building at once).
const K8: &str = "v2|500000000|99000000,99000000,5000,300,224;1,0,8,20,20,0,0,0,500000000;2,1,12,16,16,0,0,99999999,500000000;3,2,12,16,20,0,0,99999999,500000000;4,3,11,16,24,0,0,0,500000000;5,4,11,20,16,0,0,0,500000000;6,6,10,20,25,0,0,0,500000000;7,7,6,24,15,0,0,0,500000000;8,8,9,24,25,500030000,499430000,0,500000000;9,9,9,25,20,0,0,0,500000000;10,11,6,13,28,0,0,0,500000000;11,12,5,17,28,0,0,0,500000000;12,13,3,28,24,0,0,0,500000000;13,14,3,28,26,0,0,0,500000000;14,15,6,12,12,0,0,0,500000000;15,16,6,12,16,0,0,0,500000000;16,17,5,12,20,759200000,327200000,0,500000000;17,18,3,12,24,0,0,0,500000000;18,19,3,16,14,0,0,0,500000000;19,20,1,18,12,0,0,0,500000000;20,5,1,19,29,0,0,0,500000000;21,1,12,22,29,0,0,99999999,500000000;22,2,12,26,29,0,0,99999999,500000000;23,3,11,29,12,0,0,0,500000000;24,4,11,29,16,0,0,0,500000000;25,7,6,22,10,0,0,0,500000000;26,8,9,29,20,0,0,0,500000000;27,9,9,30,29,503600000,496400000,0,500000000;28,11,6,31,24,0,0,0,500000000;29,12,5,17,30,0,0,0,500000000;30,13,3,27,13,0,0,0,500000000;31,14,3,10,28,0,0,0,500000000;32,16,6,9,31,0,0,0,500000000;33,17,5,13,32,0,0,0,500000000;34,19,3,16,12,0,0,0,500000000;35,5,1,17,32,0,0,0,500000000;36,1,12,8,8,0,0,99999999,500000000;37,2,12,8,12,0,0,99999999,500000000;38,3,11,8,16,0,0,0,500000000;39,4,11,8,20,0,0,0,500000000;40,7,6,12,7,0,0,0,500000000;41,8,9,8,24,0,0,0,500000000;42,9,9,17,8,0,0,0,500000000;43,11,6,20,33,0,0,0,500000000;44,12,5,27,11,0,0,0,500000000;45,13,3,24,33,0,0,0,500000000;46,14,3,26,33,0,0,0,500000000;47,16,6,29,8,0,0,0,500000000;48,17,5,29,33,0,0,0,500000000;49,19,3,33,10,0,0,0,500000000;50,5,1,33,12,0,0,0,500000000;51,1,12,33,15,0,0,99999999,500000000;52,2,12,33,19,0,0,99999999,500000000;53,7,6,33,33,0,0,0,500000000;54,8,9,34,28,0,0,0,500000000;55,9,9,6,35,0,0,0,500000000;56,11,6,21,6,0,0,0,500000000;57,12,5,27,9,0,0,0,500000000;58,13,3,8,28,0,0,0,500000000;59,19,3,10,35,0,0,0,500000000;60,5,1,17,35,0,0,0,500000000;61,1,12,33,6,0,0,99999999,500000000;62,2,12,35,23,0,0,99999999,500000000;63,8,9,5,30,0,0,0,500000000;64,9,9,12,36,0,0,0,500000000;65,12,5,24,35,0,0,0,500000000;66,13,3,25,8,0,0,0,500000000;67,5,1,26,36,0,0,0,500000000;68,1,12,36,10,0,0,99999999,500000000;69,2,12,4,4,0,0,99999999,500000000;70,12,5,27,7,0,0,0,500000000;71,13,3,6,8,0,0,0,500000000#0,0,0,0,0,0,0,0##0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0#0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0#0,0,0,0,0,0,0,0,0,0#23,0#72.2.2.8,73.3.2.8,74.4.2.8,75.5.2.8,76.6.2.8,77.7.2.8,78.8.2.8,79.9.2.8,80.10.2.8,81.11.2.8,82.12.2.8,83.13.2.8,84.14.2.8,85.15.2.8,86.16.2.8,87.17.2.8,88.18.2.8,89.19.2.8,90.20.2.8,91.21.2.8,92.22.2.8,93.23.2.8,94.24.2.8,95.25.2.8,96.26.2.8,97.27.2.8,98.28.2.8,99.29.2.8,100.30.2.8,101.31.2.8,102.32.2.8,103.33.2.8,104.34.2.8,105.35.2.8,106.36.2.8,107.37.2.8,108.38.2.8,109.39.2.8,110.40.2.8,111.40.3.8,112.40.4.8,113.40.5.8,114.40.6.8,115.40.7.8,116.40.8.8,117.40.9.8,118.40.10.8,119.40.11.8,120.40.12.8,121.40.13.8,122.40.14.8,123.40.15.8,124.40.16.8,125.40.17.8,126.40.18.8,127.40.19.8,128.40.20.8,129.40.21.8,130.40.22.8,131.40.23.8,132.40.24.8,133.40.25.8,134.40.26.8,135.40.27.8,136.40.28.8,137.40.29.8,138.40.30.8,139.40.31.8,140.40.32.8,141.40.33.8,142.40.34.8,143.40.35.8,144.40.36.8,145.40.37.8,146.40.38.8,147.40.39.8,148.40.40.8,149.39.40.8,150.38.40.8,151.37.40.8,152.36.40.8,153.35.40.8,154.34.40.8,155.33.40.8,156.32.40.8,157.31.40.8,158.30.40.8,159.29.40.8,160.28.40.8,161.27.40.8,162.26.40.8,163.25.40.8,164.24.40.8,165.23.40.8,166.22.40.8,167.21.40.8,168.20.40.8,169.19.40.8,170.18.40.8,171.17.40.8,172.16.40.8,173.15.40.8,174.14.40.8,175.13.40.8,176.12.40.8,177.11.40.8,178.10.40.8,179.9.40.8,180.8.40.8,181.7.40.8,182.6.40.8,183.5.40.8,184.4.40.8,185.3.40.8,186.2.40.8,187.2.39.8,188.2.38.8,189.2.37.8,190.2.36.8,191.2.35.8,192.2.34.8,193.2.33.8,194.2.32.8,195.2.31.8,196.2.30.8,197.2.29.8,198.2.28.8,199.2.27.8,200.2.26.8,201.2.25.8,202.2.24.8,203.2.23.8,204.2.22.8,205.2.21.8,206.2.20.8,207.2.19.8,208.2.18.8,209.2.17.8,210.2.16.8,211.2.15.8,212.2.14.8,213.2.13.8,214.2.12.8,215.2.11.8,216.2.10.8,217.2.9.8,218.2.8.8,219.2.7.8,220.2.6.8,221.2.5.8,222.2.4.8,223.2.3.8##1,1,1,1,1,1,1#0;0;;1##0,0;##;;@1796696286139.4";

fn site_boxes(sim: &Sim<Village>) -> Vec<(u32, [f32; 4], bool)> {
    sim.world().resource::<SiteLabels>().0.clone()
}

fn no_two_shown_overlap(boxes: &[(u32, [f32; 4], bool)], at: &str) {
    let shown: Vec<_> = boxes.iter().filter(|b| b.2).collect();
    for (i, a) in shown.iter().enumerate() {
        for b in &shown[i + 1..] {
            assert!(!overlaps(a.1, b.1), "{at}: site {} {:?} overlaps site {} {:?}", a.0, a.1, b.0, b.1);
        }
    }
}

#[test]
fn crowded_build_timers_never_overlap_at_phone_sizes() {
    for (wd, ht) in [(667.0, 375.0), (844.0, 390.0), (1440.0, 900.0)] {
        let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
        sim.viewport(wd, ht);
        sim.post(format!("load 500003000 {K8}"));
        sim.run(300.0);
        assert!(!sim.world().resource::<Ui>().load_failed, "the Keep 8 village loads");
        // All five masons busy, as the verifier had it: two more upgrades next
        // to a site already building (the crowded middle).
        let (first, mut near): (Building, Vec<Building>) = {
            let t = sim.world().resource::<Town>();
            let first = t.buildings.iter().find(|b| b.busy()).expect("a site building").clone();
            let near = t.buildings.iter().filter(|b| !b.busy() && b.kind != Kind::Wall).cloned().collect();
            (first, near)
        };
        near.sort_by_key(|b| (b.x - first.x).pow(2) + (b.z - first.z).pow(2));
        for b in near {
            if hud_of(&sim).jobs.len() >= 5 {
                break;
            }
            sim.post(format!("upgrade {}", b.id));
            sim.run(50.0);
        }
        sim.world_mut().resource_mut::<Ui>().selected = 0;
        sim.run(100.0);
        let jobs = hud_of(&sim).jobs.len();
        assert!(jobs >= 5, "{jobs} sites building");
        let boxes = site_boxes(&sim);
        let at = format!("{wd}x{ht}");
        assert!(boxes.iter().any(|b| b.2), "{at}: no timer shows at all: {boxes:?}");
        // On a phone this village is crowded: some timer had to make way (the
        // verifier saw three stacked at 667 and 844 before the fix).
        if wd < 1000.0 {
            assert!(boxes.iter().any(|b| !b.2), "{at}: nothing crowded, so this test proves nothing: {boxes:?}");
        }
        no_two_shown_overlap(&boxes, &at);
        // Selected, a site's timer always shows (and the rest still clear it).
        for (id, _, _) in boxes.clone() {
            sim.world_mut().resource_mut::<Ui>().selected = id;
            sim.run(50.0);
            let boxes = site_boxes(&sim);
            assert!(boxes.iter().any(|b| b.0 == id && b.2), "{at}: selected site {id} hidden");
            no_two_shown_overlap(&boxes, &format!("{at} with {id} selected"));
        }
    }
}
