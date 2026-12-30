//! Dual FEEL / SPECS label formatter for Glue Factory.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum DisplayMode { #[default] Feel = 0, Specs = 1 }
impl DisplayMode {
    pub fn from_index(idx: u32) -> Self { if idx == 0 { Self::Feel } else { Self::Specs } }
    pub fn label(self) -> &'static str { match self { Self::Feel => "FEEL", Self::Specs => "SPECS" } }
}

pub const RATIO_VALS: [f64; 3] = [2.0, 4.0, 10.0];
pub const ATTACK_MS: [f64; 6] = [0.1, 0.3, 1.0, 3.0, 10.0, 30.0];
pub const RELEASE_MS: [f64; 5] = [100.0, 300.0, 600.0, 1200.0, -1.0];

pub fn format_bypass(b: bool, m: DisplayMode) -> &'static str {
    match (b, m) { (false, DisplayMode::Feel) => "Active", (true, DisplayMode::Feel) => "Bypassed", (false, DisplayMode::Specs) => "IN", (true, DisplayMode::Specs) => "BYP" }
}
pub fn format_threshold(db: f64, m: DisplayMode) -> String {
    match m {
        DisplayMode::Specs => format!("{db:+.1} dB"),
        DisplayMode::Feel => match db.round() as i32 {
            x if x <= -10 => "Clamp",
            x if x <= -5 => "Glue",
            x if x <= -1 => "Hug",
            0..=3 => "Kiss",
            x if x <= 8 => "Nudge",
            _ => "Asleep",
        }.to_string(),
    }
}
pub fn format_ratio(idx: u32, m: DisplayMode) -> String {
    let i = (idx as usize).min(2);
    match m {
        DisplayMode::Specs => ["2:1", "4:1", "10:1"][i].to_string(),
        DisplayMode::Feel => ["Gentle", "Classic", "Stubborn"][i].to_string(),
    }
}
pub fn format_attack(idx: u32, m: DisplayMode) -> String {
    let i = (idx as usize).min(5);
    match m {
        DisplayMode::Specs => { let ms = ATTACK_MS[i]; if ms < 1.0 { format!("{ms:.1} ms") } else { format!("{ms:.0} ms") } }
        DisplayMode::Feel => ["Grab", "Bite", "Snap", "Punch", "Knock", "Open"][i].to_string(),
    }
}
pub fn format_release(idx: u32, m: DisplayMode) -> String {
    let i = (idx as usize).min(4);
    match m {
        DisplayMode::Specs => ["0.1 s", "0.3 s", "0.6 s", "1.2 s", "Auto"][i].to_string(),
        DisplayMode::Feel => ["Tight", "Bounce", "Pocket", "Drag", "Auto"][i].to_string(),
    }
}
pub fn format_makeup(db: f64, m: DisplayMode) -> String {
    match m {
        DisplayMode::Specs => format!("{db:+.1} dB"),
        DisplayMode::Feel => match db.round() as i32 {
            x if x <= -1 => "Shy",
            0..=1 => "Unity",
            2..=5 => "Lift",
            6..=10 => "Loud",
            _ => "Hot",
        }.to_string(),
    }
}
pub fn format_sc_hpf(on: bool, m: DisplayMode) -> &'static str {
    match (on, m) { (false, DisplayMode::Specs) => "OFF", (true, DisplayMode::Specs) => "HPF IN", (false, DisplayMode::Feel) => "Full", (true, DisplayMode::Feel) => "Sub Free" }
}
pub fn format_mix(mix: f64, m: DisplayMode) -> String {
    let pct = (mix.clamp(0.0, 1.0) * 100.0).round();
    match m {
        DisplayMode::Specs => format!("{pct:.0}%"),
        DisplayMode::Feel => match pct as i32 { 0 => "Dry", 1..=35 => "Subtle", 36..=75 => "Blended", 76..=99 => "Heavy", _ => "Full Wet" }.to_string(),
    }
}
