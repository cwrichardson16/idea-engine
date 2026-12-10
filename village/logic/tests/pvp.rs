//! MULTIPLAYER-SPEC sections 4-6, slice S1b (the client): PvP shows only
//! when the server has it, a PvP raid credits nothing locally (its loot
//! arrives once, as raid events), and the per-raid guard applies each
//! (raid id, kind) exactly once, late, twice or out of order.
use exact_game::*;
use village_logic::cloud::Cloud;
use village_logic::economy::*;
use village_logic::pvp::{self, Pvp};
use village_logic::*;

const RAID: &str = "aaaaaaaa-0000-4000-8000-000000000001";
const RAID2: &str = "bbbbbbbb-0000-4000-8000-000000000002";

fn new_sim() -> Sim<Village> {
    exact_game::sim_with_art!(Options::default()).unwrap()
}

fn net(sim: &mut Sim<Village>, line: &str) {
    sim.bind(
        &[Value::Number(7.0), Value::Bool(false), Value::Bool(false), Value::Number(1_795_850_000_000.0), Value::str(line)],
        None,
    )
    .unwrap();
    sim.run(100.0);
}

fn ask(sim: &Sim<Village>) -> String {
    sim.world().resource::<Cloud>().ask.clone()
}

/// Answers whatever the cloud asks (saves accepted, polls empty) until it
/// asks for `kind`; returns that request's id.
fn until(sim: &mut Sim<Village>, kind: &str, pvp_block: &str) -> u64 {
    for _ in 0..400 {
        let a = ask(sim);
        let mut f = a.split('\t');
        let (id, k) = (f.next().unwrap_or(""), f.next().unwrap_or(""));
        if k == kind {
            return id.parse().unwrap();
        }
        match k {
            "save" => net(sim, &format!("{id}\tok\t2")),
            "state" => net(sim, &format!("{id}\tok\t2\t\t{pvp_block}\t")),
            "" => {
                sim.run(1000.0);
            }
            other => panic!("unexpected ask {other}: {a:?}"),
        }
    }
    panic!("never asked for {kind}");
}

/// Signed in on a fresh village, the server's first state answered with
/// (`Some`) or without (`None`, production before 010) its PvP block, in a
/// build with PvP switched on (`PVP_LIVE`, forced on by the test override).
fn signed_in(pvp_block: Option<&str>) -> Sim<Village> {
    signed_in_as(true, pvp_block)
}

fn signed_in_as(live: bool, pvp_block: Option<&str>) -> Sim<Village> {
    pvp::live_for_tests_on_this_thread(live);
    let mut sim = new_sim();
    assert_eq!(sim.world().resource::<Pvp>().live, live, "the thread's override wins");
    net(&mut sim, "");
    sim.post("cred p@players.invalid secret");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    assert!(ask(&sim).starts_with("1\tsignin"), "{:?}", ask(&sim));
    net(&mut sim, "1\tok\tTOKEN");
    assert!(ask(&sim).starts_with("2\tstate\tTOKEN"));
    match pvp_block {
        Some(p) => net(&mut sim, &format!("2\tok\t0\t\t{p}\t")),
        None => net(&mut sim, "2\tok\t0\t\t"),
    }
    sim
}

fn hud_now(sim: &Sim<Village>) -> Hud {
    let w = sim.world();
    hud(w, now_ms(w), String::new())
}

#[test]
fn pvp_ui_is_gated_off_without_the_servers_pvp_block() {
    // Production before migration 010: get_state has no pvp block.
    let mut sim = signed_in(None);
    assert!(!hud_now(&sim).pvp_on, "no Find a Match without the server's PvP");
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.post("findmatch");
    for _ in 0..20 {
        sim.run(1000.0);
        assert!(!ask(&sim).contains("\tmatch\t"), "searched a server without PvP");
        assert!(!ask(&sim).contains("p_snapshot") && ask(&sim).split('\t').count() <= 8, "a save carried a snapshot: {:?}", ask(&sim));
        if ask(&sim).contains("\tsave\t") {
            let id = ask(&sim).split('\t').next().unwrap().to_string();
            net(&mut sim, &format!("{id}\tok\t1"));
        }
    }
    assert!(sim.world().resource::<Ui>().toast.contains("coming soon"));
    // The same build against a server with 010: it shows, and saves carry the base.
    let mut sim = signed_in(Some("0,0"));
    assert!(hud_now(&sim).pvp_on);
    assert_eq!(hud_now(&sim).pvp_cost, 5, "Keep 1's search costs 5 gold");
    until(&mut sim, "save", "0,0");
    let a = ask(&sim);
    let snap = a.split('\t').nth(8).expect("a snapshot after the tz");
    assert!(snap.starts_with("{\"v\":1,\"keep\":1,") && snap.contains("[\"townhall\",1,"), "{snap}");
}

