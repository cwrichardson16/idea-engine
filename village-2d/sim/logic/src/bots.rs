//! Bot villages (ROADMAP, owner 2026-12-02: "a pool of bot villages across
//! Keep 1-8 so raiding always has targets"; MULTIPLAYER-SPEC D2). 120
//! villages, about 15 per Keep with extra at Keep 2-5, each built like a
//! real player's: one of five player types (maxed, rushed, half-done,
//! wall-lazy, farmer) and one of six layout styles, turned, mirrored and
//! shuffled so no two layouts are alike. They obey the same building
//! counts and levels as a player at their Keep (`Kind::max_count`,
//! `Kind::max_level_at`), carry no tag, and never attack.
//!
//! Everything here is deterministic (integers, a fixed seed): the server's
//! copy (supabase/migrations/013_bots.sql) is generated from `bots()` by
//! logic/tests/bots.rs, which fails if the two drift.
//!
//! Loot: what a bot holds is its own storages' worth at most; once raided,
//! it refills only at its own Mints' and Farms' output per hour
//! (`refill_gold`, `refill_grain`), the rate a real village earns, and
//! never past what it was seeded with (the server's `bot_state` keeps the
//! debt). Slow upgrades: `upgrades` lists one small upgrade at a time
//! (building index, new level), all within the Keep's caps; the server
//! applies one every `UPGRADE_DAYS` days.

use crate::basegen::{self, Template, TEMPLATES};
use crate::battle::{ring, sin_milli, Plan, Style};
use crate::economy::{Kind, GRID, WALL_COUNT};

/// How many bot villages there are.
pub const BOT_COUNT: usize = 120;
/// Bots per Keep 1-8: about 15 each, extra at Keep 2-5 (owner 2026-12-02).
pub const PER_KEEP: [usize; 8] = [12, 17, 17, 17, 17, 14, 13, 13];
/// One small upgrade lands every this many days (the server's clock).
pub const UPGRADE_DAYS: u32 = 3;
/// The most upgrades a bot has queued (about a month of play).
pub const MAX_UPGRADES: usize = 10;
/// Tiles kept clear at the map's edge (troops drop there), as for camps.
pub const EDGE: i32 = 3;
const MID: i32 = GRID / 2;

/// The kind of player a bot village looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Persona {
    /// Everything built and upgraded to the Keep's top.
    Maxed,
    /// Upgraded the Keep early: defences, walls and traps of the Keep below.
    Rushed,
    /// Part way through the Keep: each piece between the last Keep's top and this one's.
    HalfDone,
    /// Buildings near the top, few walls and low ones.
    WallLazy,
    /// Mints, Farms and stores at the top and full; weak defences, low trophies.
    Farmer,
}

pub const PERSONAS: [Persona; 5] = [Persona::Maxed, Persona::Rushed, Persona::HalfDone, Persona::WallLazy, Persona::Farmer];

impl Persona {
    pub fn key(self) -> &'static str {
        match self {
            Persona::Maxed => "maxed",
            Persona::Rushed => "rushed",
            Persona::HalfDone => "half-done",
            Persona::WallLazy => "wall-lazy",
            Persona::Farmer => "farmer",
        }
    }
}

/// The six layout styles (the single-player camps' styles).
pub const STYLES: [Style; 6] = [Style::Core, Style::Ring, Style::Spread, Style::Compartments, Style::Funnel, Style::AirCore];

/// A style's key on the server.
pub fn style_key(s: Style) -> &'static str {
    match s {
        Style::Core => "core",
        Style::Ring => "ring",
        Style::Spread => "spread",
        Style::Compartments => "compartments",
        Style::Funnel => "funnel",
        Style::AirCore => "aircore",
    }
}

/// One bot village.
#[derive(Clone, Debug)]
pub struct Bot {
    /// 1 to `BOT_COUNT`.
    pub id: u32,
    pub name: String,
    pub keep: u8,
    pub persona: Persona,
    pub style: Style,
    /// Quarter turns (0-3) and a mirror, applied to the whole layout.
    pub turn: u8,
    pub mirror: bool,
    pub trophies: u32,
    /// Loot in its stores and Keep (as a player's `bases.gold` / `grain`).
    pub gold: u32,
    pub grain: u32,
    /// What its Mints and Farms make per hour: its refill rate once raided.
    pub refill_gold: u32,
    pub refill_grain: u32,
    /// Scoring buildings: the Keep first, then the stores, then the rest.
    /// Mints and Farms carry what they hold (`gold` / `elixir`).
    pub buildings: Vec<Plan>,
    /// (level, x, z).
    pub walls: Vec<(u8, i32, i32)>,
    /// (kind, level, x, z, building id).
    pub traps: Vec<(Kind, u8, i32, i32, u32)>,
    /// Slow upgrades in order: (index into `buildings`, its new level).
    pub upgrades: Vec<(usize, u8)>,
    /// Pieces the layout had no room for (0 on every bot; a test checks).
    pub missing: u32,
    /// The layout style (`basegen`) since 025; None on the 013 seed.
    pub template: Option<Template>,
}

