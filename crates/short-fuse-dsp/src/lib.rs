//! Short Fuse: pure-MIT dual-channel FET limiting amplifier DSP core.
//!
//! Zero hardware vendor or model trademarks appear in this crate.

pub mod feel;

use serde::{Deserialize, Serialize};
use sp_dsp::{shape_h2345, Biquad64, HarmonicCoeffs, Oversampler4x, Smoother};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ShortFuseParams {
    pub input: f64,     // 0..10
    pub output: f64,    // 0..10
    pub attack: f64,    // 1..9 (1=slow, 9=fast)
    pub release: f64,   // 1..9 (1=slow, 9=fast)
    pub ratio_idx: u32, // 0=1:1, 1=4:1, 2=8:1, 3=12:1, 4=20:1, 5=ALL
    pub link: bool,
    pub mix: f64,
    pub bypass: bool,
}

impl Default for ShortFuseParams {
    fn default() -> Self {
        Self { input: 5.0, output: 5.0, attack: 4.0, release: 6.0, ratio_idx: 1, link: true, mix: 1.0, bypass: false }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ShortFuseCalibration {
    pub unity_trim_db: f64,
    pub in_offset_db: f64,
    pub in_span_db: f64,
    pub in_taper_pow: f64,
    pub out_offset_db: f64,
    pub out_span_db: f64,
    pub out_taper_pow: f64,
    pub ratios: [f64; 6],
    pub ratio_thr_db: [f64; 6],
    pub ratio_knee_db: [f64; 6],
    pub ratio_gain_offset_db: [f64; 6],
    pub attack_slow_ms: f64,
    pub attack_fast_ms: f64,
    pub release_slow_ms: f64,
    pub release_fast_ms: f64,
    pub all_mode_drive_boost: f64,
    pub all_mode_attack_mult: f64,
    pub core_drive: f64,
    pub core_even: f64,
    pub core_odd: f64,
    pub use_harmonic_core: bool,
    pub h_core: [f64; 5],
    pub h_gr_c: [f64; 4],
    pub h_all_c: [f64; 4],
    pub h_atk_c: [f64; 4],
    pub h_fast_rel_c: [f64; 4],
    pub h_in_c: [f64; 4],
}

impl Default for ShortFuseCalibration {
    fn default() -> Self {
        Self {
            unity_trim_db: 0.0,
            in_offset_db: -24.0,
            in_span_db: 48.0,
            in_taper_pow: 1.0,
            out_offset_db: -24.0,
            out_span_db: 48.0,
            out_taper_pow: 1.0,
            ratios: [1.0, 4.0, 8.0, 12.0, 20.0, 40.0],
            ratio_thr_db: [0.0, -20.0, -18.0, -16.0, -14.0, -14.0],
            ratio_knee_db: [0.0, 6.0, 4.0, 3.0, 2.0, 1.5],
            ratio_gain_offset_db: [0.0; 6],
            attack_slow_ms: 0.8,
            attack_fast_ms: 0.02,
            release_slow_ms: 1100.0,
            release_fast_ms: 50.0,
            all_mode_drive_boost: 1.5,
            all_mode_attack_mult: 1.5,
            core_drive: 0.25,
            core_even: 0.12,
            core_odd: 0.06,
            use_harmonic_core: false,
            h_core: [0.0; 5],
            h_gr_c: [0.0; 4],
            h_all_c: [0.0; 4],
            h_atk_c: [0.0; 4],
            h_fast_rel_c: [0.0; 4],
            h_in_c: [0.0; 4],
        }
    }
}

pub struct ShortFuseDsp {
    sr: f64,
    params: ShortFuseParams,
    cal: ShortFuseCalibration,
    in_smooth: Smoother,
    out_smooth: Smoother,
    mix_smooth: Smoother,
    bypass_smooth: Smoother,
    os_l: Oversampler4x,
    os_r: Oversampler4x,
    dry_os_l: Oversampler4x,
    dry_os_r: Oversampler4x,
    dc_l: Biquad64,
    dc_r: Biquad64,
    env_l: f64,
    env_r: f64,
    last_gr_db: f64,
}

impl ShortFuseDsp {
    pub fn new(sr: f64) -> Self {
        let sr = sr.max(1_000.0);
        let mut d = Self {
            sr,
            params: ShortFuseParams::default(),
            cal: ShortFuseCalibration::default(),
            in_smooth: Smoother::new(sr, 10.0, 1.0),
            out_smooth: Smoother::new(sr, 10.0, 1.0),
            mix_smooth: Smoother::new(sr, 10.0, 1.0),
            bypass_smooth: Smoother::new(sr, 10.0, 0.0),
            os_l: Oversampler4x::new(),
            os_r: Oversampler4x::new(),
            dry_os_l: Oversampler4x::new(),
            dry_os_r: Oversampler4x::new(),
            dc_l: Biquad64::one_pole_highpass(sr, 3.0),
            dc_r: Biquad64::one_pole_highpass(sr, 3.0),
            env_l: 0.0,
            env_r: 0.0,
            last_gr_db: 0.0,
        };
        d.update_coeffs();
        d.snap_smoothers();
        d
    }
    pub fn set_sample_rate(&mut self, sr: f64) {
        self.sr = sr.max(1_000.0);
        self.in_smooth.prepare(self.sr, 10.0);
        self.out_smooth.prepare(self.sr, 10.0);
        self.mix_smooth.prepare(self.sr, 10.0);
        self.bypass_smooth.prepare(self.sr, 10.0);
        self.dc_l = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.dc_r = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.update_coeffs();
        self.reset();
    }
    pub fn set_params(&mut self, p: ShortFuseParams) { self.params = p; self.update_coeffs(); }
    pub fn set_calibration(&mut self, c: ShortFuseCalibration) { self.cal = c; self.update_coeffs(); }
    pub fn last_gr_db(&self) -> f64 { self.last_gr_db }
    fn in_lin(&self) -> f64 {
        let u = (self.params.input.clamp(0.0, 10.0) / 10.0).powf(self.cal.in_taper_pow.max(0.25));
        let db = self.cal.in_offset_db + u * self.cal.in_span_db;
        10.0_f64.powf(db / 20.0)
    }
    fn out_lin(&self) -> f64 {
        let ri = (self.params.ratio_idx as usize).min(5);
        let u = (self.params.output.clamp(0.0, 10.0) / 10.0).powf(self.cal.out_taper_pow.max(0.25));
        let db = self.cal.unity_trim_db + self.cal.out_offset_db + u * self.cal.out_span_db + self.cal.ratio_gain_offset_db[ri];
        10.0_f64.powf(db / 20.0)
    }
    pub fn update_coeffs(&mut self) {
        self.in_smooth.set_target(self.in_lin());
        self.out_smooth.set_target(self.out_lin());
        self.mix_smooth.set_target(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.set_target(if self.params.bypass { 1.0 } else { 0.0 });
    }
    pub fn snap_smoothers(&mut self) {
        self.in_smooth.reset(self.in_lin());
        self.out_smooth.reset(self.out_lin());
        self.mix_smooth.reset(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.reset(if self.params.bypass { 1.0 } else { 0.0 });
    }
    pub fn reset(&mut self) {
        self.os_l.reset(); self.os_r.reset(); self.dry_os_l.reset(); self.dry_os_r.reset(); self.dc_l.reset(); self.dc_r.reset();
        self.env_l = 0.0; self.env_r = 0.0; self.last_gr_db = 0.0;
        self.snap_smoothers();
    }
    #[inline] fn coeff_ms(sr: f64, ms: f64) -> f64 { (-1.0 / (ms.max(0.01) * 0.001 * sr)).exp() }
    #[inline] fn log_interp(slow: f64, fast: f64, norm01: f64) -> f64 {
        let t = norm01.clamp(0.0, 1.0);
        let lo = slow.max(0.01);
        let hi = fast.max(0.01);
        lo * (hi / lo).powf(t)
    }
    #[inline] fn static_gr_db(level_db: f64, thr_db: f64, ratio: f64, knee: f64) -> f64 {
        if ratio <= 1.001 { return 0.0; }
        let slope = 1.0 - 1.0 / ratio;
        let over = level_db - thr_db;
        if knee <= 0.01 { over.max(0.0) * slope }
        else if 2.0 * over <= -knee { 0.0 }
        else if 2.0 * over >= knee { over * slope }
        else { let x = over + knee * 0.5; slope * x * x / (2.0 * knee) }
    }
    #[inline]
    fn fet_shape(x: f64, k: f64, even: f64, odd: f64) -> f64 {
        let mut y = if k <= 1e-6 {
            x
        } else {
            let t = (k * x).tanh();
            t / k + even * (t * t) / k
        };
        if odd > 1e-8 {
            let c = odd.clamp(0.0, 1.5);
            y = (y - c * (x * x * x) / (1.0 + 0.5 * x * x)).clamp(-1.5, 1.5);
        }
        y
    }
    #[inline]
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        let ri = (self.params.ratio_idx as usize).min(5);
        let ratio = self.cal.ratios[ri].max(1.0);
        let thr = self.cal.ratio_thr_db[ri];
        let knee = self.cal.ratio_knee_db[ri];
        let is_all = ri == 5;
        let atk_ms = Self::log_interp(self.cal.attack_slow_ms, self.cal.attack_fast_ms, (self.params.attack - 1.0) / 8.0)
            * if is_all { self.cal.all_mode_attack_mult } else { 1.0 };
        let rel_ms = Self::log_interp(self.cal.release_slow_ms, self.cal.release_fast_ms, (self.params.release - 1.0) / 8.0);
        let atk_c = Self::coeff_ms(self.sr, atk_ms);
        let rel_c = Self::coeff_ms(self.sr, rel_ms);
        let drive = (self.cal.core_drive * if is_all { self.cal.all_mode_drive_boost } else { 1.0 }).max(0.0);
        let even = self.cal.core_even;
        let odd = self.cal.core_odd * if is_all { self.cal.all_mode_drive_boost } else { 1.0 };
        let use_core = self.cal.use_harmonic_core;
        let all_f = if is_all { 1.0 } else { 0.0 };
        let atk_f = ((self.params.attack - 1.0) / 8.0).clamp(0.0, 1.0);
        let rel_f = ((self.params.release - 1.0) / 8.0).clamp(0.0, 1.0);
        let in_f = ((self.params.input.clamp(0.0, 10.0) - 5.0) / 5.0).clamp(-1.0, 1.0);
        let mut max_gr = 0.0_f64;

        for i in 0..n {
            let (dl, dr) = (left[i] as f64, right[i] as f64);
            let dl_aligned = self.dry_os_l.passthrough(dl);
            let dr_aligned = self.dry_os_r.passthrough(dr);
            let (ing, outg, mix, byp) = (self.in_smooth.next(), self.out_smooth.next(), self.mix_smooth.next(), self.bypass_smooth.next());
            let (xl, xr) = (dl * ing, dr * ing);
            let (gl, gr) = if self.params.link {
                let det = xl.abs().max(xr.abs()).max(1e-9);
                let tgt = Self::static_gr_db(20.0 * det.log10(), thr, ratio, knee);
                let c = if tgt > self.env_l { atk_c } else { rel_c };
                self.env_l = c * self.env_l + (1.0 - c) * tgt;
                self.env_r = self.env_l;
                (self.env_l, self.env_r)
            } else {
                let tl = Self::static_gr_db(20.0 * xl.abs().max(1e-9).log10(), thr, ratio, knee);
                let tr = Self::static_gr_db(20.0 * xr.abs().max(1e-9).log10(), thr, ratio, knee);
                let cl = if tl > self.env_l { atk_c } else { rel_c };
                let cr = if tr > self.env_r { atk_c } else { rel_c };
                self.env_l = cl * self.env_l + (1.0 - cl) * tl;
                self.env_r = cr * self.env_r + (1.0 - cr) * tr;
                (self.env_l, self.env_r)
            };
            max_gr = max_gr.max(gl).max(gr);
            let (wl, wr) = if use_core {
                let gl_s = (gl / 10.0).clamp(0.0, 2.5);
                let gr_s = (gr / 10.0).clamp(0.0, 2.5);
                let hc_l = HarmonicCoeffs {
                    k_tanh: (self.cal.h_core[0] * if is_all { self.cal.all_mode_drive_boost } else { 1.0 }).max(0.0),
                    c2: self.cal.h_core[1] + self.cal.h_gr_c[0] * gl_s + self.cal.h_all_c[0] * all_f + self.cal.h_atk_c[0] * atk_f * gl_s + self.cal.h_fast_rel_c[0] * rel_f * gl_s + self.cal.h_in_c[0] * in_f,
                    c3: self.cal.h_core[2] + self.cal.h_gr_c[1] * gl_s + self.cal.h_all_c[1] * all_f + self.cal.h_atk_c[1] * atk_f * gl_s + self.cal.h_fast_rel_c[1] * rel_f * gl_s + self.cal.h_in_c[1] * in_f,
                    c4: self.cal.h_core[3] + self.cal.h_gr_c[2] * gl_s + self.cal.h_all_c[2] * all_f + self.cal.h_atk_c[2] * atk_f * gl_s + self.cal.h_fast_rel_c[2] * rel_f * gl_s + self.cal.h_in_c[2] * in_f,
                    c5: self.cal.h_core[4] + self.cal.h_gr_c[3] * gl_s + self.cal.h_all_c[3] * all_f + self.cal.h_atk_c[3] * atk_f * gl_s + self.cal.h_fast_rel_c[3] * rel_f * gl_s + self.cal.h_in_c[3] * in_f,
                };
                let hc_r = HarmonicCoeffs {
                    k_tanh: hc_l.k_tanh,
                    c2: self.cal.h_core[1] + self.cal.h_gr_c[0] * gr_s + self.cal.h_all_c[0] * all_f + self.cal.h_atk_c[0] * atk_f * gr_s + self.cal.h_fast_rel_c[0] * rel_f * gr_s + self.cal.h_in_c[0] * in_f,
                    c3: self.cal.h_core[2] + self.cal.h_gr_c[1] * gr_s + self.cal.h_all_c[1] * all_f + self.cal.h_atk_c[1] * atk_f * gr_s + self.cal.h_fast_rel_c[1] * rel_f * gr_s + self.cal.h_in_c[1] * in_f,
                    c4: self.cal.h_core[3] + self.cal.h_gr_c[2] * gr_s + self.cal.h_all_c[2] * all_f + self.cal.h_atk_c[2] * atk_f * gr_s + self.cal.h_fast_rel_c[2] * rel_f * gr_s + self.cal.h_in_c[2] * in_f,
                    c5: self.cal.h_core[4] + self.cal.h_gr_c[3] * gr_s + self.cal.h_all_c[3] * all_f + self.cal.h_atk_c[3] * atk_f * gr_s + self.cal.h_fast_rel_c[3] * rel_f * gr_s + self.cal.h_in_c[3] * in_f,
                };
                (
                    self.dc_l.process_sample(self.os_l.process_sample(xl * 10.0_f64.powf(-gl / 20.0), |s| shape_h2345(s * 2.0, hc_l) * 0.5)) * outg,
                    self.dc_r.process_sample(self.os_r.process_sample(xr * 10.0_f64.powf(-gr / 20.0), |s| shape_h2345(s * 2.0, hc_r) * 0.5)) * outg,
                )
            } else {
                (
                    (self.dc_l.process_sample(self.os_l.process_sample(xl * 10.0_f64.powf(-gl / 20.0), |s| Self::fet_shape(s, drive, even, odd))) * outg).clamp(-1.0, 1.0),
                    (self.dc_r.process_sample(self.os_r.process_sample(xr * 10.0_f64.powf(-gr / 20.0), |s| Self::fet_shape(s, drive, even, odd))) * outg).clamp(-1.0, 1.0),
                )
            };
            left[i] = ((dl_aligned * (1.0 - mix) + wl * mix) * (1.0 - byp) + dl * byp) as f32;
            right[i] = ((dr_aligned * (1.0 - mix) + wr * mix) * (1.0 - byp) + dr * byp) as f32;
        }
        self.last_gr_db = max_gr;
    }
}
