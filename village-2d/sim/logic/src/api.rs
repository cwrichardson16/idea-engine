//! State snapshot and commands for the 2D shell. One JSON function, so the
//! wasm build stays a handful of C exports (the same shape as `village/referee`).

use std::cell::RefCell;

use serde_json::{json, Value};

use crate::battle::{Battle, Plan, BATTLE_TICKS, SCOUT_TICKS};
use crate::dir8;
use crate::door::{self, raid_from_json};
use crate::economy::{Kind, Res, Spell, Town, Troop, GRID, KINDS, TROOPS};
use crate::heroes::Hero;
use crate::layout::Plan as EditPlan;
use crate::heroes::HEROES;
use crate::referee::{self, Act, Raid, MAX_STEPS};
use crate::screens::{self, pic};

struct Session {
    town: Town,
    now: u64,
    battle: Option<Battle>,
    raid: Option<Raid>,
    steps: u32,
    next: usize,
    refused: u32,
    /// A raid the player is dropping into (loot is credited on End). A sample
    /// replay is not live: it only checks the referee.
    live: bool,
    /// Last wall placed, so the next one continues the chain.
    chain: Option<(i32, i32)>,
    edit: Option<EditPlan>,
    edit_backup: Option<Town>,
    /// Campaign level in progress, if this raid is one.
    camp: Option<usize>,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            town: Town::new(),
            now: 0,
            battle: None,
            raid: None,
            steps: 0,
            next: 0,
            refused: 0,
            live: false,
            chain: None,
            edit: None,
            edit_backup: None,
            camp: None,
        }
    }
}

thread_local! {
    static SESSION: RefCell<Session> = RefCell::new(Session::default());
}

pub fn call_json(text: &str) -> String {
    SESSION.with(|s| dispatch(&mut s.borrow_mut(), text))
}

