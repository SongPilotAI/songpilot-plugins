//! Dual FEEL / SPECS label formatter for Blue Collar.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum DisplayMode { #[default] Feel = 0, Specs = 1 }
impl DisplayMode {
    pub fn from_index(idx: u32) -> Self { if idx == 0 { Self::Feel } else { Self::Specs } }
    pub fn label(self) -> &'static str { match self { Self::Feel => "FEEL", Self::Specs => "SPECS" } }
}

pub fn format_bypass(b: bool, m: DisplayMode) -> &'static str {
    match (b, m) { (false, DisplayMode::Feel) => "Active", (true, DisplayMode::Feel) => "Bypassed", (false, DisplayMode::Specs) => "IN", (true, DisplayMode::Specs) => "BYP" }
}
pub fn format_gain(v: f64, m: DisplayMode) -> String {
    match m {
        DisplayMode::Specs => format!("{v:.0}"),
        DisplayMode::Feel => match v.round() as i32 { 0..=15 => "Whisper", 16..=32 => "Polite", 33..=48 => "Level", 49..=64 => "Forward", 65..=80 => "Loud", _ => "Hot" }.to_string(),
    }
}
pub fn format_pr(v: f64, m: DisplayMode) -> String {
    match m {
        DisplayMode::Specs => format!("{v:.0}"),
        DisplayMode::Feel => match v.round() as i32 { 0..=5 => "Idle", 6..=24 => "Kiss", 25..=44 => "Hug", 45..=62 => "Smooth", 63..=80 => "Heavy", _ => "Locked" }.to_string(),
    }
}
pub fn format_mode(limit: bool, m: DisplayMode) -> &'static str {
    match (limit, m) { (false, DisplayMode::Specs) => "COMP", (true, DisplayMode::Specs) => "LIMIT", (false, DisplayMode::Feel) => "Smooth", (true, DisplayMode::Feel) => "Firm" }
}
pub fn format_mix(mix: f64, m: DisplayMode) -> String {
    let pct = (mix.clamp(0.0, 1.0) * 100.0).round();
    match m { DisplayMode::Specs => format!("{pct:.0}%"), DisplayMode::Feel => match pct as i32 { 0 => "Dry", 1..=35 => "Subtle", 36..=75 => "Blended", 76..=99 => "Heavy", _ => "Full Opto" }.to_string() }
}
