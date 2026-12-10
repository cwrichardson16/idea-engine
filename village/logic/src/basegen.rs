//! Base layouts (owner 12-10, "better practice bases"): lays out any
//! village's buildings, walls and traps the way a good Clash base looks,
//! deterministically. The input is only what the village owns (building
//! kinds in order, how many wall pieces, trap kinds in order), a style and
//! a seed; the output is a spot for each, in the same order. It is used for
//! the 120 practice bases (`bots::bots`) and is meant for ready-made
//! layouts in the Layouts screen later (so it takes a real player's set,
//! bigger or smaller than a bot's, and each style has a short name).
//!
//! What a layout looks like:
//! - the Keep at or near the middle, the defences packed round it in a
//!   compact core (each defence a tile from the next, so their ranges
//!   overlap) with the stores among them;
//! - walls round that core, split into 2-5 compartments by walls laid in the
//!   one-tile lanes between buildings; leftover pieces double the outer wall;
//! - Mints, Farms, Muster Grounds, the Barracks and Masons' Lodges outside
//!   the walls as a buffer ring;
//! - traps in the lanes attackers walk: just outside the walls and in the
//!   gaps between buildings inside;
//! - no tile inside the walls where a troop could be dropped (the live rule:
//!   every building and wall piece closes its footprint and one tile round
//!   it), and the map's edge left free all round.
//!
//! Integers only and a fixed generator: the same result on every machine.

use crate::battle::{sin_milli, Plan};
use crate::economy::{Kind, GRID};

/// Tiles kept clear at the map's edge (troops drop there).
pub const EDGE: i32 = 3;
const MID: i32 = GRID / 2;
const N: usize = (GRID * GRID) as usize;
/// Tries per layout before giving up (each varies the shape a little).
const ATTEMPTS: u64 = 40;
/// Wall pieces that close a tight ring round the Keep alone.
const KEEP_RING: usize = 20;
/// A cut level meaning: one wall line beside the Keep only.
const SPLIT: u8 = 9;
/// The work one `layout` may do (skeptic 12-10: a time limit, but counted,
/// not timed, so every machine gives up at the same point): a unit is one
/// try, `build` call or flood fill of the map. Every village a player can
/// own needs at most about 460 (tools/basegen-bench measures it); a village
/// past any real one (three Keep 8 sets) gives up here in well under a
/// second even as wasm on a phone.
pub const BUDGET: u64 = 2_000;

/// Work done so far against a budget.
struct Work {
    used: u64,
    cap: u64,
}

impl Work {
    /// Spends `n` units; false (and nothing more may be done) once over.
    fn spend(&mut self, n: u64) -> bool {
        self.used += n;
        self.used <= self.cap
    }
    fn over(&self) -> bool {
        self.used > self.cap
    }
}

/// A layout style. Each has a short name the Layouts screen can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Template {
    /// An inner walled box round the Keep inside an outer ring.
    Ring,
    /// A wide core cut into side compartments either side of the Keep's.
    Compartments,
    /// A diamond-shaped core, inner diamond round the Keep.
    Diamond,
    /// The Keep in its own walled vault, the core in bands round it.
    Vault,
}

pub const TEMPLATES: [Template; 4] = [Template::Ring, Template::Compartments, Template::Diamond, Template::Vault];

impl Template {
    /// The name a player sees.
    pub fn name(self) -> &'static str {
        match self {
            Template::Ring => "Ring",
            Template::Compartments => "Compartments",
            Template::Diamond => "Diamond",
            Template::Vault => "Vault",
        }
    }
}

/// Where everything stands: one spot per input building and trap (same
/// order), and the wall pieces, nearest the Keep first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub template: Template,
    pub buildings: Vec<(i32, i32)>,
    pub walls: Vec<(i32, i32)>,
    pub traps: Vec<(i32, i32)>,
    /// Walled areas (0 when the walls close nothing).
    pub compartments: usize,
    /// Buildings laid in the walled core (0 when the walls close nothing).
    pub walled: usize,
    /// The quarter turns and mirror applied at the end.
    pub turn: u8,
    pub mirror: bool,
}

/// A small fixed-seed generator (splitmix64).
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
}

/// A pseudo-angle of (dx, dz), 0..4000 round the circle, monotonic.
fn pang(dx: i64, dz: i64) -> i64 {
    let s = dx.abs() + dz.abs();
    if s == 0 {
        return 0;
    }
    if dz >= 0 {
        if dx >= 0 { 1000 * dz / s } else { 1000 + 1000 * -dx / s }
    } else if dx < 0 {
        2000 + 1000 * -dz / s
    } else {
        3000 + 1000 * dx / s
    }
}

/// How far pseudo-angle `a` is from `b`, round the circle.
fn adiff(a: i64, b: i64) -> i64 {
    let d = (a - b).rem_euclid(4000);
    d.min(4000 - d)
}

fn idx(x: i32, z: i32) -> usize {
    (z * GRID + x) as usize
}

fn on_map(x: i32, z: i32) -> bool {
    (0..GRID).contains(&x) && (0..GRID).contains(&z)
}

