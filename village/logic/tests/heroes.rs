//! Heroes, Lore and XP (ROADMAP "cards -> Lore + uncapped XP"; owner roster
//! 2026-12-02): the roster (Dragon Knight playable at Keep 4, three disabled
//! entries hidden), Lore costs rising, level caps per Keep, instant upgrades
//! with Lore, the card events, the player's level, the save, and the hero
//! in battle with Dragonfire.
use exact_game::*;
use village_logic::battle::*;
use village_logic::economy::*;
use village_logic::heroes::*;
use village_logic::*;

/// A Keep `th` village; from Keep 4 with its Dragon Roost (the Dragon
/// Knight's home: no recruiting without one).
fn town_at(th: u8) -> Town {
    let mut t = Town::bare();
    for _ in 1..th {
        t.dev_town_hall(0);
    }
    if th >= 4 {
        add_roost(&mut t);
    }
    t
}

fn add_roost(t: &mut Town) {
    let gold = t.gold;
    t.gold = ROOST_COST;
    let (x, z) = t.free_spot(Kind::Roost).unwrap();
    t.place(Kind::Roost, x, z, 0).unwrap();
    t.gold = gold;
}

fn plan(kind: Kind, x: i32, z: i32) -> Plan {
    Plan { kind, level: 1, x, z, gold: 0, elixir: 0 }
}

#[test]
fn the_roster_has_one_playable_hero_and_three_hidden_ones() {
    let keys: Vec<&str> = HEROES.iter().map(|h| h.key()).collect();
    assert_eq!(keys, ["dragonknight", "plaguedoctor", "huntress", "gargoyle"]);
    assert_eq!(Hero::DragonKnight.name(), "Dragon Knight");
    assert_eq!(Hero::DragonKnight.ability().0, "Dragonfire");
    assert_eq!(HEROES.iter().filter(|h| h.enabled()).count(), 1);
    assert_eq!(
        HEROES.iter().map(|h| (h.role(), h.unlock_keep())).collect::<Vec<_>>(),
        [("Melee", 4), ("Healer", 6), ("Ranged", 8), ("Flyer", 9)]
    );
    // Disabled kinds stay locked whatever the Keep.
    for h in &HEROES[1..] {
        assert_eq!(h.cap(8), 0, "{}", h.name());
        assert!(town_at(8).can_level_hero(*h).is_err());
    }
    // Every key round-trips (the save keys hero levels by kind).
    for h in HEROES {
        assert_eq!(Hero::from_key(h.key()), Some(h));
    }
}

