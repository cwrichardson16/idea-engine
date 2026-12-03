//! The raid referee's JSON door: `{plan, army, troop_levels, spells,
//! spell_levels, untimed, looted, camp, drops}` in, `{destroyed, buildings,
//! percent, stars, gold, grain, steps, destroyed_ids, refused}` out, by
//! `village_logic::referee::replay` (the game's own battle maths).
//!
//! Wasm: `alloc(len)` gives a buffer for the input, `replay(ptr, len)`
//! runs it and returns the output's pointer, `out_len()` its length.
//! No imports, no wasm-bindgen: any host (Deno, Node, Bun) can drive it.

use serde_json::{json, Map, Value};
use village_logic::battle::Plan;
use village_logic::economy::{Kind, Spell, Troop, SPELLS, TROOPS};
use village_logic::referee::{replay, Act, Drop, Outcome, Raid};

fn num(v: &Value, key: &str) -> Result<i64, String> {
    v.get(key).and_then(Value::as_i64).ok_or_else(|| format!("missing number {key}"))
}

fn opt(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

/// `{"fighter": 50, ...}` as a list by `keys` order (missing = 0).
fn by_key(v: Option<&Value>, keys: &[&str]) -> Result<Vec<i64>, String> {
    let empty = Map::new();
    let m = match v {
        None => &empty,
        Some(v) => v.as_object().ok_or("expected an object of counts")?,
    };
    for k in m.keys() {
        if !keys.contains(&k.as_str()) {
            return Err(format!("unknown key {k}"));
        }
    }
    Ok(keys.iter().map(|k| m.get(*k).and_then(Value::as_i64).unwrap_or(0)).collect())
}

fn small<T: TryFrom<i64>>(n: i64, what: &str) -> Result<T, String> {
    T::try_from(n).map_err(|_| format!("{what} out of range: {n}"))
}

pub fn raid_from_json(text: &str) -> Result<Raid, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let troop_keys: Vec<&str> = TROOPS.iter().map(|t| t.key()).collect();
    let spell_keys: Vec<&str> = SPELLS.iter().map(|s| s.key()).collect();
    let mut plan = Vec::new();
    for p in v.get("plan").and_then(Value::as_array).ok_or("missing plan")? {
        let key = p.get("kind").and_then(Value::as_str).ok_or("plan entry without kind")?;
        let kind = Kind::from_key(key).ok_or_else(|| format!("unknown kind {key}"))?;
        plan.push(Plan {
            kind,
            level: small(num(p, "level")?, "level")?,
            x: small(num(p, "x")?, "x")?,
            z: small(num(p, "z")?, "z")?,
            gold: small(opt(p, "gold"), "gold")?,
            elixir: small(opt(p, "grain"), "grain")?,
        });
    }
    let counts = |key: &str, keys: &[&str]| -> Result<Vec<u32>, String> {
        by_key(v.get(key), keys)?.into_iter().map(|n| small(n, key)).collect()
    };
    let levels = |key: &str, keys: &[&str]| -> Result<Vec<u8>, String> {
        by_key(v.get(key), keys)?.into_iter().map(|n| small::<u8>(n, key).map(|l| l.max(1))).collect()
    };
    let mut drops = Vec::new();
    for d in v.get("drops").and_then(Value::as_array).ok_or("missing drops")? {
        let at = small(num(d, "at")?, "at")?;
        let act = if d.get("surrender").and_then(Value::as_bool) == Some(true) {
            Act::Surrender
        } else {
            let (x, z) = (small(num(d, "x")?, "x")?, small(num(d, "z")?, "z")?);
            if let Some(k) = d.get("troop").and_then(Value::as_str) {
                Act::Troop(Troop::from_key(k).ok_or_else(|| format!("unknown troop {k}"))?, x, z)
            } else if let Some(k) = d.get("spell").and_then(Value::as_str) {
                Act::Spell(Spell::from_key(k).ok_or_else(|| format!("unknown spell {k}"))?, x, z)
            } else {
                return Err("a drop needs troop, spell or surrender".into());
            }
        };
        drops.push(Drop { at, act });
    }
    // The log must be in time order (a stable sort keeps same-tick order).
    drops.sort_by_key(|d| d.at);
    Ok(Raid {
        plan,
        looted: small(opt(&v, "looted"), "looted")?,
        army: counts("army", &troop_keys)?,
        troop_levels: levels("troop_levels", &troop_keys)?,
        spells: counts("spells", &spell_keys)?,
        spell_levels: levels("spell_levels", &spell_keys)?,
        untimed: v.get("untimed").and_then(Value::as_bool).unwrap_or(false),
        camp: small(opt(&v, "camp"), "camp")?,
        drops,
    })
}

