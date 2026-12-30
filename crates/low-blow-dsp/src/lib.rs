//! Low Blow: pure-MIT passive tube program equalizer DSP core.
//!
//! Models the classic simultaneous low-shelf boost + low-shelf cut resonant dip,
//! variable-bandwidth high boost bell, high-cut shelf, and tube output stage.
//! Zero hardware vendor or model trademarks appear in this crate.

pub mod feel;

use serde::{Deserialize, Serialize};
use sp_dsp::{shape_h2345, Biquad64, HarmonicCoeffs, Oversampler4x, Smoother};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct LowBlowParams {
    pub low_boost: f64,          // 0..10
    pub low_cut: f64,            // 0..10
    pub low_freq_idx: u32,       // 0..6 (20, 30, 60, 100, 200, 400, 800)
    pub bandwidth: f64,          // 0..10 (sharp..broad)
    pub high_boost: f64,         // 0..10
    pub high_boost_freq_idx: u32,// 0..6 (3, 4, 5, 8, 10, 12, 16 kHz)
    pub high_cut: f64,           // 0..10
    pub high_cut_freq_idx: u32,  // 0..4 (3, 4, 5, 10, 20 kHz)
    pub mix: f64,
    pub bypass: bool,
}

impl Default for LowBlowParams {
    fn default() -> Self {
        Self {
            low_boost: 0.0, low_cut: 0.0, low_freq_idx: 2,
            bandwidth: 5.0, high_boost: 0.0, high_boost_freq_idx: 4,
            high_cut: 0.0, high_cut_freq_idx: 3, mix: 1.0, bypass: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct LowBlowCalibration {
    pub unity_trim_db: f64,
    pub tilt_low_hz: f64,
    pub tilt_low_slope: f64,
    pub tilt_low_db: f64,
    pub tilt_high_hz: f64,
    pub tilt_high_slope: f64,
    pub tilt_high_db: f64,
    pub lb_pow: f64,
    pub lc_pow: f64,
    pub hb_pow: f64,
    pub hc_pow: f64,
    pub low_freqs_hz: [f64; 7],
    pub low_boost_max_db: f64,
    pub low_boost_slope: f64,
    pub low_boost_freq_mult: f64,
    pub low_boost_rc_base: f64,
    pub low_cut_max_db: f64,
    pub low_cut_slope: f64,
    pub low_cut_freq_mult: f64,
    pub low_cut_rc_base: f64,
    /// Passive simultaneous low boost + cut ladder interaction coefficients.
    pub low_int_boost: f64,
    pub low_int_cut_freq: f64,
    pub low_int_cut_gain: f64,
    pub high_boost_hz: [f64; 7],
    pub high_boost_max_db: f64,
    pub high_q_sharp: f64,
    pub high_q_broad: f64,
    /// Frequency scaling exponent for passive inductor Q: Q_eff *= (4000 / f)^exp
    pub high_q_freq_exp: f64,
    pub high_cut_hz: [f64; 5],
    pub high_cut_max_db: f64,
    pub high_cut_slope: f64,
    pub core_drive: f64,
    pub core_even: f64,
    pub core_odd: f64,
    pub use_harmonic_core: bool,
    pub h_core: [f64; 5],
}

impl Default for LowBlowCalibration {
    fn default() -> Self {
        Self {
            unity_trim_db: 0.0,
            tilt_low_hz: 100.0,
            tilt_low_slope: 0.5,
            tilt_low_db: 0.0,
            tilt_high_hz: 16_000.0,
            tilt_high_slope: 0.5,
            tilt_high_db: 0.0,
            lb_pow: 1.0,
            lc_pow: 1.0,
            hb_pow: 1.0,
            hc_pow: 1.0,
            low_freqs_hz: feel::LOW_FREQ_HZ,
            low_boost_max_db: 13.5,
            low_boost_slope: 0.55,
            low_boost_freq_mult: 1.0,
            low_boost_rc_base: 0.04,
            low_cut_max_db: 17.5,
            low_cut_slope: 0.55,
            low_cut_freq_mult: 1.414,
            low_cut_rc_base: 0.03,
            low_int_boost: 1.15,
            low_int_cut_freq: 1.4,
            low_int_cut_gain: -0.25,
            high_boost_hz: feel::HIGH_BOOST_HZ,
            high_boost_max_db: 18.0,
            high_q_sharp: 2.5,
            high_q_broad: 0.6,
            high_q_freq_exp: 0.5,
            high_cut_hz: feel::HIGH_CUT_HZ,
            high_cut_max_db: 16.0,
            high_cut_slope: 0.5,
            core_drive: 0.08,
            core_even: 0.05,
            core_odd: 0.015,
            use_harmonic_core: false,
            h_core: [0.0; 5],
        }
    }
}

pub struct LowBlowDsp {
    sr: f64,
    params: LowBlowParams,
    cal: LowBlowCalibration,
    trim_smooth: Smoother,
    mix_smooth: Smoother,
    bypass_smooth: Smoother,
    lb_l: Biquad64, lb_r: Biquad64,
    lc_l: Biquad64, lc_r: Biquad64,
    hb_l: Biquad64, hb_r: Biquad64,
    hc_l: Biquad64, hc_r: Biquad64,
    tilt_lo_l: Biquad64, tilt_lo_r: Biquad64,
    tilt_hi_l: Biquad64, tilt_hi_r: Biquad64,
    os_l: Oversampler4x, os_r: Oversampler4x,
    dry_os_l: Oversampler4x, dry_os_r: Oversampler4x,
    dc_l: Biquad64, dc_r: Biquad64,
}

impl LowBlowDsp {
    pub fn new(sr: f64) -> Self {
        let sr = sr.max(1_000.0);
        let mut d = Self {
            sr, params: LowBlowParams::default(), cal: LowBlowCalibration::default(),
            trim_smooth: Smoother::new(sr, 10.0, 1.0), mix_smooth: Smoother::new(sr, 10.0, 1.0), bypass_smooth: Smoother::new(sr, 10.0, 0.0),
            lb_l: Biquad64::identity(), lb_r: Biquad64::identity(),
            lc_l: Biquad64::identity(), lc_r: Biquad64::identity(),
            hb_l: Biquad64::identity(), hb_r: Biquad64::identity(),
            hc_l: Biquad64::identity(), hc_r: Biquad64::identity(),
            tilt_lo_l: Biquad64::identity(), tilt_lo_r: Biquad64::identity(),
            tilt_hi_l: Biquad64::identity(), tilt_hi_r: Biquad64::identity(),
            os_l: Oversampler4x::new(), os_r: Oversampler4x::new(),
            dry_os_l: Oversampler4x::new(), dry_os_r: Oversampler4x::new(),
            dc_l: Biquad64::one_pole_highpass(sr, 3.0), dc_r: Biquad64::one_pole_highpass(sr, 3.0),
        };
        d.update_coeffs(); d.snap_smoothers(); d
    }
    pub fn set_sample_rate(&mut self, sr: f64) {
        self.sr = sr.max(1_000.0);
        self.trim_smooth.prepare(self.sr, 10.0); self.mix_smooth.prepare(self.sr, 10.0); self.bypass_smooth.prepare(self.sr, 10.0);
        self.dc_l = Biquad64::one_pole_highpass(self.sr, 3.0); self.dc_r = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.update_coeffs(); self.reset();
    }
    pub fn set_params(&mut self, p: LowBlowParams) { self.params = p; self.update_coeffs(); }
    pub fn set_calibration(&mut self, c: LowBlowCalibration) { self.cal = c; self.update_coeffs(); }
    pub fn update_coeffs(&mut self) {
        self.trim_smooth.set_target(10.0_f64.powf(self.cal.unity_trim_db / 20.0));
        self.mix_smooth.set_target(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.set_target(if self.params.bypass { 1.0 } else { 0.0 });
        let nyq = (self.sr * 0.46).max(60.0);
        let lf = self.cal.low_freqs_hz[(self.params.low_freq_idx as usize).min(6)];
        let lb_n = (self.params.low_boost.clamp(0.0, 10.0) / 10.0).powf(self.cal.lb_pow.max(0.2));
        let lc_n = (self.params.low_cut.clamp(0.0, 10.0) / 10.0).powf(self.cal.lc_pow.max(0.2));
        let lb_db = lb_n * self.cal.low_boost_max_db * (1.0 + self.cal.low_int_boost * lc_n);
        let lc_db = -lc_n * self.cal.low_cut_max_db * (1.0 + self.cal.low_int_cut_gain * lb_n).max(0.1);
        let lb_hz = if self.cal.low_boost_rc_base > 0.0 {
            (lf * self.cal.low_boost_freq_mult / (self.cal.low_boost_rc_base + lb_n).max(0.15)).clamp(15.0, nyq)
        } else {
            (lf * self.cal.low_boost_freq_mult).clamp(15.0, nyq)
        };
        let lc_hz = if self.cal.low_cut_rc_base > 0.0 {
            (lf * self.cal.low_cut_freq_mult * (1.0 + self.cal.low_int_cut_freq * lb_n) / (self.cal.low_cut_rc_base + lc_n).max(0.15)).clamp(20.0, nyq)
        } else {
            (lf * self.cal.low_cut_freq_mult * (1.0 + self.cal.low_int_cut_freq * lb_n)).clamp(20.0, nyq)
        };
        let lb = if lb_db.abs() > 1e-4 { Biquad64::low_shelf(self.sr, lb_hz, self.cal.low_boost_slope.clamp(0.25, 1.8), lb_db) } else { Biquad64::identity() };
        let lc = if lc_db.abs() > 1e-4 { Biquad64::low_shelf(self.sr, lc_hz, self.cal.low_cut_slope.clamp(0.25, 1.8), lc_db) } else { Biquad64::identity() };

        let hbf = self.cal.high_boost_hz[(self.params.high_boost_freq_idx as usize).min(6)].clamp(500.0, nyq);
        let hb_db = (self.params.high_boost.clamp(0.0, 10.0) / 10.0).powf(self.cal.hb_pow.max(0.2)) * self.cal.high_boost_max_db;
        let bt = self.params.bandwidth.clamp(0.0, 10.0) / 10.0;
        let q = (self.cal.high_q_sharp * (self.cal.high_q_broad / self.cal.high_q_sharp).powf(bt) * (4_000.0 / hbf).powf(self.cal.high_q_freq_exp)).clamp(0.18, 5.0);
        let hb = if hb_db.abs() > 1e-4 { Biquad64::peak(self.sr, hbf, q, hb_db) } else { Biquad64::identity() };

        let hcf = self.cal.high_cut_hz[(self.params.high_cut_freq_idx as usize).min(4)].clamp(500.0, nyq);
        let hc_db = -(self.params.high_cut.clamp(0.0, 10.0) / 10.0).powf(self.cal.hc_pow.max(0.2)) * self.cal.high_cut_max_db;
        let hc = if hc_db.abs() > 1e-4 { Biquad64::high_shelf(self.sr, hcf, self.cal.high_cut_slope.clamp(0.25, 1.8), hc_db) } else { Biquad64::identity() };
        let tlo = if self.cal.tilt_low_db.abs() > 1e-4 { Biquad64::low_shelf(self.sr, self.cal.tilt_low_hz.clamp(25.0, nyq), self.cal.tilt_low_slope.clamp(0.25, 1.8), self.cal.tilt_low_db) } else { Biquad64::identity() };
        let thi = if self.cal.tilt_high_db.abs() > 1e-4 { Biquad64::high_shelf(self.sr, self.cal.tilt_high_hz.clamp(500.0, nyq), self.cal.tilt_high_slope.clamp(0.25, 1.8), self.cal.tilt_high_db) } else { Biquad64::identity() };

        self.lb_l.set_coeffs_keep_state(&lb); self.lb_r.set_coeffs_keep_state(&lb);
        self.lc_l.set_coeffs_keep_state(&lc); self.lc_r.set_coeffs_keep_state(&lc);
        self.hb_l.set_coeffs_keep_state(&hb); self.hb_r.set_coeffs_keep_state(&hb);
        self.hc_l.set_coeffs_keep_state(&hc); self.hc_r.set_coeffs_keep_state(&hc);
        self.tilt_lo_l.set_coeffs_keep_state(&tlo); self.tilt_lo_r.set_coeffs_keep_state(&tlo);
        self.tilt_hi_l.set_coeffs_keep_state(&thi); self.tilt_hi_r.set_coeffs_keep_state(&thi);
    }

    /// Analytical magnitude response in dB for the passive tube program EQ.
    pub fn frequency_response_db(&self, freqs_hz: &[f32]) -> Vec<f32> {
        if self.params.bypass {
            return vec![0.0; freqs_hz.len()];
        }
        let mix = self.params.mix.clamp(0.0, 1.0) as f32;
        freqs_hz
            .iter()
            .map(|&f| {
                let f = (f as f64).clamp(10.0, self.sr * 0.48);
                let db = self.lb_l.magnitude_db(f, self.sr)
                    + self.lc_l.magnitude_db(f, self.sr)
                    + self.hb_l.magnitude_db(f, self.sr)
                    + self.hc_l.magnitude_db(f, self.sr)
                    + self.tilt_lo_l.magnitude_db(f, self.sr)
                    + self.tilt_hi_l.magnitude_db(f, self.sr);
                (db as f32) * mix
            })
            .collect()
    }
    pub fn snap_smoothers(&mut self) {
        self.trim_smooth.reset(10.0_f64.powf(self.cal.unity_trim_db / 20.0));
        self.mix_smooth.reset(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.reset(if self.params.bypass { 1.0 } else { 0.0 });
    }
    pub fn reset(&mut self) {
        self.lb_l.reset(); self.lb_r.reset(); self.lc_l.reset(); self.lc_r.reset();
        self.hb_l.reset(); self.hb_r.reset(); self.hc_l.reset(); self.hc_r.reset();
        self.tilt_lo_l.reset(); self.tilt_lo_r.reset(); self.tilt_hi_l.reset(); self.tilt_hi_r.reset();
        self.os_l.reset(); self.os_r.reset(); self.dry_os_l.reset(); self.dry_os_r.reset(); self.dc_l.reset(); self.dc_r.reset(); self.snap_smoothers();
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
            let c = odd.clamp(0.0, 1.0);
            y = (1.0 - c * 0.02) * y - c * ((x * x * x) / (1.0 + 0.5 * x * x));
        }
        y
    }
    #[inline]
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        let (drive, even, odd) = (self.cal.core_drive.max(0.0), self.cal.core_even, self.cal.core_odd);
        let use_core = self.cal.use_harmonic_core;
        let hc_c = HarmonicCoeffs {
            k_tanh: self.cal.h_core[0].max(0.0),
            c2: self.cal.h_core[1],
            c3: self.cal.h_core[2],
            c4: self.cal.h_core[3],
            c5: self.cal.h_core[4],
        };
        for i in 0..n {
            let (dl, dr) = (left[i] as f64, right[i] as f64);
            let dl_aligned = self.dry_os_l.passthrough(dl);
            let dr_aligned = self.dry_os_r.passthrough(dr);
            let (trim, mix, byp) = (self.trim_smooth.next(), self.mix_smooth.next(), self.bypass_smooth.next());
            let el = self.tilt_hi_l.process_sample(self.tilt_lo_l.process_sample(self.hc_l.process_sample(self.hb_l.process_sample(self.lc_l.process_sample(self.lb_l.process_sample(dl))))));
            let er = self.tilt_hi_r.process_sample(self.tilt_lo_r.process_sample(self.hc_r.process_sample(self.hb_r.process_sample(self.lc_r.process_sample(self.lb_r.process_sample(dr))))));
            let (wl, wr) = if use_core {
                (
                    (self.dc_l.process_sample(self.os_l.process_sample(el, |s| shape_h2345(s, hc_c))) * trim).clamp(-1.0, 1.0),
                    (self.dc_r.process_sample(self.os_r.process_sample(er, |s| shape_h2345(s, hc_c))) * trim).clamp(-1.0, 1.0),
                )
            } else {
                (
                    (self.dc_l.process_sample(self.os_l.process_sample(el, |s| Self::tube_shape(s, drive, even, odd))) * trim).clamp(-1.0, 1.0),
                    (self.dc_r.process_sample(self.os_r.process_sample(er, |s| Self::tube_shape(s, drive, even, odd))) * trim).clamp(-1.0, 1.0),
                )
            };
            left[i] = ((dl_aligned * (1.0 - mix) + wl * mix) * (1.0 - byp) + dl * byp) as f32;
            right[i] = ((dr_aligned * (1.0 - mix) + wr * mix) * (1.0 - byp) + dr * byp) as f32;
        }
    }
}