#[test]
fn level_caps_rise_with_the_keep_and_lore_costs_rise_with_the_level() {
    let h = Hero::DragonKnight;
    assert_eq!(h.max_level(), 60);
    assert_eq!(HERO_MAX, 60);
    assert_eq!((1..=8).map(|k| h.cap(k)).collect::<Vec<_>>(), [0, 0, 0, 5, 10, 20, 40, 60]);
    assert_eq!(h.cap(MAX_LEVEL), 60, "the top Keep reaches the top level");
    // No cap went down from the 10-level hero (Keep 4: 5, 5: 7, 6 up: 10),
    // so no kept Dragon Knight is ever clamped by this change.
    let was = [0, 0, 0, 5, 7, 10, 10, 10];
    for k in 1..=8u8 {
        assert!(h.cap(k) >= was[k as usize - 1], "Keep {k}");
    }
    let costs: Vec<u32> = (0..h.max_level()).map(|l| h.lore_cost(l).unwrap()).collect();
    assert_eq!(costs[0], 0, "recruiting is free");
    assert!(costs[1..].windows(2).all(|w| w[1] > w[0]), "each level costs more Lore: {costs:?}");
    assert_eq!(h.lore_cost(60), None, "level 60 is the top");
    assert_eq!(h.lore_cost(255), None);
    assert_eq!((costs[1], costs[59]), (50, 1250), "50 for 1 to 2, 1,250 for 59 to 60");
    assert_eq!(costs.iter().sum::<u32>(), 38_905, "1 to 60 (village/DK60.md)");
    // Stats grow every level; Dragonfire never shrinks and grows every 5 levels past 10.
    for l in 1..h.max_level() {
        let (a, b) = (h.stats(l), h.stats(l + 1));
        assert!(b.0 > a.0 && b.1 > a.1, "level {l}");
        assert!(h.ability_damage(l + 1) >= h.ability_damage(l));
        assert!(h.dragon_scale(l + 1) >= h.dragon_scale(l));
        if l < 10 {
            assert!(h.ability_damage(l + 1) > h.ability_damage(l));
            assert!(h.dragon_scale(l + 1) > h.dragon_scale(l));
        } else {
            assert_eq!(h.ability_damage(l + 1) > h.ability_damage(l), (l + 1) % 5 == 0, "level {}", l + 1);
        }
    }
    // Level 60 is 6 to 8 times level 1 (hit points and damage), like Clash's first hero.
    let (one, top) = (h.stats(1), h.stats(60));
    for (a, b) in [(one.0, top.0), (one.1, top.1), (h.ability_damage(1), h.ability_damage(60))] {
        assert!((6 * a..=8 * a).contains(&b), "{a} -> {b}");
    }
    // Past the top: the top's numbers.
    assert_eq!(h.stats(61), h.stats(60));
    assert_eq!(h.stats(255), h.stats(60));
    assert_eq!(h.ability_damage(255), h.ability_damage(60));
    // Sturdier than a Lancer, a melee hitter.
    assert!(h.stats(1).0 > troop_stats(Troop::Brute, 1).0);
    assert!(h.stats(1).4 <= MELEE_REACH);
}

#[test]
fn levels_1_to_10_are_unchanged() {
    // The 10-level hero's numbers, frozen (2026-12-03): battles at these
    // levels must play exactly as before.
    let h = Hero::DragonKnight;
    let hp = [1100, 1180, 1260, 1350, 1440, 1540, 1640, 1750, 1860, 1980];
    let hit = [70, 74, 78, 83, 88, 93, 98, 104, 110, 116];
    let lore = [50, 80, 110, 150, 200, 260, 330, 410, 500];
    let fire = [300, 340, 380, 420, 460, 500, 540, 580, 620, 660];
    for l in 1..=10u8 {
        let i = l as usize - 1;
        assert_eq!(h.stats(l), (hp[i] * HP, hit[i] * HP, TPS, 2000 / i64::from(TPS), 600), "level {l}");
        assert_eq!(h.ability_damage(l), fire[i] * HP, "level {l}");
        assert!((h.dragon_scale(l) - (0.35 + 0.05 * f32::from(l))).abs() < 1e-6, "level {l}");
        if l < 10 {
            assert_eq!(h.lore_cost(l), Some(lore[i]), "level {l}");
        }
    }
    // Keep 4 still allows 5.
    assert_eq!(h.cap(4), 5);
}

#[test]
fn the_other_heroes_keep_their_10_levels() {
    for h in &HEROES[1..] {
        assert_eq!(h.max_level(), 10, "{}", h.name());
        assert_eq!(h.lore_cost(10), None, "{}", h.name());
        assert_eq!(h.stats(60), h.stats(10), "{}", h.name());
        assert_eq!(h.look_tier(60), 0, "{}", h.name());
    }
}

#[test]
fn a_new_look_every_10_levels() {
    let h = Hero::DragonKnight;
    let tiers: Vec<u8> = (1..=60).map(|l| h.look_tier(l)).collect();
    for (i, t) in tiers.iter().enumerate() {
        assert_eq!(*t as usize, i / 10, "level {}", i + 1);
    }
    assert_eq!((h.look_tier(0), h.look_tier(10), h.look_tier(11), h.look_tier(60), h.look_tier(255)), (0, 0, 1, 5, 5));
}

