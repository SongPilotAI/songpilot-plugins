//! Atomic parameter bank and FEEL/SPECS formatting for Short Fuse.

use std::ffi::CStr;
use std::sync::atomic::{AtomicU64, Ordering};
use short_fuse_dsp::feel::{format_attack, format_bypass, format_input, format_link, format_mix, format_output, format_ratio, format_release, DisplayMode};
use short_fuse_dsp::ShortFuseParams;

pub const PARAM_COUNT: usize = 9;
pub const ID_DISPLAY_MODE: u32 = 0;
pub const ID_BYPASS: u32 = 1;
pub const ID_INPUT: u32 = 2;
pub const ID_OUTPUT: u32 = 3;
pub const ID_ATTACK: u32 = 4;
pub const ID_RELEASE: u32 = 5;
pub const ID_RATIO: u32 = 6;
pub const ID_LINK: u32 = 7;
pub const ID_MIX: u32 = 8;

#[derive(Clone, Copy, Debug)]
pub struct ParamMeta { pub id: u32, pub min: f64, pub max: f64, pub default: f64, pub stepped: bool, pub is_bypass: bool, pub is_enum: bool }

pub const PARAMS: [ParamMeta; PARAM_COUNT] = [
    ParamMeta { id: ID_DISPLAY_MODE, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_BYPASS, min: 0.0, max: 1.0, default: 0.0, stepped: true, is_bypass: true, is_enum: false },
    ParamMeta { id: ID_INPUT, min: 0.0, max: 10.0, default: 5.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_OUTPUT, min: 0.0, max: 10.0, default: 5.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_ATTACK, min: 1.0, max: 9.0, default: 4.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_RELEASE, min: 1.0, max: 9.0, default: 6.0, stepped: false, is_bypass: false, is_enum: false },
    ParamMeta { id: ID_RATIO, min: 0.0, max: 5.0, default: 1.0, stepped: true, is_bypass: false, is_enum: true },
    ParamMeta { id: ID_LINK, min: 0.0, max: 1.0, default: 1.0, stepped: true, is_bypass: false, is_enum: true },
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
    pub fn to_params(&self) -> ShortFuseParams {
        ShortFuseParams {
            bypass: self.get_by_index(1) >= 0.5, input: self.get_by_index(2), output: self.get_by_index(3),
            attack: self.get_by_index(4), release: self.get_by_index(5), ratio_idx: self.get_by_index(6).round() as u32,
            link: self.get_by_index(7) >= 0.5, mix: self.get_by_index(8),
        }
    }
    pub fn param_name_and_module(&self, id: u32) -> (String, String) {
        match id {
            ID_DISPLAY_MODE => ("Display Mode".into(), "Global".into()),
            ID_BYPASS => ("Bypass".into(), "Global".into()),
            ID_INPUT => ("Input".into(), "Gain".into()),
            ID_OUTPUT => ("Output".into(), "Gain".into()),
            ID_ATTACK => ("Attack".into(), "Envelope".into()),
            ID_RELEASE => ("Release".into(), "Envelope".into()),
            ID_RATIO => ("Ratio".into(), "Comp".into()),
            ID_LINK => ("Link".into(), "Stereo".into()),
            ID_MIX => (match self.display_mode() { DisplayMode::Feel => "Blend", DisplayMode::Specs => "Mix" }.into(), "Output".into()),
            _ => ("Unknown".into(), String::new()),
        }
    }
    pub fn format_value(&self, id: u32, v: f64) -> String {
        let m = self.display_mode();
        match id {
            ID_DISPLAY_MODE => DisplayMode::from_index(v.round() as u32).label().into(),
            ID_BYPASS => format_bypass(v >= 0.5, m).into(),
            ID_INPUT => format_input(v, m),
            ID_OUTPUT => format_output(v, m),
            ID_ATTACK => format_attack(v, m),
            ID_RELEASE => format_release(v, m),
            ID_RATIO => format_ratio(v.round() as u32, m),
            ID_LINK => format_link(v >= 0.5, m).into(),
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
            ID_LINK => return match l.as_str() { "dual" | "0" => Some(0.0), "stereo" | "link" | "1" => Some(1.0), _ => None },
            ID_RATIO => return match l.as_str() { "1:1" | "1" | "coast" => Some(0.0), "4:1" | "4" | "firm" => Some(1.0), "8:1" | "8" | "bite" => Some(2.0), "12:1" | "12" | "crush" => Some(3.0), "20:1" | "20" | "brick" => Some(4.0), "all" | "detonate" | "5" => Some(5.0), _ => None },
            _ => {}
        }
        let num: f64 = l.trim_end_matches('%').trim().parse().ok()?;
        let m = PARAMS[index_of_id(id)?];
        let v = if id == ID_MIX && l.ends_with('%') { num / 100.0 } else { num };
        Some(v.clamp(m.min, m.max))
    }
    pub fn serialize_state(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + PARAM_COUNT * 8); out.extend_from_slice(b"SFFL"); out.extend_from_slice(&1_u32.to_le_bytes());
        for i in 0..PARAM_COUNT { out.extend_from_slice(&self.get_by_index(i).to_le_bytes()); } out
    }
    pub fn deserialize_state(&self, bytes: &[u8]) -> bool {
        if bytes.len() < 8 + PARAM_COUNT * 8 || &bytes[0..4] != b"SFFL" || u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) != 1 { return false; }
        for i in 0..PARAM_COUNT { let mut a = [0u8; 8]; a.copy_from_slice(&bytes[8 + i * 8..16 + i * 8]); self.set(PARAMS[i].id, f64::from_le_bytes(a)); } true
    }
}