fn dispatch(s: &mut Session, text: &str) -> String {
    let v: Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(e) => return json!({"error": e.to_string()}).to_string(),
    };
    let op = v.get("op").and_then(Value::as_str).unwrap_or("");
    match op {
        "load" => {
            let text = v.get("text").and_then(Value::as_str).unwrap_or("");
            match load_kept(text) {
                Ok((now, town)) => {
                    s.town = town;
                    s.now = now;
                    s.battle = None;
                    s.raid = None;
                    s.live = false;
                    snapshot(s)
                }
                Err(e) => json!({"error": e}).to_string(),
            }
        }
        "snapshot" => snapshot(s),
        "can_place" => {
            let (kind, x, z) = match place_args(&v) {
                Ok(a) => a,
                Err(e) => return json!({"ok": false, "error": e}).to_string(),
            };
            match s.town.can_place(kind, x, z) {
                Ok(()) => json!({"ok": true}).to_string(),
                Err(e) => json!({"ok": false, "error": e}).to_string(),
            }
        }
        "place" => {
            let (kind, x, z) = match place_args(&v) {
                Ok(a) => a,
                Err(e) => return json!({"ok": false, "error": e}).to_string(),
            };
            match s.town.place(kind, x, z, s.now) {
                Ok(id) => {
                    let mut snap: Value = serde_json::from_str(&snapshot(s)).unwrap();
                    snap["ok"] = json!(true);
                    snap["id"] = json!(id);
                    if kind == Kind::Wall {
                        if let Some(b) = s.town.get(id) {
                            let dir = s.chain.map(|(lx, lz)| (b.x - lx, b.z - lz)).unwrap_or((1, 0));
                            let (bx, bz) = (b.x, b.z);
                            s.chain = Some((bx, bz));
                            if let Some((nx, nz)) = s.town.next_wall_spot(bx, bz, dir) {
                                snap["nextX"] = json!(nx);
                                snap["nextZ"] = json!(nz);
                            }
                        }
                    } else {
                        s.chain = None;
                    }
                    snap.to_string()
                }
                Err(e) => json!({"ok": false, "error": e}).to_string(),
            }
        }
        "can_move" => {
            let id = v.get("id").and_then(Value::as_u64).unwrap_or(0) as u32;
            let x = v.get("x").and_then(Value::as_i64).unwrap_or(0) as i32;
            let z = v.get("z").and_then(Value::as_i64).unwrap_or(0) as i32;
            match s.town.can_move(id, x, z) {
                Ok(()) => json!({"ok": true}).to_string(),
                Err(e) => json!({"ok": false, "error": e}).to_string(),
            }
        }
        "move" => {
            let id = v.get("id").and_then(Value::as_u64).unwrap_or(0) as u32;
            let x = v.get("x").and_then(Value::as_i64).unwrap_or(0) as i32;
            let z = v.get("z").and_then(Value::as_i64).unwrap_or(0) as i32;
            match s.town.move_to(id, x, z) {
                Ok(()) => {
                    let mut snap: Value = serde_json::from_str(&snapshot(s)).unwrap();
                    snap["ok"] = json!(true);
                    snap.to_string()
                }
                Err(e) => json!({"ok": false, "error": e}).to_string(),
            }
        }
        "replay" => match v.get("raid") {
            Some(raid) => door::replay_json(&raid.to_string()),
            None => json!({"error": "missing raid"}).to_string(),
        },
        "battle" => match v.get("raid") {
            Some(raid) => match raid_from_json(&raid.to_string()) {
                Ok(raid) => {
                    s.battle = Some(referee::start(&raid));
                    s.raid = Some(raid);
                    s.steps = 0;
                    s.next = 0;
                    s.refused = 0;
                    s.live = false;
                    s.town = Town::new();
                    frame(s)
                }
                Err(e) => json!({"error": e}).to_string(),
            },
            None => json!({"error": "missing raid"}).to_string(),
        },
        "step" => {
            let n = v.get("n").and_then(Value::as_u64).unwrap_or(1) as u32;
            step_n(s, n);
            frame(s)
        }
        "bench" => bench_report(),
        "showcase_raid" => showcase_raid(s),
        "catalog" => catalog(s),
        "inspect" => {
            let id = v.get("id").and_then(Value::as_u64).unwrap_or(0) as u32;
            inspect(s, id)
        }
        "upgrade" => {
            let id = v.get("id").and_then(Value::as_u64).unwrap_or(0) as u32;
            match s.town.upgrade(id, s.now) {
                Ok(()) => tagged(snapshot(s), true, None),
                Err(e) => json!({"ok": false, "error": e}).to_string(),
            }
        }
        "collect" => {
            let id = v.get("id").and_then(Value::as_u64).unwrap_or(0) as u32;
            let n = s.town.collect(id, s.now);
            let mut snap: Value = serde_json::from_str(&snapshot(s)).unwrap();
            snap["ok"] = json!(true);
            snap["collected"] = json!(n);
            snap.to_string()
        }
        "army" => army(s),
        "train" => {
            let key = v.get("troop").and_then(Value::as_str).unwrap_or("");
            let Some(t) = Troop::from_key(key) else {
                return json!({"ok": false, "error": "unknown troop"}).to_string();
            };
            match s.town.train(t, s.now) {
                Ok(()) => tagged(army(s), true, None),
                Err(e) => json!({"ok": false, "error": e}).to_string(),
            }
        }
        "raid_town" => {
            let plan = plan_of(&s.town, s.now);
            let mut army = s.town.army.clone();
            if army.len() < TROOPS.len() {
                army.resize(TROOPS.len(), 0);
            }
            if army.iter().all(|n| *n == 0) {
                return json!({"ok": false, "error": "No troops trained"}).to_string();
            }
            let mut b = Battle::on(&plan, army, 0);
            b.troop_levels = s.town.troop_levels.clone();
            b = b.with_spells(s.town.spells.clone(), s.town.spell_levels.clone()).with_heroes(s.town.battle_heroes());
            s.battle = Some(b);
            s.camp = None;
            s.raid = Some(Raid::default());
            s.steps = 0;
            s.next = 0;
            s.refused = 0;
            s.live = true;
            frame(s)
        }
        "deploy" => {
            let key = v.get("troop").and_then(Value::as_str).unwrap_or("fighter");
            let Some(t) = Troop::from_key(key) else {
                return json!({"ok": false, "error": "unknown troop"}).to_string();
            };
            let x = v.get("x").and_then(Value::as_i64).unwrap_or(0) as i32;
            let z = v.get("z").and_then(Value::as_i64).unwrap_or(0) as i32;
            let Some(b) = s.battle.as_mut() else {
                return json!({"ok": false, "error": "no battle"}).to_string();
            };
            match b.deploy(t, x, z) {
                Ok(()) => frame(s),
                Err(e) => json!({"ok": false, "error": e}).to_string(),
            }
        }
        "end_raid" => end_raid(s),
        "tick" => {
            let ms = v.get("ms").and_then(Value::as_u64).unwrap_or(0).min(60_000);
            s.now = s.now.saturating_add(ms);
            s.town.settle(s.now);
            snapshot(s)
        }
        "encode" => json!({"text": format!("v2|{}|{}@0", s.now, s.town.encode())}).to_string(),
        "fresh" => {
            s.town = Town::new();
            s.now = 3_600_000;
            s.town.settle(s.now);
            s.battle = None;
            s.raid = None;
            s.live = false;
            s.edit = None;
            snapshot(s)
        }
        "campaign" => campaign_json(s),
        "raid_camp" => raid_camp(s, v.get("n").and_then(Value::as_u64).unwrap_or(0) as usize),
        "lab" => lab_json(s),
        "research" => {
            let key = v.get("troop").and_then(Value::as_str).unwrap_or("");
            let done = if let Some(t) = Troop::from_key(key) {
                s.town.start_research(t, s.now)
            } else if let Some(sp) = Spell::from_key(key) {
                s.town.start_spell_research(sp, s.now)
            } else {
                Err("unknown research".into())
            };
            match done {
                Ok(()) => tagged(lab_json(s), true, None),
                Err(e) => json!({"ok": false, "error": e}).to_string(),
            }
        }
        "brew" => {
            let key = v.get("spell").and_then(Value::as_str).unwrap_or("");
            let Some(sp) = Spell::from_key(key) else {
                return json!({"ok": false, "error": "unknown spell"}).to_string();
            };
            match s.town.brew(sp, s.now) {
                Ok(()) => tagged(army(s), true, None),
                Err(e) => json!({"ok": false, "error": e}).to_string(),
            }
        }
        "cast" => {
            let key = v.get("spell").and_then(Value::as_str).unwrap_or("thunderbolt");
            let Some(sp) = Spell::from_key(key) else {
                return json!({"ok": false, "error": "unknown spell"}).to_string();
            };
            let x = v.get("x").and_then(Value::as_i64).unwrap_or(0) as i32;
            let z = v.get("z").and_then(Value::as_i64).unwrap_or(0) as i32;
            let Some(b) = s.battle.as_mut() else {
                return json!({"ok": false, "error": "no battle"}).to_string();
            };
            match b.cast(sp, x, z) {
                Ok(()) => frame(s),
                Err(e) => json!({"ok": false, "error": e}).to_string(),
            }
        }
        "hero" => hero_json(s),
        "level_hero" => match s.town.level_hero(Hero::DragonKnight) {
            Ok(level) => {
                let mut body: Value = serde_json::from_str(&hero_json(s)).unwrap();
                body["ok"] = json!(true);
                body["level"] = json!(level);
                body.to_string()
            }
            Err(e) => json!({"ok": false, "error": e}).to_string(),
        },
        "deploy_hero" => {
            let x = v.get("x").and_then(Value::as_i64).unwrap_or(0) as i32;
            let z = v.get("z").and_then(Value::as_i64).unwrap_or(0) as i32;
            let Some(b) = s.battle.as_mut() else {
                return json!({"ok": false, "error": "no battle"}).to_string();
            };
            match b.deploy_hero(Hero::DragonKnight, x, z) {
                Ok(()) => frame(s),
                Err(e) => json!({"ok": false, "error": e}).to_string(),
            }
        }
        "layout_begin" => {
            s.edit_backup = Some(s.town.clone());
            s.edit = Some(EditPlan::home(&s.town));
            json!({"ok": true, "spots": s.town.buildings.len()}).to_string()
        }
        "layout_put" => {
            let id = v.get("id").and_then(Value::as_u64).unwrap_or(0) as u32;
            let x = v.get("x").and_then(Value::as_i64).unwrap_or(0) as i32;
            let z = v.get("z").and_then(Value::as_i64).unwrap_or(0) as i32;
            let Some(plan) = s.edit.as_mut() else {
                return json!({"ok": false, "error": "not editing"}).to_string();
            };
            match plan.put(id, x, z) {
                Ok(()) => {
                    if let Some(b) = s.town.buildings.iter_mut().find(|b| b.id == id) {
                        b.x = x;
                        b.z = z;
                    }
                    tagged(snapshot(s), true, None)
                }
                Err(e) => json!({"ok": false, "error": e}).to_string(),
            }
        }
        "layout_apply" => {
            let Some(plan) = s.edit.take() else {
                return json!({"ok": false, "error": "not editing"}).to_string();
            };
            match plan.apply(&mut s.town) {
                Ok(()) => {
                    s.edit_backup = None;
                    tagged(snapshot(s), true, None)
                }
                Err(e) => {
                    s.edit = Some(plan);
                    json!({"ok": false, "error": e}).to_string()
                }
            }
        }
        "layout_cancel" => {
            if let Some(town) = s.edit_backup.take() {
                s.town = town;
            }
            s.edit = None;
            snapshot(s)
        }
        other => json!({"error": format!("unknown op {other}")}).to_string(),
    }
}

