//! Onboarding slice C (ONBOARDING-SPEC C1, C2): the tour's live defence.
//! Proof 1: a level-1 Ballista beats Nell's three Cutpurses with no building
//! lost, from every side, spacing and start. Proof 3: the defence leaves the
//! village byte-identical to a run without it (the clocks' trickle is in both),
//! whatever the player tries mid-defence, and Bandit Camp still pays in full.
//! (Proof 2, the gift raid, is `onboarding_b.rs`.)

use exact_game::*;
use village_logic::battle::*;
use village_logic::economy::*;
use village_logic::fight::Fight;
use village_logic::tut::{self, Tut, DEFENCE, GIFT};
use village_logic::*;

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

/// A new player's village after Play, tour on, with the tour's Ballista built
/// (beats 2.1-2.4) and the world unlocked as beat 3.2 leaves it.
fn ballista_village() -> Sim<Village> {
    let mut sim = new_sim();
    sim.viewport(844.0, 390.0);
    net(&mut sim, "");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.post("tut on");
    sim.post("tut spot 25 21");
    sim.post("tut lock place");
    sim.post("buy cannon");
    sim.run(100.0);
    sim.post("place");
    sim.run(100.0);
    let id = sim.world().resource::<Town>().buildings.iter().find(|b| b.kind == Kind::Cannon).map(|b| b.id).expect("no Ballista");
    sim.post(format!("finish {id}"));
    sim.post("tut spot none");
    sim.post("tut lock all");
    sim.run(200.0);
    assert_eq!(tut::state_of(&sim.world().resource::<Town>(), Kind::Cannon), 2, "the Ballista is not built");
    sim
}

/// A fresh village with a finished level-1 Ballista on the tour's tile.
fn town_with_ballista() -> Town {
    let mut town = Town::new();
    let id = town.next_id;
    town.next_id += 1;
    town.buildings.push(Building { id, kind: Kind::Cannon, level: 1, x: tut::BALLISTA_SPOT.0, z: tut::BALLISTA_SPOT.1, ..Building::default() });
    town
}

/// Runs one defence as `fight::step` does (each drop lands once its tick
/// comes, then the battle steps) for up to 120 s. Returns the battle, how it
/// ended and the ticks it took.
fn defend(town: &Town, side: usize, reach: i32, spacing: u32, start: u32) -> (Battle, Option<End>, u32, usize) {
    let mut b = tut::defence_battle(town);
    let mid = tut::ballista_mid(town).expect("no Ballista");
    let mut drops = tut::defence_drops(&b, mid, side, reach, spacing, start);
    let n = drops.len();
    let mut end = None;
    while end.is_none() && b.tick < 120 * TPS {
        drops.retain(|&(at, x, z)| {
            if at > b.tick {
                return true;
            }
            tut::drop_thief(&mut b, x, z).unwrap_or_else(|e| panic!("drop on {x},{z}: {e}"));
            false
        });
        end = b.step();
    }
    let ticks = b.tick;
    (b, end, ticks, n)
}

/// C2 proof 1: for each of the 4 sides (thieves landing `DEFEND_REACH` out),
/// drop spacings 0, 10 and 30 ticks and starts 0-29 ticks; and for the tour's
/// own script (running in from `DEFEND_RUN` out to the east), spacings 0, 10,
/// 30 and the script's, starts 0-29: the defence ends Wiped with every
/// building standing, no loot, within 12 s, and the village is untouched.
#[test]
fn a_level_1_ballista_beats_three_cutpurses_from_every_side() {
    let town = town_with_ballista();
    let before = town.encode();
    let mut failures = Vec::new();
    let (mut cases, mut slowest) = (0, 0);
    // (label, side, how far out they land, spacing); label 4 is the tour's own script.
    let ring = (0..4).flat_map(|side| [0, 10, 30].map(move |sp| (side, side, tut::DEFEND_REACH, sp)));
    let script = [0, 10, 30, tut::DEFEND_SPACING].map(|sp| (4, tut::DEFEND_SIDE, tut::DEFEND_RUN, sp));
    for (label, side, reach, spacing) in ring.chain(script) {
        for start in 0..30 {
            cases += 1;
            let (b, end, ticks, n) = defend(&town, side, reach, spacing, start);
            slowest = slowest.max(ticks);
            let standing = b.targets.iter().all(|t| t.alive());
            let unhurt = b.targets.iter().all(|t| t.hp == t.max_hp);
            if n != 3 || end != Some(End::Wiped) || !standing || ticks > tut::DEFEND_LIMIT_TICKS || b.gold + b.elixir > 0 {
                failures.push(format!(
                    "side {label} spacing {spacing} start {start}: {n} drops, {end:?}, standing {standing} (unhurt {unhurt}), {:.1} s, loot {}+{}",
                    ticks as f32 / 30.0,
                    b.gold,
                    b.elixir
                ));
            }
        }
    }
    assert_eq!(town.encode(), before);
    let by: Vec<String> = (0..5)
        .flat_map(|side| [0, 10, 30, tut::DEFEND_SPACING].map(move |sp| (side, sp)))
        .map(|(side, sp)| format!("side {side} spacing {sp}: {}", failures.iter().filter(|f| f.starts_with(&format!("side {side} spacing {sp} "))).count()))
        .collect();
    assert!(failures.is_empty(), "{} of {cases} cases failed ({by:?}): {:?}", failures.len(), &failures[..failures.len().min(12)]);
    println!("defence: {cases} cases, all held, slowest {:.1} s", slowest as f32 / 30.0);
}

