//! Atomic parameter bank and FEEL/SPECS formatting for Dead Weight.

use std::ffi::CStr;
use std::sync::atomic::{AtomicU64, Ordering};

use dead_weight_dsp::feel::{
    format_bypass, format_high, format_low, format_mid_freq, format_mid_gain, format_mix,
    format_toggle, DisplayMode,
};
use dead_weight_dsp::DeadWeightParams;

pub const PARAM_COUNT: usize = 9;
pub const ID_DISPLAY_MODE: u32 = 0;
pub const ID_BYPASS: u32 = 1;
pub const ID_LOW: u32 = 2;
pub const ID_MID_GAIN: u32 = 3;
pub const ID_MID_FREQ: u32 = 4;
pub const ID_MID_SW1: u32 = 5;
pub const ID_MID_SW2: u32 = 6;
pub const ID_HIGH: u32 = 7;
pub const ID_MIX: u32 = 8;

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
    ParamMeta { id: ID_LOW, min: -15.0, max: 15.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_MID_GAIN, min: -8.0, max: 8.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_MID_FREQ, min: 0.0, max: 5.0, default: 2.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_MID_SW1, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_MID_SW2, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_HIGH, min: -15.0, max: 15.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_MIX, min: 0.0, max: 1.0, default: 1.0, stepped: false, is_bypass: false, is_enum: false },
];

pub fn index_of_id(id: u32) -> Option<usize> { PARAMS.iter().position(|p| p.id == id) }

pub struct ParamStore { values: [AtomicU64; PARAM_COUNT] }

impl Default for ParamStore {
    fn default() -> Self { Self { values: std::array::from_fn(|i| AtomicU64::new(PARAMS[i].default.to_bits())) } }
}