/// Turns tile (x, z) of an `s`-tile footprint by `turn` quarter turns round
/// the map's middle, after a left-right mirror.
pub fn transform(x: i32, z: i32, s: i32, turn: u8, mirror: bool) -> (i32, i32) {
    let (mut x, mut z) = if mirror { (GRID - x - s, z) } else { (x, z) };
    for _ in 0..turn {
        (x, z) = (GRID - z - s, x);
    }
    (x, z)
}

/// Where a troop can't be dropped (as `battle::no_drop_grid`): every
/// building and wall piece's footprint and one tile round it; traps never.
pub fn no_drop(plan: &[Plan]) -> Vec<bool> {
    let mut on = vec![false; N];
    for p in plan.iter().filter(|p| !p.kind.is_trap()) {
        let s = p.kind.size();
        for z in (p.z - 1).max(0)..(p.z + s + 1).min(GRID) {
            for x in (p.x - 1).max(0)..(p.x + s + 1).min(GRID) {
                on[idx(x, z)] = true;
            }
        }
    }
    on
}

/// Tiles a walk from the map's edge can't reach without crossing a wall
/// (side to side steps), walls themselves aside.
fn walled_in(wall: &[bool]) -> Vec<bool> {
    let mut out = vec![false; N];
    let mut stack = Vec::new();
    for i in 0..GRID {
        for (x, z) in [(i, 0), (i, GRID - 1), (0, i), (GRID - 1, i)] {
            if !wall[idx(x, z)] && !out[idx(x, z)] {
                out[idx(x, z)] = true;
                stack.push((x, z));
            }
        }
    }
    while let Some((x, z)) = stack.pop() {
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, nz) = (x + dx, z + dz);
            if on_map(nx, nz) && !out[idx(nx, nz)] && !wall[idx(nx, nz)] {
                out[idx(nx, nz)] = true;
                stack.push((nx, nz));
            }
        }
    }
    (0..N).map(|i| !out[i] && !wall[i]).collect()
}

/// Tiles inside the walls where a troop could still be dropped (a good base
/// has none).
pub fn drop_holes(plan: &[Plan]) -> usize {
    let mut wall = vec![false; N];
    for p in plan.iter().filter(|p| p.kind == Kind::Wall) {
        if on_map(p.x, p.z) {
            wall[idx(p.x, p.z)] = true;
        }
    }
    let closed = no_drop(plan);
    walled_in(&wall).iter().zip(&closed).filter(|(i, c)| **i && !**c).count()
}

/// Walled areas: groups of walled-in tiles that touch side to side.
pub fn compartments(plan: &[Plan]) -> usize {
    let mut wall = vec![false; N];
    for p in plan.iter().filter(|p| p.kind == Kind::Wall) {
        wall[idx(p.x, p.z)] = true;
    }
    let inside = walled_in(&wall);
    let mut seen = vec![false; N];
    let mut n = 0;
    for start in 0..N {
        if !inside[start] || seen[start] {
            continue;
        }
        n += 1;
        seen[start] = true;
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            let (x, z) = (i as i32 % GRID, i as i32 / GRID);
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, nz) = (x + dx, z + dz);
                if on_map(nx, nz) && inside[idx(nx, nz)] && !seen[idx(nx, nz)] {
                    seen[idx(nx, nz)] = true;
                    stack.push(idx(nx, nz));
                }
            }
        }
    }
    n
}

/// Inner buildings' order of preference for the cells nearest the Keep.
fn tier(k: Kind, t: Template) -> i64 {
    match k {
        Kind::TownHall => -1,
        Kind::Mortar | Kind::MageTower | Kind::AirDefense => 0,
        Kind::GoldStorage | Kind::ElixirStorage => {
            if t == Template::Vault {
                0
            } else {
                1
            }
        }
        Kind::Cannon | Kind::ArcherTower => 2,
        _ => 3,
    }
}

fn inner_kind(k: Kind, t: Template, lab_in: bool) -> bool {
    k == Kind::TownHall
        || k.is_defense()
        || matches!(k, Kind::GoldStorage | Kind::ElixirStorage)
        || (lab_in && matches!(k, Kind::Lab | Kind::Chapel) && t != Template::Compartments)
}

/// A cell of the core's grid, (column, row) from the Keep's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cell {
    dc: i32,
    dr: i32,
}

/// Cell column `d`'s first tile (column 0 is the Keep's, 4 wide; the rest
/// 3 wide; one tile between columns).
fn start(d: i32) -> i32 {
    if d > 0 {
        5 + 4 * (d - 1)
    } else {
        4 * d
    }
}

fn width(d: i32) -> i32 {
    if d == 0 { 4 } else { 3 }
}

