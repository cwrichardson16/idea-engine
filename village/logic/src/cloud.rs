//! Cloud save (SPEC-3 T3). One request at a time goes out through `hud.ask`
//! (see village/data); its answer comes back in the live `net` argument.
//! Steps: join (once per device) → sign in → fetch the cloud save and any
//! review events → upload each changed save with the version it was based on.
//! A conflict means another device saved first: its save wins and loads here.
//! Offline: keep playing on the local save and retry.

use crate::economy::*;
use crate::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]
pub enum Step {
    /// Waiting for the page's credentials and the local save to load.
    #[default]
    Off,
    Join,
    SignIn,
    Fetch,
    Ready,
    /// This device's account no longer signs in: its village was moved to
    /// another device with a restore code. Play stays local; a code can be claimed.
    Moved,
}

#[derive(Default, Resource)]
pub struct Cloud {
    /// The device's player account (from `join`, kept by the page).
    pub email: String,
    pub password: String,
    pub token: String,
    pub step: Step,
    /// The cloud save's version this device's save builds on.
    pub version: i64,
    pub next_id: u64,
    /// The request out now: its id and the ask text the HUD publishes.
    pub pending: u64,
    pub ask: String,
    /// The save text last accepted by the server, and the one in flight.
    pub sent: String,
    pub sending: String,
    /// The newest save text the page kept (`v2|ms|town@wall`), waiting to go up.
    pub dirty: String,
    /// Review events applied here and not yet marked applied on the server.
    pub applied: Vec<u64>,
    pub sending_events: Vec<u64>,
    /// Village ms before which nothing is sent (backoff, throttle).
    pub wait_until: u64,
    pub last_put: u64,
    /// The last line read from `net`, so one answer is handled once.
    pub seen: String,
    pub status: String,
    /// When the save this device loaded at Play was made (real ms); a cloud
    /// save made later came from another device and wins.
    pub local_wall: f64,
    /// After a conflict: the next fetch takes the cloud save whatever its time.
    pub take_cloud: bool,
    /// Has this device fetched once since Play? After that, only a higher
    /// cloud version (another device) replaces the village here.
    pub synced: bool,
    /// The kind of the request out now (join, signin, state, save, mkcode, claim).
    pub pending_kind: String,
    /// Restore: this account's one-time code once made, a code typed here to
    /// claim another device's village, and a code asked for.
    pub code: String,
    pub claim: String,
    pub want_code: bool,
    /// The cloud save can't be read by this build: never upload over it.
    pub unreadable: bool,
    /// Feedback (the lightbulb, and Settings' old `bug` box): reports waiting to
    /// go (sent once signed in, oldest first), the one out now, the village ms
    /// before which none is sent (offline retry), what the panel says while one
    /// waits for a connection, and how many the server took this session.
    pub feedback: Vec<Feedback>,
    pub feedback_sending: Option<Feedback>,
    pub feedback_wait: u64,
    pub feedback_note: String,
    pub feedback_sent: u32,
    /// Each queued report's number (the last one given), the last the server
    /// took, and the last it refused for good with its reason: the panel says
    /// "Thanks" only for its own report once taken, and keeps the words when refused.
    pub feedback_queued: u32,
    pub feedback_ok_id: u32,
    pub feedback_refused_id: u32,
    pub feedback_refused: String,
    /// The next periodic fetch (village ms): new server events every 60 s, never mid-raid.
    pub next_poll: u64,
    /// The Anki link: the pairing code once made, a code asked for, whether
    /// the study panel is open (its state is fetched then, every 60 s), and
    /// the last state read.
    pub anki_code: String,
    pub want_anki_code: bool,
    pub anki_watch: bool,
    pub anki_next: u64,
    /// When the last study-state read went out (village ms): an early read (new
    /// rewards, a fresh pairing) never comes sooner than ANKI_MIN_GAP_MS after it.
    pub anki_last: u64,
    /// Reads in a row with nothing new (a code showing, or failures): each run
    /// of them waits longer (backoff), back to the normal pace once anything changes.
    pub anki_quiet: u32,
    pub anki: Anki,
    /// QR linking: the one-time token from Anki's QR code (`?link=`), claimed for
    /// this account once the player said yes and the device is signed in.
    pub anki_claim: String,
    pub anki_claim_sent: String,
    /// "Erase my data" (migration 020): asked for (sent once signed in), and what the
    /// confirm window says ("" while nothing is wrong; ERASING while it is out).
    pub want_erase: bool,
    pub erase_note: String,
    /// An erase went out and its answer never came back (or the page was closed while it
    /// was out; the page keeps this as `erasePending`). If this account no longer signs
    /// in, the erase finished: start fresh instead of saying "moved".
    pub erase_sent: bool,
    /// An earlier erase's answer was lost (offline, or the page was closed): it may have
    /// finished. Only a successful sign-in (the account still exists) or a done answer
    /// clears it; a refused erase later (e.g. a run-out token) does not.
    pub erase_unsure: bool,
}

/// One feedback report: its kind (`broken`, `idea`, `better`), the player's
/// words and the auto-context (a JSON object: build, Keep, screen, device,
/// the last actions by name; never card contents). The save goes with it when
/// it is sent. `tries` counts server errors (a report is dropped after many).
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Feedback {
    pub kind: String,
    pub text: String,
    pub meta: String,
    pub tries: u32,
    /// Its number this session (`Cloud::feedback_queued`).
    pub id: u32,
}

