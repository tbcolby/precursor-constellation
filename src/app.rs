//! Draw to GAM's measured content area. No image decoder runs on the handheld.
use constellation_core::surface::Disk;
use constellation_core::{display::Scene, View};
use gam::{menu::Point, GlyphStyle};
use precursor_appkit::screen::Screen;
fn diagram(screen: &Screen, v: &Scene, disk: &mut Disk, top: isize, height: isize) {
    let w = screen.size().x - 22;
    let s = &v.solution;
    let scale = (254.0 / s.diameter_mm)
        .min(w as f64 / s.width_mm)
        .min((height - 5) as f64 / s.height_mm.max(s.diameter_mm));
    let (a, b) = (
        (s.width_mm * scale * 0.5) as isize,
        (s.height_mm * scale * 0.5) as isize,
    );
    let (x, y) = (screen.size().x / 2, top + height / 2);
    let r = (s.diameter_mm * scale * 0.5).round() as isize;
    let box_at = |i, j| screen.frame(Point::new(x - i, y - j), Point::new(x + i, y + j), 1);
    if r < 1 {
        box_at(a, b);
        screen.text(y - 10, GlyphStyle::Small, "  <1 px   center locator +");
        return;
    }
    let clip = (
        (0, top as i32),
        ((screen.size().x - 1) as i32, (top + height) as i32),
    );
    let rows = disk.rows(r as u8);
    screen.lines(
        rows.iter().filter_map(|&[l, h, j]| {
            let dy = j as isize - r;
            let py = (y + dy) as i32;
            let lo = (x + l as isize - r) as i32;
            let hi = (x + h as isize - r) as i32;
            (dy.abs() < b).then_some(((lo, py), (hi, py)))
        }),
        clip,
        1,
    );
    if r > b {
        // Only the endpoints continue outside the physical frame.
        let mut index = 0;
        while index < rows.len() {
            let [lo, _, j] = rows[index];
            while index < rows.len() && rows[index][2] == j {
                index += 1
            }
            let dy = j as isize - r;
            if dy.abs() <= b || (dy.abs() / 4) % 2 != 0 {
                continue;
            }
            let hi = rows[index - 1][1];
            for mark in [lo, hi] {
                let i = x + mark as isize - r;
                screen.line(Point::new(i, y + dy), Point::new(i + 1, y + dy));
            }
        }
    }
    box_at(a, b);
    if v.margin > 0 {
        let ax = a - a * v.margin as isize / 50;
        let by = b - b * v.margin as isize / 50;
        // Inward corner ticks leave the silhouette visible.
        for i in [-1, 1] {
            for j in [-1, 1] {
                let q = Point::new(x + i * ax, y + j * by);
                screen.line(q, Point::new(q.x - 9 * i, q.y));
                screen.line(q, Point::new(q.x, q.y - 9 * j));
            }
        }
    }
    if let Some(p) = v.measured {
        let m = (p as f64 * s.width_mm * scale / s.width_px as f64 / 2.) as isize;
        for i in [x - m, x + m] {
            screen.line(Point::new(i, y - b - 8), Point::new(i, y - b + 6));
            screen.line(Point::new(i - 3, y - b - 8), Point::new(i + 3, y - b - 8));
        }
    }
}
pub fn paint(screen: &Screen, v: &Scene, disk: &mut Disk) {
    use GlyphStyle::{Bold, Regular, Small};
    screen.clear();
    let (w, h) = (screen.size().x, screen.size().y);
    let lh = screen.line_height(Small).max(14) + 1;
    let row = screen.line_height(Regular).max(lh) + 5;
    let bottom = h - lh - 5;
    let status = bottom - lh - 6;
    let label = |y, is, text: &str| {
        screen.text_in(Point::new(9, y), Point::new(w - 7, y + row), is, text);
    };
    label(1, Small, &format!("CONSTELLATION  /  {}", v.title));
    screen.line(Point::new(6, lh + 4), Point::new(w - 6, lh + 4));
    label(lh + 9, Bold, &v.headline);
    label(lh + 9 + row, Regular, &v.detail);
    let mut at = lh + 2 * row + 15;
    if v.view == View::Frame {
        let height = (status - at - 4 * row - 12).max(0);
        if height > 40 {
            diagram(screen, v, disk, at, height);
            at += height + 6;
        }
        for (index, name) in ["Glass", "Body", "Moon", "Margin"].iter().enumerate() {
            let value = &v.lines[index];
            if index == v.row {
                screen.frame(Point::new(5, at), Point::new(w - 6, at + row - 1), 2);
            }
            label(
                at + 2,
                Small,
                &format!("{} {name}", if index == v.row { ">" } else { " " }),
            );
            screen.text_right(Point::new(w - 12, at + 2), (w - 95) as u16, Regular, value);
            at += row;
        }
    } else {
        let mut end = status;
        if let Some(d) = &v.diagram {
            let x = (w - 276) / 2;
            let y = status - 152;
            if x >= 0 && y - at >= lh * v.lines.len() as isize {
                end = y - 4;
                screen.circles(
                    [(((x + 138) as i32, (y + 73) as i32), d.radius.max(1))],
                    1,
                    false,
                );
                for &[l, r, j] in &d.hatch {
                    screen.line(
                        Point::new(x + l as isize, y + j as isize),
                        Point::new(x + r as isize, y + j as isize),
                    );
                }
                for (i, &[l, t, r, b]) in d.boxes.iter().enumerate() {
                    screen.frame(
                        Point::new(x + l as isize, y + t as isize),
                        Point::new(x + r as isize, y + b as isize),
                        if i == d.selected { 3 } else { 1 },
                    )
                }
            }
        }
        let step = ((end - at) / v.lines.len().max(1) as isize).clamp(lh, row + 4);
        for line in &v.lines {
            if at + lh > status {
                break;
            }
            let ascii: String = line
                .chars()
                .map(|c| if c.is_ascii() { c } else { '?' })
                .collect();
            label(at, Small, &ascii);
            at += step;
        }
    }
    label(status, Small, &v.status);
    screen.line(Point::new(4, bottom - 3), Point::new(w - 4, bottom - 3));
    for (i, name) in v.keys.iter().enumerate() {
        if !name.is_empty() {
            let a = i as isize * w / 4;
            screen.text_centered(
                Point::new(a, bottom),
                Point::new(a + w / 4 - 1, h - 1),
                Small,
                &format!("{} {name}", i + 1),
            );
        }
    }
    screen.flush();
}