/// Whether the walls cut between neighbouring cells `a` and `b` at `level`.
fn cut(t: Template, level: u8, a: Cell, b: Cell) -> bool {
    let ch = |c: Cell| c.dc.abs().max(c.dr.abs());
    let man = |c: Cell| c.dc.abs() + c.dr.abs();
    let straddle_c = |p: i32, q: i32| (a.dc == p && b.dc == q) || (a.dc == q && b.dc == p);
    let straddle_r = |p: i32, q: i32| (a.dr == p && b.dr == q) || (a.dr == q && b.dr == p);
    let vault = (ch(a) == 0) != (ch(b) == 0);
    match (t, level) {
        (Template::Ring, 1) => (ch(a) <= 1) != (ch(b) <= 1),
        (Template::Ring, 2) => vault,
        (Template::Ring, 3) => ch(a) >= 2 && ch(b) >= 2 && a.dc == b.dc && a.dc.abs() >= 2 && straddle_r(0, 1),
        (Template::Compartments, 1) => a.dr == b.dr && (straddle_c(-2, -1) || straddle_c(1, 2)),
        (Template::Compartments, 2) => a.dc == b.dc && a.dc.abs() >= 2 && straddle_r(0, 1),
        (Template::Compartments, 3) => vault,
        (Template::Diamond, 1) => (man(a) <= 2) != (man(b) <= 2),
        (Template::Diamond, 2) => vault,
        (Template::Diamond, 3) => man(a) > 2 && man(b) > 2 && a.dr == b.dr && straddle_c(0, 1),
        (Template::Vault, 1) => vault,
        (Template::Vault, 2) => a.dc == b.dc && (straddle_r(1, 2) || straddle_r(-2, -1)),
        (Template::Vault, 3) => a.dr == b.dr && a.dr.abs() <= 1 && (straddle_c(1, 2) || straddle_c(-2, -1)),
        _ => false,
    }
}

/// The map as it is being laid out.
#[derive(Clone)]
struct Map {
    /// 0 free, 1 building, 2 wall, 3 trap.
    what: Vec<u8>,
    /// The walled core's open ground (inside the walls once they close).
    core: Vec<bool>,
}

impl Map {
    fn free(&self, x: i32, z: i32, s: i32) -> bool {
        x >= EDGE
            && z >= EDGE
            && x + s <= GRID - EDGE
            && z + s <= GRID - EDGE
            && (z..z + s).all(|zz| (x..x + s).all(|xx| self.what[idx(xx, zz)] == 0))
    }
    fn put(&mut self, x: i32, z: i32, s: i32, v: u8) {
        for zz in z..z + s {
            for xx in x..x + s {
                self.what[idx(xx, zz)] = v;
            }
        }
    }
    fn walls(&self) -> Vec<bool> {
        self.what.iter().map(|&v| v == 2).collect()
    }
    /// Walled-in open tiles no building or wall closes.
    fn holes(&self) -> Vec<(i32, i32)> {
        let wall = self.walls();
        let inside = walled_in(&wall);
        let mut closed = vec![false; N];
        for z in 0..GRID {
            for x in 0..GRID {
                if matches!(self.what[idx(x, z)], 1 | 2) {
                    for zz in (z - 1).max(0)..=(z + 1).min(GRID - 1) {
                        for xx in (x - 1).max(0)..=(x + 1).min(GRID - 1) {
                            closed[idx(xx, zz)] = true;
                        }
                    }
                }
            }
        }
        (0..N).filter(|&i| inside[i] && !closed[i]).map(|i| (i as i32 % GRID, i as i32 / GRID)).collect()
    }
}

/// Lays out a village: `buildings` (kinds, one Keep among them), `walls`
/// pieces and `traps` (kinds), in `template`'s style, varied by `seed`.
/// None when no try fits them all on the map.
/// None when no try fits them all on the map, or when the tries use up
/// `BUDGET` units of work first (a very crowded village).
pub fn layout(buildings: &[Kind], walls: usize, traps: &[Kind], template: Template, seed: u64) -> Option<Layout> {
    layout_work(buildings, walls, traps, template, seed, BUDGET).0
}

/// `layout` with its own work cap, and the work it did (for the measure).
pub fn layout_work(buildings: &[Kind], walls: usize, traps: &[Kind], template: Template, seed: u64, cap: u64) -> (Option<Layout>, u64) {
    if buildings.iter().filter(|&&k| k == Kind::TownHall).count() != 1 || buildings.iter().chain(traps).any(|&k| k == Kind::Wall) {
        return (None, 0);
    }
    let mut work = Work { used: 0, cap };
    for a in 0..ATTEMPTS {
        if let Some(l) = attempt(buildings, walls, traps, template, seed.wrapping_mul(0x2545_f491_4f6c_dd1d) ^ (a + 1).wrapping_mul(0x9e37_79b9), a, &mut work) {
            return (Some(l), work.used);
        }
        if work.over() {
            break;
        }
    }
    (None, work.used)
}

