//! Drop strip (owner 12-10): a raid's battlefield runs `STRIP` (3) tiles past
//! the 44-tile plot on all four sides, open ground where troops, heroes and
//! spells may always land, like Clash's outer border. The red no-drop ring is
//! unchanged (one tile round every building and wall, fixed at the start):
//! a building on the plot's edge closes the strip tile beside it. Troops
//! dropped there walk in (breaking a wall on the plot's edge, never walking
//! through it), and a strip raid replays the same cached or not.
use exact_game::bin;
use village_logic::battle::*;
use village_logic::economy::*;
use village_logic::heroes::HEROES;
use village_logic::referee::{self, Act, Drop, Raid};
use village_logic::{mask_outline, mask_strips, no_drop_tiles};

fn plan(kind: Kind, x: i32, z: i32) -> Plan {
    Plan { kind, level: 1, x, z, gold: 100, elixir: 100 }
}

fn army(mix: &[(Troop, u32)]) -> Vec<u32> {
    let mut a = vec![0; TROOPS.len()];
    for &(t, n) in mix {
        a[t.index()] += n;
    }
    a
}

/// A Keep in the middle and nothing else.
fn lone_keep(reserve: Vec<u32>) -> Battle {
    Battle::on(&[plan(Kind::TownHall, 20, 20)], reserve, 0)
}

/// The middle of each side's strip, its outer edge, and the four corners.
fn strip_spots() -> Vec<(i32, i32)> {
    let (lo, hi) = (-STRIP, GRID + STRIP - 1);
    vec![(-1, 21), (lo, 21), (GRID, 21), (hi, 21), (21, -1), (21, lo), (21, GRID), (21, hi), (lo, lo), (hi, lo), (lo, hi), (hi, hi)]
}

#[test]
fn the_strip_is_three_tiles_on_every_side() {
    assert_eq!(STRIP, 3);
    assert_eq!(FIELD, GRID + 6);
    assert!(on_field(-3, -3) && on_field(GRID + 2, GRID + 2) && on_field(0, 0) && on_field(GRID - 1, GRID - 1));
    assert!(!on_field(-4, 0) && !on_field(0, -4) && !on_field(GRID + 3, 0) && !on_field(0, GRID + 3));
}

#[test]
fn troops_heroes_and_spells_land_in_the_strip_on_all_four_sides() {
    let b = lone_keep(vec![5; TROOPS.len()]).with_spells(vec![3], vec![1]).with_heroes(vec![1; HEROES.len()]);
    for (x, z) in strip_spots() {
        for &t in TROOPS.iter() {
            assert_eq!(b.can_deploy(t, x, z), Ok(()), "{t:?} at {x},{z}");
        }
        assert_eq!(b.can_cast(SPELLS[0], x, z), Ok(()), "spell at {x},{z}");
        for &h in HEROES.iter() {
            assert_eq!(b.can_deploy_hero(h, x, z), Ok(()), "{h:?} at {x},{z}");
        }
    }
}

#[test]
fn beyond_the_strip_is_refused_for_troops_heroes_and_spells() {
    let b = lone_keep(vec![5; TROOPS.len()]).with_spells(vec![3], vec![1]).with_heroes(vec![1; HEROES.len()]);
    let (lo, hi) = (-STRIP - 1, GRID + STRIP);
    for (x, z) in [(lo, 21), (hi, 21), (21, lo), (21, hi), (lo, lo), (hi, hi), (-40, 5), (5, 400)] {
        assert_eq!(b.can_deploy(Troop::Fighter, x, z), Err("Off the map".into()), "{x},{z}");
        assert_eq!(b.can_cast(SPELLS[0], x, z), Err("Off the map".into()), "spell {x},{z}");
        assert_eq!(b.can_deploy_hero(HEROES[0], x, z), Err("Off the map".into()), "hero {x},{z}");
    }
    let mut b = b;
    assert!(b.deploy(Troop::Fighter, lo, 21).is_err());
    assert!(b.cast(SPELLS[0], hi, 21).is_err());
    assert!(b.units.is_empty() && b.deployed == 0 && b.cast == 0);
}

