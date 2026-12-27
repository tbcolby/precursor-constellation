//! A simulation-only exchange file. A recipe is accepted only if its results
//! can be reproduced by the current model. Validation does not prove origin.
use crate::{
    clock::{Clock, Route, Stop},
    fit::Limits,
    lab::{Audit, Lab},
    planning::{Envelope, Plan},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Study {
    schema: String,
    source: String,
    model: String,
    a_code: String,
    b_code: String,
    a: Audit,
    b: Audit,
    diameter_deg: f64,
    clock: Clock,
    stop: Stop,
    route: Route,
    interrupted: crate::coverage::Yield,
    missing: Vec<usize>,
    missing_pct: f64,
    best_tile: Option<usize>,
    gain_pct: f64,
    cap: usize,
    min_overlap_pct: u8,
    eligible: usize,
    selection: Audit,
    range: Envelope,
}
impl Lab {
    pub fn study(&self) -> Option<Study> {
        let (i, p) = (self.input, &self.trial);
        let a_code = self.pin.field_code(i)?;
        let b_code = p.field_code(i)?;
        let g = p.grid(i);
        let fresh;
        let c = if self.coverage.bytes() == 0 {
            fresh = crate::coverage::Coverage::new(&g);
            &fresh
        } else {
            &self.coverage
        };
        let best = c.best();
        let choice = self.limits.choice(i, p);
        let stop = self.clock.stop(g.count);
        let route = Route::simulate(&g, c, self.center, stop.completed, None);
        const MODEL:&str="Centered disk. Usable rectangles. One-based serpentine IDs. Image pixels. Uniform switch cost. Outages apply to the whole grid. Interrupted applies failures only to attempted tiles.";
        Some(Study {
            schema: "constellation.study.v1".into(),
            source: "simulated".into(),
            model: MODEL.into(),
            a_code,
            b_code,
            a: self.a.clone(),
            b: self.b.clone(),
            diameter_deg: p.angle(i),
            clock: self.clock,
            interrupted: c.interrupted(&route.tiles, stop.completed, None),
            stop,
            route,
            missing: c.missing().map(|j| j + 1).collect(),
            missing_pct: c.gap(None) * 100.,
            best_tile: best.map(|(n, _)| n + 1),
            gain_pct: best.map_or(0., |(_, v)| 100. * v),
            cap: choice.limit,
            min_overlap_pct: choice.min_overlap,
            eligible: choice.eligible,
            selection: choice.audit,
            range: p.envelope(i, self.band()),
        })
    }
}
impl Study {
    pub const MAX: usize = 32768;
    pub fn replay(bytes: &[u8]) -> Option<Lab> {
        if bytes.len() > Self::MAX {
            return None;
        }
        let x: Self = serde_json::from_slice(bytes).ok()?;
        if x.schema != "constellation.study.v1"
            || x.source != "simulated"
            || x.clock.seconds > 14400
            || !matches!(x.clock.work_s, 2 | 5 | 8 | 15 | 30)
            || !matches!(x.clock.switch_s, 0 | 2 | 5 | 10)
        {
            return None;
        }
        let (i, a) = Plan::from_field_code(&x.a_code)?;
        let (j, b) = Plan::from_field_code(&x.b_code)?;
        if i.body != j.body
            || i.margin_pct != j.margin_pct
            || i.angle_mdeg != j.angle_mdeg
            || a.is_moon() != b.is_moon()
            || a.angle(i) != b.angle(j)
        {
            return None;
        }
        let mut lab = Lab::start(i, a);
        lab.trial = b;
        lab.b = Audit::run(i, &lab.trial);
        lab.clock = x.clock;
        lab.center = x.route.center_first;
        lab.limits = Limits::checked(x.cap, x.min_overlap_pct)?;
        lab.spread = [1, 5, 10].iter().position(|&p| p == x.range.pct)?;
        lab.goto(2);
        let mut prev = 0;
        for &n in &x.missing {
            if n <= prev || n > lab.b.panels {
                return None;
            }
            prev = n;
            lab.coverage.select(n - 1);
            lab.coverage.toggle();
        }
        if lab.study()? != x {
            return None;
        }
        lab.goto(0);
        Some(lab)
    }
}
