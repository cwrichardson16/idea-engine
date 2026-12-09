//! Classic async PvP on the client (MULTIPLAYER-SPEC section 4, slice S1b):
//! Find a Match, scout the opponent's base (30 s, Next, End), raid it with
//! the same `Battle`, and report the result with `finish_raid`. The server
//! decides the loot and trophies; this side credits nothing at the end of a
//! raid (no `record_raid`): the attacker's loot and the defender's loss
//! arrive only as raid events (cloud.rs), each applied once per (raid, kind).
//!
//! Gated twice: the ship switch `PVP_LIVE` (on since the PvP launch build) AND
//! the server's `pvp` block in `get_state` (migration 010). While either is
//! off nothing here asks the server for anything, saves carry no base
//! snapshot, and raid events are left on the server. Until the launch step
//! (PVP-LAUNCH.md, `pvp_launch_shield`) the server answers Find a Match with
//! "soon" (migration 013).

use crate::battle::{Battle, Plan};
use crate::economy::*;
use crate::fight::{Fight, RaidResult};
use crate::*;

/// Gold a search (Find a Match, each Next) costs by the attacker's Keep
/// (MULTIPLAYER-SPEC 1.4; the server's `pvp_keeps.search_cost`).
pub const SEARCH_COST: [u32; 8] = [5, 10, 50, 100, 150, 250, 350, 550];

/// The ship switch: PvP for real players. On for the launch build (starter
/// shields, the referee and bots are on the server: migration 013 and the
/// raid-check function); AND'd with the server's block. Tests override it
/// only through `test_live` (on) or `live_for_tests_on_this_thread` (on or
/// off), never by changing this.
pub const PVP_LIVE: bool = true;