/// C1: the defence's battle is the village with no loot anywhere, three
/// Cutpurses in reserve, no clock; the tour's drops land east of the Ballista,
/// inside its reach.
#[test]
fn the_defence_is_the_village_with_no_loot_and_three_cutpurses() {
    let mut town = town_with_ballista();
    town.gold = 5_000;
    town.elixir = 5_000;
    for b in &mut town.buildings {
        b.banked_milli = 400_000;
    }
    let b = tut::defence_battle(&town);
    assert_eq!(b.reserve, DEFENCE.to_vec());
    assert_eq!(DEFENCE, [0, 0, 0, 3, 0, 0, 0]);
    assert!(b.untimed && !b.scouting());
    assert!(b.targets.iter().all(|t| t.gold == 0 && t.elixir == 0), "the defence must hold no loot");
    assert_eq!(b.loot_left(), (0, 0));
    assert_eq!(b.targets.len(), town.buildings.iter().filter(|b| b.level > 0).count());
    let mid = tut::ballista_mid(&town).unwrap();
    let drops = tut::defence_drops(&b, mid, tut::DEFEND_SIDE, tut::DEFEND_RUN, tut::DEFEND_SPACING, tut::DEFEND_START);
    assert_eq!(drops.len(), 3);
    for &(_, x, z) in &drops {
        let (ex, ez) = (x as f32 + 0.5 - mid.0, z as f32 + 0.5 - mid.1);
        let d = (ex * ex + ez * ez).sqrt();
        assert!(ex > 0.0 && ez < 0.0, "the tour's thieves run in from +x, -z (the screen's right): drop {x},{z}");
        assert!(d > 9.0 + 3.0, "drop {x},{z} is {d:.1} tiles out: not a few steps beyond the bolt's 9-tile reach");
        assert!(d <= tut::DEFEND_RUN as f32, "drop {x},{z} is {d:.1} tiles out");
    }
    // The generic ring (every side) lands inside the bolt's reach.
    for side in 0..4 {
        for &(_, x, z) in &tut::defence_drops(&b, mid, side, tut::DEFEND_REACH, 0, 0) {
            let d = ((x as f32 + 0.5 - mid.0).powi(2) + (z as f32 + 0.5 - mid.1).powi(2)).sqrt();
            assert!(d < 9.0, "side {side}: drop {x},{z} is {d:.1} tiles out: outside the Ballista's reach");
        }
    }
}

