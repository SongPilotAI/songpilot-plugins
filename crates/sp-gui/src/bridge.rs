//! Lock-free audio metering and thread-safe GUI-to-host parameter event bridge.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

use clack_plugin::events::event_types::{
    ParamGestureBeginEvent, ParamGestureEndEvent, ParamValueEvent,
};
use clack_plugin::events::io::OutputEvents;
use clack_plugin::events::Pckn;
use clack_plugin::host::HostSharedHandle;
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

struct HostFlushHook {
    host: *const clap_sys::host::clap_host,
    request_flush: unsafe extern "C" fn(*const clap_sys::host::clap_host),
}

// SAFETY: Per the CLAP specification, `clap_host_params::request_flush` is safe to invoke from
// non-audio threads while the plugin instance is alive. `ClapGuiState::drop` clears this hook
// before teardown completes.
unsafe impl Send for HostFlushHook {}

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
    host_flush: Mutex<Option<HostFlushHook>>,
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
            host_flush: Mutex::new(None),
        }
    }

    pub fn attach_host(&self, host: HostSharedHandle<'_>) {
        let raw_host = host.as_raw() as *const clap_sys::host::clap_host;
        // SAFETY: `host` is a valid CLAP host handle for the lifetime of the plugin instance.
        let hook = unsafe {
            (*raw_host).get_extension.and_then(|get_ext| {
                let ptr = get_ext(raw_host, clap_sys::ext::params::CLAP_EXT_PARAMS.as_ptr());
                if ptr.is_null() {
                    return None;
                }
                let params = ptr.cast::<clap_sys::ext::params::clap_host_params>();
                (*params).request_flush.map(|request_flush| HostFlushHook {
                    host: raw_host,
                    request_flush,
                })
            })
        };
        if let Ok(mut slot) = self.host_flush.lock() {
            *slot = hook;
        }
    }

    pub fn detach_host(&self) {
        if let Ok(mut slot) = self.host_flush.lock() {
            *slot = None;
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
        let should_flush = {
            let mut q = match self.queue.lock() {
                Ok(q) => q,
                Err(_) => return,
            };
            let was_empty = q.is_empty();
            if q.len() < 512 {
                q.push(ev);
            }
            was_empty || matches!(ev, GuiParamEvent::End(_))
        };
        self.dirty.store(true, Ordering::Release);
        if should_flush {
            // Never hold `self.queue` while calling `request_flush`, since a host may call
            // `flush()` synchronously inside it. Hold `self.host_flush` so `detach_host()` waits
            // for any in-flight host call to return before teardown.
            if let Ok(slot) = self.host_flush.lock() {
                if let Some(hook) = slot.as_ref() {
                    // SAFETY: Hook was obtained from a live host and is cleared before teardown.
                    unsafe { (hook.request_flush)(hook.host) };
                }
            }
        }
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