fn place_args(v: &Value) -> Result<(Kind, i32, i32), String> {
    let key = v.get("kind").and_then(Value::as_str).ok_or("missing kind")?;
    let kind = Kind::from_key(key).ok_or_else(|| format!("unknown kind {key}"))?;
    let x = v.get("x").and_then(Value::as_i64).ok_or("missing x")? as i32;
    let z = v.get("z").and_then(Value::as_i64).ok_or("missing z")? as i32;
    Ok((kind, x, z))
}

/// `v2|<ms>|<town>@<wall>`, the grown-village `0 v2|…` line, or a bare town.
pub fn load_kept(text: &str) -> Result<(u64, Town), String> {
    let text = text.trim().strip_prefix("0 ").unwrap_or(text.trim());
    if let Some((ms, _, town)) = crate::read_kept(text) {
        return Ok((ms, town));
    }
    if let Some(rest) = text.strip_prefix("v2|").or_else(|| text.strip_prefix("v1|")) {
        if let Some((ms, town)) = rest.split_once('|') {
            let town = town.split_once('@').map(|(t, _)| t).unwrap_or(town);
            let ms = ms.parse::<u64>().map_err(|_| "bad village time")?;
            let town = Town::decode(town).ok_or("town text does not decode")?;
            return Ok((ms, town));
        }
    }
    Town::decode(text).map(|t| (0, t)).ok_or_else(|| "not a village save".into())
}

