//! The level showcase villages (`dev levels <kind>`, for the contact sheets
//! in artifacts/art-pack/levels): each holds its kind at every level, apart.
use village_logic::economy::*;

#[test]
fn every_kind_has_a_showcase_with_every_level() {
    for kind in KINDS {
        let t = Town::dev_levels(kind);
        let mut got: Vec<u8> = t.buildings.iter().filter(|b| b.kind == kind).map(|b| b.level).collect();
        got.sort();
        got.dedup();
        let want: Vec<u8> = (1..=kind.max_level()).collect();
        assert_eq!(got, want, "{kind:?}");
        for (i, b) in t.buildings.iter().enumerate() {
            let s = b.kind.size();
            assert!(b.x >= 0 && b.z >= 0 && b.x + s <= GRID && b.z + s <= GRID, "{kind:?}: off the map");
            for o in &t.buildings[..i] {
                let os = o.kind.size();
                assert!(!(b.x < o.x + os && o.x < b.x + s && b.z < o.z + os && o.z < b.z + s), "{kind:?}: overlap");
            }
        }
    }
}

/// The grown mixed-level village (`dev grown`): on the map, nothing
/// overlapping, most kinds there, levels mixed.
#[test]
fn the_grown_village_fits_and_mixes_levels() {
    let t = Town::dev_grown();
    for (i, b) in t.buildings.iter().enumerate() {
        let s = b.kind.size();
        assert!(b.x >= 0 && b.z >= 0 && b.x + s <= GRID && b.z + s <= GRID, "{:?} off the map", b.kind);
        assert!(b.level >= 1 && b.level <= b.kind.max_level(), "{:?} level {}", b.kind, b.level);
        for o in &t.buildings[..i] {
            let os = o.kind.size();
            assert!(!(b.x < o.x + os && o.x < b.x + s && b.z < o.z + os && o.z < b.z + s), "{:?} overlaps {:?}", b.kind, o.kind);
        }
    }
    let kinds = KINDS.iter().filter(|&&k| t.buildings.iter().any(|b| b.kind == k)).count();
    assert!(kinds >= 18, "only {kinds} kinds");
    let mut walls: Vec<u8> = t.buildings.iter().filter(|b| b.kind == Kind::Wall).map(|b| b.level).collect();
    walls.sort();
    walls.dedup();
    assert_eq!(walls, (1..=8).collect::<Vec<u8>>());
}
