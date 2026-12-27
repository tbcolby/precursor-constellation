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

// Open corners register a picture without drawing through the data.
fn corners(s: &Screen, x: isize, y: isize, r: isize, b: isize) {
    for (px, sx) in [(x, 1), (r, -1)] {
        for (py, sy) in [(y, 1), (b, -1)] {
            s.line(Point::new(px, py), Point::new(px + sx * 8, py));
            s.line(Point::new(px, py), Point::new(px, py + sy * 8));
        }
    }
}
fn compass(s: &Screen, x: isize, y: isize) {
    for (u, v) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
        for i in [-1, 1] {
            s.line(
                Point::new(x + u * 8, y + v * 8),
                Point::new(x + 2 * u + i * v * 2, y + 2 * v + i * u * 2),
            );
        }
    }
    s.frame(Point::new(x - 1, y - 1), Point::new(x + 1, y + 1), 1)
}
pub fn paint(screen: &Screen, v: &Scene, disk: &mut Disk) {
    use GlyphStyle::{Bold, Large, Regular, Small};
    screen.clear();
    let (w, h) = (screen.size().x, screen.size().y);
    let lh = screen.line_height(Small).max(14) + 1;
    let row = screen.line_height(Regular).max(lh) + 6;
    let bottom = h - lh - 12;
    let status = bottom - lh - 10;
    let text = |x, y, right, font, txt: &str| {
        screen.text_in(
            Point::new(x, y),
            Point::new(right, y + screen.line_height(font) + 1),
            font,
            txt,
        );
    };
    let rule = |l, y, r| screen.line(Point::new(l, y), Point::new(r, y));
    // Header and page tabs. GAM clears the area of every text box.
    compass(screen, 14, 12);
    text(29, 3, 131, Small, "CONSTELLATION");
    screen.text_right(Point::new(w - 9, 3), (w - 141) as u16, Small, &v.title);
    rule(6, 25, w - 7);
    if v.etch.page > 0 {
        let x = 6 + (v.etch.page as isize - 1) * (w - 12) / 8;
        for y in 26..29 {
            rule(x, y, x + (w - 12) / 8 - 2)
        }
    } else {
        rule(6, 26, 58)
    }
    let headline = if v.headline.chars().count() <= 17 && screen.line_height(Large) <= 30 {
        Large
    } else {
        Bold
    };
    text(11, 31, w - 8, headline, &v.headline);
    text(12, 63, w - 8, Regular, &v.detail);
    let mut at = 87;
    if v.view == View::Frame {
        let height = status - at - 4 * row - 12;
        if height > 40 {
            diagram(screen, v, disk, at, height);
            // The edge ticks indicate the horizontal and vertical midpoints.
            let y = at + height / 2;
            rule(2, y, 10);
            rule(w - 11, y, w - 3);
            at += height + 6;
        }
        for (j, name) in ["Glass", "Body", "Moon", "Margin"].iter().enumerate() {
            let selected = j == v.row;
            let font = if selected { Bold } else { Regular };
            text(21, at + 2, 92, font, name);
            screen.text_right(
                Point::new(w - 14, at + 2),
                (w - 111) as u16,
                font,
                &v.lines[j],
            );
            if selected {
                screen.frame(Point::new(6, at), Point::new(w - 7, at + row - 1), 2);
                for i in -4isize..=4 {
                    rule(10, at + row / 2 + i, 15 - i.abs())
                }
            } else {
                rule(7, at + row - 1, 13)
            }
            at += row;
        }
    } else {
        let mut end = status - 4;
        if let Some(d) = &v.diagram {
            let x = (w - 276) / 2;
            let y = end - 155;
            if x >= 5 && y - at >= lh * v.lines.len() as isize + 6 {
                end = y - 6;
                corners(screen, x - 5, y - 4, x + 281, y + 150);
                screen.circles(
                    [(((x + 138) as i32, (y + 73) as i32), d.radius.max(1))],
                    1,
                    false,
                );
                for &[l, r, j] in &d.hatch {
                    rule(x + l as isize, y + j as isize, x + r as isize)
                }
                for (j, &[l, t, r, b]) in d.boxes.iter().enumerate() {
                    screen.frame(
                        Point::new(x + l as isize, y + t as isize),
                        Point::new(x + r as isize, y + b as isize),
                        if j == d.selected { 3 } else { 1 },
                    )
                }
            }
        } else if !v.etch.lines.is_empty()
            && w >= 302
            && end - at >= lh * v.lines.len() as isize + 108
        {
            let y = end - 81;
            let x = (w - 288) / 2;
            end = y - lh - 12;
            text(x, y - lh - 8, w - 13, Small, v.etch.caption);
            corners(screen, x - 6, y - 4, x + 293, y + 76);
            let offset =
                |i: i16, j: i16| ((x + isize::from(i)) as i32, (y + isize::from(j)) as i32);
            screen.lines(
                v.etch
                    .lines
                    .iter()
                    .map(|&[l, t, r, b]| (offset(l, t), offset(r, b))),
                (offset(0, 0), offset(287, 71)),
                1,
            )
        }
        let step = ((end - at) / v.lines.len().max(1) as isize).clamp(lh, 31);
        rule(11, at - 3, w - 12);
        at += 2;
        for (n, line) in v.lines.iter().enumerate() {
            if at + lh > end + 2 {
                break;
            }
            let ascii: String = line
                .chars()
                .map(|c| if c.is_ascii() { c } else { '?' })
                .collect();
            let focus =
                ascii.starts_with('>') || (n == 0 && !matches!(v.view, View::Review | View::Note));
            let style = if ascii.len() > 28 || step < 21 {
                Small
            } else if focus {
                Bold
            } else {
                Regular
            };
            text(19, at, w - 8, style, &ascii);
            if focus {
                screen.frame(Point::new(7, at + 3), Point::new(11, at + lh - 3), 2)
            } else {
                rule(7, at + lh / 2, 10)
            }
            at += step
        }
    }
    if !v.status.is_empty() {
        rule(6, status + lh / 2, 15);
        text(20, status, w - 6, Small, &v.status)
    }
    for (i, name) in v.keys.iter().enumerate() {
        let left = i as isize * w / 4 + 2;
        let right = left + w / 4 - 5;
        if name.is_empty() {
            rule(left, bottom + lh / 2, right);
            continue;
        }
        screen.text_centered(
            Point::new(left + 2, bottom + 2),
            Point::new(right - 2, h - 5),
            Small,
            &format!("{} {name}", i + 1),
        );
        screen.frame(
            Point::new(left, bottom),
            Point::new(right, h - 3),
            if i == 0 { 2 } else { 1 },
        )
    }
    screen.flush();
}
