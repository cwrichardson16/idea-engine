fn main() {
    let path = std::env::args().nth(1).expect("a raid .json");
    let text = std::fs::read_to_string(path).unwrap();
    println!("{}", village_logic::door::replay_json(&text));
}
