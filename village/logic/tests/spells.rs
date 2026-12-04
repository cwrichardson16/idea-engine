//! Keep 2-5 pack, piece 5: the Chapel (Clash's Spell Factory) from Keep 5,
//! the Thunderbolt (Clash's Lightning Spell) brewed there and cast in a
//! raid, and the Sky Keg (Clash's Air Bomb), a hidden trap only flyers set
//! off (CLASH-NUMBERS-COMBAT.md 2 and 4; CLASH-NUMBERS-ECONOMY.md 8 and 9).
use village_logic::battle::*;
use village_logic::economy::*;

fn plan(kind: Kind, level: u8, x: i32, z: i32) -> Plan {
    Plan { kind, level, x, z, gold: 0, elixir: 0 }
}

/// A bare village at Keep `th` with full Granaries and Treasuries, a
/// Scholar's Hall at `hall` (0: none) and a Chapel at `chapel` (0: none).
fn town(th: u8, hall: u8, chapel: u8) -> Town {
    let mut t = Town::bare();
    for _ in 1..th {
        t.dev_town_hall(0);
    }
    t.buildings[0].mark = TRICKLE_PAUSED;
    let add = |t: &mut Town, kind, level, x, z| {
        t.buildings.push(Building { id: t.next_id, kind, level, x, z, ..Building::default() });
        t.next_id += 1;
    };
    add(&mut t, Kind::ElixirStorage, Kind::ElixirStorage.max_level_at(th), 0, 0);
    add(&mut t, Kind::ElixirStorage, Kind::ElixirStorage.max_level_at(th), 0, 10);
    add(&mut t, Kind::GoldStorage, Kind::GoldStorage.max_level_at(th), 0, 5);
    if hall > 0 {
        add(&mut t, Kind::Lab, hall, 30, 10);
    }
    if chapel > 0 {
        add(&mut t, Kind::Chapel, chapel, 10, 30);
    }
    (t.gold, t.elixir) = t.caps();
    t
}

#[test]
fn the_chapel_is_clashs_spell_factory_from_keep_5() {
    let counts: Vec<usize> = (1..=8).map(|th| Kind::Chapel.max_count(th)).collect();
    assert_eq!(counts, [0, 0, 0, 0, 1, 1, 1, 1]);
    let tops: Vec<u8> = (1..=8).map(|th| Kind::Chapel.max_level_at(th)).collect();
    assert_eq!(tops, [0, 0, 0, 0, 1, 2, 3, 3]);
    assert_eq!(Kind::Chapel.unlocks_at(), 5);
    // Clash's Spell Factory 1-3: 150,000 / 300,000 / 600,000 Elixir, 6 h / 12 h / 1 d.
    let costs: Vec<(Res, u32, u64)> = (1..=3).map(|l| (Kind::Chapel.cost(l).0, Kind::Chapel.cost(l).1, Kind::Chapel.build_secs(l))).collect();
    assert_eq!(costs, [(Res::Elixir, 150_000, 21_600), (Res::Elixir, 300_000, 43_200), (Res::Elixir, 600_000, 86_400)]);
    // Spell space 2 / 4 / 6; hit points 425 / 470 / 520; 3 x 3 tiles.
    assert_eq!((1..=3).map(|l| Kind::Chapel.spell_space(l)).collect::<Vec<_>>(), [2, 4, 6]);
    assert_eq!((1..=3).map(|l| building_hp(Kind::Chapel, l) / HP).collect::<Vec<_>>(), [425, 470, 520]);
    assert_eq!(Kind::Chapel.size(), 3);
    assert_eq!((Kind::Chapel.key(), Kind::Chapel.name()), ("chapel", "Chapel"));
    assert!(Kind::Chapel.scores() && !Kind::Chapel.is_defense() && !Kind::Chapel.is_trap());
    assert_eq!(KINDS.len(), 21, "new kinds only ever go at the end");
    assert_eq!(KINDS[18], Kind::Chapel);
    assert_eq!(KINDS[19], Kind::AirBomb);
}