/// C2 proof 3 with a no-defence control: the same village, run the same time
/// without the defence, encodes byte-identical to the one that was defended,
/// even though mid-defence the player tried `surrender`, `home`, `attack 0`,
/// a troop pick and raid taps. No result, no Bandit Camp star; then the
/// tour's raid pays the camp's full 500 + 500 in both.
#[test]
fn the_defence_leaves_the_village_byte_identical_whatever_is_tried() {
    let mut sim = ballista_village();
    let mut control = ballista_village();
    assert_eq!(sim.world().resource::<Town>().encode(), control.world().resource::<Town>().encode(), "the two runs differ before the defence");
    sim.post("tut defend");
    sim.run(100.0);
    {
        let f = sim.world().resource::<Fight>();
        let b = f.battle.as_ref().expect("the defence did not start");
        assert!(f.defend && !f.pvp);
        assert_eq!(b.reserve.iter().sum::<u32>() + b.deployed, 3);
    }
    control.run(100.0);
    // The HUD: a defence, not a raid (no deploy bar, End, clock, stars or result).
    {
        let w = sim.world();
        let h = hud(w, now_ms(w), String::new());
        assert!(h.defending && !h.raiding && !h.has_result && h.deploy.is_empty() && !h.wipe);
        assert_eq!(w.resource::<Ui>().selected, 0, "the Ballista stayed selected into the defence");
    }
    sim.run(900.0);
    control.run(900.0);
    for cmd in ["surrender", "home", "attack 0", "troop 3", "tap 33 22", "tap 34 23", "devdrop", "tut raid", "tut defend"] {
        sim.post(cmd);
        sim.run(50.0);
        control.run(50.0);
    }
    assert!(sim.world().resource::<Fight>().defend, "something ended the defence early");
    for _ in 0..150 {
        sim.run(100.0);
        control.run(100.0);
    }
    let said = sim.take_messages();
    assert!(said.iter().any(|m| m == "tut defended"), "no `tut defended`: {said:?}");
    assert!(!said.iter().any(|m| m.starts_with("tut defence_lost")));
    {
        let w = sim.world();
        let f = w.resource::<Fight>();
        assert!(f.battle.is_none() && f.result.is_none() && !f.defend && f.script.is_empty(), "the defence left a battle or result behind");
        assert_eq!(w.resource::<Town>().stars[0], 0, "the defence wrote into Bandit Camp");
        assert!(!hud(w, now_ms(w), String::new()).defending);
    }
    let (a, c) = (sim.world().resource::<Town>().encode(), control.world().resource::<Town>().encode());
    assert_eq!(a, c, "the defence changed the village");
    // The tour's raid still pays Bandit Camp in full, the same in both.
    for s in [&mut sim, &mut control] {
        s.post("tut raid");
        s.run(100.0);
        for _ in 0..GIFT[0] {
            s.post("tap 22 0");
            s.run(40.0);
        }
        s.run(50_000.0);
        assert_eq!(s.world().resource::<Fight>().result.as_ref().map(|r| r.stars), Some(3));
        s.post("home");
        s.run(200.0);
        let t = s.world().resource::<Town>();
        assert_eq!((t.stars[0], t.taken_gold[0], t.taken_grain[0]), (3, 500, 500), "Bandit Camp did not pay its full 500 + 500");
    }
    assert_eq!(sim.world().resource::<Town>().encode(), control.world().resource::<Town>().encode());
}

/// `tut defend` only in the tour, only with a finished Ballista, never over a
/// raid; a refusal says so (the page never waits on it).
#[test]
fn tut_defend_is_refused_out_of_the_tour_or_without_a_ballista() {
    let mut sim = new_sim();
    net(&mut sim, "");
    sim.post("load 1795850000000 ");
    sim.run(100.0);
    sim.post("tut defend");
    sim.run(100.0);
    assert!(sim.world().resource::<Fight>().battle.is_none());
    assert!(sim.take_messages().iter().any(|m| m.starts_with("tut defence_off")));
    sim.post("tut on");
    sim.post("tut defend");
    sim.run(100.0);
    assert!(sim.world().resource::<Fight>().battle.is_none(), "a defence started with no Ballista");
    assert!(sim.take_messages().iter().any(|m| m == "tut defence_off no ballista"));
    // Over the tour's raid: refused, the raid stays.
    let mut sim = ballista_village();
    sim.post("tut raid");
    sim.run(100.0);
    sim.post("tut defend");
    sim.run(100.0);
    let f = sim.world().resource::<Fight>();
    assert!(!f.defend && f.battle.as_ref().is_some_and(|b| b.camp == 0 && b.reserve == GIFT.to_vec()));
}