impl Bot {
    /// The whole layout as the battle takes it: buildings, walls, traps.
    pub fn plan(&self) -> Vec<Plan> {
        let mut out = self.buildings.clone();
        out.extend(self.walls.iter().map(|&(level, x, z)| Plan { kind: Kind::Wall, level, x, z, gold: 0, elixir: 0 }));
        out.extend(self.traps.iter().map(|&(kind, level, x, z, _)| Plan { kind, level, x, z, gold: 0, elixir: 0 }));
        out
    }

    /// The buildings after the first `n` upgrades.
    pub fn upgraded(&self, n: usize) -> Vec<Plan> {
        let mut b = self.buildings.clone();
        for &(i, level) in self.upgrades.iter().take(n) {
            b[i].level = level;
        }
        b
    }

    /// Most Gold and Grain its stores and Keep hold at its current levels.
    pub fn capacity(&self) -> (u32, u32) {
        self.buildings.iter().fold((0, 0), |(g, e), p| {
            let (hg, he) = p.kind.holds(p.level);
            (g + hg, e + he)
        })
    }

    /// The snapshot JSON a player's client would send (MULTIPLAYER-SPEC 2.2),
    /// so the server can check a bot by the same rules as a player.
    pub fn snapshot(&self) -> String {
        let plan: Vec<String> = self
            .buildings
            .iter()
            .map(|p| format!("[\"{}\",{},{},{},{},{}]", p.kind.key(), p.level, p.x, p.z, p.gold, p.elixir))
            .collect();
        let walls: Vec<String> = self.walls.iter().map(|w| format!("[{},{},{}]", w.0, w.1, w.2)).collect();
        let traps: Vec<String> = self.traps.iter().map(|t| format!("[\"{}\",{},{},{},{}]", t.0.key(), t.1, t.2, t.3, t.4)).collect();
        format!(
            "{{\"v\":1,\"keep\":{},\"gold\":{},\"grain\":{},\"plan\":[{}],\"walls\":[{}],\"traps\":[{}]}}",
            self.keep,
            self.gold,
            self.grain,
            plan.join(","),
            walls.join(","),
            traps.join(",")
        )
    }
}

/// A small fixed-seed generator (splitmix64): the same bots on every machine.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// lo..=hi.
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        if hi <= lo {
            return lo;
        }
        lo + (self.next() % (hi - lo + 1) as u64) as i64
    }
    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.range(0, i as i64) as usize;
            v.swap(i, j);
        }
    }
}

/// The highest level `kind` reaches at Keep `th` (0 below Keep 1).
fn top(kind: Kind, th: u8) -> u8 {
    if th == 0 {
        0
    } else {
        kind.max_level_at(th)
    }
}

fn count(kind: Kind, th: u8) -> usize {
    if th == 0 {
        0
    } else {
        kind.max_count(th)
    }
}

fn is_res(k: Kind) -> bool {
    matches!(k, Kind::GoldMine | Kind::ElixirCollector | Kind::GoldStorage | Kind::ElixirStorage)
}

const BUILDINGS: [Kind; 14] = [
    Kind::GoldStorage,
    Kind::ElixirStorage,
    Kind::MageTower,
    Kind::Mortar,
    Kind::AirDefense,
    Kind::Cannon,
    Kind::ArcherTower,
    Kind::Lab,
    Kind::Chapel,
    Kind::Barracks,
    Kind::ArmyCamp,
    Kind::GoldMine,
    Kind::ElixirCollector,
    Kind::BuilderHut,
];
const TRAPS: [Kind; 4] = [Kind::Bomb, Kind::SpringTrap, Kind::GiantBomb, Kind::AirBomb];