fn snapshot(s: &Session) -> String {
    let buildings: Vec<Value> = s
        .town
        .buildings
        .iter()
        .map(|b| {
            json!({
                "id": b.id,
                "kind": b.kind.key(),
                "pic": pic(b.kind),
                "level": b.level,
                "x": b.x,
                "z": b.z,
                "size": b.kind.size(),
                "name": b.kind.name(),
                "busy": b.busy(),
                "collect": b.waiting(s.now),
            })
        })
        .collect();
    json!({
        "mode": "town",
        "gold": s.town.gold,
        "grain": s.town.elixir,
        "gems": s.town.gems,
        "knowledge": s.town.knowledge,
        "keep": s.town.town_hall_level(),
        "builders": s.town.builders(),
        "buildersBusy": s.town.builders_busy(),
        "grid": GRID,
        "now": s.now,
        "buildings": buildings,
    })
    .to_string()
}

fn step_n(s: &mut Session, n: u32) {
    let Some(raid) = s.raid.clone() else { return };
    let Some(b) = s.battle.as_mut() else { return };
    for _ in 0..n {
        while let Some(d) = raid.drops.get(s.next).filter(|d| d.at <= s.steps) {
            s.next += 1;
            let ok = match d.act {
                Act::Troop(t, x, z) => b.deploy(t, x, z).is_ok(),
                Act::Spell(sp, x, z) => b.cast(sp, x, z).is_ok(),
                Act::Surrender => {
                    b.surrender();
                    true
                }
            };
            s.refused += u32::from(!ok);
        }
        if b.over || s.steps >= MAX_STEPS {
            break;
        }
        b.step();
        s.steps += 1;
    }
}

