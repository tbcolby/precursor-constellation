//! Exact disk / union coverage on a fixed, centered, axis-aligned grid.
//! Split at every sensor edge. At <50% overlap, a cell has 1, 2 or 4 owners.
use crate::planning::{Diagram, Grid};
#[derive(Debug, Clone)]
struct Cell {
    // Quantized for display only. Integration always uses the original f64 bounds.
    rect: [i16; 4],
    area: f64,
    owners: [u16; 4],
    n: u8,
}
impl Cell {
    fn tiles(&self) -> impl Iterator<Item = usize> + '_ {
        self.owners[..usize::from(self.n)]
            .iter()
            .map(|&i| i as usize)
    }
}

#[derive(Default, Clone)]
pub struct Coverage {
    cells: Vec<Cell>,
    absent: Vec<bool>,
    pub cursor: usize,
}
impl Coverage {
    pub fn new(g: &Grid) -> Self {
        fn edge(j: usize, n: usize, size: f64, step: f64, diameter: f64) -> f64 {
            let start = -(size + (n - 1) as f64 * step) * 0.5;
            // The ordered boundaries are start(0), start(1), end(0), ... end(last).
            let x = if j == 0 {
                start
            } else if j == 2 * n - 1 {
                -start
            } else if j % 2 == 1 {
                start + j.div_ceil(2) as f64 * step
            } else {
                start + size + (j / 2 - 1) as f64 * step
            };
            (2. * x / diameter).clamp(-1., 1.)
        }
        let mut cells = Vec::with_capacity((2 * g.cols - 1) * (2 * g.rows - 1));
        for y in 0..(2 * g.rows - 1) {
            for x in 0..(2 * g.cols - 1) {
                let u = |j| edge(j, g.cols, g.width, g.step_x, g.diameter);
                let v = |j| edge(j, g.rows, g.height, g.step_y, g.diameter);
                let rect = [u(x), v(y), u(x + 1), v(y + 1)];
                let area = Grid::fraction(rect);
                if area <= 0. {
                    continue;
                }
                let mut c = Cell {
                    rect: rect.map(|v| (v * 32767.).round() as i16),
                    area,
                    owners: [0; 4],
                    n: 0,
                };
                for row in y / 2..=y.div_ceil(2) {
                    for col in x / 2..=x.div_ceil(2) {
                        let pos = if row % 2 == 0 { col } else { g.cols - 1 - col };
                        c.owners[usize::from(c.n)] = (row * g.cols + pos) as u16;
                        c.n += 1;
                    }
                }
                cells.push(c)
            }
        }
        Self {
            cells,
            absent: vec![false; g.count],
            cursor: 0,
        }
    }
    pub fn toggle(&mut self) {
        if let Some(v) = self.absent.get_mut(self.cursor) {
            *v = !*v
        }
    }
    pub fn select(&mut self, n: usize) {
        if n < self.absent.len() {
            self.cursor = n
        }
    }
    pub fn step(&mut self, dir: i32) {
        self.cursor =
            (self.cursor as i32 + dir.signum()).rem_euclid(self.absent.len().max(1) as i32) as usize
    }
    pub fn missing(&self) -> impl Iterator<Item = usize> + '_ {
        self.absent
            .iter()
            .enumerate()
            .filter_map(|(i, &b)| b.then_some(i))
    }
    pub fn clear(&mut self) {
        self.absent.fill(false)
    }
    pub fn gap(&self, mut d: Option<&mut Diagram>) -> f64 {
        let mut uncovered = 0.;
        for c in &self.cells {
            if c.tiles().all(|i| self.absent[i]) {
                uncovered += c.area;
                if let Some(pic) = d.as_mut() {
                    Grid::hatch(c.rect.map(|v| f64::from(v) / 32767.), pic)
                }
            }
        }
        uncovered.clamp(0., 1.)
    }
    pub fn is_out(&self) -> bool {
        self.absent.get(self.cursor) == Some(&true)
    }
    pub fn bytes(&self) -> usize {
        self.cells.capacity() * std::mem::size_of::<Cell>() + self.absent.capacity()
    }
}

impl Coverage {
    /// A restored panel recovers precisely the uncovered cells that it owns.
    pub fn gains(&self) -> Vec<f64> {
        let mut gains = vec![0.; self.absent.len()];
        for c in &self.cells {
            if c.tiles().all(|i| self.absent[i]) {
                for i in c.tiles() {
                    gains[i] += c.area;
                }
            }
        }
        gains
    }
    /// Count a region only after at least one of its owners is complete.
    pub fn prefix_gap(&self, ranks: &[usize], done: usize, mut d: Option<&mut Diagram>) -> f64 {
        let mut sum = 0.;
        for c in &self.cells {
            if c.tiles().all(|i| ranks.get(i).is_none_or(|&r| r >= done)) {
                sum += c.area;
                if let Some(pic) = d.as_mut() {
                    Grid::hatch(c.rect.map(|v| f64::from(v) / 32767.), pic)
                }
            }
        }
        sum.clamp(0., 1.)
    }
    pub fn best(&self) -> Option<(usize, f64)> {
        let gains = self.gains();
        let mut best = 0.;
        let mut index = None;
        for i in self.missing() {
            if index.is_none() || gains[i] > best + 1e-12 {
                best = gains[i];
                index = Some(i);
            }
        }
        index.map(|i| (i, best.min(1.)))
    }
    pub fn recover(&mut self) {
        if let Some((i, _)) = self.best() {
            self.select(i);
            self.toggle()
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Yield {
    pub failed: usize,
    pub usable_pct: f64,
    pub restore: Option<usize>,
    pub gain_pct: f64,
}
impl Coverage {
    /// Net area of a prefix. Only attempts in the prefix may be recovered.
    pub fn interrupted(
        &self,
        order: &[usize],
        completed: usize,
        mut d: Option<&mut Diagram>,
    ) -> Yield {
        let mut seen = vec![false; self.absent.len()];
        for &n in order.iter().take(completed) {
            if let Some(v) = seen.get_mut(n.wrapping_sub(1)) {
                *v = true
            }
        }
        let mut area = 0.;
        let mut gains = vec![0.; self.absent.len()];
        for c in &self.cells {
            if c.tiles().any(|i| seen[i] && !self.absent[i]) {
                area += c.area;
            } else {
                if let Some(pic) = d.as_mut() {
                    Grid::hatch(c.rect.map(|v| f64::from(v) / 32767.), pic)
                }
                for i in c.tiles().filter(|&i| seen[i]) {
                    gains[i] += c.area;
                }
            }
        }
        let mut r = Yield {
            failed: 0,
            usable_pct: area.clamp(0., 1.) * 100.,
            restore: None,
            gain_pct: 0.,
        };
        for i in self.missing().filter(|&i| seen[i]) {
            r.failed += 1;
            if r.restore.is_none() || gains[i] * 100. > r.gain_pct + 1e-10 {
                r.gain_pct = gains[i].min(1.) * 100.;
                r.restore = Some(i + 1);
            }
        }
        r
    }
}
