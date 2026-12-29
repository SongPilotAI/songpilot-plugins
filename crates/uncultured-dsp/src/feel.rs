//! FEEL vs. SPECS human-language display formatters for Uncultured.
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

pub fn format_voicing(idx: usize, mode: DisplayMode) -> &'static str {
    match (idx, mode) {
        (0, DisplayMode::Feel) => "Smooth",
        (1, DisplayMode::Feel) => "Crunch",
        (_, DisplayMode::Feel) => "Raw",
        (0, DisplayMode::Specs) => "Triode",
        (1, DisplayMode::Specs) => "P1",
        (_, DisplayMode::Specs) => "P2",
    }
}

pub fn format_drive(val_0_10: f64, mode: DisplayMode) -> String {
    let v = val_0_10.clamp(0.0, 10.0);
    match mode {
        DisplayMode::Feel => {
            if v < 2.2 {
                "Warm"
            } else if v < 4.5 {
                "Grit"
            } else if v < 7.2 {
                "Overdrive"
            } else {
                "Fuzz"
            }
            .to_string()
        }
        DisplayMode::Specs => format!("{v:.1}"),
    }
}

pub fn format_bias(val_0_10: f64, mode: DisplayMode) -> String {
    let v = val_0_10.clamp(0.0, 10.0);
    match mode {
        DisplayMode::Feel => {
            if v < 3.4 {
                "Starved"
            } else if v < 6.8 {
                "Balanced"
            } else {
                "Overfed"
            }
            .to_string()
        }
        DisplayMode::Specs => {
            let ma = 0.12 + 0.08 * v;
            format!("{v:.1} ({ma:.2} mA)")
        }
    }
}

pub fn format_output(val_0_10: f64, mode: DisplayMode) -> String {
    let v = val_0_10.clamp(0.0, 10.0);
    match mode {
        DisplayMode::Feel => {
            if v < 3.0 {
                "Tucked"
            } else if v < 5.5 {
                "Unity"
            } else if v < 7.8 {
                "Forward"
            } else {
                "Hot"
            }
            .to_string()
        }
        DisplayMode::Specs => format!("{v:.1}"),
    }
}

pub fn format_presence(idx: usize, mode: DisplayMode) -> &'static str {
    match (idx, mode) {
        (0, DisplayMode::Feel) => "Off",
        (1, DisplayMode::Feel) => "Focus",
        (_, DisplayMode::Feel) => "Air",
        (0, DisplayMode::Specs) => "Off",
        (1, DisplayMode::Specs) => "Mid",
        (_, DisplayMode::Specs) => "High",
    }
}

pub fn format_filter(lpf_on: bool, mode: DisplayMode) -> &'static str {
    match (lpf_on, mode) {
        (false, _) => "Off",
        (true, DisplayMode::Feel) => "Smooth Top",
        (true, DisplayMode::Specs) => "LPF On",
    }
}

pub fn format_overdrive(on: bool, mode: DisplayMode) -> &'static str {
    match (on, mode) {
        (false, DisplayMode::Feel) => "Normal",
        (true, DisplayMode::Feel) => "Unleashed",
        (false, DisplayMode::Specs) => "Std",
        (true, DisplayMode::Specs) => "O/Drive",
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
                "Full Wet".into()
            }
        }
        DisplayMode::Specs => format!("{pct:.0}%"),
    }
}

pub fn format_bypass(bypassed: bool, _mode: DisplayMode) -> &'static str {
    if bypassed { "Bypassed" } else { "Active" }
}
