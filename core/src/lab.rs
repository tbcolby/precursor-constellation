//! Offline field experiments on an immutable camera and subject.
use crate::{display::Scene, optics::Input, planning::Plan, ENTER, F1, F2, F3};
use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Audit {
    pub panels: usize,
    pub worst_tile: usize,
    pub worst_pct: f64,
    pub first_gap_px: Option<i32>,
    pub repeated_pct: f64,
    pub overlap_pct: u8,
    pub focal_mm: u16,
}
impl Audit {
    pub fn run(input: Input, plan: &Plan) -> Self {
        let grid = plan.grid(input);
        let mut a = Self {
            panels: grid.count,
            overlap_pct: grid.overlap_pct,
            focal_mm: plan.glass().train().1,
            ..Self::default()
        };
        let mut total = 0.;
        for n in 0..grid.count {
            let g = grid.at(n);
            let loss = 100. * g.loss();
            total += loss;
            if n == 0 || loss > a.worst_pct + 1e-9 {
                a.worst_pct = loss;
                a.worst_tile = n + 1;
            }
            if let Some((u, d)) = g.gap_limits() {
                let gap = (-u).min(d);
                a.first_gap_px = Some(a.first_gap_px.map_or(gap, |v| v.min(gap)));
            }
        }
        a.repeated_pct = (100. - total).clamp(0., 100.);
        a
    }
}
#[derive(Default, Clone)]
pub struct Lab {
    pub(crate) input: Input,
    pub(crate) pin: Plan,
    pub(crate) trial: Plan,
    pub(crate) a: Audit,
    pub(crate) b: Audit,
    pub(crate) page: usize,
    pub coverage: crate::coverage::Coverage,
}
impl Lab {
    pub fn start(input: Input, pin: Plan) -> Self {
        let mut trial = pin.clone();
        trial.change_overlap(1);
        let a = Audit::run(input, &pin);
        let b = Audit::run(input, &trial);
        Self {
            input,
            pin,
            trial,
            page: 0,
            coverage: Default::default(),
            a,
            b,
        }
    }
    pub fn pair(&self) -> (&Audit, &Audit) {
        (&self.a, &self.b)
    }
    pub fn reference(&self) -> &Plan {
        &self.pin
    }
    pub fn candidate(&self) -> &Plan {
        &self.trial
    }
    pub fn frame(&self) -> Input {
        self.input
    }
    fn changed(&mut self) {
        self.coverage = Default::default();
        self.b = Audit::run(self.input, &self.trial)
    }
    pub fn key(&mut self, k: char) {
        if matches!(k, '↓' | '↑') {
            let step = if k == '↓' { 1 } else { 2 };
            self.page = (self.page + step) % 3;
            if self.page == 2 && self.coverage.bytes() == 0 {
                self.coverage = crate::coverage::Coverage::new(&self.trial.grid(self.input))
            }
            return;
        }
        if self.page == 2 {
            let x = &mut self.coverage;
            match k {
                F1 | ENTER => x.toggle(),
                F2 => x.clear(),
                F3 => x.recover(),
                '←' => x.step(-1),
                '→' => x.step(1),
                _ => {}
            }
            return;
        }
        match k {
            F1 | '→' => {
                self.trial.change_overlap(1);
                self.changed()
            }
            '←' => {
                self.trial.change_overlap(-1);
                self.changed()
            }
            F2 => {
                self.trial.change_lens(1);
                self.changed()
            }
            F3 | ENTER => {
                self.coverage = Default::default();
                std::mem::swap(&mut self.a, &mut self.b);
                std::mem::swap(&mut self.pin, &mut self.trial);
            }
            _ => {}
        }
    }
    pub fn present(&self, v: &mut Scene) {
        let (a, b) = self.pair();
        if self.page == 2 {
            let x = &self.coverage;
            let grid = self.trial.grid(self.input).at(x.cursor);
            let mut d = grid.diagram();
            let gap = x.gap(Some(&mut d)) * 100.;
            v.title = "OUTAGES   /   SIM".into();
            v.headline = format!("{gap:.2}% missing");
            v.detail = format!(
                "B  tile {}/{}  {}",
                grid.index + 1,
                grid.count,
                if x.is_out() { "out" } else { "in" }
            );
            v.lines = vec![
                format!("{} missing of {}", x.missing().count(), grid.count),
                "L/R choose tile".into(),
                "F1 toggle   F2 clear".into(),
                "Hatch = uncovered".into(),
                match x.best() {
                    Some((i, gain)) if gain > 0. => {
                        format!("F3 tile {}  +{:.2}%", i + 1, 100. * gain)
                    }
                    Some((i, _)) => format!("F3 tile {}  no gap", i + 1),
                    None => "All panels present".into(),
                },
                "Gain in disk area".into(),
            ];
            v.keys = ["Toggle", "Clear", "Recover", "Back"];
            v.diagram = Some(d);
            v.status = "U/D views   B only".into();
            return;
        }
        if self.page == 1 {
            let g = self.trial.grid(self.input).at(b.worst_tile - 1);
            v.title = "RISK   /   SIM".into();
            v.headline = format!("{:.2}% worst loss", b.worst_pct);
            v.detail = format!("B   tile {}/{}", b.worst_tile, b.panels);
            v.lines = vec![
                self.trial.subject(self.input),
                format!("{} mm   {}% overlap", b.focal_mm, b.overlap_pct),
                format!("{:.2}% seen 2+ times", b.repeated_pct),
                "Rest seen only once".into(),
                "Hatch = single loss".into(),
                "First tie shown".into(),
            ];
            let mut d = g.diagram();
            g.shade_loss(&mut d);
            v.diagram = Some(d);
            v.keys = ["Lap B", "Lens B", "Swap", "Back"];
            v.status = "Up plans   Down outages".into();
            return;
        }
        v.title = "PLANS   /   SIM".into();
        v.headline = "A pinned   B preview".into();
        v.detail = format!(
            "{}   {}% edge",
            self.input.body.profile().0,
            self.input.margin_pct
        );
        v.keys = ["Lap B", "Lens B", "Swap", "Back"];
        let gap = |x: &Audit| x.first_gap_px.map_or("none".to_string(), |g| g.to_string());
        v.lines = vec![
            self.trial.subject(self.input),
            "              A       B".into(),
            format!("Lens mm {:>7} {:>7}", a.focal_mm, b.focal_mm),
            format!("Overlap {:>6}% {:>6}%", a.overlap_pct, b.overlap_pct),
            format!("Panels  {:>7} {:>7}", a.panels, b.panels),
            format!("Loss %  {:>7.2} {:>7.2}", a.worst_pct, b.worst_pct),
            format!("Y gap px{:>7} {:>7}", gap(a), gap(b)),
            "Worst one-panel loss".into(),
            "Y gap = first pixel".into(),
            "L/R lap     Down risk".into(),
        ];
        v.measured = None;
        v.status = "Up/down views   F4 exit".into();
    }
}
