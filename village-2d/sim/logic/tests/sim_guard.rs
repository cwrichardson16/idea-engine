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

/// The 2D-only sources in `logic/src`. Everything else is compiled from `village/logic/src`.
const LOCAL: [&str; 7] = ["api", "door", "fight", "host", "lib", "look", "pvp"];
const SHARED_PREFIX: &str = "../../../../village/logic/src/";

/// `(module, path)` for each `#[path = ...]` module in `logic/src/lib.rs`.
fn shared_modules() -> Vec<(String, String)> {
    let lib = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs")).unwrap();
    let lines: Vec<&str> = lib.lines().collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("#[path = \"") {
            let path = rest.strip_suffix("\"]").expect("one #[path] per line").to_string();
            let next = lines[i + 1].trim();
            let name = next.trim_start_matches("pub ").strip_prefix("mod ").and_then(|n| n.strip_suffix(';'));
            out.push((name.expect("#[path] is followed by its mod line").to_string(), path));
        }
    }
    out
}

/// Repo-relative label + absolute path of every source the 2D rules compile.
fn rule_files() -> Vec<(String, PathBuf)> {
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
                    let rel = path.strip_prefix(&sim).unwrap().to_string_lossy().to_string();
                    files.push((rel, path));
                }
            }
        }
    }
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    for (_, p) in shared_modules() {
        let rel = p.strip_prefix(SHARED_PREFIX).unwrap_or(&p);
        files.push((format!("village/logic/src/{rel}"), src.join(&p)));
    }
    files.sort();
    files
}

#[test]
fn shared_rules_come_from_village_logic() {
    let shared = shared_modules();
    let want = [
        "basegen", "battle", "bots", "camps", "economy", "heroes", "layout", "paint", "paint_cards",
        "paint_masks", "referee", "roost", "screens",
    ];
    let names: Vec<&str> = shared.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, want, "the 13 shared rule modules, in lib.rs order");
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    for (name, path) in &shared {
        assert_eq!(path, &format!("{SHARED_PREFIX}{name}.rs"), "{name} must compile village/logic/src/{name}.rs");
        assert!(src.join(path).is_file(), "{path} missing");
    }
    let mut local: Vec<String> = fs::read_dir(&src)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("rs"))
        .map(|p| p.file_stem().unwrap().to_string_lossy().to_string())
        .collect();
    local.sort();
    assert_eq!(local, LOCAL, "a rule file was copied into logic/src; compile it from village/logic/src instead");
    // Every other `mod x;` in lib.rs is a 2D-only file (no second copy can sneak in by another name).
    let lib = fs::read_to_string(src.join("lib.rs")).unwrap();
    let lines: Vec<&str> = lib.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim().trim_start_matches("pub ");
        if let Some(name) = t.strip_prefix("mod ").and_then(|n| n.strip_suffix(';')) {
            let pathed = i > 0 && lines[i - 1].trim().starts_with("#[path");
            assert!(pathed || LOCAL.contains(&name), "mod {name} is neither shared nor 2D-only");
        }
    }
}

fn source_hash() -> String {
    let mut body = Vec::new();
    for (rel, path) in rule_files() {
        body.extend(rel.as_bytes());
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