#[test]
fn the_ship_switch_keeps_pvp_off_even_when_the_server_has_it() {
    // The launch build: PVP_LIVE is on, so a build with no override plays PvP.
    assert!(pvp::PVP_LIVE, "the launch build ships with PvP on");
    assert!(new_sim().world().resource::<Pvp>().live, "no override: the ship switch");
    // The test-only override still switches a build off (and on, signed_in):
    // a switched-off build ignores the server's pvp block.
    let mut sim = signed_in_as(false, Some("0,0"));
    assert!(!hud_now(&sim).pvp_on, "no Find a Match while the switch is off");
    {
        let mut t = sim.world_mut().resource_mut::<Town>();
        t.army[0] = 10;
        t.gold = 700;
        t.buildings[0].mark = TRICKLE_PAUSED;
    }
    sim.post("findmatch");
    let mut saves = 0;
    for _ in 0..30 {
        sim.run(1000.0);
        let a = ask(&sim);
        assert!(!a.contains("\tmatch\t") && !a.contains("\tbegin\t") && !a.contains("\tfinish\t"), "a PvP request: {a:?}");
        let id = a.split('\t').next().unwrap_or("").to_string();
        if a.contains("\tsave\t") {
            saves += 1;
            assert!(a.split('\t').count() <= 8, "a save carried a snapshot: {a:?}");
            net(&mut sim, &format!("{id}\tok\t1"));
        } else if a.contains("\tstate\t") {
            // A raid's events reach a switched-off build: left on the server.
            net(&mut sim, &format!("{id}\tok\t2\t50:lost_gold:300:0:{RAID}\t0,0\t"));
        }
    }
    assert!(saves > 0, "the save loop ran");
    let t = sim.world().resource::<Town>();
    assert_eq!(t.gold, 700, "nothing taken");
    assert!(t.raid_seen.is_empty());
    assert!(!sim.world().resource::<Cloud>().applied.contains(&50), "not marked applied");
    drop(t);
    assert!(!hud_now(&sim).raided, "no popup");
    assert!(sim.world().resource::<Ui>().toast.contains("coming soon"));
}

/// The answers a raid needs, in the data crate's line format.
const PLAN: &str = "townhall.1.20.20.0.0.0,goldstorage.1.10.10.400.0.0,elixirstorage.1.30.10.0.400.0,wall.1.19.19.0.0.0,bomb.1.25.25.0.0.77";

