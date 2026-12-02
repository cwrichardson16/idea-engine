//! Level looks (levels.rs): every building kind at every level it reaches
//! resolves to a look, and every pair of adjacent levels looks different.
use village_logic::art_table::MODEL_ART;
use village_logic::economy::KINDS;
use village_logic::levels::{look, model_art, recolours, signature};
use village_logic::level_models;

#[test]
fn every_kind_and_level_has_a_look_and_neighbours_differ() {
    let mut checked = 0;
    for kind in KINDS {
        let top = kind.max_level();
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
        for level in 1..=kind.max_level() {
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
