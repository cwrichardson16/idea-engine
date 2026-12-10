//! The raid's no-drop mask (owner bug 2026-12-03: a packed PvP base went red
//! and flickered). It is drawn as one merged mask, each blocked tile once,
//! and it says exactly what `Battle::can_deploy` (the referee's rule) says.

use village_logic::battle::*;
use village_logic::bots::*;
use village_logic::economy::*;
use village_logic::{mask_strips, no_drop_tiles};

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
        let wall = |x: i32, z: i32| battle.targets.iter().any(|t| t.kind == Kind::Wall && t.alive() && t.x == x && t.z == z);
        for z in 0..GRID {
            for x in 0..GRID {
                let refused = matches!(battle.can_deploy(Troop::Fighter, x, z), Err(e) if e.starts_with("Too close"));
                let masked = seen[(z * GRID + x) as usize] == 1;
                if wall(x, z) && !masked {
                    assert!(refused, "bot {}: a standing wall's tile {x},{z} is refused", b.id);
                    continue;
                }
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
