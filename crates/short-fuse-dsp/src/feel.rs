//! Dual FEEL / SPECS label formatter for Short Fuse.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum DisplayMode { #[default] Feel = 0, Specs = 1 }
impl DisplayMode {
    pub fn from_index(idx: u32) -> Self { if idx == 0 { Self::Feel } else { Self::Specs } }
    pub fn label(self) -> &'static str { match self { Self::Feel => "FEEL", Self::Specs => "SPECS" } }
}

pub const RATIO_LABELS_SPEC: [&str; 6] = ["1:1", "4:1", "8:1", "12:1", "20:1", "ALL"];
pub const RATIO_LABELS_FEEL: [&str; 6] = ["Coast", "Firm", "Bite", "Crush", "Brick", "DETONATE"];

pub fn format_bypass(b: bool, m: DisplayMode) -> &'static str {
    match (b, m) { (false, DisplayMode::Feel) => "Active", (true, DisplayMode::Feel) => "Bypassed", (false, DisplayMode::Specs) => "IN", (true, DisplayMode::Specs) => "BYP" }
}
pub fn format_input(v: f64, m: DisplayMode) -> String {
    match m {
        DisplayMode::Specs => format!("{v:.1}"),
        DisplayMode::Feel => match v.round() as i32 { 0..=2 => "Polite", 3..=4 => "Warm", 5..=6 => "Firm", 7..=8 => "Hot", _ => "Reckless" }.to_string(),
    }
}
pub fn format_output(v: f64, m: DisplayMode) -> String {
    match m {
        DisplayMode::Specs => format!("{v:.1}"),
        DisplayMode::Feel => match v.round() as i32 { 0..=2 => "Quiet", 3..=4 => "Level", 5..=6 => "Forward", 7..=8 => "Loud", _ => "Blasted" }.to_string(),
    }
}
pub fn format_attack(v: f64, m: DisplayMode) -> String {
    match m {
        DisplayMode::Specs => format!("{v:.1}"),
        DisplayMode::Feel => match v.round() as i32 { 1..=2 => "Loose", 3..=4 => "Snap", 5..=6 => "Sharp", _ => "Instant" }.to_string(),
    }
}
pub fn format_release(v: f64, m: DisplayMode) -> String {
    match m {
        DisplayMode::Specs => format!("{v:.1}"),
        DisplayMode::Feel => match v.round() as i32 { 1..=2 => "Hold", 3..=5 => "Breathe", 6..=7 => "Pump", _ => "Whip" }.to_string(),
    }
}
pub fn format_ratio(idx: u32, m: DisplayMode) -> String {
    let i = (idx as usize).min(5);
    match m { DisplayMode::Specs => RATIO_LABELS_SPEC[i].to_string(), DisplayMode::Feel => RATIO_LABELS_FEEL[i].to_string() }
}
pub fn format_link(link: bool, m: DisplayMode) -> &'static str {
    match (link, m) { (true, _) => "Stereo", (false, _) => "Dual" }
}
pub fn format_mix(mix: f64, m: DisplayMode) -> String {
    let pct = (mix.clamp(0.0, 1.0) * 100.0).round();
    match m {
        DisplayMode::Specs => format!("{pct:.0}%"),
        DisplayMode::Feel => match pct as i32 { 0 => "Dry", 1..=35 => "Subtle", 36..=75 => "Blended", 76..=99 => "Heavy", _ => "Full FET" }.to_string(),
    }
}
