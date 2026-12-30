//! Atomic parameter bank and FEEL/SPECS formatting for Uncultured.

use std::ffi::CStr;
use std::sync::atomic::{AtomicU64, Ordering};

use uncultured_dsp::feel::{
    format_bias, format_bypass, format_drive, format_filter, format_mix, format_output,
    format_overdrive, format_presence, format_voicing, DisplayMode,
};
use uncultured_dsp::{PresenceMode, TubeVoicing, UnculturedParams};

pub const PARAM_COUNT: usize = 10;

pub const ID_DISPLAY_MODE: u32 = 0;
pub const ID_BYPASS: u32 = 1;
pub const ID_VOICING: u32 = 2;
pub const ID_DRIVE: u32 = 3;
pub const ID_BIAS: u32 = 4;
pub const ID_OUTPUT: u32 = 5;
pub const ID_PRESENCE: u32 = 6;
pub const ID_LPF: u32 = 7;
pub const ID_OVERDRIVE: u32 = 8;
pub const ID_MIX: u32 = 9;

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
    ParamMeta { id: ID_VOICING, min: 0.0, max: 2.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_DRIVE, min: 0.0, max: 10.0, default: 5.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_BIAS, min: 0.0, max: 10.0, default: 4.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_OUTPUT, min: 0.0, max: 10.0, default: 3.8, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_PRESENCE, min: 0.0, max: 2.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_LPF, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_OVERDRIVE, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_MIX, min: 0.0, max: 1.0, default: 1.0, stepped: false, is_bypass: false, is_enum: false },
];

pub fn index_of_id(id: u32) -> Option<usize> {
    PARAMS.iter().position(|p| p.id == id)
}

pub struct ParamStore {
    values: [AtomicU64; PARAM_COUNT],
}

impl Default for ParamStore {
    fn default() -> Self {
        Self { values: std::array::from_fn(|i| AtomicU64::new(PARAMS[i].default.to_bits())) }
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
        let mut clamped = if raw_value.is_finite() { raw_value.clamp(meta.min, meta.max) } else { meta.default };
        if meta.stepped {
            clamped = clamped.round().clamp(meta.min, meta.max);
        }
        self.values[idx].store(clamped.to_bits(), Ordering::Relaxed);
        Some(clamped)
    }

    pub fn display_mode(&self) -> DisplayMode {
        DisplayMode::from_index(self.get_by_index(0).round() as u32)
    }

    pub fn to_uc_params(&self) -> UnculturedParams {
        UnculturedParams {
            bypass: self.get_by_index(1) >= 0.5,
            voicing: TubeVoicing::from_index(self.get_by_index(2).round() as u32),
            drive: self.get_by_index(3),
            bias: self.get_by_index(4),
            output: self.get_by_index(5),
            presence: PresenceMode::from_index(self.get_by_index(6).round() as u32),
            lpf: self.get_by_index(7) >= 0.5,
            overdrive: self.get_by_index(8) >= 0.5,
            mix: self.get_by_index(9),
        }
    }

    pub fn param_name_and_module(&self, id: u32) -> (String, String) {
        let mode = self.display_mode();
        match id {
            ID_DISPLAY_MODE => ("Display Mode".into(), "Global".into()),
            ID_BYPASS => ("Bypass".into(), "Global".into()),
            ID_VOICING => (match mode { DisplayMode::Feel => "Voicing", DisplayMode::Specs => "Topology" }.into(), "Tube".into()),
            ID_DRIVE => ("Drive".into(), "Tube".into()),
            ID_BIAS => ("Bias".into(), "Tube".into()),
            ID_OUTPUT => ("Output".into(), "Output".into()),
            ID_PRESENCE => (match mode { DisplayMode::Feel => "Tone", DisplayMode::Specs => "Presence" }.into(), "Filter".into()),
            ID_LPF => (match mode { DisplayMode::Feel => "Smooth Top", DisplayMode::Specs => "LPF" }.into(), "Filter".into()),
            ID_OVERDRIVE => ("Overdrive".into(), "Tube".into()),
            ID_MIX => (match mode { DisplayMode::Feel => "Blend", DisplayMode::Specs => "Mix" }.into(), "Output".into()),
            _ => ("Unknown".into(), String::new()),
        }
    }

    pub fn format_value(&self, id: u32, value: f64) -> String {
        let mode = self.display_mode();
        match id {
            ID_DISPLAY_MODE => DisplayMode::from_index(value.round() as u32).label().into(),
            ID_BYPASS => format_bypass(value >= 0.5, mode).into(),
            ID_VOICING => format_voicing(value.round() as usize, mode).into(),
            ID_DRIVE => format_drive(value, mode),
            ID_BIAS => format_bias(value, mode),
            ID_OUTPUT => format_output(value, mode),
            ID_PRESENCE => format_presence(value.round() as usize, mode).into(),
            ID_LPF => format_filter(value >= 0.5, mode).into(),
            ID_OVERDRIVE => format_overdrive(value >= 0.5, mode).into(),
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
            return match lower.as_str() { "feel" | "0" => Some(0.0), "specs" | "1" => Some(1.0), _ => None };
        }
        if id == ID_BYPASS {
            return match lower.as_str() { "active" | "off" | "0" => Some(0.0), "bypass" | "bypassed" | "on" | "1" => Some(1.0), _ => None };
        }
        let cleaned = lower.trim_end_matches('%').trim();
        let num: f64 = cleaned.parse().ok()?;
        let meta = PARAMS[index_of_id(id)?];
        let val = if lower.ends_with('%') && meta.max <= 1.0 { num / 100.0 } else { num };
        Some(val.clamp(meta.min, meta.max))
    }

    pub fn serialize_state(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + PARAM_COUNT * 8);
        out.extend_from_slice(b"UC2T");
        out.extend_from_slice(&1_u32.to_le_bytes());
        for i in 0..PARAM_COUNT {
            out.extend_from_slice(&self.get_by_index(i).to_le_bytes());
        }
        out
    }

    pub fn deserialize_state(&self, bytes: &[u8]) -> bool {
        if bytes.len() < 8 + PARAM_COUNT * 8 || &bytes[0..4] != b"UC2T" {
            return false;
        }
        if u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) != 1 {
            return false;
        }
        for i in 0..PARAM_COUNT {
            let mut arr = [0u8; 8];
            arr.copy_from_slice(&bytes[8 + i * 8..16 + i * 8]);
            self.set(PARAMS[i].id, f64::from_le_bytes(arr));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_and_feel_specs_round_trip() {
        let store = ParamStore::default();
        store.set(ID_VOICING, 2.0);
        assert_eq!(store.format_value(ID_VOICING, 2.0), "Raw");
        store.set(ID_DISPLAY_MODE, 1.0);
        assert_eq!(store.format_value(ID_VOICING, 2.0), "P2");
        let bytes = store.serialize_state();
        let next = ParamStore::default();
        assert!(next.deserialize_state(&bytes));
        assert_eq!(next.get(ID_VOICING), Some(2.0));
    }
}
