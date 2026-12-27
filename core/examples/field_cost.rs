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
            black_box(constellation_core::fit::Choice::search(i, &p, 300, 15));
        }
        println!("1000 full searches {:?}", start.elapsed());
        let code = p.field_code(i).unwrap();
        let start = Instant::now();
        for _ in 0..100000 {
            black_box(Plan::from_field_code(black_box(&code)));
        }
        println!("{code}   100000 decodes {:?}", start.elapsed());
        let grid = p.grid(i);
        let mut c = constellation_core::coverage::Coverage::new(&grid);
        for j in (0..grid.count).step_by(2) {
            c.select(j);
            c.toggle();
        }
        let start = Instant::now();
        for _ in 0..1000 {
            black_box(c.best());
        }
        println!(
            "{}B cached cells+flags, 1000 recovery rankings {:?}",
            c.bytes(),
            start.elapsed()
        );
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
