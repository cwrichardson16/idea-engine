//! The Dragon Roost (village/DRAGON-ROOST-PLAN.md): bought in the Build list
//! for Gold from Keep 4, one per village, placed at once; the Dragon Knight is
//! recruited only with one; it stays out of the PvP base for now; and the
//! knight wanders round it, never over a building, the same way every time.
use exact_game::*;
use village_logic::economy::*;
use village_logic::heroes::Hero;
use village_logic::*;

fn town_at(th: u8) -> Town {
    let mut t = Town::bare();
    for _ in 1..th {
        t.dev_town_hall(0);
    }
    t
}

fn place_roost(t: &mut Town) -> u32 {
    let (x, z) = t.free_spot(Kind::Roost).unwrap();
    t.place(Kind::Roost, x, z, 0).unwrap()
}

#[test]
fn the_roost_is_a_new_kind_at_the_end() {
    assert_eq!(KINDS.len(), 21);
    assert_eq!(KINDS[20], Kind::Roost, "new kinds only ever go at the end");
    assert_eq!((Kind::Roost.key(), Kind::Roost.name()), ("dragonroost", "Dragon Roost"));
    assert_eq!(Kind::from_key("dragonroost"), Some(Kind::Roost));
    assert_eq!(Kind::Roost.size(), 3);
    assert_eq!(Kind::Roost.cost(1), (Res::Gold, 10_000), "Gold, not Lore");
    assert_eq!(Kind::Roost.build_secs(1), 0, "placed at once");
    assert_eq!(Kind::Roost.max_level(), 1);
    assert_eq!((1..=MAX_LEVEL).map(|k| Kind::Roost.max_count(k)).collect::<Vec<_>>(), [0, 0, 0, 1, 1, 1, 1, 1]);
    assert_eq!(Kind::Roost.unlocks_at(), 4);
    assert_eq!(screens::pic(Kind::Roost), "dragonroost");
    assert_eq!(screens::action(Kind::Roost), "hero");
}

#[test]
fn buying_a_roost_needs_keep_4_and_gold_and_only_one_fits() {
    let mut t = town_at(3);
    t.gold = 20_000.min(t.caps().0);
    assert_eq!(t.can_buy(Kind::Roost), Err("Upgrade the Keep".into()));
    let mut t = town_at(4);
    t.gold = 9_999;
    assert_eq!(t.can_buy(Kind::Roost), Err("Need 10 000 gold".into()));
    t.gold = 25_000;
    let busy = t.builders_busy();
    let id = place_roost(&mut t);
    assert_eq!(t.gold, 15_000, "10,000 gold");
    let b = t.get(id).unwrap();
    assert_eq!((b.level, b.busy()), (1, false), "standing at once");
    assert_eq!(t.builders_busy(), busy, "no mason");
    assert_eq!(t.can_buy(Kind::Roost), Err("Max built".into()), "one per village");
    assert_eq!(screens::built_status(&t, Kind::Roost), (false, "At limit".into()));
    assert!(t.valid());
    assert_eq!(Town::decode(&t.encode()), Some(t));
}

#[test]
fn the_dragon_knight_is_recruited_only_with_a_roost() {
    let h = Hero::DragonKnight;
    let mut t = town_at(4);
    assert_eq!(t.can_level_hero(h), Err("Build a Dragon Roost first".into()));
    t.gold = 10_000;
    place_roost(&mut t);
    assert_eq!(t.level_hero(h), Ok(1));
}