impl ParamStore {
    pub fn get_by_index(&self, idx: usize) -> f64 { f64::from_bits(self.values[idx].load(Ordering::Relaxed)) }
    pub fn get(&self, id: u32) -> Option<f64> { index_of_id(id).map(|i| self.get_by_index(i)) }
    pub fn set(&self, id: u32, raw: f64) -> Option<f64> {
        let idx = index_of_id(id)?;
        let m = PARAMS[idx];
        let mut v = if raw.is_finite() { raw.clamp(m.min, m.max) } else { m.default };
        if m.stepped { v = v.round().clamp(m.min, m.max); }
        self.values[idx].store(v.to_bits(), Ordering::Relaxed);
        Some(v)
    }
    pub fn display_mode(&self) -> DisplayMode { DisplayMode::from_index(self.get_by_index(0).round() as u32) }
    pub fn to_eq_params(&self) -> DeadWeightParams {
        DeadWeightParams {
            bypass: self.get_by_index(1) >= 0.5,
            low_db: self.get_by_index(2),
            mid_db: self.get_by_index(3),
            mid_freq_idx: self.get_by_index(4).round() as u32,
            mid_sw1: self.get_by_index(5) >= 0.5,
            mid_sw2: self.get_by_index(6) >= 0.5,
            high_db: self.get_by_index(7),
            mix: self.get_by_index(8),
        }
    }
    pub fn param_name_and_module(&self, id: u32) -> (String, String) {
        match id {
            ID_DISPLAY_MODE => ("Display Mode".into(), "Global".into()),
            ID_BYPASS => ("Bypass".into(), "Global".into()),
            ID_LOW => ("Low".into(), "EQ".into()),
            ID_MID_GAIN => ("Mid Gain".into(), "Mid".into()),
            ID_MID_FREQ => ("Mid Freq".into(), "Mid".into()),
            ID_MID_SW1 => ("High Cut".into(), "Filter".into()),
            ID_MID_SW2 => ("Low Cut".into(), "Filter".into()),
            ID_HIGH => ("High".into(), "EQ".into()),
            ID_MIX => (match self.display_mode() { DisplayMode::Feel => "Blend", DisplayMode::Specs => "Mix" }.into(), "Output".into()),
            _ => ("Unknown".into(), String::new()),
        }
    }
    pub fn format_value(&self, id: u32, value: f64) -> String {
        let mode = self.display_mode();
        match id {
            ID_DISPLAY_MODE => DisplayMode::from_index(value.round() as u32).label().into(),
            ID_BYPASS => format_bypass(value >= 0.5, mode).into(),
            ID_LOW => format_low(value, mode),
            ID_MID_GAIN => format_mid_gain(value, mode),
            ID_MID_FREQ => format_mid_freq(value.round() as u32, mode),
            ID_MID_SW1 => format_toggle(value >= 0.5, "Soft Top", "Open", "LPF IN", "LPF OFF", mode).into(),
            ID_MID_SW2 => format_toggle(value >= 0.5, "Tight Low", "Full", "HPF IN", "HPF OFF", mode).into(),
            ID_HIGH => format_high(value, mode),
            ID_MIX => format_mix(value, mode),
            _ => format!("{value:.2}"),
        }
    }
    pub fn parse_text(&self, id: u32, text: &CStr) -> Option<f64> {
        let raw = text.to_str().ok()?.trim();
        if raw.is_empty() { return None; }
        let lower = raw.to_ascii_lowercase();
        if id == ID_DISPLAY_MODE { return match lower.as_str() { "feel" | "0" => Some(0.0), "specs" | "1" => Some(1.0), _ => None }; }
        if id == ID_BYPASS { return match lower.as_str() { "in" | "active" | "off" | "0" => Some(0.0), "byp" | "bypass" | "bypassed" | "on" | "1" => Some(1.0), _ => None }; }
        if id == ID_MID_SW1 { return match lower.as_str() { "open" | "lpf off" | "off" | "0" => Some(0.0), "soft top" | "lpf in" | "on" | "1" => Some(1.0), _ => None }; }
        if id == ID_MID_SW2 { return match lower.as_str() { "full" | "hpf off" | "off" | "0" => Some(0.0), "tight low" | "hpf in" | "on" | "1" => Some(1.0), _ => None }; }
        let cleaned = lower.trim_end_matches("khz").trim_end_matches("hz").trim_end_matches("db").trim_end_matches('%').trim();
        let num: f64 = cleaned.parse().ok()?;
        let m = PARAMS[index_of_id(id)?];
        let v = if id == ID_MID_FREQ {
            let hz = if lower.ends_with("khz") { num * 1000.0 } else { num };
            dead_weight_dsp::feel::MID_FREQ_HZ.iter().enumerate()
                .min_by(|a, b| (a.1 - hz).abs().total_cmp(&(b.1 - hz).abs())).map(|(i, _)| i as f64).unwrap_or(m.default)
        } else if lower.ends_with('%') && m.max <= 1.0 { num / 100.0 } else { num };
        Some(v.clamp(m.min, m.max))
    }
    pub fn serialize_state(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + PARAM_COUNT * 8);
        out.extend_from_slice(b"DW3L");
        out.extend_from_slice(&1_u32.to_le_bytes());
        for i in 0..PARAM_COUNT { out.extend_from_slice(&self.get_by_index(i).to_le_bytes()); }
        out
    }
    pub fn deserialize_state(&self, bytes: &[u8]) -> bool {
        if bytes.len() < 8 + PARAM_COUNT * 8 || &bytes[0..4] != b"DW3L" { return false; }
        if u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) != 1 { return false; }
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
        let s = ParamStore::default();
        s.set(ID_LOW, 9.0);
        s.set(ID_HIGH, -6.0);
        assert_eq!(s.format_value(ID_LOW, 9.0), "Heavy");
        assert_eq!(s.format_value(ID_HIGH, -6.0), "Soft");
        s.set(ID_DISPLAY_MODE, 1.0);
        assert_eq!(s.format_value(ID_LOW, 9.0), "+9 dB");
        let b = s.serialize_state();
        let n = ParamStore::default();
        assert!(n.deserialize_state(&b));
        assert_eq!(n.get(ID_LOW), Some(9.0));
        assert_eq!(n.get(ID_HIGH), Some(-6.0));
    }
}