/// At most this many reports wait at once; the panel says to wait past it.
pub const FEEDBACK_QUEUE: usize = 5;
/// A report the server keeps failing (HTTP 5xx) is dropped after this many tries (~10 minutes).
const FEEDBACK_TRIES: u32 = 40;
pub const FEEDBACK_WAITING: &str = "No connection right now: it will send by itself when you're back online.";
/// What the erase window says while the erase is out.
pub const ERASING: &str = "Erasing…";
/// Said when this device's village moved away by a restore code: nothing was erased.
pub const ERASE_MOVED: &str = "This village moved to another device: erase it from that one. Nothing was erased.";
/// Said when the connection dropped after the erase went out: it may or may not have finished.
pub const ERASE_UNSURE: &str = "The connection dropped before the answer came. Tap Erase everything again to finish.";
/// Said when the erase can't go now: nothing was erased.
pub const ERASE_OFFLINE: &str = "No connection right now. Nothing was erased: try again when you're online.";

/// The server's view of today's studying (the anki function's `state`).
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Anki {
    /// Read at least once; then whether Anki is linked.
    pub fetched: bool,
    pub linked: bool,
    pub credited: u32,
    pub raw: u32,
    pub cap: u32,
    pub cleared: bool,
    pub due: u32,
    pub remaining: u32,
    pub streak: u32,
    /// Why some minutes didn't count ("" when none).
    pub gap: String,
    /// Cards (v19): today's counted cards, how many card tiers this player
    /// can open (3 free, 5 Pro; 0 from a server before cards) and the bits
    /// of today's opened card chests (bit 0 Bronze ... bit 4 Mythic).
    pub cards: u32,
    pub card_tiers: u32,
    pub card_chests: u32,
    /// The last failure to show ("" when fine).
    pub error: String,
}

const RETRY_MS: u64 = 15_000;
const SAVE_GAP_MS: u64 = 5_000;
/// Server events and the study panel's state are read again this often.
pub const POLL_MS: u64 = 60_000;
/// While the study panel shows a pairing code, its state is read this often,
/// so it flips to linked within seconds of pairing in Anki.
pub const PAIR_POLL_MS: u64 = 5_000;
/// The longest wait between pairing checks once a code has shown a while (backoff).
pub const PAIR_POLL_MAX_MS: u64 = 30_000;
/// The longest wait after the study state keeps failing (backoff).
pub const ANKI_RETRY_MAX_MS: u64 = 300_000;
/// Two study-state reads are never closer than this (M-02: the state poll and
/// the study poll once woke each other up every frame, ~75 requests per opening).
pub const ANKI_MIN_GAP_MS: u64 = 3_000;

/// The next pairing check: every 5 s at first, then 10 and 20 s, at most 30 s.
fn pair_gap(quiet: u32) -> u64 {
    (PAIR_POLL_MS << (quiet / 3).min(3)).min(PAIR_POLL_MAX_MS)
}

/// The next read after a failure: 15 s, doubling each time, at most 5 minutes.
fn retry_gap(quiet: u32) -> u64 {
    (RETRY_MS << quiet.min(5)).min(ANKI_RETRY_MAX_MS)
}

impl Cloud {
    /// Read the study state soon (new rewards landed): only while the panel is
    /// open, and never sooner than ANKI_MIN_GAP_MS after the last read.
    fn kick_anki(&mut self, now: u64) {
        if self.anki_watch {
            self.anki_next = self.anki_next.min(now.max(self.anki_last + ANKI_MIN_GAP_MS));
        }
    }
}

impl Cloud {
    /// Reports waiting to go: queued, plus the one out now.
    pub fn feedback_waiting(&self) -> usize {
        self.feedback.len() + usize::from(self.feedback_sending.is_some())
    }

    /// The queue is full: `queue_feedback` would refuse another report.
    pub fn feedback_full(&self) -> bool {
        self.feedback_waiting() >= FEEDBACK_QUEUE
    }

    fn send(&mut self, kind: &str, token: &str, args: &[&str]) {
        self.next_id += 1;
        self.pending = self.next_id;
        self.pending_kind = kind.to_string();
        let mut ask = format!("{}\t{kind}\t{token}", self.pending);
        for a in args {
            ask.push('\t');
            ask.push_str(a);
        }
        self.ask = ask;
    }
}

/// `cred <email> <password>` from the page: this device's account.
pub fn set_cred(w: &mut World, arg: &str) {
    let mut parts = arg.split_whitespace();
    if let (Some(e), Some(p)) = (parts.next(), parts.next()) {
        let mut c = w.resource_mut::<Cloud>();
        c.email = e.to_string();
        c.password = p.to_string();
    }
}

/// The page kept a new save: queue it for upload.
pub fn kept(w: &mut World, text: &str) {
    let mut c = w.resource_mut::<Cloud>();
    // The page re-saves every few seconds; only a changed village goes up.
    if c.dirty.is_empty() || town_of(&c.dirty) != town_of(text) {
        c.dirty = text.to_string();
    }
}

/// The village part of a kept save (`v2|ms|<town>@wall`).
fn town_of(text: &str) -> &str {
    let body = text.rsplit_once('@').map_or(text, |(b, _)| b);
    body.splitn(3, '|').nth(2).unwrap_or("")
}

