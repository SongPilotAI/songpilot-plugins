//! Glue Factory: pure-MIT stereo VCA bus compressor DSP core.
//!
//! Uses classical soft-knee RMS/peak-linked VCA compression and a dual-time-constant
//! Auto release modeled on the classic passive RC network (`91k || 0.47 uF` in series
//! with `750k || 6.8 uF`, ~42.8 ms fast and ~5.1 s slow).
//! Zero hardware vendor or model trademarks appear in this crate.

pub mod feel;

use serde::{Deserialize, Serialize};
use sp_dsp::{shape_h2345, Biquad64, HarmonicCoeffs, Oversampler4x, Smoother};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GlueFactoryParams {
    pub threshold_db: f64, // -15..+15 dB
    pub ratio_idx: u32,    // 0=2:1, 1=4:1, 2=10:1
    pub attack_idx: u32,   // 0..5 (0.1, 0.3, 1, 3, 10, 30 ms)
    pub release_idx: u32,  // 0..4 (0.1, 0.3, 0.6, 1.2, Auto)
    pub makeup_db: f64,    // -5..+15 dB
    pub sc_hpf: bool,
    pub mix: f64,
    pub bypass: bool,
}

impl Default for GlueFactoryParams {
    fn default() -> Self {
        Self { threshold_db: 0.0, ratio_idx: 1, attack_idx: 4, release_idx: 4, makeup_db: 0.0, sc_hpf: false, mix: 1.0, bypass: false }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GlueFactoryCalibration {
    pub unity_trim_db: f64,
    pub thr_offset_db: f64,
    pub thr_scale: f64,
    pub makeup_scale: f64,
    pub knee_db: f64,
    pub ratio_knee_db: [f64; 3],
    pub ratios: [f64; 3],
    pub ratio_thr_offsets_db: [f64; 3],
    pub attack_ms: [f64; 6],
    pub release_ms: [f64; 4],
    pub auto_rel_fast_ms: f64,
    pub auto_rel_slow_ms: f64,
    pub auto_slow_atk_ms: f64,
    pub auto_slow_weight: f64,
    pub sc_hpf_hz: f64,
    pub slow_atk_thr_offset_db: f64,
    pub core_drive: f64,
    pub core_even: f64,
    pub core_odd: f64,
    pub fast_rel_h2_drive: f64,
    pub fast_rel_h3_drive: f64,
    pub use_rms_detector: bool,
    pub use_harmonic_core: bool,
    pub h_core: [f64; 5],
    pub h_gr_c: [f64; 4],
    pub h_fast_rel_c: [f64; 4],
}

impl Default for GlueFactoryCalibration {
    fn default() -> Self {
        Self {
            unity_trim_db: 0.0,
            thr_offset_db: -20.0,
            thr_scale: 1.0,
            makeup_scale: 1.0,
            knee_db: 6.0,
            ratio_knee_db: [8.0, 6.0, 4.0],
            ratios: [2.0, 4.0, 10.0],
            ratio_thr_offsets_db: [-2.0, 0.0, 2.0],
            attack_ms: [0.1, 0.3, 1.0, 3.0, 10.0, 30.0],
            release_ms: [100.0, 300.0, 600.0, 1200.0],
            auto_rel_fast_ms: 42.8,
            auto_rel_slow_ms: 5100.0,
            auto_slow_atk_ms: 60.0,
            auto_slow_weight: 0.45,
            sc_hpf_hz: 100.0,
            slow_atk_thr_offset_db: 0.0,
            core_drive: 0.03,
            core_even: 0.02,
            core_odd: 0.01,
            fast_rel_h2_drive: 0.01,
            fast_rel_h3_drive: 0.005,
            use_rms_detector: true,
            use_harmonic_core: false,
            h_core: [0.0; 5],
            h_gr_c: [0.0; 4],
            h_fast_rel_c: [0.0; 4],
        }
    }
}

pub struct GlueFactoryDsp {
    sr: f64,
    params: GlueFactoryParams,
    cal: GlueFactoryCalibration,
    makeup_smooth: Smoother,
    mix_smooth: Smoother,
    bypass_smooth: Smoother,
    sc_l: Biquad64,
    sc_r: Biquad64,
    os_l: Oversampler4x,
    os_r: Oversampler4x,
    dry_os_l: Oversampler4x,
    dry_os_r: Oversampler4x,
    dc_l: Biquad64,
    dc_r: Biquad64,
    env_rms_sq: f64,
    env_db: f64,
    auto_slow_db: f64,
    last_gr_db: f64,
}

impl GlueFactoryDsp {
    pub fn new(sr: f64) -> Self {
        let sr = sr.max(1_000.0);
        let mut d = Self {
            sr,
            params: GlueFactoryParams::default(),
            cal: GlueFactoryCalibration::default(),
            makeup_smooth: Smoother::new(sr, 10.0, 1.0),
            mix_smooth: Smoother::new(sr, 10.0, 1.0),
            bypass_smooth: Smoother::new(sr, 10.0, 0.0),
            sc_l: Biquad64::identity(),
            sc_r: Biquad64::identity(),
            os_l: Oversampler4x::new(),
            os_r: Oversampler4x::new(),
            dry_os_l: Oversampler4x::new(),
            dry_os_r: Oversampler4x::new(),
            dc_l: Biquad64::one_pole_highpass(sr, 3.0),
            dc_r: Biquad64::one_pole_highpass(sr, 3.0),
            env_rms_sq: 0.0,
            env_db: 0.0,
            auto_slow_db: 0.0,
            last_gr_db: 0.0,
        };
        d.update_coeffs();
        d.snap_smoothers();
        d
    }
    pub fn set_sample_rate(&mut self, sr: f64) {
        self.sr = sr.max(1_000.0);
        self.makeup_smooth.prepare(self.sr, 10.0);
        self.mix_smooth.prepare(self.sr, 10.0);
        self.bypass_smooth.prepare(self.sr, 10.0);
        self.dc_l = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.dc_r = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.update_coeffs();
        self.reset();
    }
    pub fn set_params(&mut self, p: GlueFactoryParams) { self.params = p; self.update_coeffs(); }
    pub fn set_calibration(&mut self, c: GlueFactoryCalibration) { self.cal = c; self.update_coeffs(); }
    pub fn last_gr_db(&self) -> f64 { self.last_gr_db }
    fn first_order_hpf(sr: f64, f_hz: f64) -> Biquad64 {
        let nyq = (sr * 0.48).max(20.0);
        let t = (std::f64::consts::PI * f_hz.clamp(10.0, nyq) / sr).tan();
        Biquad64::from_coeffs(1.0, -1.0, 0.0, 1.0 + t, t - 1.0, 0.0)
    }
    fn makeup_lin(&self) -> f64 {
        10.0_f64.powf((self.cal.unity_trim_db + self.params.makeup_db.clamp(-5.0, 15.0) * self.cal.makeup_scale) / 20.0)
    }
    pub fn update_coeffs(&mut self) {
        self.makeup_smooth.set_target(self.makeup_lin());
        self.mix_smooth.set_target(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.set_target(if self.params.bypass { 1.0 } else { 0.0 });
        let sc = if self.params.sc_hpf { Self::first_order_hpf(self.sr, self.cal.sc_hpf_hz) } else { Biquad64::identity() };
        self.sc_l.set_coeffs_keep_state(&sc);
        self.sc_r.set_coeffs_keep_state(&sc);
    }
    pub fn snap_smoothers(&mut self) {
        self.makeup_smooth.reset(self.makeup_lin());
        self.mix_smooth.reset(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.reset(if self.params.bypass { 1.0 } else { 0.0 });
    }
    pub fn reset(&mut self) {
        self.sc_l.reset(); self.sc_r.reset(); self.os_l.reset(); self.os_r.reset(); self.dry_os_l.reset(); self.dry_os_r.reset(); self.dc_l.reset(); self.dc_r.reset();
        self.env_rms_sq = 0.0;
        self.env_db = 0.0; self.auto_slow_db = 0.0; self.last_gr_db = 0.0;
        self.snap_smoothers();
    }
    #[inline]
    fn core_shape(x: f64, k: f64, even: f64, odd: f64) -> f64 {
        let mut y = if k <= 1e-6 {
            x
        } else {
            let t = (k * x).tanh();
            t / k + even * (t * t) / k
        };
        if odd > 1e-8 {
            let c = odd.clamp(0.0, 1.5);
            y = (y - c * (x * x * x)).clamp(-1.5, 1.5);
        }
        y
    }
    #[inline] fn coeff_ms(sr: f64, ms: f64) -> f64 { (-1.0 / (ms.max(0.05) * 0.001 * sr)).exp() }
    #[inline] fn static_gr_db(level_db: f64, thr_db: f64, ratio: f64, knee: f64) -> f64 {
        let slope = 1.0 - 1.0 / ratio.max(1.0);
        let over = level_db - thr_db;
        if knee <= 0.01 { over.max(0.0) * slope }
        else if 2.0 * over <= -knee { 0.0 }
        else if 2.0 * over >= knee { over * slope }
        else { let x = over + knee * 0.5; slope * x * x / (2.0 * knee) }
    }
    #[inline]
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        let ri = (self.params.ratio_idx as usize).min(2);
        let ratio = self.cal.ratios[ri].max(1.0);
        let atk_ms_val = self.cal.attack_ms[(self.params.attack_idx as usize).min(5)];
        let thr_db = self.cal.thr_offset_db
            + self.params.threshold_db.clamp(-15.0, 15.0) * self.cal.thr_scale
            + self.cal.ratio_thr_offsets_db[ri]
            + self.cal.slow_atk_thr_offset_db * (atk_ms_val / 30.0);
        let atk_c = Self::coeff_ms(self.sr, atk_ms_val);
        let is_auto = self.params.release_idx >= 4;
        let rel_c = if is_auto { Self::coeff_ms(self.sr, self.cal.auto_rel_fast_ms) } else { Self::coeff_ms(self.sr, self.cal.release_ms[self.params.release_idx as usize]) };
        let slow_atk = Self::coeff_ms(self.sr, self.cal.auto_slow_atk_ms.max(1.0));
        let slow_rel = Self::coeff_ms(self.sr, self.cal.auto_rel_slow_ms);
        let slow_weight = self.cal.auto_slow_weight.clamp(0.0, 1.0);
        let (drive, even, odd) = (self.cal.core_drive.max(0.0), self.cal.core_even, self.cal.core_odd);
        let fast_rel_boost = if !is_auto && self.params.release_idx == 0 { 1.0 } else { 0.0 };
        let fr_h2 = self.cal.fast_rel_h2_drive * fast_rel_boost;
        let fr_h3 = self.cal.fast_rel_h3_drive * fast_rel_boost;
        let knee = if self.cal.ratio_knee_db[ri] > 0.0 { self.cal.ratio_knee_db[ri] } else { self.cal.knee_db };
        let det_c = Self::coeff_ms(self.sr, 2.0);
        let use_rms = self.cal.use_rms_detector;
        let use_core = self.cal.use_harmonic_core;
        let mut max_gr = 0.0_f64;
        for i in 0..n {
            let (dl, dr) = (left[i] as f64, right[i] as f64);
            let dl_aligned = self.dry_os_l.passthrough(dl);
            let dr_aligned = self.dry_os_r.passthrough(dr);
            let (mk, mix, byp) = (self.makeup_smooth.next(), self.mix_smooth.next(), self.bypass_smooth.next());
            let pk = self.sc_l.process_sample(dl).abs().max(self.sc_r.process_sample(dr).abs());
            self.env_rms_sq = det_c * self.env_rms_sq + (1.0 - det_c) * (pk * pk);
            let lvl_db = if use_rms {
                10.0 * self.env_rms_sq.max(1e-18).log10()
            } else {
                20.0 * pk.max(1e-9).log10()
            };
            let target_gr = Self::static_gr_db(lvl_db, thr_db, ratio, knee);
            if is_auto {
                let sc = if target_gr > self.auto_slow_db { slow_atk } else { slow_rel };
                self.auto_slow_db = sc * self.auto_slow_db + (1.0 - sc) * target_gr;
                let eff = target_gr.max(self.auto_slow_db * slow_weight);
                let c = if eff > self.env_db { atk_c } else { rel_c };
                self.env_db = c * self.env_db + (1.0 - c) * eff;
            } else {
                let c = if target_gr > self.env_db { atk_c } else { rel_c };
                self.env_db = c * self.env_db + (1.0 - c) * target_gr;
            }
            if self.env_db > max_gr { max_gr = self.env_db; }
            let cg = 10.0_f64.powf(-self.env_db / 20.0);
            let gr_s = (self.env_db / 10.0).clamp(0.0, 2.0);
            let (wl, wr) = if use_core {
                let fr_s = fast_rel_boost * gr_s;
                let hc = HarmonicCoeffs {
                    k_tanh: self.cal.h_core[0].max(0.0),
                    c2: self.cal.h_core[1] + self.cal.h_gr_c[0] * gr_s + self.cal.h_fast_rel_c[0] * fr_s,
                    c3: self.cal.h_core[2] + self.cal.h_gr_c[1] * gr_s + self.cal.h_fast_rel_c[1] * fr_s,
                    c4: self.cal.h_core[3] + self.cal.h_gr_c[2] * gr_s + self.cal.h_fast_rel_c[2] * fr_s,
                    c5: self.cal.h_core[4] + self.cal.h_gr_c[3] * gr_s + self.cal.h_fast_rel_c[3] * fr_s,
                };
                (
                    self.dc_l.process_sample(self.os_l.process_sample(dl * cg, |s| shape_h2345(s * 2.0, hc) * 0.5)) * mk,
                    self.dc_r.process_sample(self.os_r.process_sample(dr * cg, |s| shape_h2345(s * 2.0, hc) * 0.5)) * mk,
                )
            } else {
                let ef_even = even + fr_h2 * gr_s;
                let ef_odd = odd + fr_h3 * gr_s;
                let ef_drv = (drive + fr_h2 * gr_s * 0.5).max(drive);
                (
                    (self.dc_l.process_sample(self.os_l.process_sample(dl * cg, |s| Self::core_shape(s, ef_drv, ef_even, ef_odd))) * mk).clamp(-1.0, 1.0),
                    (self.dc_r.process_sample(self.os_r.process_sample(dr * cg, |s| Self::core_shape(s, ef_drv, ef_even, ef_odd))) * mk).clamp(-1.0, 1.0),
                )
            };
            left[i] = ((dl_aligned * (1.0 - mix) + wl * mix) * (1.0 - byp) + dl * byp) as f32;
            right[i] = ((dr_aligned * (1.0 - mix) + wr * mix) * (1.0 - byp) + dr * byp) as f32;
        }
        self.last_gr_db = max_gr;
    }
}
