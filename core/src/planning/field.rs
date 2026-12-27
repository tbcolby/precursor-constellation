//! V1 mixed radix order is stable even if the UI order changes.
use super::*;
use crate::optics::Body;
const GLASS: [Glass; 6] = [
    Glass::Se8,
    Glass::Sigma600,
    Glass::Ef300,
    Glass::Sigma150,
    Glass::Efs55,
    Glass::Efs18,
];
const SIZES: [u32; 9] = [0, 30, 120, 600, 1200, 2700, 3600, 7200, 10800];
const LAPS: [u8; 4] = [15, 25, 35, 45];
fn digit(head: &str) -> u8 {
    let mut sum = 0;
    for (i, b) in head.bytes().enumerate() {
        let n = (b - b'0') * (1 + (i % 2) as u8);
        sum += n / 10 + n % 10;
    }
    (10 - sum % 10) % 10
}
impl Plan {
    pub fn field_code(&self, i: Input) -> Option<String> {
        if !i.valid() {
            return None;
        }
        let mut n = match i.body {
            Body::Canon2000D => 0usize,
            Body::SonyPreview => 1,
        };
        n = n * 17 + (i.angle_mdeg as usize - 480) / 5;
        n = n * 5 + i.margin_pct as usize / 5;
        n = n * 9 + SIZES.iter().position(|&v| v == ANGLES[self.angle])?;
        n = n * 6 + GLASS.iter().position(|&v| v == self.glass())?;
        n = n * 4 + LAPS.iter().position(|&v| v == OVERLAP[self.overlap])?;
        let s = format!("1{n:05}");
        Some(format!("{s}{}", digit(&s)))
    }
    pub fn from_field_code(code: &str) -> Option<(Input, Self)> {
        if code.len() != 7
            || !code.starts_with('1')
            || !code.bytes().all(|b| b.is_ascii_digit())
            || digit(&code[..6]) != code.as_bytes()[6] - b'0'
        {
            return None;
        }
        let mut n: usize = code[1..6].parse().ok()?;
        if n >= 36720 {
            return None;
        }
        let mut next = |base: usize| {
            let k = n % base;
            n /= base;
            k
        };
        let lap = LAPS[next(4)];
        let glass = GLASS[next(6)];
        let angle = SIZES[next(9)];
        let margin_pct = next(5) as u8 * 5;
        let angle_mdeg = 480 + next(17) as u16 * 5;
        let body = if next(2) == 0 {
            Body::Canon2000D
        } else {
            Body::SonyPreview
        };
        let i = Input {
            body,
            glass,
            angle_mdeg,
            margin_pct,
        };
        let p = Plan {
            angle: ANGLES.iter().position(|&v| v == angle)?,
            overlap: OVERLAP.iter().position(|&v| v == lap)?,
            ..Self::from_frame(i)
        };
        Some((i, p))
    }
}
