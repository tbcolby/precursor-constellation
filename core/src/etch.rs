//! Shared one-bit engravings. Local coordinates span 288 by 72 dots.
//! Each caption identifies what the geometry represents. No sky coordinates.
use crate::{display::Scene, App, View};
use serde::Serialize;

#[derive(Default, Serialize)]
pub struct Etch {
    pub caption: &'static str,
    pub lines: Vec<[i16; 4]>,
    pub page: usize,
}
impl Etch {
    fn line(&mut self, x: i16, y: i16, r: i16, b: i16) {
        self.lines.push([x, y, r, b])
    }
    fn rect(&mut self, x: i16, y: i16, w: i16, h: i16) {
        self.line(x, y, x + w, y);
        self.line(x, y + h, x + w, y + h);
        self.line(x, y, x, y + h);
        self.line(x + w, y, x + w, y + h)
    }
    fn star(&mut self, x: i16, y: i16, r: i16) {
        self.line(x - r, y, x + r, y);
        self.line(x, y - r - 1, x, y + r + 1);
        if r >= 4 {
            self.rect(x - 1, y - 1, 2, 2)
        }
    }
    fn ring(&mut self, x: i16, y: i16, r: i16) {
        let mut p = (r, 0);
        // A fixed, symmetric 24-sided outline, also on the soft-float target.
        for (u, v) in [(97, 26), (87, 50), (71, 71), (50, 87), (26, 97), (0, 100)] {
            let q = ((u * r + 50) / 100, (v * r + 50) / 100);
            for sign in [-1, 1] {
                for side in [-1, 1] {
                    self.line(
                        x + p.0 * sign,
                        y + p.1 * side,
                        x + q.0 * sign,
                        y + q.1 * side,
                    )
                }
            }
            p = q;
        }
    }
    fn ruler(&mut self, y: i16) {
        self.line(4, y, 284, y);
        for j in 0..=40 {
            let x = 4 + j * 7;
            self.line(x, y, x, y - if j % 5 == 0 { 8 } else { 3 });
        }
    }
    fn mountain(&mut self) {
        self.caption = "FIELD BOOK  /  ILLUSTRATION";
        for (x, y, r) in [
            (12, 18, 2),
            (41, 31, 1),
            (72, 11, 4),
            (105, 29, 2),
            (135, 10, 1),
            (169, 19, 3),
            (247, 12, 2),
            (277, 22, 4),
            (15, 37, 1),
            (114, 8, 1),
            (58, 21, 1),
        ] {
            self.star(x, y, r)
        }
        self.ring(213, 23, 17);
        for y in (-15..=15).step_by(3) {
            let edge = libm::sqrt((256 - y * y) as f64) as i16;
            self.line(213 - edge, 23 + y, 213 + edge / 2, 23 + y)
        }
        let peaks = [
            (0, 52),
            (34, 41),
            (50, 49),
            (88, 24),
            (136, 55),
            (163, 35),
            (188, 51),
            (198, 44),
            (228, 57),
            (256, 31),
            (287, 47),
        ];
        for w in peaks.windows(2) {
            let [(l, t), (r, b)] = [w[0], w[1]];
            self.line(l, t, r, b);
            for i in (l..r).step_by(if t < b { 3 } else { 7 }) {
                let y = t + (b - t) * (i - l) / (r - l);
                self.line(i, y, (i + 9).min(287), (y + 14).min(69))
            }
        }
        self.line(0, 70, 287, 70)
    }
    fn bars(&mut self, vals: &[f64]) {
        let max = vals.iter().copied().fold(1., f64::max);
        self.ruler(68);
        let row = 55 / vals.len() as i16;
        for (n, val) in vals.iter().enumerate() {
            let x = 4 + (280. * val / max).round() as i16;
            let y = 3 + n as i16 * row;
            self.rect(4, y, x - 4, row - 3);
            for j in (6..x - 2).step_by(6) {
                self.line(j, y + row - 4, (j + 4).min(x), y + 1)
            }
        }
    }
}
impl App {
    pub fn engraving(&self, v: &Scene) -> Etch {
        let mut a = Etch::default();
        if v.view == View::Lab {
            a.page = self.lab.page + 1
        }
        if v.diagram.is_some() || v.view == View::Frame {
            return a;
        }
        let s = &v.solution;
        match v.view {
            View::Lab => {
                let lab = &self.lab;
                match lab.page {
                    0 => {
                        a.caption = "WORST LOSS  /  A THEN B";
                        a.bars(&[lab.a.worst_pct, lab.b.worst_pct])
                    }
                    4 => {
                        a.caption = "PANEL CAP  /  B THEN LIMIT";
                        let (cap, _) = lab.limits.values();
                        a.bars(&[lab.b.panels as f64, cap as f64])
                    }
                    5 => {
                        let e = lab.trial.envelope(lab.input, lab.band());
                        a.caption = "PANELS  /  LOW, BASE, HIGH";
                        a.bars(&[e.low as f64, e.nominal as f64, e.high as f64])
                    }
                    7 => {
                        a.caption = "FIELD CODE  /  DIGIT TRACK";
                        for (j, b) in v.headline.bytes().filter(u8::is_ascii_digit).enumerate() {
                            let x = 12 + j as i16 * 39;
                            a.rect(x, 5, 27, 60);
                            for n in 0..10 {
                                let y = 10 + n * 5;
                                a.line(x + 3, y, x + 6, y);
                                if (b - b'0') as i16 == n {
                                    for k in -1..=1 {
                                        a.line(x + 9, y + k, x + 23, y + k)
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            View::Link | View::Note => {
                a.caption = "12 FILES  /  SEEN, VERIFIED";
                for i in 0..12 {
                    let x = 4 + i * 24;
                    for (j, m) in [(0, self.night.captured), (1, self.night.verified)] {
                        let y = 6 + j * 26;
                        a.rect(x, y, 15, 20);
                        if m & (1 << i) != 0 {
                            for d in (3..15).step_by(3) {
                                a.line(x + d, y + 3, x + d, y + 17)
                            }
                        }
                    }
                    if i + 1 == self.capture as i16 {
                        a.line(x, 59, x + 15, 59);
                        a.line(x, 61, x + 15, 61)
                    }
                }
            }
            View::Keep | View::Book | View::Review => a.mountain(),
            View::Compare | View::Plan => {
                let span = |body: crate::optics::Body| s.diameter_mm / body.profile().2 * 100.;
                if v.view == View::Compare {
                    a.caption = "HEIGHT %  /  CANON, SONY";
                    a.bars(&crate::optics::BODIES.map(span));
                } else {
                    a.caption = "HEIGHT %  /  LONG TO WIDE";
                    a.bars(&self.plan.solutions(self.input).map(|item| item.height_pct))
                }
            }
            View::Test | View::Drift | View::Solve => {
                a.caption = if v.view == View::Test {
                    "NOMINAL DISK  /  CHORD"
                } else {
                    "CENTER  /  SENSOR HEIGHT"
                };
                a.ruler(69);
                let r = (23. * s.height_pct / 100.).round().clamp(1., 23.) as i16;
                let h = (23. * (100. / s.height_pct).min(1.)).round().max(1.) as i16;
                a.rect(4, 29 - h, 280, h * 2);
                a.ring(144, 29, r);
                a.line(144 - r, 29, 144 + r, 29);
                a.star(144, 29, 3)
            }
            View::Help => {
                a.caption = "KEYS  /  FOUR DIRECTIONS";
                for (x, y) in [(144, 16), (144, 54), (106, 54), (182, 54)] {
                    a.rect(x - 16, y - 14, 32, 28)
                }
                for (x, y, dx, dy) in [
                    (144, 16, 0, -1),
                    (144, 54, 0, 1),
                    (106, 54, -1, 0),
                    (182, 54, 1, 0),
                ] {
                    a.line(x - 7 * dx, y - 7 * dy, x + 7 * dx, y + 7 * dy);
                    for sign in [-1, 1] {
                        a.line(
                            x + 7 * dx,
                            y + 7 * dy,
                            x + dx + sign * dy * 6,
                            y + dy + sign * dx * 6,
                        )
                    }
                }
                for x in [28, 260] {
                    a.star(x, 36, 6)
                }
            }
            _ => {
                a.caption = "OPTICAL AXIS  /  SCHEMATIC";
                for x in (2..282).step_by(10) {
                    a.line(x, 35, x + 5, 35)
                }
                for j in [-1, 1] {
                    a.line(4, 35 + j * 21, 88, 35 + j * 21);
                    a.line(88, 35 + j * 21, 221, 35);
                    a.line(221, 35, 275, 35 - j * 9);
                    a.line(88, 35 + j * 31, 80, 35 + j * 16);
                    a.line(80, 35 + j * 16, 78, 35);
                    a.line(88, 35 + j * 31, 96, 35 + j * 16);
                    a.line(96, 35 + j * 16, 98, 35);
                }
                a.rect(219, 6, 4, 58);
                a.star(221, 35, 4);
                a.line(279, 13, 279, 57)
            }
        }
        a
    }
}
