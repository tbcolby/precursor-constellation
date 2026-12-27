use crate::{optics::*, App, View};
use serde::Serialize;
#[derive(Serialize)]
pub struct Scene {
    pub view: View,
    pub etch: crate::etch::Etch,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagram: Option<crate::planning::Diagram>,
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
pub fn note_pages(text: &str) -> usize {
    wrap(text).len().div_ceil(9)
}
impl App {
    pub fn scene(&self) -> Scene {
        use View::*;
        let plate = if matches!(self.view, Book | Review) {
            self.book.get(self.selected)
        } else {
            None
        };
        let mut input = plate.map(|p| p.input).unwrap_or(self.input);
        let planning = matches!(self.view, Plan | Drift | Mosaic);
        if planning {
            input.glass = self.plan.glass();
        }
        let body = input.body;
        let glass = input.glass;
        let angle = input.angle_mdeg;
        let margin = input.margin_pct;
        let s = plate
            .map(|p| p.prediction.clone())
            .or_else(|| {
                if planning {
                    Some(self.plan.result(input))
                } else {
                    input.predict()
                }
            })
            .expect("validated working input");
        let (lens, f) = glass.train();
        let (camera, w, h, n) = body.profile();
        let head = format!("{}   {}", s.verdict, s.headline());
        let detail = format!("{:.2} mm   {:.0} px", s.diameter_mm, s.diameter_px);
        let mut v = Scene {
            etch: Default::default(),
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
            diagram: None,
            solution: s,
        };
        if planning {
            v.measured = None;
        }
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
                    v.status = "P Plan  J Lab  ? Keys".into()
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
            Lab => {
                v.measured = None;
                v.solution = self.lab.candidate().result(self.lab.frame());
                v.glass = self.lab.candidate().glass();
                let i = self.lab.frame();
                v.body = i.body;
                v.margin = i.margin_pct;
                v.angle = i.angle_mdeg;
                self.lab.present(&mut v)
            }
            Plan => {
                title("PLAN   /   SIM", ["Use", "Drift", "Tiles", "Back"]);
                let cases = self.plan.solutions(input);
                v.headline = format!("{}  {} mm", self.plan.subject(input), f);
                v.detail = if let Some(best) = cases.iter().find(|s| s.verdict == "Fits") {
                    format!("Best fit   {:.0} mm", best.focal_mm)
                } else {
                    "No single frame".into()
                };
                v.lines.push(format!("{camera}   {margin}% edge"));
                for c in cases {
                    v.lines.push(format!(
                        "{} {:4}  {:6.1}%  {}",
                        if c.focal_mm == s.focal_mm { ">" } else { " " },
                        c.focal_mm as u16,
                        c.height_pct,
                        c.verdict
                    ));
                }
                v.lines.push("Best = longest that fits".into());
                v.lines.push("L/R glass    U/D size".into());
                v.lines.push("Use changes Moon glass".into());
                v.status = "F2 drift or F3 tile preview".into()
            }
            Drift => {
                title("DRIFT   /   SIM", ["Speed", "Lens", "Tiles", "Back"]);
                let b = self.plan.budget(input);
                v.headline = match b.seconds {
                    Some(t) => format!("{t} s to limit"),
                    None => "Already outside".into(),
                };
                v.detail = format!("{:.2} px/s assumed", b.speed_px_s);
                v.lines = vec![
                    format!("{}  {f} mm", self.plan.subject(input)),
                    format!("{camera}   {margin}% edge"),
                    format!("X room   {:+.1} px", b.x_px),
                    format!("Y room   {:+.1} px", b.y_px),
                    "From center, tighter axis.".into(),
                    "Assumes straight drift.".into(),
                    "Ignores field rotation.".into(),
                    "Framing only. This is not".into(),
                    "an exposure estimate.".into(),
                ];
                v.status = "L/R speed   U/D size".into()
            }
            Mosaic => {
                let g = self.plan.grid(input);
                title("TILES   /   SIM", ["Next", "Lap", "Lens", "Back"]);
                v.headline = format!(
                    "{} x {}    Tile {}/{}",
                    g.cols,
                    g.rows,
                    g.index + 1,
                    g.count
                );
                v.detail = format!("{}   {f} mm", self.plan.subject(input));
                v.lines = vec![
                    format!("{camera}   {margin}% edge"),
                    format!("{}% usable overlap", g.overlap_pct),
                    format!("Center X {:+.0}  Y {:+.0}", g.center_x, g.center_y),
                    "Pixels from disk center".into(),
                    "Right +X   Down +Y".into(),
                    "Square pixels assumed".into(),
                ];
                let mut diagram = g.diagram();
                v.status = "Enter lose   Y shift   F2 lap".into();
                if let Some(dy) = self.offset_y {
                    title("SHIFT TILE   /   SIM", ["Next", "Lap", "Edge", "Undo"]);
                    let loss = g.shifted_loss(dy) * 100.;
                    v.headline = if loss > 0. && loss < 0.005 {
                        "<0.01% gap".into()
                    } else if loss < 100. && loss > 99.995 {
                        ">99.99% gap".into()
                    } else {
                        format!("{loss:.2}% gap")
                    };
                    v.detail = format!("Tile {}/{}   Y {:+} px", g.index + 1, g.count, dy);
                    let mut next = self.plan.clone();
                    next.change_overlap(1);
                    let alt = next.grid(input);
                    if loss > 0. {
                        g.shade_shift(dy, &mut diagram);
                    }
                    v.lines = vec![
                        format!("{} mm   {}% overlap", f, g.overlap_pct),
                        match g.gap_limits() {
                            Some((up, down)) => format!("Gap at {up} / +{down} px"),
                            None => "No unique disk area".into(),
                        },
                        "L/R 1 px   U/D 100 px".into(),
                        "Down +Y   F3 first gap".into(),
                        format!("F2 {}%   {} tiles", alt.overlap_pct, alt.count),
                        if loss > 0. && diagram.hatch.is_empty() {
                            "Gap below display scale"
                        } else {
                            "Grid shows original plan"
                        }
                        .into(),
                    ];
                    v.status = "Disk area   F4 undo shift".into()
                } else if self.missing {
                    title("ONE TILE LOST   /   SIM", ["Next", "Lap", "Lens", "Undo"]);
                    let loss = g.loss() * 100.;
                    let amount = if loss > 0. && loss < 0.005 {
                        "<0.01%".to_string()
                    } else if loss < 100. && loss > 99.995 {
                        ">99.99%".to_string()
                    } else {
                        format!("{loss:.2}%")
                    };
                    v.headline = format!("{amount} missing");
                    v.detail = format!("Lost tile {}/{}    {f} mm", g.index + 1, g.count);
                    v.lines[2] = format!("{}  {}x{}", self.plan.subject(input), g.cols, g.rows);
                    v.lines[3] = "Fraction of disk area".into();
                    if loss > 0. {
                        g.shade_loss(&mut diagram);
                    }
                    v.lines[4] = if loss == 0. {
                        "Disk still covered"
                    } else if diagram.hatch.is_empty() {
                        "Gap below display scale"
                    } else {
                        "Hatching shows the gap"
                    }
                    .into();
                    v.lines[5] = "All other panels present".into();
                    v.status = "Arrows try another   F4 undo".into()
                }
                v.diagram = Some(diagram);
            }
            Review => {
                title("READ   /   SIM", ["Next", "Prev", "", "Back"]);
                if let Some(p) = plate {
                    let pages = note_pages(&p.annotation.text);
                    let page = self.page.min(pages);
                    v.headline = format!("#{}   {}/{}", p.short(), page + 1, pages + 1);
                    if page == 0 {
                        v.detail = "Frame history".into();
                        v.lines = vec![
                            format!("{}   {} mm", p.camera, f),
                            format!("{}   {margin}% edge", degrees),
                            format!("{:.1} px   {}", s.diameter_px, s.verdict),
                        ];
                        if let Some(id) = &p.parent {
                            v.lines.push(format!("Parent #{}", &id[..8]));
                            if let Some(q) = self.book.iter().find(|q| &q.id == id) {
                                v.lines.extend([
                                    format!(
                                        "Disk {:+.1} px",
                                        s.diameter_px - q.prediction.diameter_px
                                    ),
                                    format!(
                                        "Height {:+.2} points",
                                        s.height_pct - q.prediction.height_pct
                                    ),
                                    format!("Glass {:+.0} mm", s.focal_mm - q.prediction.focal_mm),
                                    format!(
                                        "Angle {:+} mdeg",
                                        i32::from(input.angle_mdeg) - i32::from(q.input.angle_mdeg)
                                    ),
                                ]);
                                if q.input.body != body {
                                    v.lines.push("Different sensor pitches".into())
                                }
                            } else {
                                v.lines.push("Parent unavailable".into())
                            }
                        } else {
                            v.lines.push("Original frame".into())
                        }
                        if let Some(c) = &p.measurement {
                            v.lines
                                .push(format!("Chord {} px  {:+.2}%", c.px, c.residual_pct))
                        }
                    } else {
                        v.detail = format!("Note   {page}/{pages}");
                        v.lines = if p.annotation.text.is_empty() {
                            vec!["No note".into()]
                        } else {
                            wrap(&p.annotation.text)
                                .into_iter()
                                .skip((page - 1) * 9)
                                .take(9)
                                .collect()
                        }
                    }
                    v.status = "F1 next page   F2 previous".into()
                } else {
                    v.headline = "Record unavailable".into();
                    v.detail = "F4 returns to Book".into()
                }
            }
            Book => {
                title(
                    "BOOK   /   SIM",
                    if plate.is_some() {
                        ["Open", "Next", "Read", "Back"]
                    } else {
                        ["", "", "", "Back"]
                    },
                );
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
                    "P plan   G drift   M tiles",
                    "J Lab   R reset frame",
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
        v.etch = self.engraving(&v);
        v
    }
}