/// What a bot of `persona` at `keep` holds: (kind, level) buildings (no
/// Keep), wall levels and (kind, level) traps. Within the Keep's caps.
#[allow(clippy::type_complexity)]
fn pieces(keep: u8, persona: Persona, rng: &mut Rng) -> (Vec<(Kind, u8)>, Vec<u8>, Vec<(Kind, u8)>) {
    use Persona::*;
    let prev = keep - 1;
    // A piece's level between lo and hi, never past the Keep's top nor below 1.
    let pick = |rng: &mut Rng, lo: u8, hi: u8, t: u8| -> u8 { (rng.range(i64::from(lo), i64::from(hi.max(lo))) as u8).clamp(1, t) };
    let mut out = Vec::new();
    for kind in BUILDINGS {
        let t = top(kind, keep);
        let n_max = count(kind, keep);
        if t == 0 || n_max == 0 {
            continue;
        }
        let p = top(kind, prev).clamp(1, t);
        let n_prev = count(kind, prev).max(if prev == 0 { n_max } else { 0 });
        let n = if kind == Kind::BuilderHut {
            match persona {
                Maxed => 5,
                WallLazy => 4,
                HalfDone => 3,
                Rushed | Farmer => rng.range(2, 3) as usize,
            }
            .min(if keep == 1 { 3 } else { 5 })
        } else {
            match persona {
                Rushed if kind.is_defense() => n_prev.min(n_max).max(usize::from(rng.range(0, 1) == 1 && n_prev == 0)),
                HalfDone => n_prev + (n_max.saturating_sub(n_prev) + 1) / 2,
                _ => n_max,
            }
            .min(n_max)
        };
        for _ in 0..n {
            let level = if kind == Kind::BuilderHut {
                1
            } else {
                match persona {
                    Maxed => t,
                    Rushed if kind.is_defense() => pick(rng, p.saturating_sub(1), p, t),
                    Rushed if is_res(kind) => p,
                    Rushed => t,
                    HalfDone => pick(rng, p, t, t),
                    WallLazy => pick(rng, t - 1, t, t),
                    Farmer if is_res(kind) => t,
                    Farmer if kind.is_defense() => pick(rng, p.saturating_sub(1), p, t),
                    Farmer => pick(rng, p, t, t),
                }
            };
            out.push((kind, level));
        }
    }
    // Walls.
    let wc = WALL_COUNT[usize::from(keep) - 1];
    let (tw, pw) = (top(Kind::Wall, keep), top(Kind::Wall, prev).max(1));
    let mut walls = Vec::new();
    if wc > 0 {
        let n = match persona {
            Maxed | HalfDone => wc,
            Rushed => if prev == 0 { 0 } else { WALL_COUNT[usize::from(prev) - 1] },
            WallLazy => wc * rng.range(45, 65) as usize / 100,
            Farmer => wc * rng.range(75, 90) as usize / 100,
        };
        for _ in 0..n {
            walls.push(match persona {
                Maxed => tw,
                Rushed => pick(rng, pw.saturating_sub(1), pw, tw),
                HalfDone => pick(rng, tw - 1, tw, tw),
                WallLazy => pick(rng, 1, 2, tw),
                Farmer => pick(rng, pw, tw, tw),
            });
        }
        walls.sort_unstable_by(|a, b| b.cmp(a));
    }
    // Traps.
    let mut traps = Vec::new();
    for kind in TRAPS {
        let (t, n_max) = (top(kind, keep), count(kind, keep));
        if t == 0 || n_max == 0 {
            continue;
        }
        let p = top(kind, prev).clamp(1, t);
        let n = match persona {
            Rushed => count(kind, prev).min(n_max),
            WallLazy => rng.range((n_max / 2) as i64, n_max as i64) as usize,
            _ => n_max,
        };
        for _ in 0..n {
            traps.push((
                kind,
                match persona {
                    Maxed => t,
                    Rushed | Farmer => pick(rng, p.saturating_sub(1), p, t),
                    HalfDone => pick(rng, p, t, t),
                    WallLazy => pick(rng, t - 1, t, t),
                },
            ));
        }
    }
    (out, walls, traps)
}

/// A point `r` tiles from the map's middle at `deg`, doubled (as camps).
fn polar(r: i64, deg: i32) -> (i32, i32) {
    let (c, s) = (sin_milli(deg + 90), sin_milli(deg));
    ((i64::from(2 * MID) + 2 * r * c / 1000) as i32, (i64::from(2 * MID) + 2 * r * s / 1000) as i32)
}

/// Tiles taken so far.
struct Board {
    used: Vec<bool>,
}

impl Board {
    fn free(&self, s: i32, x: i32, z: i32) -> bool {
        (0..s).all(|dz| (0..s).all(|dx| !self.used[((z + dz) * GRID + x + dx) as usize]))
    }
    /// The free spot for an `s`-tile footprint nearest the doubled point
    /// (wx, wz), `EDGE` tiles in from the edge; ties by z, then x.
    fn nearest(&self, s: i32, wx: i32, wz: i32) -> Option<(i32, i32)> {
        (EDGE..=GRID - EDGE - s)
            .flat_map(|z| (EDGE..=GRID - EDGE - s).map(move |x| (x, z)))
            .filter(|&(x, z)| self.free(s, x, z))
            .min_by_key(|&(x, z)| {
                let (dx, dz) = (i64::from(2 * x + s - wx), i64::from(2 * z + s - wz));
                (dx * dx + dz * dz, z, x)
            })
    }
    fn take(&mut self, s: i32, x: i32, z: i32) {
        for dz in 0..s {
            for dx in 0..s {
                self.used[((z + dz) * GRID + x + dx) as usize] = true;
            }
        }
    }
    fn place(&mut self, s: i32, wx: i32, wz: i32) -> Option<(i32, i32)> {
        let at = self.nearest(s, wx, wz)?;
        self.take(s, at.0, at.1);
        Some(at)
    }
}