#[test]
fn a_pvp_raid_credits_nothing_locally_and_its_loot_lands_once() {
    let mut sim = signed_in(Some("100,0"));
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    // The Keep's trickle stays paused: only raids move gold here.
    sim.world_mut().resource_mut::<Town>().buildings[0].mark = TRICKLE_PAUSED;
    sim.world_mut().resource_mut::<Town>().gold = 600;
    sim.post("findmatch");
    sim.run(100.0);
    assert!(hud_now(&sim).pvp_searching);
    let id = until(&mut sim, "match", "100,0");
    net(&mut sim, &format!("{id}\tok\t1\t{RAID}\tBerry Hill\t1\t120\t24\t6\t5\t400\t400\t{PLAN}"));
    let h = hud_now(&sim);
    assert!(h.raiding && h.pvp && h.raid_scouting && !h.pvp_searching);
    assert_eq!((h.raid_camp.as_str(), h.pvp_keep, h.pvp_their_trophies, h.pvp_win, h.pvp_lose), ("Berry Hill", 1, 120, 24, 6));
    assert_eq!((h.raid_left_gold, h.raid_left_elixir), (400, 400), "available loot is the server's");
    let gold = sim.world().resource::<Town>().gold;
    assert_eq!(gold, 595, "the search cost 5 gold");
    // The first drop: begin_raid goes.
    sim.post("tap 0 10");
    sim.run(100.0);
    let id = until(&mut sim, "begin", "100,0");
    assert!(ask(&sim).ends_with(&format!("\t{RAID}")));
    net(&mut sim, &format!("{id}\tok\t1"));
    sim.post("surrender");
    sim.run(200.0);
    // The end credits nothing (no record_raid), and the result waits for the server.
    let h = hud_now(&sim);
    assert!(h.has_result && h.pvp_waiting);
    assert_eq!(sim.world().resource::<Town>().gold, gold);
    assert!(sim.take_messages().iter().any(|m| m.starts_with(&format!("pvpkeep {RAID} {{"))), "the page keeps the finish");
    let id = until(&mut sim, "finish", "100,0");
    let a = ask(&sim);
    assert!(a.contains(&format!("\tfinish\tTOKEN\t{RAID}\t{{\"stars\":0,")), "{a}");
    assert!(a.contains("\"drops\":[{\"at\":") && a.contains("\"troop\":\"fighter\",\"x\":0,\"z\":10}") && a.contains("\"surrender\":true}"), "{a}");
    net(&mut sim, &format!("{id}\tok\t1\t1\t50\t300\t200\t20\t12"));
    let h = hud_now(&sim);
    assert!(!h.pvp_waiting);
    assert_eq!((h.result_stars, h.result_percent, h.result_gold, h.result_elixir, h.result_trophies), (1, 50, 300, 200, 20));
    assert_eq!(sim.world().resource::<Town>().gold, gold, "still nothing credited before the events");
    assert!(sim.take_messages().iter().any(|m| m == "pvpkeep "), "the kept finish is cleared");
    sim.post("home");
    sim.run(100.0);
    // The loot arrives as raid events, once, however often they come.
    let (g0, e0) = {
        let t = sim.world().resource::<Town>();
        (t.gold, t.elixir)
    };
    let events = format!("31:loot_gold:300:0:{RAID},32:loot_grain:200:0:{RAID}");
    for _ in 0..2 {
        let id = until(&mut sim, "state", "120,0");
        net(&mut sim, &format!("{id}\tok\t2\t{events}\t120,0\t"));
    }
    let t = sim.world().resource::<Town>();
    assert_eq!((t.gold, t.elixir), (g0 + 300, e0 + 200), "loot once, not twice");
    let c = sim.world().resource::<Cloud>();
    assert!(c.applied.contains(&31) && c.applied.contains(&32), "both marked applied on the server");
    assert_eq!(sim.world().resource::<Pvp>().trophies, 120);
}

#[test]
fn scouting_next_and_end_cost_and_lose_nothing_else() {
    let mut sim = signed_in(Some("0,0"));
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.world_mut().resource_mut::<Town>().gold = 600;
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(&mut sim, "match", "0,0");
    net(&mut sim, &format!("{id}\tok\t1\t{RAID}\tA\t1\t0\t22\t7\t5\t400\t400\t{PLAN}"));
    sim.post("next");
    sim.run(100.0);
    assert!(!hud_now(&sim).raiding && hud_now(&sim).pvp_searching);
    let id = until(&mut sim, "match", "0,0");
    net(&mut sim, &format!("{id}\tok\t1\t{RAID2}\tB\t1\t0\t22\t7\t5\t400\t400\t{PLAN}"));
    assert_eq!(sim.world().resource::<Town>().gold, 590, "two searches, 5 gold each");
    assert_eq!(sim.world().resource::<Town>().army[0], 10, "no troop spent scouting");
    sim.post("endraid");
    sim.run(100.0);
    assert!(!hud_now(&sim).raiding);
    // End while scouting tells the server nothing (024 counts every no-drop finish against
    // the day's one call-off): the raid lapses with its lease, or the next search voids it.
    assert!(sim.world().resource::<Pvp>().finish.is_empty());
    assert!(!ask(&sim).contains("\tfinish"), "{:?}", ask(&sim));
    assert_eq!(sim.world().resource::<Pvp>().last_void, 0, "End doesn't use the day's call-off");
    // Nobody to raid: a toast, nothing charged.
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(&mut sim, "match", "0,0");
    net(&mut sim, &format!("{id}\tok\t0\tnone\t5"));
    assert_eq!(sim.world().resource::<Town>().gold, 590);
    assert!(sim.world().resource::<Ui>().toast.contains("No one to raid"));
}

