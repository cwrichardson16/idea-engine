//! Battle rules (SPEC-2 G5): whole-number, deterministic, always ends.
use village_logic::battle::*;
use village_logic::economy::*;

fn run(b: &mut Battle) -> End {
    // (Campaign levels have no clock: room for a long fight.)
    for _ in 0..=4 * (SCOUT_TICKS + BATTLE_TICKS) {
        if let Some(end) = b.step() {
            return end;
        }
    }
    panic!("the battle never ended");
}

fn plan(kind: Kind, x: i32, z: i32) -> Plan {
    Plan { kind, level: 1, x, z, gold: 0, elixir: 0 }
}

#[test]
fn fighters_clear_the_bandit_camp_and_take_all_its_loot() {
    let mut b = Battle::new(0, vec![12, 0, 0], 0);
    for i in 0..12 {
        b.deploy(Troop::Fighter, 0, 16 + i).unwrap();
    }
    assert_eq!(run(&mut b), End::Destroyed);
    assert_eq!((b.percent(), b.stars()), (100, 3));
    let (gold, elixir) = level_plan(0).iter().fold((0, 0), |(g, e), p| (g + p.gold, e + p.elixir));
    assert_eq!((b.gold, b.elixir), (gold, elixir));
    assert_eq!((gold, elixir), (CAMPAIGN[0].gold, CAMPAIGN[0].grain), "Clash's first goblin level");
}

#[test]
fn a_replay_gives_no_loot_from_buildings_already_looted() {
    // The Keep and the first store (the plan's first two holders) spent.
    let mut b = Battle::new(0, vec![12, 0, 0], 0b011);
    for i in 0..12 {
        b.deploy(Troop::Fighter, 0, 16 + i).unwrap();
    }
    run(&mut b);
    let rest = level_plan(0)[2..].iter().fold(0, |g, p| g + p.gold + p.elixir);
    assert_eq!(b.gold + b.elixir, rest);
}

#[test]
fn a_cannon_shoots_troops_in_range_and_ignores_them_out_of_range() {
    let mut b = Battle::on(&[plan(Kind::Cannon, 20, 20)], vec![0, 0, 1], 0);
    b.deploy(Troop::Brute, 0, 0).unwrap();
    let (full, ..) = stats(Troop::Brute);
    // Far away (over 20 tiles), it is not shot while it walks in.
    for _ in 0..60 {
        b.step();
    }
    assert_eq!(b.units[0].hp, full);
    let end = run(&mut b);
    // Clash: a level-1 Giant (400 HP, 12 a second) beats a lone level-1
    // Cannon (300 HP, 7 a second), but not unhurt.
    assert_eq!(end, End::Destroyed, "one Lancer takes down a lone Ballista");
    assert!(b.units[0].hp < full, "but it was shot on the way");
}

#[test]
fn a_brute_goes_for_defenses_first() {
    let layout = [plan(Kind::GoldStorage, 3, 3), plan(Kind::Cannon, 20, 20)];
    let mut b = Battle::on(&layout, vec![0, 0, 1], 0);
    b.deploy(Troop::Brute, 1, 1).unwrap();
    for _ in 0..30 {
        b.step();
    }
    assert_eq!(b.units[0].target, Some(1), "walks past the storage to the cannon");
    let mut b2 = b.clone();
    while b2.targets[1].alive() && !b2.over {
        b2.step();
        assert_eq!(b2.targets[0].hp, b2.targets[0].max_hp, "storage untouched while the cannon stands");
    }
}

#[test]
fn stars_and_percent_follow_what_is_destroyed() {
    let five = [
        plan(Kind::TownHall, 20, 20),
        plan(Kind::GoldMine, 5, 5),
        plan(Kind::ElixirCollector, 10, 5),
        plan(Kind::GoldStorage, 15, 5),
        plan(Kind::ElixirStorage, 30, 5),
    ];
    let mut b = Battle::on(&five, vec![0, 0, 0], 0);
    assert_eq!((b.percent(), b.stars()), (0, 0));
    b.targets[1].hp = 0;
    b.targets[2].hp = 0;
    b.targets[3].hp = 0;
    assert_eq!((b.percent(), b.stars()), (60, 1));
    b.targets[0].hp = 0; // the Town Hall
    assert_eq!(b.stars(), 2);
    b.targets[4].hp = 0;
    assert_eq!((b.percent(), b.stars()), (100, 3));
    // Clash rounds up: 1 of 3 is 34%, and 1 of 2 already makes the 50% star.
    let mut b = Battle::on(&[plan(Kind::Cannon, 0, 0), plan(Kind::Cannon, 5, 0), plan(Kind::Cannon, 10, 0)], vec![0, 0, 0], 0);
    b.targets[0].hp = 0;
    assert_eq!(b.percent(), 34);
    let mut b = Battle::on(&[plan(Kind::GoldMine, 0, 0), plan(Kind::GoldMine, 5, 0)], vec![0, 0, 0], 0);
    b.targets[0].hp = 0;
    assert_eq!((b.percent(), b.stars()), (50, 1));
}

