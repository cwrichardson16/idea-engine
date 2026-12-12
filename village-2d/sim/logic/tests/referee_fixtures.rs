//! Byte match against the raid-check fixtures and a decode of the save fixtures
//! the viewer loads. Not one of the 18 game tests.

use serde_json::Value;
use village_logic::api::load_kept;
use village_logic::door::replay_json;

fn fixture(rel: &str) -> String {
    let path = format!("{}/../../{}", env!("CARGO_MANIFEST_DIR"), rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn same_json(got: &str, expect: &str, name: &str) {
    let g: Value = serde_json::from_str(got).unwrap_or_else(|e| panic!("{name}: {e}: {got}"));
    let e: Value = serde_json::from_str(expect).unwrap();
    assert_eq!(g, e, "{name}: verdict drifted from raid-check");
    assert_eq!(got, expect.trim(), "{name}: verdict bytes drifted");
}

#[test]
fn raid_fixtures_match_the_referee() {
    for name in ["raid", "raid-balloon", "raid-strip", "raid-wallring"] {
        let input = fixture(&format!("supabase/functions/raid-check/fixtures/{name}.json"));
        let expect = fixture(&format!("supabase/functions/raid-check/fixtures/{name}.expect.json"));
        same_json(&replay_json(&input), &expect, name);
    }
}

#[test]
fn save_fixtures_decode() {
    for name in ["grown-village.txt", "keep8-busy.txt", "keep8-army.txt"] {
        let text = fixture(&format!("tools/fixtures/{name}"));
        let (now, town) = load_kept(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(town.valid(), "{name} is not a valid village");
        assert!(town.buildings.len() > 4, "{name} lost its buildings");
        let _ = now;
        let back = village_logic::economy::Town::decode(&town.encode()).expect("encode round-trip");
        assert_eq!(back, town, "{name} encode is not stable");
    }
}