/// One tick: read an answer, then send the next request if one is due.
pub fn step(w: &mut World, net: &str) {
    // The full-base preview is a session view. Don't fetch, apply or upload
    // while it is on: a cloud save would replace the preview, and an upload
    // would write it over the player's village.
    if w.try_resource::<crate::FullBaseDemo>().is_some_and(|d| d.on) {
        return;
    }
    let now = now_ms(w);
    if !w.resource::<Ui>().loaded {
        // Onboarding A: before the game is entered only the title's restore code goes
        // out (and its answer comes back). No account is made and nothing is saved here.
        if !net.is_empty() && w.resource::<Cloud>().seen != net && w.resource::<Cloud>().pending_kind == "claim" {
            w.resource_mut::<Cloud>().seen = net.to_string();
            answer(w, net, now);
        }
        let mut c = w.resource_mut::<Cloud>();
        if c.pending == 0 && !c.claim.is_empty() {
            let code = std::mem::take(&mut c.claim);
            c.send("claim", "", &[&code]);
        }
        return;
    }
    if !net.is_empty() && w.resource::<Cloud>().seen != net {
        w.resource_mut::<Cloud>().seen = net.to_string();
        answer(w, net, now);
    }
    let raid = fight::active(w);
    let failed = w.resource::<Ui>().load_failed;
    let tz = w.resource::<Tz>().0.to_string();
    let pvp_ask = pvp::next_ask(w);
    let pvp_on = w.resource::<pvp::Pvp>().on;
    let mut c = w.resource_mut::<Cloud>();
    if c.pending != 0 {
        return;
    }
    // Restore requests go ahead of the save loop (and of any backoff). A claim
    // replaces the village, so never mid-raid.
    if !c.claim.is_empty() && !raid {
        let code = std::mem::take(&mut c.claim);
        c.send("claim", "", &[&code]);
        return;
    }
    // "Erase my data" goes ahead of everything else once signed in (never mid-raid).
    if c.want_erase && !c.token.is_empty() && !raid {
        c.want_erase = false;
        c.erase_sent = true;
        let t = c.token.clone();
        c.send("erase", &t, &["ERASE"]);
        drop(c);
        // The page keeps it, so a closed tab still finishes the fresh start next time.
        w.emit("erase sent".to_string());
        return;
    }
    // Feedback goes once signed in, one at a time; offline, it waits its own retry
    // (the save loop's backoff isn't touched), and never stops play.
    if !c.feedback.is_empty() && !c.token.is_empty() && now >= c.feedback_wait {
        let f = c.feedback.remove(0);
        let (t, save) = (c.token.clone(), c.dirty.clone());
        c.send("feedback", &t, &[&f.kind, &f.text, &f.meta, &save]);
        c.feedback_sending = Some(f);
        return;
    }
    if c.want_code && !c.token.is_empty() {
        c.want_code = false;
        let t = c.token.clone();
        c.send("mkcode", &t, &[]);
        return;
    }
    // A QR claim waits until sign-in has finished (the village fetched, Ready),
    // so a "Link" tapped while signing in is kept, then sent after the state read.
    if !c.anki_claim.is_empty() && !c.token.is_empty() && c.step == Step::Ready {
        let (t, token) = (c.token.clone(), std::mem::take(&mut c.anki_claim));
        c.anki_claim_sent = token.clone();
        c.send("ankiqr", &t, &[&token]);
        return;
    }
    if c.want_anki_code && !c.token.is_empty() {
        c.want_anki_code = false;
        let t = c.token.clone();
        c.send("ankicode", &t, &[]);
        return;
    }
    if now < c.wait_until {
        return;
    }
    // PvP (pvp.rs): a raid's finish, its begin, a search. Signed in only;
    // these go mid-raid too (they never replace the village).
    if let Some((kind, args)) = pvp_ask.filter(|_| !c.token.is_empty() && c.step != Step::Moved) {
        let t = c.token.clone();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        c.send(kind, &t, &args);
        return;
    }
    // Friends (friends.rs): an add/accept/remove, or the open board's read. Signed in, not mid-raid.
    if c.step == Step::Ready && !c.token.is_empty() && !raid {
        drop(c);
        let ask = friends::next_ask(w, now).or_else(|| dlog::next_ask(w, now));
        c = w.resource_mut::<Cloud>();
        if let Some((kind, args)) = ask {
            let t = c.token.clone();
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            c.send(&kind, &t, &args);
            return;
        }
    }
    if c.anki_watch && c.step == Step::Ready && now >= c.anki_next {
        c.anki_next = now + POLL_MS;
        c.anki_last = now;
        let t = c.token.clone();
        c.send("anki", &t, &[]);
        return;
    }
    match c.step {
        Step::Off => {
            c.step = if c.email.is_empty() { Step::Join } else { Step::SignIn };
            c.status = "☁️ connecting".into();
        }
        Step::Join => c.send("join", "", &[]),
        Step::SignIn => {
            let (e, p) = (c.email.clone(), c.password.clone());
            c.send("signin", "", &[&e, &p]);
        }
        Step::Fetch => {
            // A fetch may replace the village: never mid-raid.
            if raid {
                return;
            }
            let t = c.token.clone();
            c.send("state", &t, &[&tz]);
        }
        Step::Moved => {}
        Step::Ready => {
            // Never upload over a save this device couldn't read (lib.rs `load`).
            if failed || c.unreadable {
                return;
            }
            let has_events = !c.applied.is_empty();
            if (c.dirty != c.sent || has_events) && !c.dirty.is_empty() && now >= c.last_put + SAVE_GAP_MS {
                let (t, base, text) = (c.token.clone(), c.version.to_string(), c.dirty.clone());
                let events: Vec<String> = c.applied.iter().map(|n| n.to_string()).collect();
                c.sending = text.clone();
                c.sending_events = c.applied.clone();
                c.last_put = now;
                let contract = SAVE_CONTRACT.to_string();
                // With PvP on the server, the base snapshot of this very save
                // goes with it (MULTIPLAYER-SPEC 2.2); never to a server without it.
                let snap = if pvp_on { read_kept(&text).map(|(then, _, town)| pvp::snapshot(&town, then)) } else { None };
                let events = events.join(",");
                let mut args = vec![base.as_str(), contract.as_str(), events.as_str(), text.as_str(), tz.as_str()];
                if let Some(snap) = &snap {
                    args.push(snap);
                }
                c.send("save", &t, &args);
            } else if !raid && now >= c.next_poll {
                // Every 60 s outside a raid: anything new from the server (Anki rewards).
                c.next_poll = now + POLL_MS;
                c.step = Step::Fetch;
                let t = c.token.clone();
                c.send("state", &t, &[&tz]);
            }
        }
    }
}