#[test]
fn a_keep_8_dragon_knight_levels_to_60_and_survives_the_save() {
    let h = Hero::DragonKnight;
    let mut t = town_at(8);
    t.lore = 38_905;
    for want in 1..=60u8 {
        assert_eq!(t.level_hero(h), Ok(want));
    }
    assert_eq!(t.lore, 0, "1 to 60 costs exactly 38,905 Lore");
    assert_eq!(t.can_level_hero(h), Err("Top level".into()));
    assert!(t.valid());
    let back = Town::decode(&t.encode()).unwrap();
    assert_eq!(back.hero_level(h), 60);
    assert_eq!(back, t);
    // At Keep 6 he stops at 20 and the next Keep is named.
    let mut t = town_at(6);
    t.lore = 100_000;
    while t.level_hero(h).is_ok() {}
    assert_eq!(t.hero_level(h), 20);
    assert_eq!(t.can_level_hero(h), Err("Upgrade the Keep to level 7 for more".into()));
    // A saved level over this Keep's cap is clamped to it on load.
    let text = t.encode().replace("dragonknight.20", "dragonknight.60");
    assert_eq!(Town::decode(&text).unwrap().hero_level(h), 20);
}

#[test]
fn recruit_at_keep_4_then_level_with_lore_instantly_up_to_the_keeps_cap() {
    let h = Hero::DragonKnight;
    let mut t = town_at(3);
    assert_eq!(t.can_level_hero(h), Err("Unlocks at Keep 4".into()));
    t.dev_town_hall(0);
    assert_eq!(t.town_hall_level(), 4);
    assert_eq!(t.can_level_hero(h), Err("Build a Dragon Roost first".into()));
    add_roost(&mut t);
    assert_eq!(t.level_hero(h), Ok(1), "recruiting is free");
    assert_eq!(t.lore, 0);
    assert_eq!(t.can_level_hero(h), Err("Need 50 more Lore".into()));
    t.lore = 1000;
    let busy = t.builders_busy();
    for want in 2..=5 {
        assert_eq!(t.level_hero(h), Ok(want));
    }
    assert_eq!(t.builders_busy(), busy, "no mason, no timer");
    assert_eq!(t.lore, 1000 - (50 + 80 + 110 + 150));
    assert_eq!(t.can_level_hero(h), Err("Upgrade the Keep to level 5 for more".into()));
    assert!(t.valid());
}

#[test]
fn card_events_pay_lore_and_xp_and_the_level_curve_is_50_x_l() {
    let mut t = town_at(1);
    assert_eq!(player_level(0), (1, 0, 50));
    assert_eq!(player_level(49), (1, 49, 50));
    assert_eq!(player_level(50), (2, 0, 100));
    assert_eq!(player_level(150), (3, 0, 150));
    assert_eq!(player_level(2250).0, 10);
    let msg = t.apply_study("xp", 60, 1, 0);
    assert!(msg.contains("Level 2"), "{msg}");
    assert_eq!(t.xp, 60);
    let tiers = [(1, 20, "Bronze"), (2, 40, "Silver"), (3, 80, "Gold"), (4, 70, "Diamond"), (5, 70, "Mythic")];
    let mut lore = 0;
    for (n, pay, name) in tiers {
        let msg = t.apply_study("card_chest", n, 1, 0);
        lore += pay;
        assert_eq!(t.lore, lore, "{msg}");
        assert!(msg.contains(name) && msg.contains(&format!("+{pay} Lore")), "{msg}");
    }
    assert_eq!(t.apply_study("card_chest", 6, 1, 0), "", "no 6th tier");
    assert_eq!(t.lore, 280);
    // Lore comes from nothing else: the minute chests and Knowledge leave it alone.
    t.apply_study("chest", 2, 1, 0);
    t.apply_study("knowledge", 30, 1, 0);
    assert_eq!(t.lore, 280);
}