#[test]
fn a_chapel_is_bought_at_keep_5_not_before() {
    let mut keep4 = town(4, 0, 0);
    assert!(keep4.can_buy(Kind::Chapel).is_err());
    assert_eq!(keep4.place(Kind::Chapel, 10, 30, 0).map(|_| ()).unwrap_err(), keep4.can_buy(Kind::Chapel).unwrap_err());
    let mut keep5 = town(5, 0, 0);
    let grain = keep5.elixir;
    keep5.place(Kind::Chapel, 10, 30, 0).unwrap();
    assert_eq!(keep5.elixir, grain - 150_000);
    // Built in 6 hours; level 0 (no spell space) until then.
    assert_eq!((keep5.chapel_level(), keep5.spell_cap()), (0, 0));
    keep5.settle(21_600_000);
    assert_eq!((keep5.chapel_level(), keep5.spell_cap()), (1, 2));
    assert!(keep5.can_buy(Kind::Chapel).is_err(), "one Chapel");
}

#[test]
fn thunderbolts_brew_in_the_chapel_like_troops_train() {
    let mut no_chapel = town(5, 0, 0);
    assert_eq!(no_chapel.can_brew(Spell::Lightning), Err("Build a Chapel".into()));
    assert!(no_chapel.brew(Spell::Lightning, 0).is_err());
    let mut t = town(5, 0, 1);
    let grain = t.elixir;
    // Classic Lightning level 1: 15,000 Elixir, 30 min, 1 space.
    assert_eq!((Spell::Lightning.cost(1), Spell::Lightning.brew_secs(), Spell::Lightning.housing()), (15_000, 1800, 1));
    assert_eq!((Spell::Lightning.key(), Spell::Lightning.name(), Spell::Lightning.plural()), ("thunderbolt", "Thunderbolt", "Thunderbolts"));
    t.brew(Spell::Lightning, 0).unwrap();
    t.brew(Spell::Lightning, 0).unwrap();
    assert_eq!(t.elixir, grain - 30_000);
    assert_eq!((t.spell_used(), t.spell_cap()), (2, 2));
    // Chapel level 1 holds 2 (Clash's Spell Factory 1).
    assert_eq!(t.can_brew(Spell::Lightning), Err("Chapel full".into()));
    assert_eq!(t.brewing_left(0), 1800);
    assert_eq!(t.brew_queue_left(0), 3600);
    // One brews in 30 minutes, then the next.
    t.settle(1_800_000);
    assert_eq!((t.brewed(Spell::Lightning), t.spell_queue.len()), (1, 1));
    // Cancel the second: full refund.
    let before = t.elixir;
    t.cancel_brew(0, 1_800_000).unwrap();
    assert_eq!(t.elixir, before + 15_000);
    assert!(t.spell_queue.is_empty());
    // Finish now: Clash's gem curve on the time left, Crowns or Knowledge.
    t.brew(Spell::Lightning, 1_800_000).unwrap();
    let price = t.brew_skip_cost(1_800_000).unwrap();
    assert_eq!(price, gems_for(1800));
    let crowns = t.gems;
    t.finish_brewing(1_800_000, Pay::Gems).unwrap();
    assert_eq!((t.gems, t.brewed(Spell::Lightning), t.spell_queue.len()), (crowns - price, 2, 0));
    assert_eq!(t.finish_brewing(1_800_000, Pay::Gems), Err("Nothing brewing".into()));
    // A spell taken into a raid leaves the Chapel.
    assert_eq!(t.take_spells(Spell::Lightning, 1), 1);
    assert_eq!(t.brewed(Spell::Lightning), 1);
}