#[test]
fn the_heroes_screen_opens_with_a_roost() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(100.0);
    let get = |sim: &Sim<Village>| {
        let w = sim.world();
        hud(w, now_ms(w), String::new())
    };
    sim.post("devmode on");
    for _ in 0..3 {
        sim.post("dev th");
    }
    sim.run(100.0);
    let h = get(&sim);
    assert_eq!(h.town_hall, 4);
    assert!(!h.heroes_open, "Keep 4 without a Roost: no Heroes screen yet");
    let row = h.shop.iter().find(|r| r.key == "dragonroost").expect("a Build list row");
    assert_eq!((row.cost, row.res.as_str(), row.secs, row.pic.as_str()), (10_000, "gold", 0, "dragonroost"));
    sim.post("dev rich");
    sim.post("buy dragonroost");
    sim.run(100.0);
    sim.post("place");
    sim.run(100.0);
    let h = get(&sim);
    assert_eq!(sim.world().resource::<Town>().count(Kind::Roost), 1);
    assert!(h.heroes_open);
    sim.post("heroup dragonknight");
    sim.run(100.0);
    assert_eq!(sim.world().resource::<Town>().hero_level(Hero::DragonKnight), 1);
}

#[test]
fn the_pvp_base_leaves_the_roost_out() {
    let mut t = town_at(4);
    t.gold = 10_000;
    place_roost(&mut t);
    let snap = pvp::snapshot(&t, 0);
    assert!(!snap.contains("dragonroost"), "{snap}");
    assert!(snap.contains("townhall"));
    assert!(!Kind::Roost.in_pvp());
    assert!(KINDS.iter().filter(|&&k| k != Kind::Roost).all(|k| k.in_pvp()));
}

#[test]
fn a_keep_4_village_gets_a_free_roost_and_a_packed_one_a_free_price() {
    let v21 = |t: &Town| t.encode().rsplit_once('#').unwrap().0.replacen(&format!("#{SAVE_CONTRACT},"), "#21,", 1);
    // Keep 3, no knight: nothing owed.
    let t = town_at(3);
    assert_eq!(Town::decode(&v21(&t)).unwrap().count(Kind::Roost), 0);
    // Keep 4 with the knight recruited (as a v21 save could be): a free Roost.
    let mut t = town_at(4);
    t.hero_levels[Hero::DragonKnight.index()] = 2;
    let back = Town::decode(&v21(&t)).unwrap();
    assert_eq!(back.count(Kind::Roost), 1);
    assert_eq!(back.hero_level(Hero::DragonKnight), 2);
    assert_eq!(back.gold, t.gold, "free");
    // Packed solid: no gap for a 3x3. His level stays; the Roost costs 0.
    let mut packed = town_at(4);
    packed.hero_levels[Hero::DragonKnight.index()] = 2;
    let mut id = packed.next_id;
    for z in 0..GRID {
        for x in 0..GRID {
            if packed.fits(Kind::Wall, x, z, 0).is_ok() && (x % 2 == 0 || z % 2 == 0) {
                packed.buildings.push(Building { id, kind: Kind::Wall, level: 1, x, z, ..Building::default() });
                id += 1;
            }
        }
    }
    packed.next_id = id;
    // (More walls than a Keep allows isn't a village, so check the rule directly.)
    assert!(packed.free_spot(Kind::Roost).is_none());
    assert!((0..=GRID - 3).all(|z| (0..=GRID - 3).all(|x| packed.fits(Kind::Roost, x, z, 0).is_err())));
    assert_eq!(packed.price(Kind::Roost), (Res::Gold, 0), "free while he is recruited");
    packed.hero_levels[Hero::DragonKnight.index()] = 0;
    assert_eq!(packed.price(Kind::Roost), (Res::Gold, 10_000));
}

/// A Keep 5 village with its Roost and the knight; some buildings round it.
fn home() -> Town {
    let mut t = town_at(5);
    t.gold = 10_000;
    let id = place_roost(&mut t);
    t.level_hero(Hero::DragonKnight).unwrap();
    let r = t.get(id).unwrap().clone();
    // Walls and traps pressed against it, so the free tiles are a maze.
    t.gold = 5_000;
    for (dx, dz) in [(-1, 0), (-1, 1), (3, 2), (1, -2), (4, 4), (0, 3), (2, 4)] {
        let _ = t.place(Kind::Wall, r.x + dx, r.z + dz, 0);
    }
    t
}

