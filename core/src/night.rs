//! Tiny file-driven rehearsal. No sockets, equipment or outgoing command type.
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CopyState {
    Unknown,
    Missing,
    Pending,
    Failed,
    Verified,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Night {
    pub version: u8,
    pub session: String,
    pub source: String,
    pub replica: String,
    pub epoch: u32,
    pub sequence: u32,
    pub captured: u16,
    pub verified: u16,
    pub stale: bool,
    pub note: Option<String>,
    pub note_id: Option<String>,
    pub note_utc_ms: Option<u64>,
    pub note_uncertainty_ms: Option<u32>,
    pub revision: u8,
    pub accepted: bool,
    pub last_tick: Option<u64>,
    pub clock: String,
    pub failed: u16,
    pub missing: u16,
}
const FIRST: u16 = 0x7f;
const ALL: u16 = 0xfff;
const EIGHT: u16 = 1 << 7;
impl Default for Night {
    fn default() -> Self {
        Self {
            version: 1,
            session: "sample-night".into(),
            source: "SIM".into(),
            replica: "archive-A".into(),
            epoch: 1,
            sequence: 1,
            captured: FIRST,
            verified: FIRST,
            stale: false,
            note: None,
            note_id: None,
            note_utc_ms: None,
            note_uncertainty_ms: None,
            revision: 0,
            accepted: false,
            last_tick: None,
            clock: "unknown".into(),
            failed: 0,
            missing: 0,
        }
    }
}
impl Night {
    pub fn counts(&self) -> (u32, u32, u8, bool) {
        (
            self.captured.count_ones(),
            self.verified.count_ones(),
            u8::from(self.note.is_some()),
            self.stale,
        )
    }
    pub fn status(&self, id: u8) -> CopyState {
        if !(1..=12).contains(&id) {
            return CopyState::Unknown;
        }
        let bit = 1 << (id - 1);
        if self.captured & bit == 0 {
            CopyState::Unknown
        } else if self.verified & bit != 0 {
            CopyState::Verified
        } else if self.failed & bit != 0 {
            CopyState::Failed
        } else if self.missing & bit != 0 {
            CopyState::Missing
        } else {
            CopyState::Pending
        }
    }
    pub fn cut(&mut self) {
        if self.sequence < 3 {
            self.stale = true;
            self.sequence = 2;
        }
    }
    pub fn annotate(&mut self, id: &str, text: &str) -> bool {
        if id != "note-1" || text.is_empty() || text.len() > 320 {
            return false;
        }
        if let Some(t) = &self.note {
            return t == text;
        }
        self.note = Some(text.into());
        self.note_id = Some(id.into());
        self.revision = 1;
        true
    }
    pub fn acknowledge(&mut self, id: &str, revision: u8, durable: bool) -> bool {
        if self.stale || id != "note-1" || revision != 1 || self.note.is_none() || !durable {
            return false;
        }
        self.accepted = true;
        true
    }
    pub fn snapshot(&mut self, epoch: u32, seq: u32, captured: u16, verified: u16) -> bool {
        if epoch != self.epoch
            || captured & !ALL != 0
            || verified & !captured != 0
            || seq < self.sequence
        {
            return false;
        }
        if seq == self.sequence {
            return self.captured == captured && self.verified == verified;
        }
        if seq != 3 || captured != ALL || verified != ALL ^ EIGHT {
            return false;
        }
        self.captured = captured;
        self.verified = verified;
        self.sequence = seq;
        self.stale = false;
        self.failed = 0;
        self.missing = 0;
        true
    }
    pub fn reconnect(&mut self) {
        self.snapshot(self.epoch, 3, ALL, ALL ^ EIGHT);
    }
    pub fn receipt(&mut self, epoch: u32, seq: u32, id: &str) -> bool {
        if id != "sim-08" || epoch != self.epoch || seq != 4 || self.sequence < 3 || self.stale {
            return false;
        }
        self.verified |= EIGHT;
        self.failed &= !EIGHT;
        self.missing &= !EIGHT;
        self.sequence = seq;
        true
    }
    pub fn checked(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > 2048 {
            return None;
        }
        let n: Self = serde_json::from_slice(bytes).ok()?;
        let mut expected = Self::default();
        if n.sequence >= 2 {
            expected.cut()
        }
        if let Some(t) = &n.note {
            expected.annotate("note-1", t);
            if n.note_utc_ms.is_some_and(|time| time > 32503680000000) {
                return None;
            }
            expected.note_utc_ms = n.note_utc_ms;
        }
        if n.sequence >= 3 {
            expected.reconnect()
        }
        if n.sequence >= 4 {
            expected.receipt(1, 4, "sim-08");
        }
        if n.accepted {
            expected.acknowledge("note-1", 1, true);
        }
        if n.last_tick.is_some() || n.clock != "unknown" {
            return None;
        }
        (expected == n).then_some(n)
    }
}
