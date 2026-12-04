//! The Dragon Knight at home (village/DRAGON-ROOST-PLAN.md): once recruited
//! and with a Dragon Roost standing, he wanders round it between raids.
//!
//! Drawing only, and stateless: where he is comes from the village and the
//! village clock alone (like the masons, `draw_masons`), so a redraw, a reload
//! or time away puts him where he belongs. Time is cut into `SEGMENT_MS`
//! segments; each picks a free tile near the Roost from a hash of its number,
//! and he walks there from the last segment's tile along a path of free tiles
//! (one tile to the next, never across a corner), then stands. So he is never
//! drawn over a building, and the same village at the same moment always puts
//! him in the same place.

use crate::economy::{Kind, Town, GRID};
use crate::heroes::Hero;

/// How long one wander lasts (village ms): a walk, then a rest.
pub const SEGMENT_MS: u64 = 6000;
/// How far from the Roost's footprint he roams, in tiles.
pub const REACH: i32 = 3;
/// His walking pace, tiles a second (a long path goes faster to fit).
const PACE: f32 = 1.4;
/// The longest walk in a segment, so he always rests a little (ms).
const MOST_WALK_MS: f32 = 4500.0;

/// Where he is drawn: tile coordinates (a tile's centre is x + 0.5), the way
/// he faces (radians about y; 0 looks down +z) and whether he is walking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub walking: bool,
}

/// The tiles he may stand on: free tiles within `REACH` of the Roost that a
/// path of free tiles joins to his door (the free tile nearest the Roost's
/// front). The door first, the rest in row order. Empty without a standing
/// Roost or with no free tile beside it.
pub fn area(town: &Town) -> Vec<(i32, i32)> {
    area_near(town, Kind::Roost, REACH)
}

/// The same round the first standing building of `kind`, within `reach`
/// tiles (the KayKit trial's villagers round the Keep, kaykit.rs).
pub fn area_near(town: &Town, kind: Kind, reach: i32) -> Vec<(i32, i32)> {
    let Some(r) = town.buildings.iter().find(|b| b.kind == kind && b.level >= 1) else { return Vec::new() };
    let s = kind.size();
    let mut used = vec![false; (GRID * GRID) as usize];
    for b in &town.buildings {
        let bs = b.kind.size();
        for z in b.z.max(0)..(b.z + bs).min(GRID) {
            for x in b.x.max(0)..(b.x + bs).min(GRID) {
                used[(z * GRID + x) as usize] = true;
            }
        }
    }
    let near = |x: i32, z: i32| {
        (0..GRID).contains(&x)
            && (0..GRID).contains(&z)
            && (r.x - reach..r.x + s + reach).contains(&x)
            && (r.z - reach..r.z + s + reach).contains(&z)
            && !used[(z * GRID + x) as usize]
    };
    // The door: the free tile nearest the middle of the Roost's front (+z).
    let (fx, fz) = (2 * r.x + s, 2 * (r.z + s) + 1);
    let mut free: Vec<(i32, i32)> = (r.z - reach..r.z + s + reach)
        .flat_map(|z| (r.x - reach..r.x + s + reach).map(move |x| (x, z)))
        .filter(|&(x, z)| near(x, z))
        .collect();
    let Some(&door) = free.iter().min_by_key(|&&(x, z)| {
        let (dx, dz) = (2 * x + 1 - fx, 2 * z + 1 - fz);
        (dx * dx + dz * dz, z, x)
    }) else {
        return Vec::new();
    };
    // Everything joined to the door.
    let mut out = vec![door];
    let mut i = 0;
    while i < out.len() {
        let (x, z) = out[i];
        for (nx, nz) in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
            if free.contains(&(nx, nz)) && !out.contains(&(nx, nz)) {
                out.push((nx, nz));
            }
        }
        i += 1;
    }
    free.retain(|t| *t != door && out.contains(t));
    let mut tiles = vec![door];
    tiles.extend(free);
    tiles
}

/// A well-mixed number from a segment and the Roost (splitmix64).
fn mix(n: u64) -> u64 {
    let mut z = n.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The tile segment `k` ends on.
fn target(tiles: &[(i32, i32)], seed: u64, k: u64) -> (i32, i32) {
    tiles[(mix(k ^ seed.rotate_left(32)) % tiles.len() as u64) as usize]
}

/// The shortest path of free tiles from `a` to `b` (both in `tiles`), each
/// step to a side neighbour, `a` first; the same path every time.
fn path(tiles: &[(i32, i32)], a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let mut from: Vec<((i32, i32), usize)> = vec![(a, usize::MAX)];
    let mut i = 0;
    while i < from.len() && from[i].0 != b {
        let (x, z) = from[i].0;
        for n in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
            if tiles.contains(&n) && !from.iter().any(|f| f.0 == n) {
                from.push((n, i));
            }
        }
        i += 1;
    }
    if i >= from.len() {
        return vec![a];
    }
    let mut out = Vec::new();
    while i != usize::MAX {
        out.push(from[i].0);
        i = from[i].1;
    }
    out.reverse();
    out
}

/// Where the Dragon Knight is at village time `now`: None when he isn't
/// recruited, no Roost stands, or it has no free tile beside it.
pub fn pose(town: &Town, now: u64) -> Option<Pose> {
    if town.hero_level(Hero::DragonKnight) == 0 {
        return None;
    }
    let tiles = area(town);
    let seed = town.buildings.iter().find(|b| b.kind == Kind::Roost).map_or(0, |b| u64::from(b.id));
    wander(&tiles, seed, now)
}

/// Where a wanderer over `tiles` (door first: `area` or `area_near`) is at
/// village time `now`, for its seed; None with no tiles.
pub fn wander(tiles: &[(i32, i32)], seed: u64, now: u64) -> Option<Pose> {
    let &door = tiles.first()?;
    let k = now / SEGMENT_MS;
    let t = (now % SEGMENT_MS) as f32;
    let start = if k == 0 { door } else { target(&tiles, seed, k - 1) };
    let end = target(&tiles, seed, k);
    let steps = path(&tiles, start, end);
    let n = steps.len() - 1;
    let centre = |(x, z): (i32, i32)| (x as f32 + 0.5, z as f32 + 0.5);
    let face = |a: (i32, i32), b: (i32, i32)| exact_game::math::atan2((b.0 - a.0) as f32, (b.1 - a.1) as f32);
    if n == 0 {
        // Standing: he looks out from the Roost toward the camera.
        let (x, z) = centre(end);
        return Some(Pose { x, z, yaw: 0.0, walking: false });
    }
    let walk = (n as f32 * 1000.0 / PACE).min(MOST_WALK_MS);
    if t >= walk {
        let (x, z) = centre(end);
        return Some(Pose { x, z, yaw: face(steps[n - 1], end), walking: false });
    }
    let along = t / walk * n as f32;
    let i = (along as usize).min(n - 1);
    let f = along - i as f32;
    let ((ax, az), (bx, bz)) = (centre(steps[i]), centre(steps[i + 1]));
    Some(Pose { x: ax + (bx - ax) * f, z: az + (bz - az) * f, yaw: face(steps[i], steps[i + 1]), walking: true })
}
