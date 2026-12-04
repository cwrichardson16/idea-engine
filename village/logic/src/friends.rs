//! Friends and the friends leaderboard (migration 019, FRIENDS-BOARD.md).
//! The board panel asks the server for the board while it is open (and again
//! every 30 s); add by code, accept and remove go one at a time through the
//! same `hud.ask` as every other request (cloud.rs). Nothing here is in the
//! save: friends live in their own server tables.

use crate::*;

/// While the board is open, it is read again this often.
pub const BOARD_POLL_MS: u64 = 30_000;
/// A friend code: 6 of these (no 0/O/1/I/L).
pub const CODE_ABC: &str = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";
pub const CODE_LEN: usize = 6;

/// One player on the board: me or a friend.
#[derive(Clone, Debug, Default, PartialEq, Eq, Data)]
pub struct Mate {
    pub id: String,
    pub name: String,
    pub keep: u32,
    pub trophies: u32,
    /// Counted Anki minutes over their last 7 days.
    pub study: u32,
}

/// A friends request waiting to go: fadd (a code), faccept or fremove (an id).
#[derive(Clone, Debug, Default, PartialEq, Eq, Data)]
pub struct Op {
    pub kind: String,
    pub arg: String,
}

/// A request waiting: who, by name only (no numbers until friends).
#[derive(Clone, Debug, Default, PartialEq, Eq, Data)]
pub struct FriendReq {
    pub id: String,
    pub name: String,
    /// The panel's test id (`fin-1`, `fout-1`, by position; set for the HUD).
    pub tid: String,
}

/// A ranked row as the panel draws it.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct FriendRow {
    pub rank: u32,
    pub id: String,
    pub name: String,
    pub keep: u32,
    pub trophies: u32,
    pub study: u32,
    pub me: bool,
    pub tid: String,
}

#[derive(Default, Resource)]
pub struct Friends {
    /// The board panel is open: read the board now and every 30 s.
    pub watch: bool,
    pub next: u64,
    /// The board has been read once (then `rows` holds at least me).
    pub fetched: bool,
    pub code: String,
    pub me: String,
    pub rows: Vec<Mate>,
    pub incoming: Vec<FriendReq>,
    pub outgoing: Vec<FriendReq>,
    /// Asks waiting to go, oldest first, and the one out now.
    pub ops: Vec<Op>,
    pub sending: Option<Op>,
    /// What the panel says about the last add/accept/remove, or why the board can't load.
    pub note: String,
}

/// The board answer's fields (after `id ok`): code, me, rows, incoming, outgoing.
pub fn parse_board(rest: &[&str]) -> (String, String, Vec<Mate>, Vec<FriendReq>, Vec<FriendReq>) {
    let field = |i: usize| rest.get(i).copied().unwrap_or("");
    let rows = field(2)
        .split(';')
        .filter_map(|r| {
            let mut f = r.splitn(5, ',');
            let id = f.next()?.to_string();
            let keep = f.next()?.parse().ok()?;
            let trophies = f.next()?.parse().ok()?;
            let study = f.next()?.parse().ok()?;
            let name = f.next()?.to_string();
            (!id.is_empty()).then_some(Mate { id, name, keep, trophies, study })
        })
        .collect();
    let reqs = |s: &str| -> Vec<FriendReq> {
        s.split(';')
            .filter_map(|r| {
                let (id, name) = r.split_once(',')?;
                (!id.is_empty()).then(|| FriendReq { id: id.to_string(), name: name.to_string(), tid: String::new() })
            })
            .collect()
    };
    (field(0).to_string(), field(1).to_string(), rows, reqs(field(3)), reqs(field(4)))
}

