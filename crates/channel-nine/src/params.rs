//! Atomic parameter bank and FEEL/SPECS formatting for Channel Nine.

use std::ffi::CStr;
use std::sync::atomic::{AtomicU64, Ordering};
use channel_nine_dsp::feel::{format_bypass, format_input, format_mid_freq, format_mix, format_shelf, DisplayMode, MID_FREQ_HZ};
use channel_nine_dsp::ChannelNineParams;

pub const PARAM_COUNT: usize = 8;
pub const ID_DISPLAY_MODE: u32 = 0;
pub const ID_BYPASS: u32 = 1;
pub const ID_INPUT: u32 = 2;
pub const ID_LOW: u32 = 3;
pub const ID_MID_GAIN: u32 = 4;
pub const ID_MID_FREQ: u32 = 5;
pub const ID_HIGH: u32 = 6;
pub const ID_MIX: u32 = 7;

#[derive(Clone, Copy, Debug)]
pub struct ParamMeta { pub id: u32, pub min: f64, pub max: f64, pub default: f64, pub stepped: bool, pub is_bypass: bool, pub is_enum: bool }

pub const PARAMS: [ParamMeta; PARAM_COUNT] = [
    ParamMeta { id: ID_DISPLAY_MODE, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_BYPASS, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: true, is_enum: false },
    ParamMeta { id: ID_INPUT, min: 0.0, max: 2.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_LOW, min: -16.0, max: 16.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_MID_GAIN, min: -18.0, max: 18.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_MID_FREQ, min: 0.0, max: 5.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_HIGH, min: -16.0, max: 16.0, default: 0.0, stepped: false, is_bypass: false, is_enum: false },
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
    pub fn to_params(&self) -> ChannelNineParams {
        ChannelNineParams {
            bypass: self.get_by_index(1) >= 0.5, input_step: self.get_by_index(2).round() as u32,
            low_db: self.get_by_index(3), mid_db: self.get_by_index(4), mid_freq_idx: self.get_by_index(5).round() as u32,
            high_db: self.get_by_index(6), mix: self.get_by_index(7),
        }
    }
    pub fn param_name_and_module(&self, id: u32) -> (String, String) {
        match id {
            ID_DISPLAY_MODE => ("Display Mode".into(), "Global".into()),
            ID_BYPASS => ("Bypass".into(), "Global".into()),
            ID_INPUT => ("Input".into(), "Preamp".into()),
            ID_LOW => ("Low".into(), "EQ".into()),
            ID_MID_GAIN => ("Mid Gain".into(), "EQ".into()),
            ID_MID_FREQ => ("Mid Freq".into(), "EQ".into()),
            ID_HIGH => ("High".into(), "EQ".into()),
            ID_MIX => (match self.display_mode() { DisplayMode::Feel => "Blend", DisplayMode::Specs => "Mix" }.into(), "Output".into()),
            _ => ("Unknown".into(), String::new()),
        }
    }
    pub fn format_value(&self, id: u32, v: f64) -> String {
        let m = self.display_mode();
        match id {
            ID_DISPLAY_MODE => DisplayMode::from_index(v.round() as u32).label().into(),
            ID_BYPASS => format_bypass(v >= 0.5, m).into(),
            ID_INPUT => format_input(v.round() as u32, m).into(),
            ID_LOW => format_shelf(v, m, ["Hollow", "Trim"], ["Warm", "Heavy"]),
            ID_MID_GAIN => format_shelf(v, m, ["Scoop", "Dip"], ["Push", "Bite"]),
            ID_MID_FREQ => format_mid_freq(v.round() as u32, m),
            ID_HIGH => format_shelf(v, m, ["Dark", "Soft"], ["Air", "Glass"]),
            ID_MIX => format_mix(v, m),
            _ => format!("{v:.2}"),
        }
    }
    pub fn parse_text(&self, id: u32, text: &CStr) -> Option<f64> {
        let raw = text.to_str().ok()?.trim(); if raw.is_empty() { return None; }
        let l = raw.to_ascii_lowercase();
        match id {
            ID_DISPLAY_MODE => return match l.as_str() { "feel" | "0" => Some(0.0), "specs" | "1" => Some(1.0), _ => None },
            ID_BYPASS => return match l.as_str() { "in" | "active" | "off" | "0" => Some(0.0), "byp" | "bypass" | "bypassed" | "on" | "1" => Some(1.0), _ => None },
            ID_INPUT => return if l.contains("20") || l == "drive" { Some(2.0) } else if l.contains("10") || l == "warm" { Some(1.0) } else if l.contains('0') || l == "line" { Some(0.0) } else { None },
            ID_MID_FREQ if l == "off" => return Some(0.0),
            _ => {}
        }
        let cleaned = l.trim_end_matches("khz").trim_end_matches("hz").trim_end_matches("db").trim_end_matches('%').trim();
        let num: f64 = cleaned.parse().ok()?;
        let m = PARAMS[index_of_id(id)?];
        let v = if id == ID_MID_FREQ {
            let hz = if l.ends_with("khz") { num * 1000.0 } else { num };
            MID_FREQ_HZ.iter().enumerate().skip(1).min_by(|a, b| (a.1 - hz).abs().total_cmp(&(b.1 - hz).abs())).map(|(i, _)| i as f64).unwrap_or(0.0)
        } else if id == ID_MIX && l.ends_with('%') { num / 100.0 } else { num };
        Some(v.clamp(m.min, m.max))
    }
    pub fn serialize_state(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + PARAM_COUNT * 8); out.extend_from_slice(b"CN3C"); out.extend_from_slice(&1_u32.to_le_bytes());
        for i in 0..PARAM_COUNT { out.extend_from_slice(&self.get_by_index(i).to_le_bytes()); } out
    }
    pub fn deserialize_state(&self, bytes: &[u8]) -> bool {
        if bytes.len() < 8 + PARAM_COUNT * 8 || &bytes[0..4] != b"CN3C" || u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) != 1 { return false; }
        for i in 0..PARAM_COUNT { let mut a = [0u8; 8]; a.copy_from_slice(&bytes[8 + i * 8..16 + i * 8]); self.set(PARAMS[i].id, f64::from_le_bytes(a)); } true
    }
}