#[test]
fn the_defender_loses_once_and_sees_you_were_raided() {
    let mut sim = signed_in(Some("0,1"));
    {
        let mut t = sim.world_mut().resource_mut::<Town>();
        t.gold = 700;
        t.elixir = 100;
        t.buildings[0].mark = TRICKLE_PAUSED;
    }
    // A raid committed late: its ids are below last_event, its pairs unseen.
    sim.world_mut().resource_mut::<Town>().study.last_event = 100;
    let trap = sim.world().resource::<Town>().buildings[0].id;
    let events = format!("50:lost_gold:300:0:{RAID},51:lost_grain:250:0:{RAID},52:trap:{trap}:0:{RAID}");
    for _ in 0..3 {
        let id = until(&mut sim, "state", "0,1");
        net(&mut sim, &format!("{id}\tok\t2\t{events}\t0,1\t"));
    }
    let t = sim.world().resource::<Town>();
    assert_eq!((t.gold, t.elixir), (400, 0), "lost once; the grain floors at 0");
    assert_eq!(t.raid_seen.len(), 3);
    drop(t);
    let h = hud_now(&sim);
    assert!(h.raided);
    assert_eq!((h.raided_gold, h.raided_grain), (300, 100), "what was really taken");
    // The tab closes before OK: the save keeps the popup, which shows once.
    let kept = Town::decode(&sim.world().resource::<Town>().encode()).unwrap();
    assert_eq!((kept.raided_gold, kept.raided_grain), (300, 100));
    sim.post("raidedok");
    sim.run(100.0);
    assert!(!hud_now(&sim).raided);
    let closed = Town::decode(&sim.world().resource::<Town>().encode()).unwrap();
    assert_eq!((closed.raided_gold, closed.raided_grain), (0, 0), "closed: never again");
}

#[test]
fn the_per_raid_guard_applies_each_pair_once() {
    let mut t = Town::new();
    t.gold = 500;
    t.elixir = 500;
    // One raid, several events per player, delivered twice and out of order.
    assert_eq!(t.apply_raid(RAID, "lost_grain", &[100]), Some(100));
    assert_eq!(t.apply_raid(RAID, "lost_gold", &[200]), Some(200));
    assert_eq!(t.apply_raid(RAID, "lost_gold", &[200]), None);
    assert_eq!(t.apply_raid(RAID, "lost_grain", &[100]), None);
    assert_eq!((t.gold, t.elixir), (300, 400));
    // Loss bigger than what's left floors at 0.
    assert_eq!(t.apply_raid(RAID2, "lost_gold", &[9999]), Some(300));
    assert_eq!(t.gold, 0);
    // Loot and refunds stop at the storage caps; claw-backs floor at 0.
    let (gc, _) = t.caps();
    assert_eq!(t.apply_raid(RAID2, "loot_gold", &[gc + 50]), Some(gc));
    assert_eq!(t.apply_raid(RAID2, "clawback_gold", &[gc + 50]), Some(gc));
    assert_eq!(t.gold, 0);
    assert_eq!(t.apply_raid(RAID2, "refund_grain", &[50]), Some(50));
    // Unknown kinds and empty raid ids change nothing.
    assert_eq!(t.apply_raid(RAID2, "knowledge", &[5]), None);
    assert_eq!(t.apply_raid("", "loot_gold", &[5]), None);

    // 13 raids (5 pairs each) before one sync, then a failed upload and a
    // resend of every event: each loss lands exactly once.
    let mut t = Town::new();
    t.gold = 1000;
    let raids: Vec<String> = (0..13).map(|i| format!("{i:08x}-0000-4000-8000-000000000000")).collect();
    for _ in 0..2 {
        for r in &raids {
            t.apply_raid(r, "lost_gold", &[10]);
            t.apply_raid(r, "lost_grain", &[1]);
            t.apply_raid(r, "trap", &[]);
            t.apply_raid(r, "clawback_gold", &[0]);
            t.apply_raid(r, "refund_gold", &[0]);
        }
    }
    assert_eq!(t.gold, 1000 - 130);
    assert_eq!(t.raid_seen.len(), 65, "kept until the server confirms the save holding them");
    // The save round-trips with its pairs (a save restored from a conflict
    // doesn't apply them again).
    let back = Town::decode(&t.encode()).unwrap();
    assert_eq!(back.raid_seen, t.raid_seen);
    let mut back = back;
    assert_eq!(back.apply_raid(&raids[0], "lost_gold", &[10]), None);
    // Once confirmed, the newest 64 stay.
    back.trim_raid_seen();
    assert_eq!(back.raid_seen.len(), RAID_SEEN_KEEP);
    assert_eq!(back.raid_seen.last(), t.raid_seen.last());
}