fn answer(w: &mut World, line: &str, now: u64) {
    let mut f = line.split('\t');
    let id: u64 = f.next().and_then(|n| n.parse().ok()).unwrap_or(0);
    let what = f.next().unwrap_or("");
    let rest: Vec<&str> = f.collect();
    let (step, kind) = {
        let c = w.resource::<Cloud>();
        if id == 0 || id != c.pending {
            return;
        }
        (c.step, c.pending_kind.clone())
    };
    {
        let mut c = w.resource_mut::<Cloud>();
        c.pending = 0;
        c.ask.clear();
    }
    if kind == "feedback" {
        return feedback_answer(w, what, &rest, now);
    }
    if kind == "mkcode" || kind == "claim" {
        return restore_answer(w, &kind, what, &rest);
    }
    if kind == "erase" {
        return erase_answer(w, what, &rest);
    }
    if matches!(kind.as_str(), "fboard" | "fadd" | "faccept" | "fremove") {
        if friends::answer(w, &kind, what, &rest) {
            let mut c = w.resource_mut::<Cloud>();
            c.token.clear();
            c.step = Step::SignIn;
        }
        return;
    }
    if kind == "ankicode" || kind == "anki" || kind == "ankiqr" {
        return anki_answer(w, &kind, what, &rest, now);
    }
    if kind == "dlog" {
        if dlog::answer(w, what, &rest) {
            let mut c = w.resource_mut::<Cloud>();
            c.token.clear();
            c.step = Step::SignIn;
        }
        return;
    }
    if kind == "match" || kind == "revenge" || kind == "begin" || kind == "finish" {
        match what {
            "auth" => {
                let mut c = w.resource_mut::<Cloud>();
                c.token.clear();
                c.step = Step::SignIn;
            }
            "offline" => w.resource_mut::<Cloud>().wait_until = now + RETRY_MS,
            "error" if kind == "finish" && !rest.first().is_some_and(|r| r.starts_with("HTTP 4")) => {
                w.resource_mut::<Cloud>().wait_until = now + RETRY_MS;
            }
            _ => {}
        }
        // A finish that couldn't go yet stays due; anything else is answered.
        if kind == "finish" && (what == "offline" || what == "auth") {
            return;
        }
        if kind == "finish" && what == "error" && !rest.first().is_some_and(|r| r.starts_with("HTTP 4")) {
            return;
        }
        if kind == "begin" && (what == "offline" || what == "auth") {
            return;
        }
        if (kind == "match" || kind == "revenge") && what == "auth" {
            return;
        }
        return pvp::answer(w, &kind, what, &rest);
    }
    match what {
        "offline" | "error" => {
            let mut c = w.resource_mut::<Cloud>();
            c.wait_until = now + RETRY_MS;
            // An erase waiting for this sign-in never goes later by itself.
            if c.want_erase {
                c.want_erase = false;
                c.erase_note = ERASE_OFFLINE.into();
            }
            c.status = if what == "offline" { "📴 offline: saved on this device".into() } else { "☁️ retrying".into() };
        }
        "auth" => {
            let mut c = w.resource_mut::<Cloud>();
            c.token.clear();
            // The account's sign-in no longer works: the village moved to
            // another device. Never upload it into a new account (a copy).
            // The account no longer signs in after an erase went out: the erase finished.
            if step == Step::SignIn && c.erase_sent {
                drop(c);
                return fresh_start(w);
            }
            if step == Step::SignIn {
                c.step = Step::Moved;
                c.status = "☁️ this village moved to another device".into();
                if c.want_erase {
                    c.want_erase = false;
                    c.erase_note = ERASE_MOVED.into();
                }
            } else {
                c.step = Step::SignIn;
            }
        }
        "ok" => match step {
            Step::Join => {
                if let (Some(e), Some(p)) = (rest.first(), rest.get(1)) {
                    let mut c = w.resource_mut::<Cloud>();
                    c.email = e.to_string();
                    c.password = p.to_string();
                    c.step = Step::SignIn;
                    drop(c);
                    w.emit(format!("cred {e} {p}"));
                }
            }
            Step::SignIn => {
                let mut c = w.resource_mut::<Cloud>();
                c.token = rest.first().unwrap_or(&"").to_string();
                c.step = Step::Fetch;
                // Still signs in: an erase that went out earlier never finished. Always
                // settled here (the erase about to go out, if any, marks itself sent again).
                if c.erase_sent || c.erase_unsure {
                    c.erase_sent = false;
                    c.erase_unsure = false;
                    if !c.want_erase && (c.erase_note == ERASING || c.erase_note == ERASE_UNSURE) {
                        c.erase_note = "Nothing was erased: try again.".into();
                    }
                    drop(c);
                    w.emit("erase off".to_string());
                }
            }
            Step::Fetch => fetched(w, &rest),
            Step::Ready => {
                let mut c = w.resource_mut::<Cloud>();
                c.version = rest.first().and_then(|v| v.parse().ok()).unwrap_or(c.version);
                c.sent = std::mem::take(&mut c.sending);
                let done = std::mem::take(&mut c.sending_events);
                c.applied.retain(|e| !done.contains(e));
                c.status = "☁️ saved".into();
                drop(c);
                // The server holds the per-raid guard now: keep its newest pairs.
                if w.resource::<Town>().raid_seen.len() > RAID_SEEN_KEEP {
                    w.resource_mut::<Town>().trim_raid_seen();
                }
            }
            Step::Off | Step::Moved => {}
        },
        "conflict" => {
            // Another device saved first: its save is the newest truth. Fetch
            // it again (with any events) and take it; events counted here but
            // not in that save are counted again from it (its last_event).
            let mut c = w.resource_mut::<Cloud>();
            c.sending.clear();
            c.sending_events.clear();
            c.applied.clear();
            c.take_cloud = true;
            c.step = Step::Fetch;
            c.status = "☁️ loading your newer save".into();
        }
        _ => {}
    }
}

