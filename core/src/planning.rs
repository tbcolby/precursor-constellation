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
#[derive(Debug, Serialize)]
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
            selected: self.row * self.cols + self.col,
            radius: (self.diameter * k / 2.).round() as i32,
        }
    }
}
#[derive(Debug, Serialize)]
pub struct Diagram {
    pub boxes: Vec<[i32; 4]>,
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
