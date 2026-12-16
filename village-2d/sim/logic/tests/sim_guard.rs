//! The 2D sim stays on the same pure tests as `village/logic`, and the rule
//! sources stay on the hash in `SIM_GUARD.txt`. Tests that drive the Exact
//! world (`Sim<Village>`, `sim_with_art!`) are not copied: they cannot run
//! without that engine. A new village test that is pure and not copied fails
//! this check.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn village_tests() -> PathBuf {
    repo().join("village/logic/tests")
}

fn our_tests() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests")
}

fn engine_bound(text: &str) -> bool {
    text.contains("sim_with_art!") || text.contains("Sim<Village>") || text.contains(".world()")
}

#[test]
fn shared_tests_match_village_and_engine_tests_are_named() {
    let mut ported = 0usize;
    let mut engine = 0usize;
    for entry in fs::read_dir(village_tests()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let name = path.file_name().unwrap();
        let ours = our_tests().join(name);
        if ours.is_file() {
            let a = fs::read(&path).unwrap();
            let b = fs::read(&ours).unwrap();
            assert_eq!(a, b, "{} drifted from village/logic/tests", name.to_string_lossy());
            ported += 1;
        } else {
            let text = fs::read_to_string(&path).unwrap();
            assert!(
                engine_bound(&text),
                "{} is not ported and does not need the Exact world",
                name.to_string_lossy()
            );
            engine += 1;
        }
    }
    assert_eq!(ported, 19, "the pure village tests");
    assert!(engine >= 36, "engine-bound tests still accounted for, got {engine}");
    let extra = fs::read_to_string(our_tests().join("referee_fixtures.rs")).unwrap();
    assert!(extra.contains("raid-check"), "the raid-check fixture test stays");
}

fn rule_files() -> Vec<PathBuf> {
    let sim = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for dir in ["logic/src", "exact_game/src", "exact_game_derive/src", "wasm/src"] {
        let mut walk = vec![sim.join(dir)];
        while let Some(dir) = walk.pop() {
            for entry in fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk.push(path);
                } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                    files.push(path);
                }
            }
        }
    }
    files.sort();
    files
}

fn source_hash() -> String {
    let sim = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut body = Vec::new();
    for path in rule_files() {
        let rel = path.strip_prefix(&sim).unwrap();
        body.extend(rel.to_string_lossy().as_bytes());
        body.push(0);
        body.extend(fs::read(&path).unwrap());
    }
    let mut child = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write;
    child.stdin.take().unwrap().write_all(&body).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap().split_whitespace().next().unwrap().to_string()
}

#[test]
fn rule_sources_match_the_guard() {
    let pin = include_str!("../../SIM_GUARD.txt");
    let want = pin.lines().next().unwrap().trim();
    let got = source_hash();
    assert_eq!(got, want, "rule sources drifted; rebuild wasm and update SIM_GUARD.txt");
    let _ = Path::new(".");
}
