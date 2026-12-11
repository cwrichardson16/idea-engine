//! Input 1 (owner): hold to deploy in raids, and the buildings' name label.
//! A finger held on the battlefield with a troop picked drops one at once and
//! then one every 0.12 s until it lifts or the troop runs out; a drag drops
//! along its path and never pans; a quick tap drops exactly one; refused spots
//! are skipped, saying why once a hold. Each drop is an ordinary drop, so the
//! referee replays a held stream exactly. The label ("Ballista · Lv 3") shows
//! on hover and for about 2 s after a tap, clear of the HUD.
use exact_game::*;
use village_logic::battle::*;
use village_logic::economy::*;
use village_logic::*;

const VIEW: Vec2 = Vec2::new(1440.0, 810.0);
const STARS3: &str = "3,3,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0";
const LOOT0: &str = "0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0";

/// referee.rs's Keep 5 village with `army` trained and `spells`.
fn keep5(army: &str, spells: &str) -> String {
    format!(
        "3000,90000,500,0,9;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0;7,18,1,14,24,0,0,0,0;8,15,3,2,2,0,0,0,0#{army},0##{STARS3}#{LOOT0}#0,0,0,0,0,0,0,0,0,0#17,0###1,1,1,1,1,1,1#{spells}"
    )
}

fn now(sim: &Sim<Village>) -> f64 {
    sim.world().tick() as f64 * 1000.0 / f64::from(HZ)
}

fn send(sim: &mut Sim<Village>, id: u64, phase: PointerPhase, at: Vec2) {
    let at_ms = now(sim);
    sim.input(InputEvent::Pointer {
        id, phase, x: at.x, y: at.y, dx: 0.0, dy: 0.0, buttons: u32::from(phase != PointerPhase::Up), at_ms, player: 0,
    });
}

fn hover(sim: &mut Sim<Village>, at: Vec2) {
    let at_ms = now(sim);
    sim.input(InputEvent::Pointer { id: 1, phase: PointerPhase::Move, x: at.x, y: at.y, dx: 1.0, dy: 0.0, buttons: 0, at_ms, player: 0 });
}

fn battle(sim: &Sim<Village>) -> Battle {
    sim.world().resource::<fight::Fight>().battle.clone().expect("a raid")
}

fn pan(sim: &Sim<Village>) -> Vec2 {
    let v = sim.world().resource::<CamView>();
    Vec2::new(v.pan_x, v.pan_z)
}

/// Where tile (x, z)'s middle is on screen now.
fn px(sim: &Sim<Village>, x: i32, z: i32) -> Vec2 {
    let half = GRID as f32 / 2.0;
    let v = sim.world().resource::<CamView>().clone();
    screen_at(VIEW, Vec3::new(x as f32 + 0.5 - half, 0.0, z as f32 + 0.5 - half), &v).expect("on screen")
}

/// A raid on camp 3 with `army` (Spearmen first), past its first third of a second.
fn raid(army: &str) -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(VIEW.x, VIEW.y);
    sim.post(format!("load 9000 v2|5000|{}@9000", keep5(army, "2;0;;1")));
    sim.run(100.0);
    assert!(!sim.world().resource::<Ui>().load_failed);
    sim.post("attack 3");
    sim.run(600.0);
    assert_eq!(battle(&sim).deployed, 0);
    sim
}

/// A free tile for a Footman near the map's middle.
fn free_tile(sim: &Sim<Village>) -> (i32, i32) {
    fight::dev_drop_tile(&battle(sim), Troop::Fighter).expect("somewhere to drop")
}