/// The defence never outlives the tour's reload: `Fight` isn't saved, so a
/// reload simply has no battle, and the village is the one before it.
#[test]
fn a_reload_mid_defence_has_no_battle_and_the_same_village() {
    let mut sim = ballista_village();
    sim.post("tut defend");
    sim.run(1_500.0);
    assert!(tut::defending(sim.world()));
    // The page's kept village: the world's last `save …` (the page adds `@time`).
    let said = sim.take_messages();
    let saved = said.iter().rev().find_map(|m| m.strip_prefix("save ")).expect("no save").to_string();
    let mut again = new_sim();
    again.viewport(844.0, 390.0);
    net(&mut again, "");
    again.post(format!("load 1795850002000 {saved}@1795850001000"));
    again.run(200.0);
    assert!(again.world().resource::<Fight>().battle.is_none());
    assert_eq!(tut::state_of(&again.world().resource::<Town>(), Kind::Cannon), 2);
    assert_eq!(again.world().resource::<Town>().stars[0], 0);
    assert!(!again.world().resource::<Tut>().active, "the tour is off until the page says `tut on`");
}

/// What is drawn for buildings: each drawn building's id and its first part.
fn drawn(sim: &Sim<Village>) -> Vec<(u32, Entity)> {
    let mut d: Vec<(u32, Entity)> = sim.world().resource::<Shown>().buildings.iter().map(|d| (d.id, d.parts[0])).collect();
    d.sort_by_key(|x| x.0);
    d
}

/// The painted buildings' drawn parts (a painted one redrawn shows its 3D
/// stand-in for a moment: the flash).
fn painted(sim: &Sim<Village>) -> Vec<(u32, Entity)> {
    let w = sim.world();
    let town = w.resource::<Town>();
    drawn(sim).into_iter().filter(|(id, _)| town.get(*id).is_some_and(|b| paint::card(b.kind, b.level.max(1)).is_some())).collect()
}

/// The Ballista in two (ART chat 2026-12-09): its platform (ballista_base)
/// and its crossbow (ballista_top) at one transform; in the defence only the
/// crossbow turns, through more than one aim, while the platform stays square.
#[test]
fn only_the_ballistas_crossbow_turns_its_platform_stays_put() {
    let mut sim = ballista_village();
    sim.run(1_000.0);
    // The Ballista's platform and crossbow as drawn now (the defence may draw it afresh).
    let halves = |sim: &Sim<Village>| {
        let w = sim.world();
        let id = w.resource::<Town>().buildings.iter().find(|b| b.kind == Kind::Cannon).unwrap().id;
        let shown = w.resource::<Shown>();
        let d = shown.buildings.iter().find(|d| d.id == id).expect("the Ballista is drawn");
        (d.parts[1], d.parts[BALLISTA_TOP])
    };
    let mesh = |sim: &Sim<Village>, e: Entity| sim.world().get::<Mesh>(e).map(|m| m.clone());
    let at = |sim: &Sim<Village>, e: Entity| sim.world().get::<Transform>(e).map(|t| *t).unwrap();
    let (base, top) = halves(&sim);
    assert_eq!(mesh(&sim, base), Some(Mesh::asset("ballista_base.model")));
    assert_eq!(mesh(&sim, top), Some(Mesh::asset("ballista_top.model")));
    let (b0, t0) = (at(&sim, base), at(&sim, top));
    assert_eq!((b0.position, b0.scale), (t0.position, t0.scale), "the two halves are drawn at one transform");
    sim.post("tut defend");
    let (mut yaws, mut turned, mut frames_turret) = (Vec::<f32>::new(), false, 0);
    for frame in 0..(10 * 30) {
        sim.run(1000.0 / 30.0);
        let (base, top) = halves(&sim);
        assert_eq!(mesh(&sim, base), Some(Mesh::asset("ballista_base.model")), "frame {frame}");
        assert_eq!(mesh(&sim, top), Some(Mesh::asset("ballista_top.model")), "frame {frame}");
        assert_eq!(at(&sim, base), b0, "frame {frame}: the platform moved or turned");
        let w = sim.world();
        if let Some(t) = w.resource::<Fight>().turrets.first() {
            frames_turret += 1;
            assert_eq!(t.parts, vec![top], "frame {frame}: the turret turns something other than the crossbow");
            turned |= at(&sim, top).rotation != t0.rotation;
            if yaws.iter().all(|y| (y - t.yaw).abs() > 0.2) {
                yaws.push(t.yaw);
            }
        }
    }
    assert!(frames_turret > 30, "the Ballista was a turret for only {frames_turret} frames");
    assert!(yaws.len() >= 2, "the crossbow never aimed two ways: {yaws:?}");
    assert!(turned, "the crossbow model never turned");
}

