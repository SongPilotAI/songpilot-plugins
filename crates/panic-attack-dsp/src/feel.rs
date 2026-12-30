//! FEEL vs. SPECS human-language display formatters for Panic Attack.
//!
//! Zero hardware vendor or model trademarks appear in this module.

/// Display mode toggle shared across plugin parameters and UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DisplayMode {
    Feel = 0,
    Specs = 1,
}

impl DisplayMode {
    pub fn from_index(idx: u32) -> Self {
        if idx == 0 {
            Self::Feel
        } else {
            Self::Specs
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Feel => "FEEL",
            Self::Specs => "SPECS",
        }
    }
}

pub const RATIO_LABELS_FEEL: [&str; 8] = [
    "Fine",
    "Mild",
    "Uneasy",
    "Tense",
    "Stressed",
    "Frantic",
    "Spiraling",
    "FULL PANIC",
];

pub const RATIO_LABELS_SPECS: [&str; 8] = [
    "1:1",
    "2:1",
    "3:1",
    "4:1",
    "6:1",
    "10:1 Opto",
    "20:1",
    "NUKE",
];

pub fn format_ratio(idx: usize, mode: DisplayMode) -> &'static str {
    let i = idx.min(7);
    match mode {
        DisplayMode::Feel => RATIO_LABELS_FEEL[i],
        DisplayMode::Specs => RATIO_LABELS_SPECS[i],
    }
}

pub fn format_drive(val_0_10: f64, mode: DisplayMode) -> String {
    let v = val_0_10.clamp(0.0, 10.0);
    match mode {
        DisplayMode::Feel => {
            if v < 2.0 {
                "Whisper"
            } else if v < 4.0 {
                "Gentle"
            } else if v < 5.5 {
                "Steady"
            } else if v < 7.0 {
                "Driven"
            } else if v < 8.5 {
                "Pushed"
            } else {
                "Slammed"
            }
            .to_string()
        }
        DisplayMode::Specs => format!("{v:.1}"),
    }
}

pub fn format_output(val_0_10: f64, mode: DisplayMode) -> String {
    let v = val_0_10.clamp(0.0, 10.0);
    match mode {
        DisplayMode::Feel => {
            if v < 3.0 {
                "Tucked"
            } else if v < 5.2 {
                "Unity"
            } else if v < 7.0 {
                "Forward"
            } else if v < 8.5 {
                "Loud"
            } else {
                "Blazing"
            }
            .to_string()
        }
        DisplayMode::Specs => format!("{v:.1}"),
    }
}

pub fn format_attack(val_0_10: f64, mode: DisplayMode) -> String {
    let v = val_0_10.clamp(0.0, 10.0);
    match mode {
        DisplayMode::Feel => {
            if v < 1.5 {
                "Instant"
            } else if v < 3.5 {
                "Snap"
            } else if v < 6.0 {
                "Fast"
            } else if v < 8.2 {
                "Punch"
            } else {
                "Slow"
            }
            .to_string()
        }
        DisplayMode::Specs => format!("{v:.1}"),
    }
}

pub fn format_release(val_0_10: f64, mode: DisplayMode) -> String {
    let v = val_0_10.clamp(0.0, 10.0);
    match mode {
        DisplayMode::Feel => {
            if v < 1.5 {
                "Twitch"
            } else if v < 3.5 {
                "Quick"
            } else if v < 6.0 {
                "Natural"
            } else if v < 8.2 {
                "Smooth"
            } else {
                "Long"
            }
            .to_string()
        }
        DisplayMode::Specs => format!("{v:.1}"),
    }
}

pub fn format_dist_mode(idx: usize, mode: DisplayMode) -> &'static str {
    match (idx, mode) {
        (0, DisplayMode::Feel) => "Pure",
        (1, DisplayMode::Feel) => "Warm",
        (_, DisplayMode::Feel) => "Bite",
        (0, DisplayMode::Specs) => "Clean",
        (1, DisplayMode::Specs) => "Dist 2",
        (_, DisplayMode::Specs) => "Dist 3",
    }
}

pub fn format_toggle(on: bool, feel_on: &'static str, specs_on: &'static str, mode: DisplayMode) -> &'static str {
    if !on {
        return "Off";
    }
    match mode {
        DisplayMode::Feel => feel_on,
        DisplayMode::Specs => specs_on,
    }
}

pub fn format_mix(mix: f64, mode: DisplayMode) -> String {
    let pct = (mix.clamp(0.0, 1.0) * 100.0).round();
    match mode {
        DisplayMode::Feel => {
            if pct < 5.0 {
                "Dry".to_string()
            } else if pct < 40.0 {
                "Touch".to_string()
            } else if pct < 75.0 {
                "Blend".to_string()
            } else if pct < 98.0 {
                "Heavy".to_string()
            } else {
                "Full".to_string()
            }
        }
        DisplayMode::Specs => format!("{pct:.0}%"),
    }
}

pub fn format_bypass(bypassed: bool, _mode: DisplayMode) -> &'static str {
    if bypassed {
        "Bypassed"
    } else {
        "Active"
    }
}