/// Queues a feedback report (with this device's save, once signed in). Returns
/// false when it can't be queued (no words, unknown kind, too many waiting).
pub fn queue_feedback(w: &mut World, kind: &str, text: &str, meta: String) -> bool {
    if !matches!(kind, "broken" | "idea" | "better") {
        return false;
    }
    let text: String = text.replace(['\t', '\n', '\r'], " ").trim().chars().take(2000).collect();
    if text.is_empty() {
        toast(w, "Say a few words first");
        return false;
    }
    let mut c = w.resource_mut::<Cloud>();
    if c.feedback_full() {
        drop(c);
        toast(w, "Hold on: your earlier feedback is still sending");
        return false;
    }
    c.feedback_queued += 1;
    let id = c.feedback_queued;
    c.feedback.push(Feedback { kind: kind.to_string(), text, meta, tries: 0, id });
    // Not signed in (offline from the start, or still joining): it waits for the
    // sign-in, so the panel says it's kept instead of "Sending..." forever.
    if c.token.is_empty() {
        c.feedback_note = FEEDBACK_WAITING.into();
    }
    true
}

fn feedback_answer(w: &mut World, what: &str, rest: &[&str], now: u64) {
    let Some(mut f) = w.resource_mut::<Cloud>().feedback_sending.take() else { return };
    let server_error = what == "error" && rest.first().is_some_and(|r| r.starts_with("HTTP 5"));
    match what {
        "ok" => {
            let mut c = w.resource_mut::<Cloud>();
            c.feedback_sent += 1;
            c.feedback_ok_id = f.id;
            if c.feedback.is_empty() {
                c.feedback_note.clear();
            }
        }
        "auth" => {
            // Sign in again, then send the same report.
            let mut c = w.resource_mut::<Cloud>();
            c.feedback.insert(0, f);
            c.token.clear();
            c.step = Step::SignIn;
        }
        "offline" => {
            let mut c = w.resource_mut::<Cloud>();
            c.feedback.insert(0, f);
            c.feedback_wait = now + RETRY_MS;
            c.feedback_note = FEEDBACK_WAITING.into();
        }
        _ if server_error && f.tries + 1 < FEEDBACK_TRIES => {
            f.tries += 1;
            let mut c = w.resource_mut::<Cloud>();
            c.feedback.insert(0, f);
            c.feedback_wait = now + RETRY_MS;
        }
        _ => {
            // Refused for good (a limit, a cap): say why; it isn't sent again.
            let why = rest.first().unwrap_or(&"try again later").to_string();
            let mut c = w.resource_mut::<Cloud>();
            c.feedback_note.clear();
            c.feedback_refused_id = f.id;
            c.feedback_refused = why.clone();
            drop(c);
            toast(w, format!("Couldn't send your feedback: {why}"));
        }
    }
}

/// `restorecode`: ask the server for this account's one-time code.
pub fn ask_code(w: &mut World) {
    if w.resource::<Cloud>().step == Step::Moved {
        return toast(w, "This village moved to another device: type its code here to play it");
    }
    let mut c = w.resource_mut::<Cloud>();
    c.want_code = true;
    c.code.clear();
    c.status = "☁️ making your restore code".into();
}

/// `restore <code>`: take over the village another device saved.
pub fn claim(w: &mut World, code: &str) {
    let code: String = code.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_uppercase();
    if code.len() != 8 {
        return toast(w, "A restore code has 8 letters and numbers");
    }
    let mut c = w.resource_mut::<Cloud>();
    c.claim = code;
    c.status = "☁️ checking the code".into();
}

