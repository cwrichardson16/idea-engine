//! The `supa` resource. The world publishes one numbered request at a time in
//! `hud.ask`; Contract calls `supa(hud.ask)`; this turns it into a Supabase
//! call and turns the reply into one tab-separated line the world reads from
//! its live `net` argument. The world never sees HTTP or JSON.
//!
//! Ask:   `id \t kind \t token \t args…`   (kind: join, signin, state, save, bug,
//!        mkcode, claim, ankicode, anki, ankiqr, match, begin, finish,
//!        fboard, fadd, faccept, fremove, erase, dlog, revenge)
//! Reply: `id \t ok \t fields…` | `id \t conflict \t version \t text` |
//!        `id \t auth` (sign in again) | `id \t offline` | `id \t error \t why`
//!
//! The publishable key is public by design (Supabase row level security guards
//! the data); the service key never leaves the server.
use exact_runner::{Answer, DataError, DataSource, Outcome, Request, Store, Value};
use serde_json::{json, Value as Json};

/// Which Supabase a build talks to, fixed at compile time:
/// - the release build (`EXACT_UPDATE_TRUST=production`, as `tools/release-build.sh`
///   makes it) talks to the production project;
/// - every other build (`test web`, `agent web`, `web`, `test-rust`, local native
///   builds: development trust) talks to `OFFLINE_URL`, a `.invalid` host that
///   never resolves, so a test or agent run can never make a production account.
///   Page tests answer its requests with `answer fetch "https://stonehaven.invalid/…"`;
///   an unanswered one fails as offline.
/// - `STONEHAVEN_SUPA_URL` and `STONEHAVEN_SUPA_KEY` (compile time) point a build
///   at another stack, e.g. a local one (`http://127.0.0.1:54321`).
pub const PROD_URL: &str = "https://lqcecndhhmbifrxbexne.supabase.co";
pub const PROD_KEY: &str = "sb_publishable_INxedNXuIKyn3VJZxYpSgg_enBjwiaY";
pub const OFFLINE_URL: &str = "https://stonehaven.invalid";
const OFFLINE_KEY: &str = "sb_publishable_offline";

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// True only in a production-trust (release) build.
pub const RELEASE: bool = match option_env!("EXACT_UPDATE_TRUST") {
    Some(t) => same(t, "production"),
    None => false,
};
pub const URL: &str = match option_env!("STONEHAVEN_SUPA_URL") {
    Some(u) => u,
    None if RELEASE => PROD_URL,
    None => OFFLINE_URL,
};
pub const KEY: &str = match option_env!("STONEHAVEN_SUPA_KEY") {
    Some(k) => k,
    None if RELEASE => PROD_KEY,
    None => OFFLINE_KEY,
};

fn grants() -> &'static str {
    static G: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    G.get_or_init(|| format!("net.fetch {URL}"))
}

#[derive(Default)]
pub struct Supa;

/// The request an ask makes: (id, path, bearer token, JSON body).
pub fn request(ask: &str) -> Option<(u64, String, String, Json)> {
    let mut f = ask.split('\t');
    let id: u64 = f.next()?.parse().ok()?;
    let kind = f.next()?;
    let token = f.next().unwrap_or("").to_string();
    let args: Vec<&str> = f.collect();
    let (path, body) = match kind {
        "join" => ("/functions/v1/join".to_string(), json!({})),
        "signin" => (
            "/auth/v1/token?grant_type=password".to_string(),
            json!({ "email": args.first()?, "password": args.get(1)? }),
        ),
        // The player's UTC offset (minutes) lets the server log today's visit on their Anki day.
        "state" => (
            "/rest/v1/rpc/get_state".to_string(),
            match args.first().and_then(|t| t.parse::<i64>().ok()) {
                Some(tz) => json!({ "p_tz": tz }),
                None => json!({}),
            },
        ),
        // The Anki link (supabase/functions/anki). The action is in the query too so
        // page tests can answer each one separately; the function reads the body.
        "ankicode" => ("/functions/v1/anki?a=make".to_string(), json!({ "action": "make" })),
        "anki" => ("/functions/v1/anki?a=state".to_string(), json!({ "action": "state" })),
        // QR linking: claim Anki's one-time token for this account (after the player said yes).
        "ankiqr" => ("/functions/v1/anki?a=qr_claim".to_string(), json!({ "action": "qr_claim", "token": args.first()? })),
        // Feedback (migration 014's file_feedback): kind, text, the auto-context (a JSON
        // object) and this device's save. The RPC is the only way in once 015 lands.
        "feedback" => (
            "/rest/v1/rpc/file_feedback".to_string(),
            json!({
                "p_kind": args.first()?,
                "p_text": args.get(1)?,
                "p_meta": args.get(2).and_then(|m| serde_json::from_str::<Json>(m).ok()).filter(Json::is_object).unwrap_or_else(|| json!({})),
                "p_save": args.get(3).copied().unwrap_or(""),
            }),
        ),
        "mkcode" => ("/functions/v1/restore".to_string(), json!({ "action": "make" })),
        "claim" => ("/functions/v1/restore".to_string(), json!({ "action": "claim", "code": args.first()? })),
        "save" => {
            let base: i64 = args.first()?.parse().ok()?;
            let contract: i64 = args.get(1)?.parse().ok()?;
            let events: Vec<i64> = match args.get(2) {
                Some(s) if !s.is_empty() => s.split(',').map(|n| n.parse().ok()).collect::<Option<_>>()?,
                _ => Vec::new(),
            };
            let text = args.get(3)?;
            let mut body = json!({ "p_text": text, "p_contract": contract, "p_base": base, "p_event_ids": events });
            if let Some(tz) = args.get(4).and_then(|t| t.parse::<i64>().ok()) {
                body["p_tz"] = json!(tz);
            }
            // PvP's base snapshot (only sent once the server has migration 010).
            if let Some(snap) = args.get(5).filter(|s| !s.is_empty()) {
                body["p_snapshot"] = serde_json::from_str(snap).ok()?;
            }
            ("/rest/v1/rpc/put_save".to_string(), body)
        }
        // PvP (MULTIPLAYER-SPEC 2.3): Find a Match / Next, the first drop, the end.
        "match" => ("/rest/v1/rpc/find_match".to_string(), json!({ "p_skip": [] })),
        "begin" => ("/rest/v1/rpc/begin_raid".to_string(), json!({ "p_raid": args.first()? })),
        // The end goes through the raid referee (supabase/functions/raid-check):
        // it replays the drops on the server and writes the server's result
        // (migration 013 refuses `finish_raid` from players while the referee is on).
        "finish" => (
            "/functions/v1/raid-check".to_string(),
            json!({ "raid": args.first()?, "result": serde_json::from_str::<Json>(args.get(1)?).ok()? }),
        ),
        // The defense log and Revenge (migration 022).
        "dlog" => ("/rest/v1/rpc/defense_log".to_string(), json!({})),
        "revenge" => ("/rest/v1/rpc/revenge".to_string(), json!({ "p_raid": friend_id(args.first()?)? })),
        // Friends (migration 019): the board, add by code, accept, remove (also declines).
        "fboard" => ("/rest/v1/rpc/friends_board".to_string(), json!({})),
        "fadd" => ("/rest/v1/rpc/friend_add".to_string(), json!({ "p_code": args.first()? })),
        "faccept" => ("/rest/v1/rpc/friend_accept".to_string(), json!({ "p_from": friend_id(args.first()?)? })),
        "fremove" => ("/rest/v1/rpc/friend_remove".to_string(), json!({ "p_other": friend_id(args.first()?)? })),
        // "Erase my data" (migration 020): only the exact confirm word goes.
        "erase" => match args.first() {
            Some(&"ERASE") => ("/rest/v1/rpc/erase_me".to_string(), json!({ "p_confirm": "ERASE" })),
            _ => return None,
        },
        _ => return None,
    };
    Some((id, path, token, body))
}

