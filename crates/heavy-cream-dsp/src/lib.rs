//! Heavy Cream: pure-MIT stereo mastering EQ and VCA bus compressor DSP core.
//!
//! Zero hardware vendor or model trademarks appear in this crate.

pub mod feel;

use serde::{Deserialize, Serialize};
use sp_dsp::{shape_h2345, Biquad64, HarmonicCoeffs, Oversampler4x, Smoother};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct HeavyCreamParams {
    pub low_boost: f64,     // 0..5 stepped
    pub low_freq_idx: u32,  // 0..5 (20, 30, 60, 100, 140, 200)
    pub high_freq_idx: u32, // 0..5 (10k, 12k, 16k, 18k, 20k, 24k)
    pub high_boost: f64,    // 0..5 stepped
    pub output: f64,        // 0..10 (5.0 = unity)
    /// Normalized threshold push (0.0 = panel "10" / off, 1.0 = panel "0" / max GR).
    pub threshold: f64,
    pub attack_idx: u32,    // 0..5 (0.1, 0.3, 1, 3, 10, 30 ms)
    pub release_idx: u32,   // 0..4 (0.1, 0.3, 0.6, 1.2, Auto)
    pub ratio_idx: u32,     // 0..3 (1.5, 2, 4, 10)
    pub sc_hpf_idx: u32,    // 0=60Hz, 1=120Hz, 2=FULL
    pub eq_first: bool,     // false=COMP->EQ, true=EQ->COMP
    pub mix: f64,
    pub bypass: bool,
}

