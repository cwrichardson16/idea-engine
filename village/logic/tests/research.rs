//! ROADMAP step 5.5 chunk 3: the Scholar's Hall (Clash's Laboratory) and
//! troop research, with Clash's numbers (CLASH-NUMBERS-ECONOMY.md 8,
//! CLASH-NUMBERS-COMBAT.md 1.3-1.4): the Hall per Keep, research cost, time
//! and Hall level per troop level, one at a time, finish now in Crowns,
//! cancel for half, raids use researched levels, and the save.
use exact_game::*;
use village_logic::battle::*;
use village_logic::economy::*;
use village_logic::*;

/// A bare village raised to Keep `th`, with big Granaries full of grain, a
/// Barracks at level 3 (every troop unlocked) and, from Keep 3, a Scholar's
/// Hall at `hall` (0: none).
fn town_at(th: u8, hall: u8) -> Town {
    let mut t = Town::bare();
    for _ in 1..th {
        t.dev_town_hall(0);
    }
    // The Keep's trickle stays paused, so only what the tests do moves grain.
    t.buildings[0].mark = TRICKLE_PAUSED;
    let store = Kind::ElixirStorage.max_level_at(th);
    let add = |t: &mut Town, kind, level, x, z| {
        t.buildings.push(Building { id: t.next_id, kind, level, x, z, ..Building::default() });
        t.next_id += 1;
    };
    add(&mut t, Kind::ElixirStorage, store, 0, 0);
    add(&mut t, Kind::ElixirStorage, store, 40, 40);
    add(&mut t, Kind::Barracks, 3, 0, 40);
    if hall > 0 {
        add(&mut t, Kind::Lab, hall, 30, 5);
    }
    t.elixir = t.caps().1;
    t
}

fn hall_id(t: &Town) -> u32 {
    t.buildings.iter().find(|b| b.kind == Kind::Lab).unwrap().id
}

#[test]
fn the_hall_has_clashs_laboratory_numbers() {
    let per_keep = |f: &dyn Fn(u8) -> usize| (1..=8).map(f).collect::<Vec<_>>();
    assert_eq!(per_keep(&|th| Kind::Lab.max_count(th)), [0, 0, 1, 1, 1, 1, 1, 1]);
    assert_eq!(per_keep(&|th| Kind::Lab.max_level_at(th) as usize), [0, 0, 1, 2, 3, 4, 5, 6]);
    assert_eq!(Kind::Lab.unlocks_at(), 3);
    assert_eq!(Kind::Lab.size(), 3);
    let costs: Vec<(Res, u32, u64)> = (1..=6).map(|l| (Kind::Lab.cost(l).0, Kind::Lab.cost(l).1, Kind::Lab.build_secs(l))).collect();
    assert_eq!(
        costs,
        [
            (Res::Elixir, 5_000, 60),
            (Res::Elixir, 25_000, 1800),
            (Res::Elixir, 50_000, 7200),
            (Res::Elixir, 100_000, 14_400),
            (Res::Elixir, 200_000, 28_800),
            (Res::Elixir, 400_000, 57_600),
        ]
    );
    assert_eq!((1..=6).map(|l| building_hp(Kind::Lab, l) / HP).collect::<Vec<_>>(), [500, 550, 600, 650, 700, 750]);
    // Built with a mason, from the Build list, at Keep 3.
    let mut t = town_at(3, 0);
    assert!(town_at(2, 0).can_buy(Kind::Lab).is_err());
    let id = t.place(Kind::Lab, 30, 5, 0).unwrap();
    assert!(t.get(id).unwrap().busy());
    t.settle(60_000);
    assert_eq!(t.hall_level(), 1);
}