fn restore_answer(w: &mut World, kind: &str, what: &str, rest: &[&str]) {
    match (kind, what) {
        ("mkcode", "ok") => {
            let mut c = w.resource_mut::<Cloud>();
            c.code = rest.first().unwrap_or(&"").to_string();
            c.status = "☁️ saved".into();
        }
        ("mkcode", "auth") => {
            // The sign-in ran out: sign in again, then make the code.
            let mut c = w.resource_mut::<Cloud>();
            c.token.clear();
            c.step = Step::SignIn;
            c.want_code = true;
        }
        ("claim", "ok") => {
            let (Some(e), Some(p)) = (rest.first(), rest.get(1)) else { return };
            let (e, p) = (e.to_string(), p.to_string());
            {
                let mut c = w.resource_mut::<Cloud>();
                c.email = e.clone();
                c.password = p.clone();
                c.token.clear();
                c.step = Step::SignIn;
                // The claimed village replaces this one, whatever its time.
                c.take_cloud = true;
                c.synced = false;
                c.version = 0;
                c.applied.clear();
                c.sending.clear();
                c.sending_events.clear();
                c.wait_until = 0;
                c.code.clear();
                c.status = "☁️ loading your village".into();
            }
            w.emit(format!("cred {e} {p}"));
            // The title waits for this before it enters (and marks the player as not new).
            w.emit("claimed".to_string());
            // Onboarding B6: a restored player is not new: the tour ends here.
            crate::tut::off(w);
        }
        (_, "offline") => {
            w.resource_mut::<Cloud>().status = "📴 offline: try again when connected".into();
            if kind == "claim" {
                w.emit("claim failed you're offline, try again when connected".to_string());
            }
        }
        _ => {
            let why = rest.first().copied().unwrap_or("try again");
            w.resource_mut::<Cloud>().status = "☁️ saved".into();
            if kind == "claim" {
                w.emit(format!("claim failed {why}"));
            }
            toast(w, format!("Restore: {why}"));
        }
    }
}

/// `erase ERASE` (Settings' "Erase my data", after the typed confirm): erase every row of
/// this player on the server and the sign-in, then start fresh here. Nothing is erased
/// locally until the server says it's done.
pub fn ask_erase(w: &mut World, word: &str) {
    if word != "ERASE" || fight::active(w) {
        return;
    }
    let mut c = w.resource_mut::<Cloud>();
    if c.erase_note == ERASING {
        return;
    }
    // No account was ever made for this device: nothing is on the server, so only the
    // village here goes.
    if c.email.is_empty() {
        drop(c);
        return fresh_start(w);
    }
    if c.step == Step::Moved {
        // Moved because the erase already finished (its answer was lost): start fresh.
        if c.erase_sent {
            drop(c);
            return fresh_start(w);
        }
        c.erase_note = ERASE_MOVED.into();
        return;
    }
    if c.token.is_empty() && c.step != Step::SignIn {
        c.erase_note = ERASE_OFFLINE.into();
        return;
    }
    c.want_erase = true;
    c.erase_note = ERASING.into();
}

fn erase_answer(w: &mut World, what: &str, rest: &[&str]) {
    let note = match (what, rest.first().copied()) {
        ("ok", Some("1")) => return fresh_start(w),
        ("auth", _) => {
            // The server refused it before erasing anything (a run-out sign-in, or a
            // village moved by a restore code): not pending any more, so a refused
            // sign-in after this is never taken as "it finished". Sign in again, then
            // erase (a moved village then says so: ERASE_MOVED).
            let mut c = w.resource_mut::<Cloud>();
            // An earlier lost answer still counts: then the erase may already be done.
            c.erase_sent = c.erase_unsure;
            let off = !c.erase_unsure;
            c.token.clear();
            c.step = Step::SignIn;
            c.want_erase = true;
            drop(c);
            if off {
                w.emit("erase off".to_string());
            }
            return;
        }
        // It went out: it may have finished. `erase_sent` stays, so the next try (or the
        // next sign-in) settles it.
        ("offline", _) => {
            let mut c = w.resource_mut::<Cloud>();
            c.erase_note = ERASE_UNSURE.into();
            c.erase_unsure = true;
            return;
        }
        ("error", Some(why)) if why.starts_with("HTTP 404") => "Erasing isn't switched on yet. Nothing was erased.".to_string(),
        _ => "Couldn't erase right now. Nothing was erased: try again.".to_string(),
    };
    // The server answered and erased nothing (one transaction): not pending any more.
    let mut c = w.resource_mut::<Cloud>();
    c.erase_note = note;
    // Unless an earlier answer was lost (that one may have finished).
    c.erase_sent = c.erase_unsure;
    let off = !c.erase_unsure;
    drop(c);
    if off {
        w.emit("erase off".to_string());
    }
}

/// After an erase: a brand-new village and no account on this device. The page is told
/// (`erased`) to forget its kept village, account and guide, and goes back to the title;
/// Play then starts like a first visit (a new account, the first-run guide).
pub fn fresh_start(w: &mut World) {
    let now = now_ms(w);
    let mut town = Town::new();
    // The new village starts now: nothing banked from before.
    for b in &mut town.buildings {
        b.mark = now;
    }
    *w.resource_mut::<Lift>() = Lift::default();
    edit::end(w);
    w.insert_resource(town);
    // `loaded` false: nothing is saved or sent until Play loads again.
    w.insert_resource(Ui::default());
    w.insert_resource(Cloud::default());
    w.insert_resource(friends::Friends::default());
    w.insert_resource(pvp::Pvp::default());
    w.insert_resource(crate::dlog::Log::default());
    w.emit("erased".to_string());
}

