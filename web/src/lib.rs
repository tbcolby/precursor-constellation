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
        result["scene"] = json!(a.scene());
        Some(result)
    }
}