/// Ranks the board: by trophies (`study` false) or by this week's study
/// minutes (`study` true), most first; ties share a rank (1, 1, 3) and are
/// listed by the other number, then by name.
pub fn ranked(rows: &[Mate], me: &str, study: bool) -> Vec<FriendRow> {
    let key = |m: &Mate| if study { (m.study, m.trophies) } else { (m.trophies, m.study) };
    let mut v: Vec<&Mate> = rows.iter().collect();
    v.sort_by(|a, b| key(b).cmp(&key(a)).then_with(|| a.name.cmp(&b.name)).then_with(|| a.id.cmp(&b.id)));
    let mut out: Vec<FriendRow> = Vec::with_capacity(v.len());
    for (i, m) in v.iter().enumerate() {
        let main = |m: &Mate| if study { m.study } else { m.trophies };
        let rank = match out.last() {
            Some(prev) if main(m) == if study { prev.study } else { prev.trophies } => prev.rank,
            _ => i as u32 + 1,
        };
        out.push(FriendRow {
            rank,
            id: m.id.clone(),
            name: m.name.clone(),
            keep: m.keep.clamp(1, 8),
            trophies: m.trophies,
            study: m.study,
            me: m.id == me,
            tid: format!("{}-{}", if study { "fs" } else { "ft" }, i + 1),
        });
    }
    out
}

/// A typed code as the server reads it: letters and digits, upper case; None unless 6 from the alphabet.
pub fn clean_code(s: &str) -> Option<String> {
    let c: String = s.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_uppercase()).collect();
    (c.len() == CODE_LEN && c.chars().all(|ch| CODE_ABC.contains(ch))).then_some(c)
}

fn is_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

/// The page's friends commands: `friends open|close`, `friend add <code>`,
/// `friend accept|remove <id>`. True when it was one.
pub fn command(w: &mut World, cmd: &str) -> bool {
    if cmd == "friends open" || cmd == "friends close" {
        let mut f = w.resource_mut::<Friends>();
        f.watch = cmd == "friends open";
        f.next = 0;
        if f.watch {
            f.note.clear();
        }
        return true;
    }
    let Some(rest) = cmd.strip_prefix("friend ") else { return false };
    let (verb, arg) = rest.split_once(' ').unwrap_or((rest, ""));
    let arg = arg.trim();
    let op = match verb {
        "add" => match clean_code(arg) {
            Some(c) if c == w.resource::<Friends>().code => {
                w.resource_mut::<Friends>().note = "That's your own code: send it to a friend".into();
                return true;
            }
            Some(c) => ("fadd", c),
            None => {
                w.resource_mut::<Friends>().note = "A friend code has 6 letters and numbers".into();
                return true;
            }
        },
        "accept" if is_id(arg) => ("faccept", arg.to_string()),
        "remove" if is_id(arg) => ("fremove", arg.to_string()),
        _ => return true,
    };
    let mut f = w.resource_mut::<Friends>();
    if f.ops.len() < 8 && !f.ops.iter().any(|o| o.kind == op.0 && o.arg == op.1) {
        f.ops.push(Op { kind: op.0.to_string(), arg: op.1 });
    }
    f.note = match op.0 {
        "fadd" => "Looking up that code…".into(),
        _ => String::new(),
    };
    true
}

/// The next friends request, if one is due (signed in only; cloud.rs checks).
pub fn next_ask(w: &mut World, now: u64) -> Option<(String, Vec<String>)> {
    let mut f = w.resource_mut::<Friends>();
    if f.sending.is_some() {
        return None;
    }
    if !f.ops.is_empty() {
        let op = f.ops.remove(0);
        f.sending = Some(op.clone());
        return Some((op.kind, vec![op.arg]));
    }
    if f.watch && now >= f.next {
        f.next = now + BOARD_POLL_MS;
        return Some(("fboard".into(), Vec::new()));
    }
    None
}

