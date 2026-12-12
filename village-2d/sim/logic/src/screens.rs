//! Step 5.3 (Clash screens): what the building card, the upgrade window, the
//! Build list, the construction labels and the collect flight show. Pure
//! reads of the village; nothing here changes it.

use crate::battle::{building_hp, defense, reach, trap, TPS};
use crate::economy::{Kind, Res, Spell, Town, Troop, KINDS, MAX_LEVEL, SPELLS, TROOPS};
use crate::host::*;

/// One stat in the upgrade window: its value now and after the upgrade
/// (`next` is empty in the Info window and for a stat that stays).
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct StatRow {
    pub label: String,
    pub now: String,
    pub next: String,
    /// Bar fills (0 to 100) for now and after, against the stat's top value.
    pub now_pct: u32,
    pub next_pct: u32,
}

/// A mason's job: the building, the level it is going to, time left.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Job {
    pub id: u32,
    pub key: String,
    /// Its picture (assets/icons/b-<pic>.png).
    pub pic: String,
    pub name: String,
    pub level: u32,
    pub left: u32,
    pub left_time: String,
    /// How far along, 0 to 100 (the green timer bar).
    pub pct: u32,
    pub skip_gems: u32,
    /// The same finish in Knowledge (1 Knowledge = 1 Crown, step 5.6).
    pub skip_knowledge: u32,
}

/// The "Get N gold" popup (step 5.6, buy what you're missing): what is
/// short, its price in Crowns and in Knowledge (the same number), and why
/// it can't be bought (empty when it can). `n` is 0 when it is closed.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Offer {
    /// What it is for: "upgrade", "row" or a kind's key (the Build list).
    pub what: String,
    /// "gold" or "grain".
    pub res: String,
    pub n: u32,
    pub gems: u32,
    pub knowledge: u32,
    pub reason: String,
}

/// One of the Store's Resources offers (step 5.6): fill gold or grain by
/// 10%, half, or to the top, for Crowns or Knowledge (the same price).
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct FillRow {
    /// "gold-10", "grain-50", "gold-100"...: its test id and command.
    pub id: String,
    /// "gold" or "grain"; and 10, 50 or 100.
    pub res: String,
    pub pct: u32,
    pub title: String,
    pub n: u32,
    pub price: u32,
    /// Why not (storage full, not that much room); empty when it can.
    pub reason: String,
}

/// Coins or grain flying from a collected building to the HUD bar.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Fly {
    /// Counts collects, so each one is a new flight.
    pub seq: u32,
    /// "gold" or "elixir".
    pub res: String,
    /// Where it starts: the building on screen (CSS pixels).
    pub x: u32,
    pub y: u32,
    pub n: u32,
    /// Showing now, and set off toward the bar (a beat after it shows, so the
    /// page draws the start before the move).
    pub show: bool,
    pub go: bool,
}

/// Whole numbers with a space between thousands ("12 500").
pub fn num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// The painted picture for a kind (assets/icons/b-*.png).
pub fn pic(kind: Kind) -> &'static str {
    match kind {
        Kind::TownHall => "keep",
        Kind::GoldMine => "mint",
        Kind::ElixirCollector => "farm",
        Kind::GoldStorage => "treasury",
        Kind::ElixirStorage => "granary",
        Kind::BuilderHut => "lodge",
        Kind::Barracks => "barracks",
        Kind::ArmyCamp => "muster",
        Kind::Cannon => "ballista",
        Kind::ArcherTower => "watchtower",
        Kind::Wall => "wall",
        Kind::Mortar => "trebuchet",
        Kind::Bomb => "powderkeg",
        Kind::SpringTrap => "snare",
        Kind::GiantBomb => "greatkeg",
        Kind::Lab => "scholarshall",
        Kind::AirDefense => "skyguard",
        Kind::MageTower => "magetower",
        Kind::Chapel => "chapel",
        Kind::AirBomb => "skykeg",
        Kind::Roost => "dragonroost",
    }
}