#[test]
fn lightning_research_in_the_scholars_hall() {
    // Clash: 50,000 / 2 h / Lab 1, 100,000 / 4 h / 2, 200,000 / 6 h / 3, 600,000 / 1 d / 6.
    let rows: Vec<_> = (2..=5).map(|l| Spell::Lightning.research(l).unwrap()).collect();
    assert_eq!(rows, [(50_000, 7_200, 1), (100_000, 14_400, 2), (200_000, 21_600, 3), (600_000, 86_400, 6)]);
    assert_eq!(Spell::Lightning.research(6), None);
    // Keep 5's Hall (3) reaches level 4, as Clash's TH5 (CLASH-NUMBERS-COMBAT.md 1.3).
    assert_eq!(Spell::Lightning.top_with_hall(Kind::Lab.max_level_at(5)), 4);
    // No Chapel: nothing to research.
    let t = town(5, 1, 0);
    assert_eq!(t.can_research_spell(Spell::Lightning), Err("Build a Chapel first".into()));
    let mut t = town(5, 1, 1);
    let grain = t.elixir;
    t.start_spell_research(Spell::Lightning, 0).unwrap();
    assert_eq!(t.elixir, grain - 50_000);
    assert_eq!((t.researching_name(), t.researching_level(), t.research_left(0)), (Some("Thunderbolt"), 2, 7200));
    // One research at a time, troops and spells together.
    assert_eq!(t.can_research(Troop::Fighter), Err("Already researching Thunderbolt".into()));
    // Its level 3 needs Hall 2.
    t.settle(7_200_000);
    assert_eq!((t.spell_level(Spell::Lightning), t.research_spell), (2, None));
    assert_eq!(t.can_research_spell(Spell::Lightning), Err("Needs Scholar's Hall level 2".into()));
    // Brewing costs the researched level's price: 16,500 at level 2.
    let before = t.elixir;
    t.brew(Spell::Lightning, 7_200_000).unwrap();
    assert_eq!(t.elixir, before - 16_500);
    // Stopping a spell's research gives half its Grain back.
    let mut t = town(5, 1, 1);
    t.start_spell_research(Spell::Lightning, 0).unwrap();
    assert_eq!(t.research_refund(), 25_000);
    let back = t.cancel_research(0).unwrap();
    assert_eq!((back, t.researching()), (25_000, false));
}

/// A camp with a Keep at (20, 20), a Treasury at (13, 21) (its edge 4
/// tiles off the Keep's), a wall touching the Keep and a Watchtower far off.
fn camp() -> Vec<Plan> {
    vec![
        plan(Kind::TownHall, 3, 20, 20),
        plan(Kind::GoldStorage, 3, 13, 21),
        plan(Kind::Wall, 3, 24, 21),
        plan(Kind::ArcherTower, 1, 36, 36),
    ]
}

#[test]
fn a_thunderbolt_strikes_six_times_and_hurts_buildings_within_2_tiles() {
    // Clash's Lightning damage per spell, level 1 to 5, in six equal bolts.
    assert_eq!((1..=5).map(|l| bolt_hit(l) * BOLTS as i32 / HP).collect::<Vec<_>>(), [150, 180, 210, 240, 270]);
    assert_eq!(LIGHTNING_RADIUS, 2000);
    let mut b = Battle::on(&camp(), vec![0; TROOPS.len()], 0).with_spells(vec![1], vec![1]);
    let hp: Vec<i32> = b.targets.iter().map(|t| t.hp).collect();
    // On the Keep's middle tile (21, 21): the Keep is under it.
    b.cast(Spell::Lightning, 21, 21).unwrap();
    assert_eq!(b.spells, vec![0], "the spell is spent");
    assert_eq!(b.cast(Spell::Lightning, 21, 21), Err("No Thunderbolts left".into()));
    for _ in 0..(BOLTS * BOLT_EVERY + 2) {
        b.step();
    }
    assert!(b.bolts.is_empty());
    let lost: Vec<i32> = b.targets.iter().zip(&hp).map(|(t, h)| (h - t.hp) / HP).collect();
    // The Keep takes 150; the Treasury (3.5 tiles off) and the far tower none;
    // the wall none (Lightning never hurts walls).
    assert_eq!(lost, [150, 0, 0, 0]);
}

