//! Replays one raid JSON `n` times and prints the CPU time of each run
//! (for profiling one case): `cargo run --release --example one -- <raid.json> [n]`.
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("a raid .json");
    let n: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(3);
    let text = std::fs::read_to_string(path).unwrap();
    for _ in 0..n {
        let t = Instant::now();
        let out = village_referee::replay_json(&text);
        println!("{:8.2} ms {out}", t.elapsed().as_secs_f64() * 1000.0);
    }
}
