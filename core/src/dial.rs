//! A local scratch dial. Merely typing a valid code cannot change a plan.
use crate::{display::Scene, optics::Input, planning::Plan, F1, F2};
#[derive(Default, Clone)]
pub struct Dial {
    digits: [u8; 7],
    cursor: usize,
}
impl Dial {
    pub fn preset(&mut self, code: &str) {
        for (out, b) in self.digits.iter_mut().zip(code.bytes()) {
            *out = b - b'0'
        }
        self.cursor = 0;
    }
    pub(crate) fn rehearsal(&mut self) {
        self.cursor = 6;
        self.digits[6] = (self.digits[6] + 9) % 10;
    }
    pub fn key(&mut self, k: char) {
        let d = &mut self.digits[self.cursor];
        match k {
            '←' => self.cursor = (self.cursor + 6) % 7,
            '→' | F1 => self.cursor = (self.cursor + 1) % 7,
            F2 => *d = (*d + 1) % 10,
            '0'..='9' => {
                *d = k as u8 - b'0';
                self.cursor = (self.cursor + 1) % 7;
            }
            _ => {}
        }
    }
    fn code(&self) -> String {
        self.digits.iter().map(|&d| (d + b'0') as char).collect()
    }
    pub fn preview(&self) -> Option<(Input, Plan)> {
        Plan::from_field_code(&self.code())
    }
    pub fn draw(&self, v: &mut Scene, a: String, b: String) {
        let s = self.code();
        let j = self.cursor;
        v.title = "FIELD CODE  /  SIM".into();
        v.headline = format!("{}[{}]{}", &s[..j], &s[j..=j], &s[j + 1..]);
        v.detail = format!("A {a}   B {b}");
        v.lines = vec![
            "L/R move   F2 add one".into(),
            "Or type seven digits".into(),
        ];
        if let Some((i, p)) = self.preview() {
            let grid = p.grid(i);
            v.lines.extend([
                i.body.profile().0.into(),
                p.subject(i),
                format!("{} mm   edge {}%", i.glass.train().1, i.margin_pct),
                format!(
                    "{}   lap {}%",
                    crate::lab::panels(grid.count),
                    grid.overlap_pct
                ),
                "F3 restarts Lab from".into(),
                "this plan as new A".into(),
            ]);
            v.status = "Frame stays unchanged".into();
        } else {
            v.lines.push("Check the seven digits".into());
            v.status = "Lab stays unchanged".into();
        }
        v.keys = ["Next", "+1", "Load", "Back"];
    }
}