#[test]
fn research_costs_times_and_hall_levels_are_clashs() {
    // (cost, seconds, Hall level) to reach levels 2-5: Barbarian, Archer, Giant.
    let table = |t: Troop| (2..=5).map(|l| t.research(l).unwrap()).collect::<Vec<_>>();
    assert_eq!(table(Troop::Fighter), [(10_000, 1800, 1), (50_000, 3600, 3), (130_000, 7200, 5), (300_000, 14_400, 6)]);
    assert_eq!(table(Troop::Archer), [(20_000, 3600, 1), (80_000, 7200, 3), (200_000, 10_800, 5), (500_000, 28_800, 6)]);
    assert_eq!(table(Troop::Brute), [(40_000, 7200, 2), (150_000, 14_400, 4), (400_000, 21_600, 5), (800_000, 43_200, 6)]);
    assert_eq!(Troop::Fighter.research(1), None);
    assert_eq!(Troop::Fighter.research(6), None);
    // Highest level per Keep (COMBAT 1.3): Hall level per Keep → troop top.
    let top = |t: Troop| (1..=8).map(|th| t.top_with_hall(Kind::Lab.max_level_at(th))).collect::<Vec<_>>();
    assert_eq!(top(Troop::Fighter), [1, 1, 2, 2, 3, 3, 4, 5]);
    assert_eq!(top(Troop::Archer), [1, 1, 2, 2, 3, 3, 4, 5]);
    assert_eq!(top(Troop::Brute), [1, 1, 1, 2, 2, 3, 4, 5]);
}

#[test]
fn research_runs_one_at_a_time_on_its_own_timer() {
    let mut t = town_at(4, 2);
    assert_eq!(t.army_levels(), [1, 1, 1, 1, 1, 1, 1]);
    // Not a mason's job: with every mason busy, research still starts.
    let barracks = t.buildings.iter().find(|b| b.kind == Kind::Barracks).unwrap().id;
    t.upgrade(barracks, 0).unwrap();
    assert_eq!(t.builders_free(), 0);
    let grain = t.elixir;
    t.start_research(Troop::Fighter, 0).unwrap();
    assert_eq!(t.elixir, grain - 10_000, "paid in grain");
    assert_eq!(t.research, Some(Troop::Fighter));
    assert_eq!(t.research_left(0), 1800);
    // One at a time.
    assert_eq!(t.can_research(Troop::Archer), Err("Already researching Spearman".into()));
    assert!(t.start_research(Troop::Archer, 1000).is_err());
    // The Hall can't be upgraded while it researches.
    assert!(t.can_upgrade(hall_id(&t)).unwrap_err().starts_with("Researching Spearman"));
    // Not done a second early; done on time.
    t.settle(1_799_000);
    assert_eq!(t.troop_level(Troop::Fighter), 1);
    t.settle(1_800_000);
    assert_eq!((t.troop_level(Troop::Fighter), t.research), (2, None));
    // Level 3 needs Hall 3; Lancer 2 needs Hall 2 (this one).
    assert_eq!(t.can_research(Troop::Fighter), Err("Needs Scholar's Hall level 3".into()));
    assert_eq!(t.can_research(Troop::Brute), Ok(()));
    // No research while the Hall is being upgraded.
    let mut u = town_at(5, 2);
    u.upgrade(hall_id(&u), 0).unwrap();
    assert_eq!(u.can_research(Troop::Fighter), Err("The Scholar's Hall is being upgraded".into()));
    // No Hall, no research; short of grain says so.
    assert_eq!(town_at(2, 0).can_research(Troop::Fighter), Err("Build a Scholar's Hall first".into()));
    let mut poor = town_at(3, 1);
    poor.elixir = 9_999;
    assert_eq!(poor.can_research(Troop::Fighter), Err("Need 10 000 grain".into()));
    // A troop the Barracks hasn't unlocked can't be researched.
    let mut b1 = town_at(4, 2);
    b1.buildings.iter_mut().find(|b| b.kind == Kind::Barracks).unwrap().level = 2;
    assert_eq!(b1.can_research(Troop::Brute), Err("Needs Barracks level 3".into()));
}

