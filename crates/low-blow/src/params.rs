//! Atomic parameter bank and FEEL/SPECS formatting for Low Blow.

use std::ffi::CStr;
use std::sync::atomic::{AtomicU64, Ordering};
use low_blow_dsp::feel::{format_bypass, format_hz, format_mix, format_ten, DisplayMode, HIGH_BOOST_HZ, HIGH_CUT_HZ, LOW_FREQ_HZ};
use low_blow_dsp::LowBlowParams;

pub const PARAM_COUNT: usize = 11;
pub const ID_DISPLAY_MODE: u32 = 0;
pub const ID_BYPASS: u32 = 1;
pub const ID_LOW_BOOST: u32 = 2;
pub const ID_LOW_CUT: u32 = 3;
pub const ID_LOW_FREQ: u32 = 4;
pub const ID_BANDWIDTH: u32 = 5;
pub const ID_HIGH_BOOST: u32 = 6;
pub const ID_HIGH_BOOST_FREQ: u32 = 7;
pub const ID_HIGH_CUT: u32 = 8;
pub const ID_HIGH_CUT_FREQ: u32 = 9;
pub const ID_MIX: u32 = 10;

#[derive(Clone, Copy, Debug)]
pub struct ParamMeta { pub id: u32, pub min: f64, pub max: f64, pub default: f64, pub stepped: bool, pub is_bypass: bool, pub is_enum: bool }

pub const PARAMS: [ParamMeta; PARAM_COUNT] = [
    ParamMeta { id: ID_DISPLAY_MODE, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_BYPASS, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: true, is_enum: false },
    ParamMeta { id: ID_LOW_BOOST, min: 0.0, max: 10.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_LOW_CUT, min: 0.0, max: 10.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_LOW_FREQ, min: 0.0, max: 6.0, default: 2.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_BANDWIDTH, min: 0.0, max: 10.0, default: 5.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_HIGH_BOOST, min: 0.0, max: 10.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_HIGH_BOOST_FREQ, min: 0.0, max: 6.0, default: 4.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_HIGH_CUT, min: 0.0, max: 10.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_HIGH_CUT_FREQ, min: 0.0, max: 4.0, default: 3.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_MIX, min: 0.0, max: 1.0, default: 1.0, stepped: false, is_bypass: false, is_enum: false },
];

pub fn index_of_id(id: u32) -> Option<usize> { PARAMS.iter().position(|p| p.id == id) }
pub struct ParamStore { values: [AtomicU64; PARAM_COUNT] }
impl Default for ParamStore { fn default() -> Self { Self { values: std::array::from_fn(|i| AtomicU64::new(PARAMS[i].default.to_bits())) } } }

