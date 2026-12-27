use crate::{night::Night, optics::*, records::*};
use serde::Serialize;
#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq)]
pub enum View {
    #[default]
    Frame,
    Math,
    Solve,
    Compare,
    Test,
    Visual,
    Keep,
    Book,
    Help,
    Link,
    Note,
    Plan,
    Drift,
    Mosaic,
    Review,
    Lab,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    Leave,
    Write(Box<Plate>),
    Trace(Box<Night>),
}
#[derive(Clone, Default)]
pub struct App {
    pub input: Input,
    pub lab: crate::lab::Lab,
    pub plan: crate::planning::Plan,
    pub page: usize,
    pub missing: bool,
    pub offset_y: Option<i32>,
    reference_grid: Option<crate::planning::Plan>,
    pub view: View,
    pub row: usize,
    pub draft: String,
    pub number: String,
    pub link_draft: String,
    pub night: Night,
    pub book: Vec<Plate>,
    pub selected: usize,
    pub measurement: Option<Chord>,
    pub proof: u8,
    pub eye: usize,
    pub double: bool,
    pub status: String,
    pub blocked: bool,
    pub busy: bool,
    pub parent: Option<String>,
    pub eligibility: Option<Evidence>,
    pub capture: u8,
    history: Vec<View>,
    frozen: Option<(Input, Option<Chord>, Option<String>)>,
}
fn cycle(pos: usize, len: usize, delta: i32) -> usize {
    (pos as i32 + delta).rem_euclid(len as i32) as usize
}
pub const F1: char = '\x11';
pub const F2: char = '\x12';
pub const F3: char = '\x13';
pub const F4: char = '\x14';
pub const ENTER: char = '\r';
pub const BACK: char = '\x08';
impl App {
    pub fn load(&mut self, rows: Vec<Plate>, trace: Option<Night>) {
        let keep = self.book.get(self.selected).map(|p| p.id.clone());
        self.book = rows;
        self.book.reverse();
        self.selected = self
            .book
            .iter()
            .position(|p| Some(&p.id) == keep.as_ref())
            .unwrap_or(0);
        if let Some(n) = trace {
            self.night = n
        }
        self.blocked = false;
        self.busy = false
    }
    pub fn fail(&mut self, reason: &str) {
        self.busy = false;
        self.status = reason.into();
    }
    pub fn done(&mut self, e: Effect) {
        self.busy = false;
        match e {
            Effect::Write(p) => {
                self.parent = Some(p.id.clone());
                self.status = format!("Saved {}", p.short());
                self.book.insert(0, *p);
                self.selected = 0;
                self.draft.clear();
                self.frozen = None;
                self.home();
            }
            Effect::Trace(n) => {
                self.night = *n;
                if self.view == View::Note {
                    self.link_draft.clear();
                    self.back()
                }
                self.status = "Rehearsal saved locally".into()
            }
            Effect::Leave => (),
        }
    }
    fn begin_shift(&mut self) {
        self.reference_grid = Some(self.plan.clone());
        self.offset_y = Some(0);
    }
    fn finish_shift(&mut self) {
        if let Some(original) = self.reference_grid.take() {
            self.plan = original;
        }
        self.offset_y = None;
    }
    fn home(&mut self) {
        self.missing = false;
        self.finish_shift();
        self.view = View::Frame;
        self.history.clear();
    }
    pub fn open(&mut self, v: View) {
        if self.busy || self.view == v {
            return;
        }
        if v == View::Frame {
            self.status.clear();
            return self.home();
        }
        if self.history.len() >= 6 {
            self.history.remove(0);
        }
        self.missing = false;
        self.finish_shift();
        if v == View::Lab {
            let active = if matches!(self.view, View::Plan | View::Mosaic | View::Drift) {
                self.plan.clone()
            } else {
                crate::planning::Plan::from_frame(self.input)
            };
            self.lab = crate::lab::Lab::start(self.input, active);
        }
        self.history.push(self.view);
        self.view = v;
        self.status.clear();
        self.proof = 0;
        if matches!(v, View::Plan | View::Drift | View::Mosaic)
            && !matches!(
                self.history.last(),
                Some(View::Plan | View::Drift | View::Mosaic)
            )
        {
            self.plan = crate::planning::Plan::from_frame(self.input)
        }
        if v == View::Review {
            self.page = 0
        }
        if v == View::Keep {
            self.frozen = Some((self.input, self.measurement.clone(), self.parent.clone()))
        }
        if v == View::Link {
            self.capture = 8;
        }
    }
    fn back(&mut self) {
        self.view = self.history.pop().unwrap_or_default();
        self.status.clear()
    }
    pub fn replace_text(&mut self, text: &str) -> bool {
        if text.len() > MAX_NOTE {
            return false;
        }
        match self.view {
            View::Keep => self.draft = text.into(),
            View::Note => self.link_draft = text.into(),
            View::Test if text.len() <= 5 && text.bytes().all(|b| b.is_ascii_digit()) => {
                self.number = text.into();
                self.measurement = None;
                self.eligibility = None;
            }
            _ => return false,
        }
        true
    }
    fn adjust(&mut self, row: usize, delta: i32) {
        let saved = self.row;
        self.row = row;
        self.edit(delta);
        self.row = saved;
    }
    pub fn edit(&mut self, amount: i32) {
        let i = &mut self.input;
        let old = *i;
        match self.row {
            0 => i.glass = GLASS[cycle(i.glass as usize, GLASS.len(), amount)],
            1 => i.body = BODIES[cycle(i.body as usize, 2, amount)],
            2 => {
                i.angle_mdeg =
                    (i32::from(i.angle_mdeg) + 5 * amount.signum()).clamp(480, 560) as u16
            }
            _ => i.margin_pct = (i32::from(i.margin_pct) + 5 * amount.signum()).clamp(0, 20) as u8,
        }
        if i.glass != old.glass || i.body != old.body || i.angle_mdeg != old.angle_mdeg {
            self.clear_chord()
        }
    }
    fn clear_chord(&mut self) {
        self.measurement = None;
        self.eligibility = None;
        self.number.clear();
    }
    pub fn reset(&mut self) {
        self.home();
        self.input = Input::default();
        self.plan = crate::planning::Plan::from_frame(self.input);
        self.lab = Default::default();
        self.row = 0;
        self.clear_chord();
        self.parent = None;
        self.frozen = None;
        self.eye = 0;
        self.double = false;
        self.status.clear()
    }
    pub fn demo(&mut self, id: &str) -> bool {
        if self.busy {
            return false;
        }
        let v = match id {
            "poles" | "back" => View::Frame,
            "math" => View::Math,
            "drift" => View::Solve,
            "bodies" => View::Compare,
            "test" => View::Test,
            "visual" => View::Visual,
            "link" => View::Link,
            "plate" => View::Keep,
            "choose" | "wide" => View::Plan,
            "coast" => View::Drift,
            "duel" | "risk" | "outages" | "repair" | "limit" | "center" | "cap" | "range"
            | "code" | "recall" | "break" | "rescue" => View::Lab,
            "panels" | "loss" | "offset" => View::Mosaic,
            _ => return false,
        };
        self.reset();
        match id {
            "back" => self.input.glass = Glass::Sigma600,
            "drift" => self.input.margin_pct = 5,
            "test" => {
                self.number = "4600".into();
                self.eligibility = Some(Evidence::Fixture);
                self.measurement = chord(self.input, 4600, Evidence::Fixture)
            }
            "link" => self.night = Night::default(),
            "plate" => {
                self.input.body = Body::SonyPreview;
                self.input.angle_mdeg = 550;
                self.input.margin_pct = 5;
            }
            _ => (),
        }
        if id == "coast" {
            self.input.glass = Glass::Sigma600;
            self.input.margin_pct = 5;
        }
        self.open(v);
        self.missing = id == "loss";
        if id == "limit" || id == "center" {
            self.plan.change_size(-1);
            self.lab = crate::lab::Lab::start(self.input, self.plan.clone());
            self.lab.goto(3);
            self.lab.center = id == "center";
        }
        if id == "range" {
            self.plan.change_size(-1);
            self.lab = crate::lab::Lab::start(self.input, self.plan.clone());
            self.lab.goto(5);
        }
        if id == "code" || id == "recall" {
            self.lab.goto(7);
            if id == "recall" {
                self.lab.dial.rehearsal();
            }
        }
        if id == "cap" {
            self.lab.goto(4);
        }
        if matches!(id, "break" | "rescue") {
            self.plan.change_size(-1);
            self.lab = crate::lab::Lab::start(self.input, self.plan.clone());
            self.lab.center = id == "rescue";
            self.lab.goto(6);
            for n in [1, 2, 38, 39] {
                self.lab.coverage.select(n - 1);
                self.lab.coverage.toggle();
            }
        }
        if id == "repair" {
            self.plan.change_size(-1);
            self.lab = crate::lab::Lab::start(self.input, self.plan.clone());
            self.lab.goto(2);
            for i in [0, 1, 8, 9, 16, 17, 18, 19] {
                self.lab.coverage.select(i);
                self.lab.key(F1)
            }
        }
        if id == "outages" {
            self.lab.goto(2);
            self.lab.key(F1);
        }
        if id == "risk" {
            self.lab.goto(1);
        }
        if id == "offset" {
            self.begin_shift();
        }

        if id == "wide" {
            self.plan.change_size(-1)
        }
        true
    }
    pub fn text(&self) -> Option<&str> {
        match self.view {
            View::Keep => Some(&self.draft),
            View::Note => Some(&self.link_draft),
            View::Test => Some(&self.number),
            _ => None,
        }
    }
    pub fn key(&mut self, k: char, id: &str, time: Option<u64>) -> Option<Effect> {
        use View::*;
        if self.busy {
            return None;
        }
        self.status.clear();
        if self.view == Mosaic && self.offset_y.is_some() && matches!(k, BACK | F4) {
            self.finish_shift();
            return None;
        }
        if self.view == Mosaic && self.missing && matches!(k, BACK | F4) {
            self.missing = false;
            return None;
        }
        if k == BACK || k == F4 && self.view != Frame {
            if k == BACK && self.text().is_some_and(|s| !s.is_empty()) {
                let mut t = self.text()?.to_owned();
                t.pop();
                self.replace_text(&t);
                return None;
            }
            if self.view == Frame {
                return Some(Effect::Leave);
            }
            self.back();
            return None;
        }
        if let Some(text) = self.text() {
            if !k.is_control() && !matches!(k, '↑' | '↓' | '→' | '←') {
                let mut next = text.to_string();
                next.push(k);
                if !self.replace_text(&next) {
                    self.status = "Check input or length".into()
                }
                return None;
            }
        }
        if self.view == Lab {
            self.lab.key(k);
            return None;
        }
        if matches!(self.view, Frame | Plan | Drift | Mosaic) && matches!(k, 'j' | 'J') {
            self.open(Lab);
            return None;
        }
        let delta = match k {
            '←' | '[' => -1,
            '→' | ']' => 1,
            _ => 0,
        };
        let confirm = matches!(k, ENTER | F1);
        match self.view {
            Keep if confirm => {
                if self.blocked
                    || self.book.len() >= MAX_BOOK
                    || self.book.iter().any(|p| p.id == id)
                {
                    self.status = "Check Book and retry".into();
                    return None;
                }
                let (i, c, parent) = self.frozen.clone()?;
                if let Some(p) = Plate::new(id.into(), parent, i, c, self.draft.clone(), time) {
                    self.busy = true;
                    self.status = "Saving...".into();
                    return Some(Effect::Write(Box::new(p)));
                }
                self.status = "No ID. Try again".into()
            }
            Keep if k == F2 => self.draft.clear(),
            Keep | Note if k == F3 => (),
            Test if k == F3 => self.open(Keep),
            Note | Link => {
                let mut n = self.night.clone();
                match (self.view, k) {
                    (Note, ENTER | F1) => {
                        let fresh = n.note.is_none();
                        if !n.annotate("note-1", &self.link_draft) {
                            self.status = "Empty or conflicting note".into();
                            return None;
                        }
                        if fresh {
                            n.note_utc_ms = time.filter(|t| *t <= 32503680000000)
                        }
                    }
                    (Link, F1) => n.cut(),
                    (Link, F2) => {
                        self.open(Note);
                        return None;
                    }
                    (Link, F3) if n.sequence < 3 => n.reconnect(),
                    (Link, F3) => {
                        n.receipt(1, 4, "sim-08");
                    }
                    (Link, '→' | '←') => {
                        self.capture = cycle(self.capture.max(1) as usize - 1, 12, delta) as u8 + 1;
                        return None;
                    }
                    _ => return None,
                }
                if self.blocked {
                    self.status = "Locked. Check storage".into();
                    return None;
                }
                self.busy = true;
                self.status = "Keeping trace...".into();
                return Some(Effect::Trace(Box::new(n)));
            }
            Test => {
                if k == F2 {
                    self.eligibility = if self.eligibility == Some(Evidence::BothLimbsOriginal) {
                        None
                    } else {
                        Some(Evidence::BothLimbsOriginal)
                    };
                    self.measurement = None
                }
                if confirm {
                    self.measurement = self.number.parse::<u32>().ok().and_then(|p| {
                        chord(self.input, p, self.eligibility.unwrap_or(Evidence::Unknown))
                    });
                    if self.measurement.is_none() {
                        self.status = "Insufficient evidence".into()
                    }
                }
            }
            Plan => match k {
                F1 | ENTER => {
                    let g = self.plan.glass();
                    if self.input.glass != g {
                        self.clear_chord();
                    }
                    self.input.glass = g;
                    self.home();
                    self.row = 0;
                    self.status = "Glass applied to Moon".into()
                }
                F2 | 'g' | 'G' => self.open(Drift),
                F3 | 'm' | 'M' => self.open(Mosaic),
                '↑' | '↓' => self.plan.change_size(if k == '↑' { -1 } else { 1 }),
                _ if delta != 0 => self.plan.change_lens(delta),
                _ => (),
            },
            Drift => match k {
                F1 | ENTER => self.plan.change_rate(1),
                F2 => self.plan.change_lens(1),
                F3 => self.open(Mosaic),
                '↑' | '↓' => self.plan.change_size(if k == '↑' { -1 } else { 1 }),
                _ if delta != 0 => self.plan.change_rate(delta),
                _ => (),
            },
            Mosaic if self.offset_y.is_some() => {
                let y = self.offset_y.unwrap_or_default();
                self.offset_y = match k {
                    ENTER | 'y' | 'Y' => {
                        self.finish_shift();
                        None
                    }
                    F1 => {
                        self.plan.step(self.input, 1);
                        Some(y)
                    }
                    F2 => {
                        self.plan.change_overlap(1);
                        Some(y)
                    }
                    F3 => self
                        .plan
                        .grid(self.input)
                        .gap_limits()
                        .map(|(up, down)| if y > 0 { up } else { down })
                        .or(Some(0)),
                    '↑' => Some((y - 100).max(-12000)),
                    '↓' => Some((y + 100).min(12000)),
                    _ => Some((y + delta).clamp(-12000, 12000)),
                }
            }
            Mosaic => match k {
                'y' | 'Y' => {
                    self.missing = false;
                    self.begin_shift();
                }
                ENTER | 'x' | 'X' => self.missing = !self.missing,
                F1 => self.plan.step(self.input, 1),
                F2 => self.plan.change_overlap(1),
                F3 => self.plan.change_lens(1),
                '↑' | '↓' => self.plan.change_size(if k == '↑' { -1 } else { 1 }),
                _ if delta != 0 => self.plan.step(self.input, delta),
                _ => (),
            },
            Review => {
                if let Some(p) = self.book.get(self.selected) {
                    let pages = 1 + crate::display::note_pages(&p.annotation.text);
                    if matches!(k, F1 | F2 | ENTER | '↓' | '↑') || delta != 0 {
                        self.page = cycle(
                            self.page,
                            pages,
                            if matches!(k, F2 | '↑') || delta < 0 {
                                -1
                            } else {
                                1
                            },
                        )
                    }
                }
            }
            Book => {
                if !self.book.is_empty() {
                    if k == F3 {
                        self.open(Review);
                        return None;
                    }
                    if matches!(k, '↑' | '↓' | '←' | '→' | F2) {
                        self.selected = cycle(
                            self.selected,
                            self.book.len(),
                            if matches!(k, '↑' | '←') { -1 } else { 1 },
                        )
                    }
                    if confirm {
                        let p = self.book.get(self.selected)?.clone();
                        self.reset();
                        self.input = p.input;
                        self.parent = Some(p.id);
                        self.number = p
                            .measurement
                            .as_ref()
                            .map(|m| m.px.to_string())
                            .unwrap_or_default();
                        self.eligibility = p.measurement.as_ref().map(|m| m.evidence);
                        self.measurement = p.measurement;
                        self.status = "Restored a copy".into();
                    }
                }
            }
            Visual if k == F3 => (),
            Visual if delta != 0 || k == F1 => {
                self.eye = cycle(self.eye, EYE.len(), if delta != 0 { delta } else { 1 })
            }
            Visual if k == F2 || k == ENTER => self.double = !self.double,
            Compare if delta != 0 || confirm => self.adjust(1, 1),
            Compare if k == F2 => self.home(),
            Solve if delta != 0 || k == F2 => {
                self.adjust(3, if delta != 0 { delta } else { 1 });
            }
            Math if k == F1 || delta != 0 || k == ENTER => self.proof ^= 1,
            Help if k == F1 => self.open(Visual),
            Help if k == F2 => self.open(Link),
            Help if k == F3 => self.open(Test),
            Frame if matches!(k, '↓' | '↑' | ENTER) => {
                self.row = cycle(self.row, 4, if k == '↑' { -1 } else { 1 })
            }
            Frame if delta != 0 => self.edit(delta),
            Keep => (),
            _ => match k.to_ascii_lowercase() {
                F1 | 'd' => self.open(Math),
                F2 | 's' => self.open(Solve),
                F3 | 'k' => self.open(Keep),
                F4 | 'b' => self.open(Book),
                'p' => self.open(Plan),
                'm' => self.open(Mosaic),
                'g' => self.open(Drift),
                'e' => self.open(Visual),
                'l' => self.open(Link),
                'c' => self.open(Compare),
                't' => self.open(Test),
                '?' => self.open(Help),
                'r' => self.reset(),
                _ => (),
            },
        }
        None
    }
}
