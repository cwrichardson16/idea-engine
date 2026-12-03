//! Level looks (levels.rs): every building kind at every level it reaches
//! resolves to a look, and every pair of adjacent levels looks different.
//! "Every level" is the economy's top (Keep 8) or the highest a campaign
//! camp uses, whichever is higher.
use village_logic::art_table::MODEL_ART;
use village_logic::camps::CAMPS;
use village_logic::economy::{Kind, KINDS};
use village_logic::levels::{look, model_art, recolours, signature};
use village_logic::level_models;

/// The highest level `kind` is ever drawn at: a village's or a camp's.
fn top(kind: Kind) -> u8 {
    let camp = CAMPS.iter().flat_map(|c| c.has.iter()).filter(|(k, ..)| *k == kind).map(|&(_, l, _)| l).max().unwrap_or(0);
    let hall = if kind == Kind::TownHall { CAMPS.iter().map(|c| c.hall).max().unwrap_or(0) } else { 0 };
    kind.max_level().max(camp).max(hall)
}

/// The tops the brief names (economy up to Keep 8, camps' defences).
#[test]
fn the_tops_cover_villages_and_camps() {
    use Kind::*;
    for (kind, want) in [(Cannon, 10), (ArcherTower, 10), (AirDefense, 6), (Mortar, 6), (Wall, 8), (TownHall, 8), (GoldMine, 12)] {
        assert!(top(kind) >= want, "{kind:?}: top {} < {want}", top(kind));
    }
    // The camps' Wizard Towers (our Mage Tower) go up to 4.
    assert!(top(MageTower) >= 4);
}

#[test]
fn every_kind_and_level_has_a_look_and_neighbours_differ() {
    let mut checked = 0;
    for kind in KINDS {
        let top = top(kind);
        for level in 1..=top {
            let models = level_models(kind, level);
            for m in &models {
                assert!(model_art(m).is_some(), "{kind:?} {level}: {m} is not in art_table (run tools/art_table.py)");
            }
            let lk = look(kind, level);
            assert!(lk.tall >= 1.0, "{kind:?} {level}: no look");
            if level > 1 {
                let (a, b) = (signature(kind, level - 1, &level_models(kind, level - 1)), signature(kind, level, &models));
                assert_ne!(a, b, "{kind:?} levels {} and {level} look the same", level - 1);
            }
            checked += 1;
        }
    }
    assert!(checked > 100, "only {checked} kind-levels");
}

/// Each level step that recolours does so on materials the model really has.
#[test]
fn recolours_name_real_materials() {
    for kind in KINDS {
        for level in 1..=top(kind) {
            for m in level_models(kind, level) {
                let (mats, _) = model_art(m).unwrap();
                for (name, ..) in recolours(mats, &look(kind, level)) {
                    assert!(mats.contains(&name), "{kind:?} {level} {m}: {name}");
                }
            }
        }
    }
}

fn material_names(file: &str) -> Vec<String> {
    let path = format!("{}/../../art/custom/{file}.glb", env!("CARGO_MANIFEST_DIR"));
    let b = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let n = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    let json = std::str::from_utf8(&b[20..20 + n]).unwrap();
    let start = json.find("\"materials\":[").expect("materials") + "\"materials\":[".len();
    let (mut depth, mut end) = (1, start);
    for (i, c) in json[start..].char_indices() {
        match c {
            '[' | '{' => depth += 1,
            ']' | '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            end = start + i;
            break;
        }
    }
    // Only each material's own "name" (an extension object has none).
    json[start..end]
        .split("\"name\":\"")
        .skip(1)
        .map(|s| s[..s.find('"').unwrap()].to_string())
        .collect()
}

/// The generated table matches the exported files (re-run tools/art_table.py after an export).
#[test]
fn the_art_table_matches_the_glbs() {
    for (model, mats, _) in MODEL_ART {
        assert_eq!(material_names(model), mats.iter().map(|s| s.to_string()).collect::<Vec<_>>(), "{model}");
    }
}

/// Every kind climbs the whole ladder: level 1 is step 1, its top is the top
/// step, and each level is a step higher than the one before.
#[test]
fn every_kind_spans_the_ladder() {
    use village_logic::levels::{step, STEPS};
    for kind in KINDS {
        let t = kind.max_level();
        if t < 2 {
            continue;
        }
        assert_eq!(step(kind, 1), 1, "{kind:?}");
        assert_eq!(step(kind, t), STEPS, "{kind:?}");
        for l in 2..=t {
            assert!(step(kind, l) > step(kind, l - 1), "{kind:?} {l}");
        }
    }
}

/// What shows at game zoom: the recolours of big surfaces (stone, a roof,
/// timber or earth standing in for one, glow, a wall's cap), the model, and
/// the big parts (pennants, braziers, height, spikes, a trap's bands). Trim
/// (`roof_dark`, iron, the model's banners) and ornaments don't count.
fn big(kind: Kind, level: u8) -> String {
    use village_logic::levels::trap_band;
    const SMALL: &[&str] = &["roof_dark", "iron", "banner", "banner_blue"];
    let models = level_models(kind, level);
    let lk = look(kind, level);
    let mut s = format!("{models:?}");
    for m in &models {
        let (mats, _) = model_art(m).unwrap();
        let shown: Vec<_> = recolours(mats, &lk).into_iter().filter(|(name, ..)| !SMALL.contains(name)).collect();
        s += &format!("{shown:?}");
    }
    if kind.is_trap() {
        return s + &format!("{:?}", trap_band(level));
    }
    if models.is_empty() {
        s += &format!("stone{} roof{}", lk.stone, lk.roof);
    }
    s + &format!(" flags{}{} braziers{} tall{} spikes{}", lk.flags, lk.flag, lk.braziers, lk.tall, lk.spikes)
}

/// Neighbouring levels differ in something big, not only in trim or an
/// ornament (the skeptic's Ballista 2 vs 3, 2026-12-02).
#[test]
fn neighbours_differ_in_something_big() {
    for kind in KINDS {
        for level in 2..=top(kind) {
            assert_ne!(big(kind, level - 1), big(kind, level), "{kind:?} levels {} and {level} differ only in trim", level - 1);
        }
    }
}
