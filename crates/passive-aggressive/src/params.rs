//! Atomic parameter bank and FEEL/SPECS formatting for Passive Aggressive.

use std::ffi::CStr;
use std::sync::atomic::{AtomicU64, Ordering};

use passive_aggressive_dsp::feel::{
    band_name, format_bandwidth, format_bypass, format_filter, format_freq_hz, format_gain,
    format_mode, format_output_trim, format_shape, format_tube_drive, format_voicing, DisplayMode,
};
use passive_aggressive_dsp::{
    BandMode, BandParams, BandShape, EqParams, Voicing, BAND_FREQS,
};

pub const PARAM_COUNT: usize = 27;

pub const ID_DISPLAY_MODE: u32 = 0;
pub const ID_VOICING: u32 = 1;
pub const ID_BYPASS: u32 = 2;
pub const ID_TUBE_DRIVE: u32 = 3;
pub const ID_OUTPUT_TRIM: u32 = 4;
pub const ID_HPF: u32 = 5;
pub const ID_LPF: u32 = 6;

pub const BAND_BASE_ID: u32 = 100;
pub const BAND_STRIDE: u32 = 10;

pub const fn band_param_id(band: usize, field: u32) -> u32 {
    BAND_BASE_ID + (band as u32) * BAND_STRIDE + field
}

pub const FIELD_MODE: u32 = 0;
pub const FIELD_SHAPE: u32 = 1;
pub const FIELD_FREQ: u32 = 2;
pub const FIELD_GAIN: u32 = 3;
pub const FIELD_BW: u32 = 4;

#[derive(Clone, Copy, Debug)]
pub struct ParamMeta {
    pub id: u32,
    pub min: f64,
    pub max: f64,
    pub default: f64,
    pub stepped: bool,
    pub is_bypass: bool,
    pub is_enum: bool,
}

