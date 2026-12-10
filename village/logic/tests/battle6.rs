//! Battle round 6 (owner 12-09): the no-drop border (every building's and
//! standing wall's footprint plus one tile round it; no fill, open ground
//! inside walls stays open), drawn as one merged outline and refereed by the
//! same rule; troops walking an open gap beside
//! them instead of breaking the wall next to it; fallen troops fading out;
//! fantasy names for raided bases.
use village_logic::battle::*;
use village_logic::bots::{bots, village_name};
use village_logic::economy::*;
use village_logic::fight::{body_fade, BODY_FADE_TICKS, BODY_LIE_TICKS};
use village_logic::referee::{self, Act, Drop, Raid};
use village_logic::{mask_outline, mask_strips, no_drop_tiles};

fn plan(kind: Kind, x: i32, z: i32) -> Plan {
    Plan { kind, level: 1, x, z, gold: 0, elixir: 0 }
}

fn too_close(b: &Battle, x: i32, z: i32) -> bool {
    matches!(b.can_deploy(Troop::Fighter, x, z), Err(e) if e.starts_with("Too close"))
}

#[test]
fn a_two_tile_gap_between_buildings_is_closed_a_three_tile_gap_is_not() {
    let s = Kind::Cannon.size();
    // Two tiles between them: both gap tiles are in a ring.
    let b = Battle::on(&[plan(Kind::Cannon, 10, 10), plan(Kind::Cannon, 10 + s + 2, 10)], vec![1; TROOPS.len()], 0);
    for x in 10 + s..10 + s + 2 {
        assert!(too_close(&b, x, 11), "gap tile {x} closed");
    }
    // Three between them: the middle one is open.
    let b = Battle::on(&[plan(Kind::Cannon, 10, 10), plan(Kind::Cannon, 10 + s + 3, 10)], vec![1; TROOPS.len()], 0);
    assert!(b.can_deploy(Troop::Fighter, 10 + s + 1, 11).is_ok(), "the middle of a 3-tile gap is open");
    // The ring is one tile: two out is open.
    assert!(too_close(&b, 9, 11) && b.can_deploy(Troop::Fighter, 8, 11).is_ok());
}

#[test]
fn a_wall_closes_its_ring_for_the_whole_raid() {
    let mut b = Battle::on(&[plan(Kind::GoldStorage, 30, 30), plan(Kind::Wall, 10, 10)], vec![1; TROOPS.len()], 0);
    for (x, z) in [(10, 10), (9, 9), (11, 11), (10, 9), (9, 10), (11, 10)] {
        assert!(too_close(&b, x, z), "{x},{z} on or right beside a standing wall");
    }
    assert!(b.can_deploy(Troop::Fighter, 10, 8).is_ok(), "two out is open");
    // The area is fixed at the start (Clash): a wall broken mid-raid keeps it.
    let w = b.targets.iter().position(|t| t.kind == Kind::Wall).unwrap();
    b.targets[w].hp = 0;
    assert!(too_close(&b, 10, 9), "beside a broken wall: still closed");
    assert!(too_close(&b, 10, 10), "on a broken wall: still closed");
    // A hidden trap never closes a tile.
    let b = Battle::on(&[plan(Kind::GoldStorage, 30, 30), plan(Kind::Bomb, 10, 10)], vec![1; TROOPS.len()], 0);
    assert!(b.can_deploy(Troop::Fighter, 10, 10).is_ok());
}

#[test]
fn a_two_tile_gap_between_walls_is_closed_a_three_tile_gap_is_not() {
    let store = plan(Kind::GoldStorage, 30, 30);
    let b = Battle::on(&[store.clone(), plan(Kind::Wall, 10, 10), plan(Kind::Wall, 13, 10)], vec![1; TROOPS.len()], 0);
    assert!(too_close(&b, 11, 10) && too_close(&b, 12, 10), "a 2-tile gap between wall pieces is closed");
    let b = Battle::on(&[store, plan(Kind::Wall, 10, 10), plan(Kind::Wall, 14, 10)], vec![1; TROOPS.len()], 0);
    assert!(b.can_deploy(Troop::Fighter, 12, 10).is_ok(), "the middle of a 3-tile gap is open");
    assert!(too_close(&b, 11, 10) && too_close(&b, 13, 10));
}

