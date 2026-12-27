//! Offline host rendering for an exported v1 record. No PDDB reader or transport.
use constellation_core::records::{Plate, MAX_RECORD};
use std::io::{self, Read};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    io::stdin()
        .take(MAX_RECORD as u64 + 1)
        .read_to_end(&mut bytes)?;
    let p = Plate::checked(&bytes).ok_or("unrecognized or inconsistent field plate")?;
    let s = &p.prediction;
    println!("# Moon · SIM · {}\n", p.id);
    println!(
        "{} / {} {:.0} mm / {} original px",
        p.camera, p.train, s.focal_mm, s.width_px
    );
    println!(
        "\n{} mdeg / {}% each edge / {}",
        p.input.angle_mdeg, p.input.margin_pct, p.model
    );
    println!(
        "\n{} · {} · {:.2} mm · {:.1} px",
        s.verdict,
        s.headline(),
        s.diameter_mm,
        s.diameter_px
    );
    let scale = s.width_mm / 60.;
    let h = (s.height_mm / scale / 4.).round() as i32;
    println!("\n    +{}+", "-".repeat(61));
    for y in -h..=h {
        let row: String = (-30..=30)
            .map(|x: i32| {
                let d2 = (x * x + 4 * y * y) as f64 * scale * scale;
                if d2 <= s.diameter_mm * s.diameter_mm / 4. {
                    '#'
                } else {
                    ' '
                }
            })
            .collect();
        println!("    |{row}|");
    }
    println!("    +{}+\n", "-".repeat(61));
    if let Some(c) = p.measurement {
        println!(
            "Test {:?} · {} px · {:.2} mm · {:.2}% residual\n",
            c.evidence, c.px, c.estimated_mm, c.residual_pct
        );
    }
    let a = p.annotation;
    println!(
        "{} · {} · {}\n",
        a.id,
        a.clock,
        a.utc_ms
            .map(|t| format!("{t} ms UTC"))
            .unwrap_or_else(|| "unknown time".into())
    );
    for line in a.text.lines() {
        let plain: String = line.chars().filter(|c| !c.is_control()).collect();
        println!("    {plain}");
    }
    Ok(())
}
