//! Centered, rectilinear planning scenarios. Never a command or an observation.
use crate::optics::{solve, Glass, Input, Solution};
use serde::Serialize;

// First position uses the working Moon. The rest are hypothetical angular sizes.
const ANGLES: [u32; 9] = [0, 30, 120, 600, 1200, 2700, 3600, 7200, 10800];
pub const LENSES: [Glass; 6] = [
    Glass::Se8,
    Glass::Sigma600,
    Glass::Ef300,
    Glass::Sigma150,
    Glass::Efs55,
    Glass::Efs18,
];
const SPEED: [f64; 7] = [0.25, 0.5, 1., 2., 5., 10., 30.];
const OVERLAP: [u8; 4] = [15, 25, 35, 45];

fn roll(index: usize, len: usize, step: i32) -> usize {
    (index as i32 + step.signum()).rem_euclid(len as i32) as usize
}
#[derive(Clone, Debug)]
pub struct Plan {
    angle: usize,
    lens: usize,
    rate: usize,
    overlap: usize,
    tile: usize,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            angle: 0,
            lens: 0,
            rate: 2,
            overlap: 1,
            tile: 0,
        }
    }
}
#[derive(Debug, Serialize, Clone)]
pub struct Grid {
    pub cols: usize,
    pub rows: usize,
    pub count: usize,
    pub index: usize,
    pub col: usize,
    pub row: usize,
    pub overlap_pct: u8,
    pub center_x: f64,
    pub center_y: f64,
    pub step_x: f64,
    pub step_y: f64,
    pub width: f64,
    pub height: f64,
    pub diameter: f64,
}
impl Grid {
    pub fn at(&self, index: usize) -> Self {
        let mut g = self.clone();
        g.index = index % self.count;
        g.row = g.index / self.cols;
        let x = g.index % self.cols;
        g.col = if g.row.is_multiple_of(2) {
            x
        } else {
            g.cols - 1 - x
        };
        g.center_x = (g.col as f64 - (self.cols - 1) as f64 / 2.) * self.step_x;
        g.center_y = (g.row as f64 - (self.rows - 1) as f64 / 2.) * self.step_y;
        g
    }
    // Unrotated, square-pixel approximation. Dimensions refer to the usable
    // part of each tile. Coordinates are on the image plane, never RA/Dec.
    fn new(s: &Solution, margin: u8, overlap: u8, tile: usize) -> Self {
        let pitch = s.width_px as f64 / s.width_mm;
        let usable = 1. - margin as f64 / 50.;
        let width = s.width_px as f64 * usable;
        let height = pitch * s.height_mm * usable;
        let diameter = s.diameter_px;
        let stride = 1. - overlap as f64 / 100.;
        let step_x = width * stride;
        let step_y = height * stride;
        let axis =
            |extent: f64, step: f64| 1 + libm::ceil((diameter - extent).max(0.) / step) as usize;
        let cols = axis(width, step_x);
        let rows = axis(height, step_y);
        let count = cols * rows;
        let index = tile % count;
        let row = index / cols;
        let col = if row.is_multiple_of(2) {
            index % cols
        } else {
            cols - 1 - index % cols
        };
        let center = |i: usize, n: usize, step: f64| (i as f64 - (n - 1) as f64 / 2.) * step;
        Self {
            cols,
            rows,
            count,
            index,
            col,
            row,
            overlap_pct: overlap,
            center_x: center(col, cols, step_x),
            center_y: center(row, rows, step_y),
            step_x,
            step_y,
            width,
            height,
            diameter,
        }
    }
    // A point is uniquely supplied by this panel iff BOTH its column
    // and its row are unique. All other row/column pairs have a panel.
    // Normalize to a unit disk to avoid large-area subtraction in pixels.
    fn unique_bounds(&self) -> [f64; 4] {
        let axis = |i: usize, n: usize, c: f64, size: f64, step: f64| {
            let left = if i == 0 {
                c - size / 2.
            } else {
                c - step + size / 2.
            };
            let right = if i + 1 == n {
                c + size / 2.
            } else {
                c + step - size / 2.
            };
            let clip = |x: f64| (2. * x / self.diameter).clamp(-1., 1.);
            (clip(left), clip(right))
        };
        let (l, r) = axis(self.col, self.cols, self.center_x, self.width, self.step_x);
        let (t, b) = axis(self.row, self.rows, self.center_y, self.height, self.step_y);
        [l, t, r, b]
    }

    /// Fraction of a centered disk uncovered when this panel alone disappears.
    pub fn loss(&self) -> f64 {
        Self::fraction(self.unique_bounds())
    }

    // Only the uniquely supplied rectangle can lose coverage. Keeping X fixed
    // reduces the uncovered part to one horizontal strip of that rectangle.
    fn shifted_bounds(&self, dy: i32) -> [f64; 4] {
        let [l, t, r, b] = self.unique_bounds();
        let edge = |sign: f64| {
            2. * (self.center_y + f64::from(dy) + sign * self.height / 2.) / self.diameter
        };
        if dy >= 0 {
            [l, t, r, edge(-1.).clamp(t, b)]
        } else {
            [l, edge(1.).clamp(t, b), r, b]
        }
    }