/// The frame check (a stand-in flash at the defence's end): sampled every
/// frame from before the defence to well after it, the buildings drawn are
/// exactly the player's own (never the battle's copies), no stand-in is ever
/// waiting to swap, and every painted building is the very same drawing
/// throughout; the Ballista is drawn turning (a turret) while it fights. The
/// camera glides toward the fight and comes back to where it was.
#[test]
fn the_village_stays_drawn_every_frame_of_the_defence() {
    let mut sim = ballista_village();
    sim.run(1_000.0);
    let own: Vec<u32> = {
        let mut ids: Vec<u32> = sim.world().resource::<Town>().buildings.iter().map(|b| b.id).collect();
        ids.sort();
        ids
    };
    let before = drawn(&sim);
    let cards = painted(&sim);
    assert!(!cards.is_empty(), "no painted building to watch");
    assert_eq!(before.iter().map(|d| d.0).collect::<Vec<_>>(), own, "the village isn't drawn before the defence");
    let (pan0, zoom0) = {
        let v = sim.world().resource::<CamView>();
        ((v.pan_x, v.pan_z), v.zoom)
    };
    sim.post("tut defend");
    let (mut frames, mut turned, mut moved, mut closest) = (0, false, false, zoom0);
    for _ in 0..(14 * 30) {
        sim.run(1000.0 / 30.0);
        frames += 1;
        let ids: Vec<u32> = drawn(&sim).iter().map(|d| d.0).collect();
        assert_eq!(ids, own, "frame {frames}: buildings other than the village's own are drawn");
        assert!(sim.world().resource::<Shown>().swaps.is_empty(), "frame {frames}: a stand-in is drawn (waiting to swap)");
        assert_eq!(painted(&sim), cards, "frame {frames}: a painted building was redrawn (its stand-in flashes)");
        let w = sim.world();
        if tut::defending(w) {
            turned |= !w.resource::<Fight>().turrets.is_empty();
            let v = w.resource::<CamView>();
            moved |= (v.pan_x - pan0.0).abs() + (v.pan_z - pan0.1).abs() > 1.0;
            closest = closest.min(v.zoom);
        }
    }
    assert!(!tut::defending(sim.world()), "the defence was still on after 14 s");
    assert!(turned, "the village's Ballista was never a turret during the defence");
    assert!(moved, "the camera never framed the fight");
    let v = sim.world().resource::<CamView>();
    assert!((v.pan_x - pan0.0).abs() + (v.pan_z - pan0.1).abs() < 0.05, "the camera did not come home: {:?} vs {pan0:?}", (v.pan_x, v.pan_z));
    // Polish 5: the fight is framed closer than home, and the zoom comes back too.
    assert!(closest < zoom0 * 0.85, "the camera never closed in on the fight: {closest} vs {zoom0}");
    assert!((v.zoom - zoom0).abs() < 0.01, "the zoom did not come home: {} vs {zoom0}", v.zoom);
}