impl ParamStore {
    pub fn get_by_index(&self, i: usize) -> f64 { f64::from_bits(self.values[i].load(Ordering::Relaxed)) }
    pub fn get(&self, id: u32) -> Option<f64> { index_of_id(id).map(|i| self.get_by_index(i)) }
    pub fn set(&self, id: u32, raw: f64) -> Option<f64> {
        let idx = index_of_id(id)?; let m = PARAMS[idx];
        let mut v = if raw.is_finite() { raw.clamp(m.min, m.max) } else { m.default };
        if m.stepped { v = v.round().clamp(m.min, m.max); }
        self.values[idx].store(v.to_bits(), Ordering::Relaxed); Some(v)
    }
    pub fn display_mode(&self) -> DisplayMode { DisplayMode::from_index(self.get_by_index(0).round() as u32) }
    pub fn to_params(&self) -> LowBlowParams {
        LowBlowParams {
            bypass: self.get_by_index(1) >= 0.5, low_boost: self.get_by_index(2), low_cut: self.get_by_index(3),
            low_freq_idx: self.get_by_index(4).round() as u32, bandwidth: self.get_by_index(5),
            high_boost: self.get_by_index(6), high_boost_freq_idx: self.get_by_index(7).round() as u32,
            high_cut: self.get_by_index(8), high_cut_freq_idx: self.get_by_index(9).round() as u32, mix: self.get_by_index(10),
        }
    }
    pub fn param_name_and_module(&self, id: u32) -> (String, String) {
        match id {
            ID_DISPLAY_MODE => ("Display Mode".into(), "Global".into()),
            ID_BYPASS => ("Bypass".into(), "Global".into()),
            ID_LOW_BOOST => ("Low Boost".into(), "Low".into()),
            ID_LOW_CUT => ("Low Cut".into(), "Low".into()),
            ID_LOW_FREQ => ("Low Freq".into(), "Low".into()),
            ID_BANDWIDTH => ("Bandwidth".into(), "High".into()),
            ID_HIGH_BOOST => ("High Boost".into(), "High".into()),
            ID_HIGH_BOOST_FREQ => ("High Freq".into(), "High".into()),
            ID_HIGH_CUT => ("High Cut".into(), "High".into()),
            ID_HIGH_CUT_FREQ => ("High Cut Freq".into(), "High".into()),
            ID_MIX => (match self.display_mode() { DisplayMode::Feel => "Blend", DisplayMode::Specs => "Mix" }.into(), "Output".into()),
            _ => ("Unknown".into(), String::new()),
        }
    }
    pub fn format_value(&self, id: u32, v: f64) -> String {
        let m = self.display_mode();
        match id {
            ID_DISPLAY_MODE => DisplayMode::from_index(v.round() as u32).label().into(),
            ID_BYPASS => format_bypass(v >= 0.5, m).into(),
            ID_LOW_BOOST => format_ten(v, m, ["Flat", "Warm", "Thick", "Heavy", "Thunder"]),
            ID_LOW_CUT => format_ten(v, m, ["Open", "Trim", "Scoop", "Tight", "Hollow"]),
            ID_LOW_FREQ => { let i = (v.round() as usize).min(6); format_hz(LOW_FREQ_HZ[i], m, &["Rumble", "Sub", "Chest", "Weight", "Body", "Wood", "Punch"], i) }
            ID_BANDWIDTH => format_ten(v, m, ["Laser", "Focused", "Balanced", "Smooth", "Wide"]),
            ID_HIGH_BOOST => format_ten(v, m, ["Flat", "Glow", "Lift", "Spark", "Halo"]),
            ID_HIGH_BOOST_FREQ => { let i = (v.round() as usize).min(6); format_hz(HIGH_BOOST_HZ[i], m, &["Bite", "Clarity", "Presence", "Crisp", "Silk", "Air", "Glass"], i) }
            ID_HIGH_CUT => format_ten(v, m, ["Open", "Soft", "Velvet", "Warm", "Dark"]),
            ID_HIGH_CUT_FREQ => { let i = (v.round() as usize).min(4); format_hz(HIGH_CUT_HZ[i], m, &["Muffled", "Vintage", "Smooth", "Silk", "Airy"], i) }
            ID_MIX => format_mix(v, m),
            _ => format!("{v:.2}"),
        }
    }
    pub fn parse_text(&self, id: u32, text: &CStr) -> Option<f64> {
        let raw = text.to_str().ok()?.trim(); if raw.is_empty() { return None; }
        let l = raw.to_ascii_lowercase();
        if id == ID_DISPLAY_MODE { return match l.as_str() { "feel" | "0" => Some(0.0), "specs" | "1" => Some(1.0), _ => None }; }
        if id == ID_BYPASS { return match l.as_str() { "in" | "active" | "off" | "0" => Some(0.0), "byp" | "bypass" | "bypassed" | "on" | "1" => Some(1.0), _ => None }; }
        let cleaned = l.trim_end_matches("khz").trim_end_matches("hz").trim_end_matches('%').trim();
        let num: f64 = cleaned.parse().ok()?;
        let m = PARAMS[index_of_id(id)?];
        let v = match id {
            ID_LOW_FREQ => LOW_FREQ_HZ.iter().enumerate().min_by(|a, b| (a.1 - num).abs().total_cmp(&(b.1 - num).abs())).map(|(i, _)| i as f64).unwrap_or(m.default),
            ID_HIGH_BOOST_FREQ => { let hz = if l.ends_with("khz") { num * 1000.0 } else { num }; HIGH_BOOST_HZ.iter().enumerate().min_by(|a, b| (a.1 - hz).abs().total_cmp(&(b.1 - hz).abs())).map(|(i, _)| i as f64).unwrap_or(m.default) }
            ID_HIGH_CUT_FREQ => { let hz = if l.ends_with("khz") { num * 1000.0 } else { num }; HIGH_CUT_HZ.iter().enumerate().min_by(|a, b| (a.1 - hz).abs().total_cmp(&(b.1 - hz).abs())).map(|(i, _)| i as f64).unwrap_or(m.default) }
            ID_MIX if l.ends_with('%') => num / 100.0,
            _ => num,
        };
        Some(v.clamp(m.min, m.max))
    }
    pub fn serialize_state(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + PARAM_COUNT * 8); out.extend_from_slice(b"LBPE"); out.extend_from_slice(&1_u32.to_le_bytes());
        for i in 0..PARAM_COUNT { out.extend_from_slice(&self.get_by_index(i).to_le_bytes()); } out
    }
    pub fn deserialize_state(&self, bytes: &[u8]) -> bool {
        if bytes.len() < 8 + PARAM_COUNT * 8 || &bytes[0..4] != b"LBPE" || u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) != 1 { return false; }
        for i in 0..PARAM_COUNT { let mut a = [0u8; 8]; a.copy_from_slice(&bytes[8 + i * 8..16 + i * 8]); self.set(PARAMS[i].id, f64::from_le_bytes(a)); } true
    }
}