fn frame(s: &Session) -> String {
    let Some(b) = s.battle.as_ref() else {
        return json!({"error": "no battle"}).to_string();
    };
    let buildings: Vec<Value> = b
        .targets
        .iter()
        .map(|t| {
            json!({
                "kind": t.kind.key(),
                "pic": pic(t.kind),
                "level": t.level,
                "x": t.x,
                "z": t.z,
                "size": t.kind.size(),
                "hp": t.hp.max(0),
                "maxHp": t.max_hp,
                "alive": t.alive(),
                "hidden": t.hidden(),
                "scores": t.kind.scores(),
            })
        })
        .collect();
    let units: Vec<Value> = b
        .units
        .iter()
        .enumerate()
        .map(|(i, u)| {
            let (fx, fz, act) = unit_face(b, u);
            let max_hp = unit_max_hp(b, u);
            json!({
                "i": i,
                "troop": u.troop.key(),
                "x": u.x,
                "z": u.z,
                "hp": u.hp.max(0),
                "maxHp": max_hp,
                "dir": dir8(fx, fz),
                "act": act,
                "hero": u.hero > 0,
                "alive": u.alive(),
            })
        })
        .collect();
    let shots: Vec<Value> = b
        .shots
        .iter()
        .map(|sh| {
            json!({
                "fromX": sh.from_x, "fromZ": sh.from_z,
                "toX": sh.to_x, "toZ": sh.to_z,
                "ticks": sh.ticks, "ball": sh.ball, "magic": sh.magic, "lob": sh.lob,
            })
        })
        .collect();
    let blasts: Vec<Value> = b.blasts.iter().map(|bl| json!({"x": bl.x, "z": bl.z, "kind": bl.kind.key()})).collect();
    json!({
        "mode": "battle",
        "tick": b.tick,
        "steps": s.steps,
        "over": b.over,
        "percent": b.percent(),
        "stars": b.stars(),
        "destroyed": b.destroyed(),
        "buildingsN": b.buildings(),
        "gold": b.gold,
        "grain": b.elixir,
        "refused": s.refused,
        "grid": GRID,
        "buildings": buildings,
        "units": units,
        "shots": shots,
        "blasts": blasts,
    })
    .to_string()
}

fn unit_face(b: &Battle, u: &crate::battle::Unit) -> (i64, i64, &'static str) {
    if !u.alive() {
        return (0, 1, "dead");
    }
    let Some(ti) = u.wall.or(u.target) else {
        return (0, 1, "walk");
    };
    let Some(t) = b.targets.get(ti as usize) else {
        return (0, 1, "walk");
    };
    let (cx, cz) = t.centre();
    let (dx, dz) = (cx - u.x, cz - u.z);
    let dist2 = dx * dx + dz * dz;
    let (_, _, _, _, reach) = unit_stats(b, u);
    let limit = reach + t.half() + 150;
    let act = if dist2 <= limit * limit { "attack" } else { "walk" };
    (dx, dz, act)
}

