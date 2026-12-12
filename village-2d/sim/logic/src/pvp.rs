//! The defender snapshot (`village/logic/src/pvp.rs::snapshot`). The rest of
//! that file is the Find-a-Match world adapter (`pvp::command`, server calls).

use crate::economy::*;

/// The defender-facing snapshot of `town` at village time `now`.
pub fn snapshot(town: &Town, now: u64) -> String {
    let power = town.power();
    let mut plan = Vec::new();
    let mut walls = Vec::new();
    let mut traps = Vec::new();
    for b in town.buildings.iter().filter(|b| b.level > 0 && b.kind.in_pvp()) {
        if b.kind.scores() {
            let held = match b.kind.production(b.level) {
                Some((_, _, holds)) => u64::from(b.waiting_in(now, power)).min(holds),
                None => 0,
            };
            let (g, e) = match b.kind {
                Kind::GoldMine => (held, 0),
                Kind::ElixirCollector => (0, held),
                _ => (0, 0),
            };
            plan.push(format!("[\"{}\",{},{},{},{g},{e}]", b.kind.key(), b.level, b.x, b.z));
        } else if b.kind == Kind::Wall {
            walls.push(format!("[{},{},{}]", b.level, b.x, b.z));
        } else if b.kind.is_trap() && town.armed(b.id) {
            traps.push(format!("[\"{}\",{},{},{},{}]", b.kind.key(), b.level, b.x, b.z, b.id));
        }
    }
    let troops: Vec<String> = TROOPS
        .iter()
        .map(|t| format!("\"{}\":{}", t.key(), town.troop_levels.get(t.index()).copied().unwrap_or(1).max(1)))
        .collect();
    let spells: Vec<String> = SPELLS
        .iter()
        .map(|s| format!("\"{}\":{}", s.key(), town.spell_levels.get(s.index()).copied().unwrap_or(1).max(1)))
        .collect();
    format!(
        "{{\"v\":1,\"keep\":{},\"gold\":{},\"grain\":{},\"plan\":[{}],\"walls\":[{}],\"traps\":[{}],\"levels\":{{\"troops\":{{{}}},\"spells\":{{{}}}}}}}",
        town.town_hall_level(),
        town.gold,
        town.elixir,
        plan.join(","),
        walls.join(","),
        traps.join(","),
        troops.join(","),
        spells.join(",")
    )
}
