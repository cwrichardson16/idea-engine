//! The raid's no-drop mask (owner bug 2026-12-03: a packed PvP base went red
//! and flickered). It is drawn as one merged mask, each blocked tile once,
//! and it says exactly what `Battle::can_deploy` (the referee's rule) says.

use village_logic::battle::*;
use village_logic::bots::*;
use village_logic::economy::*;
use village_logic::{mask_strips, no_drop_tiles, paint, wash_strips, WASH_Y};

/// Every bot base: the mask covers each tile at most once, its strips never
/// overlap, and a tile is in the mask exactly when a troop dropped there is
/// refused as too close (a standing wall's own tile is refused but not
/// masked: walls draw themselves).
#[test]
fn mask_has_no_duplicates_and_matches_can_deploy() {
    let mut worst = 0;
    for b in bots() {
        let plan = b.plan();
        let battle = Battle::on(&plan, vec![5; TROOPS.len()], 0);
        let tiles = no_drop_tiles(&battle.targets);
        let mut seen = vec![0u8; (GRID * GRID) as usize];
        for &(x, z) in &tiles {
            seen[(z * GRID + x) as usize] += 1;
        }
        assert!(seen.iter().all(|&n| n <= 1), "bot {}: a tile twice in the mask", b.id);
        let strips = mask_strips(&tiles);
        let mut cover = vec![0u8; (GRID * GRID) as usize];
        for &(x, z, n) in &strips {
            for t in x..x + n {
                cover[(z * GRID + t) as usize] += 1;
            }
        }
        assert_eq!(cover, seen, "bot {}: strips cover exactly the mask, once", b.id);
        worst = worst.max(tiles.len());
        // Battle round 6: walls are in the mask too (their ring), so no exception.
        for z in 0..GRID {
            for x in 0..GRID {
                let refused = matches!(battle.can_deploy(Troop::Fighter, x, z), Err(e) if e.starts_with("Too close"));
                let masked = seen[(z * GRID + x) as usize] == 1;
                assert_eq!(masked, refused, "bot {}: tile {x},{z} masked={masked} but refused={refused}", b.id);
            }
        }
    }
    assert!(worst > 0, "some base has a mask");
}

/// Two buildings side by side share their border: the shared tiles are drawn once.
#[test]
fn neighbours_share_border_tiles_once() {
    let p = |x: i32| Plan { kind: Kind::Cannon, level: 1, x, z: 10, gold: 0, elixir: 0 };
    let tiles = no_drop_tiles(&Battle::on(&[p(10), p(13)], vec![1; TROOPS.len()], 0).targets);
    let s = Kind::Cannon.size();
    // Two (s+2)² borders minus the overlap of their shared columns.
    let overlap_cols = (10 + s + 1) - (13 - 1);
    let expect = 2 * (s + 2) * (s + 2) - overlap_cols.max(0) * (s + 2);
    assert_eq!(tiles.len() as i32, expect);
    let strips = mask_strips(&tiles);
    assert_eq!(strips.len() as i32, s + 2, "one strip a row: the two borders merge");
}

/// Batch A12 (owner 12-10: red diagonal stripes on buildings mid-raid): the red
/// wash never lies under a building or wall (it fought the painted pads for the
/// same depth), it covers every other no-drop tile once, a hidden trap leaves no
/// hole in it, and it sits off the pads' height.
#[test]
fn the_red_wash_never_lies_under_a_building() {
    assert!(WASH_Y < paint::PAD_Y - 0.004, "the wash is clear below the painted pads");
    assert!(WASH_Y > 0.012, "and over the 3D buildings' bases");
    for b in bots() {
        let battle = Battle::on(&b.plan(), vec![5; TROOPS.len()], 0);
        let mut under = vec![false; (GRID * GRID) as usize];
        for t in battle.targets.iter().filter(|t| !t.kind.is_trap()) {
            for z in t.z..t.z + t.kind.size() {
                for x in t.x..t.x + t.kind.size() {
                    if (0..GRID).contains(&x) && (0..GRID).contains(&z) {
                        under[(z * GRID + x) as usize] = true;
                    }
                }
            }
        }
        let mut wash = vec![0u8; (GRID * GRID) as usize];
        for &(x, z, n) in &wash_strips(&battle.targets) {
            for t in x..x + n {
                wash[(z * GRID + t) as usize] += 1;
            }
        }
        let mut mask = vec![false; (GRID * GRID) as usize];
        for (x, z) in no_drop_tiles(&battle.targets) {
            mask[(z * GRID + x) as usize] = true;
        }
        for i in 0..(GRID * GRID) as usize {
            assert!(wash[i] <= 1, "bot {}: a tile washed twice", b.id);
            assert_eq!(wash[i] == 1, mask[i] && !under[i], "bot {}: tile {i} washed={} masked={} under a building={}", b.id, wash[i], mask[i], under[i]);
        }
    }
    // A trap inside the no-drop area leaves no hole (it would show where the trap is).
    let p = |kind: Kind, x: i32, z: i32| Plan { kind, level: 1, x, z, gold: 0, elixir: 0 };
    let battle = Battle::on(&[p(Kind::Cannon, 10, 10), p(Kind::Bomb, 9, 10)], vec![1; TROOPS.len()], 0);
    let washed: Vec<(i32, i32)> = wash_strips(&battle.targets).iter().flat_map(|&(x, z, n)| (x..x + n).map(move |t| (t, z))).collect();
    assert!(washed.contains(&(9, 10)), "the trap's tile is washed like any ring tile");
}