fn tile_free(t: &Town, x: i32, z: i32) -> bool {
    t.buildings.iter().all(|b| {
        let s = b.kind.size();
        !(b.x..b.x + s).contains(&x) || !(b.z..b.z + s).contains(&z)
    })
}

#[test]
fn the_knight_wanders_round_the_roost_never_over_a_building() {
    let t = home();
    let r = t.buildings.iter().find(|b| b.kind == Kind::Roost).unwrap().clone();
    let area = roost::area(&t);
    assert!(area.len() > 8, "room to wander: {area:?}");
    let mut walked = 0;
    let mut spots = std::collections::BTreeSet::new();
    for now in (0..600_000u64).step_by(97) {
        let p = roost::pose(&t, now).expect("he is home");
        let (x, z) = (p.x.floor() as i32, p.z.floor() as i32);
        assert!(tile_free(&t, x, z), "at {now} ms he stands on a building: ({}, {})", p.x, p.z);
        // Half a tile either side of a tile centre: both tiles under him are free.
        for (ox, oz) in [(-0.3f32, 0.0f32), (0.3, 0.0), (0.0, -0.3), (0.0, 0.3)] {
            let (tx, tz) = ((p.x + ox).floor() as i32, (p.z + oz).floor() as i32);
            if p.walking {
                assert!(tile_free(&t, tx, tz) || (tx, tz) == (x, z), "{now}: his feet over a building");
            }
        }
        assert!(x >= r.x - roost::REACH && x < r.x + 3 + roost::REACH && z >= r.z - roost::REACH && z < r.z + 3 + roost::REACH);
        walked += usize::from(p.walking);
        spots.insert((x, z));
    }
    assert!(walked > 100, "he walks some of the time ({walked})");
    assert!(spots.len() > 5, "he goes to several places ({})", spots.len());
}

#[test]
fn the_knights_wander_is_the_same_every_time_and_continuous() {
    let t = home();
    let back = Town::decode(&t.encode()).unwrap();
    let mut last: Option<roost::Pose> = None;
    for now in (0..120_000u64).step_by(50) {
        let p = roost::pose(&t, now).unwrap();
        assert_eq!(Some(p), roost::pose(&back, now), "the same village, the same place");
        if let Some(l) = last {
            let step = (p.x - l.x).abs() + (p.z - l.z).abs();
            assert!(step < 0.6, "no jumps at {now} ms: {step}");
        }
        last = Some(p);
    }
}

#[test]
fn no_knight_without_him_or_his_roost() {
    let mut t = town_at(5);
    t.gold = 10_000;
    assert!(roost::pose(&t, 1000).is_none(), "no Roost");
    place_roost(&mut t);
    assert!(roost::pose(&t, 1000).is_none(), "not recruited");
    t.level_hero(Hero::DragonKnight).unwrap();
    assert!(roost::pose(&t, 1000).is_some());
}

#[test]
fn the_knight_is_drawn_at_home_and_hidden_in_a_raid() {
    let mut sim: Sim<Village> = exact_game::sim_with_art!(Options::default()).unwrap();
    sim.run(100.0);
    sim.post("devmode on");
    for _ in 0..4 {
        sim.post("dev th");
    }
    sim.post("dev rich");
    sim.post("dev army");
    sim.run(100.0);
    sim.post("buy dragonroost");
    sim.run(100.0);
    sim.post("place");
    sim.run(100.0);
    assert!(sim.world().resource::<Shown>().hero.is_none(), "not recruited yet");
    sim.post("heroup dragonknight");
    sim.run(200.0);
    let e = sim.world().resource::<Shown>().hero.expect("drawn at home");
    assert!(sim.world().get::<Transform>(e).is_some());
    sim.post("attack 0");
    sim.run(200.0);
    assert!(fight::active(sim.world()));
    assert!(sim.world().resource::<Shown>().hero.is_none(), "hidden in a raid");
}
