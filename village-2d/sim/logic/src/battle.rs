//! Battles against computer camps. Pure rules with whole-number maths, so the
//! same drops always give the same fight and tests can replay it. Positions
//! are in thousandths of a tile; time is in ticks of the village's 30 Hz.

use crate::economy::{Kind, Spell, Town, Troop, GRID, TROOPS};
use crate::heroes::{Hero, DRAGONFIRE_REACH, HEROES};
use crate::host::*;

/// Ticks per second (the village's HZ).
pub const TPS: u32 = 30;
/// A battle lasts three minutes (Clash), after up to 30 s of scouting: the
/// clock starts at the first drop, or when the scouting time runs out.
pub const BATTLE_TICKS: u32 = 180 * TPS;
pub const SCOUT_TICKS: u32 = 30 * TPS;
/// Hit points and damage are kept in tenths (Clash's Cannon does 5.6 a shot).
pub const HP: i32 = 10;
/// A thousandth of a tile.
pub const MILLI: i64 = 1000;

/// One building in a camp's layout: kind, level, top-left tile, loot held.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub kind: Kind,
    pub level: u8,
    pub x: i32,
    pub z: i32,
    pub gold: u32,
    pub elixir: u32,
}

/// One single-player level (Clash's goblin map, levels 1 to 42 = Town Hall
/// 1 to 8; CLASH-CAMPAIGN.md section a). Our own names; loot is paid once.
/// What it holds is Clash's (`camps::CAMPS`: every building, wall and
/// trap at its level); the layout is ours (`campaign_plan`, by `Style`).
#[derive(Clone, Copy, Debug)]
pub struct Level {
    pub name: &'static str,
    /// The Keep the level is built round, and the one recommended to raid it.
    pub keep: u8,
    pub gold: u32,
    pub grain: u32,
    /// The map label it sits under.
    pub region: &'static str,
    /// How its layout is drawn (owner 2026-12-02: "organize them in
    /// different layouts").
    pub style: Style,
}

/// How a camp lays out what it holds: where the defences stand, how the
/// walls run, where the traps lie. Core defences always sit nearest the
/// Keep and inside the first wall square; traps lie on the ways in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Everything packed round the Keep, walls ringing it close.
    Core,
    /// Defences on a wide ring, the walls a ring round them.
    Ring,
    /// Defences spread far apart, walls on the outside first.
    Spread,
    /// A ring round the Keep and walls running out from it, splitting the
    /// base into quarters.
    Compartments,
    /// The walls open on one side, every Powder Keg and Snare packed in
    /// that opening.
    Funnel,
    /// Skyguards and Mage Towers right beside the Keep, Sky Kegs round
    /// them, the ground defences out on a ring.
    AirCore,
}

impl Style {
    pub fn name(self) -> &'static str {
        match self {
            Style::Core => "core",
            Style::Ring => "ring",
            Style::Spread => "spread",
            Style::Compartments => "compartments",
            Style::Funnel => "trap funnel",
            Style::AirCore => "air-defence core",
        }
    }
}

const fn lvl(name: &'static str, keep: u8, gold: u32, grain: u32, region: &'static str, style: Style) -> Level {
    Level { name, keep, gold, grain, region, style }
}

use Style::{AirCore, Compartments, Core, Funnel, Ring, Spread};

const VALE: &str = "Millbrook Vale";
const MOOR: &str = "Greystone Moor";
const FEN: &str = "Fenreach";
const HILLS: &str = "Ashford Hills";
const DEEP: &str = "Wychwood Deep";
const MERE: &str = "Blackmere";
const CRAG: &str = "Crowncrag";

/// The 42 levels, easiest first (Clash's loot table, our names; levels 1 to
/// 4 keep the old camps' names so old stars stay on the same names).
pub const CAMPAIGN: [Level; 42] = [
    lvl("Bandit Camp", 1, 500, 500, VALE, Spread),
    lvl("Raider Outpost", 1, 500, 500, VALE, Ring),
    lvl("Rebel Fort", 2, 1500, 1500, VALE, Core),
    lvl("Warlord's Citadel", 3, 2500, 2500, MOOR, Spread),
    lvl("The Narrow Gate", 3, 3000, 3000, MOOR, Funnel),
    lvl("Ballista Hill", 3, 4000, 4000, MOOR, Compartments),
    lvl("Twin Bolts", 4, 5000, 5000, FEN, Core),
    lvl("Miser's Hoard", 4, 8000, 4000, FEN, Spread),
    lvl("Ditch and Rampart", 4, 8000, 8000, FEN, Funnel),
    lvl("Rat's Hollow", 4, 8000, 12000, FEN, Compartments),
    lvl("Ironbrow Hold", 4, 10000, 14000, FEN, Ring),
    lvl("Mudbury", 5, 20000, 10000, HILLS, Core),
    lvl("Stonethrower's Yard", 5, 14000, 14000, HILLS, Spread),
    lvl("Thunder Ridge", 5, 20000, 10000, HILLS, AirCore),
    lvl("Oakheart Bastion", 5, 16000, 16000, HILLS, Compartments),
    lvl("Pikewall", 5, 17000, 17000, HILLS, Funnel),
    lvl("Lookout Crag", 5, 16000, 20000, HILLS, Ring),
    lvl("Gilded Snare", 5, 24000, 14000, HILLS, AirCore),
    lvl("Crossroads Toll", 6, 20000, 20000, DEEP, Ring),
    lvl("Hayloft Hold", 6, 15000, 30000, DEEP, Spread),
    lvl("Wychwood", 6, 24000, 24000, DEEP, AirCore),
    lvl("Scribes' Close", 6, 25000, 25000, DEEP, Compartments),
    lvl("Piper's Barrow", 6, 30000, 30000, DEEP, Funnel),
    lvl("Saltmarsh Strand", 6, 35000, 35000, DEEP, Core),
    lvl("Ironbound Walls", 6, 40000, 40000, DEEP, Compartments),
    lvl("Bishop's Ward", 6, 45000, 45000, DEEP, Spread),
    lvl("Blackstone Spire", 7, 20000, 80000, MERE, AirCore),
    lvl("Spearpoint", 7, 60000, 60000, MERE, Funnel),
    lvl("Royal Road", 7, 70000, 70000, MERE, Ring),
    lvl("Wildwood Vault", 7, 150000, 2000, MERE, Spread),
    lvl("Anvil Pass", 7, 80000, 80000, MERE, Compartments),
    lvl("The Duchess's Ploy", 7, 90000, 90000, MERE, Core),
    lvl("Open Field", 7, 50000, 140000, MERE, Funnel),
    lvl("Boarhide Barracks", 7, 150000, 50000, MERE, AirCore),
    lvl("Leaning Towers", 8, 110000, 110000, CRAG, Compartments),
    lvl("Vanguard Point", 8, 120000, 120000, CRAG, Funnel),
    lvl("Threefold Watch", 8, 130000, 130000, CRAG, Ring),
    lvl("Harvest Feast", 8, 2000, 270000, CRAG, Spread),
    lvl("Fool's Bargain", 8, 140000, 140000, CRAG, AirCore),
    lvl("Ruin and Rubble", 8, 150000, 150000, CRAG, Core),
    lvl("Two Roads", 8, 150000, 150000, CRAG, Funnel),
    lvl("The Black Abbey", 8, 150000, 150000, CRAG, Compartments),
];

/// A level's place in its Keep band: (0-based position j, band size n).
pub fn band_pos(n: usize) -> (usize, usize) {
    let keep = CAMPAIGN[n.min(CAMPAIGN.len() - 1)].keep;
    let first = CAMPAIGN.iter().position(|l| l.keep == keep).unwrap_or(0);
    let size = CAMPAIGN.iter().filter(|l| l.keep == keep).count();
    (n.min(CAMPAIGN.len() - 1) - first, size)
}

/// sin(deg) × 1000, whole numbers only (Bhaskara I's formula, within 0.2%):
/// layouts must come out the same on every machine.
pub fn sin_milli(deg: i32) -> i64 {
    let d = i64::from(deg.rem_euclid(360));
    let (d, sign) = if d >= 180 { (d - 180, -1) } else { (d, 1) };
    let p = d * (180 - d);
    sign * 4000 * p / (40500 - p)
}

/// Tiles kept clear at the map's edge (troops drop there).
const EDGE: i32 = 3;

/// Drop strip (owner 12-10): a raid's battlefield runs `STRIP` tiles past the
/// 44-tile plot on all four sides, open ground where troops, heroes and
/// spells may always land (Clash's droppable outer border). Nothing is built
/// there; the no-drop ring of a building on the plot's edge still reaches
/// one tile into it.
pub const STRIP: i32 = 3;
/// The battlefield's width in tiles: the plot and the strip on both sides.
pub const FIELD: i32 = GRID + 2 * STRIP;

/// Whether tile (x, z) is on the battlefield (the plot or the strip).
pub fn on_field(x: i32, z: i32) -> bool {
    (-STRIP..GRID + STRIP).contains(&x) && (-STRIP..GRID + STRIP).contains(&z)
}

/// A battlefield tile's index in a `FIELD * FIELD` grid (`on_field` tiles only).
pub fn field_index(x: i32, z: i32) -> usize {
    ((z + STRIP) * FIELD + x + STRIP) as usize
}
/// The map's middle tile line: a camp's Keep stands on tiles MID-2..MID+1.
const MID: i32 = GRID / 2;

/// What level `n` holds (`camps::CAMPS`, Clash's goblin map n + 1).
pub fn camp(n: usize) -> &'static crate::camps::Camp {
    &crate::camps::CAMPS[n.min(CAMPAIGN.len() - 1)]
}

/// How many of `kind` level `n` holds, at any level.
pub fn count_of(n: usize, kind: Kind) -> usize {
    camp(n).has.iter().filter(|h| h.0 == kind).map(|h| usize::from(h.2)).sum()
}

/// Each `kind` level `n` holds, one level per piece, strongest first.
fn levels_of(n: usize, kind: Kind) -> Vec<u8> {
    let mut out: Vec<u8> = camp(n).has.iter().filter(|h| h.0 == kind).flat_map(|h| std::iter::repeat(h.1).take(usize::from(h.2))).collect();
    out.sort_unstable_by(|a, b| b.cmp(a));
    out
}

/// The tiles a layout has taken, and which walled-off area each free tile
/// is in (tiles joined side to side without crossing a wall).
struct Board {
    used: Vec<bool>,
}

impl Board {
    fn new(walls: &[(i32, i32)]) -> Board {
        let mut used = vec![false; (GRID * GRID) as usize];
        for &(x, z) in walls {
            used[(z * GRID + x) as usize] = true;
        }
        Board { used }
    }

    /// The free spot for an `s`-tile footprint nearest the doubled centre
    /// (wx, wz), `EDGE` tiles in from the map's edge. Ties go by z, then x.
    fn nearest(&self, s: i32, wx: i32, wz: i32) -> Option<(i32, i32)> {
        (EDGE..=GRID - EDGE - s)
            .flat_map(|z| (EDGE..=GRID - EDGE - s).map(move |x| (x, z)))
            .filter(|&(x, z)| (0..s).all(|dz| (0..s).all(|dx| !self.used[((z + dz) * GRID + x + dx) as usize])))
            .min_by_key(|&(x, z)| {
                let (dx, dz) = (i64::from(2 * x + s - wx), i64::from(2 * z + s - wz));
                (dx * dx + dz * dz, z, x)
            })
    }

    /// Puts an `s`-tile footprint as near (wx, wz) as fits.
    fn place(&mut self, s: i32, wx: i32, wz: i32) -> Option<(i32, i32)> {
        let at = self.nearest(s, wx, wz)?;
        for dz in 0..s {
            for dx in 0..s {
                self.used[((at.1 + dz) * GRID + at.0 + dx) as usize] = true;
            }
        }
        Some(at)
    }
}

/// Splits `total` evenly over `n` holders, the rounding remainder to the
/// first (the Keep).
fn split(total: u32, n: usize) -> Vec<u32> {
    let n = n.max(1) as u32;
    let each = total / n;
    let mut out = vec![each; n as usize];
    out[0] += total - each * n;
    out
}