/// Polish 5: the camera frames the fight close. At both phone sizes, once
/// it has glided in (1.5 s), the Ballista and every standing thief are on
/// screen below the band and clear of the edges, and the Ballista and where
/// the thieves land are at least 45% of the screen's width apart.
#[test]
fn the_camera_frames_the_fight_close_on_phones() {
    for (vw, vh) in [(844.0, 390.0), (667.0, 375.0)] {
        let mut sim = ballista_village();
        sim.viewport(vw, vh);
        sim.run(500.0);
        let (mid, drops) = {
            let town = sim.world().resource::<Town>();
            let mid = tut::ballista_mid(&town).unwrap();
            let b = tut::defence_battle(&town);
            (mid, tut::defence_drops(&b, mid, tut::DEFEND_SIDE, tut::DEFEND_RUN, tut::DEFEND_SPACING, tut::DEFEND_START))
        };
        let half = GRID as f32 / 2.0;
        let world = |x: f32, z: f32| Vec3::new(x - half, 0.3, z - half);
        sim.post("tut defend");
        let (mut ms, mut checked, mut apart) = (0.0, 0, f32::MAX);
        while ms < 6_000.0 {
            sim.run(1000.0 / 30.0);
            ms += 1000.0 / 30.0;
            if ms < 1_500.0 || !tut::defending(sim.world()) {
                continue;
            }
            let w = sim.world();
            let v = w.resource::<CamView>();
            let view = Vec2::new(vw, vh);
            let at = |p: Vec3| screen_at(view, p, &v).expect("in front of the camera");
            let mut spots = vec![("Ballista", at(world(mid.0, mid.1)))];
            if let Some(b) = w.resource::<Fight>().battle.as_ref() {
                for u in b.units.iter().filter(|u| u.alive()) {
                    spots.push(("thief", at(world(u.x as f32 / MILLI as f32, u.z as f32 / MILLI as f32))));
                }
            }
            for (what, s) in &spots {
                assert!(s.x >= 30.0 && s.x <= vw - 30.0 && s.y >= 56.0 && s.y <= vh - 20.0, "{vw}x{vh} at {ms:.0} ms: the {what} is drawn at {s:?}, off the framed fight");
            }
            let (_, x, z) = drops[drops.len() / 2];
            let d = at(world(x as f32 + 0.5, z as f32 + 0.5)).distance(at(world(mid.0, mid.1)));
            apart = apart.min(d / vw);
            checked += 1;
        }
        assert!(checked > 60, "the defence was not checked long enough");
        assert!(apart >= 0.45, "{vw}x{vh}: the Ballista and the thieves' landing are only {:.0}% of the screen apart (framed too far out)", apart * 100.0);
        println!("{vw}x{vh}: Ballista to landing {:.0}% of the screen's width", apart * 100.0);
    }
}

/// Polish 5: in the tour's own defence each thief runs a few tiles toward
/// the village before it falls (never shot where it lands), every fallen
/// thief fades out before the defence ends (bodies never wait for the end),
/// and the whole fight, fade included, is over in under 8 s.
#[test]
fn the_thieves_run_in_then_fall_and_fade_and_the_fight_is_short() {
    let mut sim = ballista_village();
    sim.run(500.0);
    let _ = sim.take_messages();
    sim.post("tut defend");
    // Per battle unit: where it landed (milli-tiles) and where it fell.
    let mut landed: Vec<(i64, i64)> = Vec::new();
    let mut fell: Vec<Option<(i64, i64)>> = Vec::new();
    let mut faded_out = vec![false; 3];
    let mut faded_before_end = 0;
    let mut ms = 0.0;
    let mut over_at = None;
    while ms < 12_000.0 {
        sim.run(1000.0 / 30.0);
        ms += 1000.0 / 30.0;
        {
            let w = sim.world();
            let f = w.resource::<Fight>();
            if let Some(b) = f.battle.as_ref() {
                for (i, u) in b.units.iter().enumerate() {
                    if i >= landed.len() {
                        landed.push((u.x, u.z));
                        fell.push(None);
                    }
                    if !u.alive() && fell[i].is_none() {
                        fell[i] = Some((u.x, u.z));
                    }
                }
                for (i, k) in f.fade.iter().enumerate().take(3) {
                    if *k <= 0.0 && !faded_out[i] {
                        faded_out[i] = true;
                        faded_before_end += 1;
                    }
                }
            }
        }
        if over_at.is_none() && sim.take_messages().iter().any(|m| m == "tut defended") {
            over_at = Some(ms);
        }
    }
    let over_at = over_at.expect("the defence never said `tut defended`");
    assert_eq!(landed.len(), 3, "three thieves land");
    for (i, (&(x0, z0), at)) in landed.iter().zip(&fell).enumerate() {
        let (x1, z1) = at.unwrap_or_else(|| panic!("thief {i} never fell"));
        let run = (((x1 - x0) as f64).powi(2) + ((z1 - z0) as f64).powi(2)).sqrt() / MILLI as f64;
        assert!(run >= 3.0, "thief {i} ran only {run:.1} tiles before falling (shot where it landed)");
        println!("thief {i} ran {run:.1} tiles");
    }
    assert_eq!(faded_before_end, 3, "a fallen thief stayed on the grass until the end: {faded_out:?}");
    assert!(over_at < 8_000.0, "the defence took {:.1} s", over_at / 1000.0);
    println!("defence: over at {:.1} s", over_at / 1000.0);
}

#[test]
fn slice_c_keeps_the_save_contract_at_23() {
    assert_eq!(SAVE_CONTRACT, 23);
}