#[test]
fn the_red_ring_of_a_building_or_wall_on_the_plot_edge_reaches_one_tile_into_the_strip() {
    let keep = plan(Kind::TownHall, 20, 20);
    let s = Kind::Cannon.size();
    let b = Battle::on(
        &[keep, plan(Kind::Cannon, 0, 10), plan(Kind::Cannon, GRID - s, 30), plan(Kind::Wall, 15, 0), plan(Kind::Wall, 30, GRID - 1)],
        vec![5; TROOPS.len()],
        0,
    );
    let close = |x: i32, z: i32| matches!(b.can_deploy(Troop::Fighter, x, z), Err(e) if e.starts_with("Too close"));
    // West: the Cannon at x 0 closes x -1 beside it (and its corners), not x -2.
    for z in 9..10 + s + 1 {
        assert!(close(-1, z), "-1,{z}");
        assert!(b.can_deploy(Troop::Fighter, -2, z).is_ok(), "-2,{z}");
    }
    assert!(b.can_deploy(Troop::Fighter, -1, 8).is_ok() && b.can_deploy(Troop::Fighter, -1, 10 + s + 1).is_ok());
    // East, north, south likewise.
    assert!(close(GRID, 30) && b.can_deploy(Troop::Fighter, GRID + 1, 30).is_ok());
    assert!(close(15, -1) && close(14, -1) && close(16, -1) && b.can_deploy(Troop::Fighter, 15, -2).is_ok());
    assert!(close(30, GRID) && b.can_deploy(Troop::Fighter, 30, GRID + 1).is_ok());
    // A spell still lands there (spells cast anywhere).
    let b2 = b.clone().with_spells(vec![1], vec![1]);
    assert!(b2.can_cast(SPELLS[0], -1, 10).is_ok());
    // The drawn mask says exactly what can_deploy says, over the whole battlefield.
    let tiles = no_drop_tiles(&b.targets);
    for z in -STRIP..GRID + STRIP {
        for x in -STRIP..GRID + STRIP {
            assert_eq!(tiles.contains(&(x, z)), close(x, z), "mask at {x},{z}");
        }
    }
    assert!(tiles.contains(&(-1, 10)) && tiles.contains(&(15, -1)));
    // The outline closes round the strip part too: every side drawn once.
    let mut sides = std::collections::BTreeMap::new();
    for (along_x, line, first, n) in mask_outline(&mask_strips(&tiles)) {
        for k in first..first + n {
            *sides.entry((along_x, line, k)).or_insert(0) += 1;
        }
    }
    assert!(sides.values().all(|&n| n == 1));
    // The Cannon's ring's west side lies on x = -1 (in the strip), not on the plot's edge.
    assert_eq!(sides.get(&(false, -1, 10)), Some(&1));
    assert_eq!(sides.get(&(false, 0, 10)), None, "no line along the plot's edge there");
}

#[test]
fn a_free_plot_edge_draws_no_red_line_at_the_plot_edge() {
    // A building two tiles in: its ring reaches the plot's edge row and the
    // outline runs round it, never along the plot's edge beyond it.
    let b = Battle::on(&[plan(Kind::TownHall, 20, 20), plan(Kind::Cannon, 1, 10)], vec![1; TROOPS.len()], 0);
    let tiles = no_drop_tiles(&b.targets);
    assert!(tiles.contains(&(0, 10)) && !tiles.contains(&(-1, 10)));
    let outline = mask_outline(&mask_strips(&tiles));
    // The ring's west side is on x = 0 (between the strip and the plot), just its own rows.
    let west: Vec<_> = outline.iter().filter(|o| !o.0 && o.1 == 0).collect();
    assert_eq!(west.len(), 1);
    assert_eq!((west[0].2, west[0].3), (9, Kind::Cannon.size() + 2));
}

/// Plays `b` to its end with `drops` (step, troop, x, z); returns the battle.
fn play(mut b: Battle, drops: &[(u32, Troop, i32, i32)]) -> Battle {
    let mut next = 0;
    let mut steps = 0;
    while !b.over && steps < referee::MAX_STEPS {
        while let Some(&(_, t, x, z)) = drops.get(next).filter(|d| d.0 <= steps) {
            b.deploy(t, x, z).unwrap_or_else(|e| panic!("drop {next} at {x},{z}: {e}"));
            next += 1;
        }
        b.step();
        steps += 1;
    }
    b
}

#[test]
fn ground_and_flying_troops_dropped_in_the_strip_walk_in_from_every_side() {
    for (x, z) in strip_spots() {
        for t in [Troop::Fighter, Troop::Archer, Troop::Brute, Troop::Balloon, Troop::Wizard, Troop::Looter] {
            let mut b = lone_keep(army(&[(t, 1)]));
            b.troop_levels = vec![3; TROOPS.len()];
            b.untimed = true;
            b.deploy(t, x, z).unwrap();
            let mut hit = false;
            for _ in 0..BATTLE_TICKS {
                b.step();
                if b.targets[0].hp < b.targets[0].max_hp {
                    hit = true;
                    break;
                }
                if b.over {
                    break;
                }
            }
            assert!(hit, "{t:?} from {x},{z} reached the Keep and hit it");
        }
    }
}