/// How many loot holders level `n` has (its Keep, Treasuries and Granaries,
/// first in its plan): the looted bitmask's width.
pub fn holders(n: usize) -> usize {
    1 + count_of(n, Kind::GoldStorage) + count_of(n, Kind::ElixirStorage)
}

/// Level `n`'s strongest wall level (0 with no walls).
pub fn wall_level(n: usize) -> u8 {
    levels_of(n, Kind::Wall).first().copied().unwrap_or(0)
}

/// The side a camp's front (its funnel, the start of a short wall) faces:
/// 0 right (+x), 90 bottom (+z), 180 left, 270 top (turns with the level).
fn front(n: usize) -> i32 {
    (n as i32 % 4) * 90
}

/// A point `r` tiles from the map's middle at `deg`, doubled.
fn polar(r: i64, deg: i32) -> (i32, i32) {
    let (c, s) = (sin_milli(deg + 90), sin_milli(deg));
    ((i64::from(2 * MID) + 2 * r * c / 1000) as i32, (i64::from(2 * MID) + 2 * r * s / 1000) as i32)
}

/// Level `n`'s wall tiles: its count of pieces drawn as squares round the
/// Keep in its style's order (`Compartments` adds arms from the inner
/// square to the next, a `Funnel` leaves a door in each square on its
/// front side). A square there aren't pieces enough to close is an arc
/// centred on the camp's front. Deterministic, in reading order.
pub fn walls_of(n: usize) -> Vec<(i32, i32)> {
    let style = CAMPAIGN[n.min(CAMPAIGN.len() - 1)].style;
    let want = count_of(n, Kind::Wall);
    let squares: &[i32] = match style {
        Style::Core => &[6, 11, 15, 18, 19],
        Style::Ring => &[10, 15, 6, 18, 19],
        Style::Spread => &[16, 11, 6, 19, 18],
        Style::Compartments => &[7, 15, 11, 18, 19],
        Style::Funnel => &[8, 13, 17, 5, 19],
        Style::AirCore => &[6, 12, 17, 19, 18],
    };
    let f = front(n);
    let mut grid = vec![false; (GRID * GRID) as usize];
    let mut have = 0;
    let lay = |line: Vec<(i32, i32)>, grid: &mut Vec<bool>, have: &mut usize| {
        for (x, z) in line {
            if *have >= want {
                return;
            }
            let i = (z * GRID + x) as usize;
            if (0..GRID).contains(&x) && (0..GRID).contains(&z) && !grid[i] {
                grid[i] = true;
                *have += 1;
            }
        }
    };
    for (k, &h) in squares.iter().enumerate() {
        let (lo, hi) = (MID - h, MID + h - 1);
        let mut line = ring(lo, lo, hi, hi);
        // A door three tiles wide in the middle of the front side.
        if style == Style::Funnel {
            line.retain(|&(x, z)| {
                let (mx, mz) = ((x - MID).abs().min((x - MID + 1).abs()), (z - MID).abs().min((z - MID + 1).abs()));
                !match f {
                    0 => x == hi && mz <= 1,
                    90 => z == hi && mx <= 1,
                    180 => x == lo && mz <= 1,
                    _ => z == lo && mx <= 1,
                }
            });
        }
        // Start at the front side's middle and work out both ways, so a
        // short square is an arc across the front.
        let mid = match f {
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
        // Compartments: arms from the first square out to the second.
        if style == Style::Compartments && k == 0 {
            let out = squares[1];
            let mut arms = Vec::new();
            for d in h..out {
                arms.extend([(MID, MID - 1 - d), (MID + d, MID), (MID - 1, MID + d), (MID - 1 - d, MID - 1)]);
            }
            lay(arms, &mut grid, &mut have);
        }
    }
    (0..GRID * GRID).filter(|&i| grid[i as usize]).map(|i| (i % GRID, i / GRID)).collect()
}

/// Level `n` (0-based) fully stocked: `campaign_plan` with nothing taken yet.
pub fn level_plan(n: usize) -> Vec<Plan> {
    campaign_plan(n, 0, 0)
}

/// Level `n`'s layout: Clash's goblin map n + 1's buildings, walls and
/// traps at their levels (`camps::CAMPS`), laid out our own way by the
/// level's `Style`; deterministic and the same for every raider, holding
/// the loot not yet taken (`taken_gold` and `taken_grain` of its total
/// are gone for good). Loot sits only in the Keep and the stores, split
/// evenly (the remainder in the Keep); a side of 2,000 or less sits only
/// in the Keep. The Keep comes first, then the stores (the loot holders),
/// the other buildings, the walls, the traps.
pub fn campaign_plan(n: usize, taken_gold: u32, taken_grain: u32) -> Vec<Plan> {
    let n = n.min(CAMPAIGN.len() - 1);
    let lv = CAMPAIGN[n];
    let style = lv.style;
    let walls = walls_of(n);
    let mut board = Board::new(&walls);
    let turn = (n as i32 * 53).rem_euclid(360);
    let mut placed: Vec<Plan> = Vec::new();
    let put = |board: &mut Board, kind: Kind, level: u8, (wx, wz): (i32, i32), placed: &mut Vec<Plan>| {
        if let Some((x, z)) = board.place(kind.size(), wx, wz) {
            placed.push(Plan { kind, level, x, z, gold: 0, elixir: 0 });
        }
    };
    put(&mut board, Kind::TownHall, camp(n).hall, (2 * MID, 2 * MID), &mut placed);
    // Rings by role, tiles out from the Keep: splash, Skyguards, other
    // defences, stores, huts and the rest. The nearest ring fills first.
    let (splash, air, point, store, hut) = match style {
        Style::Core => (4, 5, 7, 4, 14),
        Style::Ring => (4, 6, 7, 5, 16),
        Style::Spread => (8, 12, 14, 10, 17),
        Style::Compartments => (5, 9, 10, 9, 16),
        Style::Funnel => (4, 7, 9, 6, 15),
        Style::AirCore => (8, 3, 9, 6, 15),
    };
    let mage = if style == Style::AirCore { air } else { splash };
    let mut roles: Vec<(i64, &[Kind])> = vec![
        (mage, &[Kind::MageTower]),
        (splash, &[Kind::Mortar]),
        (air, &[Kind::AirDefense]),
        (point, &[Kind::Cannon, Kind::ArcherTower]),
        (store, &[Kind::GoldStorage, Kind::ElixirStorage]),
        (hut, &[Kind::GoldMine, Kind::ElixirCollector, Kind::BuilderHut]),
    ];
    roles.sort_by_key(|r| r.0);
    for (k, &(r, kinds)) in roles.iter().enumerate() {
        let all: Vec<(Kind, u8)> = kinds.iter().flat_map(|&kind| levels_of(n, kind).into_iter().map(move |l| (kind, l))).collect();
        let m = all.len().max(1) as i32;
        for (i, &(kind, level)) in all.iter().enumerate() {
            let deg = turn + k as i32 * 29 + i as i32 * 360 / m;
            put(&mut board, kind, level, polar(r, deg), &mut placed);
        }
    }
    // The Keep, then the stores (the loot holders), then the rest.
    let rank = |k: Kind| match k {
        Kind::TownHall => 0,
        Kind::GoldStorage => 1,
        Kind::ElixirStorage => 2,
        _ => 3,
    };
    placed.sort_by_key(|p| rank(p.kind));
    let mut plan = placed;
    // Loot, in the Keep and the stores.
    let stores = |k: Kind| plan.iter().filter(|p| p.kind == k).count();
    let gold_left = lv.gold.saturating_sub(taken_gold);
    let grain_left = lv.grain.saturating_sub(taken_grain);
    let golds = if lv.gold <= 2000 { split(gold_left, 1) } else { split(gold_left, 1 + stores(Kind::GoldStorage)) };
    let grains = if lv.grain <= 2000 { split(grain_left, 1) } else { split(grain_left, 1 + stores(Kind::ElixirStorage)) };
    let (mut gi, mut ei) = (1, 1);
    for p in plan.iter_mut() {
        match p.kind {
            Kind::TownHall => (p.gold, p.elixir) = (golds[0], grains[0]),
            Kind::GoldStorage => {
                p.gold = golds.get(gi).copied().unwrap_or(0);
                gi += 1;
            }
            Kind::ElixirStorage => {
                p.elixir = grains.get(ei).copied().unwrap_or(0);
                ei += 1;
            }
            _ => {}
        }
    }
    // Walls: the strongest pieces nearest the Keep.
    let mut by_near = walls.clone();
    by_near.sort_by_key(|&(x, z)| {
        let (dx, dz) = (i64::from(2 * x + 1 - 2 * MID), i64::from(2 * z + 1 - 2 * MID));
        (dx * dx + dz * dz, z, x)
    });
    let wall_levels = levels_of(n, Kind::Wall);
    let mut level_at: Vec<((i32, i32), u8)> = by_near.iter().copied().zip(wall_levels.iter().copied()).collect();
    level_at.sort_by_key(|&((x, z), _)| (z, x));
    for ((x, z), level) in level_at {
        plan.push(Plan { kind: Kind::Wall, level, x, z, gold: 0, elixir: 0 });
    }
    // Traps out on the ways in: Powder Kegs just past the first wall
    // square, Snares further out; a Funnel packs them all in its door's
    // lane, a Spread scatters them wide.
    let first = match style {
        Style::Core | Style::AirCore => 7,
        Style::Ring => 11,
        Style::Spread => 13,
        Style::Compartments => 8,
        Style::Funnel => 9,
    };
    let f = front(n);
    // Great Kegs: one beside each Hidden Tesla, the weakest Ballistas.
    let mut teslas: Vec<Plan> = plan.iter().filter(|p| p.kind == Kind::Cannon).copied().collect();
    teslas.sort_by_key(|p| (p.level, p.z, p.x));
    for (i, level) in levels_of(n, Kind::GiantBomb).into_iter().enumerate() {
        let at = teslas.get(i % teslas.len().max(1)).map_or((2 * MID, 2 * MID), |t| (2 * t.x + 3, 2 * t.z + 3));
        put(&mut board, Kind::GiantBomb, level, at, &mut plan);
    }
    for (kind, out) in [(Kind::Bomb, 2), (Kind::SpringTrap, 4)] {
        let all = levels_of(n, kind);
        let m = all.len().max(1) as i32;
        for (i, &level) in all.iter().enumerate() {
            let at = if style == Style::Funnel {
                // Down the door's lane, three abreast.
                let (along, across) = (4 + (i as i64 / 3) * 2 + out / 2, i as i32 % 3 - 1);
                let (wx, wz) = polar(along, f);
                match f {
                    0 | 180 => (wx, wz + 2 * across),
                    _ => (wx + 2 * across, wz),
                }
            } else {
                let deg = turn + 17 * out as i32 + i as i32 * 360 / m;
                polar(first + out, deg)
            };
            put(&mut board, kind, level, at, &mut plan);
        }
    }
    plan
}

/// The wall tiles of a ring (x0, z0)-(x1, z1), clockwise from its corner.
pub fn ring(x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    for x in x0..x1 {
        out.push((x, z0));
    }
    for z in z0..z1 {
        out.push((x1, z));
    }
    for x in (x0 + 1..=x1).rev() {
        out.push((x, z1));
    }
    for z in (z0 + 1..=z1).rev() {
        out.push((x0, z));
    }
    out
}

/// Clash's building hit points by level (from 1).
const KEEP_HP: [i32; 8] = [400, 800, 1600, 2000, 2400, 2800, 3300, 3900];
const MINE_HP: [i32; 12] = [75, 150, 300, 400, 500, 550, 600, 660, 720, 780, 860, 960];
const STORE_HP: [i32; 11] = [150, 300, 450, 600, 800, 1000, 1250, 1500, 1700, 1900, 2100];
const BARRACKS_HP: [i32; 10] = [100, 200, 250, 300, 360, 420, 500, 575, 650, 730];
const CAMP_HP: [i32; 6] = [100, 150, 200, 250, 300, 330];
const CANNON_HP: [i32; 10] = [300, 360, 420, 500, 600, 660, 730, 800, 880, 960];
const TOWER_HP: [i32; 10] = [380, 420, 460, 500, 540, 580, 630, 690, 750, 810];
/// Mortar = Trebuchet: hit points and damage per hit (tenths), by level.
const MORTAR_HP: [i32; 6] = [400, 450, 500, 550, 600, 650];
const MORTAR_HIT: [i32; 6] = [200, 250, 300, 350, 450, 550];
/// Clash's Air Defense = the Skyguard (CLASH-NUMBERS-COMBAT.md 3.3): hit
/// points, and damage per shot in tenths (a shot a second, air only).
const AIR_HP: [i32; 6] = [800, 850, 900, 950, 1000, 1050];
const AIR_SHOT: [i32; 6] = [800, 1100, 1400, 1600, 1900, 2300];
/// Clash's Wizard Tower = the Mage Tower (CLASH-NUMBERS-COMBAT.md 3.3,
/// rev 2026-11-21): hit points, and damage per shot in tenths (14.3 ...),
/// a shot every 1.3 s that hurts every troop, ground or air, within 1 tile.
const MAGE_HP: [i32; 6] = [620, 650, 680, 730, 840, 960];
const MAGE_SHOT: [i32; 6] = [143, 169, 208, 260, 312, 416];
pub const MAGE_SPLASH: i64 = 1000;
pub const MAGE_RANGE: i64 = 7 * MILLI;
/// 1.3 s between shots.
pub const MAGE_EVERY: u32 = TPS * 13 / 10;
/// The Trebuchet can't hit inside 4 tiles, reaches 11, fires every 5 s,
/// and its stone hurts every ground troop within 1.5 tiles of where it lands.
pub const MORTAR_MIN: i64 = 4 * MILLI;
pub const MORTAR_SPLASH: i64 = 1500;
/// Traps (COMBAT section 4), damage in whole units by level; radii in milli-tiles.
const BOMB_HIT: [i32; 5] = [20, 24, 29, 35, 42];
const GIANT_HIT: [i32; 3] = [175, 200, 225];
const GIANT_RADIUS: [i64; 3] = [3000, 3500, 3500];
const SPRING_CAPACITY: [u32; 3] = [10, 12, 14];
const SPRING_HIT: [i32; 3] = [0, 250, 300];
/// Clash's Air Bomb = the Sky Keg (CLASH-NUMBERS-COMBAT.md 4, Air_Bomb rev
/// 2026-11-30): damage per level; it goes off when a flyer comes within 4
/// tiles and hurts every flyer within 3.
const AIRBOMB_HIT: [i32; 3] = [100, 120, 144];
pub const AIRBOMB_TRIGGER: i64 = 4000;
pub const AIRBOMB_RADIUS: i64 = 3000;
/// Clash's Lightning Spell = the Thunderbolt (CLASH-NUMBERS-COMBAT.md 2,
/// Lightning_Spell/Home_Village rev 2026-11-25): its damage per level,
/// whole units, dealt as `BOLTS` equal bolts (Clash's classic Lightning
/// struck 6 times 0.4 s apart: Pocket Gamer, 2014), each hurting every
/// building within 2 tiles of the spot. Walls and hidden traps take none.
const LIGHTNING_HIT: [i32; 5] = [150, 180, 210, 240, 270];
pub const BOLTS: u32 = 6;
pub const BOLT_EVERY: u32 = TPS * 4 / 10;
pub const LIGHTNING_RADIUS: i64 = 2000;
/// Clash's Lightning stuns each defence it hits for 0.1 s: 3 ticks at
/// `TPS` 30 (the strike's own tick and the two after it).
pub const STUN_TICKS: u32 = TPS / 10;

/// One Thunderbolt bolt's damage in tenths at spell `level` (a sixth of
/// Clash's per-spell damage: 25, 30, 35, 40, 45).
pub fn bolt_hit(level: u8) -> i32 {
    HP * at_level(&LIGHTNING_HIT, level) / BOLTS as i32
}
/// Clash's Wall hit points by level (CLASH-NUMBERS-COMBAT.md section 5).
pub const WALL_HP: [i32; 8] = [100, 200, 400, 800, 1200, 1800, 2400, 3000];
/// A ground troop goes round walls when the way round is at most this many
/// tiles longer than breaking through (Clash: "about 15-20 tiles more").
pub const WALL_DETOUR: u32 = 16;
/// Damage per shot in tenths, by level.
const CANNON_SHOT: [i32; 10] = [56, 80, 104, 136, 184, 240, 320, 384, 448, 512];
const TOWER_SHOT: [i32; 10] = [55, 75, 95, 125, 150, 175, 210, 240, 280, 315];
/// Troops by level 1-5 (researched in the Scholar's Hall; camps' raiders
/// and tests may pick any level): hit points and damage per hit, whole units.
const SPEAR_HP: [i32; 5] = [45, 54, 65, 85, 105];
const SPEAR_HIT: [i32; 5] = [9, 12, 15, 18, 23];
const BOW_HP: [i32; 5] = [22, 26, 29, 33, 40];
const BOW_HIT: [i32; 5] = [8, 10, 13, 16, 20];
const LANCE_HP: [i32; 5] = [400, 500, 600, 700, 900];
const LANCE_HIT: [i32; 5] = [24, 30, 40, 48, 62];
/// Clash's Goblin (CLASH-NUMBERS-COMBAT.md 1.4, rev 2026-11-16): hit points
/// and damage per hit (a hit a second); twice that on resource buildings.
const LOOT_HP: [i32; 5] = [25, 30, 36, 50, 65];
const LOOT_HIT: [i32; 5] = [11, 14, 19, 24, 32];
/// How much harder the Cutpurse hits a resource building (Clash's Goblin: 2x).
pub const LOOTER_BONUS: i32 = 2;
/// Clash's Wall Breaker (CLASH-NUMBERS-COMBAT.md 1.4, rev 2026-11-21): hit
/// points, its blast's damage on contact and when shot down first.
const SAP_HP: [i32; 5] = [20, 24, 29, 35, 53];
const SAP_HIT: [i32; 5] = [10, 20, 25, 30, 43];
const SAP_DEATH: [i32; 5] = [6, 9, 13, 16, 23];
/// How much harder the Sapper's blast hits a wall (Wall Breaker: 40x,
/// "Damage vs. Walls" = 40 x "Damage" in its table).
pub const SAPPER_WALL_BONUS: i32 = 40;
/// The Sapper's blast radius (Wall Breaker: splash, 2 tiles), milli-tiles.
pub const SAPPER_SPLASH: i64 = 2000;
/// Clash's Balloon (CLASH-NUMBERS-COMBAT.md 1.4, rev 2026-11-16): hit
/// points, damage per bomb (one every 3 s) and its bomb when shot down.
const BALLOON_HP: [i32; 5] = [150, 180, 216, 280, 390];
const BALLOON_HIT: [i32; 5] = [75, 96, 144, 216, 324];
const BALLOON_DEATH: [i32; 5] = [25, 32, 48, 72, 108];
/// The Balloonist's bombs splash 1.2 tiles (Balloon: ground only, so
/// buildings and walls, never troops), milli-tiles.
pub const BALLOON_SPLASH: i64 = 1200;
/// Clash's Wizard (CLASH-NUMBERS-COMBAT.md 1.4, rev 2026-11-16): hit points
/// (whole units) and damage per fireball in TENTHS (75, 105, 135, 187.5,
/// 255), a fireball every 1.5 s, 3 tiles' reach, 2 tiles a second.
const WIZ_HP: [i32; 5] = [75, 90, 108, 135, 165];
const WIZ_HIT: [i32; 5] = [750, 1050, 1350, 1875, 2550];
/// The Wizard's fireball splashes 0.3 tiles round where it lands (Clash:
/// splash 0.3 tiles), buildings and walls.
pub const WIZARD_SPLASH: i64 = 300;

/// The Balloonist's bomb (tenths) as it falls (Balloon's "Damage Upon Death").
pub fn balloon_death_hit(level: u8) -> i32 {
    at_level(&BALLOON_DEATH, level) * HP
}

/// The Sapper's blast damage (tenths) when it is shot down before it
/// reaches a wall (Wall Breaker's "Damage when destroyed"; 40x on walls too).
pub fn sapper_death_hit(level: u8) -> i32 {
    at_level(&SAP_DEATH, level) * HP
}

fn at_level<const N: usize>(table: &[i32; N], level: u8) -> i32 {
    table[usize::from(level.clamp(1, N as u8)) - 1]
}

/// Hit points (in tenths) a building of `kind` starts a battle with at `level`.
pub fn building_hp(kind: Kind, level: u8) -> i32 {
    HP * match kind {
        Kind::TownHall => at_level(&KEEP_HP, level),
        Kind::GoldMine | Kind::ElixirCollector => at_level(&MINE_HP, level),
        Kind::GoldStorage | Kind::ElixirStorage => at_level(&STORE_HP, level),
        Kind::Barracks => at_level(&BARRACKS_HP, level),
        Kind::ArmyCamp => at_level(&CAMP_HP, level),
        Kind::BuilderHut => 250,
        Kind::Cannon => at_level(&CANNON_HP, level),
        Kind::ArcherTower => at_level(&TOWER_HP, level),
        Kind::Wall => at_level(&WALL_HP, level),
        Kind::Mortar => at_level(&MORTAR_HP, level),
        Kind::AirDefense => at_level(&AIR_HP, level),
        Kind::MageTower => at_level(&MAGE_HP, level),
        // A trap has no hit points: "alive" means armed and still hidden.
        Kind::Bomb | Kind::SpringTrap | Kind::GiantBomb | Kind::AirBomb => 1,
        // Clash's Spell Factory: 425, 470, 520.
        Kind::Chapel => at_level(&[425, 470, 520], level),
        // Clash's Laboratory: 500 to 750.
        Kind::Lab => at_level(&[500, 550, 600, 650, 700, 750], level),
        // Dark stone round the perch (like Clash's hero altars, sturdier).
        Kind::Roost => 900,
    }
}

/// A trap's (trigger radius, damage radius, damage in tenths, spring
/// capacity in housing) at `level`, from its centre, in milli-tiles. A
/// Snare's damage radius is 0: it flings rather than blasts (its damage,
/// from level 2, hits the troops too big to fling).
pub fn trap(kind: Kind, level: u8) -> Option<(i64, i64, i32, u32)> {
    match kind {
        Kind::Bomb => Some((1500, 3000, HP * at_level(&BOMB_HIT, level), 0)),
        Kind::GiantBomb => {
            let r = GIANT_RADIUS[usize::from(level.clamp(1, 3)) - 1];
            Some((2000, r, HP * at_level(&GIANT_HIT, level), 0))
        }
        Kind::SpringTrap => {
            let cap = SPRING_CAPACITY[usize::from(level.clamp(1, 3)) - 1];
            Some((1000, 0, HP * at_level(&SPRING_HIT, level), cap))
        }
        Kind::AirBomb => Some((AIRBOMB_TRIGGER, AIRBOMB_RADIUS, HP * at_level(&AIRBOMB_HIT, level), 0)),
        _ => None,
    }
}

/// A defence's minimum range and splash radius (milli-tiles; 0 for none).
pub fn reach(kind: Kind) -> (i64, i64) {
    match kind {
        Kind::Mortar => (MORTAR_MIN, MORTAR_SPLASH),
        Kind::MageTower => (0, MAGE_SPLASH),
        _ => (0, 0),
    }
}

/// A defense's (range from its centre in milli-tiles, damage per shot in
/// tenths, ticks between shots): Clash's Cannon 9 tiles every 0.8 s,
/// Archer Tower 10 tiles every 0.5 s and Mortar 11 tiles every 5 s (blind
/// inside 4, splash: `reach`), Air Defense 10 tiles every 1 s, Wizard
/// Tower 7 tiles every 1.3 s (splash 1 tile, at once: `reach`). Who each
/// can hit: `Kind::hits_air`, `Kind::hits_ground`.
pub fn defense(kind: Kind, level: u8) -> Option<(i64, i32, u32)> {
    match kind {
        Kind::Cannon => Some((9 * MILLI, at_level(&CANNON_SHOT, level), TPS * 8 / 10)),
        Kind::ArcherTower => Some((10 * MILLI, at_level(&TOWER_SHOT, level), TPS / 2)),
        Kind::Mortar => Some((11 * MILLI, at_level(&MORTAR_HIT, level), 5 * TPS)),
        Kind::AirDefense => Some((10 * MILLI, at_level(&AIR_SHOT, level), TPS)),
        Kind::MageTower => Some((MAGE_RANGE, at_level(&MAGE_SHOT, level), MAGE_EVERY)),
        _ => None,
    }
}

/// How many ticks a Trebuchet's stone flies over `dist` milli-tiles: half a
/// second plus a tenth of a second a tile (ours; Clash's flight time isn't in
/// the numbers file). Troops that walk on in that time can be missed.
pub fn lob_ticks(dist: i64) -> u32 {
    TPS / 2 + (dist * i64::from(TPS) / (10 * MILLI)) as u32
}

/// A troop's (hit points, damage per hit, ticks between hits, milli-tiles per tick, reach in milli-tiles) at level 1.
pub fn stats(t: Troop) -> (i32, i32, u32, i64, i64) {
    troop_stats(t, 1)
}

/// A troop's stats at troop `level` (Clash's tables; hit points and damage
/// in tenths). Speed: Barbarian 2.2, Archer 3.0, Giant 1.5, Goblin 4.0
/// tiles a second; range 0.4, 3.5, 1 and 0.4 tile; a hit every 1, 1, 2 and
/// 1 seconds (CLASH-NUMBERS-COMBAT.md 1.1).
pub fn troop_stats(t: Troop, level: u8) -> (i32, i32, u32, i64, i64) {
    let (hp, damage, every, per_sec, reach) = match t {
        Troop::Fighter => (at_level(&SPEAR_HP, level), at_level(&SPEAR_HIT, level), TPS, 2200, 400),
        Troop::Archer => (at_level(&BOW_HP, level), at_level(&BOW_HIT, level), TPS, 3000, 3500),
        Troop::Brute => (at_level(&LANCE_HP, level), at_level(&LANCE_HIT, level), 2 * TPS, 1500, 1000),
        Troop::Looter => (at_level(&LOOT_HP, level), at_level(&LOOT_HIT, level), TPS, 4000, 400),
        // Wall Breaker: 3 tiles a second (24 in-game), 1 tile reach.
        Troop::Sapper => (at_level(&SAP_HP, level), at_level(&SAP_HIT, level), TPS, 3000, 1000),
        // Balloon: 1.25 tiles a second (10 in-game), a bomb every 3 s, 0.5 tile reach.
        Troop::Balloon => (at_level(&BALLOON_HP, level), at_level(&BALLOON_HIT, level), 3 * TPS, 1250, 500),
        // Wizard: 2 tiles a second (16 in-game), a fireball every 1.5 s, 3
        // tiles' reach; its damage table is in tenths already.
        Troop::Wizard => (at_level(&WIZ_HP, level), at_level(&WIZ_HIT, level), TPS * 3 / 2, 2000, 3000),
    };
    let damage = if t == Troop::Wizard { damage } else { damage * HP };
    (hp * HP, damage, every, per_sec / i64::from(TPS), reach)
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Target {
    pub kind: Kind,
    pub level: u8,
    pub x: i32,
    pub z: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: u32,
    pub elixir: u32,
    /// Looted on an earlier raid: gives nothing this time.
    pub spent: bool,
    /// Loot already paid out in this battle: a holder pays its share as it
    /// is damaged (Clash), in proportion to the hit points it has lost.
    pub paid_gold: u32,
    pub paid_elixir: u32,
    pub cooldown: u32,
    /// The troop (unit index + 1; 0 = none) a defense keeps shooting until it
    /// dies or walks out of range.
    pub aim: u32,
    /// A Thunderbolt stunned it: a defence holds fire through this battle
    /// tick (Clash's 0.1 s Lightning stun, `STUN_TICKS`).
    pub stunned_until: u32,
}

impl Target {
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    /// An armed trap: the attacker can't see it until it fires.
    pub fn hidden(&self) -> bool {
        self.kind.is_trap() && self.alive()
    }
    /// The footprint's centre in milli-tiles.
    pub fn centre(&self) -> (i64, i64) {
        let half = i64::from(self.kind.size()) * MILLI / 2;
        (i64::from(self.x) * MILLI + half, i64::from(self.z) * MILLI + half)
    }
    /// Half the footprint, in milli-tiles: troops reach the edge, not the middle.
    pub fn half(&self) -> i64 {
        i64::from(self.kind.size()) * MILLI / 2
    }
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Unit {
    pub troop: Troop,
    pub x: i64,
    pub z: i64,
    pub hp: i32,
    /// Index into the battle's targets.
    pub target: Option<u32>,
    pub cooldown: u32,
    /// The wall (target index) it is breaking through: it keeps at it until
    /// the wall falls (Clash), then goes on to `target`.
    pub wall: Option<u32>,
    /// The battle tick a Snare flung it off the map (0: never); drawing only.
    pub flung: u32,
    /// A Sapper that has blown up (on contact, or as it fell), or a
    /// Balloonist that dropped its last bomb as it fell: once only.
    pub blew: bool,
    /// A hero (its `heroes::HEROES` index + 1; 0: a troop) at `hero_level`.
    /// A hero's `troop` is the Footman (it goes for any building).
    pub hero: u8,
    pub hero_level: u8,
    /// Its ability was used (once a battle).
    pub ability_used: bool,
}

impl Unit {
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
}

/// A ranged hit landed this tick, for drawing only (an arrow or a cannonball
/// flying from `from` to `to`, in milli-tiles). Nothing reads it back: hits
/// and their timing are decided in `step` exactly as without it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Shot {
    pub from_x: i64,
    pub from_z: i64,
    pub to_x: i64,
    pub to_z: i64,
    /// A cannonball (heavy, slow) rather than an arrow.
    pub ball: bool,
    /// A Trebuchet's stone: lobbed high, landing `ticks` later (its damage
    /// lands then, `Battle::shells`).
    pub lob: bool,
    pub ticks: u32,
    /// At a flying troop (drawing: the arrow climbs to it).
    pub air: bool,
    /// Magic, for drawing: 1 a Mage Tower's bolt, 2 a Wizard's fireball.
    pub magic: u8,
}

/// A Trebuchet stone in the air: it lands on (x, z) at battle tick `land`
/// and hurts every troop within `splash` of there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Shell {
    pub x: i64,
    pub z: i64,
    pub land: u32,
    pub damage: i32,
    pub splash: i64,
}

/// A blast this tick, for drawing only: a stone landing or a trap firing,
/// at (x, z) milli-tiles with its radius.
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Blast {
    pub kind: Kind,
    pub x: i64,
    pub z: i64,
    pub radius: i64,
}

/// A Thunderbolt bolt waiting to strike (x, z) at battle tick `land` for
/// `damage` tenths (Keep 2-5 pack piece 5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Bolt {
    pub x: i64,
    pub z: i64,
    pub land: u32,
    pub damage: i32,
}