thread_local! {
    static TEST_LIVE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Hostless tests only: worlds set up on this thread play PvP (`true`) or
/// act as a switched-off build (`false`), whatever `PVP_LIVE` says (each
/// test runs on its own thread, so other tests aren't affected).
#[doc(hidden)]
pub fn live_for_tests_on_this_thread(on: bool) {
    TEST_LIVE.with(|c| c.set(Some(on)));
}

/// Whether this build plays PvP: the thread's test override if set, else the
/// ship switch or a `STONEHAVEN_PVP_TEST=1` build.
pub fn build_live() -> bool {
    TEST_LIVE.with(|c| c.get()).unwrap_or(PVP_LIVE || test_live())
}

/// A dev or test build compiled with `STONEHAVEN_PVP_TEST=1` (page tests,
/// the local two-player run); a shipped build never sets it.
pub const fn test_live() -> bool {
    matches!(option_env!("STONEHAVEN_PVP_TEST"), Some(v) if v.len() == 1 && v.as_bytes()[0] == b'1')
}

/// Whole hours of shield left, rounded up (0: none, or PvP off): the HUD's
/// shield badge.
pub fn shield_hours(w: &World) -> u32 {
    let p = w.resource::<Pvp>();
    let now = wall_ms(w);
    if !p.on || now == 0 || p.shield_until <= now {
        return 0;
    }
    u32::try_from((p.shield_until - now).div_ceil(3_600_000)).unwrap_or(u32::MAX)
}

pub fn search_cost(keep: u8) -> u32 {
    SEARCH_COST[usize::from(keep.clamp(1, 8)) - 1]
}

/// What the server last said about this player and the raid in hand.
#[derive(Resource)]
pub struct Pvp {
    /// This build may play PvP: `PVP_LIVE`, or a test build (`test_live`,
    /// `live_for_tests_on_this_thread`).
    pub live: bool,
    /// PvP is on: `live` AND the server's `get_state` carries the `pvp` block.
    pub on: bool,
    pub trophies: u32,
    /// The server has given `trophies` this session (until then it is the page's kept count).
    pub trophies_known: bool,
    /// My shield's end in Unix ms (0: none), from `get_state`'s block.
    pub shield_until: u64,
    /// A search is out (Find a Match or Next): the HUD shows "Searching".
    pub want_match: bool,
    /// Revenge on this raid (one of my defenses) is due (migration 022).
    pub want_revenge: String,
    /// Finished defenses I haven't seen in the log (get_state's unseen_defenses): the log button's badge.
    pub unseen: u32,
    /// The raid in hand is a Revenge (no Next).
    pub revenge: bool,
    pub searching: bool,
    /// The raid in hand and its opponent (from `find_match`).
    pub raid: String,
    pub name: String,
    pub keep: u32,
    pub their_trophies: u32,
    pub win: u32,
    pub lose: u32,
    pub cost: u32,
    /// `begin_raid` is due (the first drop, or scouting ran out) / was sent.
    pub want_begin: bool,
    pub begun: bool,
    /// A finished raid not yet answered: its id and `finish_raid` result
    /// (kept by the page too, so a reload never loses it).
    pub finish_raid: String,
    /// F-09: when this device last called off a begun raid (wall ms; the page keeps it), and
    /// that raid's id until the server answers. The server voids one a day (024).
    pub last_void: u64,
    pub called_off: String,
    /// The finish waiting for an answer is of a raid that had begun (not a scouting End).
    pub finish_begun: bool,
    /// When find_match answered "no base" (wall ms; 0: it hasn't this search): the search goes
    /// once more after the village's first save lands, waiting at most `FIRST_SAVE_WAIT_MS` (wave 4).
    pub no_base_retry: u64,
    pub finish: String,
    /// The finish is out or waiting: the result screen says so.
    pub waiting: bool,
    /// The server's answer: trophies won or lost (signed).
    pub trophies_won: i32,
}

impl Default for Pvp {
    fn default() -> Self {
        Pvp {
            live: build_live(),
            on: false,
            trophies: 0,
            trophies_known: false,
            shield_until: 0,
            want_match: false,
            want_revenge: String::new(),
            unseen: 0,
            revenge: false,
            searching: false,
            raid: String::new(),
            name: String::new(),
            keep: 0,
            their_trophies: 0,
            win: 0,
            lose: 0,
            cost: 0,
            want_begin: false,
            begun: false,
            finish_raid: String::new(),
            last_void: 0,
            called_off: String::new(),
            finish_begun: false,
            no_base_retry: 0,
            finish: String::new(),
            waiting: false,
            trophies_won: 0,
        }
    }
}

/// The defender-facing snapshot of `town` at village time `now`
/// (MULTIPLAYER-SPEC 2.2, `p_snapshot`): compact JSON the server checks.
/// Finished scoring buildings (Mints and Farms with what they hold, up to
/// their capacity), walls, armed traps (with their building ids) and the
/// researched troop and spell levels.
pub fn snapshot(town: &Town, now: u64) -> String {
    let power = town.power();
    let mut plan = Vec::new();
    let mut walls = Vec::new();
    let mut traps = Vec::new();
    // Kinds the server doesn't know yet (the Dragon Roost) stay out of the base.
    for b in town.buildings.iter().filter(|b| b.level > 0 && b.kind.in_pvp()) {
        if b.kind.scores() {
            let held = match b.kind.production(b.level) {
                Some((_, _, holds)) => u64::from(b.waiting_in(now, power)).min(holds),
                None => 0,
            };
            let (g, e) = match b.kind {
                Kind::GoldMine => (held, 0),
                Kind::ElixirCollector => (0, held),
                _ => (0, 0),
            };
            plan.push(format!("[\"{}\",{},{},{},{g},{e}]", b.kind.key(), b.level, b.x, b.z));
        } else if b.kind == Kind::Wall {
            walls.push(format!("[{},{},{}]", b.level, b.x, b.z));
        } else if b.kind.is_trap() && town.armed(b.id) {
            traps.push(format!("[\"{}\",{},{},{},{}]", b.kind.key(), b.level, b.x, b.z, b.id));
        }
    }
    let troops: Vec<String> = TROOPS
        .iter()
        .map(|t| format!("\"{}\":{}", t.key(), town.troop_levels.get(t.index()).copied().unwrap_or(1).max(1)))
        .collect();
    let spells: Vec<String> = SPELLS
        .iter()
        .map(|s| format!("\"{}\":{}", s.key(), town.spell_levels.get(s.index()).copied().unwrap_or(1).max(1)))
        .collect();
    format!(
        "{{\"v\":1,\"keep\":{},\"gold\":{},\"grain\":{},\"plan\":[{}],\"walls\":[{}],\"traps\":[{}],\"levels\":{{\"troops\":{{{}}},\"spells\":{{{}}}}}}}",
        town.town_hall_level(),
        town.gold,
        town.elixir,
        plan.join(","),
        walls.join(","),
        traps.join(","),
        troops.join(","),
        spells.join(",")
    )
}

/// Why Find a Match can't go now; Ok when it can.
pub fn can_search(w: &World) -> Result<(), String> {
    let cost = search_cost(w.resource::<Town>().town_hall_level());
    can_attack(w, cost)
}

/// Why a raid that costs `cost` Gold (Find a Match; Revenge is free) can't go now.
pub fn can_attack(w: &World, cost: u32) -> Result<(), String> {
    let p = w.resource::<Pvp>();
    if !p.on {
        return Err("Raids between players are coming soon".into());
    }
    if p.searching || p.want_match || !p.want_revenge.is_empty() {
        return Err("Already searching".into());
    }
    if !p.finish.is_empty() {
        return Err("Sending your last raid: try again in a moment".into());
    }
    drop(p);
    if fight::active(w) {
        return Err("Already raiding".into());
    }
    let town = w.resource::<Town>();
    if town.army.iter().all(|&n| n == 0) {
        return Err("Train troops first: tap Army (the helmet)".into());
    }
    if town.gold < cost {
        return Err(format!("A search costs {cost} gold"));
    }
    Ok(())
}

/// PvP commands: `findmatch`, `next` (scouting only), `endraid` (before the
/// first drop: no penalty), `raidedok` (close "You were raided"),
/// `pvpkeep <raid> <json>` (the page's kept unanswered finish). Returns
/// whether the command was one.
pub fn command(w: &mut World, cmd: &str) -> bool {
    // F-09: the page's kept time of this device's last call-off.
    if let Some(n) = cmd.strip_prefix("pvpvoid ") {
        if let Ok(t) = n.trim().parse::<u64>() {
            let mut p = w.resource_mut::<Pvp>();
            p.last_void = p.last_void.max(t);
        }
        return true;
    }
    // M-21/F-16: the page's last known trophy count, shown until the server answers
    // (offline it never does, and 0 would be wrong).
    if let Some(n) = cmd.strip_prefix("trophies ") {
        let mut p = w.resource_mut::<Pvp>();
        if !p.trophies_known {
            if let Ok(t) = n.trim().parse() {
                p.trophies = t;
            }
        }
        return true;
    }
    if let Some(rest) = cmd.strip_prefix("pvpkeep") {
        // At load: a raid the server hasn't answered yet goes again.
        if let Some((raid, json)) = rest.trim().split_once(' ') {
            let mut p = w.resource_mut::<Pvp>();
            if p.finish.is_empty() {
                p.finish_raid = raid.to_string();
                p.finish = json.to_string();
            }
        }
        return true;
    }
    match cmd {
        "findmatch" => {
            if let Err(why) = can_search(w) {
                toast(w, why);
            } else {
                let mut p = w.resource_mut::<Pvp>();
                p.want_match = true;
                p.searching = true;
                p.no_base_retry = 0;
            }
            true
        }
        "next" => {
            let scouting = w.resource::<Fight>().battle.as_ref().is_some_and(|b| b.scouting());
            // A revenge has no Next (Clash): End goes home.
            if !w.resource::<Fight>().pvp || !scouting || w.resource::<Pvp>().revenge {
                return true;
            }
            let cost = search_cost(w.resource::<Town>().town_hall_level());
            if w.resource::<Town>().gold < cost {
                toast(w, format!("Next costs {cost} gold"));
                return true;
            }
            // find_match voids the raid in hand first (that is Next).
            leave_raid(w);
            let mut p = w.resource_mut::<Pvp>();
            p.want_match = true;
            p.searching = true;
            true
        }
        "endraid" => {
            let (pvp, scouting) = {
                let f = w.resource::<Fight>();
                (f.pvp, f.battle.as_ref().is_some_and(|b| b.scouting()))
            };
            if pvp && scouting {
                // No drop yet: go home and tell the server nothing. The raid lapses with its
                // lease (or the next search voids it): no trophies either way, and the day's
                // one call-off (024 counts every no-drop finish) stays unused.
                leave_raid(w);
            }
            true
        }
        "raidedok" => {
            let mut t = w.resource_mut::<Town>();
            t.raided_gold = 0;
            t.raided_grain = 0;
            true
        }
        _ => false,
    }
}

/// F-09: Surrender with nothing sent, after scouting ran out: as End, the raid
/// goes and the server is told it had no drops (it voids it).
pub fn call_off(w: &mut World) {
    let raid = w.resource::<Pvp>().raid.clone();
    // A begun raid (scouting over) uses the day's one call-off; while scouting it goes as
    // End does, with nothing sent to the server (024 counts every no-drop finish).
    let begun = w.resource::<Fight>().battle.as_ref().is_some_and(|b| !b.scouting());
    if !begun {
        leave_raid(w);
        return;
    }
    if !raid.is_empty() {
        let now = crate::wall_ms(w);
        {
            let mut p = w.resource_mut::<Pvp>();
            p.last_void = now;
            p.called_off = raid.clone();
        }
        w.emit(format!("pvpvoid {now}"));
    }
    keep_finish(w, &raid, "{\"stars\":0,\"percent\":0,\"steps\":0,\"destroyed\":[],\"loot\":[],\"drops\":[],\"sprung\":[]}");
    leave_raid(w);
}

/// The scouted battle goes (Next or End before the first drop).
fn leave_raid(w: &mut World) {
    let mut f = w.resource_mut::<Fight>();
    f.battle = None;
    f.result = None;
    f.pvp = false;
    f.log.clear();
}

/// Holds a finished raid for `finish_raid` until the server answers, and
/// asks the page to keep it too (a reload sends it again).
fn keep_finish(w: &mut World, raid: &str, json: &str) {
    if raid.is_empty() {
        return;
    }
    // Whether the battle had begun (scouting over): its no-drop void is the day's one (024).
    let begun = w.resource::<Fight>().battle.as_ref().is_some_and(|b| !b.scouting());
    {
        let mut p = w.resource_mut::<Pvp>();
        p.finish_raid = raid.to_string();
        p.finish = json.to_string();
        p.finish_begun = begun;
    }
    w.emit(format!("pvpkeep {raid} {json}"));
}

/// One tick: `begin_raid` is due once the battle starts (the first drop,
/// or the 30 s of scouting ran out: Clash's clock then runs).
pub fn step(w: &mut World) {
    let started = {
        let f = w.resource::<Fight>();
        f.pvp && f.battle.as_ref().is_some_and(|b| !b.scouting())
    };
    let mut p = w.resource_mut::<Pvp>();
    if started && !p.begun {
        p.begun = true;
        p.want_begin = true;
    }
}

/// A drop (or a cast) at battle step `at`, for the server's log.
pub fn log_drop(w: &mut World, at: u32, what: &str, key: &str, x: i32, z: i32) {
    let mut f = w.resource_mut::<Fight>();
    if f.pvp {
        f.log.push(format!("{{\"at\":{at},\"{what}\":\"{key}\",\"x\":{x},\"z\":{z}}}"));
    }
}

/// The raid ended (fight.rs): nothing is credited here. The result shows
/// the client's stars and % while the server works out the rest.
pub fn ended(w: &mut World) {
    let (json, stars, percent, used) = {
        let f = w.resource::<Fight>();
        let Some(b) = &f.battle else { return };
        let destroyed: Vec<String> = b
            .targets
            .iter()
            .enumerate()
            .filter(|(_, t)| t.kind.scores() && !t.alive())
            .map(|(i, _)| i.to_string())
            .collect();
        // What each holder paid (a standing Keep pays nothing: the server's rule).
        let loot: Vec<String> = b
            .targets
            .iter()
            .enumerate()
            .filter(|(_, t)| (t.paid_gold > 0 || t.paid_elixir > 0) && (t.kind != Kind::TownHall || !t.alive()))
            .map(|(i, t)| format!("[{i},{},{}]", t.paid_gold.min(t.gold), t.paid_elixir.min(t.elixir)))
            .collect();
        let sprung: Vec<String> = b.sprung().iter().map(|i| i.to_string()).collect();
        let json = format!(
            "{{\"stars\":{},\"percent\":{},\"steps\":{},\"destroyed\":[{}],\"loot\":[{}],\"drops\":[{}],\"sprung\":[{}]}}",
            b.stars(),
            b.percent(),
            b.scout + b.tick,
            destroyed.join(","),
            loot.join(","),
            f.log.join(","),
            sprung.join(",")
        );
        (json, b.stars(), b.percent(), b.deployed)
    };
    let raid = w.resource::<Pvp>().raid.clone();
    keep_finish(w, &raid, &json);
    {
        let mut p = w.resource_mut::<Pvp>();
        p.waiting = true;
        p.trophies_won = 0;
    }
    w.resource_mut::<Fight>().result = Some(RaidResult { camp: 0, stars, percent, gold: 0, elixir: 0, used, capped: false, lost_gold: 0, lost_elixir: 0 });
}

/// The next PvP request, if one is due: (kind, args).
pub fn next_ask(w: &World) -> Option<(&'static str, Vec<String>)> {
    let p = w.resource::<Pvp>();
    if !p.on {
        return None;
    }
    if !p.finish.is_empty() {
        return Some(("finish", vec![p.finish_raid.clone(), p.finish.clone()]));
    }
    if p.want_begin && !p.raid.is_empty() {
        return Some(("begin", vec![p.raid.clone()]));
    }
    if p.want_match {
        // A brand-new village not yet on the server got "no base" (wave 4): the one retry
        // waits (still "Searching") while its first save is due or out, but never more than
        // FIRST_SAVE_WAIT_MS; a refused or offline save then gets the search's own answer
        // (a toast), which closes the Searching layer.
        if p.no_base_retry > 0 {
            let c = w.resource::<cloud::Cloud>();
            let first_save_due = !c.sending.is_empty() || (!c.dirty.is_empty() && c.dirty != c.sent);
            if c.step == cloud::Step::Ready && c.version == 0 && first_save_due && crate::wall_ms(w).saturating_sub(p.no_base_retry) < FIRST_SAVE_WAIT_MS {
                return None;
            }
        }
        return Some(("match", Vec::new()));
    }
    if !p.want_revenge.is_empty() {
        return Some(("revenge", vec![p.want_revenge.clone()]));
    }
    None
}

/// The server answered a PvP request (`kind`: match, begin, finish).
pub fn answer(w: &mut World, kind: &str, what: &str, rest: &[&str]) {
    match (kind, what) {
        ("match" | "revenge", "ok") => {
            if kind == "revenge" {
                w.resource_mut::<Pvp>().want_revenge.clear();
                // The log shows the new state (used, or why not) when it opens again.
                w.resource_mut::<dlog::Log>().next = 0;
            }
            matched(w, rest, kind == "revenge")
        }
        ("begin", "ok") => {
            w.resource_mut::<Pvp>().want_begin = false;
        }
        ("finish", "ok") => finished(w, rest),
        (_, "auth") => {
            // Signed out: cloud.rs signs in again; the request stays due.
        }
        ("finish", "error") if rest.first().is_some_and(|r| r.starts_with("HTTP 4")) => {
            // The server refused it for good (no such raid): drop it.
            finished(w, &["0", "refused"]);
        }
        ("match" | "revenge", _) => {
            let mut p = w.resource_mut::<Pvp>();
            p.want_match = false;
            p.want_revenge.clear();
            p.searching = false;
            drop(p);
            toast(w, "Couldn't search: check your connection and try again");
        }
        ("begin", "error") => {
            w.resource_mut::<Pvp>().want_begin = false;
        }
        _ => {}
    }
}

/// `find_match`'s answer: `1 raid name keep trophies win lose cost gold grain plan`
/// or `0 reason cost`.
fn matched(w: &mut World, rest: &[&str], revenge: bool) {
    {
        let mut p = w.resource_mut::<Pvp>();
        p.want_match = false;
        p.searching = false;
        // find_match lifted my shield when it searched (it does unless the
        // launch hasn't happened or I have no base yet).
        // A refused Revenge changed nothing on the server, my shield included.
        if rest.first() == Some(&"1") || (!revenge && !matches!(rest.get(1).copied(), Some("soon" | "no base"))) {
            p.shield_until = 0;
        }
    }
    if rest.first() != Some(&"1") {
        // A new village the server hasn't got yet (its first save is on its way): search once
        // more when that save lands, quietly (wave 4: before, a toast few saw, then nothing).
        if !revenge && rest.get(1) == Some(&"no base") && w.resource::<Pvp>().no_base_retry == 0 {
            let now = crate::wall_ms(w).max(1);
            let mut p = w.resource_mut::<Pvp>();
            p.no_base_retry = now;
            p.want_match = true;
            p.searching = true;
            return;
        }
        let why = match rest.get(1).copied().unwrap_or("") {
            "none" => "No one to raid right now: try again soon".to_string(),
            "soon" => "Raids between players open soon".to_string(),
            "no base" => "Saving your village… try again in a moment".to_string(),
            // Revenge's reasons (migration 022): nothing was spent.
            "used" => "You already took revenge for that raid".to_string(),
            "expired" => "Revenge ended: it lasts 12 hours".to_string(),
            "shield" => "They have a shield: try again later".to_string(),
            "online" => "They're online now: try again later".to_string(),
            "busy" => "They're in a battle: try again in a moment".to_string(),
            "keep" => "Their Keep is too far from yours for revenge".to_string(),
            "off" | "gone" => "That village can't be raided any more".to_string(),
            "revenge" => "That raid was already a revenge".to_string(),
            other => format!("Couldn't search: {other}"),
        };
        return toast(w, why);
    }
    let field = |i: usize| rest.get(i).copied().unwrap_or("");
    let num = |i: usize| field(i).parse::<u32>().unwrap_or(0);
    let plan: Vec<Plan> = field(10)
        .split(',')
        .filter(|e| !e.is_empty())
        .filter_map(|e| {
            let f: Vec<&str> = e.split('.').collect();
            let n = |i: usize| f.get(i).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
            let kind = Kind::from_key(f.first()?)?;
            Some(Plan { kind, level: n(1).clamp(1, 255) as u8, x: n(2) as i32, z: n(3) as i32, gold: n(4).max(0) as u32, elixir: n(5).max(0) as u32 })
        })
        .collect();
    if plan.is_empty() {
        return toast(w, "Couldn't read that village: try again");
    }
    let cost = num(7);
    {
        let mut p = w.resource_mut::<Pvp>();
        p.raid = field(1).to_string();
        p.name = if field(2).is_empty() { "A village".into() } else { field(2).to_string() };
        p.keep = num(3);
        p.their_trophies = num(4);
        p.win = num(5);
        p.lose = num(6);
        p.cost = cost;
        p.begun = false;
        p.want_begin = false;
        p.waiting = false;
        p.trophies_won = 0;
        p.revenge = revenge;
    }
    // The search's Gold (MULTIPLAYER-SPEC 2.5: the client deducts it).
    {
        let mut t = w.resource_mut::<Town>();
        t.gold = t.gold.saturating_sub(cost);
    }
    let town = w.resource::<Town>();
    let reserve = town.army.clone();
    let levels = town.army_levels();
    let spells = {
        let mut s = town.spells.clone();
        s.resize(SPELLS.len(), 0);
        s
    };
    let spell_levels = town.spell_levels_now();
    let first = reserve.iter().position(|&n| n > 0).unwrap_or(0) as u32;
    drop(town);
    let mut b = Battle::on(&plan, reserve, 0).with_spells(spells, spell_levels);
    b.troop_levels = levels;
    b.untimed = false;
    {
        let mut f = w.resource_mut::<Fight>();
        f.battle = Some(b);
        f.pvp = true;
        f.log.clear();
        f.bolts_drawn = 0;
        f.troop = first;
        f.result = None;
        f.shots_drawn = 0;
        f.shots_tick = 0;
        f.booms_drawn = 0;
        f.aims.clear();
    }
    raid_started(w);
}

/// `finish_raid`'s answer: `1 stars percent gold grain trophies shield_h`,
/// `void` (ended before the first drop) or `0 reason`.
fn finished(w: &mut World, rest: &[&str]) {
    w.emit("pvpkeep ".to_string());
    let raid = {
        let mut p = w.resource_mut::<Pvp>();
        p.finish.clear();
        p.waiting = false;
        std::mem::take(&mut p.finish_raid)
    };
    let begun = std::mem::take(&mut w.resource_mut::<Pvp>().finish_begun);
    let shown = w.resource::<Fight>().pvp && w.resource::<Pvp>().raid == raid;
    // A call-off the server scored after all (a call-off already used today, as another
    // device may know): say so, honestly.
    let was_called_off = !raid.is_empty() && std::mem::take(&mut w.resource_mut::<Pvp>().called_off) == raid;
    if was_called_off && rest.first() == Some(&"1") {
        toast(w, LOSS_TODAY);
    }
    let n = |i: usize| rest.get(i).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    if rest.first() == Some(&"1") {
        let trophies = n(5) as i32;
        {
            let mut p = w.resource_mut::<Pvp>();
            p.trophies_won = trophies;
            p.trophies = (i64::from(p.trophies) + i64::from(trophies)).max(0) as u32;
        }
        if shown {
            if let Some(r) = w.resource_mut::<Fight>().result.as_mut() {
                r.stars = n(1).clamp(0, 3) as u8;
                r.percent = n(2).clamp(0, 100) as u32;
                r.gold = n(3).max(0) as u32;
                r.elixir = n(4).max(0) as u32;
            }
        }
        // The loot itself comes as raid events: read them at once.
        w.resource_mut::<cloud::Cloud>().next_poll = 0;
    } else if shown && rest.first() == Some(&"0") {
        if let Some(r) = w.resource_mut::<Fight>().result.as_mut() {
            r.stars = 0;
        }
        let why = rest.get(1).copied().unwrap_or("");
        toast(w, format!("The raid didn't count ({why})"));
    }
    // Any void of a raid that had begun (its time ran out with nothing sent) used the
    // server's one a day too (024): remember it, so the next Surrender tells the truth.
    if rest.first() == Some(&"void") && begun {
        let now = crate::wall_ms(w);
        w.resource_mut::<Pvp>().last_void = now;
        w.emit(format!("pvpvoid {now}"));
    }
    if shown && rest.first() == Some(&"void") {
        // 024: a raid that ended with nothing sent (time ran out) is void on the server.
        if let Some(r) = w.resource_mut::<Fight>().result.as_mut() {
            r.stars = 0;
        }
        w.resource_mut::<Pvp>().trophies_won = 0;
        toast(w, NOTHING_SENT);
    }
}

/// How long a new village's search waits for its first save (wave 4).
pub const FIRST_SAVE_WAIT_MS: u64 = 10_000;

/// F-09: the server voids at most one call-off per attacker in any 24 hours (024).
pub const VOID_GAP_MS: u64 = 24 * 60 * 60 * 1000;

/// A second call-off inside the day is a surrender like any other.
pub const LOSS_TODAY: &str = "Surrender counts as a loss: you already called off an attack today";

/// This device called off a begun raid in the last 24 hours.
pub fn void_spent(w: &World) -> bool {
    let last = w.resource::<Pvp>().last_void;
    last > 0 && crate::wall_ms(w).saturating_sub(last) < VOID_GAP_MS
}

/// A PvP raid the server voided because nothing was sent (024): no trophies either way.
pub const NOTHING_SENT: &str = "Nothing was sent, so this raid doesn't count: no trophies lost.";

/// Raid events from `get_state` (`id:kind:n:day:raid`, oldest first), each
/// (raid, kind) applied once (`Town::apply_raid`), however often they
/// arrive and whatever `last_event` says. Returns the ids to mark applied.
pub fn apply_events(w: &mut World, events: &[(u64, String, u32, String)]) -> Vec<u64> {
    let mut ids = Vec::new();
    let mut lost = (0u32, 0u32);
    let mut won = (0u32, 0u32);
    // Wave 4: loot (a raid's or a revenge's) that full storage couldn't hold, said, not lost silently.
    let mut spilled = (0u32, 0u32);
    // Group by (raid, kind): all of one raid's `trap` events are one pair.
    let mut groups: Vec<(String, String, Vec<u32>)> = Vec::new();
    for (id, kind, n, raid) in events {
        ids.push(*id);
        match groups.iter_mut().find(|g| g.0 == *raid && g.1 == *kind) {
            Some(g) => g.2.push(*n),
            None => groups.push((raid.clone(), kind.clone(), vec![*n])),
        }
    }
    for (raid, kind, ns) in groups {
        let Some(moved) = w.resource_mut::<Town>().apply_raid(&raid, &kind, &ns) else { continue };
        let total = ns.iter().fold(0u32, |a, &n| a.saturating_add(n));
        match kind.as_str() {
            "lost_gold" => lost.0 += moved,
            "lost_grain" => lost.1 += moved,
            "loot_gold" => {
                won.0 += moved;
                spilled.0 += total.saturating_sub(moved);
            }
            "loot_grain" => {
                won.1 += moved;
                spilled.1 += total.saturating_sub(moved);
            }
            _ => {}
        }
    }
    if lost != (0, 0) {
        let mut t = w.resource_mut::<Town>();
        t.raided_gold = t.raided_gold.saturating_add(lost.0);
        t.raided_grain = t.raided_grain.saturating_add(lost.1);
    }
    if won != (0, 0) || spilled != (0, 0) {
        toast(w, loot_line(won, spilled));
    }
    ids
}

/// The raid-loot toast: what landed, and what full storage couldn't hold (wave 4).
pub fn loot_line(won: (u32, u32), spilled: (u32, u32)) -> String {
    let mut line = format!("⚔️ Raid loot: +{} 🪙 +{} 🌾", won.0, won.1);
    let mut lost = Vec::new();
    if spilled.0 > 0 {
        lost.push(format!("{} gold", crate::screens::num(u64::from(spilled.0))));
    }
    if spilled.1 > 0 {
        lost.push(format!("{} grain", crate::screens::num(u64::from(spilled.1))));
    }
    if !lost.is_empty() {
        line.push_str(&format!(". Storage full: {} didn't fit", lost.join(" and ")));
    }
    line
}
