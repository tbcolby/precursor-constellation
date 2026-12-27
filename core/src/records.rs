//! A plate is one immutable prediction. The attached annotation is a separate
//! fact. A revision is always a new plate, even when wall time is unavailable.
use crate::optics::*;
use serde::{Deserialize, Serialize};
pub const MAX_RECORD: usize = 4096;
pub const MAX_NOTE: usize = 320;
pub const MAX_BOOK: usize = 48;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Annotation {
    pub id: String,
    pub parent: String,
    pub revision: u8,
    pub text: String,
    pub utc_ms: Option<u64>,
    pub clock: String,
    pub uncertainty_ms: Option<u32>,
    pub capture: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plate {
    pub version: u8,
    pub id: String,
    pub parent: Option<String>,
    pub model: String,
    pub profile_revision: u8,
    pub target: String,
    pub source: String,
    pub assumptions: String,
    pub train: String,
    pub camera: String,
    pub input: Input,
    pub prediction: Solution,
    pub measurement: Option<Chord>,
    pub annotation: Annotation,
}
pub fn good_id(id: &str) -> bool {
    id.len() == 24
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
impl Plate {
    pub fn new(
        id: String,
        parent: Option<String>,
        i: Input,
        measurement: Option<Chord>,
        text: String,
        time: Option<u64>,
    ) -> Option<Self> {
        if !good_id(&id)
            || text.len() > MAX_NOTE
            || parent.as_ref().is_some_and(|s| !good_id(s) || s == &id)
            || time.is_some_and(|t| t > 32503680000000)
        {
            return None;
        }
        if let Some(c) = &measurement {
            if chord(i, c.px, c.evidence).as_ref() != Some(c) {
                return None;
            }
        }
        let prediction = i.predict()?;
        let annotation = Annotation {
            id: format!("note-{id}"),
            parent: id.clone(),
            revision: 1,
            text,
            utc_ms: time,
            clock: if time.is_some() {
                "host UTC, unverified"
            } else {
                "unknown"
            }
            .into(),
            uncertainty_ms: None,
            capture: None,
        };
        Some(Self {
            version: 1,
            id,
            parent,
            model: MODEL.into(),
            profile_revision: 1,
            target: "Moon".into(),
            source: "SIM / framing scenario".into(),
            assumptions:
                "Nominal, centered landscape. Margin on each edge. Assumed angle. No device.".into(),
            train: i.glass.train().0.into(),
            camera: i.body.profile().0.into(),
            input: i,
            prediction,
            measurement,
            annotation,
        })
    }
    pub fn checked(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_RECORD {
            return None;
        }
        let p = serde_json::from_slice::<Self>(bytes).ok()?;
        let expected = Self::new(
            p.id.clone(),
            p.parent.clone(),
            p.input,
            p.measurement.clone(),
            p.annotation.text.clone(),
            p.annotation.utc_ms,
        )?;
        (p == expected).then_some(p)
    }
    pub fn short(&self) -> &str {
        self.id.get(..8).unwrap_or("?")
    }
}
