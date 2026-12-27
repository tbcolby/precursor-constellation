//! Emit a synthetic exercise or verify a complete file supplied on stdin.
use constellation_core::{study::Study, App};
use std::io::{self, Read};
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--sample") {
        let mut app = App::default();
        app.demo("repair");
        println!(
            "{}",
            serde_json::to_string_pretty(&app.lab.study().unwrap()).unwrap()
        );
        return;
    }
    let mut bytes = Vec::new();
    let read = io::stdin()
        .take(Study::MAX as u64 + 1)
        .read_to_end(&mut bytes);
    if let Some(lab) = read.ok().and_then(|_| Study::replay(&bytes)) {
        let (a, b) = lab.pair();
        println!(
            "SIM verified A {} panels, B {} panels, {} missing",
            a.panels,
            b.panels,
            lab.coverage.missing().count()
        );
    } else {
        eprintln!("Study rejected. Expected a reproducible v1 simulation under 32 KiB.");
        std::process::exit(1);
    }
}