#[test]
fn a_troop_in_the_strip_breaks_a_wall_on_the_plot_edge_never_walks_through_it() {
    // Walls all round the plot's edge row, a Keep in the middle.
    let mut p = vec![plan(Kind::TownHall, 20, 20)];
    for i in 0..GRID {
        p.push(plan(Kind::Wall, i, 0));
        p.push(plan(Kind::Wall, i, GRID - 1));
        if i > 0 && i < GRID - 1 {
            p.push(plan(Kind::Wall, 0, i));
            p.push(plan(Kind::Wall, GRID - 1, i));
        }
    }
    for (x, z) in [(-3, 21), (GRID + 2, 21), (21, -3), (21, GRID + 2), (-3, -3), (GRID + 2, GRID + 2)] {
        let mut b = Battle::on(&p, army(&[(Troop::Fighter, 1)]), 0);
        b.untimed = true;
        assert!(b.can_deploy(Troop::Fighter, -1, 21).is_err(), "the walls' ring closes the strip's first tile");
        b.deploy(Troop::Fighter, x, z).unwrap();
        let mut broke = false;
        for _ in 0..BATTLE_TICKS {
            let walls_up = b.targets.iter().all(|t| t.kind != Kind::Wall || t.alive());
            let u = &b.units[0];
            if walls_up {
                // Still outside the wall row it stands at (tile 0 or 43 lines).
                let inside = |v: i64| v > 1000 && v < i64::from(GRID - 1) * 1000;
                assert!(!(inside(u.x) && inside(u.z)), "from {x},{z}: walked through a standing wall to {},{}", u.x, u.z);
            } else {
                broke = true;
            }
            if b.targets[0].hp < b.targets[0].max_hp || !u.alive() {
                break;
            }
            b.step();
        }
        assert!(broke, "from {x},{z}: it broke a wall to get in");
        assert!(b.targets[0].hp < b.targets[0].max_hp, "from {x},{z}: then reached the Keep");
    }
}

/// Strip drops all round, one every `gap` steps.
fn strip_drops(b: &Battle, a: &[u32], gap: u32) -> Vec<(u32, Troop, i32, i32)> {
    let mut ring = Vec::new();
    for i in -STRIP..GRID + STRIP {
        for d in 0..STRIP {
            ring.extend([(i, -1 - d), (i, GRID + d), (-1 - d, i), (GRID + d, i)]);
        }
    }
    ring.retain(|&(x, z)| b.can_deploy(Troop::Fighter, x, z).is_ok());
    assert!(!ring.is_empty());
    let mut out = Vec::new();
    let mut n = 0u32;
    for (i, &count) in a.iter().enumerate() {
        for _ in 0..count {
            out.push((n * gap, TROOPS[i], ring[(n as usize * 13) % ring.len()].0, ring[(n as usize * 13) % ring.len()].1));
            n += 1;
        }
    }
    out
}

#[test]
fn strip_raids_on_every_camp_play_the_same_cached_or_not_and_the_referee_agrees() {
    let a = army(&[(Troop::Brute, 6), (Troop::Archer, 8), (Troop::Sapper, 4), (Troop::Balloon, 3), (Troop::Wizard, 4), (Troop::Looter, 6), (Troop::Fighter, 10)]);
    let mut destroyed = 0;
    for c in 0..CAMPAIGN.len() {
        let keep = CAMPAIGN[c].keep;
        let levels: Vec<u8> = TROOPS.iter().map(|t| t.top_with_hall(keep)).collect();
        let p = campaign_plan(c, 0, 0);
        let mut b = Battle::on(&p, a.clone(), 0);
        b.troop_levels = levels.clone();
        b.untimed = true;
        b.camp = c as u32;
        let drops = strip_drops(&b, &a, 3);
        let cached = play(b.clone(), &drops);
        let plain = play(b.clone().uncached(), &drops);
        assert!(bin::to_vec(&cached) == bin::to_vec(&plain), "L{}: cached and uncached differ", c + 1);
        // The referee, from the drop log alone.
        let raid = Raid {
            plan: p,
            looted: 0,
            army: a.clone(),
            troop_levels: levels,
            spells: vec![],
            spell_levels: vec![],
            untimed: true,
            camp: c as u32,
            drops: drops.iter().map(|&(at, t, x, z)| Drop { at, act: Act::Troop(t, x, z) }).collect(),
        };
        let (replayed, out) = referee::replay(&raid);
        assert_eq!(out.refused, 0, "L{}: the referee accepts every strip drop", c + 1);
        assert_eq!(replayed, cached, "L{}: the referee's battle is the game's", c + 1);
        destroyed += out.destroyed;
        assert!(out.destroyed > 0, "L{}: the strip army did damage", c + 1);
    }
    println!("42 strip raids: {destroyed} buildings destroyed; cached = uncached = referee");
}

/// The server's drop check (pvp_judge, migration 026) takes the same
/// battlefield: a strip drop is never thrown away before the referee.
#[test]
fn the_servers_drop_bounds_match_the_strip() {
    let sql = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../supabase/migrations/026_drop_strip.sql")).expect("026");
    let want = format!("dx not between {} and {} or dz not between {} and {}", -STRIP, GRID + STRIP - 1, -STRIP, GRID + STRIP - 1);
    assert!(sql.contains(&want), "026 checks {want}");
    assert!(!sql.contains("between 0 and 43"), "no old bound left");
}