/// `want` wall tiles in `style`'s squares round the middle (as the camps'
/// `walls_of`), each square's half-size moved by `jitter`, starting on the
/// `front` side; a Funnel leaves a door on its front, Compartments run arms
/// from the inner square to the next.
fn wall_tiles(style: Style, want: usize, front: i32, jitter: &[i32; 5]) -> Vec<(i32, i32)> {
    let base: [i32; 5] = match style {
        Style::Core => [6, 11, 15, 18, 19],
        Style::Ring => [10, 15, 6, 18, 19],
        Style::Spread => [16, 11, 6, 19, 18],
        Style::Compartments => [7, 15, 11, 18, 19],
        Style::Funnel => [8, 13, 17, 5, 19],
        Style::AirCore => [6, 12, 17, 19, 18],
    };
    let mut squares: Vec<i32> = Vec::new();
    for (k, &h) in base.iter().enumerate() {
        let h = (h + jitter[k]).clamp(4, MID - EDGE);
        if !squares.contains(&h) {
            squares.push(h);
        }
    }
    let mut grid = vec![false; (GRID * GRID) as usize];
    let mut have = 0;
    let mut order = Vec::new();
    let mut lay = |line: Vec<(i32, i32)>, grid: &mut Vec<bool>, have: &mut usize| {
        for (x, z) in line {
            if *have >= want {
                return;
            }
            let i = (z * GRID + x) as usize;
            if (EDGE..GRID - EDGE).contains(&x) && (EDGE..GRID - EDGE).contains(&z) && !grid[i] {
                grid[i] = true;
                order.push((x, z));
                *have += 1;
            }
        }
    };
    for (k, &h) in squares.iter().enumerate() {
        let (lo, hi) = (MID - h, MID + h - 1);
        let mut line = ring(lo, lo, hi, hi);
        if style == Style::Funnel {
            line.retain(|&(x, z)| {
                let (mx, mz) = ((x - MID).abs().min((x - MID + 1).abs()), (z - MID).abs().min((z - MID + 1).abs()));
                !match front {
                    0 => x == hi && mz <= 1,
                    90 => z == hi && mx <= 1,
                    180 => x == lo && mz <= 1,
                    _ => z == lo && mx <= 1,
                }
            });
        }
        let mid = match front {
            0 => (hi, MID),
            90 => (MID, hi),
            180 => (lo, MID),
            _ => (MID, lo),
        };
        let start = line.iter().position(|&p| p == mid).unwrap_or(0);
        let len = line.len();
        let mut arc = Vec::with_capacity(len);
        for d in 0..len {
            let i = if d % 2 == 0 { (start + d / 2) % len } else { (start + len - (d + 1) / 2) % len };
            arc.push(line[i]);
        }
        lay(arc, &mut grid, &mut have);
        if style == Style::Compartments && k == 0 {
            if let Some(&out) = squares.get(1).filter(|&&o| o > h) {
                let mut arms = Vec::new();
                for d in h..out {
                    arms.extend([(MID, MID - 1 - d), (MID + d, MID), (MID - 1, MID + d), (MID - 1 - d, MID - 1)]);
                }
                lay(arms, &mut grid, &mut have);
            }
        }
    }
    order
}

/// Turns tile (x, z) of an `s`-tile footprint by `turn` quarter turns
/// round the map's middle, after a left-right mirror.
fn transform(x: i32, z: i32, s: i32, turn: u8, mirror: bool) -> (i32, i32) {
    let (mut x, mut z) = if mirror { (GRID - x - s, z) } else { (x, z) };
    for _ in 0..turn {
        (x, z) = (GRID - z - s, x);
    }
    (x, z)
}

const FIRST: [&str; 40] = [
    "Ash", "Bram", "Cedar", "Dun", "Elm", "Fern", "Gale", "Hollow", "Iron", "Juniper", "Kestrel", "Lark", "Moss", "Nettle",
    "Oak", "Pike", "Quill", "Raven", "Stone", "Thorn", "Umber", "Vale", "Wren", "Yew", "Briar", "Copper", "Dusk", "Ember",
    "Flint", "Gorse", "Heath", "Ivy", "Marsh", "North", "Pebble", "Rook", "Sable", "Tansy", "Wold", "Rowan",
];
const LAST: [&str; 32] = [
    "wick", "ford", "beard", "helm", "brook", "shield", "hart", "mantle", "wood", "fall", "cliff", "mere", "gate", "ward",
    "crest", "barrow", "field", "hollow", "stead", "wyn", "worth", "more", "ridge", "vale", "fang", "song", "keep", "thorne",
    "by", "dale", "holt", "march",
];
const TITLES: [&str; 8] = ["Sir ", "Lady ", "Old ", "Captain ", "Lord ", "Dame ", "Young ", "Brother "];