/// Each outline run lies between a no-drop tile and a free one (or the map's
/// edge), and every such side is drawn exactly once: one merged outline.
fn check_outline(tiles: &[(i32, i32)], who: &str) {
    let mut on = vec![false; (GRID * GRID) as usize];
    for &(x, z) in tiles {
        on[(z * GRID + x) as usize] = true;
    }
    let at = |x: i32, z: i32| (0..GRID).contains(&x) && (0..GRID).contains(&z) && on[(z * GRID + x) as usize];
    let mut drawn = std::collections::BTreeMap::new();
    for (along_x, line, first, n) in mask_outline(&mask_strips(tiles)) {
        assert!(n >= 1);
        for k in first..first + n {
            *drawn.entry((along_x, line, k)).or_insert(0) += 1;
        }
    }
    let mut want = 0;
    for line in 0..=GRID {
        for k in 0..GRID {
            for along_x in [true, false] {
                let edge = if along_x { at(k, line) != at(k, line - 1) } else { at(line, k) != at(line - 1, k) };
                let got = drawn.get(&(along_x, line, k)).copied().unwrap_or(0);
                assert_eq!(got, u32::from(edge), "{who}: side {along_x} {line} {k}");
                want += u32::from(edge);
            }
        }
    }
    assert_eq!(drawn.len() as u32, want);
}

#[test]
fn the_outline_is_one_merged_border_round_the_true_no_drop_area() {
    // Two side by side: one rectangle round both, four straight runs.
    let b = Battle::on(&[plan(Kind::Cannon, 10, 10), plan(Kind::Cannon, 10 + Kind::Cannon.size() + 2, 10)], vec![1; TROOPS.len()], 0);
    let tiles = no_drop_tiles(&b.targets);
    assert_eq!(mask_outline(&mask_strips(&tiles)).len(), 4, "one rectangle");
    check_outline(&tiles, "pair");
    for bot in bots() {
        let b = Battle::on(&bot.plan(), vec![5; TROOPS.len()], 0);
        check_outline(&no_drop_tiles(&b.targets), &format!("bot {}", bot.id));
    }
}

/// The drawn mask is exactly the refused tiles (walls and their rings too).
#[test]
fn every_bot_mask_is_exactly_what_can_deploy_refuses() {
    for bot in bots() {
        let b = Battle::on(&bot.plan(), vec![5; TROOPS.len()], 0);
        let tiles = no_drop_tiles(&b.targets);
        for z in 0..GRID {
            for x in 0..GRID {
                assert_eq!(tiles.contains(&(x, z)), too_close(&b, x, z), "bot {} tile {x},{z}", bot.id);
            }
        }
    }
}

/// Free tiles on the map's outer ring (the edge tiles) of a layout's battle.
fn free_edge(b: &Battle) -> (usize, [usize; 4]) {
    let mut sides = [0; 4];
    let mut n = 0;
    for k in 0..GRID {
        for (side, (x, z)) in [(k, 0), (k, GRID - 1), (0, k), (GRID - 1, k)].into_iter().enumerate() {
            if b.can_deploy(Troop::Fighter, x, z).is_ok() {
                sides[side] += 1;
                n += 1;
            }
        }
    }
    (n, sides)
}

/// Every bot base (the 120 in public.bots, `bots()` is their seed) and every
/// campaign level stays attackable: most of the map's edge is free and each
/// side has room to drop.
#[test]
fn every_bot_and_campaign_layout_keeps_a_drop_edge() {
    let mut worst = usize::MAX;
    for bot in bots() {
        let b = Battle::on(&bot.plan(), vec![5; TROOPS.len()], 0);
        let (n, sides) = free_edge(&b);
        worst = worst.min(n);
        assert!(n * 2 >= (4 * GRID as usize), "bot {}: only {n} free edge tiles", bot.id);
        assert!(sides.iter().all(|&s| s >= 8), "bot {}: a side with almost no room {sides:?}", bot.id);
    }
    for c in 0..CAMPAIGN.len() {
        let b = Battle::on(&level_plan(c), vec![5; TROOPS.len()], 0);
        let (n, sides) = free_edge(&b);
        assert!(n * 2 >= (4 * GRID as usize) && sides.iter().all(|&s| s >= 8), "level {c}: {n} {sides:?}");
    }
    assert!(worst < usize::MAX);
}

