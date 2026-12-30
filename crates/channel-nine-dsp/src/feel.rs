//! Dual FEEL / SPECS label formatter for Channel Nine.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum DisplayMode { #[default] Feel = 0, Specs = 1 }
impl DisplayMode {
    pub fn from_index(idx: u32) -> Self { if idx == 0 { Self::Feel } else { Self::Specs } }
    pub fn label(self) -> &'static str { match self { Self::Feel => "FEEL", Self::Specs => "SPECS" } }
}

pub const MID_FREQ_HZ: [f64; 6] = [0.0, 7_000.0, 5_000.0, 3_500.0, 2_500.0, 1_750.0];

pub fn format_bypass(b: bool, m: DisplayMode) -> &'static str {
    match (b, m) { (false, DisplayMode::Feel) => "Active", (true, DisplayMode::Feel) => "Bypassed", (false, DisplayMode::Specs) => "IN", (true, DisplayMode::Specs) => "BYP" }
}
pub fn format_input(idx: u32, m: DisplayMode) -> &'static str {
    match (idx.min(2), m) { (0, DisplayMode::Specs) => "0 dB", (1, DisplayMode::Specs) => "+10 dB", (_, DisplayMode::Specs) => "+20 dB", (0, DisplayMode::Feel) => "Line", (1, DisplayMode::Feel) => "Warm", (_, DisplayMode::Feel) => "Drive" }
}
pub fn format_shelf(db: f64, m: DisplayMode, neg: [&'static str; 2], pos: [&'static str; 2]) -> String {
    match m {
        DisplayMode::Specs => format!("{db:+.1} dB"),
        DisplayMode::Feel => match db.round() as i32 { x if x <= -8 => neg[0], x if x <= -1 => neg[1], 0 => "Flat", x if x <= 7 => pos[0], _ => pos[1] }.to_string(),
    }
}
pub fn format_mid_freq(idx: u32, m: DisplayMode) -> String {
    let i = (idx as usize).min(5);
    match m {
        DisplayMode::Specs => if i == 0 { "OFF".into() } else { format!("{:.2} kHz", MID_FREQ_HZ[i] / 1000.0) },
        DisplayMode::Feel => ["Off", "Air", "Crisp", "Edge", "Bite", "Bark"][i].to_string(),
    }
}
pub fn format_mix(mix: f64, m: DisplayMode) -> String {
    let pct = (mix.clamp(0.0, 1.0) * 100.0).round();
    match m { DisplayMode::Specs => format!("{pct:.0}%"), DisplayMode::Feel => match pct as i32 { 0 => "Dry", 1..=35 => "Subtle", 36..=75 => "Blended", 76..=99 => "Heavy", _ => "Full Wet" }.to_string() }
}
