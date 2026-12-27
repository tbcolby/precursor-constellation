use constellation_core::{lab::Audit, optics::*, planning::Plan};
use std::{hint::black_box, time::Instant};
fn main() {
    for wide in [false, true] {
        let i = Input {
            margin_pct: if wide { 20 } else { 0 },
            ..Default::default()
        };
        let mut p = Plan::from_frame(i);
        if wide {
            p.change_size(-1);
            p.change_overlap(1);
            p.change_overlap(1);
        }
        let start = Instant::now();
        for _ in 0..1000 {
            black_box(Audit::run(i, &p));
        }
        println!(
            "{} panels, 1000 uncached audits {:?}",
            p.grid(i).count,
            start.elapsed()
        )
    }
}
