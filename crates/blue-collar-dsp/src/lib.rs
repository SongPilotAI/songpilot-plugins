//! Blue Collar: pure-MIT electro-optical leveling amplifier DSP core.
//!
//! Models dual-stage optical release memory (fast initial recovery + slow tail),
//! Compress/Limit curve modes, and subtle tube output harmonics.
//! Zero hardware vendor or model trademarks appear in this crate.

pub mod feel;

use serde::{Deserialize, Serialize};
use sp_dsp::{Biquad64, HarmonicCoeffs, Oversampler4x, Smoother};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct BlueCollarParams {
    pub gain: f64,           // 0..100
    pub peak_reduction: f64, // 0..100
    pub limit_mode: bool,    // false=COMP, true=LIMIT
    pub mix: f64,
    pub bypass: bool,
}

impl Default for BlueCollarParams {
    fn default() -> Self { Self { gain: 35.0, peak_reduction: 0.0, limit_mode: false, mix: 1.0, bypass: false } }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct BlueCollarCalibration {
    pub unity_trim_db: f64,
    pub gain_offset_db: f64,
    pub gain_span_db: f64,
    /// Quiescent opto-cell / sidechain-noise insertion loss at high Peak Reduction: -pr_load_db * pr^2
    pub pr_load_db: f64,
    /// Peak Reduction curve: thr_db = pr_base_db - pr_span_db * (pr / 100).powf(pr_pow)
    pub pr_base_db: f64,
    pub pr_span_db: f64,
    pub pr_pow: f64,
    pub comp_ratio: f64,
    pub comp_prog_slope: f64,
    pub limit_ratio: f64,
    pub limit_prog_slope: f64,
    pub limit_thr_offset_db: f64,
    pub knee_db: f64,
    pub limit_knee_db: f64,
    pub attack_ms: f64,
    pub rel_fast_ms: f64,
    pub rel_slow_ms: f64,
    pub rel_slow_mix: f64,
    pub core_drive: f64,
    pub core_even: f64,
    pub core_odd: f64,
    pub core_even_gr: f64,
    pub core_odd_gr: f64,
    /// Post-gain output tube HarmonicCore mode (optical cell -> Gain -> Tube flow).
    pub use_harmonic_core: bool,
    pub tube_asym: f64,
    /// Decoupled high-level tube overload saturator (engages above tube_ovl_thresh).
    pub tube_ovl_thresh: f64,
    pub tube_ovl_drive: f64,
    pub tube_ovl_asym: f64,
    pub h_core: [f64; 5],
    pub h_gr_c: [f64; 4],
    pub h_lim_c: [f64; 4],
}

impl Default for BlueCollarCalibration {
    fn default() -> Self {
        Self {
            unity_trim_db: 0.0,
            gain_offset_db: -6.0,
            gain_span_db: 40.0,
            pr_load_db: 0.0,
            pr_base_db: 20.0,
            pr_span_db: 56.0,
            pr_pow: 0.5,
            comp_ratio: 4.0,
            comp_prog_slope: 0.0,
            limit_ratio: 12.0,
            limit_prog_slope: 0.0,
            limit_thr_offset_db: 0.0,
            knee_db: 6.0,
            limit_knee_db: 4.0,
            attack_ms: 10.0,
            rel_fast_ms: 60.0,
            rel_slow_ms: 1000.0,
            rel_slow_mix: 0.4,
            core_drive: 0.12,
            core_even: 0.06,
            core_odd: 0.015,
            core_even_gr: 0.02,
            core_odd_gr: 0.01,
            use_harmonic_core: false,
            tube_asym: 0.25,
            tube_ovl_thresh: 1.5,
            tube_ovl_drive: 2.0,
            tube_ovl_asym: -0.5,
            h_core: [0.0; 5],
            h_gr_c: [0.0; 4],
            h_lim_c: [0.0; 4],
        }
    }
}

pub struct BlueCollarDsp {
    sr: f64,
    params: BlueCollarParams,
    cal: BlueCollarCalibration,
    gain_smooth: Smoother,
    mix_smooth: Smoother,
    bypass_smooth: Smoother,
    os_l: Oversampler4x,
    os_r: Oversampler4x,
    dry_os_l: Oversampler4x,
    dry_os_r: Oversampler4x,
    dc_l: Biquad64,
    dc_r: Biquad64,
    env_rms_sq: f64,
    env_fast: f64,
    env_slow: f64,
    last_gr_db: f64,
}

impl BlueCollarDsp {
    pub fn new(sr: f64) -> Self {
        let sr = sr.max(1_000.0);
        let mut d = Self {
            sr, params: BlueCollarParams::default(), cal: BlueCollarCalibration::default(),
            gain_smooth: Smoother::new(sr, 10.0, 1.0), mix_smooth: Smoother::new(sr, 10.0, 1.0), bypass_smooth: Smoother::new(sr, 10.0, 0.0),
            os_l: Oversampler4x::new(), os_r: Oversampler4x::new(),
            dry_os_l: Oversampler4x::new(), dry_os_r: Oversampler4x::new(),
            dc_l: Biquad64::one_pole_highpass(sr, 3.0), dc_r: Biquad64::one_pole_highpass(sr, 3.0),
            env_rms_sq: 0.0, env_fast: 0.0, env_slow: 0.0, last_gr_db: 0.0,
        };
        d.update_coeffs(); d.snap_smoothers(); d
    }
    pub fn set_sample_rate(&mut self, sr: f64) {
        self.sr = sr.max(1_000.0);
        self.gain_smooth.prepare(self.sr, 10.0); self.mix_smooth.prepare(self.sr, 10.0); self.bypass_smooth.prepare(self.sr, 10.0);
        self.dc_l = Biquad64::one_pole_highpass(self.sr, 3.0); self.dc_r = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.update_coeffs(); self.reset();
    }
    pub fn set_params(&mut self, p: BlueCollarParams) { self.params = p; self.update_coeffs(); }
    pub fn set_calibration(&mut self, c: BlueCollarCalibration) { self.cal = c; self.update_coeffs(); }
    pub fn last_gr_db(&self) -> f64 { self.last_gr_db }
    fn out_lin(&self) -> f64 {
        let pr = self.params.peak_reduction.clamp(0.0, 100.0) / 100.0;
        let db = self.cal.unity_trim_db
            + self.cal.gain_offset_db
            + (self.params.gain.clamp(0.0, 100.0) / 100.0) * self.cal.gain_span_db
            - self.cal.pr_load_db * pr * pr;
        10.0_f64.powf(db / 20.0)
    }
    pub fn update_coeffs(&mut self) {
        self.gain_smooth.set_target(self.out_lin());
        self.mix_smooth.set_target(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.set_target(if self.params.bypass { 1.0 } else { 0.0 });
    }
    pub fn snap_smoothers(&mut self) {
        self.gain_smooth.reset(self.out_lin()); self.mix_smooth.reset(self.params.mix.clamp(0.0, 1.0)); self.bypass_smooth.reset(if self.params.bypass { 1.0 } else { 0.0 });
    }
    pub fn reset(&mut self) { self.os_l.reset(); self.os_r.reset(); self.dry_os_l.reset(); self.dry_os_r.reset(); self.dc_l.reset(); self.dc_r.reset(); self.env_rms_sq = 0.0; self.env_fast = 0.0; self.env_slow = 0.0; self.last_gr_db = 0.0; self.snap_smoothers(); }
    #[inline] fn coeff_ms(sr: f64, ms: f64) -> f64 { (-1.0 / (ms.max(0.1) * 0.001 * sr)).exp() }
    #[inline] fn static_gr(lvl: f64, thr: f64, ratio: f64, knee: f64, prog_slope: f64) -> f64 {
        let ov = lvl - thr;
        let eff_r = (ratio + prog_slope * ov.max(0.0)).max(1.001);
        let s = 1.0 - 1.0 / eff_r;
        if knee <= 0.01 { ov.max(0.0) * s }
        else if 2.0 * ov <= -knee { 0.0 }
        else if 2.0 * ov >= knee { ov * s }
        else { let x = ov + knee * 0.5; s * x * x / (2.0 * knee) }
    }
    #[inline]
    fn tube_shape(x: f64, k: f64, even: f64, odd: f64) -> f64 {
        let mut y = if k <= 1e-6 {
            x
        } else {
            let t = (k * x).tanh();
            t / k + even * (t * t) / k
        };
        if odd > 1e-8 {
            let c = odd.clamp(0.0, 2.0);
            y = (y - c * (x * x * x) / (1.0 + 0.5 * x * x)).clamp(-1.5, 1.5);
        }
        y
    }
    #[inline]
    fn tube_asym_shape(x: f64, hc: HarmonicCoeffs, asym: f64, ovl_th: f64, ovl_drv: f64, ovl_asym: f64) -> f64 {
        let k = hc.k_tanh.max(0.0);
        let a = asym.clamp(-0.9, 0.9);
        let base = if k > 1e-6 {
            if x >= 0.0 {
                let kp = (k * (1.0 + a)).max(1e-4);
                (kp * x).tanh() / kp
            } else {
                let kn = (k * (1.0 - a)).max(1e-4);
                (kn * x).tanh() / kn
            }
        } else {
            x
        };
        let x2 = x * x;
        let d2 = 1.0 + 0.5 * x2;
        let d3 = d2 * d2.sqrt();
        let d4_s = 1.0 + 0.85 * x2;
        let d4 = d4_s * d4_s;
        let d5 = d4 * d4_s.sqrt();
        let mut y = base
            + hc.c2 * x2 / d2
            + hc.c3 * (x2 * x) / d3
            + hc.c4 * (x2 * x2) / d4
            + hc.c5 * (x2 * x2 * x) / d5;
        // Decoupled high-level tube overload knee so hot output gain saturates without tinting clean passes
        if ovl_drv > 1e-6 {
            let th = ovl_th.max(0.05);
            let oa = ovl_asym.clamp(-0.9, 0.9);
            let yp = y - th;
            let yn = -y - th;
            if yp > 0.0 {
                let kp = (ovl_drv * (1.0 + oa)).max(1e-4);
                y = th + (kp * yp).tanh() / kp;
            } else if yn > 0.0 {
                let kn = (ovl_drv * (1.0 - oa)).max(1e-4);
                y = -th - (kn * yn).tanh() / kn;
            }
        }
        let ay = y.abs();
        if ay > 8.0 {
            y.signum() * (8.0 + 4.0 * ((ay - 8.0) / 4.0).tanh())
        } else {
            y
        }
    }
    #[inline]
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        let pr = self.params.peak_reduction.clamp(0.0, 100.0) / 100.0;
        let active = pr > 0.005;
        let thr = self.cal.pr_base_db - self.cal.pr_span_db * pr.powf(self.cal.pr_pow.max(0.2))
            + if self.params.limit_mode { self.cal.limit_thr_offset_db } else { 0.0 };
        let ratio = if self.params.limit_mode { self.cal.limit_ratio } else { self.cal.comp_ratio };
        let prog_slope = if self.params.limit_mode { self.cal.limit_prog_slope } else { self.cal.comp_prog_slope };
        let ovl_th = self.cal.tube_ovl_thresh;
        let ovl_drv = self.cal.tube_ovl_drive.max(0.0);
        let ovl_asym = self.cal.tube_ovl_asym;
        let det_c = Self::coeff_ms(self.sr, 3.0);
        let atk_c = Self::coeff_ms(self.sr, self.cal.attack_ms);
        let rel_f = Self::coeff_ms(self.sr, self.cal.rel_fast_ms);
        let atk_s = Self::coeff_ms(self.sr, 120.0);
        let rel_s = Self::coeff_ms(self.sr, self.cal.rel_slow_ms);
        let (drive, even, odd, even_gr, odd_gr, smix) = (
            self.cal.core_drive.max(0.0),
            self.cal.core_even,
            self.cal.core_odd,
            self.cal.core_even_gr,
            self.cal.core_odd_gr,
            self.cal.rel_slow_mix.clamp(0.0, 0.95),
        );
        let mut max_gr = 0.0_f64;
        for i in 0..n {
            let (dl, dr) = (left[i] as f64, right[i] as f64);
            let dl_aligned = self.dry_os_l.passthrough(dl);
            let dr_aligned = self.dry_os_r.passthrough(dr);
            let (g_out, mix, byp) = (self.gain_smooth.next(), self.mix_smooth.next(), self.bypass_smooth.next());
            let pk = dl.abs().max(dr.abs());
            self.env_rms_sq = det_c * self.env_rms_sq + (1.0 - det_c) * (pk * pk);
            let lvl_db = 10.0 * self.env_rms_sq.max(1e-18).log10();
            let knee = if self.params.limit_mode { self.cal.limit_knee_db } else { self.cal.knee_db };
            let tgt = if active { Self::static_gr(lvl_db, thr, ratio, knee, prog_slope) } else { 0.0 };
            let cf = if tgt > self.env_fast { atk_c } else { rel_f };
            self.env_fast = cf * self.env_fast + (1.0 - cf) * tgt;
            let cs = if tgt > self.env_slow { atk_s } else { rel_s };
            self.env_slow = cs * self.env_slow + (1.0 - cs) * tgt;
            let gr = self.env_fast.max(self.env_slow * smix);
            if gr > max_gr { max_gr = gr; }
            let cg = 10.0_f64.powf(-gr / 20.0);
            let gr_s = (gr / 10.0).clamp(0.0, 2.5);
            let (wl, wr) = if self.cal.use_harmonic_core {
                let lm = if self.params.limit_mode { 1.0 } else { 0.0 };
                let hc = HarmonicCoeffs {
                    k_tanh: self.cal.h_core[0].max(0.0),
                    c2: self.cal.h_core[1] + self.cal.h_gr_c[0] * gr_s + self.cal.h_lim_c[0] * lm,
                    c3: self.cal.h_core[2] + self.cal.h_gr_c[1] * gr_s + self.cal.h_lim_c[1] * lm,
                    c4: self.cal.h_core[3] + self.cal.h_gr_c[2] * gr_s + self.cal.h_lim_c[2] * lm,
                    c5: self.cal.h_core[4] + self.cal.h_gr_c[3] * gr_s + self.cal.h_lim_c[3] * lm,
                };
                // Authentic optical leveling signal flow: opto cell -> Gain pot -> output tube (no hard brickwall clip!)
                let pl = dl * cg * g_out;
                let pr_s = dr * cg * g_out;
                let asym = self.cal.tube_asym;
                (
                    self.dc_l.process_sample(self.os_l.process_sample(pl, |s| Self::tube_asym_shape(s, hc, asym, ovl_th, ovl_drv, ovl_asym))),
                    self.dc_r.process_sample(self.os_r.process_sample(pr_s, |s| Self::tube_asym_shape(s, hc, asym, ovl_th, ovl_drv, ovl_asym))),
                )
            } else {
                let ef_even = even + even_gr * gr_s;
                let ef_odd = odd + odd_gr * gr_s;
                (
                    (self.dc_l.process_sample(self.os_l.process_sample(dl * cg, |s| Self::tube_shape(s, drive, ef_even, ef_odd))) * g_out).clamp(-1.0, 1.0),
                    (self.dc_r.process_sample(self.os_r.process_sample(dr * cg, |s| Self::tube_shape(s, drive, ef_even, ef_odd))) * g_out).clamp(-1.0, 1.0),
                )
            };
            left[i] = ((dl_aligned * (1.0 - mix) + wl * mix) * (1.0 - byp) + dl * byp) as f32;
            right[i] = ((dr_aligned * (1.0 - mix) + wr * mix) * (1.0 - byp) + dr * byp) as f32;
        }
        self.last_gr_db = max_gr;
    }
}