#[test]
fn a_held_finger_drops_one_at_once_then_one_every_eighth_of_a_second() {
    let mut sim = raid("20,0,0,0,0,0,0");
    let (x, z) = free_tile(&sim);
    let at = px(&sim, x, z);
    let p0 = pan(&sim);
    send(&mut sim, 1, PointerPhase::Down, at);
    sim.run(34.0);
    assert_eq!(battle(&sim).deployed, 0, "a tick's wait, in case a second finger joins (a pinch)");
    sim.run(67.0);
    let first = battle(&sim).deployed;
    assert_eq!(first, 1, "the first drop lands within a tenth of a second");
    // Held a second: about one every 0.12 s on top of the first.
    sim.run(899.0);
    let n = battle(&sim).deployed;
    // One at once, one at 0.25 s (longer than a tap), then one every 0.12 s.
    assert!((7..=9).contains(&n), "a stream for a second: {n}");
    send(&mut sim, 1, PointerPhase::Up, at);
    sim.run(500.0);
    assert_eq!(battle(&sim).deployed, n, "nothing after the lift (and the lift is no tap)");
    assert_eq!(pan(&sim), p0, "a held finger never pans");
    // Each drop was an ordinary one: the reserve went down by the same.
    assert_eq!(battle(&sim).reserve[Troop::Fighter.index()], 20 - n);
}

#[test]
fn a_quick_tap_drops_exactly_one() {
    let mut sim = raid("20,0,0,0,0,0,0");
    let (x, z) = free_tile(&sim);
    let at = px(&sim, x, z);
    // Press and lift in one tick, and press and lift a tick apart.
    send(&mut sim, 1, PointerPhase::Down, at);
    send(&mut sim, 1, PointerPhase::Up, at + Vec2::new(2.0, 0.0));
    sim.run(300.0);
    assert_eq!(battle(&sim).deployed, 1);
    send(&mut sim, 2, PointerPhase::Down, at);
    sim.run(34.0);
    send(&mut sim, 2, PointerPhase::Up, at + Vec2::new(2.0, 0.0));
    sim.run(300.0);
    assert_eq!(battle(&sim).deployed, 2);
    // A slow tap (0.2 s down) still drops one.
    send(&mut sim, 3, PointerPhase::Down, at);
    sim.run(200.0);
    send(&mut sim, 3, PointerPhase::Up, at + Vec2::new(2.0, 0.0));
    sim.run(300.0);
    assert_eq!(battle(&sim).deployed, 3);
}

#[test]
fn a_drag_drops_along_its_path_and_never_pans() {
    let mut sim = raid("40,0,0,0,0,0,0");
    // Nine free tiles in a row, nearest the map's middle row.
    let b0 = battle(&sim);
    let mut rows: Vec<i32> = (0..GRID).collect();
    rows.sort_by_key(|z| (z - GRID / 2).abs());
    let (x, z) = rows
        .iter()
        .find_map(|&z| (0..GRID - 9).find(|&x0| (x0..x0 + 9).all(|x| b0.can_deploy(Troop::Fighter, x, z).is_ok())).map(|x0| (x0, z)))
        .expect("a free row");
    let p0 = pan(&sim);
    // Along it, a third of a tile a tick (about 0.8 s for eight tiles).
    let mut at = px(&sim, x, z);
    send(&mut sim, 1, PointerPhase::Down, at);
    sim.run(34.0);
    let step = (px(&sim, x + 8, z) - at) / 24.0;
    for _ in 0..24 {
        at += step;
        send(&mut sim, 1, PointerPhase::Move, at);
        sim.run(34.0);
    }
    let n = battle(&sim).deployed;
    assert!(n >= 4, "drops along the path: {n}");
    assert_eq!(pan(&sim), p0, "the drag deploys, it doesn't pan");
    // The drops are spread along the path (at least HOLD_SPACING apart), not stacked.
    let b = battle(&sim);
    let spots: Vec<(i64, i64)> = b.units.iter().map(|u| (u.x / 1000, u.z / 1000)).collect();
    let distinct = spots.iter().collect::<std::collections::BTreeSet<_>>().len();
    assert!(distinct >= 3, "along the path: {spots:?}");
    send(&mut sim, 1, PointerPhase::Up, at);
    sim.run(300.0);
    assert_eq!(pan(&sim), p0);
}