fn attempt(buildings: &[Kind], walls: usize, traps: &[Kind], t: Template, seed: u64, a: u64, work: &mut Work) -> Option<Layout> {
    if !work.spend(1) {
        return None;
    }
    let mut rng = Rng(seed);
    // Shape knobs: a tile of open ground inside the outer wall (the first
    // tries), the core's aspect, where things go round the Keep.
    let margin = if a < ATTEMPTS / 2 { 1 } else { 0 };
    let lab_in = a % 4 < 2;
    let (wc, wr) = match t {
        Template::Compartments => [(2, 3), (1, 2)][rng.range(0, 1) as usize],
        Template::Ring | Template::Vault => [(1, 1), (1, 1), (4, 3), (3, 4)][rng.range(0, 3) as usize],
        Template::Diamond => (1, 1),
    };
    let spin = rng.range(0, 3999);
    let turn = rng.range(0, 3) as u8;
    let mirror = rng.range(0, 1) == 1;
    let shift = (rng.range(-1, 1) as i32, rng.range(-1, 1) as i32);

    // The inner buildings in order: the Keep, then by tier, kinds taking
    // turns (so they spread round the Keep).
    let mut seen: Vec<(Kind, i64)> = Vec::new();
    let mut inner: Vec<(i64, i64, i64, usize)> = Vec::new();
    for (i, &k) in buildings.iter().enumerate() {
        if !inner_kind(k, t, lab_in) {
            continue;
        }
        let nth = match seen.iter_mut().find(|e| e.0 == k) {
            Some(e) => {
                e.1 += 1;
                e.1
            }
            None => {
                seen.push((k, 0));
                0
            }
        };
        inner.push((tier(k, t), nth, rng.range(0, 999), i));
    }
    inner.sort();
    let inner: Vec<usize> = inner.into_iter().map(|e| e.3).collect();

    // Cells by nearness to the Keep in the template's shape.
    let mut cells: Vec<(i64, i64, Cell)> = Vec::new();
    for dr in -7..=7i32 {
        for dc in -7..=7i32 {
            let (ac, ar) = (i64::from(dc.abs()), i64::from(dr.abs()));
            let key = match t {
                Template::Diamond => (ac + ar) * 100 + ac.max(ar) * 10,
                _ => (ac * wc).max(ar * wr) * 100 + (ac + ar) * 10,
            } + rng.range(0, 9);
            let ring = key / 100;
            cells.push((ring, (pang(i64::from(dc), i64::from(dr)) - spin).rem_euclid(4000), Cell { dc, dr }));
        }
    }
    cells.sort_by_key(|c| (c.0, c.1));
    {
        // Grown one cell at a time into the most compact block (the least
        // wall round it, the Keep near its middle), so every first n is tight.
        let mut order: Vec<(i64, i64, Cell)> = vec![cells[0]];
        let mut rest: Vec<(i64, i64, Cell)> = cells[1..].to_vec();
        let noise: Vec<i64> = rest.iter().map(|_| rng.range(0, 9)).collect();
        let mut noise_of: Vec<(Cell, i64)> = rest.iter().map(|c| c.2).zip(noise).collect();
        noise_of.sort_by_key(|e| (e.0.dr, e.0.dc));
        while order.len() < 49 && !rest.is_empty() {
            let (c0, c1, r0, r1) = order.iter().fold((0, 0, 0, 0), |b, c| (b.0.min(c.2.dc), b.1.max(c.2.dc), b.2.min(c.2.dr), b.3.max(c.2.dr)));
            let score = |c: Cell| -> i64 {
                let touching = order.iter().any(|o| (o.2.dc - c.dc).abs() + (o.2.dr - c.dr).abs() == 1);
                if !touching {
                    return i64::MAX;
                }
                let (a0, a1, b0, b1) = (c0.min(c.dc), c1.max(c.dc), r0.min(c.dr), r1.max(c.dr));
                let (w, h) = (i64::from(a1 - a0 + 1), i64::from(b1 - b0 + 1));
                let filled = order.len() as i64 + 1;
                let lean = i64::from((a0 + a1).abs() + (b0 + b1).abs());
                let n = noise_of.iter().find(|e| e.0 == c).map_or(0, |e| e.1);
                if t == Template::Diamond {
                    // Ring by ring out from the Keep, each ring kept tight.
                    i64::from(c.dc.abs() + c.dr.abs()) * 10_000 + (w + h) * 1000 + lean * 30 + n
                } else {
                    (w * wc).max(h * wr) * 1000 + (w * h - filled) * 100 + lean * 30 + n
                }
            };
            let (i, _) = rest.iter().enumerate().map(|(i, c)| (i, score(c.2))).min_by_key(|&(i, s)| (s, i)).unwrap();
            order.push(rest.remove(i));
        }
        cells = order;
    }

    // Fewer buildings inside and fewer cuts until the walls cover it:
    // compartments first (most of the core inside), then one walled area.
    for min_levels in [1u8, 0] {
        let fewest = if min_levels == 1 { (inner.len() * 2 / 3).max(1) } else { 1 };
        for n_in in (fewest..=inner.len()).rev() {
            for levels in [3u8, 2, 1, SPLIT, 0].into_iter().filter(|&l| l >= min_levels) {
                for margin in [margin, 1 - margin] {
                    let chosen: Vec<Cell> = cells.iter().take(n_in).map(|c| c.2).collect();
                    if work.over() {
                        return None;
                    }
                    if let Some(out) = build(buildings, walls, traps, t, &inner[..n_in], &chosen, Some(levels), margin, spin, shift, turn, mirror, &mut Rng(seed ^ 0x5eed), work) {
                        return Some(out);
                    }
                }
            }
        }
    }
    // Too few walls (the late tries only, while enough for a ring round the Keep) to close even the Keep: an open core and a stretch of wall.
    if walls >= KEEP_RING && a < ATTEMPTS - 8 {
        return None;
    }
    let chosen: Vec<Cell> = cells.iter().take(inner.len()).map(|c| c.2).collect();
    if work.over() {
        return None;
    }
    build(buildings, walls, traps, t, &inner, &chosen, None, margin, spin, shift, turn, mirror, &mut Rng(seed ^ 0x0be7), work)
}

