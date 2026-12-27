//! A time-budget rehearsal. Values are costs, not camera settings.
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clock {
    pub(crate) seconds: usize,
    pub(crate) work_s: usize,
    pub(crate) switch_s: usize,
}
impl Default for Clock {
    fn default() -> Self {
        Self {
            seconds: 60,
            work_s: 8,
            switch_s: 2,
        }
    }
}

#[derive(Debug, Serialize, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stop {
    pub completed: usize,
    pub total_s: usize,
    pub next_due_s: Option<usize>,
    pub unfinished: bool,
}

impl Clock {
    pub(crate) fn stop(&self, count: usize) -> Stop {
        let cost = self.work_s + self.switch_s;
        let done = count.min((self.seconds + self.switch_s) / cost);
        let due = |n: usize| n * cost - self.switch_s;
        let next_due_s = (done < count).then(|| due(done + 1));
        Stop {
            completed: done,
            total_s: if count == 0 { 0 } else { due(count) },
            next_due_s,
            unfinished: done < count && self.seconds > done * cost,
        }
    }
    pub fn key(&mut self, k: char) {
        match k {
            '←' => self.seconds = self.seconds.saturating_sub(10),
            '→' => self.seconds = (self.seconds + 10).min(14400),
            '[' => self.seconds = self.seconds.saturating_sub(1),
            ']' => self.seconds = (self.seconds + 1).min(14400),
            crate::F1 => {
                self.work_s = match self.work_s {
                    2 => 5,
                    5 => 8,
                    8 => 15,
                    15 => 30,
                    _ => 2,
                }
            }
            crate::F2 => {
                self.switch_s = match self.switch_s {
                    0 => 2,
                    2 => 5,
                    5 => 10,
                    _ => 0,
                }
            }
            _ => {}
        }
    }
}

#[test]
fn deadline_does_not_count_partial_files() {
    let mut c = Clock::default();
    for work in [2, 5, 8, 15, 30] {
        for delay in [0, 2, 5, 10] {
            c.work_s = work;
            c.switch_s = delay;
            for total in [1, 2, 7, 294] {
                for t in 0..=total * (work + delay) {
                    c.seconds = t;
                    let s = c.stop(total);
                    let mut n = 0;
                    let mut end = work;
                    while n < total && t >= end {
                        n += 1;
                        end += work + delay;
                    }
                    assert_eq!(s.completed, n);
                    assert_eq!(s.next_due_s, (n < total).then_some(end));
                    assert_eq!(s.unfinished, n < total && t > end - work);
                }
            }
        }
    }
}

#[derive(Debug, Serialize, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    pub center_first: bool,
    // One-based tile numbers in visit order. Positions are image pixels only.
    pub tiles: Vec<usize>,
    pub distance_px: f64,
    pub covered_pct: f64,
}
impl Route {
    pub fn simulate(
        g: &crate::planning::Grid,
        coverage: &crate::coverage::Coverage,
        center: bool,
        done: usize,
        diagram: Option<&mut crate::planning::Diagram>,
    ) -> Self {
        let mut order = (0..g.count).collect::<Vec<_>>();
        if center {
            let dist = |i| {
                let t = g.at(i);
                t.center_x * t.center_x + t.center_y * t.center_y
            };
            order.sort_unstable_by(|&i, &j| dist(i).total_cmp(&dist(j)).then(i.cmp(&j)));
        }
        let mut rank = vec![0; g.count];
        for (i, &tile) in order.iter().enumerate() {
            rank[tile] = i
        }
        let distance_px = order[..done.min(g.count)]
            .windows(2)
            .map(|pair| {
                let x = g.at(pair[0]);
                let y = g.at(pair[1]);
                libm::hypot(x.center_x - y.center_x, x.center_y - y.center_y)
            })
            .sum();
        let covered_pct = 100. * (1. - coverage.prefix_gap(&rank, done, diagram));
        for n in &mut order {
            *n += 1
        }
        Self {
            center_first: center,
            tiles: order,
            distance_px,
            covered_pct,
        }
    }
}