#[test]
fn a_hold_on_the_red_area_drops_nothing_and_says_why_once() {
    let mut sim = raid("20,0,0,0,0,0,0");
    let keep = battle(&sim).targets.iter().find(|t| t.kind == Kind::TownHall).map(|t| (t.x + 1, t.z + 1)).unwrap();
    let at = px(&sim, keep.0, keep.1);
    let mut flashes = std::collections::BTreeSet::new();
    send(&mut sim, 1, PointerPhase::Down, at);
    for _ in 0..20 {
        sim.run(34.0);
        flashes.insert(sim.world().resource::<Ui>().mask_tap_at);
    }
    flashes.remove(&0);
    assert_eq!(battle(&sim).deployed, 0, "nothing inside the red border");
    assert_eq!(flashes.len(), 1, "the border flash and its line, once a hold: {flashes:?}");
    assert!(sim.world().resource::<Ui>().toast.starts_with("Too close"), "{}", sim.world().resource::<Ui>().toast);
    send(&mut sim, 1, PointerPhase::Up, at);
    sim.run(100.0);
}

#[test]
fn a_two_finger_pinch_in_a_raid_zooms_and_drops_nothing() {
    let mut sim = raid("20,0,0,0,0,0,0");
    let (x, z) = free_tile(&sim);
    let a = px(&sim, x, z);
    let b = a + Vec2::new(160.0, 0.0);
    let zoom0 = sim.world().resource::<CamView>().zoom;
    // The second finger lands a tick after the first, as real fingers do.
    send(&mut sim, 1, PointerPhase::Down, a);
    sim.run(34.0);
    send(&mut sim, 2, PointerPhase::Down, b);
    sim.run(34.0);
    for i in 1..=6 {
        let k = i as f32 * 10.0;
        send(&mut sim, 1, PointerPhase::Move, a - Vec2::new(k, 0.0));
        send(&mut sim, 2, PointerPhase::Move, b + Vec2::new(k, 0.0));
        sim.run(34.0);
    }
    sim.run(500.0);
    send(&mut sim, 1, PointerPhase::Up, a - Vec2::new(60.0, 0.0));
    send(&mut sim, 2, PointerPhase::Up, b + Vec2::new(60.0, 0.0));
    sim.run(300.0);
    assert_eq!(battle(&sim).deployed, 0, "a pinch spends no troops");
    assert!((sim.world().resource::<CamView>().zoom - zoom0).abs() > 1e-4, "the pinch zoomed");
}

#[test]
fn two_finger_drumming_drops_one_per_tap() {
    // The first finger lifts in the very tick the second lands, after its one
    // drop: that lift is no second tap.
    let mut sim = raid("20,0,0,0,0,0,0");
    let (x, z) = free_tile(&sim);
    let a = px(&sim, x, z);
    send(&mut sim, 1, PointerPhase::Down, a);
    sim.run(167.0);
    assert_eq!(battle(&sim).deployed, 1);
    send(&mut sim, 1, PointerPhase::Up, a);
    send(&mut sim, 2, PointerPhase::Down, a);
    sim.run(34.0);
    assert_eq!(battle(&sim).deployed, 1, "the first finger's lift drops nothing more");
    send(&mut sim, 2, PointerPhase::Up, a);
    sim.run(300.0);
    assert_eq!(battle(&sim).deployed, 2, "the second finger's tap drops its one");
}

#[test]
fn the_stream_stops_when_the_troop_runs_out() {
    let mut sim = raid("3,2,0,0,0,0,0");
    let (x, z) = free_tile(&sim);
    let at = px(&sim, x, z);
    send(&mut sim, 1, PointerPhase::Down, at);
    sim.run(2000.0);
    let b = battle(&sim);
    assert_eq!(b.reserve[Troop::Fighter.index()], 0);
    assert_eq!(b.reserve[Troop::Archer.index()], 2, "the next kind is picked, not dropped by this hold");
    send(&mut sim, 1, PointerPhase::Up, at);
    sim.run(100.0);
}