#[allow(clippy::too_many_arguments)]
fn build(
    buildings: &[Kind],
    walls: usize,
    traps: &[Kind],
    t: Template,
    inner: &[usize],
    cells: &[Cell],
    levels: Option<u8>,
    margin: i32,
    spin: i64,
    shift: (i32, i32),
    turn: u8,
    mirror: bool,
    rng: &mut Rng,
    work: &mut Work,
) -> Option<Layout> {
    if !work.spend(1) {
        return None;
    }
    let has = |c: Cell| cells.contains(&c);
    // Cell rectangles in local tiles; inner building i goes in cell i.
    let rect = |c: Cell| (start(c.dc), start(c.dr), start(c.dc) + width(c.dc), start(c.dr) + width(c.dr));
    let (mut x0, mut z0, mut x1, mut z1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &c in cells {
        let (a, b, cx, d) = rect(c);
        x0 = x0.min(a - 2);
        z0 = z0.min(b - 2);
        x1 = x1.max(cx + 2);
        z1 = z1.max(d + 2);
    }
    // Into map tiles: the core's middle at the map's middle (moved a little).
    let ox = MID - (x0 + x1) / 2 + shift.0;
    let oz = MID - (z0 + z1) / 2 + shift.1;
    if x0 + ox < EDGE || z0 + oz < EDGE || x1 + ox > GRID - EDGE || z1 + oz > GRID - EDGE {
        return None;
    }
    let mut map = Map { what: vec![0; N], core: vec![false; N] };
    let mut spots: Vec<Option<(i32, i32)>> = vec![None; buildings.len()];
    for (&bi, &c) in inner.iter().zip(cells) {
        let (a, b, cx, d) = rect(c);
        let s = buildings[bi].size();
        let (fx, fz) = (cx - a - s, d - b - s);
        if fx < 0 || fz < 0 {
            return None;
        }
        let (x, z) = (a + ox + rng.range(0, i64::from(fx)) as i32, b + oz + rng.range(0, i64::from(fz)) as i32);
        map.put(x, z, s, 1);
        spots[bi] = Some((x, z));
    }
    // The core's ground: each cell, out over the lane to a neighbour cell
    // or by the margin where it has none.
    for &c in cells {
        let (a, b, cx, d) = rect(c);
        let ext = |dc: i32, dr: i32| if has(Cell { dc: c.dc + dc, dr: c.dr + dr }) { 1 } else { margin };
        for z in b - ext(0, -1)..d + ext(0, 1) {
            for x in a - ext(-1, 0)..cx + ext(1, 0) {
                map.core[idx(x + ox, z + oz)] = true;
            }
        }
    }
    // The outer wall: every tile just outside the core (corners too).
    let mut ring: Vec<(i32, i32)> = Vec::new();
    for z in 0..GRID {
        for x in 0..GRID {
            if map.core[idx(x, z)] {
                continue;
            }
            let near = (-1..=1).any(|dz| (-1..=1).any(|dx| on_map(x + dx, z + dz) && map.core[idx(x + dx, z + dz)]));
            if near {
                ring.push((x, z));
            }
        }
    }
    let (kx, kz) = {
        let k = buildings.iter().position(|&k| k == Kind::TownHall)?;
        let (x, z) = spots[k]?;
        (2 * x + 4, 2 * z + 4)
    };
    let walls_needed;
    if let Some(levels) = levels {
        if ring.len() > walls {
            return None;
        }
        for &(x, z) in &ring {
            if map.what[idx(x, z)] != 0 {
                return None;
            }
            map.put(x, z, 1, 2);
        }
        // Cuts between cells, level by level, while they make at most 5 areas.
        // A core too small for the style's first cut is split beside the Keep.
        let pairs = |l: u8| -> Vec<(Cell, Cell)> {
            let mut v = Vec::new();
            for &ca in cells {
                for (dc, dr) in [(1, 0), (0, 1)] {
                    let cb = Cell { dc: ca.dc + dc, dr: ca.dr + dr };
                    if has(cb) && cut(t, l, ca, cb) {
                        v.push((ca, cb));
                    }
                }
            }
            v
        };
        // `SPLIT`: only that one line, for a style whose own cuts cost too much.
        let split_only = levels == SPLIT;
        let small = split_only || pairs(1).is_empty();
        for l in 1..=if split_only { 1 } else { levels } {
            let before = map.clone();
            for &ca in cells {
                for (dc, dr) in [(1, 0), (0, 1)] {
                    let cb = Cell { dc: ca.dc + dc, dr: ca.dr + dr };
                    let split = small && l == 1 && dc == 1 && ca.dc == 0;
                    if !has(cb) || !((cut(t, l, ca, cb) && !split_only) || split) {
                        continue;
                    }
                    let (a, b, cx, d) = rect(ca);
                    let lane: Vec<(i32, i32)> = if dc == 1 { (b - 1..=d).map(|z| (cx, z)).collect() } else { (a - 1..=cx).map(|x| (x, d)).collect() };
                    for (x, z) in lane {
                        let (x, z) = (x + ox, z + oz);
                        if map.what[idx(x, z)] == 0 && map.core[idx(x, z)] {
                            map.put(x, z, 1, 2);
                        }
                    }
                }
            }
            let plan = map_plan(&map);
            if !work.spend(1) {
                return None;
            }
            if compartments(&plan) > 5 {
                map = before;
            }
        }
        if !work.spend(1) || (levels >= 1 && compartments(&map_plan(&map)) < 2) {
            return None;
        }
        // Lone open tiles inside: a wall piece each.
        loop {
            if !work.spend(1) {
                return None;
            }
            let holes = map.holes();
            let Some(&(x, z)) = holes.first() else { break };
            map.put(x, z, 1, 2);
        }
        walls_needed = map.what.iter().filter(|&&v| v == 2).count();
        if walls_needed > walls {
            return None;
        }
    } else {
        // Open: the outer wall's tiles from the spin's side, never closing.
        let (cx, cz) = (kx, kz);
        let mut arc = ring.clone();
        arc.sort_by_key(|&(x, z)| ((pang(i64::from(2 * x + 1 - cx), i64::from(2 * z + 1 - cz)) - spin).rem_euclid(4000), z, x));
        let take = walls.min(ring.len().saturating_sub(3));
        for &(x, z) in arc.iter().take(take) {
            if map.what[idx(x, z)] == 0 {
                map.put(x, z, 1, 2);
            }
        }
        walls_needed = map.what.iter().filter(|&&v| v == 2).count();
        if !work.spend(1) || !map.holes().is_empty() {
            return None;
        }
    }
    let core_walled = walls_needed > 0;
    // Leftover pieces: an outer layer a tile out from the outer wall (the
    // tile between is closed by both), then pieces doubling the walls, from
    // the spin's side round; never leaving droppable ground inside, never
    // more than 5 walled areas.
    let mut left = walls - walls_needed;
    let mut pass = 0;
    while left > 0 && pass < 4 {
        pass += 1;
        let gap = pass == 1 && core_walled;
        let wall_now = map.walls();
        let near = |x: i32, z: i32, r: i32| (-r..=r).any(|dz| (-r..=r).any(|dx| on_map(x + dx, z + dz) && wall_now[idx(x + dx, z + dz)]));
        let mut cand: Vec<(i32, i32)> = Vec::new();
        for z in EDGE..GRID - EDGE {
            for x in EDGE..GRID - EDGE {
                if map.what[idx(x, z)] != 0 || map.core[idx(x, z)] {
                    continue;
                }
                let side = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| on_map(x + dx, z + dz) && wall_now[idx(x + dx, z + dz)]);
                if (gap && !near(x, z, 1) && near(x, z, 2)) || (!gap && side) {
                    cand.push((x, z));
                }
            }
        }
        cand.sort_by_key(|&(x, z)| ((pang(i64::from(2 * x + 1 - kx), i64::from(2 * z + 1 - kz)) - spin).rem_euclid(4000), z, x));
        for (x, z) in cand {
            if left == 0 {
                break;
            }
            // A gap-ring piece must stay a tile off the walls placed this pass too.
            map.put(x, z, 1, 2);
            if !work.spend(2) {
                return None;
            }
            if !map.holes().is_empty() || compartments(&map_plan(&map)) > 5 {
                map.put(x, z, 1, 0);
                continue;
            }
            left -= 1;
        }
    }
    if left > 0 {
        return None;
    }
    // Outer buildings round the walls, kinds taking turns, a tile off them.
    let mut keepout = map.clone();
    for z in 0..GRID {
        for x in 0..GRID {
            let near_wall = (-1..=1).any(|dz| (-1..=1).any(|dx| on_map(x + dx, z + dz) && map.what[idx(x + dx, z + dz)] == 2));
            if keepout.core[idx(x, z)] || (near_wall && keepout.what[idx(x, z)] == 0) {
                keepout.what[idx(x, z)] = 4;
            }
        }
    }
    let mut outer: Vec<(i64, i64, usize)> = Vec::new();
    let mut seen: Vec<(Kind, i64)> = Vec::new();
    for (i, &k) in buildings.iter().enumerate() {
        if spots[i].is_some() {
            continue;
        }
        let nth = match seen.iter_mut().find(|e| e.0 == k) {
            Some(e) => {
                e.1 += 1;
                e.1
            }
            None => {
                seen.push((k, 0));
                0
            }
        };
        // Big ones first, so they find room; then by turn.
        outer.push((-i64::from(k.size()) / 4, nth * 100 + rng.range(0, 99), i));
    }
    outer.sort();
    // Extent of the walled core from its middle, doubled.
    let (mut bx0, mut bz0, mut bx1, mut bz1) = (GRID, GRID, 0, 0);
    for z in 0..GRID {
        for x in 0..GRID {
            if map.core[idx(x, z)] || map.what[idx(x, z)] != 0 {
                bx0 = bx0.min(x);
                bz0 = bz0.min(z);
                bx1 = bx1.max(x + 1);
                bz1 = bz1.max(z + 1);
            }
        }
    }
    let (cx, cz) = (i64::from(bx0 + bx1), i64::from(bz0 + bz1));
    let (hx, hz) = (i64::from(bx1 - bx0), i64::from(bz1 - bz0));
    let m = outer.len().max(1) as i64;
    let spin_deg = (spin * 360 / 4000) as i32;
    // How far out the buffer ring stands (tiles past the walls), so attackers walk.
    let spread = rng.range(0, 1);
    for (j, &(_, _, bi)) in outer.iter().enumerate() {
        let s = buildings[bi].size();
        let deg = spin_deg + (j as i64 * 360 / m) as i32 + rng.range(-6, 6) as i32;
        let (c, sn) = (sin_milli(deg + 90), sin_milli(deg));
        // Out along the ray to the core's box, then a building's width on.
        let tb = [if c != 0 { hx * 1000 / c.abs() } else { i64::MAX }, if sn != 0 { hz * 1000 / sn.abs() } else { i64::MAX }].into_iter().min().unwrap();
        let r = tb + i64::from(2 * s + 2) + 2 * spread;
        let (wx, wz) = (cx + r * c / 1000, cz + r * sn / 1000);
        let mut best: Option<(i64, i32, i32)> = None;
        for z in EDGE..=GRID - EDGE - s {
            for x in EDGE..=GRID - EDGE - s {
                if !keepout.free(x, z, s) {
                    continue;
                }
                let (dx, dz) = (i64::from(2 * x + s) - wx, i64::from(2 * z + s) - wz);
                let d = dx * dx + dz * dz;
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, x, z));
                }
            }
        }
        let (_, x, z) = best?;
        keepout.put(x, z, s, 1);
        map.put(x, z, s, 1);
        spots[bi] = Some((x, z));
    }
    // Traps: ground ones in the lanes (outside the wall and between the
    // buildings inside, taking turns), Sky Kegs near the Keep.
    let mut trap_at: Vec<(i32, i32)> = Vec::new();
    let tm = traps.len().max(1) as i64;
    let mut order: Vec<usize> = (0..traps.len()).collect();
    order.sort_by_key(|&i| -traps[i].size());
    let mut placed: Vec<Option<(i32, i32)>> = vec![None; traps.len()];
    for (j, &ti) in order.iter().enumerate() {
        let k = traps[ti];
        let s = k.size();
        let want = (spin + 1700 + j as i64 * 4000 / tm) % 4000;
        let inside_lane = k == Kind::AirBomb || (j % 2 == 1 && core_walled);
        let mut best: Option<(i64, i32, i32)> = None;
        for z in EDGE..=GRID - EDGE - s {
            for x in EDGE..=GRID - EDGE - s {
                if !map.free(x, z, s) {
                    continue;
                }
                // Not right beside another trap, if it can be helped.
                let crowd = if trap_at.iter().any(|&(tx, tz)| (tx - x).abs() <= s && (tz - z).abs() <= s) { 4_000_000 } else { 0 };
                let in_core = (z..z + s).all(|zz| (x..x + s).all(|xx| map.core[idx(xx, zz)]));
                let near_wall = (z - 1..=z + s).any(|zz| (x - 1..=x + s).any(|xx| on_map(xx, zz) && map.what[idx(xx, zz)] == 2));
                let near_any = (z - 1..=z + s).any(|zz| (x - 1..=x + s).any(|xx| on_map(xx, zz) && map.what[idx(xx, zz)] != 0));
                let (dx, dz) = (i64::from(2 * x + s) - i64::from(kx), i64::from(2 * z + s) - i64::from(kz));
                let dist = dx.abs().max(dz.abs());
                let lane_out = !in_core && (near_wall || (!core_walled && near_any));
                // Where it belongs first; then the other lanes; then anywhere free near the core.
                let fit = crowd
                    + if k == Kind::AirBomb {
                        if in_core || !core_walled { dist * 10 } else if lane_out { 1_000_000 + dist } else { 2_000_000 + dist }
                    } else if inside_lane {
                        if in_core { adiff(pang(dx, dz), want) * 2 } else if lane_out { 1_000_000 + adiff(pang(dx, dz), want) * 2 + dist } else { 2_000_000 + dist }
                    } else if lane_out {
                        adiff(pang(dx, dz), want) * 2 + dist
                    } else if in_core {
                        1_000_000 + adiff(pang(dx, dz), want) * 2
                    } else {
                        2_000_000 + dist
                    };
                if best.is_none_or(|b| fit < b.0) {
                    best = Some((fit, x, z));
                }
            }
        }
        let (_, x, z) = best?;
        map.put(x, z, s, 3);
        trap_at.push((x, z));
        placed[ti] = Some((x, z));
    }
    // Turn and mirror the whole base.
    let bspots: Vec<(i32, i32)> = spots.iter().zip(buildings).map(|(p, k)| p.map(|(x, z)| transform(x, z, k.size(), turn, mirror))).collect::<Option<_>>()?;
    let tspots: Vec<(i32, i32)> = placed.iter().zip(traps).map(|(p, k)| p.map(|(x, z)| transform(x, z, k.size(), turn, mirror))).collect::<Option<_>>()?;
    let (kx, kz) = {
        let k = buildings.iter().position(|&k| k == Kind::TownHall)?;
        (2 * bspots[k].0 + 4, 2 * bspots[k].1 + 4)
    };
    let mut wall_spots: Vec<(i32, i32)> = (0..N).filter(|&i| map.what[i] == 2).map(|i| transform(i as i32 % GRID, i as i32 / GRID, 1, turn, mirror)).collect();
    wall_spots.sort_by_key(|&(x, z)| {
        let (dx, dz) = (i64::from(2 * x + 1 - kx), i64::from(2 * z + 1 - kz));
        (dx * dx + dz * dz, z, x)
    });
    let plan = plan_of(buildings, &bspots, &wall_spots, traps, &tspots);
    if drop_holes(&plan) != 0 || !valid(&plan) {
        return None;
    }
    Some(Layout { template: t, buildings: bspots, walls: wall_spots, traps: tspots, compartments: compartments(&plan), walled: if levels.is_some() { inner.len() } else { 0 }, turn, mirror })
}