/// Bots may pick fantasy handles only once players can rename themselves:
/// until then every real player is "Resident NNNN" (001_init.sql), so a
/// handle would give a bot away (owner: "no tag, look like real players").
pub const HANDLES: bool = false;

/// A name like a player's: the starting "Resident NNNN" (1000-9999, as the
/// server gives players), or with `HANDLES` a fantasy handle for most.
fn name(rng: &mut Rng, taken: &mut Vec<String>) -> String {
    loop {
        let roll = rng.range(0, 99);
        let n = if !HANDLES || roll < 22 {
            format!("Resident {}", rng.range(1000, 9999))
        } else {
            let a = FIRST[rng.range(0, FIRST.len() as i64 - 1) as usize];
            let b = LAST[rng.range(0, LAST.len() as i64 - 1) as usize];
            match roll {
                22..=39 => format!("{}{a}{b}", TITLES[rng.range(0, TITLES.len() as i64 - 1) as usize]),
                40..=59 => format!("{a}{b}{}", rng.range(1, 99)),
                60..=69 => format!("{}{b}", a.to_lowercase()),
                _ => format!("{a}{b}"),
            }
        };
        if !taken.contains(&n) {
            taken.push(n.clone());
            return n;
        }
    }
}

/// Endings for a village's name ("Thorn" + "wick").
const VILLAGE_ENDS: [&str; 20] = [
    "wick", "ford", "brook", "wood", "fall", "mere", "gate", "stead", "worth", "more", "ridge", "dale", "holt", "by", "field",
    "cliff", "barrow", "crest", "march", "ton",
];
/// Second words for a village's name ("Ashford Hollow").
const PLACES: [&str; 12] = ["Hollow", "Green", "Cross", "End", "Rise", "Mill", "Hill", "Down", "Fold", "Reach", "Bridge", "Glen"];

/// Battle round 6 (owner 12-09): the name a raid shows for the village it
/// attacks. Bases still under the server's starting name ("Resident NNNN":
/// every bot and seeded base, and any player who hasn't picked a name)
/// show a fantasy village name instead ("Thornwick", "Ashford Hollow"),
/// picked from that name, so one base always shows the same one, and bots
/// and players look alike. A name someone chose is kept. Display only.
pub fn village_name(name: &str) -> String {
    let name = name.trim();
    let digits = name.strip_prefix("Resident ").filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
    let Some(digits) = digits else {
        return if name.is_empty() { "A village".into() } else { name.to_string() };
    };
    // FNV-1a over the number: fixed, the same on every device.
    let h = digits.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3));
    let a = FIRST[(h % FIRST.len() as u64) as usize];
    let b = VILLAGE_ENDS[((h >> 8) % VILLAGE_ENDS.len() as u64) as usize];
    let place = PLACES[((h >> 16) % PLACES.len() as u64) as usize];
    if (h >> 24) % 3 == 0 {
        format!("{a}{b} {place}")
    } else {
        format!("{a}{b}")
    }
}

/// Trophy band (low, high) for a Keep.
fn trophy_band(keep: u8) -> (i64, i64) {
    [(0, 60), (40, 220), (150, 420), (300, 620), (450, 820), (600, 1000), (750, 1200), (900, 1400)][usize::from(keep) - 1]
}