/// The referee holds the same rule: a drop on or right beside a standing
/// wall is refused (and counted), two out lands, the yard's open middle lands.
#[test]
fn the_referee_refuses_a_drop_inside_the_wall_ring() {
    let mut p = vec![plan(Kind::GoldStorage, 20, 20)];
    p.extend(ring(16, 16, 26, 26).into_iter().map(|(x, z)| plan(Kind::Wall, x, z)));
    let raid = |x: i32, z: i32| Raid {
        plan: p.clone(),
        army: vec![1, 0, 0, 0, 0, 0, 0],
        troop_levels: vec![1; TROOPS.len()],
        spells: vec![0; SPELLS.len()],
        spell_levels: vec![1; SPELLS.len()],
        untimed: true,
        drops: vec![Drop { at: 0, act: Act::Troop(Troop::Fighter, x, z) }],
        ..Raid::default()
    };
    assert_eq!(referee::replay(&raid(20, 16)).1.refused, 1, "on the wall: refused");
    assert_eq!(referee::replay(&raid(20, 15)).1.refused, 1, "beside the wall: refused");
    assert_eq!(referee::replay(&raid(20, 14)).1.refused, 0, "two out: lands");
    assert_eq!(referee::replay(&raid(18, 24)).1.refused, 0, "inside, 2 from the wall and the store: lands");
}

/// A 3x3 store in a ring of walls (16..26), without the walls at `gaps`.
fn walled(gaps: &[(i32, i32)]) -> Vec<Plan> {
    let mut p = vec![plan(Kind::GoldStorage, 20, 20)];
    p.extend(ring(16, 16, 26, 26).into_iter().filter(|w| !gaps.contains(w)).map(|(x, z)| plan(Kind::Wall, x, z)));
    p
}

fn wall_alive(b: &Battle, x: i32, z: i32) -> bool {
    b.targets.iter().any(|t| t.kind == Kind::Wall && (t.x, t.z) == (x, z) && t.alive())
}

fn walls_hurt(b: &Battle) -> usize {
    b.targets.iter().filter(|t| t.kind == Kind::Wall && t.hp < t.max_hp).count()
}

fn run(b: &mut Battle) -> Option<End> {
    for _ in 0..=SCOUT_TICKS + BATTLE_TICKS {
        if let Some(end) = b.step() {
            return Some(end);
        }
    }
    None
}

#[test]
fn a_troop_walks_through_a_broken_wall_beside_it() {
    // The owner's case: the wall at 21,16 is broken; the troop lands right in
    // front of its neighbour 20,16. It walks in through the gap.
    for (x, troop) in [(20, Troop::Fighter), (22, Troop::Fighter), (20, Troop::Archer), (20, Troop::Brute)] {
        let mut b = Battle::on(&walled(&[]), vec![1; TROOPS.len()], 0);
        let gap = b.targets.iter().position(|t| t.kind == Kind::Wall && (t.x, t.z) == (21, 16)).unwrap();
        b.targets[gap].hp = 0;
        b.deploy(troop, x, 14).unwrap();
        assert_eq!(run(&mut b), Some(End::Destroyed), "{troop:?} from {x}");
        assert_eq!(walls_hurt(&b) - 1, 0, "{troop:?} from {x}: no standing wall touched");
    }
}

#[test]
fn a_troop_at_a_wall_leaves_it_when_the_wall_beside_it_falls() {
    // No gap: it starts on 20,16. Then the wall beside it falls (another
    // troop's work): it stops hitting its own and walks through.
    let mut b = Battle::on(&walled(&[]), vec![1; TROOPS.len()], 0);
    b.deploy(Troop::Fighter, 20, 14).unwrap();
    for _ in 0..200 {
        b.step();
    }
    let hit: Vec<(i32, i32)> = b.targets.iter().filter(|t| t.kind == Kind::Wall && t.hp < t.max_hp).map(|t| (t.x, t.z)).collect();
    assert_eq!(hit.len(), 1, "breaking one wall: {hit:?}");
    let (hx, hz) = hit[0];
    let beside = if hx > 16 { hx - 1 } else { hx + 1 };
    let w = b.targets.iter().position(|t| t.kind == Kind::Wall && (t.x, t.z) == (beside, hz)).unwrap();
    b.targets[w].hp = 0;
    assert_eq!(run(&mut b), Some(End::Destroyed));
    assert!(wall_alive(&b, hx, hz), "it left its half-broken wall at {hx},{hz} for the gap");
}