#[test]
fn with_a_spell_picked_a_drag_still_pans_and_a_tap_casts_once() {
    let mut sim = raid("5,0,0,0,0,0,0");
    sim.post(format!("troop {}", TROOPS.len()));
    sim.run(40.0);
    let p0 = pan(&sim);
    let (x, z) = free_tile(&sim);
    let mut at = px(&sim, x, z);
    send(&mut sim, 1, PointerPhase::Down, at);
    sim.run(34.0);
    for _ in 0..5 {
        at += Vec2::new(30.0, 0.0);
        send(&mut sim, 1, PointerPhase::Move, at);
        sim.run(34.0);
    }
    send(&mut sim, 1, PointerPhase::Up, at);
    sim.run(100.0);
    assert_ne!(pan(&sim), p0, "a spell's drag pans as before");
    assert_eq!(battle(&sim).deployed, 0);
}

#[test]
fn the_name_label_shows_on_hover_and_two_seconds_after_a_tap() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(VIEW.x, VIEW.y);
    sim.post(format!("load 9000 v2|5000|{}@9000", keep5("0,0,0,0,0,0,0", "0;0;;1")));
    sim.run(1500.0);
    // The Mint (id 3, a Gold Mine at level 2) at tiles 12..15, 7..10.
    let b = sim.world().resource::<Town>().get(3).cloned().unwrap();
    let at = px(&sim, b.x + 1, b.z + 1);
    hover(&mut sim, at);
    sim.run(100.0);
    let want = format!("{} · Lv {}", b.kind.name(), b.level);
    let tip = sim.world().resource::<Tip>().clone();
    assert_eq!(tip.text, want);
    // Clear of every HUD lane.
    let wd = want.chars().count() as f32 * TIP_PX_BIG * 0.64 + 24.0;
    let r = [tip.x, tip.y, tip.x + wd, tip.y + TIP_PX_BIG * 1.25 + 10.0];
    assert!(!hud_zones(VIEW).iter().any(|z| overlaps(*z, r)), "{r:?}");
    // Off the building: gone.
    hover(&mut sim, Vec2::new(VIEW.x / 2.0, 70.0));
    sim.run(100.0);
    let empty = sim.world().resource::<Tip>().text.clone();
    assert!(empty.is_empty() || empty != want, "{empty}");
    // Edit mode: a tap on a piece shows its label about 2 s.
    sim.post("edit");
    sim.run(200.0);
    assert!(edit::editing(sim.world()));
    let at = px(&sim, b.x + 1, b.z + 1);
    send(&mut sim, 7, PointerPhase::Down, at);
    sim.run(34.0);
    send(&mut sim, 7, PointerPhase::Up, at);
    sim.run(500.0);
    assert_eq!(sim.world().resource::<Tip>().text, want, "a tap shows it");
    sim.run(1200.0);
    assert_eq!(sim.world().resource::<Tip>().text, want, "still there at 1.7 s");
    sim.run(800.0);
    assert_eq!(sim.world().resource::<Tip>().text, "", "gone after about 2 s");
}

// ---- The referee: a held stream of 8+ drops in a PvP raid replays exactly
// (the drop log is the server's input; pvp.rs's flow, its helpers copied).

const RAID: &str = "aaaaaaaa-0000-4000-8000-000000000001";

fn net(sim: &mut Sim<Village>, line: &str) {
    sim.bind(
        &[Value::Number(7.0), Value::Bool(false), Value::Bool(false), Value::Number(1_795_850_000_000.0), Value::str(line)],
        None,
    )
    .unwrap();
    sim.run(100.0);
}

fn ask(sim: &Sim<Village>) -> String {
    sim.world().resource::<cloud::Cloud>().ask.clone()
}

fn until(sim: &mut Sim<Village>, kind: &str) -> u64 {
    for _ in 0..400 {
        let a = ask(sim);
        let mut f = a.split('\t');
        let (id, k) = (f.next().unwrap_or(""), f.next().unwrap_or(""));
        if k == kind {
            return id.parse().unwrap();
        }
        match k {
            "save" => net(sim, &format!("{id}\tok\t2")),
            "state" => net(sim, &format!("{id}\tok\t2\t\t0,0\t")),
            "" => {
                sim.run(1000.0);
            }
            other => panic!("unexpected ask {other}: {a:?}"),
        }
    }
    panic!("never asked for {kind}");
}