/// Reach beyond which a troop's hit is a shot, not a swing (milli-tiles).
pub const MELEE_REACH: i64 = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Time,
    Wiped,
    Destroyed,
    Surrender,
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Battle {
    pub camp: u32,
    pub targets: Vec<Target>,
    pub units: Vec<Unit>,
    pub tick: u32,
    /// Troops still to drop, per `TROOPS` index.
    pub reserve: Vec<u32>,
    pub gold: u32,
    pub elixir: u32,
    pub over: bool,
    pub deployed: u32,
    /// The attacker's troop levels, per `TROOPS` index (researched in the
    /// Scholar's Hall); missing or 0 counts as 1.
    pub troop_levels: Vec<u8>,
    /// Ranged hits of the last tick, for drawing (cleared every step).
    pub shots: Vec<Shot>,
    /// Ticks spent scouting before the first drop (up to `SCOUT_TICKS`).
    pub scout: u32,
    /// Trebuchet stones still in the air.
    pub shells: Vec<Shell>,
    /// Stones landing and traps firing this tick, for drawing (cleared every step).
    pub blasts: Vec<Blast>,
    /// A single-player level (Clash): no scouting, no clock; it ends at
    /// 100%, when every troop is down, or on End Battle.
    pub untimed: bool,
    /// Spells still to cast, per `SPELLS` index, and their levels.
    pub spells: Vec<u32>,
    pub spell_levels: Vec<u8>,
    /// Spells cast so far, and their bolts still to strike.
    pub cast: u32,
    pub bolts: Vec<Bolt>,
    /// Heroes still to drop, their levels per `heroes::HEROES` index (0: none or dropped).
    pub heroes: Vec<u8>,
    /// Each target's way in, kept between ticks while the standing walls
    /// stay the same: a speed-up only (never saved, hashed or compared).
    #[data(skip)]
    paths: PathCache,
}

