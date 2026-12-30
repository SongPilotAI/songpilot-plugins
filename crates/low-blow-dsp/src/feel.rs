//! Dual FEEL / SPECS label formatter for Low Blow.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum DisplayMode { #[default] Feel = 0, Specs = 1 }
impl DisplayMode {
    pub fn from_index(idx: u32) -> Self { if idx == 0 { Self::Feel } else { Self::Specs } }
    pub fn label(self) -> &'static str { match self { Self::Feel => "FEEL", Self::Specs => "SPECS" } }
}

pub const LOW_FREQ_HZ: [f64; 7] = [20.0, 30.0, 60.0, 100.0, 200.0, 400.0, 800.0];
pub const HIGH_BOOST_HZ: [f64; 7] = [3_000.0, 4_000.0, 5_000.0, 8_000.0, 10_000.0, 12_000.0, 16_000.0];
pub const HIGH_CUT_HZ: [f64; 5] = [3_000.0, 4_000.0, 5_000.0, 10_000.0, 20_000.0];

pub fn format_bypass(b: bool, m: DisplayMode) -> &'static str {
    match (b, m) { (false, DisplayMode::Feel) => "Active", (true, DisplayMode::Feel) => "Bypassed", (false, DisplayMode::Specs) => "IN", (true, DisplayMode::Specs) => "BYP" }
}
pub fn format_ten(v: f64, m: DisplayMode, labels: [&'static str; 5]) -> String {
    match m {
        DisplayMode::Specs => format!("{v:.1}"),
        DisplayMode::Feel => match v.round() as i32 { 0 => labels[0], 1..=3 => labels[1], 4..=6 => labels[2], 7..=8 => labels[3], _ => labels[4] }.to_string(),
    }
}
pub fn format_hz(hz: f64, m: DisplayMode, feels: &[&'static str], idx: usize) -> String {
    let i = idx.min(feels.len() - 1);
    match m {
        DisplayMode::Specs => if hz >= 1000.0 { format!("{:.0} kHz", hz / 1000.0) } else { format!("{hz:.0} Hz") },
        DisplayMode::Feel => feels[i].to_string(),
    }
}
pub fn format_mix(mix: f64, m: DisplayMode) -> String {
    let pct = (mix.clamp(0.0, 1.0) * 100.0).round();
    match m { DisplayMode::Specs => format!("{pct:.0}%"), DisplayMode::Feel => match pct as i32 { 0 => "Dry", 1..=35 => "Subtle", 36..=75 => "Blended", 76..=99 => "Heavy", _ => "Full Wet" }.to_string() }
}