#[test]
fn a_closed_base_is_broken_into_and_a_far_gap_is_not_walked_round_to() {
    // Fully closed: a wall is broken.
    let mut b = Battle::on(&walled(&[]), vec![1; TROOPS.len()], 0);
    b.deploy(Troop::Fighter, 21, 10).unwrap();
    assert_eq!(run(&mut b), Some(End::Destroyed));
    assert!(b.targets.iter().any(|t| t.kind == Kind::Wall && !t.alive()), "a wall broken");
    // The only gap is on the far side (a long way round): it breaks in near.
    let mut b = Battle::on(&walled(&[(21, 26)]), vec![1; TROOPS.len()], 0);
    b.deploy(Troop::Fighter, 21, 10).unwrap();
    run(&mut b);
    assert!(b.targets.iter().any(|t| t.kind == Kind::Wall && t.z == 16 && !t.alive()), "broke the near wall");
    // A gap a few tiles along: it walks round to it.
    let mut b = Battle::on(&walled(&[(24, 16)]), vec![1; TROOPS.len()], 0);
    b.deploy(Troop::Fighter, 19, 10).unwrap();
    assert_eq!(run(&mut b), Some(End::Destroyed));
    assert_eq!(walls_hurt(&b), 0, "walked round to the gap");
    // The same battle twice is the same battle (client and referee agree).
    let play = || {
        let mut b = Battle::on(&walled(&[(26, 21)]), vec![4, 2, 0, 0, 0, 0, 0], 0);
        for i in 0..4 {
            b.deploy(Troop::Fighter, 10 + i, 10).unwrap();
        }
        b.deploy(Troop::Archer, 30, 33).unwrap();
        b.deploy(Troop::Archer, 31, 33).unwrap();
        run(&mut b);
        b
    };
    assert_eq!(play(), play());
}

#[test]
fn a_fallen_troop_lies_two_seconds_then_fades_in_one() {
    assert_eq!((BODY_LIE_TICKS, BODY_FADE_TICKS), (2 * TPS, TPS));
    assert_eq!(body_fade(1, BODY_LIE_TICKS, BODY_FADE_TICKS), 1.0);
    assert_eq!(body_fade(BODY_LIE_TICKS, BODY_LIE_TICKS, BODY_FADE_TICKS), 1.0);
    let mid = body_fade(BODY_LIE_TICKS + BODY_FADE_TICKS / 2, BODY_LIE_TICKS, BODY_FADE_TICKS);
    assert!((mid - 0.5).abs() < 0.01);
    assert_eq!(body_fade(BODY_LIE_TICKS + BODY_FADE_TICKS, BODY_LIE_TICKS, BODY_FADE_TICKS), 0.0);
    assert_eq!(body_fade(10_000, BODY_LIE_TICKS, BODY_FADE_TICKS), 0.0);
}

#[test]
fn raided_bases_show_a_fantasy_village_name() {
    let a = village_name("Resident 5254");
    assert!(!a.contains("Resident") && !a.is_empty(), "{a}");
    assert_eq!(a, village_name("Resident 5254"), "the same base, the same name");
    assert_eq!(village_name("Sir Bramwick"), "Sir Bramwick", "a chosen name is kept");
    assert_eq!(village_name(""), "A village");
    assert_eq!(village_name("Resident"), "Resident", "not the starting pattern: kept");
    let all: std::collections::BTreeSet<String> = (1000..10000).map(|n| village_name(&format!("Resident {n}"))).collect();
    assert!(all.len() > 2000, "{} names", all.len());
    // Every bot gets one.
    for bot in bots() {
        assert!(!village_name(&bot.name).starts_with("Resident"), "bot {}", bot.id);
    }
}