/// `way_in` fields kept between ticks. A field depends only on the standing
/// walls and its target's footprint, so it is reused while both are what it
/// was worked out for and thrown away when a wall falls: the same numbers
/// `way_in` gives, without the full-map search every tick. Not game state:
/// every `PathCache` equals every other, and a clone starts empty.
#[derive(Default)]
pub struct PathCache {
    /// The wall grid (`Battle::wall_grid`) every kept field was worked out on.
    walls: Vec<u32>,
    /// Per target index: its footprint (x, z, size) and field.
    fields: Vec<Option<(i32, i32, i32, Vec<u32>)>>,
    /// Never keep anything (tests compare against working it all out).
    off: bool,
}

impl PathCache {
    /// Start a tick on `walls`: keep the fields when they match, else drop them.
    /// Switched off, nothing outlives the tick (as before the cache).
    fn sync(&mut self, walls: &[u32]) {
        if self.off || self.walls != walls {
            self.walls.clear();
            self.walls.extend_from_slice(walls);
            self.fields.clear();
        }
    }

    /// `way_in(walls, target)` for target index `ti`, where `walls` is the
    /// grid last `sync`ed (the caller's promise): the kept field when the
    /// footprint matches, else worked out and kept.
    fn field(&mut self, ti: usize, target: &Target) -> &[u32] {
        let key = (target.x, target.z, target.kind.size());
        if self.fields.len() <= ti {
            self.fields.resize_with(ti + 1, || None);
        }
        let kept = matches!(&self.fields[ti], Some((x, z, s, _)) if (*x, *z, *s) == key);
        if !kept {
            self.fields[ti] = Some((key.0, key.1, key.2, way_in(&self.walls, target)));
        }
        match &self.fields[ti] {
            Some((_, _, _, f)) => f,
            None => unreachable!("kept above"),
        }
    }
}

impl Clone for PathCache {
    fn clone(&self) -> Self {
        PathCache { off: self.off, ..PathCache::default() }
    }
}

impl PartialEq for PathCache {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl std::fmt::Debug for PathCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PathCache")
    }
}

/// Distance squared, in milli-tiles squared.
fn d2(ax: i64, az: i64, bx: i64, bz: i64) -> i64 {
    (ax - bx) * (ax - bx) + (az - bz) * (az - bz)
}

impl Battle {
    /// A battle on single-player level `camp` (0-based), fully stocked,
    /// with `reserve` troops to drop. `looted` marks loot holders (the
    /// plan's first `holders(camp)`) as spent.
    pub fn new(camp: usize, reserve: Vec<u32>, looted: u32) -> Battle {
        Battle::camp(camp, 1, 1, reserve, looted)
    }

    /// A raid on level `camp` with every troop at `troop_level`. The level
    /// is the same for every raider (`_keep` is not read: Clash's goblin
    /// levels don't scale).
    pub fn camp(camp: usize, _keep: u8, troop_level: u8, reserve: Vec<u32>, looted: u32) -> Battle {
        let plan = level_plan(camp);
        Battle::level_on(camp, &plan, vec![troop_level; TROOPS.len()], reserve, looted)
    }