pub const PARAMS: [ParamMeta; PARAM_COUNT] = [
    ParamMeta { id: ID_DISPLAY_MODE, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_VOICING, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_BYPASS, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: true, is_enum: false },
    ParamMeta { id: ID_TUBE_DRIVE, min: 0.0, max: 1.0, default: 0.15, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_OUTPUT_TRIM, min: -12.0, max: 12.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_HPF, min: 0.0, max: 5.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_LPF, min: 0.0, max: 5.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    // Band 0 (Weight / Low, default 68 Hz Shelf)
    ParamMeta { id: band_param_id(0, FIELD_MODE), min: 0.0, max: 2.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: band_param_id(0, FIELD_SHAPE), min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: band_param_id(0, FIELD_FREQ), min: 0.0, max: 10.0, default: 3.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: band_param_id(0, FIELD_GAIN), min: 0.0, max: 1.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: band_param_id(0, FIELD_BW), min: 0.0, max: 1.0, default: 0.5, stepped: false, is_bypass: false, is_enum: false },
    // Band 1 (Body / Low-Mid, default 390 Hz Bell)
    ParamMeta { id: band_param_id(1, FIELD_MODE), min: 0.0, max: 2.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: band_param_id(1, FIELD_SHAPE), min: 0.0, max: 1.0, default: 1.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: band_param_id(1, FIELD_FREQ), min: 0.0, max: 10.0, default: 4.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: band_param_id(1, FIELD_GAIN), min: 0.0, max: 1.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: band_param_id(1, FIELD_BW), min: 0.0, max: 1.0, default: 0.5, stepped: false, is_bypass: false, is_enum: false },
    // Band 2 (Bite / High-Mid, default 2.2 kHz Bell)
    ParamMeta { id: band_param_id(2, FIELD_MODE), min: 0.0, max: 2.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: band_param_id(2, FIELD_SHAPE), min: 0.0, max: 1.0, default: 1.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: band_param_id(2, FIELD_FREQ), min: 0.0, max: 10.0, default: 6.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: band_param_id(2, FIELD_GAIN), min: 0.0, max: 1.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: band_param_id(2, FIELD_BW), min: 0.0, max: 1.0, default: 0.5, stepped: false, is_bypass: false, is_enum: false },
    // Band 3 (Air / High, default 12 kHz Shelf)
    ParamMeta { id: band_param_id(3, FIELD_MODE), min: 0.0, max: 2.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: band_param_id(3, FIELD_SHAPE), min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: band_param_id(3, FIELD_FREQ), min: 0.0, max: 10.0, default: 8.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: band_param_id(3, FIELD_GAIN), min: 0.0, max: 1.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: band_param_id(3, FIELD_BW), min: 0.0, max: 1.0, default: 0.5, stepped: false, is_bypass: false, is_enum: false },
];

pub fn index_of_id(id: u32) -> Option<usize> {
    PARAMS.iter().position(|p| p.id == id)
}

/// Thread-safe lock-free parameter store shared between main and audio threads.
pub struct ParamStore {
    values: [AtomicU64; PARAM_COUNT],
}

impl Default for ParamStore {
    fn default() -> Self {
        Self {
            values: std::array::from_fn(|i| AtomicU64::new(PARAMS[i].default.to_bits())),
        }
    }
}

impl ParamStore {
    pub fn get_by_index(&self, idx: usize) -> f64 {
        f64::from_bits(self.values[idx].load(Ordering::Relaxed))
    }

    pub fn get(&self, id: u32) -> Option<f64> {
        index_of_id(id).map(|idx| self.get_by_index(idx))
    }

    pub fn set(&self, id: u32, raw_value: f64) -> Option<f64> {
        let idx = index_of_id(id)?;
        let meta = PARAMS[idx];
        let mut clamped = if raw_value.is_finite() {
            raw_value.clamp(meta.min, meta.max)
        } else {
            meta.default
        };
        if meta.stepped {
            clamped = clamped.round().clamp(meta.min, meta.max);
        }
        self.values[idx].store(clamped.to_bits(), Ordering::Relaxed);
        Some(clamped)
    }

    pub fn display_mode(&self) -> DisplayMode {
        DisplayMode::from_index(self.get_by_index(0).round() as u32)
    }

    pub fn voicing(&self) -> Voicing {
        Voicing::from_index(self.get_by_index(1).round() as u32)
    }

    pub fn to_eq_params(&self) -> EqParams {
        let voicing = self.voicing();
        let bypass = self.get_by_index(2) >= 0.5;
        let tube_drive = self.get_by_index(3);
        let output_trim_db = self.get_by_index(4);
        let hpf_idx = self.get_by_index(5).round() as usize;
        let lpf_idx = self.get_by_index(6).round() as usize;
        let bands = std::array::from_fn(|b| {
            let base = 7 + b * 5;
            BandParams {
                mode: BandMode::from_index(self.get_by_index(base).round() as u32),
                shape: BandShape::from_index(self.get_by_index(base + 1).round() as u32),
                freq_idx: self.get_by_index(base + 2).round() as usize,
                gain_norm: self.get_by_index(base + 3),
                bandwidth_norm: self.get_by_index(base + 4),
            }
        });
        EqParams {
            voicing,
            bypass,
            tube_drive,
            output_trim_db,
            hpf_idx,
            lpf_idx,
            bands,
        }
    }

    pub fn param_name_and_module(&self, id: u32) -> (String, String) {
        let mode = self.display_mode();
        match id {
            ID_DISPLAY_MODE => ("Display Mode".to_string(), "Global".to_string()),
            ID_VOICING => (
                match mode {
                    DisplayMode::Feel => "Range",
                    DisplayMode::Specs => "Voicing",
                }
                .to_string(),
                "Global".to_string(),
            ),
            ID_BYPASS => ("Bypass".to_string(), "Global".to_string()),
            ID_TUBE_DRIVE => (
                match mode {
                    DisplayMode::Feel => "Tube Warmth",
                    DisplayMode::Specs => "Tube Drive",
                }
                .to_string(),
                "Output".to_string(),
            ),
            ID_OUTPUT_TRIM => (
                match mode {
                    DisplayMode::Feel => "Output",
                    DisplayMode::Specs => "Output Trim",
                }
                .to_string(),
                "Output".to_string(),
            ),
            ID_HPF => (
                match mode {
                    DisplayMode::Feel => "Low Cut",
                    DisplayMode::Specs => "HPF",
                }
                .to_string(),
                "Filters".to_string(),
            ),
            ID_LPF => (
                match mode {
                    DisplayMode::Feel => "High Soften",
                    DisplayMode::Specs => "LPF",
                }
                .to_string(),
                "Filters".to_string(),
            ),
            _ if id >= BAND_BASE_ID => {
                let rel = id - BAND_BASE_ID;
                let band = (rel / BAND_STRIDE) as usize;
                let field = rel % BAND_STRIDE;
                let bname = band_name(band, mode);
                let field_label = match (field, mode) {
                    (FIELD_MODE, DisplayMode::Feel) => "Adjust",
                    (FIELD_MODE, DisplayMode::Specs) => "Mode",
                    (FIELD_SHAPE, DisplayMode::Feel) => "Shape",
                    (FIELD_SHAPE, DisplayMode::Specs) => "Shape",
                    (FIELD_FREQ, DisplayMode::Feel) => "Focus",
                    (FIELD_FREQ, DisplayMode::Specs) => "Frequency",
                    (FIELD_GAIN, DisplayMode::Feel) => "Amount",
                    (FIELD_GAIN, DisplayMode::Specs) => "Gain",
                    (FIELD_BW, DisplayMode::Feel) => "Width",
                    (FIELD_BW, DisplayMode::Specs) => "Bandwidth",
                    _ => "Param",
                };
                (format!("{bname} {field_label}"), bname.to_string())
            }
            _ => ("Unknown".to_string(), String::new()),
        }
    }

    pub fn format_value(&self, id: u32, value: f64) -> String {
        let mode = self.display_mode();
        let voicing = self.voicing();
        match id {
            ID_DISPLAY_MODE => DisplayMode::from_index(value.round() as u32).label().to_string(),
            ID_VOICING => format_voicing(value.round() as u32, mode).to_string(),
            ID_BYPASS => format_bypass(value >= 0.5, mode).to_string(),
            ID_TUBE_DRIVE => format_tube_drive(value, mode),
            ID_OUTPUT_TRIM => format_output_trim(value, mode),
            ID_HPF => format_filter(voicing.hpf_freq(value.round() as usize), true, mode),
            ID_LPF => format_filter(voicing.lpf_freq(value.round() as usize), false, mode),
            _ if id >= BAND_BASE_ID => {
                let rel = id - BAND_BASE_ID;
                let band = ((rel / BAND_STRIDE) as usize).min(3);
                let field = rel % BAND_STRIDE;
                match field {
                    FIELD_MODE => format_mode(value.round() as u32, mode).to_string(),
                    FIELD_SHAPE => {
                        let freq_idx = (self.get_by_index(7 + band * 5 + 2).round() as usize).min(10);
                        format_shape(value.round() as u32, band, BAND_FREQS[band][freq_idx], mode)
                    }
                    FIELD_FREQ => {
                        let idx = (value.round() as usize).min(10);
                        format_freq_hz(BAND_FREQS[band][idx])
                    }
                    FIELD_GAIN => {
                        let mode_val = self.get_by_index(7 + band * 5).round() as u32;
                        let is_cut = mode_val == 2;
                        format_gain(value, is_cut, voicing.max_gain_db(), mode)
                    }
                    FIELD_BW => format_bandwidth(value, mode),
                    _ => format!("{value:.2}"),
                }
            }
            _ => format!("{value:.2}"),
        }
    }

    pub fn parse_text(&self, id: u32, text: &CStr) -> Option<f64> {
        let raw = text.to_str().ok()?.trim();
        if raw.is_empty() {
            return None;
        }
        let lower = raw.to_ascii_lowercase();
        if id == ID_DISPLAY_MODE {
            return match lower.as_str() {
                "feel" | "0" => Some(0.0),
                "specs" | "1" => Some(1.0),
                _ => None,
            };
        }
        if id == ID_BYPASS {
            return match lower.as_str() {
                "active" | "off" | "0" => Some(0.0),
                "bypass" | "bypassed" | "on" | "1" => Some(1.0),
                _ => None,
            };
        }
        let cleaned = lower
            .trim_end_matches("db")
            .trim_end_matches('%')
            .trim();
        let num: f64 = cleaned.parse().ok()?;
        let idx = index_of_id(id)?;
        let meta = PARAMS[idx];
        let val = if lower.ends_with('%') && meta.max <= 1.0 {
            num / 100.0
        } else {
            num
        };
        Some(val.clamp(meta.min, meta.max))
    }

    pub fn serialize_state(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + PARAM_COUNT * 8);
        out.extend_from_slice(b"PAEQ");
        out.extend_from_slice(&1_u32.to_le_bytes());
        for i in 0..PARAM_COUNT {
            out.extend_from_slice(&self.get_by_index(i).to_le_bytes());
        }
        out
    }

    pub fn deserialize_state(&self, bytes: &[u8]) -> bool {
        if bytes.len() < 8 + PARAM_COUNT * 8 {
            return false;
        }
        if &bytes[0..4] != b"PAEQ" {
            return false;
        }
        let version = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        if version != 1 {
            return false;
        }
        for i in 0..PARAM_COUNT {
            let start = 8 + i * 8;
            let mut arr = [0u8; 8];
            arr.copy_from_slice(&bytes[start..start + 8]);
            let v = f64::from_le_bytes(arr);
            self.set(PARAMS[i].id, v);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn param_names_match_feel_and_specs() {
        let store = ParamStore::default();
        let feel_cases = [
            (ID_VOICING, "Range"),
            (ID_BYPASS, "Bypass"),
            (ID_TUBE_DRIVE, "Tube Warmth"),
            (ID_OUTPUT_TRIM, "Output"),
            (ID_HPF, "Low Cut"),
            (ID_LPF, "High Soften"),
            (band_param_id(0, FIELD_MODE), "Weight Adjust"),
            (band_param_id(0, FIELD_SHAPE), "Weight Shape"),
            (band_param_id(0, FIELD_FREQ), "Weight Focus"),
            (band_param_id(0, FIELD_GAIN), "Weight Amount"),
            (band_param_id(0, FIELD_BW), "Weight Width"),
        ];
        for (id, expected) in feel_cases {
            assert_eq!(store.param_name_and_module(id).0, expected);
        }

        store.set(ID_DISPLAY_MODE, 1.0);
        let specs_cases = [
            (ID_VOICING, "Voicing"),
            (ID_BYPASS, "Bypass"),
            (ID_TUBE_DRIVE, "Tube Drive"),
            (ID_OUTPUT_TRIM, "Output Trim"),
            (ID_HPF, "HPF"),
            (ID_LPF, "LPF"),
            (band_param_id(0, FIELD_MODE), "Low Mode"),
            (band_param_id(0, FIELD_SHAPE), "Low Shape"),
            (band_param_id(0, FIELD_FREQ), "Low Frequency"),
            (band_param_id(0, FIELD_GAIN), "Low Gain"),
            (band_param_id(0, FIELD_BW), "Low Bandwidth"),
        ];
        for (id, expected) in specs_cases {
            assert_eq!(store.param_name_and_module(id).0, expected);
        }
    }

    #[test]
    fn format_shape_follows_band_frequency_and_display_mode() {
        let store = ParamStore::default();
        assert_eq!(store.format_value(band_param_id(0, FIELD_SHAPE), 0.0), "Below 68 Hz");
        assert_eq!(store.format_value(band_param_id(1, FIELD_SHAPE), 1.0), "Around 390 Hz");
        assert_eq!(store.format_value(band_param_id(3, FIELD_SHAPE), 0.0), "Above 12 kHz");

        store.set(band_param_id(0, FIELD_FREQ), 0.0);
        assert_eq!(store.format_value(band_param_id(0, FIELD_SHAPE), 0.0), "Below 22 Hz");

        store.set(ID_DISPLAY_MODE, 1.0);
        assert_eq!(store.format_value(band_param_id(0, FIELD_SHAPE), 0.0), "Shelf");
        assert_eq!(store.format_value(band_param_id(1, FIELD_SHAPE), 1.0), "Bell");
    }

    #[test]
    fn format_gain_distinguishes_boost_and_cut_in_feel_mode() {
        let store = ParamStore::default();
        store.set(band_param_id(0, FIELD_MODE), 1.0);
        assert_eq!(store.format_value(band_param_id(0, FIELD_GAIN), 0.65), "Bold");
        assert_eq!(store.format_value(band_param_id(0, FIELD_GAIN), 1.0), "Heavy");

        store.set(band_param_id(0, FIELD_MODE), 2.0);
        assert_eq!(store.format_value(band_param_id(0, FIELD_GAIN), 0.65), "Scoop");
        assert_eq!(store.format_value(band_param_id(0, FIELD_GAIN), 1.0), "Deep");
    }

    #[test]
    fn bypass_format_round_trips_through_parse_text() {
        let store = ParamStore::default();
        for mode in [0.0, 1.0] {
            store.set(ID_DISPLAY_MODE, mode);
            for (val, expected) in [(0.0, 0.0), (1.0, 1.0)] {
                let text = store.format_value(ID_BYPASS, val);
                let cstr = CString::new(text).unwrap();
                assert_eq!(store.parse_text(ID_BYPASS, &cstr), Some(expected));
            }
        }
    }
}