/// Builds bot `id` (1-based) at `keep`; `j` is its place in the Keep's band.
fn build(id: u32, keep: u8, j: usize, rng: &mut Rng, names: &mut Vec<String>) -> Bot {
    let persona = PERSONAS[(j + usize::from(keep)) % PERSONAS.len()];
    let style = STYLES[(j + 2 * usize::from(keep)) % STYLES.len()];
    let (mut kinds, wall_levels, trap_kinds) = pieces(keep, persona, rng);
    let turn = rng.range(0, 3) as u8;
    let mirror = rng.range(0, 1) == 1;
    let front = rng.range(0, 3) as i32 * 90;
    let spin = rng.range(0, 359) as i32;
    let mut jitter = [0i32; 5];
    for v in jitter.iter_mut() {
        *v = rng.range(-1, 1) as i32;
    }
    let walls_at = wall_tiles(style, wall_levels.len(), front, &jitter);
    let mut board = Board { used: vec![false; (GRID * GRID) as usize] };
    for &(x, z) in &walls_at {
        board.take(1, x, z);
    }
    let mut missing = (wall_levels.len() - walls_at.len()) as u32;
    let mut buildings: Vec<Plan> = Vec::new();
    let put = |board: &mut Board, kind: Kind, level: u8, at: (i32, i32), out: &mut Vec<Plan>, missing: &mut u32| match board.place(kind.size(), at.0, at.1) {
        Some((x, z)) => out.push(Plan { kind, level, x, z, gold: 0, elixir: 0 }),
        None => *missing += 1,
    };
    let kd = (rng.range(-1, 1) as i32 * 2, rng.range(-1, 1) as i32 * 2);
    put(&mut board, Kind::TownHall, keep, (2 * MID + kd.0, 2 * MID + kd.1), &mut buildings, &mut missing);
    // Rings by role, tiles out from the Keep (as the camps), each a tile in or out.
    let (splash, air, point, store, hut) = match style {
        Style::Core => (4, 5, 7, 4, 14),
        Style::Ring => (4, 6, 7, 5, 16),
        Style::Spread => (8, 12, 14, 10, 17),
        Style::Compartments => (5, 9, 10, 9, 16),
        Style::Funnel => (4, 7, 9, 6, 15),
        Style::AirCore => (8, 3, 9, 6, 15),
    };
    let mage = if style == Style::AirCore { air } else { splash };
    let j1 = |r: i64, rng: &mut Rng| r + rng.range(-1, 1);
    let mut roles: Vec<(i64, Vec<Kind>)> = vec![
        (j1(mage, rng), vec![Kind::MageTower]),
        (j1(splash, rng), vec![Kind::Mortar]),
        (j1(air, rng), vec![Kind::AirDefense]),
        (j1(point, rng), vec![Kind::Cannon, Kind::ArcherTower]),
        (j1(store, rng), vec![Kind::GoldStorage, Kind::ElixirStorage, Kind::Lab]),
        (j1(hut, rng), vec![Kind::GoldMine, Kind::ElixirCollector, Kind::BuilderHut]),
        (j1(hut, rng) + 2, vec![Kind::Barracks, Kind::ArmyCamp, Kind::Chapel]),
    ];
    roles.sort_by_key(|r| r.0);
    for (k, (r, role)) in roles.iter().enumerate() {
        let mut all: Vec<(Kind, u8)> = kinds.iter().copied().filter(|(kind, _)| role.contains(kind)).collect();
        kinds.retain(|(kind, _)| !role.contains(kind));
        // Shuffled: which piece stands where round its ring.
        rng.shuffle(&mut all);
        let m = all.len().max(1) as i32;
        for (i, &(kind, level)) in all.iter().enumerate() {
            let deg = spin + k as i32 * 29 + i as i32 * 360 / m + rng.range(-8, 8) as i32;
            put(&mut board, kind, level, polar(*r, deg), &mut buildings, &mut missing);
        }
    }
    missing += kinds.len() as u32;
    // Traps on the ways in (a Funnel packs them in its door's lane).
    let first: i64 = match style {
        Style::Core | Style::AirCore => 7,
        Style::Ring => 11,
        Style::Spread => 13,
        Style::Compartments => 8,
        Style::Funnel => 9,
    };
    let mut traps = Vec::new();
    for (ti, kind) in TRAPS.iter().enumerate() {
        let all: Vec<u8> = trap_kinds.iter().filter(|t| t.0 == *kind).map(|t| t.1).collect();
        let m = all.len().max(1) as i32;
        let out: i64 = [2, 4, 1, 0][ti];
        for (i, &level) in all.iter().enumerate() {
            let at = if style == Style::Funnel && *kind != Kind::AirBomb {
                let (along, across) = (4 + (i as i64 / 3) * 2 + out / 2, i as i32 % 3 - 1);
                let (wx, wz) = polar(along, front);
                match front {
                    0 | 180 => (wx, wz + 2 * across),
                    _ => (wx + 2 * across, wz),
                }
            } else if *kind == Kind::AirBomb {
                polar(air + 2, spin + 45 + i as i32 * 360 / m)
            } else {
                polar(first + out + rng.range(-1, 1), spin + 17 * out as i32 + i as i32 * 360 / m + rng.range(-10, 10) as i32)
            };
            match board.place(kind.size(), at.0, at.1) {
                Some((x, z)) => traps.push((*kind, level, x, z)),
                None => missing += 1,
            }
        }
    }
    // Walls: the strongest nearest the Keep.
    let mut by_near = walls_at.clone();
    by_near.sort_by_key(|&(x, z)| {
        let (dx, dz) = (i64::from(2 * x + 1 - 2 * MID), i64::from(2 * z + 1 - 2 * MID));
        (dx * dx + dz * dz, z, x)
    });
    let mut walls: Vec<(u8, i32, i32)> = by_near.iter().zip(wall_levels.iter()).map(|(&(x, z), &l)| (l, x, z)).collect();
    // Turn and mirror everything.
    for b in buildings.iter_mut() {
        (b.x, b.z) = transform(b.x, b.z, b.kind.size(), turn, mirror);
    }
    for w in walls.iter_mut() {
        (w.1, w.2) = transform(w.1, w.2, 1, turn, mirror);
    }
    walls.sort_by_key(|w| (w.2, w.1));
    let traps: Vec<(Kind, u8, i32, i32, u32)> = traps
        .iter()
        .enumerate()
        .map(|(i, &(k, l, x, z))| {
            let (x, z) = transform(x, z, k.size(), turn, mirror);
            (k, l, x, z, 1001 + i as u32)
        })
        .collect();
    // The Keep, then the stores, then the rest.
    let rank = |k: Kind| match k {
        Kind::TownHall => 0,
        Kind::GoldStorage => 1,
        Kind::ElixirStorage => 2,
        _ => 3,
    };
    buildings.sort_by_key(|p| rank(p.kind));
    // Loot: stores and Keep part full, Mints and Farms part full (a farmer's most).
    let (fill_lo, fill_hi, mine_lo, mine_hi) = match persona {
        Persona::Maxed => (30, 60, 10, 50),
        Persona::Rushed => (20, 50, 10, 40),
        Persona::HalfDone => (30, 60, 15, 55),
        Persona::WallLazy => (40, 70, 20, 60),
        Persona::Farmer => (60, 95, 50, 90),
    };
    let (mut refill_gold, mut refill_grain) = (0u32, 0u32);
    for b in buildings.iter_mut() {
        if let Some((_, rate, holds)) = b.kind.production(b.level) {
            let held = (holds * rng.range(mine_lo, mine_hi) as u64 / 100) as u32;
            match b.kind {
                Kind::GoldMine => {
                    b.gold = held;
                    refill_gold += rate as u32;
                }
                _ => {
                    b.elixir = held;
                    refill_grain += rate as u32;
                }
            }
        }
    }
    let mut bot = Bot {
        id,
        name: name(rng, names),
        keep,
        persona,
        style,
        turn,
        mirror,
        trophies: 0,
        gold: 0,
        grain: 0,
        refill_gold,
        refill_grain,
        buildings,
        walls,
        traps,
        upgrades: Vec::new(),
        missing,
        template: None,
    };
    let (cg, ce) = bot.capacity();
    bot.gold = (u64::from(cg) * rng.range(fill_lo, fill_hi) as u64 / 100) as u32;
    bot.grain = (u64::from(ce) * rng.range(fill_lo, fill_hi) as u64 / 100) as u32;
    // Trophies: in the Keep's band, farmers low, maxed and rushed high.
    let (lo, hi) = trophy_band(keep);
    let third = (hi - lo) / 3;
    let (a, b) = match persona {
        Persona::Farmer => (lo, lo + third),
        Persona::Maxed | Persona::Rushed => (hi - third, hi),
        _ => (lo + third / 2, hi - third / 2),
    };
    bot.trophies = rng.range(a, b) as u32;
    // Slow upgrades: one level at a time on pieces below the Keep's top.
    let mut levels: Vec<u8> = bot.buildings.iter().map(|p| p.level).collect();
    for _ in 0..MAX_UPGRADES {
        let open: Vec<usize> = (0..levels.len())
            .filter(|&i| {
                let k = bot.buildings[i].kind;
                k != Kind::TownHall && levels[i] < k.max_level_at(keep)
            })
            .collect();
        if open.is_empty() {
            break;
        }
        let i = open[rng.range(0, open.len() as i64 - 1) as usize];
        levels[i] += 1;
        bot.upgrades.push((i, levels[i]));
    }
    bot
}

