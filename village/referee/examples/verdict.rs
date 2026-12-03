//! Prints the native referee's verdict for one raid JSON (the expected answer
//! the raid-check function's wasm must match):
//! `cargo run --release --example verdict -- <raid.json>`.

fn main() {
    let path = std::env::args().nth(1).expect("a raid .json");
    let text = std::fs::read_to_string(path).unwrap();
    println!("{}", village_referee::replay_json(&text));
}