/// The building's own button on its card: "collect", "train", "army",
/// "brew" (the Chapel: the army window's spells), "hero" (the Dragon Roost:
/// the Heroes panel) or "".
pub fn action(kind: Kind) -> &'static str {
    match kind {
        Kind::GoldMine | Kind::ElixirCollector => "collect",
        Kind::Barracks => "train",
        Kind::ArmyCamp => "army",
        Kind::Wall => "wall",
        Kind::Bomb | Kind::SpringTrap | Kind::GiantBomb | Kind::AirBomb => "trap",
        Kind::Chapel => "brew",
        Kind::Lab => "research",
        Kind::Roost => "hero",
        _ => "",
    }
}

/// One line on what it does, for the Info window.
pub fn blurb(kind: Kind) -> &'static str {
    match kind {
        Kind::TownHall => "The heart of your village. Raise it to unlock new buildings and higher levels.",
        Kind::GoldMine => "Strikes gold coins over time. Tap it to collect them.",
        Kind::ElixirCollector => "Grows grain over time. Tap it to collect the harvest.",
        Kind::GoldStorage => "Keeps your gold safe. More Treasuries hold more.",
        Kind::ElixirStorage => "Keeps your grain dry. More Granaries hold more.",
        Kind::BuilderHut => "Home of one mason. Each Lodge lets one more job run at once; an idle mason sleeps inside (Z).",
        Kind::Barracks => "Trains your troops. Higher levels train new kinds.",
        Kind::ArmyCamp => "Where trained troops wait for a raid. Bigger grounds fit more.",
        Kind::Cannon => "A heavy bolt-thrower that guards the ground around it.",
        Kind::ArcherTower => "A tall tower whose archers shoot far.",
        Kind::Wall => "Stone walls keep raiders out: they must go round or break through. Placing is free; upgrades are instant.",
        Kind::Mortar => "Lobs heavy stones far over walls; each one hurts every raider near where it lands. It can't hit anyone right beside it.",
        Kind::Bomb => "A hidden keg of black powder. It blasts raiders who walk near, then must be re-armed (free).",
        Kind::SpringTrap => "A hidden snare that flings raiders clean off the map, the biggest first. Re-arm it after a raid (free).",
        Kind::GiantBomb => "A huge hidden keg that blasts a wide circle of raiders. Re-arm it after a raid (free).",
        Kind::Lab => "Scholars study your troops to make them stronger: one research at a time, paid in grain. Higher levels open higher troop levels.",
        Kind::AirDefense => "A great crossbow aimed at the sky: it hits flying raiders hard, but can't shoot anyone on the ground.",
        Kind::MageTower => "A mage's tower: its bolts burst on every raider near the one it aims at, on the ground or in the air.",
        Kind::Chapel => "Priests brew spells for your raids: Thunderbolts strike buildings from the sky. Higher levels hold more spells.",
        Kind::AirBomb => "A hidden keg on a kite string: it bursts among flying raiders who come near. Troops on the ground never set it off. Re-arm it after a raid (free).",
        Kind::Roost => "Home of the Dragon Knight and his dragon. Build it to recruit him; he wanders round it between raids. Tap it, then Heroes, to level him with Lore.",
    }
}

fn res_word(r: Res) -> &'static str {
    match r {
        Res::Gold => "gold",
        Res::Elixir => "grain",
        Res::Gems => "Crowns",
    }
}