    pub fn shifted_loss(&self, dy: i32) -> f64 {
        Self::fraction(self.shifted_bounds(dy))
    }

    /// First whole-pixel Y translations that leave a positive area uncovered.
    /// For contact alone the disk is still covered. None means redundant.
    pub fn gap_limits(&self) -> Option<(i32, i32)> {
        let [l, t, r, b] = self.unique_bounds();
        let x = l.max(0.).max(-r);
        let half = libm::sqrt(1. - x * x);
        let y0 = t.max(-half);
        let y1 = b.min(half);
        if y1 <= y0 || l >= r {
            return None;
        }
        let up = self.center_y + self.height / 2. - y1 * self.diameter / 2.;
        let down = y0 * self.diameter / 2. - self.center_y + self.height / 2.;
        // Remove noise from normalizing an exact integer pixel contact.
        let first = |v: f64| libm::floor(v.max(0.) + 1e-9) as i32 + 1;
        Some((-first(up), first(down)))
    }

    pub(crate) fn fraction([l, t, r, b]: [f64; 4]) -> f64 {
        let x = l.max(0.).max(-r);
        let y = t.max(0.).max(-b);
        if x * x + y * y >= 1. || r <= l || b <= t {
            return 0.;
        }
        // Signed circle area between the axes and (x,y). Integrate the
        // rectangle up to its crossing, then the arc sqrt(1-x^2).
        let quadrant = |x: f64, y: f64| {
            let a = x.abs();
            let h = y.abs();
            let corner = libm::sqrt(1. - h * h);
            let arc = |u: f64| (u * libm::sqrt(1. - u * u) + libm::asin(u)) / 2.;
            let area = if a <= corner {
                a * h
            } else {
                corner * h + arc(a) - arc(corner)
            };
            area.copysign(x * y)
        };
        ((quadrant(r, b) - quadrant(l, b) - quadrant(r, t) + quadrant(l, t))
            / core::f64::consts::PI)
            .clamp(0., 1.)
    }

    /// Only hatch full three-pixel stripes. Tiny gaps can be subpixel.
    pub fn shade_loss(&self, d: &mut Diagram) {
        Self::hatch(self.unique_bounds(), d);
    }
    pub fn shade_shift(&self, dy: i32, d: &mut Diagram) {
        Self::hatch(self.shifted_bounds(dy), d);
    }
    pub(crate) fn hatch([l, t, r, b]: [f64; 4], d: &mut Diagram) {
        if t >= b || l >= r {
            return;
        }
        let radius = d.radius as f64;
        if radius < 1. {
            return;
        }
        for j in (-d.radius..=d.radius).step_by(3) {
            let y = f64::from(j) / radius;
            if y < t || y > b {
                continue;
            }
            let chord = libm::sqrt(1. - y * y);
            let x0 = libm::ceil(l.max(-chord) * radius) as i32;
            let x1 = libm::floor(r.min(chord) * radius) as i32;
            if x0 < x1 {
                d.hatch.push([138 + x0, 138 + x1, 73 + j]);
            }
        }
    }