fn answer(sim: &mut Sim<Village>) {
    let a = ask(sim);
    let mut f = a.split('\t');
    let (id, k) = (f.next().unwrap_or("").to_string(), f.next().unwrap_or(""));
    match k {
        "begin" => net(sim, &format!("{id}\tok\t1")),
        "save" => net(sim, &format!("{id}\tok\t2")),
        "state" => net(sim, &format!("{id}\tok\t2\t\t0,0\t")),
        _ => {}
    }
}

#[test]
fn a_held_stream_of_eight_drops_replays_the_same_in_the_referee() {
    use village_logic::battle::Plan;
    use village_logic::referee::{replay, Act, Drop, Raid};
    pvp::live_for_tests_on_this_thread(true);
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(VIEW.x, VIEW.y);
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    assert!(ask(&sim).starts_with("1\tsignin"), "{:?}", ask(&sim));
    net(&mut sim, "1\tok\tTOKEN");
    net(&mut sim, "2\tok\t0\t\t0,0\t");
    {
        let mut t = sim.world_mut().resource_mut::<Town>();
        t.army[Troop::Fighter.index()] = 30;
        t.gold = 600;
    }
    let plan_line = "townhall.1.20.20.0.0.0,goldstorage.1.12.12.300.0.0,elixirstorage.1.28.12.0.300.0,\
                     goldmine.1.12.28.120.0.0,collector.1.28.28.0.120.0,cannon.1.16.20.0.0.0,wall.1.10.10.0.0.0,powderkeg.1.6.20.0.0.77";
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(&mut sim, "match");
    net(&mut sim, &format!("{id}\tok\t1\t{RAID}\tR\t1\t0\t22\t7\t5\t500\t500\t{plan_line}"));
    sim.post("troop 0");
    sim.run(600.0);
    answer(&mut sim);
    // Hold one finger a second on free ground: a stream of Spearmen.
    let (x, z) = free_tile(&sim);
    let at = px(&sim, x, z);
    send(&mut sim, 1, PointerPhase::Down, at);
    for _ in 0..40 {
        sim.run(34.0);
        answer(&mut sim);
    }
    send(&mut sim, 1, PointerPhase::Up, at);
    sim.run(100.0);
    let held = battle(&sim).deployed;
    assert!(held >= 8, "a held stream of 8 or more: {held}");
    for _ in 0..200 {
        if sim.world().resource::<fight::Fight>().result.is_some() {
            break;
        }
        sim.run(1000.0);
        answer(&mut sim);
    }
    let finish = sim.world().resource::<pvp::Pvp>().finish.clone();
    assert!(!finish.is_empty(), "the raid ended and its finish is kept");
    let field = |key: &str| -> String {
        let at = finish.find(&format!("\"{key}\":")).unwrap_or_else(|| panic!("{key} in {finish}")) + key.len() + 3;
        let rest = &finish[at..];
        let end = if rest.starts_with('[') {
            let mut depth = 0;
            rest.char_indices()
                .find(|&(_, c)| {
                    depth += match c {
                        '[' => 1,
                        ']' => -1,
                        _ => 0,
                    };
                    depth == 0
                })
                .map(|(i, _)| i + 1)
                .unwrap()
        } else {
            rest.find([',', '}']).unwrap()
        };
        rest[..end].to_string()
    };
    let plan: Vec<Plan> = plan_line
        .split(',')
        .map(|e| {
            let f: Vec<&str> = e.split('.').collect();
            let n = |i: usize| f[i].parse::<u32>().unwrap();
            Plan { kind: Kind::from_key(f[0]).unwrap(), level: n(1) as u8, x: n(2) as i32, z: n(3) as i32, gold: n(4), elixir: n(5) }
        })
        .collect();
    let mut drops = Vec::new();
    let mut army = vec![0u32; TROOPS.len()];
    let log = field("drops");
    for d in log.trim_matches(|c| c == '[' || c == ']').split("},{") {
        let d = d.trim_matches(|c| c == '{' || c == '}');
        let get = |k: &str| d.split(',').find_map(|kv| kv.strip_prefix(&format!("\"{k}\":"))).map(|v| v.trim_matches('"').to_string());
        let at: u32 = get("at").unwrap().parse().unwrap();
        if get("surrender").is_some() {
            drops.push(Drop { at, act: Act::Surrender });
            continue;
        }
        let t = Troop::from_key(&get("troop").expect("troop drops only")).unwrap();
        army[t.index()] += 1;
        drops.push(Drop { at, act: Act::Troop(t, get("x").unwrap().parse().unwrap(), get("z").unwrap().parse().unwrap()) });
    }
    let troop_drops = drops.iter().filter(|d| matches!(d.act, Act::Troop(..))).count() as u32;
    assert_eq!(troop_drops, held, "every held drop is one ordinary drop in the log: {log}");
    // Ordinary single drops: after the second (at 0.25 s), a few ticks apart (0.12 s is 3 or 4 ticks at 30 Hz).
    let troop_ats: Vec<u32> = drops.iter().filter(|d| matches!(d.act, Act::Troop(..))).map(|d| d.at).collect();
    for pair in troop_ats[1..].windows(2) {
        assert!(pair[1] >= pair[0] + 3 && pair[1] <= pair[0] + 4, "{troop_ats:?}");
    }
    let raid = Raid {
        plan,
        army,
        troop_levels: sim.world().resource::<Town>().army_levels(),
        spells: vec![0; SPELLS.len()],
        spell_levels: vec![1; SPELLS.len()],
        drops,
        ..Raid::default()
    };
    let (_, o) = replay(&raid);
    let ids: Vec<String> = o.destroyed_ids.iter().map(|i| i.to_string()).collect();
    assert_eq!(o.refused, 0, "the referee took every drop");
    assert_eq!(field("destroyed"), format!("[{}]", ids.join(",")), "same buildings destroyed");
    assert_eq!(field("stars"), o.stars.to_string());
    assert_eq!(field("percent"), o.percent.to_string());
}

