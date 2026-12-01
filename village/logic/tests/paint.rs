//! The roof/gold grade (look::PAINTED) names the right glTF materials.
use village_logic::look::{MUTED, PAINTED};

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
    json[start..end]
        .split("\"name\":\"")
        .skip(1)
        .map(|s| s[..s.find('"').unwrap()].to_string())
        .collect()
}

#[test]
fn every_roof_and_gold_material_is_muted_by_its_index() {
    let models = ["ballista", "barracks", "farm", "granary", "keep_1", "keep_2", "keep_3", "lodge", "mint", "muster", "treasury", "watchtower"];
    for model in models {
        let names = material_names(model);
        let want: Vec<(u32, &str)> = names
            .iter()
            .enumerate()
            .filter(|(_, n)| MUTED.iter().any(|(m, _)| m == n))
            .map(|(i, n)| (i as u32, n.as_str()))
            .collect();
        let have = PAINTED.iter().find(|(m, _)| *m == model).map(|(_, v)| v.to_vec()).unwrap_or_default();
        assert_eq!(have, want, "{model}: materials {names:?}");
    }
}