#[test]
fn the_base_snapshot_matches_the_village() {
    let mut t = Town::new();
    t.gold = 1234;
    let s = pvp::snapshot(&t, 0);
    assert!(s.starts_with("{\"v\":1,\"keep\":1,\"gold\":1234,\"grain\":"), "{s}");
    for b in &t.buildings {
        if b.kind.scores() {
            assert!(s.contains(&format!("[\"{}\",{},{},{},", b.kind.key(), b.level, b.x, b.z)), "{s}");
        }
    }
    assert!(s.contains("\"levels\":{\"troops\":{\"fighter\":1,"));
    assert!(s.ends_with("\"spells\":{\"thunderbolt\":1}}}"), "{s}");
    // A Mint holds at most its capacity in the snapshot (the server refuses more).
    let mut t = Town::new();
    let mine = t.buildings.iter().position(|b| b.kind == Kind::GoldMine).unwrap();
    t.buildings[mine].banked_milli = 999_999_999;
    let s = pvp::snapshot(&t, 0);
    let holds = Kind::GoldMine.production(1).unwrap().2;
    assert!(s.contains(&format!("[\"goldmine\",1,{},{},{holds},0]", t.buildings[mine].x, t.buildings[mine].z)), "{s}");
}

/// The referee's way (supabase/functions/raid-check): replays a PvP raid from
/// the server's plan, the attacker's levels and the drop log alone, with an
/// army of exactly the troops dropped (the server never knows the rest). It
/// must end in the battle the player's world played: the same destroyed
/// buildings, stars, % and loot per holder (D7, the server replay).
#[test]
fn the_referee_replays_a_pvp_raid_from_its_drop_log() {
    use village_logic::battle::Plan;
    use village_logic::referee::{replay, Act, Drop, Raid};
    let mut sim = signed_in(Some("0,0"));
    {
        let mut t = sim.world_mut().resource_mut::<Town>();
        t.army[Troop::Fighter.index()] = 30;
        t.army[Troop::Archer.index()] = 10;
        t.gold = 600;
    }
    let plan_line = "townhall.1.20.20.0.0.0,goldstorage.1.12.12.300.0.0,elixirstorage.1.28.12.0.300.0,\
                     goldmine.1.12.28.120.0.0,collector.1.28.28.0.120.0,cannon.1.16.20.0.0.0,wall.1.10.10.0.0.0,powderkeg.1.6.20.0.0.77";
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(&mut sim, "match", "0,0");
    net(&mut sim, &format!("{id}\tok\t1\t{RAID}\tR\t1\t0\t22\t7\t5\t500\t500\t{plan_line}"));
    let taps: [(&str, f64); 9] = [
        ("troop 0", 0.0),
        ("tap 0 20", 400.0),
        ("tap 0 20", 300.0),
        ("tap 0 12", 1500.0),
        ("troop 1", 0.0),
        ("tap 0 28", 200.0),
        ("tap 0 28", 2500.0),
        ("troop 0", 0.0),
        ("tap 43 20", 300.0),
    ];
    for (cmd, wait) in taps {
        sim.post(cmd);
        sim.run(100.0 + wait);
        if ask(&sim).contains("\tbegin\t") {
            let id = ask(&sim).split('\t').next().unwrap().to_string();
            net(&mut sim, &format!("{id}\tok\t1"));
        }
    }
    // Let it play out (3:00 at most), answering whatever the cloud asks.
    for _ in 0..200 {
        if sim.world().resource::<fight::Fight>().result.is_some() {
            break;
        }
        sim.run(1000.0);
        let a = ask(&sim);
        let mut f = a.split('\t');
        let (id, k) = (f.next().unwrap_or("").to_string(), f.next().unwrap_or(""));
        match k {
            "begin" => net(&mut sim, &format!("{id}\tok\t1")),
            "save" => net(&mut sim, &format!("{id}\tok\t2")),
            "state" => net(&mut sim, &format!("{id}\tok\t2\t\t0,0\t")),
            _ => {}
        }
    }
    let finish = sim.world().resource::<Pvp>().finish.clone();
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
    // The server's input: the plan as find_match sent it, levels from the base, drops from the log.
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
        let t = Troop::from_key(&get("troop").expect("troop drops only here")).unwrap();
        army[t.index()] += 1;
        drops.push(Drop { at, act: Act::Troop(t, get("x").unwrap().parse().unwrap(), get("z").unwrap().parse().unwrap()) });
    }
    assert!(drops.len() >= 6, "the log has the drops: {finish}");
    let raid = Raid {
        plan,
        army,
        troop_levels: sim.world().resource::<Town>().army_levels(),
        spells: vec![0; SPELLS.len()],
        spell_levels: vec![1; SPELLS.len()],
        drops,
        ..Raid::default()
    };
    let (b, o) = replay(&raid);
    let ids: Vec<String> = o.destroyed_ids.iter().map(|i| i.to_string()).collect();
    assert_eq!(field("destroyed"), format!("[{}]", ids.join(",")), "same buildings destroyed");
    assert_eq!(field("stars"), o.stars.to_string());
    assert_eq!(field("percent"), o.percent.to_string());
    assert!(o.destroyed > 0, "the raid did something: {o:?}");
    let loot: Vec<String> = b
        .targets
        .iter()
        .enumerate()
        .filter(|(_, t)| (t.paid_gold > 0 || t.paid_elixir > 0) && (t.kind != Kind::TownHall || !t.alive()))
        .map(|(i, t)| format!("[{i},{},{}]", t.paid_gold.min(t.gold), t.paid_elixir.min(t.elixir)))
        .collect();
    assert!(!loot.is_empty(), "some loot taken");
    assert_eq!(field("loot"), format!("[{}]", loot.join(",")), "same loot per holder");
    let sprung: Vec<String> = b.sprung().iter().map(|i| i.to_string()).collect();
    assert_eq!(field("sprung"), format!("[{}]", sprung.join(",")), "same traps sprung");
}