/// The 120 bot villages as first seeded (supabase/migrations/013_bots.sql),
/// Keep 1 first. Deterministic. Their layouts were redone in 025
/// (`bots`); everything else about them is these.
pub fn seed_bots() -> Vec<Bot> {
    let mut rng = Rng(0x5354_4f4e_4548_4156); // "STONEHAV"
    let mut names = Vec::new();
    let mut out = Vec::with_capacity(BOT_COUNT);
    for (k, &n) in PER_KEEP.iter().enumerate() {
        for j in 0..n {
            let id = out.len() as u32 + 1;
            out.push(build(id, k as u8 + 1, j, &mut rng, &mut names));
        }
    }
    out
}

/// The layout's footprint, levels aside: (kind, x, z) of every piece,
/// sorted. Two bots with the same footprint are duplicates.
pub fn footprint(plan: &[Plan]) -> Vec<(u8, i32, i32)> {
    let mut v: Vec<(u8, i32, i32)> = plan.iter().map(|p| (p.kind as u8, p.x, p.z)).collect();
    v.sort_unstable();
    v
}

/// `footprint` in all eight turns and mirrors; the smallest, so a layout
/// and its turned or mirrored copy compare equal.
pub fn canonical(plan: &[Plan]) -> Vec<(u8, i32, i32)> {
    let mut best: Option<Vec<(u8, i32, i32)>> = None;
    for mirror in [false, true] {
        for turn in 0..4 {
            let moved: Vec<Plan> = plan
                .iter()
                .map(|p| {
                    let (x, z) = transform(p.x, p.z, p.kind.size(), turn, mirror);
                    Plan { x, z, ..*p }
                })
                .collect();
            let f = footprint(&moved);
            if best.as_ref().is_none_or(|b| f < *b) {
                best = Some(f);
            }
        }
    }
    best.unwrap_or_default()
}