#[test]
fn a_thunderbolt_reaches_every_building_whose_edge_is_within_2_tiles() {
    // Between the Keep (20-24) and the Treasury (13-16): the spot (17, 22)'s
    // middle is 1.5 tiles from the Treasury's edge and 2.5 from the Keep's.
    let mut b = Battle::on(&camp(), vec![0; TROOPS.len()], 0).with_spells(vec![1], vec![3]);
    let hp: Vec<i32> = b.targets.iter().map(|t| t.hp).collect();
    b.cast(Spell::Lightning, 17, 22).unwrap();
    for _ in 0..(BOLTS * BOLT_EVERY + 2) {
        b.step();
    }
    let lost: Vec<i32> = b.targets.iter().zip(&hp).map(|(t, h)| (h - t.hp) / HP).collect();
    // Level 3: 210.
    assert_eq!(lost, [0, 210, 0, 0]);
    // Its bolts struck one by one, 0.4 s apart: drawn as shots from the sky.
    let mut b = Battle::on(&camp(), vec![0; TROOPS.len()], 0).with_spells(vec![2], vec![1]);
    b.cast(Spell::Lightning, 21, 21).unwrap();
    let mut strikes = Vec::new();
    for _ in 0..(BOLTS * BOLT_EVERY + 2) {
        b.step();
        if b.shots.iter().any(|s| s.magic == 3) {
            strikes.push(b.tick);
        }
    }
    assert_eq!(strikes, (0..BOLTS).map(|i| 1 + i * BOLT_EVERY).collect::<Vec<_>>());
}

#[test]
fn a_spell_ends_scouting_and_a_spell_left_keeps_the_raid_going() {
    // A timed raid: casting ends the scouting, like dropping a troop.
    let mut b = Battle::on(&camp(), vec![0; TROOPS.len()], 0).with_spells(vec![2], vec![1]);
    assert!(b.scouting());
    b.cast(Spell::Lightning, 21, 21).unwrap();
    assert!(!b.scouting());
    // No troops at all, one spell still to cast: not over.
    for _ in 0..(BOLTS * BOLT_EVERY + 2) {
        assert_eq!(b.step(), None);
    }
    assert!(!b.over);
    b.cast(Spell::Lightning, 21, 21).unwrap();
    let mut end = None;
    for _ in 0..(BOLTS * BOLT_EVERY + 2) {
        end = end.or(b.step());
    }
    // The last bolt struck: nothing left, nobody standing: it ends.
    assert_eq!(end, Some(End::Wiped));
    assert_eq!(b.percent(), 0, "two Thunderbolts don't fell a level 3 Keep");
}

#[test]
fn thunderbolts_can_fell_a_building_and_pay_its_loot() {
    // A level 1 Treasury (1,500 hp... level 1: 150) with 1,000 gold.
    let plan = vec![plan(Kind::TownHall, 3, 20, 20), Plan { kind: Kind::GoldStorage, level: 1, x: 13, z: 21, gold: 1000, elixir: 0 }];
    let mut b = Battle::on(&plan, vec![0; TROOPS.len()], 0).with_spells(vec![1], vec![1]);
    b.cast(Spell::Lightning, 14, 22).unwrap();
    for _ in 0..(BOLTS * BOLT_EVERY + 2) {
        b.step();
    }
    assert!(!b.targets[1].alive());
    assert_eq!(b.gold, 1000);
    assert_eq!(b.destroyed(), 1);
}

#[test]
fn the_sky_keg_is_clashs_air_bomb() {
    let counts: Vec<usize> = (1..=8).map(|th| Kind::AirBomb.max_count(th)).collect();
    assert_eq!(counts, [0, 0, 0, 0, 2, 2, 2, 4]);
    let tops: Vec<u8> = (1..=8).map(|th| Kind::AirBomb.max_level_at(th)).collect();
    assert_eq!(tops, [0, 0, 0, 0, 2, 2, 3, 3]);
    let costs: Vec<(u32, u64)> = (1..=3).map(|l| (Kind::AirBomb.cost(l).1, Kind::AirBomb.build_secs(l))).collect();
    assert_eq!(costs, [(4_000, 0), (20_000, 1_800), (75_000, 3_600)]);
    assert_eq!(Kind::AirBomb.cost(1).0, Res::Gold);
    assert!(Kind::AirBomb.is_trap() && Kind::AirBomb.air_trap() && Kind::AirBomb.keep_limited());
    assert!(!Kind::Bomb.air_trap() && !Kind::GiantBomb.air_trap() && !Kind::SpringTrap.air_trap());
    assert_eq!((Kind::AirBomb.size(), Kind::AirBomb.key(), Kind::AirBomb.name()), (1, "skykeg", "Sky Keg"));
    // Trigger 4 tiles, blast 3 tiles, 100 / 120 / 144 damage.
    let shown: Vec<(i64, i64, i32)> = (1..=3).map(|l| trap(Kind::AirBomb, l).map(|(t, r, d, _)| (t, r, d / HP)).unwrap()).collect();
    assert_eq!(shown, [(4000, 3000, 100), (4000, 3000, 120), (4000, 3000, 144)]);
    // Two at Keep 5: a third is refused.
    let mut t = town(5, 0, 0);
    t.place(Kind::AirBomb, 40, 40, 0).unwrap();
    t.place(Kind::AirBomb, 42, 40, 0).unwrap();
    assert!(t.can_buy(Kind::AirBomb).is_err());
}