/// Migration 013: until the launch step the server answers Find a Match
/// with "soon"; the game says so and charges nothing.
#[test]
fn before_the_launch_step_find_a_match_says_soon() {
    let mut sim = signed_in(Some("0,0"));
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.world_mut().resource_mut::<Town>().gold = 600;
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(&mut sim, "match", "0,0");
    net(&mut sim, &format!("{id}\tok\t0\tsoon\t5"));
    assert!(sim.world().resource::<Ui>().toast.contains("open soon"), "{}", sim.world().resource::<Ui>().toast);
    assert_eq!(sim.world().resource::<Town>().gold, 600, "nothing charged");
    assert!(!hud_now(&sim).raiding);
}

/// One raid from Find a Match to Return home: the server's match `who`
/// (a bot looks exactly like a player), a drop, surrender, the finish
/// answered with `gold`/`grain` taken, then home.
fn raid_and_return_home(sim: &mut Sim<Village>, raid: &str, who: &str, gold: u32, grain: u32) {
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(sim, "match", "100,0");
    net(sim, &format!("{id}\tok\t1\t{raid}\t{who}\t1\t120\t24\t6\t5\t4000\t4000\t{PLAN}"));
    // Battle round 6: a "Resident NNNN" opponent shows a village name.
    assert!(hud_now(sim).raiding && hud_now(sim).raid_camp == village_logic::bots::village_name(who));
    sim.post("tap 0 10");
    sim.run(100.0);
    let id = until(sim, "begin", "100,0");
    net(sim, &format!("{id}\tok\t1"));
    sim.post("surrender");
    sim.run(200.0);
    let id = until(sim, "finish", "100,0");
    net(sim, &format!("{id}\tok\t1\t1\t50\t{gold}\t{grain}\t20\t0"));
    sim.post("home");
    sim.run(100.0);
    assert!(!hud_now(sim).raiding, "home");
}

