//! Dual FEEL / SPECS label formatter for Heavy Cream.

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

pub const LOW_FREQ_HZ: [f64; 6] = [20.0, 30.0, 60.0, 100.0, 140.0, 200.0];
pub const HIGH_FREQ_HZ: [f64; 6] = [10_000.0, 12_000.0, 16_000.0, 18_000.0, 20_000.0, 24_000.0];
pub const ATTACK_MS: [f64; 6] = [0.1, 0.3, 1.0, 3.0, 10.0, 30.0];
pub const RELEASE_MS: [f64; 5] = [100.0, 300.0, 600.0, 1200.0, -1.0]; // -1 = Auto
pub const RATIO_VALS: [f64; 4] = [1.5, 2.0, 4.0, 10.0];

pub fn format_bypass(bypass: bool, mode: DisplayMode) -> &'static str {
    match (bypass, mode) {
        (false, DisplayMode::Feel) => "Active",
        (true, DisplayMode::Feel) => "Bypassed",
        (false, DisplayMode::Specs) => "IN",
        (true, DisplayMode::Specs) => "BYP",
    }
}

pub fn format_eq_boost(step: f64, mode: DisplayMode) -> String {
    let s = step.round().clamp(0.0, 5.0) as i32;
    match mode {
        DisplayMode::Specs => format!("{s}/5"),
        DisplayMode::Feel => match s {
            0 => "Flat",
            1 => "Hint",
            2 => "Warm",
            3 => "Rich",
            4 => "Thick",
            _ => "Lush",
        }.to_string(),
    }
}

pub fn format_low_freq(idx: u32, mode: DisplayMode) -> String {
    let i = (idx as usize).min(5);
    match mode {
        DisplayMode::Specs => format!("{:.0} Hz", LOW_FREQ_HZ[i]),
        DisplayMode::Feel => ["Abyss", "Sub", "Chest", "Weight", "Body", "Punch"][i].to_string(),
    }
}

pub fn format_high_freq(idx: u32, mode: DisplayMode) -> String {
    let i = (idx as usize).min(5);
    match mode {
        DisplayMode::Specs => format!("{:.0} kHz", HIGH_FREQ_HZ[i] / 1000.0),
        DisplayMode::Feel => ["Shine", "Silk", "Air", "Breeze", "Halo", "Glass"][i].to_string(),
    }
}

pub fn format_threshold(thr_norm: f64, mode: DisplayMode) -> String {
    let t = thr_norm.clamp(0.0, 1.0);
    match mode {
        DisplayMode::Specs => format!("{:.1}", (1.0 - t) * 10.0),
        DisplayMode::Feel => match (t * 10.0).round() as i32 {
            0 => "Asleep",
            1..=3 => "Gentle",
            4..=5 => "Velvet",
            6..=7 => "Creamy",
            8..=9 => "Heavy",
            _ => "Whipped",
        }.to_string(),
    }
}

pub fn format_attack(idx: u32, mode: DisplayMode) -> String {
    let i = (idx as usize).min(5);
    match mode {
        DisplayMode::Specs => {
            let ms = ATTACK_MS[i];
            if ms < 1.0 { format!("{ms:.1} ms") } else { format!("{ms:.0} ms") }
        }
        DisplayMode::Feel => ["Grab", "Bite", "Snap", "Punch", "Knock", "Open"][i].to_string(),
    }
}

pub fn format_release(idx: u32, mode: DisplayMode) -> String {
    let i = (idx as usize).min(4);
    match mode {
        DisplayMode::Specs => match i {
            0 => "0.1 s",
            1 => "0.3 s",
            2 => "0.6 s",
            3 => "1.2 s",
            _ => "Auto",
        }.to_string(),
        DisplayMode::Feel => ["Tight", "Bounce", "Pocket", "Drag", "Auto"][i].to_string(),
    }
}

pub fn format_ratio(idx: u32, mode: DisplayMode) -> String {
    let i = (idx as usize).min(3);
    match mode {
        DisplayMode::Specs => match i {
            0 => "1.5:1",
            1 => "2:1",
            2 => "4:1",
            _ => "10:1",
        }.to_string(),
        DisplayMode::Feel => ["Kiss", "Glue", "Firm", "Clamp"][i].to_string(),
    }
}

pub fn format_sc_hpf(idx: u32, mode: DisplayMode) -> &'static str {
    let i = (idx as usize).min(2);
    match (i, mode) {
        (0, DisplayMode::Specs) => "60 Hz",
        (1, DisplayMode::Specs) => "120 Hz",
        (_, DisplayMode::Specs) => "FULL",
        (0, DisplayMode::Feel) => "Sub Free",
        (1, DisplayMode::Feel) => "Tight",
        (_, DisplayMode::Feel) => "Full",
    }
}

pub fn format_order(eq_first: bool, mode: DisplayMode) -> &'static str {
    match (eq_first, mode) {
        (false, DisplayMode::Specs) => "COMP->EQ",
        (true, DisplayMode::Specs) => "EQ->COMP",
        (false, DisplayMode::Feel) => "Polish",
        (true, DisplayMode::Feel) => "Shape",
    }
}

pub fn format_output(out_val: f64, mode: DisplayMode) -> String {
    let v = out_val.clamp(0.0, 10.0);
    match mode {
        DisplayMode::Specs => format!("{v:.1}"),
        DisplayMode::Feel => match v.round() as i32 {
            0..=3 => "Shy",
            4..=5 => "Unity",
            6..=7 => "Lift",
            8..=9 => "Rich",
            _ => "Hot",
        }.to_string(),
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
            76..=99 => "Rich",
            _ => "Full Wet",
        }.to_string(),
    }
}
