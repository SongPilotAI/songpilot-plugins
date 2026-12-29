//! Atomic parameter bank and FEEL/SPECS formatting for Panic Attack.

use std::ffi::CStr;
use std::sync::atomic::{AtomicU64, Ordering};

use panic_attack_dsp::feel::{
    format_attack, format_bypass, format_dist_mode, format_drive, format_mix, format_output,
    format_ratio, format_release, format_toggle, DisplayMode,
};
use panic_attack_dsp::{CompParams, DistMode, RatioMode};

pub const PARAM_COUNT: usize = 13;

pub const ID_DISPLAY_MODE: u32 = 0;
pub const ID_BYPASS: u32 = 1;
pub const ID_RATIO: u32 = 2;
pub const ID_INPUT: u32 = 3;
pub const ID_OUTPUT: u32 = 4;
pub const ID_ATTACK: u32 = 5;
pub const ID_RELEASE: u32 = 6;
pub const ID_DET_HPF: u32 = 7;
pub const ID_DET_BAND_EMPH: u32 = 8;
pub const ID_AUDIO_HPF: u32 = 9;
pub const ID_DIST_MODE: u32 = 10;
pub const ID_ALL_IN: u32 = 11;
pub const ID_MIX: u32 = 12;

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
    ParamMeta { id: ID_BYPASS, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: true, is_enum: false },
    ParamMeta { id: ID_RATIO, min: 0.0, max: 7.0, default: 4.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_INPUT, min: 0.0, max: 10.0, default: 6.5, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_OUTPUT, min: 0.0, max: 10.0, default: 7.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_ATTACK, min: 0.0, max: 10.0, default: 5.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_RELEASE, min: 0.0, max: 10.0, default: 4.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_DET_HPF, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_DET_BAND_EMPH, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_AUDIO_HPF, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_DIST_MODE, min: 0.0, max: 2.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_ALL_IN, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_MIX, min: 0.0, max: 1.0, default: 1.0, stepped: false, is_bypass: false, is_enum: false },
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

    pub fn to_comp_params(&self) -> CompParams {
        CompParams {
            bypass: self.get_by_index(1) >= 0.5,
            ratio: RatioMode::from_index(self.get_by_index(2).round() as u32),
            input: self.get_by_index(3),
            output: self.get_by_index(4),
            attack: self.get_by_index(5),
            release: self.get_by_index(6),
            det_hpf: self.get_by_index(7) >= 0.5,
            det_band_emph: self.get_by_index(8) >= 0.5,
            audio_hpf: self.get_by_index(9) >= 0.5,
            dist_mode: DistMode::from_index(self.get_by_index(10).round() as u32),
            all_in: self.get_by_index(11) >= 0.5,
            mix: self.get_by_index(12),
        }
    }

    pub fn param_name_and_module(&self, id: u32) -> (String, String) {
        let mode = self.display_mode();
        match id {
            ID_DISPLAY_MODE => ("Display Mode".into(), "Global".into()),
            ID_BYPASS => ("Bypass".into(), "Global".into()),
            ID_RATIO => (
                match mode { DisplayMode::Feel => "Panic Level", DisplayMode::Specs => "Ratio" }.into(),
                "Dynamics".into(),
            ),
            ID_INPUT => (
                match mode { DisplayMode::Feel => "Drive", DisplayMode::Specs => "Input" }.into(),
                "Dynamics".into(),
            ),
            ID_OUTPUT => (
                match mode { DisplayMode::Feel => "Volume", DisplayMode::Specs => "Output" }.into(),
                "Output".into(),
            ),
            ID_ATTACK => ("Attack".into(), "Dynamics".into()),
            ID_RELEASE => ("Release".into(), "Dynamics".into()),
            ID_DET_HPF => (
                match mode { DisplayMode::Feel => "Keep Sub", DisplayMode::Specs => "Det HPF" }.into(),
                "Detector".into(),
            ),
            ID_DET_BAND_EMPH => (
                match mode { DisplayMode::Feel => "Tame Harsh", DisplayMode::Specs => "Det 6K Emph" }.into(),
                "Detector".into(),
            ),
            ID_AUDIO_HPF => (
                match mode { DisplayMode::Feel => "Tight Lows", DisplayMode::Specs => "Audio HPF" }.into(),
                "Color".into(),
            ),
            ID_DIST_MODE => (
                match mode { DisplayMode::Feel => "Color Stage", DisplayMode::Specs => "Harmonics" }.into(),
                "Color".into(),
            ),
            ID_ALL_IN => (
                match mode { DisplayMode::Feel => "All-In Crush", DisplayMode::Specs => "All-In Mode" }.into(),
                "Dynamics".into(),
            ),
            ID_MIX => ("Mix".into(), "Output".into()),
            _ => ("Unknown".into(), String::new()),
        }
    }

    pub fn format_value(&self, id: u32, value: f64) -> String {
        let mode = self.display_mode();
        match id {
            ID_DISPLAY_MODE => DisplayMode::from_index(value.round() as u32).label().into(),
            ID_BYPASS => format_bypass(value >= 0.5, mode).into(),
            ID_RATIO => format_ratio(value.round() as usize, mode).into(),
            ID_INPUT => format_drive(value, mode),
            ID_OUTPUT => format_output(value, mode),
            ID_ATTACK => format_attack(value, mode),
            ID_RELEASE => format_release(value, mode),
            ID_DET_HPF => format_toggle(value >= 0.5, "Keep Sub", "80 Hz HP", mode).into(),
            ID_DET_BAND_EMPH => format_toggle(value >= 0.5, "Tame Harsh", "6 kHz Emph", mode).into(),
            ID_AUDIO_HPF => format_toggle(value >= 0.5, "Tight Lows", "80 Hz HP", mode).into(),
            ID_DIST_MODE => format_dist_mode(value.round() as usize, mode).into(),
            ID_ALL_IN => format_toggle(value >= 0.5, "Crushed", "On", mode).into(),
            ID_MIX => format_mix(value, mode),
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
        let cleaned = lower.trim_end_matches('%').trim();
        let num: f64 = cleaned.parse().ok()?;
        let meta = PARAMS[index_of_id(id)?];
        let val = if lower.ends_with('%') && meta.max <= 1.0 {
            num / 100.0
        } else {
            num
        };
        Some(val.clamp(meta.min, meta.max))
    }

    pub fn serialize_state(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + PARAM_COUNT * 8);
        out.extend_from_slice(b"PKDY");
        out.extend_from_slice(&1_u32.to_le_bytes());
        for i in 0..PARAM_COUNT {
            out.extend_from_slice(&self.get_by_index(i).to_le_bytes());
        }
        out
    }

    pub fn deserialize_state(&self, bytes: &[u8]) -> bool {
        if bytes.len() < 8 + PARAM_COUNT * 8 || &bytes[0..4] != b"PKDY" {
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
            self.set(PARAMS[i].id, f64::from_le_bytes(arr));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_round_trips_and_formats_feel_specs() {
        let store = ParamStore::default();
        store.set(ID_RATIO, 7.0);
        store.set(ID_INPUT, 8.2);
        store.set(ID_DIST_MODE, 1.0);
        assert_eq!(store.format_value(ID_RATIO, 7.0), "FULL PANIC");
        assert_eq!(store.format_value(ID_DIST_MODE, 1.0), "Warm");
        store.set(ID_DISPLAY_MODE, 1.0);
        assert_eq!(store.format_value(ID_RATIO, 7.0), "NUKE");
        assert_eq!(store.format_value(ID_DIST_MODE, 1.0), "Dist 2");

        let bytes = store.serialize_state();
        assert_eq!(&bytes[0..4], b"PKDY");
        let restored = ParamStore::default();
        assert!(restored.deserialize_state(&bytes));
        assert_eq!(restored.get(ID_RATIO), Some(7.0));
        assert_eq!(restored.get(ID_INPUT), Some(8.2));
        assert_eq!(restored.get(ID_DIST_MODE), Some(1.0));

    }
}