#[test]
fn loot_lands_in_storage_after_return_home_for_a_bot_and_a_pvp_raid_capped_by_storage() {
    let mut sim = signed_in(Some("100,0"));
    let (cap_g, cap_e) = sim.world().resource::<Town>().caps();
    {
        let mut t = sim.world_mut().resource_mut::<Town>();
        t.army[0] = 20;
        t.buildings[0].mark = TRICKLE_PAUSED;
        t.gold = 600;
        t.elixir = 100;
    }
    // A bot raid ("Resident NNNN"): the loot lands when its events come.
    raid_and_return_home(&mut sim, RAID, "Resident 4821", 300, 200);
    let (g0, e0) = {
        let t = sim.world().resource::<Town>();
        (t.gold, t.elixir)
    };
    let id = until(&mut sim, "state", "100,0");
    net(&mut sim, &format!("{id}\tok\t2\t31:loot_gold:300:0:{RAID},32:loot_grain:200:0:{RAID}\t100,0\t"));
    let t = sim.world().resource::<Town>();
    assert_eq!((t.gold, t.elixir), (g0 + 300, e0 + 200), "the bot raid's loot is in storage");
    drop(t);
    let h = hud_now(&sim);
    assert_eq!((h.gold, h.elixir), (g0 + 300, e0 + 200), "and the HUD shows it");

    // A PvP raid with storage nearly full: loot fills it to the cap, no more.
    {
        let mut t = sim.world_mut().resource_mut::<Town>();
        t.gold = cap_g - 50;
        t.elixir = cap_e - 10;
    }
    raid_and_return_home(&mut sim, RAID2, "Berry Hill", 900, 800);
    let id = until(&mut sim, "state", "100,0");
    net(&mut sim, &format!("{id}\tok\t2\t41:loot_gold:900:0:{RAID2},42:loot_grain:800:0:{RAID2}\t100,0\t"));
    let t = sim.world().resource::<Town>();
    assert_eq!((t.gold, t.elixir), (cap_g, cap_e), "capped by storage");
    assert!(t.raid_applied(RAID2, "loot_gold") && t.raid_applied(RAID2, "loot_grain"));
    drop(t);
    // Late again: nothing more.
    let id = until(&mut sim, "state", "100,0");
    net(&mut sim, &format!("{id}\tok\t2\t41:loot_gold:900:0:{RAID2},42:loot_grain:800:0:{RAID2}\t100,0\t"));
    assert_eq!(sim.world().resource::<Town>().gold, cap_g);
}

#[test]
fn the_shield_badge_shows_the_hours_the_server_holds() {
    let mut sim = signed_in(Some("0,0,0"));
    assert_eq!(hud_now(&sim).pvp_shield_h, 0, "no shield");
    // Raided: get_state now carries a 14-hour shield.
    let fourteen = wall_ms(sim.world()) + 14 * 3_600_000;
    let id = until(&mut sim, "state", "0,0,0");
    net(&mut sim, &format!("{id}\tok\t2\t\t0,1,{fourteen}\t"));
    assert_eq!(hud_now(&sim).pvp_shield_h, 14);
    // 90 minutes left reads 2 (rounded up).
    let short = wall_ms(sim.world()) + 90 * 60_000;
    let id = until(&mut sim, "state", &format!("0,1,{fourteen}"));
    net(&mut sim, &format!("{id}\tok\t2\t\t0,1,{short}\t"));
    assert_eq!(hud_now(&sim).pvp_shield_h, 2);
    // A block without the shield field reads as no shield.
    let id = until(&mut sim, "state", &format!("0,1,{short}"));
    net(&mut sim, &format!("{id}\tok\t2\t\t0,1\t"));
    assert_eq!(hud_now(&sim).pvp_shield_h, 0);
    // Shielded again, then searching ends it (find_match lifts it).
    let fourteen = wall_ms(sim.world()) + 14 * 3_600_000;
    let id = until(&mut sim, "state", "0,1");
    net(&mut sim, &format!("{id}\tok\t2\t\t0,1,{fourteen}\t"));
    assert_eq!(hud_now(&sim).pvp_shield_h, 14);
    sim.world_mut().resource_mut::<Town>().gold = 600;
    sim.world_mut().resource_mut::<Town>().army[0] = 10;
    sim.post("findmatch");
    sim.run(100.0);
    let id = until(&mut sim, "match", &format!("0,1,{fourteen}"));
    net(&mut sim, &format!("{id}\tok\t0\tnone\t5"));
    assert_eq!(hud_now(&sim).pvp_shield_h, 0, "searching ended my shield");
}