    /// A raid on level `camp` with `taken` (gold, grain) of its loot gone
    /// for good, troops at `levels` (per `TROOPS` index: researched).
    pub fn level(camp: usize, taken: (u32, u32), levels: Vec<u8>, reserve: Vec<u32>) -> Battle {
        let plan = campaign_plan(camp, taken.0, taken.1);
        Battle::level_on(camp, &plan, levels, reserve, 0)
    }

    fn level_on(camp: usize, plan: &[Plan], levels: Vec<u8>, reserve: Vec<u32>, looted: u32) -> Battle {
        let camp = camp.min(CAMPAIGN.len() - 1) as u32;
        Battle { camp, troop_levels: levels, untimed: true, ..Battle::on(plan, reserve, looted) }
    }

    /// The same battle with `spells` to cast (per `SPELLS` index) at `levels`.
    pub fn with_spells(mut self, spells: Vec<u32>, levels: Vec<u8>) -> Battle {
        self.spells = spells;
        self.spell_levels = levels;
        self
    }

    /// The same battle with heroes to drop (levels per `HEROES` index; 0: none).
    pub fn with_heroes(mut self, heroes: Vec<u8>) -> Battle {
        self.heroes = heroes;
        self
    }

    /// Why hero `h` can't be dropped on (x, z): none, already dropped, or
    /// where a troop couldn't go.
    pub fn can_deploy_hero(&self, h: Hero, x: i32, z: i32) -> Result<(), String> {
        if self.heroes.get(h.index()).copied().unwrap_or(0) == 0 {
            return Err(format!("No {} in this battle", h.name()));
        }
        // The same ground rules as a troop (it walks like a Footman).
        let mut probe = self.clone();
        probe.reserve = vec![1; TROOPS.len()];
        probe.can_deploy(Troop::Fighter, x, z)
    }

    /// Drops hero `h` on tile (x, z) (once a battle).
    pub fn deploy_hero(&mut self, h: Hero, x: i32, z: i32) -> Result<(), String> {
        self.can_deploy_hero(h, x, z)?;
        let level = self.heroes[h.index()];
        self.heroes[h.index()] = 0;
        let (hp, ..) = h.stats(level);
        self.units.push(Unit {
            troop: Troop::Fighter,
            x: i64::from(x) * MILLI + MILLI / 2,
            z: i64::from(z) * MILLI + MILLI / 2,
            hp,
            hero: h.index() as u8 + 1,
            hero_level: level,
            ..Unit::default()
        });
        self.deployed += 1;
        Ok(())
    }

    /// The unit index of hero `h` in this battle, if dropped.
    pub fn hero_unit(&self, h: Hero) -> Option<usize> {
        self.units.iter().position(|u| u.hero == h.index() as u8 + 1)
    }

    /// Why hero `h`'s ability can't be used now.
    pub fn can_use_ability(&self, h: Hero) -> Result<usize, String> {
        if self.over {
            return Err("The battle is over".into());
        }
        let Some(i) = self.hero_unit(h) else { return Err(format!("Drop the {} first", h.name())) };
        let u = &self.units[i];
        if !u.alive() {
            return Err(format!("The {} is down", h.name()));
        }
        if u.ability_used {
            return Err(format!("{} is used up", h.ability().0));
        }
        Ok(i)
    }

    /// Hero `h`'s ability. Dragonfire: every standing building (not a wall,
    /// not a hidden trap) whose centre is within `DRAGONFIRE_REACH` (plus
    /// its half size) of the knight and inside a 90-degree cone towards his
    /// target (all round him when he has none) takes the dragon's fire.
    /// Returns how many buildings it hit.
    pub fn use_ability(&mut self, h: Hero) -> Result<u32, String> {
        let i = self.can_use_ability(h)?;
        self.units[i].ability_used = true;
        let (hx, hz, level) = (self.units[i].x, self.units[i].z, self.units[i].hero_level);
        let facing = self.units[i].target.map(|t| self.targets[t as usize].centre()).map(|(cx, cz)| (cx - hx, cz - hz));
        let damage = h.ability_damage(level);
        let mut hit = 0;
        for ti in 0..self.targets.len() {
            let t = &self.targets[ti];
            if !t.alive() || !t.kind.scores() {
                continue;
            }
            let (cx, cz) = t.centre();
            let (vx, vz) = (cx - hx, cz - hz);
            let reach = DRAGONFIRE_REACH + t.half();
            if vx * vx + vz * vz > reach * reach {
                continue;
            }
            // In the cone: within 45 degrees of facing (dot >= |v||f| cos 45).
            if let Some((fx, fz)) = facing.filter(|&(fx, fz)| fx != 0 || fz != 0) {
                let dot = vx * fx + vz * fz;
                let (v2, f2) = (vx * vx + vz * vz, fx * fx + fz * fz);
                // Milli-tile squares: scale down so the products fit in i64.
                if v2 > 0 && (dot <= 0 || 2 * (dot / 1000) * (dot / 1000) < (v2 / 1000) * (f2 / 1000)) {
                    continue;
                }
            }
            self.shots.push(Shot { from_x: hx, from_z: hz, to_x: cx, to_z: cz, magic: 2, ..Shot::default() });
            self.hurt(ti, damage);
            hit += 1;
        }
        Ok(hit)
    }

    /// A unit's battle stats: a hero's from its kind and level, a troop's from its researched level.
    fn unit_stats(&self, u: &Unit) -> (i32, i32, u32, i64, i64) {
        match u.hero.checked_sub(1).and_then(|i| HEROES.get(i as usize)) {
            Some(h) => h.stats(u.hero_level),
            None => troop_stats(u.troop, self.level_of(u.troop)),
        }
    }

    /// The same battle working every way in out afresh each tick, keeping
    /// nothing between ticks (tests: the cache must change no result).
    pub fn uncached(mut self) -> Battle {
        self.paths.off = true;
        self
    }

    /// The level spell `s` is cast at in this battle.
    pub fn spell_level_of(&self, s: Spell) -> u8 {
        self.spell_levels.get(s.index()).copied().unwrap_or(1).max(1)
    }

    /// Why spell `s` can't be cast on (x, z): over, off the map, none left.
    /// A spell may land anywhere on the battlefield, buildings and all, the
    /// drop strip too (Clash).
    pub fn can_cast(&self, s: Spell, x: i32, z: i32) -> Result<(), String> {
        if self.over {
            return Err("The battle is over".into());
        }
        if !on_field(x, z) {
            return Err("Off the map".into());
        }
        if self.spells.get(s.index()).copied().unwrap_or(0) == 0 {
            return Err(format!("No {} left", s.plural()));
        }
        Ok(())
    }

    /// Casts spell `s` on the middle of tile (x, z): a Thunderbolt's six
    /// bolts strike there 0.4 s apart, the first on the next tick.
    pub fn cast(&mut self, s: Spell, x: i32, z: i32) -> Result<(), String> {
        self.can_cast(s, x, z)?;
        self.spells[s.index()] -= 1;
        let (cx, cz) = (i64::from(x) * MILLI + MILLI / 2, i64::from(z) * MILLI + MILLI / 2);
        let damage = bolt_hit(self.spell_level_of(s));
        for i in 0..BOLTS {
            self.bolts.push(Bolt { x: cx, z: cz, land: self.tick + 1 + i * BOLT_EVERY, damage });
        }
        self.cast += 1;
        Ok(())
    }

    /// Bolts due this tick strike: every standing building (not a wall,
    /// not a hidden trap) whose footprint is within 2 tiles takes the bolt.
    fn strike(&mut self) {
        let tick = self.tick;
        let due: Vec<Bolt> = self.bolts.iter().copied().filter(|b| b.land <= tick).collect();
        self.bolts.retain(|b| b.land > tick);
        for b in due {
            for ti in 0..self.targets.len() {
                let t = &self.targets[ti];
                if !t.alive() || !t.kind.scores() {
                    continue;
                }
                let (x0, z0) = (i64::from(t.x) * MILLI, i64::from(t.z) * MILLI);
                let size = i64::from(t.kind.size()) * MILLI;
                let dx = (x0 - b.x).max(b.x - (x0 + size)).max(0);
                let dz = (z0 - b.z).max(b.z - (z0 + size)).max(0);
                if dx * dx + dz * dz <= LIGHTNING_RADIUS * LIGHTNING_RADIUS {
                    if t.kind.is_defense() {
                        self.targets[ti].stunned_until = tick + STUN_TICKS - 1;
                    }
                    self.hurt(ti, b.damage);
                }
            }
            // Drawing: a bolt from the sky onto the spot.
            self.shots.push(Shot { from_x: b.x, from_z: b.z, to_x: b.x, to_z: b.z, magic: 3, ..Shot::default() });
        }
    }

    /// The level troop `t` fights at in this battle.
    pub fn level_of(&self, t: Troop) -> u8 {
        self.troop_levels.get(t.index()).copied().unwrap_or(1).max(1)
    }

    /// A battle against any layout (a campaign camp or a player's village).
    pub fn on(plan: &[Plan], reserve: Vec<u32>, looted: u32) -> Battle {
        let targets = plan
            .iter()
            .enumerate()
            .map(|(i, b)| {
                let hp = building_hp(b.kind, b.level);
                Target {
                    kind: b.kind,
                    level: b.level,
                    x: b.x,
                    z: b.z,
                    hp,
                    max_hp: hp,
                    gold: b.gold,
                    elixir: b.elixir,
                    spent: i < 32 && looted & (1 << i) != 0,
                    cooldown: 0,
                    aim: 0,
                    paid_gold: 0,
                    paid_elixir: 0,
                    stunned_until: 0,
                }
            })
            .collect();
        Battle { targets, reserve, troop_levels: vec![1; TROOPS.len()], ..Battle::default() }
    }

    /// Still scouting: nothing dropped and the 30 s not run out (never on
    /// a single-player level).
    pub fn scouting(&self) -> bool {
        !self.untimed && self.deployed == 0 && self.cast == 0 && self.scout < SCOUT_TICKS
    }
    /// Ticks left on the clock shown: scouting time first, then the battle's.
    pub fn ticks_left(&self) -> u32 {
        if self.scouting() {
            SCOUT_TICKS - self.scout
        } else {
            BATTLE_TICKS.saturating_sub(self.tick)
        }
    }
    /// Buildings destroyed (walls never count, as in Clash).
    pub fn destroyed(&self) -> usize {
        self.targets.iter().filter(|t| t.kind.scores() && !t.alive()).count()
    }
    /// Buildings to destroy (walls and traps aside).
    pub fn buildings(&self) -> usize {
        self.targets.iter().filter(|t| t.kind.scores()).count()
    }
    /// Plan indexes of the traps that fired (for the defender's re-arm).
    pub fn sprung(&self) -> Vec<usize> {
        self.targets.iter().enumerate().filter(|(_, t)| t.kind.is_trap() && !t.alive()).map(|(i, _)| i).collect()
    }
    /// Destruction, 0 to 100, by buildings destroyed (the Town Hall counts,
    /// walls don't), rounded up like Clash.
    pub fn percent(&self) -> u32 {
        (self.destroyed() * 100).div_ceil(self.buildings().max(1)) as u32
    }
    pub fn town_hall_down(&self) -> bool {
        self.targets.iter().any(|t| t.kind == Kind::TownHall && !t.alive())
    }
    pub fn stars(&self) -> u8 {
        let pct = self.percent();
        let all = self.destroyed() == self.buildings();
        u8::from(pct >= 50) + u8::from(self.town_hall_down()) + u8::from(all)
    }
    /// Buildings looted in this battle, as a bitmask by plan index.
    pub fn looted_now(&self) -> u32 {
        self.targets
            .iter()
            .enumerate()
            .filter(|(i, t)| *i < 32 && t.kind.scores() && !t.alive() && !t.spent)
            .fold(0, |m, (i, _)| m | (1 << i))
    }