/// The cloud save and the review events waiting for this player.
fn fetched(w: &mut World, rest: &[&str]) {
    // The answer can land after a raid started (the request went out before):
    // replacing the village or paying rewards under the battle is never safe.
    // Drop it untouched (version, applied, events) and ask again once the raid
    // is over: the Ready poll is due at once, and a first fetch or a conflict's
    // fetch (take_cloud) stays in Fetch, which waits out the raid itself.
    if fight::active(w) {
        let mut c = w.resource_mut::<Cloud>();
        if c.synced && !c.take_cloud {
            c.step = Step::Ready;
            c.next_poll = 0;
        }
        return;
    }
    let version: i64 = rest.first().and_then(|v| v.parse().ok()).unwrap_or(0);
    let events = rest.get(1).copied().unwrap_or("");
    // The server's PvP block ("trophies,unseen,shield_ms"; empty before migration 010),
    // then the save. (A line without the block, three fields, is the save alone.)
    let (pvp_block, text) = match rest.len() {
        0..=3 => ("", rest.get(2).copied().unwrap_or("")),
        _ => (rest[2], rest[3]),
    };
    let mut told_trophies: Option<u32> = None;
    {
        let log_open = w.resource::<dlog::Log>().watch;
        let mut p = w.resource_mut::<pvp::Pvp>();
        // The ship switch AND the server's block (pvp.rs `PVP_LIVE`).
        p.on = p.live && !pvp_block.is_empty();
        let mut f = pvp_block.split(',');
        if let Some(t) = f.next().and_then(|t| t.parse::<u32>().ok()) {
            // M-21/F-16: the page keeps the count, shown before the server answers next time.
            if !p.trophies_known || p.trophies != t {
                told_trophies = Some(t);
            }
            p.trophies = t;
            p.trophies_known = true;
        }
        // The log button's badge: defenses not yet seen in the log (022 marks them as it reads).
        if !pvp_block.is_empty() {
            p.unseen = if log_open { 0 } else { pvp_block.split(',').nth(1).and_then(|u| u.parse().ok()).unwrap_or(0) };
        }
        // `trophies,unseen,shield_ms`: my shield, as the server holds it now
        // (a raid on me gives one); a block without it means none.
        if !pvp_block.is_empty() {
            p.shield_until = f.nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
        }
    }
    if let Some(t) = told_trophies {
        w.emit(format!("trophies {t}"));
    }
    let take = {
        let c = w.resource::<Cloud>();
        !text.is_empty()
            && (c.take_cloud || if c.synced { version > c.version } else { wall_of(text) > c.local_wall })
    };
    // A cloud save this build can't read (maybe a newer version's): never
    // upload over it from here, whichever is newer.
    let unreadable = !text.is_empty() && read_kept(text).is_none();
    if take && !unreadable {
        adopt(w, text);
    }
    {
        let now = now_ms(w);
        let mut c = w.resource_mut::<Cloud>();
        c.version = version;
        c.step = Step::Ready;
        c.take_cloud = false;
        c.synced = true;
        c.unreadable = unreadable;
        c.status = if unreadable {
            "☁️ the cloud save needs a newer version: not uploading".into()
        } else {
            "☁️ saved".into()
        };
        // Upload after this tick's save has captured what the events changed.
        c.last_put = now;
        c.next_poll = now + POLL_MS;
    }
    let mut told: Vec<String> = Vec::new();
    // Study events paid now for the first time (an event already paid here, waiting
    // for the server to hear, comes back on every read and is not news).
    let mut fresh = false;
    let mut raid_events: Vec<(u64, String, u32, String)> = Vec::new();
    for e in events.split(',').filter(|e| !e.is_empty()) {
        // `id:kind:n:day[:raid]`, oldest first; each id pays once (the save keeps the newest).
        let mut p = e.split(':');
        let (Some(Ok(id)), Some(kind), Some(Ok(n)), Some(Ok(day))) =
            (p.next().map(str::parse::<u64>), p.next(), p.next().map(str::parse::<u32>), p.next().map(str::parse::<u32>))
        else {
            continue;
        };
        // A raid's event: guarded by (raid, kind), not by `last_event` (a
        // raid committed late must still land, once).
        let raid = p.next().unwrap_or("");
        if !raid.is_empty() && RAID_KINDS.contains(&kind) {
            // PvP off here: leave them on the server, unapplied, for a build that has it.
            if !w.resource::<pvp::Pvp>().on {
                continue;
            }
            raid_events.push((id, kind.to_string(), n, raid.to_string()));
            continue;
        }
        let now = now_ms(w);
        let said = w.resource_mut::<Town>().apply_event(id, kind, n, day, now);
        fresh |= said.is_some();
        {
            // Applied now, or here already (a reload before the server heard).
            let mut c = w.resource_mut::<Cloud>();
            if !c.applied.contains(&id) {
                c.applied.push(id);
            }
        }
        if let Some(said) = said.filter(|s| !s.is_empty()) {
            // M-05: a chest gets its own opening moment in the UI (`chest <line>`),
            // not a line in the toast.
            if matches!(kind, "chest" | "week_chest" | "card_chest") {
                w.emit(format!("chest {said}"));
                chest_moment(w, true);
                sfx::chest(w);
            } else {
                told.push(said);
            }
        }
    }
    if !raid_events.is_empty() {
        let ids = pvp::apply_events(w, &raid_events);
        let mut c = w.resource_mut::<Cloud>();
        for id in ids {
            if !c.applied.contains(&id) {
                c.applied.push(id);
            }
        }
    }
    if !told.is_empty() {
        toast(w, told.join(" · "));
    }
    if fresh {
        // Rewards arrived: the study panel's numbers moved too (read soon, if it is open).
        let now = now_ms(w);
        w.resource_mut::<Cloud>().kick_anki(now);
    }
}

/// `anki link`: ask the server for a one-time code to type into the add-on.
pub fn ask_anki_code(w: &mut World) {
    if w.resource::<Cloud>().step == Step::Moved {
        return toast(w, "This village moved to another device");
    }
    let mut c = w.resource_mut::<Cloud>();
    c.want_anki_code = true;
    c.anki_code.clear();
    c.anki.error.clear();
}