/// A camp: a Keep, and a Sky Keg at (10, 20), 8 tiles west of it.
fn keg_camp() -> Vec<Plan> {
    vec![plan(Kind::TownHall, 3, 20, 20), plan(Kind::AirBomb, 1, 10, 20)]
}

#[test]
fn a_sky_keg_ignores_ground_troops() {
    let mut reserve = vec![0; TROOPS.len()];
    reserve[Troop::Fighter.index()] = 3;
    reserve[Troop::Brute.index()] = 1;
    let mut b = Battle::on(&keg_camp(), reserve, 0);
    b.deploy(Troop::Fighter, 10, 20).unwrap();
    b.deploy(Troop::Fighter, 9, 20).unwrap();
    b.deploy(Troop::Brute, 11, 21).unwrap();
    for _ in 0..90 {
        b.step();
    }
    assert!(b.targets[1].hidden(), "ground troops walk over it");
    assert!(b.units.iter().all(|u| u.hp == troop_stats(u.troop, 1).0));
}

#[test]
fn a_sky_keg_bursts_on_balloonists() {
    let mut reserve = vec![0; TROOPS.len()];
    reserve[Troop::Balloon.index()] = 2;
    let mut b = Battle::on(&keg_camp(), reserve, 0);
    // Two Balloonists within 3 tiles of the keg (it goes off at 4 tiles
    // and its blast reaches 3).
    b.deploy(Troop::Balloon, 8, 20).unwrap();
    b.deploy(Troop::Balloon, 8, 21).unwrap();
    let hp = troop_stats(Troop::Balloon, 1).0;
    b.step();
    assert!(!b.targets[1].alive(), "a flyer set it off");
    assert!(b.blasts.iter().any(|x| x.kind == Kind::AirBomb));
    // Both took the level 1 Air Bomb's 100.
    assert!(b.units.iter().all(|u| u.hp == hp - 100 * HP), "{:?}", b.units.iter().map(|u| u.hp).collect::<Vec<_>>());
    // It counts as a sprung trap for the defender's re-arm, not toward %.
    assert_eq!(b.sprung(), vec![1]);
    assert_eq!(b.buildings(), 1);
}

#[test]
fn spells_save_and_load_and_old_villages_get_none() {
    let mut t = town(5, 1, 1);
    t.brew(Spell::Lightning, 0).unwrap();
    t.settle(1_800_000);
    t.brew(Spell::Lightning, 1_800_000).unwrap();
    let back = Town::decode(&t.encode()).unwrap();
    assert_eq!(back, t);
    assert_eq!((back.brewed(Spell::Lightning), back.spell_queue.clone(), back.spell_start), (1, vec![Spell::Lightning], 1_800_000));
    // A spell's research survives a save too.
    let mut r = town(5, 1, 1);
    r.start_spell_research(Spell::Lightning, 5_000).unwrap();
    let back = Town::decode(&r.encode()).unwrap();
    assert_eq!((back.research_spell, back.research, back.research_start, back.research_done), (Some(Spell::Lightning), None, 5_000, 5_000 + 7_200_000));
    assert_eq!(back, r);
}

#[test]
fn spells_over_the_chapels_space_are_clamped_never_refused() {
    let mut t = town(5, 1, 1);
    t.spells = vec![5];
    t.spell_queue = vec![Spell::Lightning];
    t.spell_paid = vec![15_000];
    t.spell_start = 1;
    let back = Town::decode(&t.encode()).expect("clamped, not refused");
    assert_eq!((back.brewed(Spell::Lightning), back.spell_queue.len(), back.spell_start), (2, 0, 0));
    // Levels past what the Hall allows come down to it.
    let mut t = town(5, 1, 1);
    t.spell_levels = vec![5];
    assert_eq!(Town::decode(&t.encode()).unwrap().spell_level(Spell::Lightning), 2);
    // A Chapel gone: no space, so no spells.
    let mut t = town(5, 1, 1);
    t.spells = vec![2];
    t.buildings.retain(|b| b.kind != Kind::Chapel);
    assert_eq!(Town::decode(&t.encode()).unwrap().brewed(Spell::Lightning), 0);
}