#[test]
fn the_clock_waits_30_seconds_for_the_first_drop() {
    // (A raid between players; single-player levels have no clock.)
    let mut b = Battle::on(&[plan(Kind::Cannon, 20, 20)], vec![1, 0, 0], 0);
    for _ in 0..TPS * 10 {
        b.step();
    }
    assert!(b.scouting());
    assert_eq!((b.tick, b.ticks_left()), (0, SCOUT_TICKS - TPS * 10));
    b.deploy(Troop::Fighter, 0, 0).unwrap();
    b.step();
    assert!(!b.scouting());
    assert_eq!(b.ticks_left(), BATTLE_TICKS - 1, "the 3 minutes start at the first drop");
    // Nothing dropped: the 3 minutes start when the 30 s run out.
    let mut b = Battle::on(&[plan(Kind::Cannon, 20, 20)], vec![1, 0, 0], 0);
    for _ in 0..SCOUT_TICKS {
        b.step();
    }
    assert!(!b.scouting());
    assert_eq!(b.ticks_left(), BATTLE_TICKS);
}

#[test]
fn a_defense_keeps_shooting_one_troop_until_it_leaves_range() {
    // Two Footmen walk at a Ballista side by side; the first one it aims at
    // takes every shot until it falls, even when the other comes nearer.
    let mut b = Battle::on(&[plan(Kind::Cannon, 20, 20)], vec![2, 0, 0], 0);
    b.deploy(Troop::Fighter, 10, 21).unwrap();
    b.deploy(Troop::Fighter, 31, 21).unwrap();
    let mut first = None;
    for _ in 0..SCOUT_TICKS + BATTLE_TICKS {
        b.step();
        let aim = b.targets[0].aim;
        if aim != 0 {
            let who = *first.get_or_insert(aim);
            if b.units[who as usize - 1].alive() {
                assert_eq!(aim, who, "switched while its target still stood in range");
            } else {
                break;
            }
        }
        if b.over {
            break;
        }
    }
    assert!(first.is_some(), "it shot");
}

#[test]
fn the_same_drops_give_the_same_fight() {
    let fight = || {
        let mut b = Battle::new(2, vec![10, 8, 2], 0);
        for i in 0..10 {
            b.deploy(Troop::Fighter, i, 0).unwrap();
        }
        for i in 0..8 {
            b.deploy(Troop::Archer, GRID - 1, i * 3).unwrap();
        }
        b.deploy(Troop::Brute, 0, GRID - 1).unwrap();
        b.deploy(Troop::Brute, 1, GRID - 1).unwrap();
        let end = run(&mut b);
        (end, b)
    };
    assert_eq!(fight(), fight());
}

#[test]
fn every_battle_ends_in_time_even_with_nothing_dropped() {
    // A raid between players (timed): the clock ends it.
    let mut b = Battle::on(&level_plan(3), vec![5, 5, 1], 0);
    assert_eq!(run(&mut b), End::Time);
    assert_eq!(b.tick, BATTLE_TICKS);
}

#[test]
fn troops_dropped_on_one_tile_spread_out() {
    let mut b = Battle::new(0, vec![10, 0, 0], 0);
    for _ in 0..10 {
        b.deploy(Troop::Fighter, 1, 1).unwrap();
    }
    for _ in 0..30 {
        b.step();
    }
    let mut spots: Vec<(i64, i64)> = b.units.iter().map(|u| (u.x, u.z)).collect();
    spots.sort();
    spots.dedup();
    assert_eq!(spots.len(), 10, "no two troops share a spot");
}