    /// Why a troop can't be dropped on tile (x, z): off the battlefield (the
    /// plot and the `STRIP` round it) or inside the red border (`blocks_drop`:
    /// a building's or standing wall's footprint and the tile round it).
    pub fn can_deploy(&self, t: Troop, x: i32, z: i32) -> Result<(), String> {
        if self.over {
            return Err("The battle is over".into());
        }
        if !on_field(x, z) {
            return Err("Off the map".into());
        }
        if self.reserve.get(t.index()).copied().unwrap_or(0) == 0 {
            return Err(format!("No {} left", t.plural()));
        }
        if self.targets.iter().any(|b| blocks_drop(b, x, z)) {
            return Err("Too close: drop outside the red border".into());
        }
        Ok(())
    }

    /// Drops one troop on tile (x, z). Each drop lands a little apart from
    /// the last so a crowd doesn't walk as one blob.
    pub fn deploy(&mut self, t: Troop, x: i32, z: i32) -> Result<(), String> {
        self.can_deploy(t, x, z)?;
        self.reserve[t.index()] -= 1;
        let n = i64::from(self.deployed);
        let (dx, dz) = ((n % 5 - 2) * 150, (n / 5 % 5 - 2) * 150);
        let (hp, ..) = troop_stats(t, self.level_of(t));
        self.units.push(Unit {
            troop: t,
            x: i64::from(x) * MILLI + MILLI / 2 + dx,
            z: i64::from(z) * MILLI + MILLI / 2 + dz,
            hp,
            target: None,
            cooldown: 0,
            wall: None,
            flung: 0,
            blew: false,
            ..Unit::default()
        });
        self.deployed += 1;
        Ok(())
    }

    /// The nearest living building this troop wants: the Lancer goes for
    /// defences and the Cutpurse for resource buildings while any stand
    /// (Clash's Giant and Goblin), then for anything.
    fn pick(&self, u: &Unit, paths: &mut PathCache) -> Option<usize> {
        if u.troop == Troop::Sapper {
            if let Some(w) = self.sapper_wall_with(u, paths) {
                return Some(w);
            }
        }
        let favourite = |k: Kind| match u.troop {
            Troop::Brute | Troop::Balloon => k.is_defense(),
            Troop::Looter => k.is_resource(),
            _ => true,
        };
        let choosy = self.targets.iter().any(|t| t.alive() && t.kind.scores() && favourite(t.kind));
        self.targets
            .iter()
            .enumerate()
            .filter(|(_, t)| t.alive() && t.kind.scores() && (!choosy || favourite(t.kind)))
            .min_by_key(|(i, t)| {
                let (cx, cz) = t.centre();
                (d2(u.x, u.z, cx, cz), *i)
            })
            .map(|(i, _)| i)
    }

    /// One tick: troops pick, walk and hit; defenses shoot; then check the end.
    pub fn step(&mut self) -> Option<End> {
        if self.over {
            return None;
        }
        self.shots.clear();
        self.blasts.clear();
        if self.scouting() {
            self.scout += 1;
            return None;
        }
        self.tick += 1;
        // Thunderbolts due now strike first (Keep 2-5 pack piece 5).
        self.strike();
        // Standing walls by tile (target index + 1), and each target's way
        // in, worked out when some troop needs it and kept while the walls
        // stand as they are (`PathCache`).
        let walls = self.wall_grid();
        let mut paths = std::mem::take(&mut self.paths);
        paths.sync(&walls);
        // Troops.
        for i in 0..self.units.len() {
            if !self.units[i].alive() {
                continue;
            }
            let still = self.units[i].target.map(|t| t as usize).filter(|&t| self.targets[t].alive());
            let target = match still {
                Some(t) => Some(t),
                None => self.pick(&self.units[i], &mut paths),
            };
            self.units[i].target = target.map(|t| t as u32);
            let Some(mut ti) = target else { continue };
            let (_, damage, every, speed, reach) = self.unit_stats(&self.units[i]);
            // Walls (only when some stand): a troop that can't reach its
            // building in a straight line follows the cheapest way in, going
            // round through a gap unless that is `WALL_DETOUR` tiles longer,
            // else it breaks the wall in its way, and sticks to that wall.
            // Flying troops go straight over them (Clash's Balloon).
            let mut waypoint = None;
            if !self.units[i].troop.flies() && walls.iter().any(|&w| w != 0) {
                let mut stuck = self.units[i].wall.map(|w| w as usize).filter(|&w| self.targets[w].alive());
                // Battle round 6 (owner: "an open wall was broken right next
                // to them but they were breaking the wall next to that"): a
                // troop at a wall looks again each tick; when a gap now makes
                // walking the cheaper way in, it leaves the wall and walks.
                // Only when the whole cheapest way in from here crosses no
                // wall: a ranged troop a step back from its wall (whose next
                // step is a walk toward it) keeps hitting it.
                if stuck.is_some() {
                    let u = &self.units[i];
                    let field = paths.field(ti, &self.targets[ti]);
                    let (mut x, mut z) = (u.x, u.z);
                    let mut open = false;
                    for _ in 0..4 * GRID {
                        match next_tile(&walls, field, x, z) {
                            Some(Step::Walk(nx, nz)) => (x, z) = (nx, nz),
                            Some(Step::Wall(_)) => break,
                            None => {
                                open = true;
                                break;
                            }
                        }
                    }
                    if open {
                        stuck = None;
                    }
                }
                self.units[i].wall = stuck.map(|w| w as u32);
                if let Some(w) = stuck {
                    ti = w;
                } else {
                    let (cx, cz) = self.targets[ti].centre();
                    let u = &self.units[i];
                    let near = d2(u.x, u.z, cx, cz).isqrt() <= reach + self.targets[ti].half();
                    if !near && !clear_line(&walls, u.x, u.z, cx, cz) {
                        match next_tile(&walls, paths.field(ti, &self.targets[ti]), u.x, u.z) {
                            Some(Step::Wall(w)) => {
                                self.units[i].wall = Some(w);
                                ti = w as usize;
                            }
                            Some(Step::Walk(x, z)) => waypoint = Some((x, z)),
                            None => {}
                        }
                    }
                }
            }
            let (cx, cz) = waypoint.unwrap_or(self.targets[ti].centre());
            let ranged = reach > MELEE_REACH;
            // A Balloonist flies right over its target and bombs it from
            // above, centred on it (Clash's Balloon), not from beside it.
            let over = self.units[i].troop == Troop::Balloon;
            let reach = if waypoint.is_some() || over { 0 } else { reach + self.targets[ti].half() };
            let u = &mut self.units[i];
            let dist = d2(u.x, u.z, cx, cz).isqrt().max(1);
            if waypoint.is_some() {
                // Walking to the next tile's centre on the way in.
                let step = speed.min(dist);
                u.x += (cx - u.x) * step / dist;
                u.z += (cz - u.z) * step / dist;
                u.cooldown = u.cooldown.saturating_sub(1);
                continue;
            }
            if dist > reach {
                let step = speed.min(dist - reach);
                let (mx, mz) = ((cx - u.x) * step / dist, (cz - u.z) * step / dist);
                // Whole-number rounding can leave the last sliver as no move at
                // all; then it is close enough to swing.
                if mx != 0 || mz != 0 {
                    u.x += mx;
                    u.z += mz;
                    // A Balloonist's bomb drops one bomb interval after it
                    // arrives over its target (Clash's Balloon), never at once.
                    u.cooldown = if over { every } else { u.cooldown.saturating_sub(1) };
                    continue;
                }
            }
            if u.cooldown > 0 {
                u.cooldown -= 1;
                continue;
            }
            u.cooldown = every;
            if u.troop == Troop::Wizard {
                // A fireball: it lands on the target's nearest edge and
                // splashes 0.3 tiles round there (buildings and walls).
                let (wx, wz) = (u.x, u.z);
                let t = &self.targets[ti];
                let (x0, z0) = (i64::from(t.x) * MILLI, i64::from(t.z) * MILLI);
                let size = i64::from(t.kind.size()) * MILLI;
                let (hx, hz) = (wx.clamp(x0, x0 + size), wz.clamp(z0, z0 + size));
                self.shots.push(Shot { from_x: wx, from_z: wz, to_x: cx, to_z: cz, magic: 2, ..Shot::default() });
                self.splash(hx, hz, damage, WIZARD_SPLASH);
                continue;
            }
            if ranged {
                self.shots.push(Shot { from_x: u.x, from_z: u.z, to_x: cx, to_z: cz, ..Shot::default() });
            }
            if u.troop == Troop::Sapper {
                // It blows up where it stands (Clash's Wall Breaker).
                let (x, z) = (u.x, u.z);
                u.hp = 0;
                u.blew = true;
                self.blast(x, z, damage);
                continue;
            }
            if u.troop == Troop::Balloon {
                // A bomb dropped where it hovers, over the target's centre:
                // everything within 1.2 tiles of it.
                let (x, z) = (u.x, u.z);
                self.splash(x, z, damage, BALLOON_SPLASH);
                continue;
            }
            let looter = u.troop == Troop::Looter;
            let damage = if looter && self.targets[ti].kind.is_resource() { damage * LOOTER_BONUS } else { damage };
            self.hurt(ti, damage);
        }
        self.traps();
        // Trebuchet stones landing now.
        let tick = self.tick;
        let (landing, flying): (Vec<Shell>, Vec<Shell>) = self.shells.iter().partition(|s| s.land <= tick);
        self.shells = flying;
        for s in landing {
            // A stone lands on the ground: flying troops are out of its reach.
            for u in self.units.iter_mut().filter(|u| u.alive() && !u.troop.flies() && d2(u.x, u.z, s.x, s.z) <= s.splash * s.splash) {
                u.hp = (u.hp - s.damage).max(0);
            }
            self.blasts.push(Blast { kind: Kind::Mortar, x: s.x, z: s.z, radius: s.splash });
        }
        self.sapper_deaths();
        // Defenses.
        for bi in 0..self.targets.len() {
            let b = &self.targets[bi];
            if !b.alive() {
                continue;
            }
            let Some((range, damage, every)) = defense(b.kind, b.level) else { continue };
            // Stunned by a Thunderbolt: no shot (and no reload) this tick.
            if b.stunned_until >= self.tick {
                continue;
            }
            if b.cooldown > 0 {
                self.targets[bi].cooldown -= 1;
                continue;
            }
            let (cx, cz, aimed, ball) = (b.centre().0, b.centre().1, b.aim, b.kind == Kind::Cannon);
            let (air, ground, mage) = (b.kind.hits_air(), b.kind.hits_ground(), b.kind == Kind::MageTower);
            let (min, splash) = reach(b.kind);
            // Ballista and Trebuchet: ground only; Skyguard: air only;
            // Watchtower: both (Clash's Cannon, Mortar, Air Defense, Archer Tower).
            let in_range = |u: &Unit| {
                let d = d2(u.x, u.z, cx, cz);
                u.alive() && (if u.troop.flies() { air } else { ground }) && d <= range * range && d >= min * min
            };
            // Keep shooting the same troop while it lives and stays in range.
            let locked = (aimed as usize).checked_sub(1).filter(|&i| self.units.get(i).is_some_and(in_range));
            let aim = locked.or_else(|| {
                self.units
                    .iter()
                    .enumerate()
                    .filter(|(_, u)| in_range(u))
                    .min_by_key(|(i, u)| (d2(u.x, u.z, cx, cz), *i))
                    .map(|(i, _)| i)
            });
            self.targets[bi].aim = aim.map_or(0, |i| i as u32 + 1);
            if let Some(ui) = aim {
                let (ux, uz) = (self.units[ui].x, self.units[ui].z);
                if mage {
                    // A magic bolt: at once, every troop (ground or air)
                    // within 1 tile of the one it aims at (Clash's Wizard Tower).
                    for u in self.units.iter_mut().filter(|u| u.alive() && d2(u.x, u.z, ux, uz) <= splash * splash) {
                        u.hp = (u.hp - damage).max(0);
                    }
                    let air = self.units[ui].troop.flies();
                    self.shots.push(Shot { from_x: cx, from_z: cz, to_x: ux, to_z: uz, air, magic: 1, ..Shot::default() });
                    self.blasts.push(Blast { kind: Kind::MageTower, x: ux, z: uz, radius: splash });
                } else if splash > 0 {
                    // A lobbed stone: it lands where the troop stood, later.
                    let ticks = lob_ticks(d2(ux, uz, cx, cz).isqrt());
                    self.shells.push(Shell { x: ux, z: uz, land: self.tick + ticks, damage, splash });
                    self.shots.push(Shot { from_x: cx, from_z: cz, to_x: ux, to_z: uz, ball: true, lob: true, ticks, air: false, magic: 0 });
                } else {
                    let u = &mut self.units[ui];
                    u.hp = (u.hp - damage).max(0);
                    let air = u.troop.flies();
                    self.shots.push(Shot { from_x: cx, from_z: cz, to_x: ux, to_z: uz, ball, air, ..Shot::default() });
                }
                self.targets[bi].cooldown = every;
            }
        }
        self.sapper_deaths();
        self.paths = paths;
        self.check_end()
    }