/// The server events the game applies (the Anki link's v3 payouts, and
/// PvP's raid events, MULTIPLAYER-SPEC 2.1). Others (the old count-based
/// `review`) are left alone.
pub const EVENT_KINDS: [&str; 16] = [
    "knowledge",
    // Cards (v19): 1 counted card = 1 XP; a daily card chest (n = tier 1 to 5) pays Lore.
    "xp",
    "card_chest",
    "chest",
    "power",
    "streak",
    "week_chest",
    "loot_gold",
    "loot_grain",
    "lost_gold",
    "lost_grain",
    "trap",
    "clawback_gold",
    "clawback_grain",
    "refund_gold",
    "refund_grain",
];

/// A Postgres `timestamptz` as JSON writes it (`2026-01-01T14:00:00.5+00:00`,
/// or with `Z`, or a space for `T`) in Unix ms; None when it isn't one.
fn unix_ms(t: &str) -> Option<u64> {
    let b = t.as_bytes();
    let num = |a: usize, n: usize| -> Option<i64> {
        let s = t.get(a..a + n)?;
        if s.bytes().all(|c| c.is_ascii_digit()) { s.parse().ok() } else { None }
    };
    if b.len() < 19 || b[4] != b'-' || b[7] != b'-' || !matches!(b[10], b'T' | b' ') || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let (y, m, d) = (num(0, 4)?, num(5, 2)?, num(8, 2)?);
    let (hh, mi, ss) = (num(11, 2)?, num(14, 2)?, num(17, 2)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || hh > 23 || mi > 59 || ss > 60 {
        return None;
    }
    let mut i = 19;
    let mut frac_ms = 0i64;
    if b.get(i) == Some(&b'.') {
        i += 1;
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        let first3: String = t[start..i].chars().chain("000".chars()).take(3).collect();
        frac_ms = first3.parse().ok()?;
    }
    let offset_s = match t.get(i..)? {
        "" | "Z" | "z" => 0,
        o if (o.starts_with('+') || o.starts_with('-')) && o.len() >= 3 => {
            let sign = if o.starts_with('-') { -1 } else { 1 };
            let oh: i64 = num(i + 1, 2)?;
            let om: i64 = match o.get(3..)? {
                "" => 0,
                r => {
                    let r = r.trim_start_matches(':');
                    if r.len() == 2 && r.bytes().all(|c| c.is_ascii_digit()) { r.parse().ok()? } else { return None }
                }
            };
            sign * (oh * 3600 + om * 60)
        }
        _ => return None,
    };
    // Days from the civil date (Howard Hinnant's days_from_civil).
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from((days * 86_400 + hh * 3600 + mi * 60 + ss - offset_s) * 1000 + frac_ms).ok()
}

/// A uuid as the world reads it (hex and dashes only), "" otherwise.
fn uuid(v: &Json) -> String {
    let s = v.as_str().unwrap_or("");
    if !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        s.to_string()
    } else {
        String::new()
    }
}

/// A friend's id as an ask carries it: a uuid, else no request.
fn friend_id(s: &str) -> Option<String> {
    let id = uuid(&Json::from(s));
    (!id.is_empty()).then_some(id)
}

/// A name on the friends board: no field or row separators.
fn friend_name(v: &Json) -> String {
    let n: String = clean(v.as_str().unwrap_or("")).replace([',', ';'], " ").trim().chars().take(40).collect();
    if n.is_empty() { "Villager".into() } else { n }
}

/// `friends_board` as `id ok code me rows incoming outgoing`: rows
/// `id,keep,trophies,study,name;…` (me and my friends), requests `id,name;…`.
fn board_line(id: u64, j: &Json) -> String {
    let num = |v: &Json| v.as_i64().unwrap_or(0).max(0);
    let list = |k: &str, full: bool| -> String {
        j[k].as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|r| {
                        let rid = uuid(&r["id"]);
                        if rid.is_empty() {
                            return None;
                        }
                        Some(if full {
                            format!("{rid},{},{},{},{}", num(&r["keep"]).max(1), num(&r["trophies"]), num(&r["study"]), friend_name(&r["name"]))
                        } else {
                            format!("{rid},{}", friend_name(&r["name"]))
                        })
                    })
                    .collect::<Vec<_>>()
                    .join(";")
            })
            .unwrap_or_default()
    };
    let code: String = j["code"].as_str().unwrap_or("").chars().filter(char::is_ascii_alphanumeric).take(12).collect();
    format!("{id}\tok\t{code}\t{}\t{}\t{}\t{}", uuid(&j["me"]), list("rows", true), list("incoming", false), list("outgoing", false))
}