// The page tests' saves (contract 17), checked here so they load as written.
use exact_game::*;
use village_logic::*;

const STARS3: &str = "3,3,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0";
const STARS0: &str = "0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0";
const LOOT0: &str = "0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0";

/// A Keep 5 village (wizard.rs KEEP5_BARRACKS7's buildings) with 90,000
/// Grain, a Chapel at level 1 and a Scholar's Hall at level 3, with
/// `army` trained, `stars` won and `spells` (the spells section).
fn keep5(army: &str, stars: &str, spells: &str) -> String {
    format!(
        "3000,90000,500,0,9;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,3,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0;7,18,1,14,24,0,0,0,0;8,15,3,2,2,0,0,0,0#{army},0##{stars}#{LOOT0}#0,0,0,0,0,0,0,0,0,0#17,0###1,1,1,1,1,1,1#{spells}"
    )
}

/// Brew panel: the Chapel stands, nothing brewed.
fn keep5_chapel() -> String {
    keep5("0,0,0,0,0,0,0", STARS0, "0;0;;1")
}
/// Raid: 4 Wizards and 2 Thunderbolts, levels 1 to 3 won (the map opens on 4).
fn keep5_thunder() -> String {
    keep5("0,0,0,0,0,0,4", STARS3, "2;0;;1")
}
/// Raid: one of every troop and 2 Thunderbolts (the bar at its fullest).
fn keep5_all() -> String {
    keep5("1,1,1,1,1,1,1", STARS3, "2;0;;1")
}
/// Build list: Keep 5 with a Granary at level 8 and 160,000 Grain, no Chapel yet.
fn keep5_build() -> String {
    "10000,160000,500,0,7;1,0,5,20,20,0,0,0,0;2,6,7,7,7,0,0,0,0;3,7,2,12,7,0,0,0,0;4,4,8,25,16,0,0,0,0;5,5,1,34,30,0,0,0,0;6,3,1,30,20,0,0,0,0#0,0,0,0,0,0,0,0##STARS#LOOT#0,0,0,0,0,0,0,0,0,0#17,0###1,1,1,1,1,1,1#0;0;;1".replace("STARS", STARS0).replace("LOOT", LOOT0)
}
/// Raid: 6 Balloonists (30 spaces), levels 1 to 3 won.
fn keep5_balloons() -> String {
    keep5("0,0,0,0,0,6,0", STARS3, "0;0;;1")
}

fn loaded(save: &str) -> Sim<Village> {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.post(format!("load 9000 v2|5000|{save}@9000"));
    sim.run(100.0);
    sim
}

fn hud_of(sim: &Sim<Village>) -> Hud {
    let w = sim.world();
    hud(w, now_ms(w), String::new())
}

/// A Keep 5 save read today: migration v22 adds its free Dragon Roost (the
/// next id, where the decoded village put it), so the text gains that one building.
fn roost_added(text: &str, t: &Town) -> String {
    let r = t.buildings.iter().find(|b| b.kind == Kind::Roost).expect("a free Roost");
    let (head, rest) = text.split_once('#').unwrap();
    let (nums, buildings) = head.split_once(';').unwrap();
    let mut f: Vec<String> = nums.split(',').map(str::to_string).collect();
    let next: u32 = f[4].parse().unwrap();
    assert_eq!(r.id, next);
    f[4] = (next + 1).to_string();
    format!("{};{buildings};{},20,1,{},{},0,0,0,0#{rest}", f.join(","), r.id, r.x, r.z)
}