/// The 120 bot villages as they stand (owner 12-10, "better practice
/// bases"; supabase/migrations/025_bot_layouts.sql): each `seed_bots` bot
/// with only its layout redone by `basegen` (a Clash-like core, walled into
/// compartments, nothing droppable inside the walls). Same ids, names,
/// Keeps, buildings in the same order with the same levels and loot, the
/// same wall levels and traps, the same slow upgrades. Each Keep's bots take
/// the four styles in turn; a bot's seed is its id, and a try that comes
/// out nearly the same as an earlier bot at its Keep is passed over.
pub fn bots() -> Vec<Bot> {
    let seeds = seed_bots();
    let mut out: Vec<Bot> = Vec::with_capacity(seeds.len());
    let mut j_in_keep = [0usize; 8];
    for b in seeds {
        let j = j_in_keep[usize::from(b.keep) - 1];
        j_in_keep[usize::from(b.keep) - 1] += 1;
        let template = TEMPLATES[(j + usize::from(b.keep)) % TEMPLATES.len()];
        let kinds: Vec<Kind> = b.buildings.iter().map(|p| p.kind).collect();
        let traps: Vec<Kind> = b.traps.iter().map(|t| t.0).collect();
        // A Keep 4+ bot with most of its walls is walled in sections: the
        // seeds that give two or more come first, then any.
        let full = crate::economy::WALL_COUNT[usize::from(b.keep) - 1];
        let want = if b.keep >= 4 && b.walls.len() * 10 >= full * 8 { 2 } else { 0 };
        let mut done = None;
        for (pass, k) in [want, 0].into_iter().flat_map(|w| (0..16u64).map(move |k| (w, k))) {
            if done.is_some() {
                break;
            }
            let Some(l) = basegen::layout(&kinds, b.walls.len(), &traps, template, u64::from(b.id) * 1000 + k) else { continue };
            if l.compartments < pass {
                continue;
            }
            let bot = relaid(&b, &l);
            let plan = bot.plan();
            let near = out.iter().filter(|o| o.keep == bot.keep).any(|o| {
                let (a, c) = (footprint(&plan), footprint(&o.plan()));
                let same = a.iter().filter(|p| c.binary_search(p).is_ok()).count();
                canonical(&plan) == canonical(&o.plan()) || same * 10 >= a.len().max(c.len()) * 9
            });
            if !near {
                done = Some(bot);
            }
        }
        out.push(done.unwrap_or_else(|| Bot { missing: 1, ..b }));
    }
    out
}

/// `b` with its pieces at `l`'s spots: walls strongest nearest the Keep.
fn relaid(b: &Bot, l: &basegen::Layout) -> Bot {
    let mut bot = b.clone();
    for (p, &(x, z)) in bot.buildings.iter_mut().zip(&l.buildings) {
        (p.x, p.z) = (x, z);
    }
    let mut levels: Vec<u8> = b.walls.iter().map(|w| w.0).collect();
    levels.sort_unstable_by(|a, b| b.cmp(a));
    let mut walls: Vec<(u8, i32, i32)> = l.walls.iter().zip(levels).map(|(&(x, z), level)| (level, x, z)).collect();
    walls.sort_by_key(|w| (w.2, w.1));
    bot.walls = walls;
    for (t, &(x, z)) in bot.traps.iter_mut().zip(&l.traps) {
        (t.2, t.3) = (x, z);
    }
    bot.turn = l.turn;
    bot.mirror = l.mirror;
    bot.template = Some(l.template);
    bot.missing = 0;
    bot
}

/// Dev only: the village becomes the first bot's at `keep` (its buildings,
/// levels, walls and traps where the bot has them), for looking at big bases.
pub fn dev_village(town: &mut crate::economy::Town, keep: u8, now: u64) {
    let Some(b) = bots().into_iter().find(|b| b.keep == keep) else { return };
    let mut next = town.clone();
    next.buildings.clear();
    next.sprung.clear();
    let mut id = next.next_id;
    let mut add = |kind: Kind, level: u8, x: i32, z: i32, list: &mut Vec<crate::economy::Building>| {
        list.push(crate::economy::Building { id, kind, level, x, z, mark: now, ..Default::default() });
        id += 1;
    };
    let mut list = Vec::new();
    for p in &b.buildings {
        add(p.kind, p.level, p.x, p.z, &mut list);
    }
    for &(level, x, z) in &b.walls {
        add(Kind::Wall, level, x, z, &mut list);
    }
    for &(kind, level, x, z, _) in &b.traps {
        add(kind, level, x, z, &mut list);
    }
    next.buildings = list;
    next.next_id = id;
    if next.valid() {
        *town = next;
    }
}

