//! The defense log and Revenge (QA wave 3, F-02; migration 022, MULTIPLAYER-SPEC 1.8).
//! While the log window is open it reads `defense_log` (now and every 30 s): who
//! attacked this village, when, stars, %, the loot they took and the trophies it
//! cost or paid, and whether Revenge is open. Revenge goes through pvp.rs (a raid
//! like Find a Match's, on the attacker's current base). Nothing here is in the
//! save: the log lives on the server.

use crate::*;

/// While the log is open, it is read again this often.
pub const LOG_POLL_MS: u64 = 30_000;

/// One defense as the server sent it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Data)]
pub struct Defense {
    pub raid: String,
    pub at_ms: u64,
    pub stars: u32,
    pub percent: u32,
    pub gold: u32,
    pub grain: u32,
    pub trophies: i32,
    pub state: String,
    pub until_ms: u64,
    pub keep: u32,
    pub name: String,
}

/// A row as the window draws it.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct LogRow {
    pub tid: String,
    pub raid: String,
    pub name: String,
    pub keep: u32,
    /// "5 min ago", "3 h ago", "2 days ago".
    pub ago: String,
    pub stars: u32,
    pub percent: u32,
    pub gold: u32,
    pub grain: u32,
    pub trophies: i32,
    /// Revenge can go now.
    pub can: bool,
    /// Under the button: the time left ("9 h left") or why not ("Shielded").
    pub why: String,
}

#[derive(Default, Resource)]
pub struct Log {
    pub watch: bool,
    pub next: u64,
    pub fetched: bool,
    pub sending: bool,
    pub rows: Vec<Defense>,
    pub note: String,
}

/// The `dlog` answer's rows (after `id ok`).
pub fn parse(field: &str) -> Vec<Defense> {
    field
        .split(';')
        .filter_map(|r| {
            let f: Vec<&str> = r.splitn(11, ',').collect();
            if f.len() < 11 || f[0].is_empty() {
                return None;
            }
            let n = |i: usize| f[i].parse::<u64>().unwrap_or(0);
            Some(Defense {
                raid: f[0].to_string(),
                at_ms: n(1),
                stars: n(2).min(3) as u32,
                percent: n(3).min(100) as u32,
                gold: n(4).min(u64::from(u32::MAX)) as u32,
                grain: n(5).min(u64::from(u32::MAX)) as u32,
                trophies: f[6].parse().unwrap_or(0),
                state: f[7].to_string(),
                until_ms: n(8),
                keep: n(9).min(8) as u32,
                name: f[10].to_string(),
            })
        })
        .collect()
}

/// How long ago, for people.
pub fn ago(now: u64, at: u64) -> String {
    if at == 0 || now == 0 {
        return String::new();
    }
    let m = now.saturating_sub(at) / 60_000;
    match m {
        0 => "just now".into(),
        1..=59 => format!("{m} min ago"),
        60..=1439 => format!("{} h ago", m / 60),
        _ => {
            let d = m / 1440;
            if d == 1 { "1 day ago".into() } else { format!("{d} days ago") }
        }
    }
}

/// The line under Revenge: time left, or why it can't go.
pub fn why(state: &str, now: u64, until: u64) -> String {
    match state {
        "ok" => {
            let left = until.saturating_sub(now);
            if left >= 3_600_000 {
                format!("{} h left", left.div_ceil(3_600_000).min(12))
            } else {
                format!("{} min left", left.div_ceil(60_000).max(1))
            }
        }
        "used" => "Revenge taken".into(),
        "expired" => "Revenge ended".into(),
        "shield" => "They have a shield".into(),
        "online" => "They're online now".into(),
        "busy" => "They're in a battle".into(),
        "keep" => "Their Keep is too far from yours".into(),
        "off" => "They're not raiding".into(),
        "gone" => "They left the game".into(),
        "revenge" => "That was a revenge".into(),
        "soon" => "Raids open soon".into(),
        "no base" => "Your village is still saving".into(),
        _ => String::new(),
    }
}

/// The page's log commands: `log open|close`, `revenge <raid>`. True when it was one.
pub fn command(w: &mut World, cmd: &str) -> bool {
    if cmd == "log open" || cmd == "log close" {
        let open = cmd == "log open";
        let mut l = w.resource_mut::<Log>();
        l.watch = open;
        l.next = 0;
        if open {
            l.note.clear();
        }
        drop(l);
        // Opening the log reads every defense in it: the badge goes (the server marks them seen).
        if open {
            w.resource_mut::<pvp::Pvp>().unseen = 0;
        }
        return true;
    }
    if let Some(raid) = cmd.strip_prefix("revenge ") {
        let raid = raid.trim();
        // The page closes the window on any Revenge tap: stop reading the log whatever
        // happens next (a refusal too), so the badge comes back and nothing is marked seen.
        w.resource_mut::<Log>().watch = false;
        let known = w.resource::<Log>().rows.iter().any(|d| d.raid == raid && d.state == "ok");
        if !known {
            return true;
        }
        if let Err(why) = pvp::can_attack(w, 0) {
            toast(w, why);
            return true;
        }
        let mut p = w.resource_mut::<pvp::Pvp>();
        p.want_revenge = raid.to_string();
        p.searching = true;
        drop(p);
        w.resource_mut::<Log>().watch = false;
        return true;
    }
    false
}

/// The next log read, if one is due (signed in, not mid-raid; cloud.rs checks).
pub fn next_ask(w: &mut World, now: u64) -> Option<(String, Vec<String>)> {
    if !w.resource::<pvp::Pvp>().on {
        return None;
    }
    let mut l = w.resource_mut::<Log>();
    if l.sending || !l.watch || now < l.next {
        return None;
    }
    l.next = now + LOG_POLL_MS;
    l.sending = true;
    Some(("dlog".into(), Vec::new()))
}

/// The server answered `dlog`. Returns true when the sign-in ran out.
pub fn answer(w: &mut World, what: &str, rest: &[&str]) -> bool {
    let mut l = w.resource_mut::<Log>();
    l.sending = false;
    match what {
        "ok" => {
            l.rows = parse(rest.first().copied().unwrap_or(""));
            l.fetched = true;
            l.note.clear();
        }
        "auth" => {
            l.next = 0;
            return true;
        }
        "offline" => l.note = "Offline: the log needs a connection".into(),
        _ => {
            let why = rest.first().copied().unwrap_or("");
            l.note = if why.starts_with("HTTP 404") {
                "The battle log opens soon".into()
            } else {
                "Couldn't read the log: trying again".into()
            };
        }
    }
    false
}

/// The window's rows.
pub fn rows(w: &World) -> Vec<LogRow> {
    let now = wall_ms(w);
    w.resource::<Log>()
        .rows
        .iter()
        .enumerate()
        .map(|(i, d)| LogRow {
            tid: format!("log-{}", i + 1),
            raid: d.raid.clone(),
            name: if d.name.is_empty() { "A former player".into() } else { d.name.clone() },
            keep: d.keep.max(1),
            ago: ago(now, d.at_ms),
            stars: d.stars,
            percent: d.percent,
            gold: d.gold,
            grain: d.grain,
            trophies: d.trophies,
            can: d.state == "ok" && (now == 0 || now < d.until_ms),
            why: if d.state == "ok" && now != 0 && now >= d.until_ms { why("expired", now, 0) } else { why(&d.state, now, d.until_ms) },
        })
        .collect()
}