/// `anki claim <token>`: the player said yes to "Link this Anki to your village?"
/// (the game was opened from Anki's QR code). Sent once signed in.
pub fn claim_anki(w: &mut World, token: &str) {
    if w.resource::<Cloud>().step == Step::Moved {
        return toast(w, "This village moved to another device");
    }
    let token: String = token.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').take(64).collect();
    if token.is_empty() {
        return;
    }
    let mut c = w.resource_mut::<Cloud>();
    c.anki_claim = token;
    c.anki.error.clear();
}

/// `study open` / `study close`: the study panel reads the server's state while open.
pub fn watch_anki(w: &mut World, on: bool) {
    let mut c = w.resource_mut::<Cloud>();
    c.anki_watch = on;
    if on {
        // A fresh opening reads at once (but not twice within the minimum gap) at the normal pace.
        c.anki_quiet = 0;
        c.anki_next = if c.anki_last == 0 { 0 } else { c.anki_last + ANKI_MIN_GAP_MS };
    }
}

fn anki_answer(w: &mut World, kind: &str, what: &str, rest: &[&str], now: u64) {
    if kind == "ankiqr" {
        let said = match what {
            "ok" => {
                // Anki collects its pairing code within seconds; read the panel's state soon.
                let mut c = w.resource_mut::<Cloud>();
                c.anki_quiet = 0;
                c.anki_next = now + PAIR_POLL_MS;
                c.anki.error.clear();
                "🔗 Anki is linking to this village: it finishes in a few seconds".to_string()
            }
            "auth" => {
                // Sign in again, then claim the same token.
                let mut c = w.resource_mut::<Cloud>();
                c.token.clear();
                c.step = Step::SignIn;
                c.anki_claim = std::mem::take(&mut c.anki_claim_sent);
                return;
            }
            "offline" => "Offline: Anki wasn't linked. Scan the QR code again when connected".to_string(),
            _ => rest.first().copied().unwrap_or("Anki wasn't linked: scan the QR code again").to_string(),
        };
        if what != "ok" {
            w.resource_mut::<Cloud>().anki.error = said.clone();
        }
        return toast(w, said);
    }
    let mut c = w.resource_mut::<Cloud>();
    match (kind, what) {
        ("ankicode", "ok") => {
            c.anki_code = rest.first().unwrap_or(&"").to_string();
            // Check for the pairing every few seconds while the code shows.
            c.anki_quiet = 0;
            c.anki_next = now + PAIR_POLL_MS;
        }
        ("anki", "ok") => {
            let n = |i: usize| rest.get(i).and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
            let old = std::mem::take(&mut c.anki);
            c.anki = Anki {
                fetched: true,
                linked: n(0) == 1,
                credited: n(1),
                raw: n(2),
                cap: n(3),
                cleared: n(4) == 1,
                due: n(5),
                remaining: n(6),
                streak: n(7),
                gap: rest.get(8).unwrap_or(&"").to_string(),
                cards: n(9),
                card_tiers: n(10),
                card_chests: n(11),
                error: String::new(),
            };
            // Something new counted since the last read (or this is the first read).
            let news = !old.fetched
                || old.linked != c.anki.linked
                || (old.credited, old.raw, old.cards, old.card_chests, old.streak)
                    != (c.anki.credited, c.anki.raw, c.anki.cards, c.anki.card_chests, c.anki.streak);
            if !c.anki.linked && !c.anki_code.is_empty() {
                // A code is showing: the add-on may pair any second (sooner at first, then backing off).
                c.anki_next = now + pair_gap(c.anki_quiet);
                c.anki_quiet = c.anki_quiet.saturating_add(1);
            } else {
                c.anki_quiet = 0;
            }
            if c.anki.linked {
                c.anki_code.clear();
                // Same cycle: the rewards behind new minutes are server events,
                // so read them now rather than on the next 60 s poll (Conner's
                // first review showed Knowledge ~2 min after the post). Only when
                // something counted: the state read never wakes this one up again
                // for events it already paid (M-02).
                if news {
                    c.next_poll = 0;
                }
            }
        }
        (_, "auth") => {
            c.token.clear();
            c.step = Step::SignIn;
            if kind == "ankicode" {
                c.want_anki_code = true;
            }
        }
        (_, "offline") => {
            c.anki.error = "Offline: try again when connected".into();
            c.anki_next = now + retry_gap(c.anki_quiet);
            c.anki_quiet = c.anki_quiet.saturating_add(1);
        }
        _ => {
            c.anki.error = rest.first().copied().unwrap_or("try again").to_string();
            c.anki_next = now + retry_gap(c.anki_quiet);
            c.anki_quiet = c.anki_quiet.saturating_add(1);
        }
    }
}

/// The wall time a kept save was made (`…@<wall ms>`), 0 if none.
fn wall_of(text: &str) -> f64 {
    text.rsplit_once('@').and_then(|(_, w)| w.parse().ok()).unwrap_or(0.0)
}

/// Loads a (readable: see `fetched`) save from the cloud in place of this device's.
fn adopt(w: &mut World, text: &str) {
    let wall = wall_ms(w);
    load(w, &format!("{wall} {text}"));
    w.resource_mut::<Cloud>().dirty = text.to_string();
    w.resource_mut::<Cloud>().sent = text.to_string();
    w.emit(format!("kept {text}"));
}