#[test]
fn finish_now_costs_clashs_crowns_and_cancel_gives_half_back() {
    let mut t = town_at(3, 1);
    t.gems = 1000;
    t.start_research(Troop::Archer, 0).unwrap();
    // 1 h left = 20 Crowns; half an hour in, 30 min left = Clash's curve.
    assert_eq!(t.research_skip_cost(0), Some(gems_for(3600)));
    assert_eq!(gems_for(3600), 20);
    assert_eq!(t.research_skip_cost(1_800_000), Some(gems_for(1800)));
    t.finish_research(1_800_000).unwrap();
    assert_eq!(t.gems, 1000 - gems_for(1800));
    assert_eq!((t.troop_level(Troop::Archer), t.research), (2, None));
    assert_eq!(t.research_skip_cost(1_800_000), None);
    // Too few Crowns: refused, nothing changes.
    t.start_research(Troop::Fighter, 1_800_000).unwrap();
    t.gems = 0;
    assert_eq!(t.finish_research(1_800_000), Err(format!("Need {} Crowns", gems_for(1800))));
    assert_eq!(t.research, Some(Troop::Fighter));
    // Cancel: half the grain back, the troop stays at its level.
    let before = t.elixir;
    assert_eq!(t.cancel_research(1_800_000), Ok(5_000));
    assert_eq!((t.elixir, t.research, t.troop_level(Troop::Fighter)), (before + 5_000, None, 1));
    assert!(t.cancel_research(1_800_000).is_err());
}

#[test]
fn raids_use_researched_levels_and_camps_keep_theirs() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(1.0);
    let mut t = town_at(5, 3);
    t.troop_levels = vec![3, 2, 1];
    t.buildings.push(Building { id: t.next_id, kind: Kind::ArmyCamp, level: 1, x: 10, z: 30, ..Building::default() });
    t.next_id += 1;
    t.army = vec![3, 3, 0];
    sim.world_mut().insert_resource(t);
    command(sim.world_mut(), "attack 0");
    command(sim.world_mut(), "tap 0 0");
    let f = sim.world().resource::<fight::Fight>();
    let b = f.battle.as_ref().expect("raiding");
    assert_eq!(b.troop_levels, [3, 2, 1, 1, 1, 1, 1]);
    assert_eq!((b.level_of(Troop::Fighter), b.level_of(Troop::Archer), b.level_of(Troop::Brute)), (3, 2, 1));
    assert_eq!(b.units[0].hp, troop_stats(Troop::Fighter, 3).0, "a level-3 Spearman: 65 hit points");
    assert_eq!(troop_stats(Troop::Fighter, 3).0, 65 * HP);
    // The camp's buildings are the same as a level-1 army meets.
    let plain = Battle::camp(0, 5, 1, vec![3, 3, 0], 0);
    assert_eq!(b.targets.iter().map(|t| (t.kind, t.level, t.max_hp)).collect::<Vec<_>>(), plain.targets.iter().map(|t| (t.kind, t.level, t.max_hp)).collect::<Vec<_>>());
    // A stronger army does better than the same army at level 1 (same drops).
    let go = |levels: Vec<u8>| {
        let mut b = Battle::level(1, (0, 0), levels, vec![12, 0, 0]);
        for i in 0..12 {
            let _ = b.deploy(Troop::Fighter, 0, 16 + i % 10);
        }
        for _ in 0..BATTLE_TICKS {
            if b.step().is_some() {
                break;
            }
        }
        (b.percent(), b.units.iter().filter(|u| u.hp > 0).map(|u| i64::from(u.hp)).sum::<i64>())
    };
    assert!(go(vec![5, 1, 1]) > go(vec![1, 1, 1]));
}

#[test]
fn the_world_starts_finishes_and_cancels_research() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(1.0);
    let mut t = town_at(3, 1);
    t.gems = 500;
    sim.world_mut().insert_resource(t);
    command(sim.world_mut(), "research fighter");
    let h = hud(sim.world(), now_ms(sim.world()), String::new());
    assert_eq!((h.researching.as_str(), h.research_level, h.hall_level), ("Spearman", 2, 1));
    assert!(h.research_left > 1700 && h.research_gems > 0 && h.research_refund == 5_000);
    let row = &h.research[0];
    assert_eq!((row.name.as_str(), row.level, row.next, row.cost, row.need_hall, row.running), ("Spearman", 1, 2, 10_000, 1, true));
    assert_eq!((row.rows[0].now.as_str(), row.rows[0].next.as_str()), ("45", "54"));
    assert_eq!(h.research[1].reason, "Already researching Spearman");
    command(sim.world_mut(), "researchfinish");
    assert_eq!(sim.world().resource::<Town>().troop_level(Troop::Fighter), 2);
    assert!(sim.world().resource::<Town>().gems < 500);
    command(sim.world_mut(), "research archer");
    command(sim.world_mut(), "researchcancel");
    let t = sim.world().resource::<Town>();
    assert_eq!((t.research, t.troop_level(Troop::Archer)), (None, 1));
}

