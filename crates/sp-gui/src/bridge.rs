//! Lock-free audio metering and thread-safe GUI-to-host parameter event bridge.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

use clack_plugin::events::event_types::{
    ParamGestureBeginEvent, ParamGestureEndEvent, ParamValueEvent,
};
use clack_plugin::events::io::OutputEvents;
use clack_plugin::events::Pckn;
use clack_plugin::utils::ClapId;

use crate::layout::PluginGuiSpec;

#[derive(Clone, Copy, Debug, Default)]
pub struct LiveMeters {
    pub in_rms_l: f32,
    pub in_rms_r: f32,
    pub out_rms_l: f32,
    pub out_rms_r: f32,
    pub gr_db: f32,
    pub peak_l: f32,
    pub peak_r: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SatTelemetry {
    pub drive_norm: f32,
    pub bias_norm: f32,
    pub hf_norm: f32,
    pub voicing: u32,
    pub overdrive: bool,
    pub vu_db: f32,
    pub bias_ma: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct GuiParamMeta {
    pub id: u32,
    pub min: f64,
    pub max: f64,
    pub default: f64,
    pub stepped: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum GuiParamEvent {
    Begin(u32),
    Value(u32, f64),
    End(u32),
}

/// Lock-free meter atomics + bounded GUI automation queue drained on audio/flush.
pub struct GuiBridge {
    in_rms_l: AtomicU32,
    in_rms_r: AtomicU32,
    out_rms_l: AtomicU32,
    out_rms_r: AtomicU32,
    gr_db: AtomicU32,
    peak_l: AtomicU32,
    peak_r: AtomicU32,
    dirty: AtomicBool,
    queue: Mutex<Vec<GuiParamEvent>>,
}

impl Default for GuiBridge {
    fn default() -> Self {
        Self::new()
    }
}

impl GuiBridge {
    pub fn new() -> Self {
        Self {
            in_rms_l: AtomicU32::new(0.0_f32.to_bits()),
            in_rms_r: AtomicU32::new(0.0_f32.to_bits()),
            out_rms_l: AtomicU32::new(0.0_f32.to_bits()),
            out_rms_r: AtomicU32::new(0.0_f32.to_bits()),
            gr_db: AtomicU32::new(0.0_f32.to_bits()),
            peak_l: AtomicU32::new(0.0_f32.to_bits()),
            peak_r: AtomicU32::new(0.0_f32.to_bits()),
            dirty: AtomicBool::new(false),
            queue: Mutex::new(Vec::with_capacity(64)),
        }
    }

    fn smooth_store(slot: &AtomicU32, new_val: f32, attack: f32, release: f32) {
        let cur = f32::from_bits(slot.load(Ordering::Relaxed));
        let alpha = if new_val > cur { attack } else { release };
        let next = if new_val.is_finite() {
            cur + (new_val - cur) * alpha
        } else {
            0.0
        };
        slot.store(next.max(0.0).to_bits(), Ordering::Relaxed);
    }

    /// Call from the audio thread once per block. Zero allocations.
    pub fn record_audio(
        &self,
        in_l: &[f32],
        in_r: &[f32],
        out_l: &[f32],
        out_r: &[f32],
        gr_db_override: Option<f32>,
    ) {
        let (ir_l, _) = block_rms_peak(in_l);
        let (ir_r, _) = block_rms_peak(in_r);
        let (or_l, op_l) = block_rms_peak(out_l);
        let (or_r, op_r) = block_rms_peak(out_r);

        let est_gr = match gr_db_override {
            Some(v) if v.is_finite() => v.max(0.0),
            _ => {
                let in_db = amp_to_db(0.5 * (ir_l + ir_r));
                let out_db = amp_to_db(0.5 * (or_l + or_r));
                if in_db > -55.0 {
                    (in_db - out_db).max(0.0).min(30.0)
                } else {
                    0.0
                }
            }
        };

        Self::smooth_store(&self.in_rms_l, ir_l, 0.55, 0.16);
        Self::smooth_store(&self.in_rms_r, ir_r, 0.55, 0.16);
        Self::smooth_store(&self.out_rms_l, or_l, 0.55, 0.16);
        Self::smooth_store(&self.out_rms_r, or_r, 0.55, 0.16);
        Self::smooth_store(&self.peak_l, op_l, 0.75, 0.12);
        Self::smooth_store(&self.peak_r, op_r, 0.75, 0.12);
        Self::smooth_store(&self.gr_db, est_gr, 0.50, 0.15);
    }

    pub fn meters(&self) -> LiveMeters {
        LiveMeters {
            in_rms_l: f32::from_bits(self.in_rms_l.load(Ordering::Relaxed)),
            in_rms_r: f32::from_bits(self.in_rms_r.load(Ordering::Relaxed)),
            out_rms_l: f32::from_bits(self.out_rms_l.load(Ordering::Relaxed)),
            out_rms_r: f32::from_bits(self.out_rms_r.load(Ordering::Relaxed)),
            gr_db: f32::from_bits(self.gr_db.load(Ordering::Relaxed)),
            peak_l: f32::from_bits(self.peak_l.load(Ordering::Relaxed)),
            peak_r: f32::from_bits(self.peak_r.load(Ordering::Relaxed)),
        }
    }

    pub fn push_event(&self, ev: GuiParamEvent) {
        if let Ok(mut q) = self.queue.lock() {
            if q.len() < 512 {
                q.push(ev);
            }
        }
        self.dirty.store(true, Ordering::Release);
    }

    pub fn mark_dirty(&self) {
        self.dirty.store(true, Ordering::Release);
    }

    pub fn take_dirty(&self) -> bool {
        self.dirty.swap(false, Ordering::AcqRel)
    }

    /// Drain queued GUI automation events to the CLAP host output queue.
    pub fn drain_to_clap_output(&self, output: &mut OutputEvents) {
        let Ok(mut q) = self.queue.try_lock() else {
            return;
        };
        if q.is_empty() {
            return;
        }
        for ev in q.drain(..) {
            match ev {
                GuiParamEvent::Begin(id) => {
                    let _ = output.try_push(ParamGestureBeginEvent::new(0, ClapId::new(id)));
                }
                GuiParamEvent::Value(id, val) => {
                    let _ = output.try_push(ParamValueEvent::new(
                        0,
                        ClapId::new(id),
                        Pckn::match_all(),
                        val,
                    ));
                }
                GuiParamEvent::End(id) => {
                    let _ = output.try_push(ParamGestureEndEvent::new(0, ClapId::new(id)));
                }
            }
        }
    }
}

pub fn amp_to_db(amp: f32) -> f32 {
    if amp > 1e-6 {
        20.0 * amp.log10()
    } else {
        -120.0
    }
}

fn block_rms_peak(buf: &[f32]) -> (f32, f32) {
    if buf.is_empty() {
        return (0.0, 0.0);
    }
    let mut sum = 0.0_f32;
    let mut peak = 0.0_f32;
    for &s in buf {
        let a = s.abs();
        if a.is_finite() {
            sum += s * s;
            if a > peak {
                peak = a;
            }
        }
    }
    ((sum / buf.len() as f32).sqrt(), peak)
}

/// Plugin-side adapter implemented by each of the 11 plugins.
pub trait PluginModel: Send + Sync + 'static {
    fn spec(&self) -> &'static PluginGuiSpec;
    fn get_param(&self, id: u32) -> f64;
    fn set_param(&self, id: u32, val: f64) -> f64;
    fn format_param(&self, id: u32, val: f64) -> String;
    fn param_meta(&self, id: u32) -> Option<GuiParamMeta>;
    fn display_mode_feel(&self) -> bool;
    fn set_display_mode_feel(&self, feel: bool);
    fn meters(&self) -> LiveMeters;
    fn eq_curve_db(&self, _freqs_hz: &[f32]) -> Vec<f32> {
        vec![0.0; _freqs_hz.len()]
    }
    fn sat_telemetry(&self) -> SatTelemetry {
        SatTelemetry::default()
    }
    fn bridge(&self) -> &GuiBridge;
}
