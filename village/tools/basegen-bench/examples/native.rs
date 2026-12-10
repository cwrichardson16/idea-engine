//! Native: every case's work and time; the slowest, the most work for a
//! found layout, and the most for a None.
use std::time::Instant;
use basegen_bench::{cases, run};

fn main() {
    let cs = cases();
    let (mut worst_ms, mut worst_label) = (0f64, String::new());
    let (mut max_ok, mut max_ok_label) = (0u64, String::new());
    let (mut max_none, mut nones) = (0u64, 0usize);
    let mut ms_per_unit = 0f64;
    let mut max_bot = 0u64;
    let all = Instant::now();
    for c in &cs {
        let t0 = Instant::now();
        let (ok, w) = run(c);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        if ms > worst_ms { worst_ms = ms; worst_label = format!("{} ({} units, found {ok})", c.label, w); }
        if ok && w > max_ok { max_ok = w; max_ok_label = c.label.clone(); }
        if !ok { nones += 1; max_none = max_none.max(w); }
        if c.label.starts_with("stress") { println!("native: {} {ms:.1} ms, {w} units, found {ok}", c.label); }
        if c.label.starts_with("bot") && w > max_bot { max_bot = w; }
        if w > 0 { ms_per_unit = f64::max(ms_per_unit, ms / w as f64); }
    }
    println!("native: {} cases in {:.0} ms", cs.len(), all.elapsed().as_secs_f64() * 1000.0);
    println!("native: slowest {worst_ms:.1} ms: {worst_label}");
    println!("native: most work for a found layout {max_ok} units: {max_ok_label}");
    println!("native: {nones} cases with no layout, most work {max_none}");
    println!("native: the bots' tries need at most {max_bot} units");
    println!("native: at most {:.4} ms per unit", ms_per_unit);
}