    /// A Sapper shot down (or blown up by a trap or a stone) before it
    /// reached its wall still goes off, weaker (Wall Breaker's "Damage when
    /// destroyed"). One flung off the map by a Snare is gone without a bang.
    /// A Balloonist shot down drops its last bomb where it falls (Balloon's
    /// "Damage Upon Death", 1.2 tiles).
    fn sapper_deaths(&mut self) {
        for i in 0..self.units.len() {
            let u = &self.units[i];
            if !matches!(u.troop, Troop::Sapper | Troop::Balloon) || u.alive() || u.blew || u.flung != 0 {
                continue;
            }
            let (x, z, troop) = (u.x, u.z, u.troop);
            let level = self.level_of(troop);
            self.units[i].blew = true;
            if troop == Troop::Sapper {
                self.blast(x, z, sapper_death_hit(level));
            } else {
                self.splash(x, z, balloon_death_hit(level), BALLOON_SPLASH);
            }
        }
    }

    /// A Balloonist's bomb (or a Wizard's fireball) at (x, z): every standing building and wall whose
    /// footprint is within `radius` takes `damage` (Clash's Balloon: splash,
    /// ground targets only; it never hurts troops).
    fn splash(&mut self, x: i64, z: i64, damage: i32, radius: i64) {
        for ti in 0..self.targets.len() {
            let t = &self.targets[ti];
            if !t.alive() || t.kind.is_trap() {
                continue;
            }
            let (x0, z0) = (i64::from(t.x) * MILLI, i64::from(t.z) * MILLI);
            let size = i64::from(t.kind.size()) * MILLI;
            let dx = (x0 - x).max(x - (x0 + size)).max(0);
            let dz = (z0 - z).max(z - (z0 + size)).max(0);
            if dx * dx + dz * dz <= radius * radius {
                self.hurt(ti, damage);
            }
        }
        self.blasts.push(Blast { kind: Kind::Bomb, x, z, radius });
    }

    /// A Sapper's blast at (x, z): every standing building and wall whose
    /// footprint is within `SAPPER_SPLASH` takes `damage`, walls 40x (Clash's
    /// Wall Breaker: area damage, ground only; it never hurts troops).
    fn blast(&mut self, x: i64, z: i64, damage: i32) {
        for ti in 0..self.targets.len() {
            let t = &self.targets[ti];
            if !t.alive() || t.kind.is_trap() {
                continue;
            }
            let (x0, z0) = (i64::from(t.x) * MILLI, i64::from(t.z) * MILLI);
            let size = i64::from(t.kind.size()) * MILLI;
            let dx = (x0 - x).max(x - (x0 + size)).max(0);
            let dz = (z0 - z).max(z - (z0 + size)).max(0);
            if dx * dx + dz * dz > SAPPER_SPLASH * SAPPER_SPLASH {
                continue;
            }
            let hit = if t.kind == Kind::Wall { damage * SAPPER_WALL_BONUS } else { damage };
            self.hurt(ti, hit);
        }
        self.blasts.push(Blast { kind: Kind::Bomb, x, z, radius: SAPPER_SPLASH });
    }

    /// The wall a Sapper runs for (Clash's Wall Breaker): the wall in the
    /// way to the nearest building (the first one the cheapest way in from
    /// here crosses); when the way in needs no wall, the nearest standing
    /// wall that closes in a building (it borders a walled-off area, one a
    /// troop can't walk into from the map's edge, with a building standing
    /// in it); with none, the nearest wall of any kind; with no walls left,
    /// `None` (it goes for the nearest building).
    pub fn sapper_wall(&self, u: &Unit) -> Option<usize> {
        self.sapper_wall_with(u, &mut PathCache { off: true, ..PathCache::default() })
    }

    /// `sapper_wall`, reading the way in from `paths` when it holds this
    /// grid's fields (a wall that fell earlier this tick: worked out afresh).
    fn sapper_wall_with(&self, u: &Unit, paths: &mut PathCache) -> Option<usize> {
        let walls = self.wall_grid();
        let standing: Vec<usize> = (0..self.targets.len()).filter(|&i| self.targets[i].kind == Kind::Wall && self.targets[i].alive()).collect();
        if standing.is_empty() {
            return None;
        }
        // The wall a troop walking from here to the nearest building would
        // have to break (the way in costs a wall's crossing, as for every
        // troop): open that one.
        let building = self
            .targets
            .iter()
            .enumerate()
            .filter(|(_, t)| t.alive() && t.kind.scores())
            .min_by_key(|(i, t)| {
                let (cx, cz) = t.centre();
                (d2(u.x, u.z, cx, cz), *i)
            })
            .map(|(i, _)| i);
        if let Some(bi) = building {
            let fresh;
            let field = if !paths.off && paths.walls == walls {
                paths.field(bi, &self.targets[bi])
            } else {
                fresh = way_in(&walls, &self.targets[bi]);
                &fresh
            };
            let (mut x, mut z) = (u.x, u.z);
            for _ in 0..4 * GRID {
                match next_tile(&walls, field, x, z) {
                    Some(Step::Wall(w)) => return Some(w as usize),
                    Some(Step::Walk(nx, nz)) => (x, z) = (nx, nz),
                    None => break,
                }
            }
        }
        let closing = closing_walls(&walls, &self.targets);
        let nearest = |list: &mut dyn Iterator<Item = usize>| {
            list.min_by_key(|&i| {
                let (cx, cz) = self.targets[i].centre();
                (d2(u.x, u.z, cx, cz), i)
            })
        };
        nearest(&mut standing.iter().copied().filter(|&i| closing[i])).or_else(|| nearest(&mut standing.iter().copied()))
    }

    /// Armed traps fire on the first troop to come within their trigger
    /// radius (Clash: hidden, once a battle). A Powder Keg or Great Keg hurts
    /// every troop within its blast; a Snare flings troops off the map, the
    /// biggest first, as many as fit its capacity (none fits: it waits), and
    /// from level 2 hurts the ones too big to fling.
    fn traps(&mut self) {
        for ti in 0..self.targets.len() {
            let t = &self.targets[ti];
            if !t.hidden() {
                continue;
            }
            let Some((trigger, radius, damage, capacity)) = trap(t.kind, t.level) else { continue };
            let (cx, cz) = t.centre();
            // A Sky Keg (Clash's Air Bomb) is set off by flyers and hurts
            // only flyers; every other trap is a ground trap: a flying troop
            // never sets one off nor is hurt by one (Clash's Bomb, Spring
            // Trap, Giant Bomb).
            let air = t.kind.air_trap();
            let near = |u: &Unit, r: i64| u.alive() && u.troop.flies() == air && d2(u.x, u.z, cx, cz) <= r * r;
            if !self.units.iter().any(|u| near(u, trigger)) {
                continue;
            }
            if t.kind == Kind::SpringTrap {
                let mut on: Vec<usize> = (0..self.units.len()).filter(|&i| near(&self.units[i], trigger)).collect();
                on.sort_by_key(|&i| {
                    let u = &self.units[i];
                    (std::cmp::Reverse(u.troop.housing()), d2(u.x, u.z, cx, cz), i)
                });
                let mut room = capacity;
                let mut flung = Vec::new();
                for &i in &on {
                    let h = self.units[i].troop.housing();
                    if h <= room {
                        room -= h;
                        flung.push(i);
                    }
                }
                if flung.is_empty() {
                    continue;
                }
                for &i in &on {
                    let u = &mut self.units[i];
                    if flung.contains(&i) {
                        u.hp = 0;
                        u.flung = self.tick;
                    } else {
                        u.hp = (u.hp - damage).max(0);
                    }
                }
            } else {
                for u in self.units.iter_mut().filter(|u| near(u, radius)) {
                    u.hp = (u.hp - damage).max(0);
                }
            }
            let kind = self.targets[ti].kind;
            self.targets[ti].hp = 0;
            self.blasts.push(Blast { kind, x: cx, z: cz, radius: radius.max(trigger) });
        }
    }

    /// A building takes `damage`: a loot holder pays out its share as its
    /// hit points go (Clash), the last of it when it falls. Whole numbers:
    /// paid = share × lost / max, so the shares add up exactly at 0 hp.
    fn hurt(&mut self, ti: usize, damage: i32) {
        let b = &mut self.targets[ti];
        b.hp = (b.hp - damage).max(0);
        if b.spent || b.max_hp <= 0 {
            return;
        }
        let lost = u64::from((b.max_hp - b.hp).max(0) as u32);
        let max = u64::from(b.max_hp as u32);
        let owed = |share: u32| (u64::from(share) * lost / max) as u32;
        let (g, e) = (owed(b.gold), owed(b.elixir));
        let (dg, de) = (g.saturating_sub(b.paid_gold), e.saturating_sub(b.paid_elixir));
        b.paid_gold = g.max(b.paid_gold);
        b.paid_elixir = e.max(b.paid_elixir);
        self.gold += dg;
        self.elixir += de;
    }

    /// Loot still standing: what holders not looted before have yet to pay.
    pub fn loot_left(&self) -> (u32, u32) {
        self.targets
            .iter()
            .filter(|t| !t.spent)
            .fold((0, 0), |(g, e), t| (g + t.gold - t.paid_gold.min(t.gold), e + t.elixir - t.paid_elixir.min(t.elixir)))
    }

    fn check_end(&mut self) -> Option<End> {
        let end = if self.destroyed() == self.buildings() {
            Some(End::Destroyed)
        } else if !self.untimed && self.tick >= BATTLE_TICKS {
            Some(End::Time)
        } else if (self.deployed > 0 || self.cast > 0)
            && self.units.iter().all(|u| !u.alive())
            && self.reserve.iter().all(|&n| n == 0)
            && self.heroes.iter().all(|&n| n == 0)
            // Clash: a spell still to cast (or still striking) keeps it going.
            && self.spells.iter().all(|&n| n == 0)
            && self.bolts.is_empty()
        {
            Some(End::Wiped)
        } else {
            None
        };
        if end.is_some() {
            self.over = true;
        }
        end
    }

    pub fn surrender(&mut self) {
        self.over = true;
    }

    /// Troops of each kind still standing (they don't come home: used up).
    pub fn alive(&self, t: Troop) -> u32 {
        self.units.iter().filter(|u| u.troop == t && u.hero == 0 && u.alive()).count() as u32
    }
}

/// Battle round 6 (owner 12-09: "every building no matter what … one
/// square out of red, walls included"): the no-drop rule that `can_deploy`
/// (and so the referee) and the red border both use. Tile (x, z) is closed by
/// `t` when it is on `t`'s footprint or the one-tile ring round it, for every
/// building and every standing wall piece; so a gap of two tiles or less
/// between two of them is closed all the way across, and three or more
/// leaves the middle open. The area is fixed when the raid starts (Clash):
/// a building or wall piece destroyed mid-raid keeps its ring (every target
/// stays in `targets` once down), so nothing opens up. A hidden trap never
/// closes anything. No fill: open ground more than a tile from everything
/// stays open, even inside walls.
pub fn blocks_drop(t: &Target, x: i32, z: i32) -> bool {
    if t.kind.is_trap() {
        return false;
    }
    let s = t.kind.size();
    x >= t.x - 1 && x < t.x + s + 1 && z >= t.z - 1 && z < t.z + s + 1
}

