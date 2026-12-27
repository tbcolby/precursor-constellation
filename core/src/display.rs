use crate::{optics::*, App, View};
use serde::Serialize;
#[derive(Serialize)]
pub struct Scene {
    pub view: View,
    pub title: String,
    pub headline: String,
    pub detail: String,
    pub lines: Vec<String>,
    pub keys: [&'static str; 4],
    pub row: usize,
    pub body: Body,
    pub glass: Glass,
    pub angle: u16,
    pub margin: u8,
    pub status: String,
    pub solution: Solution,
    pub input: Option<String>,
    pub reference: Option<String>,
    pub measured: Option<u32>,
}
fn wrap(text: &str) -> Vec<String> {
    let mut rows = vec![];
    let mut line = String::new();
    for c in text.chars() {
        if line.chars().count() == 30 || c == '\n' {
            rows.push(std::mem::take(&mut line));
        }
        if !c.is_control() {
            line.push(c)
        }
    }
    rows.push(line);
    rows
}
impl App {
    pub fn scene(&self) -> Scene {
        use View::*;
        let plate = if self.view == Book {
            self.book.get(self.selected)
        } else {
            None
        };
        let input = plate.map(|p| p.input).unwrap_or(self.input);
        let body = input.body;
        let glass = input.glass;
        let angle = input.angle_mdeg;
        let margin = input.margin_pct;
        let s = plate
            .map(|p| p.prediction.clone())
            .or_else(|| input.predict())
            .expect("validated working input");
        let (lens, f) = glass.train();
        let (camera, w, h, n) = body.profile();
        let head = format!("{}   {}", s.verdict, s.headline());
        let detail = format!("{:.2} mm   {:.0} px", s.diameter_mm, s.diameter_px);
        let mut v = Scene {
            view: self.view,
            title: "MOON   /   SIM".into(),
            headline: head,
            detail,
            lines: vec![],
            keys: ["Math", "Solve", "Keep", "Book"],
            row: self.row,
            body,
            glass,
            angle,
            margin,
            status: self.status.clone(),
            input: self.text().map(str::to_owned),
            reference: plate.map(|p| p.id.clone()),
            measured: plate
                .map(|p| p.measurement.as_ref())
                .unwrap_or(self.measurement.as_ref())
                .map(|c| c.px),
            solution: s,
        };
        let s = &v.solution;
        let mut title = |t: &str, k| {
            v.title = t.to_string();
            v.keys = k
        };
        let train = format!("{lens}  {f} mm");
        let degrees = format!("{:.3} deg", angle as f64 / 1000.);
        match self.view {
            Frame => {
                v.lines = vec![train, camera.into(), degrees, format!("{margin}% per edge")];
                if v.status.is_empty() {
                    v.status = "Arrows adjust    ? Help".into()
                }
            }
            Math => {
                title("MATH   /   SIM", ["Page", "Solve", "Keep", "Back"]);
                v.lines = if self.proof == 0 {
                    vec![
                        train,
                        format!("{camera}   {n} px"),
                        format!("Sensor   {w} x {h} mm"),
                        format!("Disk   {degrees}"),
                        "q = 2 tan(angle / 2)".into(),
                        format!("q = {:.8}", s.diameter_mm / s.focal_mm),
                        format!("d = {f} x q = {:.3} mm", s.diameter_mm),
                        format!("100 d / {h} = {}", s.headline()),
                        format!("d x {n} / {w} = {:.0} px", s.diameter_px),
                        "F1   Field and scale  >".into(),
                    ]
                } else {
                    vec![
                        format!("{:.4} x {:.4} deg", s.field_x_deg, s.field_y_deg),
                        "Field = 2 atan(axis / 2f)".into(),
                        format!("{:.4} arcsec/px", s.scale_arcsec_px),
                        "Scale = 206265 w / (N f)".into(),
                        format!("X clips   {}   Y clips   {}", s.clip_x, s.clip_y),
                        format!("Reserve   {margin}% each edge"),
                        "Centered, landscape.".into(),
                        "Nominal framing only.".into(),
                        "F1   Diameter  >".into(),
                    ]
                }
            }
            Solve => {
                title("SOLVE   /   SIM", ["Math", "Edge +", "Keep", "Back"]);
                v.headline = format!("Max {:.3} mm", s.limit_mm);
                v.detail = format!("{} mm whole limit", libm::floor(s.limit_mm) as u32);
                v.lines = vec![
                    camera.into(),
                    degrees,
                    format!("Margin   {margin}% each side"),
                    format!(
                        "Usable   {:.3} mm",
                        w.min(h) * (1. - 2. * margin as f64 / 100.)
                    ),
                    "f max = usable / q".into(),
                    train,
                    s.verdict.clone(),
                    "Left / Right   margin".into(),
                    "Round DOWN to stay inside.".into(),
                ]
            }
            Compare => {
                title("COMPARE   /   SIM", ["Swap", "Try", "Keep", "Back"]);
                v.lines.push(train);
                for b in BODIES {
                    let a = Input { body: b, ..input }.predict().unwrap();
                    v.lines.push(format!(
                        "{} {}",
                        if b == body { ">" } else { " " },
                        b.profile().0
                    ));
                    v.lines
                        .push(format!("{}  {:.0} px", a.headline(), a.diameter_px));
                    v.lines.push(a.verdict)
                }
                v.lines.push("Same lens, same disk.".into());
                v.lines.push("No quality ranking.".into())
            }
            Test => {
                title("CHORD   /   TEST", ["Test", "Check", "Keep", "Back"]);
                v.headline = format!(
                    "{} px",
                    if self.number.is_empty() {
                        "Enter"
                    } else {
                        &self.number
                    }
                );
                v.detail = match self.eligibility {
                    Some(Evidence::Fixture) => "Synthetic 4600 px",
                    Some(Evidence::BothLimbsOriginal) => "Geometry confirmed",
                    _ => "Evidence unknown",
                }
                .into();
                v.lines = vec![
                    format!("Nominal   {f} mm"),
                    format!("Original   {n} px"),
                    degrees,
                    "F2 confirms all of these".into(),
                    "Full width, no resizing".into(),
                    "Center, both limbs seen".into(),
                    "Known angular diameter".into(),
                ];
                if let Some(c) = &self.measurement {
                    v.lines.extend([
                        format!("Estimate {:.2} mm", c.estimated_mm),
                        format!("Residual {:+.2}%", c.residual_pct),
                        "F3 keeps both. F4 exits.".into(),
                    ]);
                } else {
                    v.lines.push("F1 tests. F4 exits.".into())
                }
            }
            Visual => {
                title("VISUAL   /   SIM", ["Next", "2x", "", "Back"]);
                let mm = EYE[self.eye];
                let (power, exit) = visual(mm, self.double).unwrap();
                v.headline = format!("{power:.1}x   {mm} mm");
                v.detail = format!("Exit pupil {exit:.2} mm");
                v.lines = vec![
                    if self.double {
                        "2x Barlow"
                    } else {
                        "No Barlow"
                    }
                    .into(),
                    "Plossl estimate".into(),
                    "2032 mm focal length".into(),
                    "203.2 mm aperture".into(),
                    "Power = f x factor / EP".into(),
                    "Pupil = aperture / power".into(),
                    "More power may not show".into(),
                    "more detail.".into(),
                ]
            }
            Keep | Note => {
                title(
                    if self.view == Keep {
                        "KEEP   /   SIM"
                    } else {
                        "NOTE   /   SIM"
                    },
                    [
                        "Save",
                        if self.view == Keep { "Clear" } else { "" },
                        "",
                        "Cancel",
                    ],
                );
                if self.view == Note {
                    v.headline = "Link note".into();
                    v.detail = "Local rehearsal only".into();
                }
                v.lines = vec![train, camera.into(), "Type a short note".into()];
                let txt = self.text().unwrap_or("");
                let lines = wrap(txt);
                v.lines
                    .extend(lines[lines.len().saturating_sub(5)..].iter().cloned());
                v.lines.push(format!("{} / 320 bytes", txt.len()))
            }
            Book => {
                title("BOOK   /   SIM", ["Open", "Next", "", "Back"]);
                if let Some(p) = plate {
                    v.headline =
                        format!("#{}  {}/{}", p.short(), self.selected + 1, self.book.len());
                    v.detail = format!(
                        "{}   {:.0} px",
                        p.prediction.verdict, p.prediction.diameter_px
                    );
                    v.lines = vec![
                        p.camera.clone(),
                        format!("{}  {:.0} mm", p.train, p.prediction.focal_mm),
                        degrees,
                        format!(
                            "{}%   {margin}% edge",
                            format_args!("{:.2}", p.prediction.height_pct)
                        ),
                        p.model.clone(),
                    ];
                    v.lines.extend(wrap(&p.annotation.text).into_iter().take(4));
                    if let Some(c) = &p.measurement {
                        v.lines.push(format!("Test {:.2} mm", c.estimated_mm))
                    }
                } else {
                    v.headline = if self.blocked {
                        "Book unavailable"
                    } else {
                        "No frames here"
                    }
                    .into();
                    v.detail = if self.blocked {
                        "Reopen Book to retry"
                    } else {
                        "Back, then F3 to keep"
                    }
                    .into()
                }
            }
            Help => {
                title("KEYS   /   SIM", ["Visual", "Link", "Test", "Back"]);
                v.headline = "Will it fit?".into();
                v.detail = "No device connection".into();
                v.lines = [
                    "Up / Down   choose a row",
                    "Left / Right   change it",
                    "D math   S solve",
                    "C compare   T test",
                    "E eyepieces   L link",
                    "K keep   B book",
                    "R reset working frame",
                    "Backspace   back / leave",
                    "F4 cancels text entry",
                    "Scenarios only. Check fit.",
                ]
                .map(String::from)
                .to_vec()
            }
            Link => {
                let n = &self.night;
                let (total, copies, notes, stale) = n.counts();
                title(
                    "LINK   /   SIM",
                    [
                        "Cut",
                        "Note",
                        if n.sequence < 3 { "Join" } else { "Verify" },
                        "Back",
                    ],
                );
                v.headline = format!("{total} seen   {copies} verified");
                v.detail = if stale {
                    "OFFLINE   stale"
                } else {
                    "Rehearsal   archive-A"
                }
                .into();
                v.lines = vec![
                    format!("sim-{:02}   {:?}", self.capture, n.status(self.capture)),
                    "Left / Right   inspect".into(),
                    if stale {
                        "Pending count unknown".into()
                    } else {
                        format!("{} pending", total - copies)
                    },
                    format!(
                        "{notes} local note   /   {}",
                        if n.accepted { "ack" } else { "no ack" }
                    ),
                    "No commands sent".into(),
                    "Age unknown".into(),
                    format!("Epoch {}   seq {}", n.epoch, n.sequence),
                ];
                if let Some(t) = &n.note {
                    v.lines.extend(wrap(t).into_iter().take(2))
                }
            }
        }
        if self.blocked && v.status.is_empty() {
            v.status = "Read only. Reopen book".into()
        }
        v
    }
}