#[test]
fn the_save_keeps_research_and_old_saves_keep_their_strength() {
    let mut t = town_at(4, 2);
    t.troop_levels = vec![2, 1, 1, 1, 1, 1, 1];
    t.start_research(Troop::Brute, 5_000).unwrap();
    let text = t.encode();
    // (Since contract 17 the spells' section follows: none brewed, level 1.)
    // (Since contract 18 the per-raid guard follows: empty; since 19 Lore, XP and heroes: none.)
    assert!(text.ends_with("#2,1,1,1,1,1,1;2,5000,7205000#0;0;;1##0,0;##;;"), "{text}");
    let back = Town::decode(&text).expect("reads back");
    assert_eq!(back, t);
    assert_eq!(back.encode(), text);
    // Levels over what the Hall allows are clamped (Hall 2: Spearman 2,
    // Lancer 2, Cutpurse 2, Sapper 2, Balloonist 2; Wizard 1: its first research needs Hall 3), never refused; a level 0 reads as 1.
    let over = text.replace("#2,1,1,1,1,1,1;2,5000,7205000", "#5,0,9,7,8,9,9");
    let c = Town::decode(&over).expect("clamped, not refused");
    assert_eq!(c.troop_levels, [2, 1, 2, 2, 2, 2, 1]);
    // Research the Hall can't do (Lancer already at its top) is dropped and refunded in full.
    let stuck = text.replace("#2,1,1,1,1,1,1;2,5000,7205000", "#2,1,2,1,1,1,1;2,5000,7205000");
    let s = Town::decode(&stuck).expect("reads");
    assert_eq!((s.research, s.elixir), (None, t.elixir + 40_000));
    // A research section, or a Hall, in a save from before contract 10 isn't a village.
    let v9 = text.replacen(&format!("#{SAVE_CONTRACT},"), "#9,", 1);
    assert!(Town::decode(&v9).is_none());
    let v9_no_section = v9.rsplit_once('#').unwrap().0.to_string();
    assert!(Town::decode(&v9_no_section).is_none(), "a Hall in a v9 save");
}

#[test]
fn a_v9_village_fights_exactly_as_strong_after_migration() {
    // v9's frozen village (tests/save.rs): its troops fought at level 1.
    let v9 = "1900,1500,40,52,14;1,0,4,20,20,0,0,0,0;2,6,2,7,7,0,0,0,25000;3,7,2,12,7,0,0,0,30000;4,1,2,16,16,0,0,400000,90000;\
              5,3,2,25,16,0,0,0,40000;11,11,1,30,20,0,0,0,40000;12,12,2,8,30,0,0,0,40000;13,13,1,9,32,0,0,0,40000#4,3,1,61000#0,0#3,2,0,0#31,7,0,0\
              #20000,260,3,2,0,1,20000,72000000,79200000,5#9,20001#9.10.30.1,10.11.30.2#12";
    let t = Town::decode(v9).expect("v9 reads");
    assert_eq!((t.army_levels(), t.research, t.hall_level()), (vec![1, 1, 1, 1, 1, 1, 1], None, 0));
    // The same raid, before (level 1 as v9 fought) and after: identical.
    let run = |b: &mut Battle| {
        for i in 0..4 {
            let _ = b.deploy(Troop::Fighter, 0, 18 + i);
        }
        let _ = b.deploy(Troop::Archer, 0, 24);
        for _ in 0..BATTLE_TICKS {
            if b.step().is_some() {
                break;
            }
        }
        (b.percent(), b.stars(), b.units.iter().map(|u| i64::from(u.hp)).sum::<i64>())
    };
    let keep = t.town_hall_level();
    let before = run(&mut Battle::camp(1, keep, 1, t.army.clone(), 0));
    let after = run(&mut Battle::level(1, (0, 0), t.army_levels(), t.army.clone()));
    assert_eq!(before, after);
}