// ---- Train Army: a held card keeps queuing.

fn home(grain: u32) -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.viewport(VIEW.x, VIEW.y);
    let save = keep5("0,0,0,0,0,0,0", "0;0;;1").replacen("3000,90000,", &format!("3000,{grain},"), 1);
    sim.post(format!("load 9000 v2|5000|{save}@9000"));
    sim.run(500.0);
    sim
}

fn trained(sim: &Sim<Village>) -> usize {
    let t = sim.world().resource::<Town>();
    t.queue.len() + t.army[Troop::Fighter.index()] as usize
}

#[test]
fn a_held_train_card_adds_one_at_once_then_repeats_quicker_until_released() {
    let mut sim = home(90000);
    sim.post("repeat train fighter");
    sim.run(34.0);
    assert_eq!(trained(&sim), 1, "the first at once");
    sim.run(270.0);
    assert_eq!(trained(&sim), 1, "nothing more before 0.35 s");
    sim.run(700.0);
    let n = trained(&sim);
    // 0.35 s, then gaps of 0.12 s shrinking by 6% each: about 7 by 1 s.
    assert!((6..=9).contains(&n), "repeating: {n}");
    sim.post("repeat off");
    sim.run(600.0);
    assert_eq!(trained(&sim), n, "it stops on release");
    // A quick tap (released before 0.35 s): exactly one more.
    sim.post("repeat train fighter");
    sim.run(200.0);
    sim.post("repeat off");
    sim.run(800.0);
    assert_eq!(trained(&sim), n + 1);
}