#[test]
fn drops_inside_the_red_border_or_off_the_map_are_refused() {
    let b = Battle::new(0, vec![1, 0, 0], 0);
    // One tile round the Keep is the border.
    let (kx, kz) = (b.targets[0].x, b.targets[0].z);
    assert_eq!(b.can_deploy(Troop::Fighter, kx - 1, kz - 1), Err("Too close: drop outside the red border".into()));
    assert_eq!(b.can_deploy(Troop::Fighter, -STRIP - 1, 0), Err("Off the map".into()));
    assert!(b.can_deploy(Troop::Fighter, -1, 0).is_ok(), "the drop strip round the plot");
    assert_eq!(b.can_deploy(Troop::Archer, 0, 0), Err("No Bowmen left".into()));
    assert!(b.can_deploy(Troop::Fighter, 0, 0).is_ok());
}

#[test]
fn a_player_village_becomes_a_raidable_layout() {
    let town = Town::bare();
    let layout = plans_from_town(&town);
    assert!(layout.iter().any(|p| p.kind == Kind::TownHall));
    let b = Battle::on(&layout, vec![1, 0, 0], 0);
    assert_eq!(b.targets.len(), layout.len());
}

#[test]
fn raids_keep_best_stars_mark_loot_and_cap_it_by_storage() {
    let mut t = Town::bare();
    t.gold = 900; // the starting cap is 1000
    let kept = t.record_raid(1, 2, 500, 50);
    assert_eq!(kept, (100, 50), "only what fits is kept");
    // What didn't fit is lost, but the level still gave it up (Clash).
    assert_eq!((t.gold, t.stars[1], t.taken_gold[1], t.taken_grain[1]), (1000, 2, 500, 50));
    t.record_raid(1, 1, 0, 30);
    assert_eq!((t.stars[1], t.taken_grain[1]), (2, 80), "best stars stay, taken loot adds up");
}

#[test]
fn the_campaign_round_trips_and_an_army_era_save_still_loads() {
    let mut t = Town::bare();
    t.record_raid(0, 3, 100, 0);
    let back = Town::decode(&t.encode()).unwrap();
    assert_eq!(back, t);
    // A save from before the campaign existed (army sections only).
    let army_era = "500,500,50,0,2;1,0,1,13,13,0,0,0,0#0,0,0,0#";
    let old = Town::decode(army_era).unwrap();
    assert_eq!((old.stars, old.taken_gold), (vec![0; CAMP_COUNT], vec![0; CAMP_COUNT]));
    // Too many stars are clamped to 3 (step 1: clamp, never refuse); a stray
    // extra section is not a village.
    let mut bad = t.encode();
    assert!(bad.contains("#3,0,0,"));
    bad = bad.replacen("#3,0,0,", "#4,0,0,", 1);
    assert_eq!(Town::decode(&bad).unwrap().stars[0], 3);
    assert!(Town::decode(&format!("{}#1", t.encode())).is_none());
}

/// SPEC-3 T0: every level is affordable within the storage you can have when it unlocks,
/// and maxing the village is weeks of builder time, not an afternoon.
#[test]
fn eight_levels_are_affordable_and_take_weeks() {
    use village_logic::economy::*;
    let cap = |th: u8| -> u32 {
        let (g, _) = Kind::TownHall.holds(th);
        let store = Kind::GoldStorage.max_level_at(th);
        g + Kind::GoldStorage.max_count(th) as u32 * Kind::GoldStorage.holds(store).0
    };
    for k in KINDS {
        for level in 1..=k.max_level() {
            let (_, cost) = k.cost(level);
            // A level is bought at the first Keep that allows it; the Keep's own level L at L-1.
            let th = if k == Kind::TownHall { level.saturating_sub(1).max(1) } else { k.keep_for(level) };
            assert!(cost <= cap(th), "{k:?} level {level} costs {cost}, cap at TH{th} is {}", cap(th));
        }
    }
    let mut secs: u64 = 0;
    for k in KINDS {
        let n = k.max_count(MAX_LEVEL) as u64;
        secs += n * (1..=k.max_level()).map(|l| k.build_secs(l)).sum::<u64>();
    }
    let builder_days = secs as f64 / 2.0 / 86400.0;
    assert!((5.0..30.0).contains(&builder_days), "{builder_days:.1} days with 2 builders");
}
