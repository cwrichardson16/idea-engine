//! Painted menu art (ART-IN-GAME-PLAN.md, phase A): every picture the menus can
//! ask for exists, at the paths app.contract builds (`bPic`, `troopPic`,
//! `heroPic`), and the set stays lean. tools/art-cutout.mjs writes them.
use std::path::{Path, PathBuf};
use village_logic::economy::{KINDS, TROOPS, TROOP_TOP};
use village_logic::heroes::HEROES;
use village_logic::screens::pic;

fn village() -> PathBuf {
    // The tests build from a generated crate one folder below village/ (as bots.rs and paint.rs find theirs).
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The contract's own picture functions, so a renamed path fails here too.
#[test]
fn contract_builds_these_paths() {
    let contract = std::fs::read_to_string(village().join("app.contract")).unwrap();
    for line in [
        "fn troopPic(key: string, level: number): string = key == \"thunderbolt\" ? portrait(key) : `assets/portraits/${key}-${min(5, max(1, level))}.webp`",
        "fn heroPic(key: string, look: number): string = `assets/portraits/${key}-${min(6, max(1, look))}.webp`",
        "fn bPic(pic: string, level: number): string = `assets/icons/b-${pic}-${min(bTop(pic), max(1, level))}.webp`",
    ] {
        assert!(contract.contains(line), "app.contract lost: {line}");
    }
    // bTop clamps each building to its top level, which must be the game's
    // (the Ballista's menu picture stops at its last crossbow, `menu_top`).
    let top = contract.lines().find(|l| l.starts_with("fn bTop(pic: string): number = ")).expect("app.contract lost fn bTop");
    for kind in KINDS {
        let want = format!("pic == \"{}\" ? {} ", pic(kind), menu_top(kind));
        let want_last = format!("pic == \"{}\" ? {}", pic(kind), menu_top(kind));
        assert!(top.contains(&want) || top.ends_with(&want_last), "bTop has the wrong top level for {}: want {}", pic(kind), kind.max_level());
    }
    assert_eq!(TROOP_TOP, 5, "troopPic clamps to 5 looks: cut art for the new levels and change it");
}

/// The highest level with its own menu picture: the game's top level, except
/// the Ballista, whose painted levels 6-10 show a stone tower while the game's
/// model stays a crossbow (owner 2026-12-04): its menus stop at level 5's art.
fn menu_top(kind: village_logic::economy::Kind) -> u8 {
    if kind == village_logic::economy::Kind::Cannon { 5 } else { kind.max_level() }
}

#[test]
fn every_picture_the_menus_show_exists() {
    let v = village();
    let mut missing = Vec::new();
    let mut bytes = 0u64;
    let mut check = |rel: String| match std::fs::metadata(v.join(&rel)) {
        Ok(m) if m.len() > 1000 => bytes += m.len(),
        _ => missing.push(rel),
    };
    for kind in KINDS {
        for level in 1..=menu_top(kind) {
            check(format!("assets/icons/b-{}-{level}.webp", pic(kind)));
        }
    }
    for troop in TROOPS {
        for level in 1..=TROOP_TOP {
            check(format!("assets/portraits/{}-{level}.webp", troop.key()));
        }
    }
    for hero in HEROES.into_iter().filter(|h| h.enabled()) {
        let looks = u32::from(hero.look_tier(hero.max_level())) + 1;
        assert_eq!(looks, 6, "heroPic clamps to 6 looks");
        for look in 1..=looks {
            check(format!("assets/portraits/{}-{look}.webp", hero.key()));
        }
    }
    assert!(missing.is_empty(), "missing menu art: {missing:?}");
    // Lean: the whole painted set under 5 MB (2.4 MB when cut, 2026-12-03).
    assert!(bytes < 5_000_000, "menu art is {bytes} bytes");
}