fn add_note(state_or_reason: &str, name: &str, ok: bool) -> String {
    match (ok, state_or_reason) {
        (true, "friends") => format!("You and {name} are friends now"),
        (true, _) => format!("Asked {name}: you'll be friends once they accept"),
        (false, "slow") => "Too many codes tried: wait an hour and try again".into(),
        (false, "unknown") => "No village has that code: check it and try again".into(),
        (false, "self") => "That's your own code: send it to a friend".into(),
        (false, "full") => "Your friends list is full (50)".into(),
        (false, "their_full") => "Their friends list is full".into(),
        (false, "none") => "That request was taken back".into(),
        (false, _) => "That didn't work: try again".into(),
    }
}

/// The server answered a friends request (`kind`: fboard, fadd, faccept, fremove).
/// Returns true when the sign-in ran out (cloud.rs signs in again).
pub fn answer(w: &mut World, kind: &str, what: &str, rest: &[&str]) -> bool {
    let sent = w.resource_mut::<Friends>().sending.take();
    match what {
        "auth" => {
            // Sign in again, then send the same request.
            let mut f = w.resource_mut::<Friends>();
            if let Some(op) = sent {
                f.ops.insert(0, op);
            } else {
                f.next = 0;
            }
            return true;
        }
        // An add, accept or remove that failed isn't sent again by itself (an add may
        // already count against the hourly tries): the panel says to try again.
        "offline" => {
            w.resource_mut::<Friends>().note = if sent.is_some() {
                "Offline: that didn't go through. Try again when connected".into()
            } else {
                "Offline: friends need a connection".into()
            };
            return false;
        }
        "error" => {
            let why = rest.first().copied().unwrap_or("");
            w.resource_mut::<Friends>().note = if why.starts_with("HTTP 404") {
                "Friends aren't open yet: coming soon".into()
            } else if sent.is_some() {
                "That didn't go through: try again".into()
            } else {
                "Couldn't reach the board: trying again".into()
            };
            return false;
        }
        _ => {}
    }
    let mut f = w.resource_mut::<Friends>();
    match kind {
        "fboard" => {
            let (code, me, rows, incoming, outgoing) = parse_board(rest);
            f.code = code;
            f.me = me;
            f.rows = rows;
            f.incoming = incoming;
            f.outgoing = outgoing;
            f.fetched = true;
            if f.note.starts_with("Couldn't reach") || f.note.starts_with("Offline") {
                f.note.clear();
            }
        }
        _ => {
            let ok = rest.first() == Some(&"1");
            let state = rest.get(1).copied().unwrap_or("");
            let name = rest.get(2).copied().unwrap_or("them");
            f.note = match kind {
                "fadd" => add_note(state, name, ok),
                "faccept" if ok => "Friends now: they're on your board".into(),
                "faccept" => add_note(state, name, false),
                _ => String::new(),
            };
            // Whatever changed shows on the board at once.
            f.next = 0;
        }
    }
    false
}

/// The panel's parts for the HUD.
pub struct FriendsHud {
    pub fetched: bool,
    pub code: String,
    pub by_trophies: Vec<FriendRow>,
    pub by_study: Vec<FriendRow>,
    pub incoming: Vec<FriendReq>,
    pub outgoing: Vec<FriendReq>,
    pub note: String,
    pub busy: bool,
}

fn tagged(reqs: &[FriendReq], tag: &str) -> Vec<FriendReq> {
    reqs.iter().enumerate().map(|(i, r)| FriendReq { tid: format!("{tag}-{}", i + 1), ..r.clone() }).collect()
}

pub fn hud(w: &World) -> FriendsHud {
    let f = w.resource::<Friends>();
    FriendsHud {
        fetched: f.fetched,
        code: f.code.clone(),
        by_trophies: ranked(&f.rows, &f.me, false),
        by_study: ranked(&f.rows, &f.me, true),
        incoming: tagged(&f.incoming, "fin"),
        outgoing: tagged(&f.outgoing, "fout"),
        note: f.note.clone(),
        busy: f.sending.is_some() || !f.ops.is_empty(),
    }
}
