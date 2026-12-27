//! Host-side span generation only. No emulated clocks or panel transfer.
use constellation_core::surface::Disk;
use std::{hint::black_box, time::Instant};
fn main() {
    for mode in ["alternating", "fixed"] {
        let mut d = Disk::default();
        let now = Instant::now();
        let mut count = 0;
        for n in 0..2000 {
            let r = if mode == "fixed" || n % 2 == 0 {
                124
            } else {
                37
            };
            count += black_box(d.rows(black_box(r))).len();
        }
        println!(
            "{mode}: 2000 frames, {} builds, {count} spans consumed, {:?} elapsed",
            d.builds,
            now.elapsed()
        )
    }
}