/// The map's walls and buildings as a plan (levels aside), for the checks.
fn map_plan(map: &Map) -> Vec<Plan> {
    (0..N)
        .filter(|&i| map.what[i] == 2)
        .map(|i| Plan { kind: Kind::Wall, level: 1, x: i as i32 % GRID, z: i as i32 / GRID, gold: 0, elixir: 0 })
        .collect()
}

/// Kinds and spots as a plan at level 1.
pub fn plan_of(buildings: &[Kind], spots: &[(i32, i32)], walls: &[(i32, i32)], traps: &[Kind], trap_spots: &[(i32, i32)]) -> Vec<Plan> {
    let p = |kind: Kind, (x, z): (i32, i32)| Plan { kind, level: 1, x, z, gold: 0, elixir: 0 };
    let mut out: Vec<Plan> = buildings.iter().zip(spots).map(|(&k, &s)| p(k, s)).collect();
    out.extend(walls.iter().map(|&s| p(Kind::Wall, s)));
    out.extend(traps.iter().zip(trap_spots).map(|(&k, &s)| p(k, s)));
    out
}

/// On the map, `EDGE` tiles in, nothing overlapping.
pub fn valid(plan: &[Plan]) -> bool {
    let mut used = vec![false; N];
    for p in plan {
        let s = p.kind.size();
        if p.x < EDGE || p.z < EDGE || p.x + s > GRID - EDGE || p.z + s > GRID - EDGE {
            return false;
        }
        for z in p.z..p.z + s {
            for x in p.x..p.x + s {
                if used[idx(x, z)] {
                    return false;
                }
                used[idx(x, z)] = true;
            }
        }
    }
    true
}

