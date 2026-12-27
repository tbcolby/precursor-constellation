//! Compare bounded optical profiles. The chosen trial is never auto-applied.
use crate::{
    lab::Audit,
    optics::Input,
    planning::{Plan, LENSES},
};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Choice {
    pub audit: Audit,
    pub eligible: usize,
    pub limit: usize,
    pub min_overlap: u8,
    #[serde(skip)]
    pub plan: Plan,
}
impl Choice {
    pub fn search(input: Input, subject: &Plan, limit: usize, min_overlap: u8) -> Option<Self> {
        let mut best: Option<(Audit, Plan)> = None;
        let mut eligible = 0;
        for lens in LENSES {
            let mut p = subject.clone();
            while p.glass() != lens {
                p.change_lens(1)
            }
            for _ in 0..4 {
                let grid = p.grid(input);
                if grid.count <= limit && grid.overlap_pct >= min_overlap {
                    eligible += 1;
                    // All shorter focal lengths lose on the first criterion.
                    if best
                        .as_ref()
                        .is_none_or(|(b, _)| lens.train().1 >= b.focal_mm)
                    {
                        let a = Audit::run(input, &p);
                        if best.as_ref().is_none_or(|(b, _)| {
                            a.focal_mm > b.focal_mm
                                || a.worst_pct + 1e-9 < b.worst_pct
                                || ((a.worst_pct - b.worst_pct).abs() < 1e-9
                                    && (a.panels, a.overlap_pct) < (b.panels, b.overlap_pct))
                        }) {
                            best = Some((a, p.clone()));
                        }
                    }
                }
                p.change_overlap(1)
            }
        }
        best.map(|(audit, plan)| Self {
            audit,
            eligible,
            plan,
            limit,
            min_overlap,
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    cap: usize,
    lap: usize,
}
const CAPS: [usize; 12] = [1, 2, 3, 4, 6, 9, 12, 16, 24, 48, 96, 300];
const LAPS: [u8; 4] = [15, 25, 35, 45];
impl Default for Limits {
    fn default() -> Self {
        Self { cap: 1, lap: 1 }
    }
}
impl Limits {
    pub(crate) fn values(&self) -> (usize, u8) {
        (CAPS[self.cap], LAPS[self.lap])
    }
    pub(crate) fn checked(cap: usize, lap: u8) -> Option<Self> {
        Some(Self {
            cap: CAPS.iter().position(|&n| n == cap)?,
            lap: LAPS.iter().position(|&p| p == lap)?,
        })
    }
    pub fn advance(&mut self, d: i32) {
        self.cap = (self.cap as i32 + d.signum()).rem_euclid(CAPS.len() as i32) as usize
    }
    pub fn overlap(&mut self) {
        self.lap = (self.lap + 1) % LAPS.len()
    }
    pub fn choice(&self, i: Input, p: &Plan) -> Choice {
        Choice::search(i, p, CAPS[self.cap], LAPS[self.lap])
            .expect("18 mm covers every allowed case")
    }
}