impl Default for HeavyCreamParams {
    fn default() -> Self {
        Self {
            low_boost: 0.0,
            low_freq_idx: 2,
            high_freq_idx: 2,
            high_boost: 0.0,
            output: 5.0,
            threshold: 0.0,
            attack_idx: 4,
            release_idx: 4,
            ratio_idx: 1,
            sc_hpf_idx: 2,
            eq_first: false,
            mix: 1.0,
            bypass: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct HeavyCreamCalibration {
    pub unity_trim_db: f64,
    pub out_db_per_unit: f64,
    pub low_freqs_hz: [f64; 6],
    pub low_db_per_step: f64,
    pub low_slope: f64,
    pub low_dip_freq_mult: f64,
    pub low_dip_q: f64,
    pub low_dip_ratio: f64,
    pub high_freqs_hz: [f64; 6],
    pub high_db_per_step: f64,
    pub high_slope: f64,
    /// Threshold mapping: thr_dbfs = thr_base_db + thr_span_db * (1 - threshold_norm).powf(thr_taper_pow)
    pub thr_base_db: f64,
    pub thr_span_db: f64,
    pub thr_taper_pow: f64,
    pub knee_db: f64,
    pub ratios: [f64; 4],
    pub ratio_thr_offsets_db: [f64; 4],
    pub attack_ms: [f64; 6],
    pub release_ms: [f64; 4],
    pub auto_rel_fast_ms: f64,
    pub auto_rel_slow_ms: f64,
    pub auto_slow_atk_ms: f64,
    pub auto_slow_weight: f64,
    pub ratio_gain_offsets_db: [f64; 4],
    pub sc_hpf_60_hz: f64,
    pub sc_hpf_120_hz: f64,
    pub sc_hpf_thr_offsets_db: [f64; 3],
    pub fast_rel_thr_offset_db: f64,
    pub slow_atk_thr_offset_db: f64,
    pub fast_rel_h2_drive: f64,
    pub fast_rel_h3_drive: f64,
    pub core_drive: f64,
    pub core_even: f64,
    pub core_odd: f64,
    pub use_rms_detector: bool,
    pub use_harmonic_core: bool,
    pub h_core: [f64; 5],
    pub h_gr_c: [f64; 4],
    pub h_fast_rel_c: [f64; 4],
    pub h_fast_atk_c: [f64; 4],
}

impl Default for HeavyCreamCalibration {
    fn default() -> Self {
        Self {
            unity_trim_db: 0.0,
            out_db_per_unit: 2.0,
            low_freqs_hz: [40.0, 60.0, 100.0, 160.0, 240.0, 360.0],
            low_db_per_step: 1.2,
            low_slope: 0.5,
            low_dip_freq_mult: 3.0,
            low_dip_q: 0.7,
            low_dip_ratio: 0.0,
            high_freqs_hz: [4_000.0, 6_000.0, 8_000.0, 10_000.0, 12_000.0, 16_000.0],
            high_db_per_step: 1.2,
            high_slope: 0.5,
            thr_base_db: -36.0,
            thr_span_db: 40.0,
            thr_taper_pow: 1.5,
            knee_db: 6.0,
            ratios: [1.5, 2.0, 4.0, 10.0],
            ratio_thr_offsets_db: [0.0; 4],
            attack_ms: [0.1, 0.3, 1.0, 3.0, 10.0, 30.0],
            release_ms: [100.0, 300.0, 600.0, 1200.0],
            auto_rel_fast_ms: 100.0,
            auto_rel_slow_ms: 1200.0,
            auto_slow_atk_ms: 60.0,
            auto_slow_weight: 0.4,
            ratio_gain_offsets_db: [0.0; 4],
            sc_hpf_60_hz: 60.0,
            sc_hpf_120_hz: 120.0,
            sc_hpf_thr_offsets_db: [0.0; 3],
            fast_rel_thr_offset_db: 0.0,
            slow_atk_thr_offset_db: 0.0,
            fast_rel_h2_drive: 0.01,
            fast_rel_h3_drive: 0.005,
            core_drive: 0.03,
            core_even: 0.025,
            core_odd: 0.01,
            use_rms_detector: true,
            use_harmonic_core: false,
            h_core: [0.0; 5],
            h_gr_c: [0.0; 4],
            h_fast_rel_c: [0.0; 4],
            h_fast_atk_c: [0.0; 4],
        }
    }
}

pub struct HeavyCreamDsp {
    sr: f64,
    params: HeavyCreamParams,
    cal: HeavyCreamCalibration,
    out_smooth: Smoother,
    mix_smooth: Smoother,
    bypass_smooth: Smoother,
    low_l: Biquad64,
    low_r: Biquad64,
    low_dip_l: Biquad64,
    low_dip_r: Biquad64,
    high_l: Biquad64,
    high_r: Biquad64,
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

impl HeavyCreamDsp {
    pub fn new(sr: f64) -> Self {
        let sr = sr.max(1_000.0);
        let mut d = Self {
            sr,
            params: HeavyCreamParams::default(),
            cal: HeavyCreamCalibration::default(),
            out_smooth: Smoother::new(sr, 10.0, 1.0),
            mix_smooth: Smoother::new(sr, 10.0, 1.0),
            bypass_smooth: Smoother::new(sr, 10.0, 0.0),
            low_l: Biquad64::identity(),
            low_r: Biquad64::identity(),
            low_dip_l: Biquad64::identity(),
            low_dip_r: Biquad64::identity(),
            high_l: Biquad64::identity(),
            high_r: Biquad64::identity(),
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
        self.out_smooth.prepare(self.sr, 10.0);
        self.mix_smooth.prepare(self.sr, 10.0);
        self.bypass_smooth.prepare(self.sr, 10.0);
        self.dc_l = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.dc_r = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.update_coeffs();
        self.reset();
    }

    pub fn set_params(&mut self, params: HeavyCreamParams) {
        self.params = params;
        self.update_coeffs();
    }

    pub fn set_calibration(&mut self, cal: HeavyCreamCalibration) {
        self.cal = cal;
        self.update_coeffs();
    }

    pub fn last_gr_db(&self) -> f64 { self.last_gr_db }

    fn first_order_hpf(sr: f64, f_hz: f64) -> Biquad64 {
        let nyq = (sr * 0.48).max(20.0);
        let fc = f_hz.clamp(10.0, nyq);
        let t = (std::f64::consts::PI * fc / sr).tan();
        Biquad64::from_coeffs(1.0, -1.0, 0.0, 1.0 + t, t - 1.0, 0.0)
    }

    fn out_gain_lin(&self) -> f64 {
        let ri = (self.params.ratio_idx as usize).min(3);
        let db = self.cal.unity_trim_db
            + (self.params.output.clamp(0.0, 10.0) - 5.0) * self.cal.out_db_per_unit
            + self.cal.ratio_gain_offsets_db[ri];
        10.0_f64.powf(db / 20.0)
    }

    pub fn update_coeffs(&mut self) {
        self.out_smooth.set_target(self.out_gain_lin());
        self.mix_smooth.set_target(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.set_target(if self.params.bypass { 1.0 } else { 0.0 });

        let nyq = (self.sr * 0.46).max(60.0);
        let lb = self.params.low_boost.clamp(0.0, 5.0);
        let li = (self.params.low_freq_idx as usize).min(5);
        let lf = self.cal.low_freqs_hz[li].clamp(15.0, nyq);
        let l_db = lb * self.cal.low_db_per_step;
        let low = if l_db.abs() > 1e-4 {
            Biquad64::low_shelf(self.sr, lf, self.cal.low_slope.clamp(0.25, 1.8), l_db)
        } else {
            Biquad64::identity()
        };
        let dip_db = -l_db * self.cal.low_dip_ratio;
        let low_dip = if dip_db.abs() > 1e-4 {
            Biquad64::peak(self.sr, (lf * self.cal.low_dip_freq_mult).clamp(30.0, nyq), self.cal.low_dip_q.clamp(0.25, 4.0), dip_db)
        } else {
            Biquad64::identity()
        };

        let hb = self.params.high_boost.clamp(0.0, 5.0);
        let hi = (self.params.high_freq_idx as usize).min(5);
        let hf = self.cal.high_freqs_hz[hi].clamp(500.0, nyq);
        let h_db = hb * self.cal.high_db_per_step;
        let high = if h_db.abs() > 1e-4 {
            Biquad64::high_shelf(self.sr, hf, self.cal.high_slope.clamp(0.25, 1.8), h_db)
        } else {
            Biquad64::identity()
        };

        let sc = match self.params.sc_hpf_idx {
            0 => Self::first_order_hpf(self.sr, self.cal.sc_hpf_60_hz),
            1 => Self::first_order_hpf(self.sr, self.cal.sc_hpf_120_hz),
            _ => Biquad64::identity(),
        };

        self.low_l.set_coeffs_keep_state(&low);
        self.low_r.set_coeffs_keep_state(&low);
        self.low_dip_l.set_coeffs_keep_state(&low_dip);
        self.low_dip_r.set_coeffs_keep_state(&low_dip);
        self.high_l.set_coeffs_keep_state(&high);
        self.high_r.set_coeffs_keep_state(&high);
        self.sc_l.set_coeffs_keep_state(&sc);
        self.sc_r.set_coeffs_keep_state(&sc);
    }

    /// Analytical magnitude response in dB for the passive tube EQ section.
    pub fn frequency_response_db(&self, freqs_hz: &[f32]) -> Vec<f32> {
        if self.params.bypass {
            return vec![0.0; freqs_hz.len()];
        }
        let mix = self.params.mix.clamp(0.0, 1.0) as f32;
        freqs_hz
            .iter()
            .map(|&f| {
                let f = (f as f64).clamp(10.0, self.sr * 0.48);
                let db = self.low_l.magnitude_db(f, self.sr)
                    + self.low_dip_l.magnitude_db(f, self.sr)
                    + self.high_l.magnitude_db(f, self.sr);
                (db as f32) * mix
            })
            .collect()
    }

    pub fn snap_smoothers(&mut self) {
        self.out_smooth.reset(self.out_gain_lin());
        self.mix_smooth.reset(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.reset(if self.params.bypass { 1.0 } else { 0.0 });
    }

    pub fn reset(&mut self) {
        self.low_l.reset();
        self.low_r.reset();
        self.low_dip_l.reset();
        self.low_dip_r.reset();
        self.high_l.reset();
        self.high_r.reset();
        self.sc_l.reset();
        self.sc_r.reset();
        self.os_l.reset();
        self.os_r.reset();
        self.dry_os_l.reset();
        self.dry_os_r.reset();
        self.dc_l.reset();
        self.dc_r.reset();
        self.env_rms_sq = 0.0;
        self.env_db = 0.0;
        self.auto_slow_db = 0.0;
        self.last_gr_db = 0.0;
        self.snap_smoothers();
    }

    #[inline]
    fn core_shape(x: f64, drive: f64, even: f64, odd: f64) -> f64 {
        let mut y = if drive <= 1e-6 {
            x
        } else {
            let t = (drive * x).tanh();
            t / drive + even * (t * t) / drive
        };
        if odd > 1e-8 {
            let k = odd.clamp(0.0, 1.5);
            y = (y - k * (x * x * x)).clamp(-1.5, 1.5);
        }
        y
    }

    #[inline]
    fn static_gr_db(level_db: f64, thr_db: f64, ratio: f64, knee: f64) -> f64 {
        if ratio <= 1.001 { return 0.0; }
        let slope = 1.0 - 1.0 / ratio;
        let over = level_db - thr_db;
        if knee <= 0.01 {
            if over <= 0.0 { 0.0 } else { over * slope }
        } else if 2.0 * over <= -knee {
            0.0
        } else if 2.0 * over >= knee {
            over * slope
        } else {
            let x = over + knee * 0.5;
            slope * (x * x) / (2.0 * knee)
        }
    }

    #[inline]
    fn coeff_ms(sr: f64, ms: f64) -> f64 {
        let s = (ms.max(0.05) * 0.001) * sr;
        (-1.0 / s).exp()
    }

    #[inline]
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        let ri = (self.params.ratio_idx as usize).min(3);
        let ratio = self.cal.ratios[ri].max(1.0);
        let thr_norm = self.params.threshold.clamp(0.0, 1.0);
        let sc_idx = (self.params.sc_hpf_idx as usize).min(2);
        let is_auto = self.params.release_idx >= 4;
        let fast_rel_boost = if !is_auto && self.params.release_idx == 0 { 1.0 } else { 0.0 };
        let atk_ms_val = self.cal.attack_ms[(self.params.attack_idx as usize).min(5)];
        let thr_db = self.cal.thr_base_db
            + self.cal.thr_span_db * (1.0 - thr_norm).powf(self.cal.thr_taper_pow.max(0.2))
            + self.cal.ratio_thr_offsets_db[ri]
            + self.cal.sc_hpf_thr_offsets_db[sc_idx]
            + self.cal.fast_rel_thr_offset_db * fast_rel_boost
            + self.cal.slow_atk_thr_offset_db * (atk_ms_val / 30.0);
        let comp_active = thr_norm > 0.005;
        let atk_c = Self::coeff_ms(self.sr, atk_ms_val);
        let rel_c = if is_auto {
            Self::coeff_ms(self.sr, self.cal.auto_rel_fast_ms)
        } else {
            Self::coeff_ms(self.sr, self.cal.release_ms[self.params.release_idx as usize])
        };
        let slow_atk = Self::coeff_ms(self.sr, self.cal.auto_slow_atk_ms.max(1.0));
        let slow_rel = Self::coeff_ms(self.sr, self.cal.auto_rel_slow_ms);
        let slow_weight = self.cal.auto_slow_weight.clamp(0.0, 1.0);
        let fast_atk_boost = ((1.0 - atk_ms_val.max(0.05).log10()) / 2.0).clamp(0.0, 1.0);
        let drive = self.cal.core_drive.max(0.0);
        let even = self.cal.core_even;
        let odd = self.cal.core_odd;
        let fr_h2 = self.cal.fast_rel_h2_drive * fast_rel_boost;
        let fr_h3 = self.cal.fast_rel_h3_drive * fast_rel_boost;

        let det_c = Self::coeff_ms(self.sr, 2.0);
        let use_rms = self.cal.use_rms_detector;
        let use_core = self.cal.use_harmonic_core;
        let mut max_gr = 0.0_f64;
        for i in 0..n {
            let dl = left[i] as f64;
            let dr = right[i] as f64;
            let dl_aligned = self.dry_os_l.passthrough(dl);
            let dr_aligned = self.dry_os_r.passthrough(dr);
            let out_g = self.out_smooth.next();
            let mix = self.mix_smooth.next();
            let byp = self.bypass_smooth.next();

            let (mut xl, mut xr) = if self.params.eq_first {
                let l = self.high_l.process_sample(self.low_dip_l.process_sample(self.low_l.process_sample(dl)));
                let r = self.high_r.process_sample(self.low_dip_r.process_sample(self.low_r.process_sample(dr)));
                (l, r)
            } else {
                (dl, dr)
            };

            let sl = self.sc_l.process_sample(xl);
            let sr_s = self.sc_r.process_sample(xr);
            let pk = sl.abs().max(sr_s.abs());
            self.env_rms_sq = det_c * self.env_rms_sq + (1.0 - det_c) * (pk * pk);
            let target_gr = if comp_active {
                let lvl_db = if use_rms {
                    10.0 * self.env_rms_sq.max(1e-18).log10()
                } else {
                    20.0 * pk.max(1e-9).log10()
                };
                Self::static_gr_db(lvl_db, thr_db, ratio, self.cal.knee_db)
            } else {
                0.0
            };

            if is_auto {
                let sc_c = if target_gr > self.auto_slow_db { slow_atk } else { slow_rel };
                self.auto_slow_db = sc_c * self.auto_slow_db + (1.0 - sc_c) * target_gr;
                let eff_target = target_gr.max(self.auto_slow_db * slow_weight);
                let c = if eff_target > self.env_db { atk_c } else { rel_c };
                self.env_db = c * self.env_db + (1.0 - c) * eff_target;
            } else {
                let c = if target_gr > self.env_db { atk_c } else { rel_c };
                self.env_db = c * self.env_db + (1.0 - c) * target_gr;
            }
            let cg = 10.0_f64.powf(-self.env_db / 20.0);
            xl *= cg;
            xr *= cg;
            if self.env_db > max_gr { max_gr = self.env_db; }

            if !self.params.eq_first {
                xl = self.high_l.process_sample(self.low_dip_l.process_sample(self.low_l.process_sample(xl)));
                xr = self.high_r.process_sample(self.low_dip_r.process_sample(self.low_r.process_sample(xr)));
            }

            let gr_s = (self.env_db / 10.0).clamp(0.0, 2.0);
            let (wl, wr) = if use_core {
                let fr_s = fast_rel_boost * gr_s;
                let fa_s = fast_atk_boost * gr_s;
                let hc = HarmonicCoeffs {
                    k_tanh: self.cal.h_core[0].max(0.0),
                    c2: self.cal.h_core[1] + self.cal.h_gr_c[0] * gr_s + self.cal.h_fast_rel_c[0] * fr_s + self.cal.h_fast_atk_c[0] * fa_s,
                    c3: self.cal.h_core[2] + self.cal.h_gr_c[1] * gr_s + self.cal.h_fast_rel_c[1] * fr_s + self.cal.h_fast_atk_c[1] * fa_s,
                    c4: self.cal.h_core[3] + self.cal.h_gr_c[2] * gr_s + self.cal.h_fast_rel_c[2] * fr_s + self.cal.h_fast_atk_c[2] * fa_s,
                    c5: self.cal.h_core[4] + self.cal.h_gr_c[3] * gr_s + self.cal.h_fast_rel_c[3] * fr_s + self.cal.h_fast_atk_c[3] * fa_s,
                };
                (
                    self.dc_l.process_sample(self.os_l.process_sample(xl, |s| shape_h2345(s * 2.0, hc) * 0.5)) * out_g,
                    self.dc_r.process_sample(self.os_r.process_sample(xr, |s| shape_h2345(s * 2.0, hc) * 0.5)) * out_g,
                )
            } else {
                let ef_even = even + fr_h2 * gr_s;
                let ef_odd = odd + fr_h3 * gr_s;
                let ef_drv = (drive + fr_h2 * gr_s * 0.5).max(drive);
                (
                    (self.dc_l.process_sample(self.os_l.process_sample(xl, |s| Self::core_shape(s, ef_drv, ef_even, ef_odd))) * out_g).clamp(-1.0, 1.0),
                    (self.dc_r.process_sample(self.os_r.process_sample(xr, |s| Self::core_shape(s, ef_drv, ef_even, ef_odd))) * out_g).clamp(-1.0, 1.0),
                )
            };

            let ml = dl_aligned * (1.0 - mix) + wl * mix;
            let mr = dr_aligned * (1.0 - mix) + wr * mix;
            left[i] = (ml * (1.0 - byp) + dl * byp) as f32;
            right[i] = (mr * (1.0 - byp) + dr * byp) as f32;
        }
        self.last_gr_db = max_gr;
    }
}
