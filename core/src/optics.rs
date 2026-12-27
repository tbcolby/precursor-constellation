use serde::{Deserialize, Serialize};
pub const MODEL: &str = "centered-moon-1";
pub const BODIES: [Body; 2] = [Body::Canon2000D, Body::SonyPreview];
pub const GLASS: [Glass; 6] = [
    Glass::Se8,
    Glass::Sigma600,
    Glass::Sigma150,
    Glass::Ef300,
    Glass::Efs55,
    Glass::Efs18,
];

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Body {
    #[default]
    Canon2000D,
    SonyPreview,
}
#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Glass {
    #[default]
    Se8,
    Sigma600,
    Sigma150,
    Ef300,
    Efs55,
    Efs18,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub body: Body,
    pub glass: Glass,
    pub angle_mdeg: u16,
    pub margin_pct: u8,
}
impl Default for Input {
    fn default() -> Self {
        Self {
            body: Body::Canon2000D,
            glass: Glass::Se8,
            angle_mdeg: 500,
            margin_pct: 0,
        }
    }
}
impl Body {
    pub fn profile(self) -> (&'static str, f64, f64, u32) {
        match self {
            Self::Canon2000D => ("Canon 2000D", 22.3, 14.9, 6000),
            Self::SonyPreview => ("A7R V PREVIEW", 35.7, 23.8, 9504),
        }
    }
}
impl Glass {
    pub fn train(self) -> (&'static str, u16) {
        match self {
            Self::Se8 => ("NexStar 8SE", 2032),
            Self::Sigma600 => ("Sigma", 600),
            Self::Sigma150 => ("Sigma", 150),
            Self::Ef300 => ("Canon EF", 300),
            Self::Efs55 => ("Canon EF-S", 55),
            Self::Efs18 => ("Canon EF-S", 18),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Solution {
    pub width_mm: f64,
    pub height_mm: f64,
    pub width_px: u32,
    pub focal_mm: f64,
    pub diameter_mm: f64,
    pub diameter_px: f64,
    pub height_pct: f64,
    pub limit_mm: f64,
    pub field_x_deg: f64,
    pub field_y_deg: f64,
    pub scale_arcsec_px: f64,
    pub clip_x: bool,
    pub clip_y: bool,
    pub verdict: String,
}
impl Solution {
    pub fn numbers(&self) -> [f64; 7] {
        [
            self.diameter_mm,
            self.diameter_px,
            self.height_pct,
            self.limit_mm,
            self.field_x_deg,
            self.field_y_deg,
            self.scale_arcsec_px,
        ]
    }
    pub fn headline(&self) -> String {
        let p = self.height_pct;
        if (p - 100.0).abs() < 0.005 && p != 100.0 {
            format!("{p:.6}%")
        } else {
            format!("{p:.2}%")
        }
    }
}
pub fn angle_factor(degrees: f64) -> Option<f64> {
    if !(degrees > 0. && degrees < 180.) {
        return None;
    }
    let q = 2. * libm::tan(degrees.to_radians() / 2.);
    (q > 0. && q.is_finite()).then_some(q)
}
pub fn solve(w: f64, h: f64, n: u32, f: f64, degrees: f64, m: f64) -> Option<Solution> {
    if n == 0 || !(0.0..0.5).contains(&m) || ![w, h, f].iter().all(|v| v.is_finite() && *v > 0.) {
        return None;
    }
    let q = angle_factor(degrees)?;
    let d = f * q;
    let limit = w.min(h) * (1. - 2. * m) / q;
    let clip_x = d > w;
    let clip_y = d > h;
    let verdict = match (clip_x, clip_y) {
        (true, true) => "Both axes clip",
        (true, false) => "Too wide",
        (false, true) => "Too tall",
        _ if d > w.min(h) * (1. - 2. * m) => "Margin lost",
        _ => "Fits",
    };
    let field = |v| 2. * libm::atan(v / (2. * f)).to_degrees();
    let r = Solution {
        width_mm: w,
        height_mm: h,
        width_px: n,
        focal_mm: f,
        diameter_mm: d,
        diameter_px: d * n as f64 / w,
        height_pct: 100. * d / h,
        limit_mm: limit,
        field_x_deg: field(w),
        field_y_deg: field(h),
        scale_arcsec_px: 206265. * w / (n as f64 * f),
        clip_x,
        clip_y,
        verdict: verdict.into(),
    };
    r.numbers()
        .iter()
        .all(|v| v.is_finite() && *v > 0.)
        .then_some(r)
}
impl Input {
    pub fn valid(self) -> bool {
        (480..=560).contains(&self.angle_mdeg)
            && self.angle_mdeg.is_multiple_of(5)
            && self.margin_pct <= 20
            && self.margin_pct.is_multiple_of(5)
    }
    pub fn predict(self) -> Option<Solution> {
        if !self.valid() {
            return None;
        }
        let (_, w, h, n) = self.body.profile();
        solve(
            w,
            h,
            n,
            self.glass.train().1.into(),
            self.angle_mdeg as f64 / 1000.,
            self.margin_pct as f64 / 100.,
        )
    }
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Evidence {
    Unknown,
    BothLimbsOriginal,
    Fixture,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Chord {
    pub method: String,
    pub evidence: Evidence,
    pub width_px: u32,
    pub px: u32,
    pub estimated_mm: f64,
    pub residual_pct: f64,
}
pub fn chord(i: Input, p: u32, evidence: Evidence) -> Option<Chord> {
    let r = i.predict()?;
    if p == 0 || p > r.width_px || evidence == Evidence::Unknown {
        return None;
    }
    let f =
        p as f64 * r.width_mm / (r.width_px as f64 * angle_factor(i.angle_mdeg as f64 / 1000.)?);
    Some(Chord {
        method: "central horizontal, both limbs, original width, known angle".into(),
        evidence,
        width_px: r.width_px,
        px: p,
        estimated_mm: f,
        residual_pct: 100. * (f / r.focal_mm - 1.),
    })
}
pub const EYE: [u16; 5] = [32, 17, 13, 8, 6];
pub fn visual(ep: u16, double: bool) -> Option<(f64, f64)> {
    if !EYE.contains(&ep) {
        return None;
    }
    let power = 2032. * if double { 2. } else { 1. } / ep as f64;
    Some((power, 203.2 / power))
}
