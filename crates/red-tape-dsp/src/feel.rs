//! FEEL vs. SPECS human-language display formatters for Red Tape.
//!
//! Zero hardware vendor or model trademarks appear in this module.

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

pub fn format_gain(db: f64, mode: DisplayMode) -> String {
    let v = db.clamp(-20.0, 20.0);
    match mode {
        DisplayMode::Feel => {
            if v < -8.0 {
                "Clean"
            } else if v < 0.0 {
                "Warm"
            } else if v < 8.0 {
                "Thick"
            } else if v < 14.5 {
                "Saturated"
            } else {
                "Melted"
            }
            .to_string()
        }
        DisplayMode::Specs => format!("{v:+.1} dB"),
    }
}

pub fn format_bias(db: f64, mode: DisplayMode) -> String {
    let v = db.clamp(-4.0, 6.0);
    match mode {
        DisplayMode::Feel => {
            if v < -2.4 {
                "Gritty"
            } else if v < -0.7 {
                "Starved"
            } else if v < 1.1 {
                "Balanced"
            } else if v < 3.6 {
                "Silky"
            } else {
                "Glossy"
            }
            .to_string()
        }
        DisplayMode::Specs => format!("{v:+.1} dB"),
    }
}

pub fn format_hf(db: f64, mode: DisplayMode) -> String {
    let v = db.clamp(0.0, 8.0);
    match mode {
        DisplayMode::Feel => {
            if v < 1.5 {
                "Dark"
            } else if v < 3.2 {
                "Vintage"
            } else if v < 5.0 {
                "Open"
            } else if v < 6.6 {
                "Crisp"
            } else {
                "Airy"
            }
            .to_string()
        }
        DisplayMode::Specs => format!("{v:+.1} dB"),
    }
}

pub fn format_output(db: f64, mode: DisplayMode) -> String {
    let v = db.clamp(0.0, 16.0);
    match mode {
        DisplayMode::Feel => {
            if v < 4.5 {
                "Quiet"
            } else if v < 9.5 {
                "Unity"
            } else if v < 13.0 {
                "Forward"
            } else {
                "Hot"
            }
            .to_string()
        }
        DisplayMode::Specs => format!("{v:+.1} dB"),
    }
}

pub fn format_mix(mix: f64, mode: DisplayMode) -> String {
    let pct = (mix.clamp(0.0, 1.0) * 100.0).round();
    match mode {
        DisplayMode::Feel => {
            if pct < 5.0 {
                "Dry".into()
            } else if pct < 40.0 {
                "Hint".into()
            } else if pct < 75.0 {
                "Blend".into()
            } else if pct < 98.0 {
                "Heavy".into()
            } else {
                "Full Tape".into()
            }
        }
        DisplayMode::Specs => format!("{pct:.0}%"),
    }
}

pub fn format_bypass(bypassed: bool, _mode: DisplayMode) -> &'static str {
    if bypassed { "Bypassed" } else { "IN" }
}