/// A plan with its buildings, walls and traps moved to `l`'s spots (the
/// plan's buildings, walls and traps in the order `layout` was given them).
pub fn apply(plan: &[Plan], l: &Layout) -> Vec<Plan> {
    let mut out = Vec::with_capacity(plan.len());
    let (mut b, mut t) = (l.buildings.iter(), l.traps.iter());
    let mut levels: Vec<u8> = plan.iter().filter(|p| p.kind == Kind::Wall).map(|p| p.level).collect();
    levels.sort_unstable_by(|a, b| b.cmp(a));
    for p in plan.iter().filter(|p| p.kind != Kind::Wall) {
        let &(x, z) = if p.kind.is_trap() { t.next() } else { b.next() }.expect("a spot for every piece");
        out.push(Plan { x, z, ..*p });
    }
    out.extend(l.walls.iter().zip(levels).map(|(&(x, z), level)| Plan { kind: Kind::Wall, level, x, z, gold: 0, elixir: 0 }));
    out
}

/// `layout` for a whole plan (buildings, walls and traps in any order).
pub fn layout_plan(plan: &[Plan], template: Template, seed: u64) -> Option<Layout> {
    let buildings: Vec<Kind> = plan.iter().filter(|p| p.kind != Kind::Wall && !p.kind.is_trap()).map(|p| p.kind).collect();
    let traps: Vec<Kind> = plan.iter().filter(|p| p.kind.is_trap()).map(|p| p.kind).collect();
    let walls = plan.iter().filter(|p| p.kind == Kind::Wall).count();
    layout(&buildings, walls, &traps, template, seed)
}