fn unit_stats(b: &Battle, u: &crate::battle::Unit) -> (i32, i32, u32, i64, i64) {
    match u.hero.checked_sub(1).and_then(|i| HEROES.get(i as usize)) {
        Some(h) => h.stats(u.hero_level),
        None => crate::battle::troop_stats(u.troop, b.troop_levels.get(u.troop.index()).copied().unwrap_or(1).max(1)),
    }
}

fn unit_max_hp(b: &Battle, u: &crate::battle::Unit) -> i32 {
    unit_stats(b, u).0.max(1)
}

/// `Battle::step` plus a JSON frame, 40 footmen, release-timed on native.
pub fn bench_report() -> String {
    let plan = vec![Plan {
        kind: Kind::TownHall,
        level: 5,
        x: 18,
        z: 18,
        gold: 2_000,
        elixir: 2_000,
    }];
    let mut army = vec![0u32; TROOPS.len()];
    army[Troop::Fighter.index()] = 40;
    let mut b = Battle::on(&plan, army, 0);
    let mut landed = 0u32;
    for i in 0..40 {
        let x = (i % 20) as i32;
        let z = if i < 20 { 0 } else { GRID - 1 };
        if b.deploy(Troop::Fighter, x, z).is_ok() {
            landed += 1;
        }
    }
    let steps = 30u32;
    let started = std::time::Instant::now();
    for _ in 0..steps {
        b.step();
        let _ = bench_frame(&b);
    }
    let us = started.elapsed().as_micros() / u128::from(steps.max(1));
    json!({
        "troops": landed,
        "steps": steps,
        "us_per_tick": us,
        "ms_per_tick": (us as f64) / 1000.0,
        "fits_33ms": us < 33_000,
        "battle_ticks": BATTLE_TICKS,
        "scout_ticks": SCOUT_TICKS,
    })
    .to_string()
}

/// A mid-fight on the loaded village, for the viewer. Not a referee fixture.
/// The army and the drops are fixed so a full Keep shows a real battle.
fn showcase_raid(s: &mut Session) -> String {
    let plan = plan_of(&s.town, s.now);
    let mut army = vec![0u32; TROOPS.len()];
    army[Troop::Fighter.index()] = 60;
    army[Troop::Archer.index()] = 36;
    army[Troop::Brute.index()] = 8;
    army[Troop::Wizard.index()] = 8;
    let mut b = Battle::on(&plan, army, 0);
    b.troop_levels = vec![4u8; TROOPS.len()];
    for z in [-2_i32, -1, 0] {
        for x in -2..46 {
            if b.reserve.get(Troop::Fighter.index()).copied().unwrap_or(0) == 0 {
                break;
            }
            let _ = b.deploy(Troop::Fighter, x, z);
        }
    }
    for x in [-2_i32, 46] {
        for z in 2..40 {
            if b.reserve.get(Troop::Archer.index()).copied().unwrap_or(0) == 0 {
                break;
            }
            let _ = b.deploy(Troop::Archer, x, z);
        }
    }
    for x in [8_i32, 14, 20, 26, 32, 38] {
        let _ = b.deploy(Troop::Brute, x, -2);
    }
    for x in [6_i32, 12, 18, 24, 30, 36, 42] {
        let _ = b.deploy(Troop::Wizard, x, -1);
    }
    let mut steps = 0u32;
    while steps < 900 && !b.over {
        b.step();
        steps += 1;
        if steps >= 200 && b.destroyed() >= 6 {
            break;
        }
    }
    s.battle = Some(b);
    s.raid = Some(Raid::default());
    s.steps = steps;
    s.next = 0;
    s.refused = 0;
    s.live = false;
    s.camp = None;
    frame(s)
}

fn campaign_json(s: &Session) -> String {
    let levels: Vec<Value> = crate::battle::CAMPAIGN
        .iter()
        .enumerate()
        .map(|(n, l)| {
            let (gold, grain) = s.town.loot_left(n);
            json!({
                "n": n,
                "name": l.name,
                "region": l.region,
                "keep": l.keep,
                "gold": gold,
                "grain": grain,
                "stars": s.town.stars.get(n).copied().unwrap_or(0),
                "x": crate::battle::map_x(n),
            })
        })
        .collect();
    json!({"levels": levels}).to_string()
}