    /// Shared preview coordinates in a 276 by 146 logical viewport.
    pub fn diagram(&self) -> Diagram {
        let w = self.width + self.step_x * (self.cols - 1) as f64;
        let h = self.height + self.step_y * (self.rows - 1) as f64;
        let k = (270. / w).min(140. / h);
        let mut boxes = Vec::with_capacity(self.count);
        for row in 0..self.rows {
            for col in 0..self.cols {
                let x = 138. + (col as f64 * self.step_x - w / 2.) * k;
                let y = 73. + (row as f64 * self.step_y - h / 2.) * k;
                boxes.push([
                    x.round() as i32,
                    y.round() as i32,
                    (x + self.width * k).round() as i32,
                    (y + self.height * k).round() as i32,
                ]);
            }
        }
        Diagram {
            boxes,
            hatch: Vec::new(),
            selected: self.row * self.cols + self.col,
            radius: (self.diameter * k / 2.).round() as i32,
        }
    }
}
#[derive(Debug, Serialize)]
pub struct Diagram {
    pub boxes: Vec<[i32; 4]>,
    pub hatch: Vec<[i32; 3]>,
    pub selected: usize,
    pub radius: i32,
}
#[derive(Debug, Serialize)]
pub struct Budget {
    pub x_px: f64,
    pub y_px: f64,
    pub speed_px_s: f64,
    pub seconds: Option<u32>,
}
impl Plan {
    pub fn from_frame(i: Input) -> Self {
        Self {
            lens: LENSES
                .iter()
                .position(|g| *g == i.glass)
                .unwrap_or_default(),
            ..Self::default()
        }
    }
    pub fn glass(&self) -> Glass {
        LENSES[self.lens]
    }
    pub fn angle(&self, i: Input) -> f64 {
        if self.angle == 0 {
            i.angle_mdeg as f64 / 1000.
        } else {
            ANGLES[self.angle] as f64 / 3600.
        }
    }
    pub fn subject(&self, i: Input) -> String {
        match ANGLES[self.angle] {
            0 => format!("Moon {:.3} deg", self.angle(i)),
            s if s < 60 => format!("{s} arcsec"),
            s if s < 3600 => format!("{} arcmin", s / 60),
            s => format!("{} deg", s / 3600),
        }
    }
    pub fn is_moon(&self) -> bool {
        self.angle == 0
    }
    pub fn solutions(&self, i: Input) -> [Solution; 6] {
        LENSES.map(|g| self.solve_for(i, g))
    }
    fn solve_for(&self, i: Input, g: Glass) -> Solution {
        let (_, w, h, n) = i.body.profile();
        solve(
            w,
            h,
            n,
            g.train().1 as f64,
            self.angle(i),
            i.margin_pct as f64 / 100.,
        )
        .expect("bounded profile")
    }
    pub fn result(&self, i: Input) -> Solution {
        self.solve_for(i, self.glass())
    }
    pub fn change_lens(&mut self, d: i32) {
        self.lens = roll(self.lens, LENSES.len(), d);
        self.tile = 0
    }
    pub fn change_size(&mut self, d: i32) {
        self.angle = roll(self.angle, ANGLES.len(), d);
        self.tile = 0
    }
    pub fn change_rate(&mut self, d: i32) {
        self.rate = roll(self.rate, SPEED.len(), d)
    }
    pub fn change_overlap(&mut self, d: i32) {
        self.overlap = roll(self.overlap, OVERLAP.len(), d);
        self.tile = 0
    }
    pub fn grid(&self, i: Input) -> Grid {
        Grid::new(
            &self.result(i),
            i.margin_pct,
            OVERLAP[self.overlap],
            self.tile,
        )
    }
    pub fn step(&mut self, i: Input, d: i32) {
        self.tile = roll(self.tile, self.grid(i).count, d)
    }
    pub fn budget(&self, i: Input) -> Budget {
        let g = self.grid(i);
        let x_px = (g.width - g.diameter) / 2.;
        let y_px = (g.height - g.diameter) / 2.;
        let speed_px_s = SPEED[self.rate];
        let slack = x_px.min(y_px);
        Budget {
            x_px,
            y_px,
            speed_px_s,
            seconds: (slack >= 0.).then(|| libm::floor(slack / speed_px_s) as u32),
        }
    }
}

/// Hold the optical train and spacing fixed across a change of apparent diameter.
#[derive(Clone, Debug, Serialize, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub pct: u8,
    pub low: usize,
    pub nominal: usize,
    pub high: usize,
    pub boundary_deg: f64,
    pub axis: String,
}
impl Plan {
    fn rescaled(&self, i: Input, deg: f64) -> Grid {
        let mut s = self.result(i);
        s.diameter_px = crate::optics::angle_factor(deg).expect("limited diameter")
            * s.focal_mm
            * s.width_px as f64
            / s.width_mm;
        Grid::new(&s, i.margin_pct, OVERLAP[self.overlap], 0)
    }
    pub fn envelope(&self, i: Input, spread: u8) -> Envelope {
        let g = self.grid(i);
        let s = self.result(i);
        let x = g.width + (g.cols - 1) as f64 * g.step_x;
        let y = g.height + (g.rows - 1) as f64 * g.step_y;
        let edge = x.min(y) * s.width_mm / s.width_px as f64;
        let boundary_deg = 2. * libm::atan(edge / (2. * s.focal_mm)).to_degrees();
        let pct = spread.clamp(1, 10);
        let size = self.angle(i);
        Envelope {
            pct,
            nominal: g.count,
            boundary_deg,
            axis: if x < y {
                "width"
            } else if x > y {
                "height"
            } else {
                "both"
            }
            .into(),
            low: self.rescaled(i, size * (1. - pct as f64 / 100.)).count,
            high: self.rescaled(i, size * (1. + pct as f64 / 100.)).count,
        }
    }
}
#[test]
fn envelope_edges() {
    for body in crate::optics::BODIES {
        for margin_pct in (0..=20).step_by(5) {
            let i = Input {
                body,
                margin_pct,
                ..Default::default()
            };
            let mut p = Plan::from_frame(i);
            for _ in 0..9 {
                for _ in 0..6 {
                    for _ in 0..4 {
                        let e = p.envelope(i, 10);
                        assert!(e.low <= e.nominal && e.high >= e.nominal);
                        assert!(e.boundary_deg >= p.angle(i));
                        assert_eq!(p.rescaled(i, e.boundary_deg - 1e-9).count, e.nominal);
                        assert!(p.rescaled(i, e.boundary_deg + 1e-9).count > e.nominal);
                        p.change_overlap(1)
                    }
                    p.change_lens(1)
                }
                p.change_size(1)
            }
        }
    }
}
mod field;