/// `defense_log` as `id ok rows`: rows `raid,at_ms,stars,percent,gold,grain,trophies,state,until_ms,keep,name;…`
/// (newest first; trophies signed; state: ok, used, expired, shield, online, busy, keep, off, gone,
/// revenge, soon, no base; name last, without separators; "" when the attacker erased).
fn log_line(id: u64, j: &Json) -> String {
    let num = |v: &Json| v.as_i64().unwrap_or(0);
    let ms = |v: &Json| v.as_str().and_then(unix_ms).unwrap_or(0);
    let rows = j["rows"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|r| {
                    let rid = uuid(&r["raid"]);
                    if rid.is_empty() {
                        return None;
                    }
                    let state: String =
                        r["revenge"].as_str().unwrap_or("").chars().filter(|c| c.is_ascii_lowercase() || *c == ' ').take(12).collect();
                    let name = if r["name"].is_null() { String::new() } else { friend_name(&r["name"]) };
                    Some(format!(
                        "{rid},{},{},{},{},{},{},{state},{},{},{name}",
                        ms(&r["at"]),
                        num(&r["stars"]).clamp(0, 3),
                        num(&r["percent"]).clamp(0, 100),
                        num(&r["gold"]).max(0),
                        num(&r["grain"]).max(0),
                        num(&r["trophies"]).clamp(-9999, 9999),
                        ms(&r["until"]),
                        num(&r["keep"]).clamp(0, 8),
                    ))
                })
                .collect::<Vec<_>>()
                .join(";")
        })
        .unwrap_or_default();
    format!("{id}\tok\t{rows}")
}

/// `find_match`'s plan as `kind.level.x.z.gold.grain.id,…` (id 0: none).
fn plan_line(plan: &Json) -> String {
    let num = |v: &Json| v.as_i64().unwrap_or(0);
    plan.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    let kind = e["kind"].as_str()?;
                    if !kind.chars().all(|c| c.is_ascii_lowercase()) {
                        return None;
                    }
                    Some(format!(
                        "{kind}.{}.{}.{}.{}.{}.{}",
                        num(&e["level"]),
                        num(&e["x"]),
                        num(&e["z"]),
                        num(&e["gold"]).max(0),
                        num(&e["grain"]).max(0),
                        num(&e["id"]).max(0)
                    ))
                })
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_default()
}

/// Why `n` of today's answers didn't count, as a sentence for the player.
fn reason_sentence(code: &str, n: u64) -> String {
    let one = n == 1;
    let (answers, were) = if one { ("answer", "was") } else { ("answers", "were") };
    let cards = if one { "card" } else { "cards" };
    match code {
        "fast" => format!("{n} {answers} {were} too fast to count (under 1.5 seconds)"),
        "cap" => format!("{n} {answers} went past today's minute limit"),
        "budget" => format!("{n} late {answers} will count tomorrow"),
        "early" => format!("{n} {cards} {were} reviewed before {} due", if one { "it was" } else { "they were" }),
        "uncounted" => format!("{n} new {cards} {were} past the 50 new cards a day that count"),
        "per_day" => format!("{n} {answers} repeated a card already counted today"),
        "lapse_short" | "lapse_cap" => format!("{n} {answers} relearned very young {cards}"),
        "manual" | "resched" | "tampered" => format!("{n} {cards} {were} rescheduled by hand"),
        "stuck" => format!("{n} Good or Easy {answers} didn't grow the interval"),
        "filtered" => format!("{n} {answers} {were} in a filtered deck"),
        "order" => format!("{n} {answers} arrived out of order"),
        "claimed" => format!("{n} {answers} {were} already counted for another village"),
        _ => format!("{n} {answers} didn't meet the study rules"),
    }
}

/// The card tiers (server `CARD_TIERS`): `card_chests` arrives as the thresholds opened today.
const CARD_TIERS: [u64; 5] = [100, 300, 600, 1000, 1200];

/// The Anki state reply as one line: `id ok 0` (not linked) or
/// `id ok 1 credited raw cap cleared due remaining streak gap cards tiers chests`
/// (cards: today's counted cards; tiers: how many card tiers this player can
/// open; chests: bits of today's opened card chests; all 0 from a server before cards). The gap says
/// why any answers didn't count, whether or not the minutes show it (37 fast
/// answers can cost under a minute), most answers first, up to three.
fn anki_line(id: u64, j: &Json) -> String {
    if j["paired"] != true {
        return format!("{id}\tok\t0");
    }
    let num = |v: &Json| v.as_f64().unwrap_or(0.0).max(0.0) as u64;
    let (credited, raw, cap) = (num(&j["credited_min"]), num(&j["raw_min"]), num(&j["cap_min"]));
    let q = &j["queue"];
    let mut why: Vec<String> = Vec::new();
    if j["flags"].as_array().is_some_and(|f| !f.is_empty()) {
        why.push("A pattern check halved today's minutes".into());
    }
    if let Some(r) = j["reasons"].as_object() {
        // Codes that say the same thing add up ("lapse_short" + "lapse_cap").
        let mut rs: Vec<(String, u64)> = Vec::new();
        for (k, v) in r {
            let n = num(v);
            let key = reason_sentence(k, 0);
            match rs.iter_mut().find(|(c, _)| reason_sentence(c, 0) == key) {
                Some(e) => e.1 += n,
                None => rs.push((k.clone(), n)),
            }
        }
        rs.retain(|(_, n)| *n > 0);
        rs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        why.extend(rs.into_iter().take(3).map(|(k, n)| reason_sentence(&k, n)));
    }
    if why.is_empty() && raw > credited && cap > 0 && credited >= cap {
        why.push(format!("Today's limit is {cap} counted minutes"));
    }
    let gap = why.join(". ");
    let tiers = j["card_tiers"].as_array().map_or(0, |a| a.len().min(CARD_TIERS.len()));
    let chests = j["card_chests"].as_array().map_or(0, |a| {
        a.iter().filter_map(|v| v.as_u64()).filter_map(|t| CARD_TIERS.iter().position(|&c| c == t)).fold(0u32, |m, i| m | (1 << i))
    });
    format!(
        "{id}\tok\t1\t{credited}\t{raw}\t{cap}\t{}\t{}\t{}\t{}\t{}\t{}\t{tiers}\t{chests}",
        u8::from(q["cleared"] == true),
        num(&q["due"]),
        num(&q["remaining"]),
        num(&j["streak"]),
        clean(&gap),
        num(&j["cards"])
    )
}