fn raid_camp(s: &mut Session, n: usize) -> String {
    if n >= crate::battle::CAMPAIGN.len() {
        return json!({"ok": false, "error": "no such camp"}).to_string();
    }
    let mut army = s.town.army.clone();
    if army.len() < TROOPS.len() {
        army.resize(TROOPS.len(), 0);
    }
    if army.iter().all(|c| *c == 0) {
        return json!({"ok": false, "error": "No troops trained"}).to_string();
    }
    let levels = if s.town.troop_levels.is_empty() {
        vec![1u8; TROOPS.len()]
    } else {
        s.town.troop_levels.clone()
    };
    let b = crate::battle::Battle::level(n, (s.town.taken_gold.get(n).copied().unwrap_or(0), s.town.taken_grain.get(n).copied().unwrap_or(0)), levels, army)
        .with_spells(s.town.spells.clone(), s.town.spell_levels.clone())
        .with_heroes(s.town.battle_heroes());
    s.battle = Some(b);
    s.raid = Some(Raid::default());
    s.steps = 0;
    s.next = 0;
    s.refused = 0;
    s.live = true;
    s.camp = Some(n);
    frame(s)
}

fn lab_json(s: &Session) -> String {
    let rows: Vec<Value> = screens::research_rows(&s.town)
        .into_iter()
        .map(|r| json!({"key": r.key, "name": r.name, "level": r.level, "cost": r.cost, "time": r.time, "next": r.next}))
        .collect();
    json!({
        "rows": rows,
        "left": crate::duration(s.town.research_left(s.now).div_ceil(1000)),
        "running": s.town.research_left(s.now) > 0,
    })
    .to_string()
}

fn hero_json(s: &Session) -> String {
    let h = Hero::DragonKnight;
    let level = s.town.hero_level(h);
    let cost = h.lore_cost(level).unwrap_or(0);
    json!({
        "name": "Dragon Knight",
        "level": level,
        "cap": h.cap(s.town.town_hall_level()),
        "lore": s.town.lore,
        "cost": cost,
        "error": s.town.can_level_hero(h).err().unwrap_or_default(),
    })
    .to_string()
}

fn res_key(r: Res) -> &'static str {
    match r {
        Res::Gold => "gold",
        Res::Elixir => "grain",
        Res::Gems => "gems",
    }
}

fn tagged(body: String, ok: bool, err: Option<&str>) -> String {
    let mut v: Value = serde_json::from_str(&body).unwrap_or(json!({}));
    v["ok"] = json!(ok);
    if let Some(e) = err {
        v["error"] = json!(e);
    }
    v.to_string()
}

fn catalog(s: &Session) -> String {
    let th = s.town.town_hall_level();
    let kinds: Vec<Value> = KINDS
        .iter()
        .copied()
        .map(|k| {
            let (r, n) = s.town.price(k);
            let err = s.town.can_buy(k).err();
            json!({
                "kind": k.key(),
                "name": k.name(),
                "pic": pic(k),
                "size": k.size(),
                "res": res_key(r),
                "cost": n,
                "count": s.town.count(k),
                "max": k.max_count(th),
                "ok": err.is_none(),
                "error": err.unwrap_or_default(),
            })
        })
        .collect();
    json!({"kinds": kinds}).to_string()
}

