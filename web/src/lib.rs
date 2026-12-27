//! One instance per device. Host supplies a bounded request and copies the reply
//! before the next call. The module imports no clock, filesystem or network.
use constellation_core::{night::Night, optics::Input, records::*, *};
use serde_json::{json, Value};
use std::cell::RefCell;

const MAX: usize = 524288;
#[derive(Default)]
struct Device {
    app: App,
    pending: Option<Effect>,
}
thread_local! {
    static DEVICE: RefCell<Device> = RefCell::default();
    static REQUEST: RefCell<Vec<u8>> = RefCell::new(vec![0; MAX]);
    static RESPONSE: RefCell<Vec<u8>> = const {RefCell::new(Vec::new())};
}
#[no_mangle]
pub extern "C" fn input() -> *mut u8 {
    REQUEST.with(|b| b.borrow_mut().as_mut_ptr())
}
#[no_mangle]
pub extern "C" fn out() -> *const u8 {
    RESPONSE.with(|b| b.borrow().as_ptr())
}
#[no_mangle]
pub extern "C" fn call(len: usize) -> usize {
    let request: Option<Value> =
        REQUEST.with(|b| serde_json::from_slice(b.borrow().get(..len)?).ok());
    let response = DEVICE.with(|d| request.and_then(|r| d.borrow_mut().act(r)));
    RESPONSE.with(|b| {
        let mut bytes = b.borrow_mut();
        bytes.clear();
        serde_json::to_writer(&mut *bytes, &response).unwrap();
        bytes.len()
    })
}
fn book(v: &Value) -> Option<Vec<Plate>> {
    let mut rows = Vec::new();
    for row in v.as_array()? {
        let p = Plate::checked(row[1].as_str()?.as_bytes())?;
        if p.id != row[0].as_str()?
            || rows.len() >= MAX_BOOK
            || rows.iter().any(|r: &Plate| r.id == p.id)
        {
            return None;
        }
        rows.push(p)
    }
    rows.sort_by_key(|p| p.annotation.utc_ms);
    Some(rows)
}
impl Device {
    fn act(&mut self, r: Value) -> Option<Value> {
        let op = r["op"].as_str()?;
        let a = &mut self.app;
        if a.busy && !matches!(op, "commit" | "fail") {
            return None;
        }
        let mut result = json!({});
        match op {
            "checkStudy" | "resumeStudy" if a.view == View::Lab => {
                let mut lab = study::Study::replay(r["text"].as_str()?.as_bytes())?;
                if op == "checkStudy" {
                    return Some(json!(lab.study()?));
                }
                lab.goto(6);
                a.lab = lab;
            }
            "study" if a.view == View::Lab => return Some(json!(a.lab.study()?)),
            "layout" if a.view == View::Mosaic && !a.missing && a.offset_y.is_none() => {
                // Export the complete traversal starting at tile one. This path
                // borrows no field-book contents and cannot advance the UI.
                let mut p = a.plan.clone();
                let i = a.input;
                let grid = p.grid(i);
                let mut panels = Vec::with_capacity(grid.count);
                for _ in 0..grid.count {
                    let g = p.grid(i);
                    panels.push(json!({
                        "tile": g.index + 1, "column": g.col + 1, "row": g.row + 1,
                        "x_px": g.center_x, "y_px": g.center_y,
                    }));
                    p.step(i, 1);
                }
                panels.rotate_right(grid.index);
                return Some(json!({
                    "schema": "constellation.mosaic.v1", "source": "simulated",
                    "coordinates": "Image pixels from disk center. Right +X, down +Y.",
                    "assumptions": "Square pixels, centered disk, unrotated grid, no sky projection.",
                    "body": i.body, "camera": i.body.profile().0, "glass": p.glass(),
                    "focal_mm": p.glass().train().1, "subject": p.subject(i),
                    "angle_deg": p.angle(i), "diameter_px": grid.diameter,
                    "margin_pct_each_edge": i.margin_pct, "overlap_pct_usable": grid.overlap_pct,
                    "columns": grid.cols, "rows": grid.rows,
                    "usable_width_px": grid.width, "usable_height_px": grid.height,
                    "panels": panels
                }));
            }
            "predict" => {
                let i: Input = serde_json::from_value(r["input"].clone()).ok()?;
                return Some(json!(i.predict()?));
            }
            "load" => {
                let rows = book(&r["rows"])?;
                let n = if r["night"].is_null() {
                    None
                } else {
                    Some(Night::checked(r["night"].as_str()?.as_bytes())?)
                };
                a.load(rows, n);
                a.status.clear();
            }
            "lock" => {
                a.blocked = true;
                a.fail("Check storage. Retry in Book")
            }
            "demo" => {
                if !a.demo(r["id"].as_str()?) {
                    return None;
                }
            }
            "init" => (),
            "edit" => {
                a.open(View::Frame);
                a.row = r["row"].as_u64()?.min(3) as usize;
                a.edit(if r["left"] == true { -1 } else { 1 });
                a.status.clear()
            }
            "open" => a.open(match r["view"].as_str()? {
                "math" => View::Math,
                "keep" => View::Keep,
                "test" => View::Test,
                "compare" => View::Compare,
                "visual" => View::Visual,
                "link" => View::Link,
                "help" => View::Help,
                "book" => View::Book,
                "plan" => View::Plan,
                "drift" => View::Drift,
                "mosaic" => View::Mosaic,
                "lab" => View::Lab,
                "frame" => View::Frame,
                _ => return None,
            }),
            "text" => {
                if !a.replace_text(r["text"].as_str()?) {
                    return None;
                }
            }
            "key" => {
                let mut cs = r["key"].as_str()?.chars();
                let c = cs.next()?;
                if cs.next().is_some() {
                    return None;
                }
                if let Some(e) = a.key(c, r["id"].as_str().unwrap_or_default(), r["time"].as_u64())
                {
                    match &e {
                        Effect::Leave => {
                            result["leave"] = json!(true);
                        }
                        Effect::Write(p) => {
                            result["record"] = json!(serde_json::to_string(p).ok()?);
                            result["id"] = json!(p.id);
                            self.pending = Some(e)
                        }
                        Effect::Trace(n) => {
                            result["record"] = json!(serde_json::to_string(n).ok()?);
                            result["id"] = json!("night");
                            self.pending = Some(e)
                        }
                    }
                }
            }
            "commit" => a.done(self.pending.take()?),
            "fail" => {
                self.pending.take()?;
                a.fail("Write failed. Retry")
            }
            _ => return None,
        }
        if a.view == View::Book {
            if let Some(p) = a.book.get(a.selected) {
                result["plate"] = json!(serde_json::to_string(p).ok()?)
            }
        }
        if a.view == View::Link {
            result["night"] = json!(a.night)
        }
        if a.view == View::Mosaic {
            result["missing"] = json!(a.missing);
            result["offset_y"] = json!(a.offset_y);
        }
        result["scene"] = json!(a.scene());
        Some(result)
    }
}

/// Read-only, stable view of the same 128 by 128 nibble atlas as the handheld.
#[no_mangle]
pub extern "C" fn surface() -> *const u8 {
    constellation_core::surface::SURFACE.as_ptr()
}