#[test]
fn lore_xp_and_heroes_survive_the_save() {
    let mut t = town_at(5);
    t.lore = 77;
    t.xp = 123_456;
    t.lore += 1000;
    t.level_hero(Hero::DragonKnight).unwrap();
    t.level_hero(Hero::DragonKnight).unwrap();
    let text = t.encode();
    assert!(text.ends_with("#1027,123456;dragonknight.2##;;"), "{text}");
    let back = Town::decode(&text).unwrap();
    assert_eq!((back.lore, back.xp, back.hero_level(Hero::DragonKnight)), (1027, 123_456, 2));
    assert_eq!(back, t);
}

#[test]
fn the_dragon_knight_joins_a_battle_once_and_fights() {
    let mut b = Battle::on(&[plan(Kind::GoldStorage, 20, 20)], vec![0; TROOPS.len()], 0).with_heroes(vec![3, 0, 0, 0]);
    assert!(b.can_deploy_hero(Hero::PlagueDoctor, 0, 0).is_err(), "not brought");
    b.deploy_hero(Hero::DragonKnight, 0, 0).unwrap();
    assert!(b.deploy_hero(Hero::DragonKnight, 1, 0).is_err(), "once a battle");
    let i = b.hero_unit(Hero::DragonKnight).unwrap();
    assert_eq!(b.units[i].hp, Hero::DragonKnight.stats(3).0);
    let mut end = None;
    for _ in 0..30 * 120 {
        if let Some(e) = b.step() {
            end = Some(e);
            break;
        }
    }
    assert_eq!(end, Some(End::Destroyed), "he takes the store down alone");
    assert_eq!(b.alive(Troop::Fighter), 0, "a hero isn't counted as a Spearman");
}

#[test]
fn a_battle_with_a_hero_still_to_drop_isnt_wiped() {
    let mut b = Battle::on(&[plan(Kind::GoldStorage, 20, 20), plan(Kind::Cannon, 30, 30)], vec![1, 0, 0, 0, 0, 0, 0], 0)
        .with_heroes(vec![1, 0, 0, 0]);
    b.deploy(Troop::Fighter, 0, 0).unwrap();
    b.units[0].hp = 0;
    assert_eq!(b.step(), None, "the hero can still come");
    b.deploy_hero(Hero::DragonKnight, 0, 0).unwrap();
    let i = b.hero_unit(Hero::DragonKnight).unwrap();
    b.units[i].hp = 0;
    assert_eq!(b.step(), Some(End::Wiped));
}

#[test]
fn dragonfire_burns_buildings_in_the_cone_in_front_only_once() {
    // The knight at (10.5, 10.5) walks for the store east of him; a hut sits west, behind him.
    let mut b = Battle::on(
        &[plan(Kind::GoldStorage, 12, 10), plan(Kind::ElixirStorage, 5, 10), plan(Kind::GoldMine, 30, 30)],
        vec![0; TROOPS.len()],
        0,
    )
    .with_heroes(vec![1, 0, 0, 0]);
    assert!(b.use_ability(Hero::DragonKnight).is_err(), "not dropped yet");
    b.deploy_hero(Hero::DragonKnight, 10, 10).unwrap();
    b.step();
    let i = b.hero_unit(Hero::DragonKnight).unwrap();
    assert_eq!(b.units[i].target, Some(0), "he goes for the nearest building");
    let before: Vec<i32> = b.targets.iter().map(|t| t.hp).collect();
    assert_eq!(b.use_ability(Hero::DragonKnight), Ok(1));
    let fire = Hero::DragonKnight.ability_damage(1);
    assert_eq!(before[0] - b.targets[0].hp, fire.min(before[0]), "the store in front burns");
    assert_eq!(b.targets[1].hp, before[1], "the Granary behind him doesn't");
    assert_eq!(b.targets[2].hp, before[2], "the far Mint doesn't");
    assert!(b.use_ability(Hero::DragonKnight).is_err(), "once a battle");
}