pub fn raid_to_json(r: &Raid) -> String {
    let keyed = |keys: &mut dyn Iterator<Item = &'static str>, vals: Vec<i64>| -> Value {
        Value::Object(keys.zip(vals).filter(|(_, n)| *n != 0).map(|(k, n)| (k.to_string(), json!(n))).collect())
    };
    let tk = || TROOPS.iter().map(|t| t.key());
    let sk = || SPELLS.iter().map(|s| s.key());
    let plan: Vec<Value> = r
        .plan
        .iter()
        .map(|p| json!({"kind": p.kind.key(), "level": p.level, "x": p.x, "z": p.z, "gold": p.gold, "grain": p.elixir}))
        .collect();
    let drops: Vec<Value> = r
        .drops
        .iter()
        .map(|d| match d.act {
            Act::Troop(t, x, z) => json!({"at": d.at, "troop": t.key(), "x": x, "z": z}),
            Act::Spell(s, x, z) => json!({"at": d.at, "spell": s.key(), "x": x, "z": z}),
            Act::Surrender => json!({"at": d.at, "surrender": true}),
        })
        .collect();
    json!({
        "plan": plan,
        "looted": r.looted,
        "army": keyed(&mut tk(), r.army.iter().map(|&n| i64::from(n)).collect()),
        "troop_levels": keyed(&mut tk(), r.troop_levels.iter().map(|&n| i64::from(n)).collect()),
        "spells": keyed(&mut sk(), r.spells.iter().map(|&n| i64::from(n)).collect()),
        "spell_levels": keyed(&mut sk(), r.spell_levels.iter().map(|&n| i64::from(n)).collect()),
        "untimed": r.untimed,
        "camp": r.camp,
        "drops": drops,
    })
    .to_string()
}

pub fn outcome_to_json(o: &Outcome) -> String {
    json!({
        "destroyed": o.destroyed,
        "buildings": o.buildings,
        "percent": o.percent,
        "stars": o.stars,
        "gold": o.gold,
        "grain": o.grain,
        "steps": o.steps,
        "destroyed_ids": o.destroyed_ids,
        "refused": o.refused,
    })
    .to_string()
}

/// What each holder paid by plan index, `[[index, gold, grain], ...]`, by
/// the client's rule (pvp.rs `ended`): a standing Keep pays nothing.
pub fn loot_of(b: &village_logic::battle::Battle) -> Vec<[u32; 3]> {
    b.targets
        .iter()
        .enumerate()
        .filter(|(_, t)| (t.paid_gold > 0 || t.paid_elixir > 0) && (t.kind != Kind::TownHall || !t.alive()))
        .map(|(i, t)| [i as u32, t.paid_gold.min(t.gold), t.paid_elixir.min(t.elixir)])
        .collect()
}

/// The verdict plus what PvP's server needs to score it (raid-check): the
/// loot per holder and the traps sprung (plan indexes).
pub fn verdict_json(b: &village_logic::battle::Battle, o: &Outcome) -> String {
    let mut v: Value = serde_json::from_str(&outcome_to_json(o)).expect("outcome JSON");
    v["loot"] = json!(loot_of(b));
    v["sprung"] = json!(b.sprung());
    v.to_string()
}

/// The whole door: JSON in, JSON out (`{"error": ...}` on bad input).
pub fn replay_json(text: &str) -> String {
    match raid_from_json(text) {
        Ok(raid) => {
            let (b, o) = replay(&raid);
            verdict_json(&b, &o)
        }
        Err(e) => json!({ "error": e }).to_string(),
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    static mut OUT: Vec<u8> = Vec::new();

    #[no_mangle]
    pub extern "C" fn alloc(len: usize) -> *mut u8 {
        let mut buf = Vec::<u8>::with_capacity(len);
        let ptr = buf.as_mut_ptr();
        std::mem::forget(buf);
        ptr
    }

    /// # Safety
    /// `ptr` came from `alloc(len)`.
    #[no_mangle]
    pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
        drop(Vec::from_raw_parts(ptr, 0, len));
    }

    /// # Safety
    /// `ptr` holds `len` bytes written by the host after `alloc(len)`.
    #[no_mangle]
    pub unsafe extern "C" fn replay(ptr: *const u8, len: usize) -> *const u8 {
        let input = std::slice::from_raw_parts(ptr, len);
        let text = String::from_utf8_lossy(input);
        let out = super::replay_json(&text).into_bytes();
        OUT = out;
        (*std::ptr::addr_of!(OUT)).as_ptr()
    }

    #[no_mangle]
    pub extern "C" fn out_len() -> usize {
        unsafe { (*std::ptr::addr_of!(OUT)).len() }
    }
}
