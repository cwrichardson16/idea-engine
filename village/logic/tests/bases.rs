//! Better practice bases (owner 12-10): the 120 bots' layouts redone by
//! `basegen` (logic/src/basegen.rs). Each keeps everything but where its
//! pieces stand; each new layout is valid, has nothing droppable inside its
//! walls, keeps a drop edge and stays winnable by a fair army.
use village_logic::basegen::{self, Template, TEMPLATES};
use village_logic::battle::*;
use village_logic::bots::*;
use village_logic::economy::*;

fn json(all: &[Bot]) -> String {
    let rows: Vec<String> = all
        .iter()
        .map(|b| {
            let plan: Vec<String> = b.buildings.iter().map(|p| format!("[\"{}\",{},{},{},{},{}]", p.kind.key(), p.level, p.x, p.z, p.gold, p.elixir)).collect();
            let walls: Vec<String> = b.walls.iter().map(|w| format!("[{},{},{}]", w.0, w.1, w.2)).collect();
            let traps: Vec<String> = b.traps.iter().map(|t| format!("[\"{}\",{},{},{},{}]", t.0.key(), t.1, t.2, t.3, t.4)).collect();
            format!(
                "{{\"id\":{},\"keep\":{},\"name\":\"{}\",\"template\":\"{}\",\"plan\":[{}],\"walls\":[{}],\"traps\":[{}]}}",
                b.id,
                b.keep,
                b.name,
                b.template.map_or("", |t| t.name()),
                plan.join(","),
                walls.join(","),
                traps.join(",")
            )
        })
        .collect();
    format!("[\n{}\n]\n", rows.join(",\n"))
}

/// Writes the seed and new layouts as JSON to $BASES_DUMP (for the pictures).
#[test]
#[ignore]
fn dump_layouts() {
    let dir = std::env::var("BASES_DUMP").expect("BASES_DUMP");
    std::fs::write(format!("{dir}/seed.json"), json(&seed_bots())).unwrap();
    std::fs::write(format!("{dir}/new.json"), json(&bots())).unwrap();
}

#[test]
fn every_bot_gets_a_new_layout_with_nothing_droppable_inside_its_walls() {
    let (seeds, all) = (seed_bots(), bots());
    let mut bad = Vec::new();
    for (s, b) in seeds.iter().zip(&all) {
        if b.missing != 0 {
            bad.push(format!("bot {} (Keep {}, {} walls): no layout", b.id, b.keep, s.walls.len()));
            continue;
        }
        let plan = b.plan();
        let holes = basegen::drop_holes(&plan);
        let comp = basegen::compartments(&plan);
        println!("bot {:3} Keep {} {:12} walls {:3} compartments {} holes {}", b.id, b.keep, b.template.map_or("-", |t| t.name()), b.walls.len(), comp, holes);
        if holes != 0 || !basegen::valid(&plan) {
            bad.push(format!("bot {}: {holes} holes", b.id));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