#[test]
fn a_campaign_raid_brings_the_recruited_hero_and_the_hud_shows_it() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(100.0);
    let get = |sim: &Sim<Village>| {
        let w = sim.world();
        hud(w, now_ms(w), String::new())
    };
    sim.post("devmode on");
    sim.run(100.0);
    for _ in 0..3 {
        sim.post("dev th");
        sim.run(100.0);
    }
    sim.post("dev army");
    sim.post("dev lore");
    sim.post("dev rich");
    sim.run(100.0);
    sim.post("buy dragonroost");
    sim.run(100.0);
    sim.post("place");
    sim.run(100.0);
    sim.post("heroup dragonknight");
    sim.run(100.0);
    sim.post("heroup dragonknight");
    sim.run(100.0);
    let hud = get(&sim);
    assert!(hud.heroes_open);
    assert_eq!(hud.heroes.len(), 1, "only playable heroes are listed");
    assert_eq!((hud.heroes[0].name.as_str(), hud.heroes[0].level, hud.heroes[0].cap), ("Dragon Knight", 2, 5));
    assert_eq!(hud.lore, 450);
    sim.post("attack 0");
    sim.run(100.0);
    let hud = get(&sim);
    assert!(hud.deploy.iter().any(|d| d.tid == "hero-dragonknight"), "{:?}", hud.deploy);
}

/// The skeptic's case: a client from before cards drops `xp`/`card_chest`
/// events (its data crate filters unknown kinds) but moves `last_event` past
/// them on a later Knowledge event. The new client must still pay them, once.
#[test]
fn card_events_survive_an_old_client_applying_a_later_knowledge_event() {
    let day = 20_790;
    // The server's queue, oldest first: back-paid card events, then Knowledge.
    let queue = [(60u64, "xp", 300u32), (61, "card_chest", 1), (62, "card_chest", 2), (70, "knowledge", 12)];
    // 1. The old client: sees only the Knowledge event (its kinds), applies it
    //    and moves last_event to 70; the card events stay unapplied on the server.
    let mut old = town_at(4);
    let k0 = old.knowledge;
    for (id, kind, n) in queue.iter().filter(|e| e.1 == "knowledge") {
        assert!(old.apply_event(*id, kind, *n, day, 0).is_some());
    }
    assert_eq!((old.study.last_event, old.knowledge, old.card_event), (70, k0 + 12, 0));
    // 2. Its save reaches the new client (through the save text).
    let mut new = Town::decode(&old.encode()).expect("reads back");
    // 3. The new client gets every unapplied event (all of them, as the server
    //    never heard the card ones applied) plus the Knowledge one again
    //    (a reload before the server heard).
    let told: Vec<Option<String>> = queue.iter().map(|(id, kind, n)| new.apply_event(*id, kind, *n, day, 0)).collect();
    assert!(told[0].is_some() && told[1].is_some() && told[2].is_some(), "{told:?}");
    assert!(told[3].is_none(), "Knowledge 70 was already counted");
    assert_eq!((new.xp, new.lore, new.knowledge), (300, 60, k0 + 12));
    assert_eq!((new.card_event, new.study.last_event), (62, 70));
    // 4. The cursor survives the save; the same events again pay nothing.
    let mut again = Town::decode(&new.encode()).expect("reads back");
    assert_eq!(again.card_event, 62);
    for (id, kind, n) in queue {
        assert!(again.apply_event(id, kind, n, day, 0).is_none());
    }
    assert_eq!((again.xp, again.lore, again.knowledge), (300, 60, k0 + 12));
    // 5. A later Knowledge event still pays; a later card event too.
    assert!(again.apply_event(80, "knowledge", 5, day, 0).is_some());
    assert!(again.apply_event(75, "xp", 10, day, 0).is_some(), "card cursor is its own");
    assert_eq!(again.xp, 310);
}