#[test]
fn the_page_tests_saves_load_as_written() {
    let b = keep5_build();
    let t = Town::decode(&b).expect("a village");
    // (Contract 18 adds the per-raid guard, empty; 19 Lore, XP and heroes, none; 20 the queue's prices, none.)
    assert_eq!(t.encode(), roost_added(&format!("{}##0,0;##;;", b.replacen("#17,0#", &format!("#{SAVE_CONTRACT},0#"), 1)), &t), "today's format, nothing clamped");
    assert!(t.can_buy(Kind::Chapel).is_ok());
    // The page test places a Chapel, then a Sky Keg with the mason busy.
    let mut built = t.clone();
    built.place(Kind::Chapel, 2, 30, 0).unwrap();
    built.place(Kind::AirBomb, 40, 2, 0).unwrap();
    assert_eq!((built.elixir, built.gold), (10_000, 6_000));
    println!("{b}");
    for save in [keep5_chapel(), keep5_thunder(), keep5_all(), keep5_balloons()] {
        let t = Town::decode(&save).expect("a village");
        assert_eq!(t.encode(), roost_added(&format!("{}##0,0;##;;", save.replacen("#17,0#", &format!("#{SAVE_CONTRACT},0#"), 1)), &t), "today's format, nothing clamped");
        assert_eq!((t.town_hall_level(), t.chapel_level(), t.spell_cap(), t.hall_level()), (5, 1, 2, 3));
        println!("{save}");
    }
}

#[test]
fn brewing_and_lightning_research_through_the_page() {
    let mut sim = loaded(&keep5_chapel());
    assert!(!sim.world().resource::<Ui>().load_failed);
    let h = hud_of(&sim);
    assert!(h.has_chapel);
    assert_eq!((h.spell_used, h.spell_cap, h.spells[0].key.as_str(), h.spells[0].cost, h.spells[0].reason.as_str()), (0, 2, "thunderbolt", 15_000, ""));
    // The Research window lists the Thunderbolt after the troops.
    let row = h.research.iter().find(|r| r.key == "thunderbolt").cloned().expect("a Thunderbolt row");
    assert_eq!((row.name.as_str(), row.level, row.next, row.cost, row.reason.as_str()), ("Thunderbolt", 1, 2, 50_000, ""));
    sim.post("brew thunderbolt");
    sim.run(100.0);
    let h = hud_of(&sim);
    assert_eq!((h.spell_queue.clone(), h.brewing.as_str(), h.spell_used), (vec!["Thunderbolt".to_string()], "Thunderbolt", 1));
    assert!(h.brew_gems > 0);
    sim.post("brewfinish gems");
    sim.run(100.0);
    let h = hud_of(&sim);
    assert_eq!((h.spells_ready, h.spells[0].count, h.spell_queue.len()), (1, 1, 0));
    sim.post("research thunderbolt");
    sim.run(100.0);
    let h = hud_of(&sim);
    assert_eq!((h.researching.as_str(), h.research_level), ("Thunderbolt", 2));
}

#[test]
fn a_thunderbolt_cast_in_a_raid_hurts_a_building() {
    let mut sim = loaded(&keep5_thunder());
    sim.post("attack 3");
    sim.run(100.0);
    let h = hud_of(&sim);
    let spell = h.deploy.iter().find(|d| d.spell).cloned().expect("a spell button");
    assert_eq!((spell.tid.as_str(), spell.count, spell.index as usize), ("spell-0", 2, TROOPS.len()));
    // Pick it and cast it on the camp's middle: buildings there lose hit points.
    sim.post(format!("troop {}", TROOPS.len()));
    sim.post("tap 22 21");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Town>().brewed(Spell::Lightning), 1, "the spell left the Chapel");
    sim.run(3000.0);
    let h = hud_of(&sim);
    assert_eq!(h.raid_cast, 1);
    assert!(h.raid_damage > 0, "the bolts hurt something");
    assert!(h.raid_bolts_drawn >= BOLTS, "{} bolts drawn", h.raid_bolts_drawn);
}

#[test]
fn a_dev_sky_keg_bursts_on_balloonists_in_a_raid() {
    let mut sim = loaded(&keep5_balloons());
    sim.post("devmode on");
    sim.post("attack 3");
    sim.run(100.0);
    sim.post("devkeg 3,10");
    sim.post(format!("troop {}", Troop::Balloon.index()));
    for _ in 0..3 {
        sim.post("tap 0 10");
    }
    sim.run(500.0);
    let h = hud_of(&sim);
    assert_eq!(h.raid_sky_kegs, 1);
    let b = sim.world().resource::<fight::Fight>().battle.clone().unwrap();
    let hp = troop_stats(Troop::Balloon, 1).0;
    assert!(b.units.iter().any(|u| u.hp < hp), "the keg hurt a Balloonist");
}