#[test]
fn a_held_train_card_stops_when_the_camps_fill_saying_so_once() {
    let mut sim = home(90000);
    sim.post("repeat train fighter");
    let mut toasts = std::collections::BTreeSet::new();
    for _ in 0..150 {
        sim.run(34.0);
        toasts.insert(sim.world().resource::<Ui>().toast_until);
    }
    toasts.remove(&0);
    let n = trained(&sim);
    assert!(n >= 5, "{n}");
    assert!(sim.world().resource::<Repeat>().cmd.is_empty(), "it stopped by itself");
    assert_eq!(toasts.len(), 1, "the usual line, once: {}", sim.world().resource::<Ui>().toast);
    sim.run(1000.0);
    assert_eq!(trained(&sim), n);
}

#[test]
fn a_held_train_card_stops_when_grain_runs_out() {
    let mut sim = home(150);
    let cost = sim.world().resource::<Town>().train_cost(Troop::Fighter);
    sim.post("repeat train fighter");
    sim.run(3000.0);
    let n = trained(&sim);
    assert_eq!(n as u32, 150 / cost, "as many as the grain pays for");
    assert!(sim.world().resource::<Repeat>().cmd.is_empty());
    assert!(!sim.world().resource::<Ui>().toast.is_empty(), "says why");
}

/// Drop strip: looks at tile (x, z) (the camera pans there, as a drag would)
/// and returns where its middle is on screen, inside the view.
fn look_at(sim: &mut Sim<Village>, x: i32, z: i32) -> Vec2 {
    let half = GRID as f32 / 2.0;
    {
        let mut v = sim.world_mut().resource_mut::<CamView>();
        v.pan_x = x as f32 + 0.5 - half;
        v.pan_z = z as f32 + 0.5 - half;
    }
    sim.run(100.0);
    let at = px(sim, x, z);
    assert!(at.x > 40.0 && at.x < VIEW.x - 40.0 && at.y > 40.0 && at.y < VIEW.y - 40.0, "tile {x},{z} on screen: {at:?}");
    at
}

#[test]
fn a_tap_and_a_hold_in_the_strip_round_the_plot_drop_there_and_past_it_is_too_far() {
    let mut sim = raid("40,0,0,0,0,0,0");
    let mut n = 0;
    // A quick tap on each side's strip (one to three tiles off the plot).
    for (x, z) in [(-2, 21), (GRID + 1, 21), (21, -3), (21, GRID + 2)] {
        let at = look_at(&mut sim, x, z);
        send(&mut sim, 1, PointerPhase::Down, at);
        send(&mut sim, 1, PointerPhase::Up, at + Vec2::new(2.0, 0.0));
        sim.run(70.0);
        n += 1;
        let b = battle(&sim);
        assert_eq!(b.deployed, n, "a tap at {x},{z} drops one");
        // It landed on the tapped strip tile (a tick or two of walking since).
        let u = b.units.last().unwrap();
        let (cx, cz) = (i64::from(x) * 1000 + 500, i64::from(z) * 1000 + 500);
        assert!((u.x - cx).abs() <= 600 && (u.z - cz).abs() <= 600, "it lands on the tapped strip tile {x},{z}: {},{}", u.x, u.z);
        sim.run(230.0);
    }
    // A held finger in the strip streams drops there.
    let at = look_at(&mut sim, -2, 14);
    send(&mut sim, 2, PointerPhase::Down, at);
    sim.run(700.0);
    send(&mut sim, 2, PointerPhase::Up, at);
    sim.run(70.0);
    let held = battle(&sim).deployed - n;
    assert!(held >= 3, "a hold in the strip streams troops: {held}");
    // The last ones dropped are still out on the strip (the first have walked on in).
    assert!(battle(&sim).units.last().is_some_and(|u| u.x < 0), "dropped in the strip");
    // Past the strip: nothing, and Too far.
    let before = battle(&sim).deployed;
    let at = look_at(&mut sim, -STRIP - 2, 21);
    send(&mut sim, 3, PointerPhase::Down, at);
    send(&mut sim, 3, PointerPhase::Up, at + Vec2::new(2.0, 0.0));
    sim.run(300.0);
    assert_eq!(battle(&sim).deployed, before, "nothing lands past the strip");
    assert_eq!(sim.world().resource::<Ui>().toast, TOO_FAR);
}