fn inspect(s: &Session, id: u32) -> String {
    let Some(b) = s.town.get(id) else {
        return json!({"error": "No such building"}).to_string();
    };
    let next = b.level.saturating_add(1);
    let (res, cost, secs) = if next <= b.kind.max_level() {
        let (r, n) = b.kind.cost(next);
        (res_key(r), n, b.kind.build_secs(next))
    } else {
        ("", 0, 0)
    };
    let stats: Vec<Value> = screens::info_rows(b.kind, b.level.max(1))
        .into_iter()
        .take(3)
        .map(|row| json!({"label": row.label, "now": row.now, "next": row.next}))
        .collect();
    json!({
        "id": id,
        "name": b.kind.name(),
        "kind": b.kind.key(),
        "pic": pic(b.kind),
        "level": b.level,
        "maxLevel": b.kind.max_level_at(s.town.town_hall_level()),
        "busy": b.busy(),
        "collect": b.waiting(s.now),
        "action": screens::action(b.kind),
        "upgradeRes": res,
        "upgradeCost": cost,
        "upgradeSecs": secs,
        "upgradeLeft": if b.busy() { crate::duration(b.done_at.saturating_sub(s.now) / 1000) } else { String::new() },
        "upgradeError": s.town.can_upgrade(id).err().unwrap_or_default(),
        "stats": stats,
    })
    .to_string()
}

fn army(s: &Session) -> String {
    let troops: Vec<Value> = TROOPS
        .iter()
        .copied()
        .map(|t| {
            json!({
                "key": t.key(),
                "name": t.name(),
                "have": s.town.trained(t),
                "housing": t.housing(),
                "cost": s.town.train_cost(t),
                "secs": t.train_secs(),
                "ok": s.town.can_train(t).is_ok(),
                "error": s.town.can_train(t).err().unwrap_or_default(),
            })
        })
        .collect();
    let queue: Vec<Value> = screens::queue_rows(&s.town, s.now)
        .into_iter()
        .map(|r| json!({"key": r.key, "name": r.name, "count": r.count, "left": r.left, "pct": r.pct}))
        .collect();
    json!({
        "cap": s.town.housing_cap(),
        "used": s.town.housing_used(),
        "troops": troops,
        "queue": queue,
    })
    .to_string()
}

fn plan_of(town: &Town, now: u64) -> Vec<Plan> {
    let stores = town.buildings.iter().filter(|b| b.kind == Kind::GoldStorage && b.level > 0).count().max(1) as u32;
    let granaries = town.buildings.iter().filter(|b| b.kind == Kind::ElixirStorage && b.level > 0).count().max(1) as u32;
    town.buildings
        .iter()
        .filter(|b| b.level > 0)
        .map(|b| {
            let (g, e) = match b.kind {
                Kind::TownHall => {
                    let (hg, he) = b.kind.holds(b.level);
                    (hg.min(town.gold).min(2_000), he.min(town.elixir).min(2_000))
                }
                Kind::GoldStorage => (town.gold / stores, 0),
                Kind::ElixirStorage => (0, town.elixir / granaries),
                Kind::GoldMine => (b.waiting(now).max(40), 0),
                Kind::ElixirCollector => (0, b.waiting(now).max(40)),
                _ => (0, 0),
            };
            Plan { kind: b.kind, level: b.level, x: b.x, z: b.z, gold: g, elixir: e }
        })
        .collect()
}

fn end_raid(s: &mut Session) -> String {
    let Some(b) = s.battle.take() else {
        return snapshot(s);
    };
    let (percent, stars, gold, grain) = (b.percent(), b.stars(), b.gold, b.elixir);
    if s.live {
        if let Some(n) = s.camp {
            s.town.record_raid(n, stars, gold, grain);
        } else {
            let (gc, ec) = s.town.caps();
            s.town.gold = s.town.gold.saturating_add(gold).min(gc.max(s.town.gold));
            s.town.elixir = s.town.elixir.saturating_add(grain).min(ec.max(s.town.elixir));
        }
    }
    s.raid = None;
    s.live = false;
    s.camp = None;
    let mut snap: Value = serde_json::from_str(&snapshot(s)).unwrap();
    snap["result"] = json!({"percent": percent, "stars": stars, "gold": gold, "grain": grain});
    snap.to_string()
}

fn bench_frame(b: &Battle) -> String {
    let units: Vec<Value> = b
        .units
        .iter()
        .map(|u| json!({"x": u.x, "z": u.z, "hp": u.hp, "alive": u.alive()}))
        .collect();
    json!({"tick": b.tick, "units": units, "percent": b.percent(), "shots": b.shots.len()}).to_string()
}