/// A closed ring of walls round (x0, z0)..=(x1, z1), with `gap` pieces left
/// out of its top side (x0 + 3 onward).
fn wall_ring(x0: i32, z0: i32, x1: i32, z1: i32, gap: i32) -> Vec<Plan> {
    let mut out = Vec::new();
    for x in x0..=x1 {
        if !(x0 + 3..x0 + 3 + gap).contains(&x) {
            out.push(plan(Kind::Wall, x, z0));
        }
        out.push(plan(Kind::Wall, x, z1));
    }
    for z in z0 + 1..z1 {
        out.push(plan(Kind::Wall, x0, z));
        out.push(plan(Kind::Wall, x1, z));
    }
    out
}

#[test]
fn a_walled_yard_with_an_open_middle_is_droppable_in_the_middle() {
    // Owner 12-09: walls are ringed too, but there is no fill: a closed
    // 16 x 11 walled yard with a Keep in one end still takes a drop on
    // ground 2+ tiles from every wall and building.
    let mut plans = vec![plan(Kind::TownHall, 25, 28)];
    plans.extend(wall_ring(15, 24, 30, 34, 0));
    let b = Battle::on(&plans, vec![1; TROOPS.len()], 0);
    assert!(b.can_deploy(Troop::Fighter, 19, 29).is_ok(), "the yard's open middle");
    assert!(too_close(&b, 16, 29), "inside, right beside the wall");
    assert!(too_close(&b, 14, 29), "outside, right beside the wall");
    assert!(b.can_deploy(Troop::Fighter, 13, 29).is_ok(), "outside, two out");
    assert!(too_close(&b, 24, 29), "in the Keep's ring");
    // The drawn border: each side between closed and open drawn exactly once
    // (the wall band's outer and inner edges, the Keep's island).
    let tiles = no_drop_tiles(&b.targets);
    check_outline(&tiles, "walled yard");
    let raid = |x: i32, z: i32| Raid {
        plan: plans.clone(),
        army: vec![1, 0, 0, 0, 0, 0, 0],
        troop_levels: vec![1; TROOPS.len()],
        spells: vec![0; SPELLS.len()],
        spell_levels: vec![1; SPELLS.len()],
        untimed: true,
        drops: vec![Drop { at: 0, act: Act::Troop(Troop::Fighter, x, z) }],
        ..Raid::default()
    };
    assert_eq!(referee::replay(&raid(19, 29)).1.refused, 0, "the yard's middle: lands");
    assert_eq!(referee::replay(&raid(16, 29)).1.refused, 1, "beside the wall: refused");
}

#[test]
fn destroying_buildings_and_walls_mid_raid_leaves_the_drop_area_unchanged() {
    // Owner 12-09 (Clash): the no-drop area is fixed when the raid starts.
    let mut plans = vec![plan(Kind::TownHall, 25, 28), plan(Kind::GoldStorage, 18, 27)];
    plans.extend(wall_ring(15, 24, 30, 34, 0));
    let mut b = Battle::on(&plans, vec![1; TROOPS.len()], 0);
    let start = no_drop_tiles(&b.targets);
    let refused = |b: &Battle| (0..GRID).flat_map(|z| (0..GRID).map(move |x| (x, z))).filter(|&(x, z)| too_close(b, x, z)).collect::<Vec<_>>();
    let refused_at_start = refused(&b);
    for t in b.targets.iter_mut().filter(|t| t.kind == Kind::GoldStorage || (t.kind == Kind::Wall && t.z == 24 && (18..23).contains(&t.x))) {
        t.hp = 0;
    }
    assert!(b.targets.iter().filter(|t| !t.alive()).count() >= 6, "a store and 5 wall pieces down");
    assert_eq!(no_drop_tiles(&b.targets), start, "the drawn border is unchanged");
    assert_eq!(refused(&b), refused_at_start, "the refused tiles are unchanged");
    // And in a real raid: troops break pieces, the border stays put.
    let mut b = Battle::on(&plans, vec![20, 0, 0, 0, 0, 0, 0], 0);
    for k in 0..20 {
        b.deploy(Troop::Fighter, 20 + k % 3, 21).unwrap();
    }
    for _ in 0..40 * TPS {
        if b.step().is_some() {
            break;
        }
    }
    assert!(b.targets.iter().any(|t| !t.alive()), "something fell");
    assert_eq!(no_drop_tiles(&b.targets), start);
}
