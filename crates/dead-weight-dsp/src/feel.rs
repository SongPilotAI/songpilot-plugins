//! Dual FEEL / SPECS label formatter for Dead Weight.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum DisplayMode {
    #[default]
    Feel = 0,
    Specs = 1,
}

impl DisplayMode {
    pub fn from_index(idx: u32) -> Self {
        if idx == 0 { Self::Feel } else { Self::Specs }
    }
    pub fn label(self) -> &'static str {
        match self { Self::Feel => "FEEL", Self::Specs => "SPECS" }
    }
}

pub const MID_FREQ_HZ: [f64; 6] = [700.0, 1_000.0, 1_500.0, 2_300.0, 3_500.0, 5_600.0];

pub fn format_bypass(bypass: bool, mode: DisplayMode) -> &'static str {
    match (bypass, mode) {
        (false, DisplayMode::Feel) => "Active",
        (true, DisplayMode::Feel) => "Bypassed",
        (false, DisplayMode::Specs) => "IN",
        (true, DisplayMode::Specs) => "BYP",
    }
}

pub fn format_low(db: f64, mode: DisplayMode) -> String {
    match mode {
        DisplayMode::Specs => format!("{db:+.0} dB"),
        DisplayMode::Feel => match db.round() as i32 {
            x if x <= -12 => "Hollow",
            x if x <= -6 => "Thin",
            x if x <= -1 => "Trim",
            0 => "Flat",
            x if x <= 3 => "Warm",
            x if x <= 6 => "Thick",
            x if x <= 12 => "Heavy",
            _ => "Massive",
        }.to_string(),
    }
}

pub fn format_mid_gain(db: f64, mode: DisplayMode) -> String {
    match mode {
        DisplayMode::Specs => format!("{db:+.0} dB"),
        DisplayMode::Feel => match db.round() as i32 {
            x if x <= -6 => "Scoop",
            x if x <= -1 => "Dip",
            0 => "Flat",
            x if x <= 2 => "Push",
            x if x <= 6 => "Bite",
            _ => "Roar",
        }.to_string(),
    }
}

pub fn format_mid_freq(idx: u32, mode: DisplayMode) -> String {
    let i = (idx as usize).min(5);
    match mode {
        DisplayMode::Specs => {
            let hz = MID_FREQ_HZ[i];
            if hz >= 1_000.0 { format!("{:.1} kHz", hz / 1_000.0) } else { format!("{hz:.0} Hz") }
        }
        DisplayMode::Feel => match i {
            0 => "Honk",
            1 => "Nasal",
            2 => "Forward",
            3 => "Snap",
            4 => "Edge",
            _ => "Air",
        }.to_string(),
    }
}

pub fn format_high(db: f64, mode: DisplayMode) -> String {
    match mode {
        DisplayMode::Specs => format!("{db:+.0} dB"),
        DisplayMode::Feel => match db.round() as i32 {
            x if x <= -12 => "Dark",
            x if x <= -3 => "Soft",
            0 => "Flat",
            x if x <= 3 => "Open",
            x if x <= 6 => "Crisp",
            x if x <= 12 => "Silk",
            _ => "Glass",
        }.to_string(),
    }
}

pub fn format_toggle(on: bool, on_feel: &'static str, off_feel: &'static str, on_spec: &'static str, off_spec: &'static str, mode: DisplayMode) -> &'static str {
    match (on, mode) {
        (true, DisplayMode::Feel) => on_feel,
        (false, DisplayMode::Feel) => off_feel,
        (true, DisplayMode::Specs) => on_spec,
        (false, DisplayMode::Specs) => off_spec,
    }
}

pub fn format_mix(mix: f64, mode: DisplayMode) -> String {
    let pct = (mix.clamp(0.0, 1.0) * 100.0).round();
    match mode {
        DisplayMode::Specs => format!("{pct:.0}%"),
        DisplayMode::Feel => match pct as i32 {
            0 => "Dry",
            1..=35 => "Subtle",
            36..=75 => "Blended",
            76..=99 => "Heavy",
            _ => "Full Wet",
        }.to_string(),
    }
}