fn clean(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

/// Turns a reply into the world's line.
pub fn normalize(id: u64, kind: &str, status: u16, body: &[u8]) -> String {
    if status == 401 || status == 403 {
        return format!("{id}\tauth");
    }
    let Ok(j) = serde_json::from_slice::<Json>(body) else {
        return format!("{id}\terror\tHTTP {status}");
    };
    if !(200..300).contains(&status) {
        // A bad password or unknown account at sign-in is "auth" too.
        if kind == "signin" && status == 400 {
            return format!("{id}\tauth");
        }
        let why = j["error"].as_str().or(j["msg"].as_str()).or(j["message"].as_str()).unwrap_or("error");
        // Feedback's refusals (a limit, a cap) read as sentences; a 5xx keeps "HTTP 5xx" so it is retried.
        if kind == "feedback" && status < 500 {
            return format!("{id}\terror\t{}", clean(why));
        }
        if kind == "claim" || kind == "mkcode" || kind == "ankicode" || kind == "anki" || kind == "ankiqr" {
            // Shown to the player as is ("no account has that code").
            return format!("{id}\terror\t{}", clean(why));
        }
        return format!("{id}\terror\tHTTP {status}: {}", clean(why));
    }
    match kind {
        "anki" => anki_line(id, &j),
        "ankiqr" => format!("{id}\tok"),
        "fboard" => board_line(id, &j),
        // `id ok 1 state name` (asked | friends) or `id ok 0 reason`.
        "fadd" | "faccept" => {
            if j["ok"] == true {
                format!("{id}\tok\t1\t{}\t{}", clean(j["state"].as_str().unwrap_or("asked")), friend_name(&j["name"]))
            } else {
                format!("{id}\tok\t0\t{}", clean(j["reason"].as_str().unwrap_or("refused")))
            }
        }
        "fremove" => format!("{id}\tok"),
        "dlog" => log_line(id, &j),
        // `id ok 1 <auth user gone 1|0>` or `id ok 0 reason`.
        "erase" => {
            if j["ok"] == true {
                format!("{id}\tok\t1\t{}", u8::from(j["auth_user"] == true))
            } else {
                format!("{id}\tok\t0\t{}", clean(j["reason"].as_str().unwrap_or("refused")))
            }
        }
        "feedback" => match j["id"].as_i64() {
            Some(n) => format!("{id}\tok\t{n}"),
            None => format!("{id}\terror\tHTTP {status}: no id"),
        },
        "mkcode" | "ankicode" => match j["code"].as_str() {
            Some(c) => format!("{id}\tok\t{}", clean(c)),
            None => format!("{id}\terror\tno code"),
        },
        "join" | "claim" => match (j["email"].as_str(), j["password"].as_str()) {
            (Some(e), Some(p)) => format!("{id}\tok\t{}\t{}", clean(e), clean(p)),
            _ => format!("{id}\terror\tmalformed join"),
        },
        "signin" => match j["access_token"].as_str() {
            Some(t) => format!("{id}\tok\t{}", clean(t)),
            None => format!("{id}\terror\tno token"),
        },
        // `id ok version events pvp text`: events `id:kind:n:day[:raid]`;
        // pvp `trophies,unseen,shield_ms` when the server has PvP (010), else "";
        // `shield_ms` is the shield's end in Unix ms (0: none).
        "state" => {
            let events: Vec<String> = j["events"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter(|e| EVENT_KINDS.contains(&e["kind"].as_str().unwrap_or("")))
                        .map(|e| {
                            let raid = uuid(&e["raid"]);
                            format!(
                                "{}:{}:{}:{}{}",
                                e["id"].as_i64().unwrap_or(0),
                                e["kind"].as_str().unwrap_or(""),
                                e["n"].as_i64().unwrap_or(0).max(0),
                                e["day"].as_i64().unwrap_or(0).max(0),
                                if raid.is_empty() { String::new() } else { format!(":{raid}") }
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();
            let pvp = match j["pvp"].as_object() {
                Some(p) => format!(
                    "{},{},{}",
                    p.get("trophies").and_then(Json::as_i64).unwrap_or(0).max(0),
                    p.get("unseen_defenses").and_then(Json::as_i64).unwrap_or(0).max(0),
                    p.get("shield_until").and_then(Json::as_str).and_then(unix_ms).unwrap_or(0)
                ),
                None => String::new(),
            };
            let save = &j["save"];
            match (save["version"].as_i64(), save["text"].as_str()) {
                (Some(v), Some(t)) => format!("{id}\tok\t{v}\t{}\t{pvp}\t{}", events.join(","), clean(t)),
                _ => format!("{id}\tok\t0\t{}\t{pvp}\t", events.join(",")),
            }
        }
        // `id ok 1 raid name keep trophies win lose cost gold grain plan` or `id ok 0 reason cost`.
        // Revenge (022) answers in find_match's shape.
        "match" | "revenge" => {
            let n = |k: &str| j[k].as_i64().unwrap_or(0).max(0);
            if j["ok"] == true {
                format!(
                    "{id}\tok\t1\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    uuid(&j["raid"]),
                    clean(j["name"].as_str().unwrap_or("")).replace(',', " "),
                    n("keep"),
                    n("trophies"),
                    n("offer_win"),
                    n("offer_lose"),
                    n("cost"),
                    n("gold"),
                    n("grain"),
                    plan_line(&j["plan"])
                )
            } else {
                format!("{id}\tok\t0\t{}\t{}", clean(j["reason"].as_str().unwrap_or("none")), n("cost"))
            }
        }
        "begin" => {
            if j["ok"] == true {
                format!("{id}\tok\t1")
            } else {
                format!("{id}\tok\t0\t{}", clean(j["reason"].as_str().unwrap_or("refused")))
            }
        }
        // `id ok 1 stars percent gold grain trophies shield_h`, `id ok void` or `id ok 0 reason`.
        "finish" => {
            let n = |k: &str| j[k].as_i64().unwrap_or(0);
            if j["ok"] == true && j["void"] == true {
                format!("{id}\tok\tvoid")
            } else if j["ok"] == true {
                format!(
                    "{id}\tok\t1\t{}\t{}\t{}\t{}\t{}\t{}",
                    n("stars"),
                    n("percent"),
                    n("gold").max(0),
                    n("grain").max(0),
                    n("trophies"),
                    n("shield_h").max(0)
                )
            } else {
                format!("{id}\tok\t0\t{}", clean(j["reason"].as_str().unwrap_or("refused")))
            }
        }
        "save" => {
            if j["ok"] == true {
                format!("{id}\tok\t{}", j["version"].as_i64().unwrap_or(0))
            } else {
                format!(
                    "{id}\tconflict\t{}\t{}",
                    j["version"].as_i64().unwrap_or(0),
                    clean(j["text"].as_str().unwrap_or(""))
                )
            }
        }
        _ => format!("{id}\terror\tunknown"),
    }
}

impl DataSource for Supa {
    fn grants(&self) -> &str {
        grants()
    }

    fn query(&mut self, source: &str, _: &[Value]) -> Result<Value, DataError> {
        match source {
            "supa" => Ok(Value::str("")),
            other => Err(DataError::UnknownSource(other.into())),
        }
    }

    fn answer(&mut self, _: &mut Store, source: &str, args: &[Value]) -> Result<Answer, DataError> {
        if source != "supa" {
            return Err(DataError::UnknownSource(source.into()));
        }
        let ask = args.first().and_then(Value::as_str).unwrap_or("");
        if ask.is_empty() {
            return Ok(Answer::Now(Value::str("")));
        }
        let Some((id, path, token, body)) = request(ask) else {
            let id = ask.split('\t').next().unwrap_or("0");
            return Ok(Answer::Now(Value::str(&format!("{id}\terror\tbad request"))));
        };
        let bearer = if token.is_empty() { KEY.to_string() } else { token };
        let _ = id;
        let request = Request::post_json(&format!("{URL}{path}"), &body.to_string())
            .header("apikey", KEY)
            .header("authorization", &format!("Bearer {bearer}"))
            .timeout(15_000);
        Ok(Answer::Later(request))
    }

    fn parse(&mut self, _: &mut Store, source: &str, args: &[Value], outcome: Outcome) -> Result<Answer, DataError> {
        if source != "supa" {
            return Err(DataError::UnknownSource(source.into()));
        }
        let ask = args.first().and_then(Value::as_str).unwrap_or("");
        let mut f = ask.split('\t');
        let id: u64 = f.next().and_then(|n| n.parse().ok()).unwrap_or(0);
        let kind = f.next().unwrap_or("");
        let line = match outcome {
            Outcome::Response(r) => normalize(id, kind, r.status, &r.body),
            Outcome::Failed { .. } => format!("{id}\toffline"),
            _ => format!("{id}\toffline"),
        };
        Ok(Answer::Now(Value::str(&line)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_release_build_talks_to_production() {
        // A test, agent or dev build (development trust) never names production.
        if option_env!("STONEHAVEN_SUPA_URL").is_none() {
            if RELEASE {
                assert_eq!((URL, KEY), (PROD_URL, PROD_KEY));
            } else {
                assert_eq!((URL, KEY), (OFFLINE_URL, OFFLINE_KEY));
                assert!(!grants().contains("lqcecndhhmbifrxbexne"));
            }
        }
        assert_eq!(grants(), format!("net.fetch {URL}"));
        assert!(same("production", "production") && !same("production", "development") && !same("prod", "production"));
    }

    #[test]
    fn asks_become_supabase_calls() {
        let (id, path, token, body) = request("7\tsave\ttok\t3\t4\t11,12\tv2|1|500").unwrap();
        assert_eq!((id, path.as_str(), token.as_str()), (7, "/rest/v1/rpc/put_save", "tok"));
        assert_eq!(body["p_base"], 3);
        assert_eq!(body["p_event_ids"], json!([11, 12]));
        assert_eq!(body["p_text"], "v2|1|500");
        assert!(request("x\tsave").is_none());
        assert!(request("1\tdrop\t\t").is_none());
    }

    #[test]
    fn replies_become_one_line() {
        assert_eq!(normalize(2, "save", 200, br#"{"ok":true,"version":5}"#), "2\tok\t5");
        assert_eq!(normalize(2, "save", 200, br#"{"ok":false,"conflict":true,"version":6,"text":"v2|9"}"#), "2\tconflict\t6\tv2|9");
        // A save the server refused (017_save_sanity.sql, HTTP 422) is an error the game
        // retries, keeping its own village; never a conflict (that would load the cloud copy).
        assert_eq!(
            normalize(2, "save", 422, br#"{"ok":false,"refused":"older_client","message":"save refused: older_client"}"#),
            "2\terror\tHTTP 422: save refused: older_client"
        );
        assert_eq!(normalize(3, "state", 200, br#"{"save":null,"events":[]}"#), "3\tok\t0\t\t\t");
        assert_eq!(
            normalize(3, "state", 200, br#"{"save":{"version":2,"text":"v2|1|x","contract":4},"events":[{"id":8,"kind":"review","n":40,"day":20000},{"id":9,"kind":"knowledge","n":30,"day":20000},{"id":10,"kind":"chest","n":5,"day":20000}]}"#),
            "3\tok\t2\t9:knowledge:30:20000,10:chest:5:20000\t\tv2|1|x"
        );
        let (_, path, _, body) = request("3\tstate\ttok\t-420").unwrap();
        assert_eq!((path.as_str(), body["p_tz"].as_i64()), ("/rest/v1/rpc/get_state", Some(-420)));
        assert_eq!(request("3\tstate\ttok").unwrap().3, json!({}));
        let (_, _, _, body) = request("7\tsave\ttok\t3\t4\t\tv2|1|500\t60").unwrap();
        assert_eq!(body["p_tz"], 60);
        assert_eq!(normalize(4, "signin", 400, br#"{"error":"invalid_grant"}"#), "4\tauth");
        assert_eq!(normalize(4, "state", 401, b""), "4\tauth");
        assert_eq!(normalize(5, "join", 200, br#"{"email":"a@b","password":"p"}"#), "5\tok\ta@b\tp");
        // Feedback: the RPC, the meta as an object, the save; refusals as sentences, 5xx kept retryable.
        let (_, path, token, body) = request("9\tfeedback\ttok\tidea\tmore walls\t{\"keep\":3,\"actions\":[\"buy\"]}\tv2|1|x").unwrap();
        assert_eq!((path.as_str(), token.as_str()), ("/rest/v1/rpc/file_feedback", "tok"));
        assert_eq!(body, json!({"p_kind": "idea", "p_text": "more walls", "p_meta": {"keep": 3, "actions": ["buy"]}, "p_save": "v2|1|x"}));
        assert_eq!(request("9\tfeedback\ttok\tbroken\tx\tnot json\t").unwrap().3["p_meta"], json!({}));
        assert_eq!(request("9\tfeedback\ttok\tbroken\tx\t[1]\t").unwrap().3["p_meta"], json!({}));
        assert!(request("9\tfeedback\ttok\tbroken").is_none());
        assert_eq!(normalize(9, "feedback", 200, br#"{"ok":true,"id":41}"#), "9\tok\t41");
        assert_eq!(
            normalize(9, "feedback", 400, br#"{"code":"P0001","message":"That's 10 reports today. Thank you! Send more tomorrow."}"#),
            "9\terror\tThat's 10 reports today. Thank you! Send more tomorrow."
        );
        assert_eq!(normalize(9, "feedback", 503, b"upstream down"), "9\terror\tHTTP 503");
        assert_eq!(normalize(9, "feedback", 500, br#"{"message":"boom"}"#), "9\terror\tHTTP 500: boom");
        assert_eq!(normalize(9, "feedback", 401, b""), "9\tauth");
        assert_eq!(normalize(6, "mkcode", 200, br#"{"code":"ABCD2345"}"#), "6\tok\tABCD2345");
        assert_eq!(normalize(6, "ankicode", 200, br#"{"code":"WXYZ2345","expires_ms":1}"#), "6\tok\tWXYZ2345");
        let (_, path, _, body) = request("6\tankicode\ttok").unwrap();
        assert_eq!((path.as_str(), body["action"].as_str()), ("/functions/v1/anki?a=make", Some("make")));
        let (_, path, _, body) = request("6\tanki\ttok").unwrap();
        assert_eq!((path.as_str(), body["action"].as_str()), ("/functions/v1/anki?a=state", Some("state")));
        assert_eq!(normalize(6, "anki", 200, br#"{"paired":false}"#), "6\tok\t0");
        assert_eq!(
            normalize(6, "anki", 200, br#"{"paired":true,"credited_min":12,"raw_min":15,"cap_min":60,"queue":{"cleared":false,"due":20,"remaining":4,"frozen":false},"streak":3,"reasons":{"fast":2,"early":5},"flags":[]}"#),
            "6\tok\t1\t12\t15\t60\t0\t20\t4\t3\t5 cards were reviewed before they were due. 2 answers were too fast to count (under 1.5 seconds)\t0\t0\t0"
        );
        assert_eq!(
            normalize(6, "anki", 200, br#"{"paired":true,"credited_min":0,"raw_min":0,"cap_min":60,"counted":"counted 0 of 0 minutes","queue":{"cleared":false,"due":0,"remaining":0,"frozen":false},"streak":0,"reasons":{}}"#),
            "6\tok\t1\t0\t0\t60\t0\t0\t0\t0\t\t0\t0\t0"
        );
        // Cards (v19): today's count, the tiers this player can open, the chests opened (bits).
        assert_eq!(
            normalize(6, "anki", 200, br#"{"paired":true,"credited_min":40,"raw_min":40,"cap_min":90,"queue":{"cleared":false,"due":0,"remaining":0},"streak":2,"reasons":{},"cards":340,"card_tiers":[100,300,600],"card_chests":[100,300]}"#),
            "6\tok\t1\t40\t40\t90\t0\t0\t0\t2\t\t340\t3\t3"
        );
        // Conner's first real review (11-30): 37 fast answers cost under a
        // minute, so the minutes matched, and the reason still shows.
        assert_eq!(
            normalize(6, "anki", 200, br#"{"paired":true,"credited_min":1,"raw_min":1,"cap_min":60,"queue":{"cleared":false,"due":22,"remaining":17},"streak":1,"reasons":{"fast":37,"lapse_short":1,"lapse_cap":1},"flags":[]}"#),
            "6\tok\t1\t1\t1\t60\t0\t22\t17\t1\t37 answers were too fast to count (under 1.5 seconds). 2 answers relearned very young cards\t0\t0\t0"
        );
        assert_eq!(normalize(6, "anki", 401, b""), "6\tauth");
        assert_eq!(normalize(7, "claim", 404, br#"{"error":"no account has that code"}"#), "7\terror\tno account has that code");
        assert_eq!(normalize(7, "claim", 200, br#"{"email":"a@b","password":"q/+="}"#), "7\tok\ta@b\tq/+=");
        let (_, path, _, body) = request("9\tankiqr\ttok\tAbCd_-12345678901234").unwrap();
        assert_eq!(
            (path.as_str(), body["action"].as_str(), body["token"].as_str()),
            ("/functions/v1/anki?a=qr_claim", Some("qr_claim"), Some("AbCd_-12345678901234"))
        );
        assert_eq!(normalize(9, "ankiqr", 200, br#"{"ok":true}"#), "9\tok");
        assert_eq!(
            normalize(9, "ankiqr", 404, br#"{"error":"That Anki link has expired or was already used. Scan the fresh QR code Anki shows."}"#),
            "9\terror\tThat Anki link has expired or was already used. Scan the fresh QR code Anki shows."
        );
        assert_eq!(normalize(9, "ankiqr", 401, b""), "9\tauth");
        assert_eq!(
            normalize(6, "anki", 200, br#"{"paired":true,"credited_min":90,"raw_min":120,"cap_min":90,"queue":{"cleared":false,"due":0,"remaining":0},"streak":1,"reasons":{},"flags":[]}"#),
            "6\tok\t1\t90\t120\t90\t0\t0\t0\t1\tToday's limit is 90 counted minutes\t0\t0\t0"
        );
        let (_, path, _, body) = request("8\tclaim\t\tABCD2345").unwrap();
        assert_eq!((path.as_str(), body["code"].as_str()), ("/functions/v1/restore", Some("ABCD2345")));
    }

    const RAID: &str = "aaaaaaaa-0000-4000-8000-000000000001";

    #[test]
    fn friends_asks_and_replies() {
        let (_, path, token, body) = request("4\tfboard\ttok").unwrap();
        assert_eq!((path.as_str(), token.as_str(), body), ("/rest/v1/rpc/friends_board", "tok", json!({})));
        let (_, path, _, body) = request("4\tfadd\ttok\tabc-234").unwrap();
        assert_eq!((path.as_str(), body), ("/rest/v1/rpc/friend_add", json!({"p_code": "abc-234"})));
        let (_, path, _, body) = request(&format!("4\tfaccept\ttok\t{RAID}")).unwrap();
        assert_eq!((path.as_str(), body), ("/rest/v1/rpc/friend_accept", json!({"p_from": RAID})));
        let (_, path, _, body) = request(&format!("4\tfremove\ttok\t{RAID}")).unwrap();
        assert_eq!((path.as_str(), body), ("/rest/v1/rpc/friend_remove", json!({"p_other": RAID})));
        // An id that isn't one makes no request.
        assert!(request("4\tfremove\ttok\tx'); drop").is_none());
        assert!(request("4\tfadd\ttok").is_none());

        let b = format!(
            r#"{{"code":"ABC234","me":"{RAID}","rows":[{{"id":"{RAID}","name":"Ada;\tL,","keep":3,"trophies":120,"study":40}},{{"id":"bbbbbbbb-0000-4000-8000-000000000002","name":"","keep":null,"trophies":5,"study":0}},{{"id":"no","name":"x"}}],"incoming":[{{"id":"cccccccc-0000-4000-8000-000000000003","name":"Cal"}}],"outgoing":[]}}"#
        );
        assert_eq!(
            normalize(4, "fboard", 200, b.as_bytes()),
            format!("4\tok\tABC234\t{RAID}\t{RAID},3,120,40,Ada  L;bbbbbbbb-0000-4000-8000-000000000002,1,5,0,Villager\tcccccccc-0000-4000-8000-000000000003,Cal\t")
        );
        assert_eq!(normalize(4, "fadd", 200, br#"{"ok":true,"name":"Bea","state":"asked"}"#), "4\tok\t1\tasked\tBea");
        assert_eq!(normalize(4, "fadd", 200, br#"{"ok":false,"reason":"slow"}"#), "4\tok\t0\tslow");
        assert_eq!(normalize(4, "faccept", 200, br#"{"ok":true,"state":"friends"}"#), "4\tok\t1\tfriends\tVillager");
        assert_eq!(normalize(4, "fremove", 200, br#"{"ok":true,"removed":1}"#), "4\tok");
    }

    #[test]
    fn erase_request_and_reply() {
        let (_, path, tok, body) = request("9\terase\ttok\tERASE").unwrap();
        assert_eq!((path.as_str(), tok.as_str(), body), ("/rest/v1/rpc/erase_me", "tok", json!({"p_confirm": "ERASE"})));
        // Anything but the exact word never becomes a request.
        assert!(request("9\terase\ttok\terase").is_none());
        assert!(request("9\terase\ttok").is_none());
        assert_eq!(normalize(9, "erase", 200, br#"{"ok":true,"erased":{"players":1},"raids_kept":0,"auth_user":true}"#), "9\tok\t1\t1");
        assert_eq!(normalize(9, "erase", 200, br#"{"ok":true,"erased":{},"auth_user":false}"#), "9\tok\t1\t0");
        assert_eq!(normalize(9, "erase", 200, br#"{"ok":false,"reason":"confirm"}"#), "9\tok\t0\tconfirm");
        assert_eq!(normalize(9, "erase", 404, br#"{"message":"not found"}"#), "9\terror\tHTTP 404: not found");
        assert_eq!(normalize(9, "erase", 401, b"{}"), "9\tauth");
        // A server without 019: PostgREST's 404 is an error the board explains.
        assert_eq!(normalize(4, "fboard", 404, br#"{"message":"Could not find the function"}"#), "4\terror\tHTTP 404: Could not find the function");
        assert_eq!(normalize(4, "fboard", 401, b""), "4\tauth");
    }

    #[test]
    fn pvp_asks_and_replies() {
        // A save carries the base snapshot only when one is given.
        let (_, _, _, body) = request("7\tsave\ttok\t3\t18\t\tv2|1|500\t60").unwrap();
        assert!(body.get("p_snapshot").is_none());
        let (_, _, _, body) = request("7\tsave\ttok\t3\t18\t\tv2|1|500\t60\t{\"v\":1,\"keep\":2}").unwrap();
        assert_eq!(body["p_snapshot"], json!({"v": 1, "keep": 2}));
        let (_, path, _, body) = request("8\tmatch\ttok").unwrap();
        assert_eq!((path.as_str(), body), ("/rest/v1/rpc/find_match", json!({"p_skip": []})));
        let (_, path, _, body) = request(&format!("9\tbegin\ttok\t{RAID}")).unwrap();
        assert_eq!((path.as_str(), body), ("/rest/v1/rpc/begin_raid", json!({"p_raid": RAID})));
        let (_, path, _, body) = request(&format!("9\tfinish\ttok\t{RAID}\t{{\"stars\":1,\"drops\":[]}}")).unwrap();
        assert_eq!((path.as_str(), body), ("/functions/v1/raid-check", json!({"raid": RAID, "result": {"stars": 1, "drops": []}})));
        assert!(request("9\tfinish\ttok\tx\tnot json").is_none());

        // get_state: the raid events with their raid id, then the PvP block.
        assert_eq!(
            normalize(3, "state", 200, format!(r#"{{"save":null,"events":[{{"id":5,"kind":"lost_gold","n":300,"day":null,"raid":"{RAID}"}},{{"id":6,"kind":"trap","n":77,"day":null,"raid":"{RAID}"}},{{"id":7,"kind":"knowledge","n":3,"day":20000,"raid":null}}],"pvp":{{"trophies":120,"shield_until":null,"keep":3,"unseen_defenses":1}}}}"#).as_bytes()),
            format!("3\tok\t0\t5:lost_gold:300:0:{RAID},6:trap:77:0:{RAID},7:knowledge:3:20000\t120,1,0\t")
        );
        // A shield: its end in Unix ms, whatever form Postgres writes it in.
        assert_eq!(
            normalize(3, "state", 200, br#"{"save":null,"events":[],"pvp":{"trophies":5,"shield_until":"2026-01-01T14:00:00.250+00:00","keep":5,"unseen_defenses":0}}"#),
            "3\tok\t0\t\t5,0,1767276000250\t"
        );
        assert_eq!(unix_ms("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(unix_ms("2026-01-01 16:30:00+02:30"), Some(1_767_276_000_000));
        assert_eq!(unix_ms("2024-02-29T12:00:00.123456+00"), Some(1_709_208_000_123));
        assert_eq!(unix_ms("not a time"), None);
        // Production before 010: no pvp block, an empty field.
        assert_eq!(normalize(3, "state", 200, br#"{"save":null,"events":[],"pvp":null}"#), "3\tok\t0\t\t\t");

        let m = format!(r#"{{"ok":true,"raid":"{RAID}","name":"Berry\tHill","keep":3,"trophies":120,"offer_win":24,"offer_lose":6,"cost":50,"gold":4100,"grain":4000,"plan":[{{"kind":"townhall","level":3,"x":20,"z":20,"gold":100,"grain":100}},{{"kind":"bomb","level":1,"x":25,"z":25,"gold":0,"grain":0,"id":77}}]}}"#);
        assert_eq!(
            normalize(4, "match", 200, m.as_bytes()),
            format!("4\tok\t1\t{RAID}\tBerry Hill\t3\t120\t24\t6\t50\t4100\t4000\ttownhall.3.20.20.100.100.0,bomb.1.25.25.0.0.77")
        );
        assert_eq!(normalize(4, "match", 200, br#"{"ok":false,"reason":"none","cost":50}"#), "4\tok\t0\tnone\t50");
        assert_eq!(normalize(5, "begin", 200, br#"{"ok":true,"lease_until":"x"}"#), "5\tok\t1");
        assert_eq!(normalize(5, "begin", 200, br#"{"ok":false,"reason":"expired"}"#), "5\tok\t0\texpired");
        assert_eq!(
            normalize(6, "finish", 200, br#"{"ok":true,"raid":"r","stars":2,"percent":64,"gold":300,"grain":200,"trophies":15,"defender_trophies":-15,"shield_h":14}"#),
            "6\tok\t1\t2\t64\t300\t200\t15\t14"
        );
        assert_eq!(normalize(6, "finish", 200, br#"{"ok":true,"void":true}"#), "6\tok\tvoid");
        assert_eq!(normalize(6, "finish", 200, br#"{"ok":false,"reason":"expired"}"#), "6\tok\t0\texpired");
        assert_eq!(normalize(6, "finish", 400, br#"{"message":"no such raid"}"#), "6\terror\tHTTP 400: no such raid");
    }
    #[test]
    fn defense_log_and_revenge() {
        const R: &str = "0b7f9a2e-1111-4222-8333-444455556666";
        let (_, path, _, body) = request("8\tdlog\ttok").unwrap();
        assert_eq!((path.as_str(), body), ("/rest/v1/rpc/defense_log", json!({})));
        let (_, path, _, body) = request(&format!("8\trevenge\ttok\t{R}")).unwrap();
        assert_eq!((path.as_str(), body), ("/rest/v1/rpc/revenge", json!({ "p_raid": R })));
        // Only a raid id goes (never anything else in the body).
        assert!(request("8\trevenge\ttok\tnot an id!").is_none());
        assert!(request("8\trevenge\ttok").is_none());
        let log = format!(
            r#"{{"ok":true,"rows":[{{"raid":"{R}","name":"Berry, Hill;","keep":4,"at":"2026-01-01T12:00:00+00:00","stars":2,"percent":55,"gold":300,"grain":200,"trophies":-7,"revenge":"ok","until":"2026-01-02T00:00:00+00:00","seen":false}},{{"raid":"{R}","name":null,"keep":3,"at":"2026-01-01T10:00:00Z","stars":0,"percent":0,"gold":0,"grain":0,"trophies":5,"revenge":"gone","until":"2026-01-01T22:00:00Z"}},{{"raid":"x;y","name":"bad"}}]}}"#
        );
        assert_eq!(
            normalize(8, "dlog", 200, log.as_bytes()),
            format!("8\tok\t{R},1767268800000,2,55,300,200,-7,ok,1767312000000,4,Berry  Hill;{R},1767261600000,0,0,0,0,5,gone,1767304800000,3,")
        );
        assert_eq!(normalize(8, "dlog", 200, br#"{"ok":true,"rows":[]}"#), "8\tok\t");
        let m = format!(r#"{{"ok":true,"raid":"{R}","revenge":true,"name":"A","keep":5,"trophies":90,"plan":[{{"kind":"townhall","level":5,"x":20,"z":20,"gold":10,"grain":10}}],"offer_win":20,"offer_lose":10,"cost":0,"gold":10,"grain":10}}"#);
        assert_eq!(normalize(9, "revenge", 200, m.as_bytes()), format!("9\tok\t1\t{R}\tA\t5\t90\t20\t10\t0\t10\t10\ttownhall.5.20.20.10.10.0"));
        assert_eq!(normalize(9, "revenge", 200, br#"{"ok":false,"reason":"shield","cost":0}"#), "9\tok\t0\tshield\t0");
    }
}