/// Every battlefield tile's `blocks_drop` at once (the red border), by
/// `field_index` (the strip too: a building on the plot's edge closes the
/// strip tile beside it).
pub fn no_drop_grid(targets: &[Target]) -> Vec<bool> {
    let mut on = vec![false; (FIELD * FIELD) as usize];
    for t in targets {
        if t.kind.is_trap() {
            continue;
        }
        let s = t.kind.size();
        for z in (t.z - 1).max(-STRIP)..(t.z + s + 1).min(GRID + STRIP) {
            for x in (t.x - 1).max(-STRIP)..(t.x + s + 1).min(GRID + STRIP) {
                on[field_index(x, z)] = true;
            }
        }
    }
    on
}

impl Battle {
    /// Each tile's standing wall (target index + 1; 0 for none), by `z * GRID + x`.
    pub fn wall_grid(&self) -> Vec<u32> {
        let mut g = vec![0; (GRID * GRID) as usize];
        for (i, t) in self.targets.iter().enumerate() {
            if t.kind == Kind::Wall && t.alive() && (0..GRID).contains(&t.x) && (0..GRID).contains(&t.z) {
                g[(t.z * GRID + t.x) as usize] = i as u32 + 1;
            }
        }
        g
    }
}

/// Per target: a standing wall that borders a walled-off area (tiles no
/// troop can reach from the map's edge without crossing a wall, side to
/// side) holding a standing building, i.e. a wall a Sapper should open.
pub fn closing_walls(walls: &[u32], targets: &[Target]) -> Vec<bool> {
    let g = i64::from(GRID);
    let n = (g * g) as usize;
    // Areas: 0 = the outside (reached from the edge), else 1 + an
    // enclosed area's number; walls are u32::MAX.
    let mut area = vec![u32::MAX - 1; n];
    for (i, w) in walls.iter().enumerate() {
        if *w != 0 {
            area[i] = u32::MAX;
        }
    }
    let fill = |area: &mut Vec<u32>, start: usize, label: u32| {
        let mut stack = vec![start];
        area[start] = label;
        while let Some(at) = stack.pop() {
            let (x, z) = (at as i64 % g, at as i64 / g);
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, nz) = (x + dx, z + dz);
                if (0..g).contains(&nx) && (0..g).contains(&nz) {
                    let k = (nz * g + nx) as usize;
                    if area[k] == u32::MAX - 1 {
                        area[k] = label;
                        stack.push(k);
                    }
                }
            }
        }
    };
    for i in 0..g {
        for (x, z) in [(i, 0), (i, g - 1), (0, i), (g - 1, i)] {
            let k = (z * g + x) as usize;
            if area[k] == u32::MAX - 1 {
                fill(&mut area, k, 0);
            }
        }
    }
    let mut next = 1;
    for k in 0..n {
        if area[k] == u32::MAX - 1 {
            fill(&mut area, k, next);
            next += 1;
        }
    }
    // Which enclosed areas hold a standing building.
    let mut held = vec![false; next as usize];
    for t in targets.iter().filter(|t| t.alive() && t.kind.scores()) {
        let s = i64::from(t.kind.size());
        for z in i64::from(t.z)..i64::from(t.z) + s {
            for x in i64::from(t.x)..i64::from(t.x) + s {
                if (0..g).contains(&x) && (0..g).contains(&z) {
                    let a = area[(z * g + x) as usize];
                    if a != 0 && a != u32::MAX {
                        held[a as usize] = true;
                    }
                }
            }
        }
    }
    targets
        .iter()
        .map(|t| {
            if t.kind != Kind::Wall || !t.alive() {
                return false;
            }
            let (x, z) = (i64::from(t.x), i64::from(t.z));
            [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| {
                let (nx, nz) = (x + dx, z + dz);
                if !(0..g).contains(&nx) || !(0..g).contains(&nz) {
                    return false;
                }
                let a = area[(nz * g + nx) as usize];
                a != 0 && a != u32::MAX && held[a as usize]
            })
        })
        .collect()
}

/// The standing wall on tile (x, z), if any (target index + 1).
fn wall_at(walls: &[u32], x: i64, z: i64) -> u32 {
    if !(0..i64::from(GRID)).contains(&x) || !(0..i64::from(GRID)).contains(&z) {
        return 0;
    }
    walls[(z * i64::from(GRID) + x) as usize]
}

/// No standing wall on the straight line between two points (milli-tiles),
/// checked every tenth of a tile.
pub fn clear_line(walls: &[u32], ax: i64, az: i64, bx: i64, bz: i64) -> bool {
    let n = (d2(ax, az, bx, bz).isqrt() / 100).max(1);
    (0..=n).all(|k| {
        let (x, z) = (ax + (bx - ax) * k / n, az + (bz - az) * k / n);
        wall_at(walls, x.div_euclid(MILLI), z.div_euclid(MILLI)) == 0
    })
}

/// The cost of a straight tile step and a diagonal one (tenths of a tile).
const STRAIGHT: u32 = 10;
const DIAGONAL: u32 = 14;

/// The 8 neighbours of a tile: (dx, dz, cost).
const NEIGHBOURS: [(i64, i64, u32); 8] = [
    (1, 0, STRAIGHT),
    (-1, 0, STRAIGHT),
    (0, 1, STRAIGHT),
    (0, -1, STRAIGHT),
    (1, 1, DIAGONAL),
    (1, -1, DIAGONAL),
    (-1, 1, DIAGONAL),
    (-1, -1, DIAGONAL),
];

/// Whether stepping from (x, z) by (dx, dz) is allowed: on the map, and a
/// diagonal step never cuts past the corner of a wall.
fn can_step(walls: &[u32], x: i64, z: i64, dx: i64, dz: i64) -> bool {
    let g = i64::from(GRID);
    let (nx, nz) = (x + dx, z + dz);
    if !(0..g).contains(&nx) || !(0..g).contains(&nz) {
        return false;
    }
    dx == 0 || dz == 0 || (wall_at(walls, x + dx, z) == 0 && wall_at(walls, x, z + dz) == 0)
}

/// Every tile's cost to reach `target` (tenths of a tile; Dijkstra out
/// from its footprint), a standing wall's tile costing `WALL_DETOUR` tiles
/// more to cross. Whole numbers and a fixed order: deterministic.
pub fn way_in(walls: &[u32], target: &Target) -> Vec<u32> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let g = i64::from(GRID);
    let mut cost = vec![u32::MAX; (g * g) as usize];
    let mut heap = BinaryHeap::new();
    let s = i64::from(target.kind.size());
    for z in i64::from(target.z)..i64::from(target.z) + s {
        for x in i64::from(target.x)..i64::from(target.x) + s {
            if (0..g).contains(&x) && (0..g).contains(&z) {
                cost[(z * g + x) as usize] = 0;
                heap.push(Reverse((0u32, z * g + x)));
            }
        }
    }
    while let Some(Reverse((c, at))) = heap.pop() {
        if c > cost[at as usize] {
            continue;
        }
        let (x, z) = (at % g, at / g);
        for (dx, dz, step) in NEIGHBOURS {
            if !can_step(walls, x, z, dx, dz) {
                continue;
            }
            // Battle round 6: a wall tile's own cost holds its crossing (it
            // used to be added only past it), so a troop beside both a wall
            // and an open gap sees the wall as dearer and walks the gap.
            let extra = if wall_at(walls, x + dx, z + dz) != 0 { WALL_DETOUR * STRAIGHT } else { 0 };
            let n = (z + dz) * g + x + dx;
            let nc = c + step + extra;
            if nc < cost[n as usize] {
                cost[n as usize] = nc;
                heap.push(Reverse((nc, n)));
            }
        }
    }
    cost
}

/// The next move on the way in from a troop at (x, z) milli-tiles.
#[derive(Debug, PartialEq)]
pub enum Step {
    /// Walk to this point (a tile's centre, milli-tiles).
    Walk(i64, i64),
    /// Break this wall (target index) first.
    Wall(u32),
}

/// The cheapest neighbouring tile toward the target, by `way_in`'s costs.
/// A troop out on the drop strip (off the plot, where no wall stands) first
/// steps onto the plot: from the strip tile next to the plot on its side,
/// to the cheapest plot tile beside it (a wall there: break it), the same
/// diagonal rule as on the plot.
pub fn next_tile(walls: &[u32], cost: &[u32], x: i64, z: i64) -> Option<Step> {
    let g = i64::from(GRID);
    let (ux, uz) = (x.div_euclid(MILLI), z.div_euclid(MILLI));
    let outside = !(0..g).contains(&ux) || !(0..g).contains(&uz);
    // On the strip: the tile just off the plot on the troop's side; it has
    // no cost of its own (the plot's search never leaves the plot), so any
    // plot tile beside it is the next step.
    let (tx, tz) = if outside { (ux.clamp(-1, g), uz.clamp(-1, g)) } else { (ux, uz) };
    let here = if outside { u32::MAX } else { cost[(tz * g + tx) as usize] };
    let best = NEIGHBOURS
        .iter()
        .filter(|&&(dx, dz, _)| can_step(walls, tx, tz, dx, dz))
        .map(|&(dx, dz, _)| (cost[((tz + dz) * g + tx + dx) as usize], tx + dx, tz + dz))
        .min()?;
    if best.0 >= here {
        return None;
    }
    let (_, nx, nz) = best;
    match wall_at(walls, nx, nz) {
        0 => Some(Step::Walk(nx * MILLI + MILLI / 2, nz * MILLI + MILLI / 2)),
        w => Some(Step::Wall(w - 1)),
    }
}

/// A player's village as a camp to raid: every finished building where it
/// stands (traps only while armed). A fifth of what sits in storage (shared
/// across its storages) and what waits in each mine or collector is up for grabs.
pub fn plans_from_town(town: &Town) -> Vec<Plan> {
    let gold_stores = town.buildings.iter().filter(|b| b.kind == Kind::GoldStorage && b.level > 0).count() as u32;
    let elixir_stores = town.buildings.iter().filter(|b| b.kind == Kind::ElixirStorage && b.level > 0).count() as u32;
    // Buildings first, then walls, then traps: the looted mask counts buildings by index.
    let walls_last = town
        .buildings
        .iter()
        .filter(|b| b.kind.scores())
        .chain(town.buildings.iter().filter(|b| b.kind == Kind::Wall))
        .chain(town.buildings.iter().filter(|b| b.kind.is_trap()));
    walls_last
        .filter(|b| b.level > 0 && (!b.kind.is_trap() || town.armed(b.id)))
        .map(|b| {
            let (gold, elixir) = match b.kind {
                Kind::GoldStorage => (town.gold / 5 / gold_stores.max(1), 0),
                Kind::ElixirStorage => (0, town.elixir / 5 / elixir_stores.max(1)),
                Kind::GoldMine => ((b.banked_milli / 1000) as u32 / 2, 0),
                Kind::ElixirCollector => (0, (b.banked_milli / 1000) as u32 / 2),
                _ => (0, 0),
            };
            Plan { kind: b.kind, level: b.level, x: b.x, z: b.z, gold, elixir }
        })
        .collect()
}

/// Sanity: the battle knows every troop kind the army has.
const _: () = assert!(TROOPS.len() == 7 && CAMPAIGN.len() == crate::economy::CAMP_COUNT);

/// Where level `n` sits across the parchment map, 12 to 88 (% of its
/// width): a path winding left and right as it climbs.
pub fn map_x(n: usize) -> u32 {
    (50 + 38 * sin_milli(n as i32 * 65 + 90) / 1000) as u32
}

/// How many defences level `n` has (every defensive building): cheap,
/// from its table, without laying the level out.
pub fn level_defenses(n: usize) -> usize {
    camp(n).has.iter().filter(|h| h.0.is_defense()).map(|h| usize::from(h.2)).sum()
}
