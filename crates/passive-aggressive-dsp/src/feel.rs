//! FEEL vs. SPECS human-language display formatters for Passive Aggressive.
//!
//! No hardware vendor or model trademarks appear anywhere in this module.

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

pub const BAND_NAMES_FEEL: [&str; 4] = ["Weight", "Body", "Bite", "Air"];
pub const BAND_NAMES_SPECS: [&str; 4] = ["Low", "Low-Mid", "High-Mid", "High"];

pub fn band_name(band_idx: usize, mode: DisplayMode) -> &'static str {
    let i = band_idx.min(3);
    match mode {
        DisplayMode::Feel => BAND_NAMES_FEEL[i],
        DisplayMode::Specs => BAND_NAMES_SPECS[i],
    }
}

pub fn format_mode(mode_idx: u32, display: DisplayMode) -> &'static str {
    match (mode_idx, display) {
        (0, DisplayMode::Feel) => "Off",
        (1, DisplayMode::Feel) => "More",
        (_, DisplayMode::Feel) => "Less",
        (0, DisplayMode::Specs) => "Off",
        (1, DisplayMode::Specs) => "Boost",
        (_, DisplayMode::Specs) => "Cut",
    }
}

pub fn format_shape(shape_idx: u32, band_idx: usize, freq_hz: f64, display: DisplayMode) -> String {
    match (shape_idx, display) {
        (0, DisplayMode::Feel) => {
            if band_idx <= 1 {
                format!("Below {}", format_freq_hz(freq_hz))
            } else {
                format!("Above {}", format_freq_hz(freq_hz))
            }
        }
        (_, DisplayMode::Feel) => format!("Around {}", format_freq_hz(freq_hz)),
        (0, DisplayMode::Specs) => "Shelf".to_string(),
        (_, DisplayMode::Specs) => "Bell".to_string(),
    }
}

pub fn format_freq_hz(freq_hz: f64) -> String {
    if freq_hz >= 1000.0 {
        let khz = freq_hz / 1000.0;
        if (khz - khz.round()).abs() < 0.01 {
            format!("{khz:.0} kHz")
        } else {
            format!("{khz:.1} kHz")
        }
    } else {
        format!("{freq_hz:.0} Hz")
    }
}

pub fn format_gain(gain_norm: f64, is_cut: bool, max_gain_db: f64, display: DisplayMode) -> String {
    let g = gain_norm.clamp(0.0, 1.0);
    match display {
        DisplayMode::Feel => {
            if g < 0.05 {
                "Flat"
            } else if g < 0.28 {
                "Touch"
            } else if is_cut {
                if g < 0.52 {
                    "Trim"
                } else if g < 0.78 {
                    "Scoop"
                } else {
                    "Deep"
                }
            } else if g < 0.52 {
                "Gentle"
            } else if g < 0.78 {
                "Bold"
            } else {
                "Heavy"
            }
            .to_string()
        }
        DisplayMode::Specs => {
            let db = g * max_gain_db * if is_cut { -1.0 } else { 1.0 };
            format!("{db:+.1} dB")
        }
    }
}

pub fn format_bandwidth(bw_norm: f64, display: DisplayMode) -> String {
    let bw = bw_norm.clamp(0.0, 1.0);
    match display {
        DisplayMode::Feel => {
            if bw < 0.25 {
                "Wide".to_string()
            } else if bw < 0.50 {
                "Smooth".to_string()
            } else if bw < 0.75 {
                "Focused".to_string()
            } else {
                "Tight".to_string()
            }
        }
        DisplayMode::Specs => format!("{:.0}%", bw * 100.0),
    }
}

pub fn format_tube_drive(drive_norm: f64, display: DisplayMode) -> String {
    let d = drive_norm.clamp(0.0, 1.0);
    match display {
        DisplayMode::Feel => {
            if d < 0.10 {
                "Clean".to_string()
            } else if d < 0.40 {
                "Warm".to_string()
            } else if d < 0.72 {
                "Rich".to_string()
            } else {
                "Hot".to_string()
            }
        }
        DisplayMode::Specs => format!("{:.0}%", d * 100.0),
    }
}

pub fn format_bypass(bypassed: bool, _display: DisplayMode) -> &'static str {
    if bypassed {
        "Bypassed"
    } else {
        "Active"
    }
}

pub fn format_filter(freq_opt: Option<f64>, is_hpf: bool, display: DisplayMode) -> String {
    match freq_opt {
        None => "Off".to_string(),
        Some(hz) => match display {
            DisplayMode::Feel => {
                if is_hpf {
                    format!("Cut Below {}", format_freq_hz(hz))
                } else {
                    format!("Soften Above {}", format_freq_hz(hz))
                }
            }
            DisplayMode::Specs => format_freq_hz(hz),
        },
    }
}

pub fn format_output_trim(db: f64, display: DisplayMode) -> String {
    match display {
        DisplayMode::Feel => {
            if db.abs() < 0.15 {
                "Even".to_string()
            } else if db > 0.0 {
                format!("Louder (+{db:.1})")
            } else {
                format!("Softer ({db:.1})")
            }
        }
        DisplayMode::Specs => format!("{db:+.1} dB"),
    }
}

pub fn format_voicing(voicing_idx: u32, display: DisplayMode) -> &'static str {
    match (voicing_idx, display) {
        (0, DisplayMode::Feel) => "Mastering",
        (_, DisplayMode::Feel) => "Mixing",
        (0, DisplayMode::Specs) => "Mastering",
        (_, DisplayMode::Specs) => "Standard",
    }
}