#[test]
fn a_cancelled_spell_refunds_what_was_paid_not_todays_price() {
    // Reviewer's repro: two queued at level 1 (15,000 each), the level 2
    // research finished with Crowns, then both cancelled: 30,000 back, not
    // 33,000 (16,500 each at today's level).
    let mut t = town(5, 1, 1);
    t.elixir -= 100_000; // room under the cap
    t.gems = 10_000;
    let now = 1_000_000;
    t.start_spell_research(Spell::Lightning, now).unwrap();
    let before = t.elixir;
    t.brew(Spell::Lightning, now).unwrap();
    t.brew(Spell::Lightning, now).unwrap();
    let paid = before - t.elixir;
    t.finish_research_with(now + 1000, Pay::Gems).unwrap();
    assert_eq!(t.spell_level(Spell::Lightning), 2);
    let mid = t.elixir;
    t.cancel_brew(1, now + 2000).unwrap();
    t.cancel_brew(0, now + 2000).unwrap();
    assert_eq!((paid, t.elixir - mid, t.elixir), (30_000, 30_000, before));
    // The price paid survives a save.
    let mut s = town(5, 1, 1);
    s.brew(Spell::Lightning, 0).unwrap();
    s.spell_levels = vec![2];
    let mut back = Town::decode(&s.encode()).unwrap();
    assert_eq!(back.spell_paid, vec![15_000]);
    let before = back.elixir;
    back.cancel_brew(0, 0).unwrap();
    assert_eq!(back.elixir - before, 15_000);
}

/// Battle ticks at which the Ballista at (20, 20) fired, and at which bolts
/// struck, over `ticks` ticks, with a Lancer dropped in its range and a
/// Thunderbolt cast on tile `at`.
fn ballista_shots(at: (i32, i32), ticks: u32) -> (Vec<u32>, Vec<u32>) {
    let camp = vec![plan(Kind::Cannon, 1, 20, 20)];
    let mut reserve = vec![0; TROOPS.len()];
    reserve[Troop::Brute.index()] = 1;
    let mut b = Battle::on(&camp, reserve, 0).with_spells(vec![1], vec![1]);
    b.deploy(Troop::Brute, 21, 14).unwrap();
    b.cast(Spell::Lightning, at.0, at.1).unwrap();
    let (mut fired, mut struck) = (Vec::new(), Vec::new());
    for _ in 0..ticks {
        b.step();
        if b.shots.iter().any(|s| s.ball) {
            fired.push(b.tick);
        }
        if b.shots.iter().any(|s| s.magic == 3) {
            struck.push(b.tick);
        }
    }
    (fired, struck)
}

#[test]
fn a_thunderbolt_stuns_a_defence_for_a_tenth_of_a_second() {
    // Clash's Lightning: each defence a bolt hits holds fire 0.1 s.
    assert_eq!(STUN_TICKS, 3);
    let ticks = BOLTS * BOLT_EVERY + 40;
    // Cast far off (no bolt reaches it): the Ballista fires on its own clock.
    let (free, far) = ballista_shots((40, 40), ticks);
    assert_eq!(far.len(), BOLTS as usize);
    assert_eq!(free.first(), Some(&1), "ready at once, it fires on the first tick");
    // Cast on it: no shot on a bolt's tick or the two after it.
    let (stunned, struck) = ballista_shots((21, 21), ticks);
    assert_eq!(struck, (0..BOLTS).map(|i| 1 + i * BOLT_EVERY).collect::<Vec<_>>());
    for &t in &stunned {
        assert!(!struck.iter().any(|&s| t >= s && t < s + STUN_TICKS), "fired at tick {t}, stunned by bolts at {struck:?}");
    }
    assert_eq!(stunned.first(), Some(&(1 + STUN_TICKS)), "its first shot waits out the stun");
    assert_ne!(free, stunned, "the stun changed when it fired");
}