/// A kind's stats at `level`: (label, value, value at the kind's top level).
pub fn stats(kind: Kind, level: u8) -> Vec<(&'static str, u64, u64)> {
    let top = kind.max_level().max(1);
    let level = level.max(1);
    let mut out: Vec<(&'static str, u64, u64)> = Vec::new();
    if let (Some((_, rate, holds)), Some((_, trate, tholds))) = (kind.production(level), kind.production(top)) {
        out.push(("Makes per hour", rate, trate));
        out.push(("Holds", holds, tholds));
    }
    let (g, e) = kind.holds(level);
    let (tg, te) = kind.holds(top);
    if g > 0 && e > 0 {
        // V-20: plain words (it was "Storage (each)").
        out.push(("Gold and grain storage", u64::from(g), u64::from(tg)));
    } else if g > 0 {
        out.push(("Gold storage", u64::from(g), u64::from(tg)));
    } else if e > 0 {
        out.push(("Grain storage", u64::from(e), u64::from(te)));
    }
    if kind == Kind::ArmyCamp {
        out.push(("Troop space", u64::from(kind.housing(level)), u64::from(kind.housing(top))));
    }
    if kind == Kind::Chapel {
        out.push(("Spell space", u64::from(kind.spell_space(level)), u64::from(kind.spell_space(top))));
    }
    if kind == Kind::Barracks {
        let n = |l: u8| TROOPS.iter().filter(|t| t.barracks_level() <= l).count() as u64;
        out.push(("Troop kinds", n(level), n(top)));
    }
    if kind == Kind::Lab {
        let best = |l: u8| TROOPS.iter().map(|t| t.top_with_hall(l)).max().unwrap_or(1) as u64;
        out.push(("Highest troop level", best(level), best(top)));
    }
    if let (Some((range, shot, every)), Some((_, tshot, tevery))) = (defense(kind, level), defense(kind, top)) {
        let dps = |shot: i32, every: u32| (shot.max(0) as u64 * u64::from(TPS)).div_ceil(10 * u64::from(every.max(1)));
        out.push(("Damage per second", dps(shot, every), dps(tshot, tevery)));
        out.push(("Range (tiles)", (range / 1000) as u64, (range / 1000) as u64));
        let (min, splash) = reach(kind);
        if min > 0 {
            out.push(("Blind inside (tiles)", (min / 1000) as u64, (min / 1000) as u64));
        }
        if splash > 0 {
            out.push(("Splash radius", (splash / 100) as u64, (splash / 100) as u64));
        }
    }
    if let (Some((trigger, radius, damage, cap)), Some((_, tradius, tdamage, tcap))) = (trap(kind, level), trap(kind, top)) {
        if cap > 0 {
            out.push(("Flings troop space", u64::from(cap), u64::from(tcap)));
        }
        if damage > 0 || tdamage > 0 {
            out.push(("Damage", (damage / 10) as u64, (tdamage / 10) as u64));
        }
        if radius > 0 {
            out.push(("Blast radius", (radius / 100) as u64, (tradius / 100) as u64));
        }
        out.push(("Trigger radius", (trigger / 100) as u64, (trigger / 100) as u64));
        return out;
    }
    let hp = |l: u8| (building_hp(kind, l).max(0) / 10) as u64;
    out.push(("Hit points", hp(level), hp(top)));
    out
}

/// Radii are kept in tenths of a tile and read "1.5 tiles".
const TENTHS: [&str; 3] = ["Splash radius", "Blast radius", "Trigger radius"];

/// A stat's value for people.
fn shown(label: &str, v: u64) -> String {
    if TENTHS.contains(&label) {
        if v % 10 == 0 { format!("{} tiles", v / 10) } else { format!("{}.{} tiles", v / 10, v % 10) }
    } else {
        num(v)
    }
}

/// How full a stat's bar is, against the kind's top level. V-20: anything
/// above nothing shows at least a sliver (a Keep 1's 1 000 of millions read
/// as an empty bar).
fn pct(v: u64, top: u64) -> u32 {
    if top == 0 || v == 0 { 0 } else { ((v * 100 / top).min(100) as u32).max(4) }
}

/// The Info window's rows: today's values only.
pub fn info_rows(kind: Kind, level: u8) -> Vec<StatRow> {
    stats(kind, level)
        .into_iter()
        .map(|(label, v, top)| StatRow { label: label.into(), now: shown(label, v), next: String::new(), now_pct: pct(v, top), next_pct: 0 })
        .collect()
}

/// The upgrade window's rows: now → after reaching `level + 1`.
pub fn upgrade_rows(kind: Kind, level: u8) -> Vec<StatRow> {
    let after = stats(kind, level + 1);
    stats(kind, level)
        .into_iter()
        .zip(after)
        .map(|((label, v, top), (_, n, _))| StatRow {
            label: label.into(),
            now: shown(label, v),
            next: if n == v { String::new() } else { shown(label, n) },
            now_pct: pct(v, top),
            next_pct: pct(n, top),
        })
        .collect()
}

/// What reaching `level + 1` opens up, for the upgrade window's strip.
pub fn unlocks(kind: Kind, level: u8) -> Vec<String> {
    let next = level + 1;
    match kind {
        Kind::TownHall if next <= MAX_LEVEL => KINDS
            .iter()
            .filter(|k| **k != Kind::TownHall)
            .filter_map(|&k| {
                let (a, b) = (k.max_count(level), k.max_count(next));
                if b > a && a == 0 {
                    Some(format!("New: {}", k.name()))
                } else if b > a {
                    Some(format!("{} +{}", k.name(), b - a))
                } else if k.max_level_at(next) > k.max_level_at(level) && k.max_level() > 1 {
                    Some(format!("{} to level {}", k.name(), k.max_level_at(next)))
                } else {
                    None
                }
            })
            .collect(),
        Kind::Barracks => TROOPS
            .iter()
            .filter(|t| t.barracks_level() == next)
            .map(|t: &Troop| format!("New troop: {}", t.name()))
            .collect(),
        Kind::Lab => TROOPS
            .iter()
            .filter(|t| t.top_with_hall(next) > t.top_with_hall(level))
            .map(|t: &Troop| format!("{} level {}", t.name(), t.top_with_hall(next)))
            .chain(SPELLS.iter().filter(|s| s.top_with_hall(next) > s.top_with_hall(level)).map(|s| format!("{} level {}", s.name(), s.top_with_hall(next))))
            .collect(),
        _ => Vec::new(),
    }
}

/// How much more of the price's resource is needed (0 when it is enough).
pub fn short(town: &Town, r: Res, n: u32) -> u32 {
    n.saturating_sub(town.amount(r))
}

/// The Build list's line under a kind: "1/2 built", "At limit", "Needs Keep N".
pub fn built_status(town: &Town, kind: Kind) -> (bool, String) {
    let th = town.town_hall_level();
    let have = town.count(kind);
    if have < kind.max_count(th) {
        return (true, format!("{}/{} built", have, kind.max_count(th)));
    }
    match (th + 1..=MAX_LEVEL).find(|&t| kind.max_count(t) > have) {
        Some(t) => (false, format!("Needs Keep {t}")),
        None => (false, "At limit".into()),
    }
}

/// Every job the masons are on, the soonest done first.
pub fn jobs(town: &Town, now: u64) -> Vec<Job> {
    let mut out: Vec<Job> = town
        .buildings
        .iter()
        .filter(|b| b.busy())
        .map(|b| {
            let left = b.done_at.saturating_sub(now).div_ceil(1000);
            let span = b.done_at.saturating_sub(b.started_at).max(1);
            let done = now.saturating_sub(b.started_at).min(span);
            Job {
                id: b.id,
                key: b.kind.key().into(),
                pic: pic(b.kind).into(),
                name: b.kind.name().into(),
                level: u32::from(b.level) + 1,
                left: left.min(u64::from(u32::MAX)) as u32,
                left_time: crate::duration(left),
                pct: (done * 100 / span) as u32,
                skip_gems: town.skip_cost(b.id, now, crate::economy::Pay::Gems).unwrap_or(0),
                skip_knowledge: town.skip_cost(b.id, now, crate::economy::Pay::Knowledge).unwrap_or(0),
            }
        })
        .collect();
    out.sort_by_key(|j| (j.left, j.id));
    out
}

/// Which Lodge each job's mason lives in (step 5.6, drawing only): jobs in
/// the order they started, Lodges in id order, paired off. (job, lodge).
pub fn mason_homes(town: &Town) -> Vec<(u32, u32)> {
    let mut jobs: Vec<&crate::economy::Building> = town.buildings.iter().filter(|b| b.busy()).collect();
    jobs.sort_by_key(|b| (b.started_at, b.id));
    lodges(town).into_iter().zip(jobs).map(|(home, job)| (job.id, home)).collect()
}

/// The Mason's Lodges, in id order (each houses one mason).
pub fn lodges(town: &Town) -> Vec<u32> {
    town.buildings.iter().filter(|b| b.kind == Kind::BuilderHut && b.level >= 1).map(|b| b.id).collect()
}

/// The Lodges whose mason is home asleep ("Z" over the hut, step 5.6):
/// busy masons are counted off the front.
pub fn idle_masons(town: &Town) -> Vec<u32> {
    lodges(town).into_iter().skip(town.builders_busy()).collect()
}

/// A word for a price ("250 gold").
pub fn price_words(r: Res, n: u32) -> String {
    format!("{} {}", num(u64::from(n)), res_word(r))
}

/// What the village's producers make an hour: (gold, grain).
pub fn per_hour(town: &Town) -> (u64, u64) {
    town.buildings.iter().fold((0, 0), |(g, e), b| match b.kind.production(b.level) {
        Some((Res::Gold, rate, _)) if !b.busy() => (g + rate, e),
        Some((Res::Elixir, rate, _)) if !b.busy() => (g, e + rate),
        _ => (g, e),
    })
}

/// One troop in the Scholar's Hall's Research window: its level now, the
/// next level's stats before → after, cost, time, the Hall level it needs,
/// and why it can't start (empty when it can).
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct ResearchRow {
    pub key: String,
    pub name: String,
    pub level: u32,
    /// The level research reaches next (0 at the top).
    pub next: u32,
    pub cost: u32,
    pub secs: u32,
    pub time: String,
    pub need_hall: u32,
    pub reason: String,
    /// How much more Grain it needs (0 when enough).
    pub short: u32,
    /// What buys that shortfall in Crowns or Knowledge (0: none to buy).
    pub short_gems: u32,
    /// This troop is the one researching now.
    pub running: bool,
    pub rows: Vec<StatRow>,
}

/// A troop's stats at `level` for the Research window: hit points, damage
/// per hit and per second (whole units).
fn troop_numbers(t: Troop, level: u8) -> [(&'static str, u64); 3] {
    let (hp, hit, every, ..) = crate::battle::troop_stats(t, level);
    let tenths = |v: i32| (v.max(0) / 10) as u64;
    let dps = (hit.max(0) as u64 * u64::from(TPS)).div_ceil(10 * u64::from(every.max(1)));
    [("Hit points", tenths(hp)), ("Damage per hit", tenths(hit)), ("Damage per second", dps)]
}

/// A spell's numbers for the Research window: its damage per cast (whole
/// units) and per bolt.
fn spell_numbers(s: Spell, level: u8) -> [(&'static str, u64); 2] {
    let bolt = crate::battle::bolt_hit(level).max(0) as u64;
    let _ = s;
    [("Damage per spell", bolt * u64::from(crate::battle::BOLTS) / 10), ("Damage per bolt", bolt / 10)]
}

/// The Research window's spell rows (after the troops'): only once a Chapel
/// stands (Clash shows a spell in the Laboratory once it is unlocked).
pub fn spell_research_rows(town: &Town) -> Vec<ResearchRow> {
    if town.count(Kind::Chapel) == 0 {
        return Vec::new();
    }
    SPELLS
        .iter()
        .map(|&sp| {
            let level = town.spell_level(sp);
            let up = sp.research(level + 1);
            let next = if up.is_some() { level + 1 } else { level };
            let top = spell_numbers(sp, crate::economy::SPELL_TOP);
            let rows = spell_numbers(sp, level)
                .into_iter()
                .zip(spell_numbers(sp, next))
                .zip(top)
                .map(|(((label, v), (_, n)), (_, tv))| StatRow {
                    label: label.into(),
                    now: num(v),
                    next: if n == v { String::new() } else { num(n) },
                    now_pct: pct(v, tv),
                    next_pct: pct(n, tv),
                })
                .collect();
            let (cost, secs, need) = up.unwrap_or_default();
            ResearchRow {
                key: sp.key().into(),
                name: sp.name().into(),
                level: u32::from(level),
                next: if up.is_some() { u32::from(next) } else { 0 },
                cost,
                secs: secs as u32,
                time: crate::duration(secs),
                need_hall: u32::from(need),
                reason: if town.research_spell == Some(sp) { "Researching".into() } else { town.can_research_spell(sp).err().unwrap_or_default() },
                short: short(town, Res::Elixir, cost),
                short_gems: short_gems(town, short(town, Res::Elixir, cost)),
                running: town.research_spell == Some(sp),
                rows,
            }
        })
        .collect()
}

/// The Research window's rows, one per troop, then the spells'.
pub fn research_rows(town: &Town) -> Vec<ResearchRow> {
    let mut rows = troop_research_rows(town);
    rows.extend(spell_research_rows(town));
    rows
}

/// The Research window's troop rows.
fn troop_research_rows(town: &Town) -> Vec<ResearchRow> {
    TROOPS
        .iter()
        .map(|&t| {
            let level = town.troop_level(t);
            let up = t.research(level + 1);
            let next = if up.is_some() { level + 1 } else { level };
            let top = troop_numbers(t, crate::economy::TROOP_TOP);
            let rows = troop_numbers(t, level)
                .into_iter()
                .zip(troop_numbers(t, next))
                .zip(top)
                .map(|(((label, v), (_, n)), (_, tv))| StatRow {
                    label: label.into(),
                    now: num(v),
                    next: if n == v { String::new() } else { num(n) },
                    now_pct: pct(v, tv),
                    next_pct: pct(n, tv),
                })
                .collect();
            let (cost, secs, need) = up.unwrap_or_default();
            ResearchRow {
                key: t.key().into(),
                name: t.name().into(),
                level: u32::from(level),
                next: if up.is_some() { u32::from(next) } else { 0 },
                cost,
                secs: secs as u32,
                time: crate::duration(secs),
                need_hall: u32::from(need),
                reason: if town.research == Some(t) { "Researching".into() } else { town.can_research(t).err().unwrap_or_default() },
                short: short(town, Res::Elixir, cost),
                short_gems: short_gems(town, short(town, Res::Elixir, cost)),
                running: town.research == Some(t),
                rows,
            }
        })
        .collect()
}

/// The Crowns (or Knowledge, the same) that buy `short` more Grain, as the
/// "Get N grain" popup prices it; 0 when nothing is short or it can't be
/// bought (more than storage holds: the popup says why).
pub fn short_gems(town: &Town, short: u32) -> u32 {
    if short == 0 {
        return 0;
    }
    town.resource_offer(Res::Elixir, short).unwrap_or(0)
}

/// One run of the same troop (or spell) in a training queue, for the army
/// window's queue row (Clash groups them: "Bowman ×4"). `last` is the queue
/// index a cancel takes off (the run's last one), `left` the time until the
/// run is done, and `pct` how far the one training now is (first run only).
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct QueueRow {
    pub key: String,
    pub name: String,
    pub count: u32,
    pub last: u32,
    pub left: String,
    pub pct: u32,
}

/// Groups a queue into runs. `ends[i]` is when item `i` is done (ms) and
/// `start` when the first one started.
fn runs(keys: &[(&'static str, &'static str)], ends: &[u64], start: u64, now: u64) -> Vec<QueueRow> {
    let mut rows: Vec<QueueRow> = Vec::new();
    for (i, &(key, name)) in keys.iter().enumerate() {
        match rows.last_mut() {
            Some(r) if r.key == key => {
                r.count += 1;
                r.last = i as u32;
            }
            _ => rows.push(QueueRow { key: key.into(), name: name.into(), count: 1, last: i as u32, ..Default::default() }),
        }
    }
    for (n, r) in rows.iter_mut().enumerate() {
        let end = ends[r.last as usize];
        r.left = crate::duration(end.saturating_sub(now).div_ceil(1000));
        if n == 0 {
            let span = ends[0].saturating_sub(start).max(1);
            r.pct = (now.saturating_sub(start).min(span) * 100 / span) as u32;
        }
    }
    rows
}

/// The Barracks queue as runs (see `QueueRow`).
pub fn queue_rows(town: &Town, now: u64) -> Vec<QueueRow> {
    let mut at = town.queue_start;
    let ends: Vec<u64> = town
        .queue
        .iter()
        .map(|&t| {
            at += town.train_ms(t, at);
            at
        })
        .collect();
    let keys: Vec<_> = town.queue.iter().map(|t| (t.key(), t.name())).collect();
    runs(&keys, &ends, town.queue_start, now)
}

/// The Chapel's brewing queue as runs (see `QueueRow`).
pub fn brew_rows(town: &Town, now: u64) -> Vec<QueueRow> {
    let mut at = town.spell_start;
    let ends: Vec<u64> = town
        .spell_queue
        .iter()
        .map(|&s| {
            at += town.brew_ms(s, at);
            at
        })
        .collect();
    let keys: Vec<_> = town.spell_queue.iter().map(|s| (s.key(), s.name())).collect();
    runs(&keys, &ends, town.spell_start, now)
}
