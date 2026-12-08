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
    // Ten Spearmen and two Wizards; no Bowmen, Lancers, Cutpurses or Sappers.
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
fn a_lifted_building_off_screen_pans_the_drawn_camera() {
    let mut sim = loaded(&keep5("0,0,0,0,0,0,0"));
    sim.viewport(844.0, 390.0);
    sim.run(200.0);
    {
        let mut v = sim.world_mut().resource_mut::<CamView>();
        v.pan_x = 9.0;
        v.pan_z = -9.0;
    }
    sim.run(100.0);
    let before = sim.world().require::<Transform>("camera").position;
    select(&mut sim, Kind::GoldMine);
    sim.post("lift");
    sim.run(50.0);
    let pose = camera_pose(&sim.world().resource::<CamView>());
    let cam = sim.world().require::<Transform>("camera").position;
    assert!((cam - before).length() > 0.5, "the camera did not pan to the lifted Mint");
    assert!((cam - pose.position).length() < 1e-3, "drawn camera {cam:?} vs view {:?}", pose.position);
}
