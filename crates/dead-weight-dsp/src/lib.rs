//! Dead Weight: pure-MIT three-band passive inductor mastering equalizer DSP core.
//!
//! Zero hardware vendor or model trademarks appear in this crate.

pub mod feel;

use serde::{Deserialize, Serialize};
use sp_dsp::{shape_h2345, Biquad64, HarmonicCoeffs, Oversampler4x, Smoother};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DeadWeightParams {
    /// Low shelf boost/cut (-15..+15 dB, 3 dB steps).
    pub low_db: f64,
    /// Mid band boost/cut (-8..+8 dB, 2 dB steps).
    pub mid_db: f64,
    /// Mid frequency step index (0..5: 700, 1k, 1.5k, 2.3k, 3.5k, 5.6k).
    pub mid_freq_idx: u32,
    /// Passive high-cut contour filter (gentle high-shelf roll-off).
    pub mid_sw1: bool,
    /// Passive low-cut high-pass filter (~75 Hz 6 dB/oct).
    pub mid_sw2: bool,
    /// High shelf boost/cut (-15..+15 dB, 3 dB steps).
    pub high_db: f64,
    /// Parallel wet/dry mix (0..1).
    pub mix: f64,
    pub bypass: bool,
}

impl Default for DeadWeightParams {
    fn default() -> Self {
        Self {
            low_db: 0.0,
            mid_db: 0.0,
            mid_freq_idx: 2,
            mid_sw1: false,
            mid_sw2: false,
            high_db: 0.0,
            mix: 1.0,
            bypass: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DeadWeightCalibration {
    pub unity_trim_db: f64,
    pub tilt_low_hz: f64,
    pub tilt_low_slope: f64,
    pub tilt_low_db: f64,
    pub tilt_high_hz: f64,
    pub tilt_high_slope: f64,
    pub tilt_high_db: f64,
    pub band_load_db: f64,
    pub low_hz_6: f64,
    pub low_hz_mid: f64,
    pub low_hz_max: f64,
    pub low_slope: f64,
    pub low_scale_6: f64,
    pub low_scale_mid: f64,
    pub low_scale_max: f64,
    /// Reciprocal passive inductor dip near ±6..±9 dB that collapses toward 0 at ±15 dB.
    pub low_dip_hz: f64,
    pub low_dip_q: f64,
    pub low_dip_db_at_6: f64,
    pub low_dip_db_at_9: f64,
    pub mid_q_boost: f64,
    pub mid_q_cut: f64,
    pub mid_scale_boost: f64,
    pub mid_scale_cut: f64,
    pub mid_cut_pow: f64,
    pub mid_freqs_hz: [f64; 6],
    /// SW1: gentle passive high-cut shelf contour + passband insertion trim.
    pub sw1_hs_hz: f64,
    pub sw1_hs_slope: f64,
    pub sw1_hs_db: f64,
    pub sw1_trim_db: f64,
    /// SW2: passive 1st-order high-pass filter cutoff.
    pub sw2_hpf_hz: f64,
    pub high_hz: f64,
    pub high_slope: f64,
    pub high_scale: f64,
    /// Subtle passive transformer/inductor core harmonic drive (0 = linear).
    pub core_drive: f64,
    pub core_even: f64,
    /// Optional 3-source H2-H5 HarmonicCore (baseline amp + mid inductor + SW1 high-cut winding).
    pub use_harmonic_core: bool,
    pub base_h: [f64; 5],
    pub low_h: [f64; 4],
    pub mid_h: [f64; 4],
    pub sw1_h: [f64; 4],
}

impl Default for DeadWeightCalibration {
    fn default() -> Self {
        Self {
            unity_trim_db: 0.0,
            tilt_low_hz: 120.0,
            tilt_low_slope: 0.5,
            tilt_low_db: 0.0,
            tilt_high_hz: 16_000.0,
            tilt_high_slope: 0.5,
            tilt_high_db: 0.0,
            band_load_db: 0.0,
            low_hz_6: 65.0,
            low_hz_mid: 80.0,
            low_hz_max: 95.0,
            low_slope: 0.5,
            low_scale_6: 1.0,
            low_scale_mid: 1.0,
            low_scale_max: 1.0,
            low_dip_hz: 240.0,
            low_dip_q: 0.5,
            low_dip_db_at_6: -0.8,
            low_dip_db_at_9: -1.3,
            mid_q_boost: 1.0,
            mid_q_cut: 0.7,
            mid_scale_boost: 1.0,
            mid_scale_cut: 1.0,
            mid_cut_pow: 1.0,
            mid_freqs_hz: feel::MID_FREQ_HZ,
            sw1_hs_hz: 16_000.0,
            sw1_hs_slope: 0.5,
            sw1_hs_db: -6.0,
            sw1_trim_db: 0.0,
            sw2_hpf_hz: 80.0,
            high_hz: 8_000.0,
            high_slope: 0.5,
            high_scale: 1.0,
            core_drive: 0.02,
            core_even: 0.015,
            use_harmonic_core: false,
            base_h: [0.0; 5],
            low_h: [0.0; 4],
            mid_h: [0.0; 4],
            sw1_h: [0.0; 4],
        }
    }
}

pub struct DeadWeightDsp {
    sr: f64,
    params: DeadWeightParams,
    cal: DeadWeightCalibration,
    trim_smooth: Smoother,
    mix_smooth: Smoother,
    bypass_smooth: Smoother,
    low_l: Biquad64,
    low_r: Biquad64,
    low_dip_l: Biquad64,
    low_dip_r: Biquad64,
    mid_l: Biquad64,
    mid_r: Biquad64,
    high_l: Biquad64,
    high_r: Biquad64,
    sw1_l: Biquad64,
    sw1_r: Biquad64,
    sw2_l: Biquad64,
    sw2_r: Biquad64,
    tilt_lo_l: Biquad64,
    tilt_lo_r: Biquad64,
    tilt_hi_l: Biquad64,
    tilt_hi_r: Biquad64,
    os_l: Oversampler4x,
    os_r: Oversampler4x,
    dc_l: Biquad64,
    dc_r: Biquad64,
    os_pre_l: Oversampler4x,
    os_pre_r: Oversampler4x,
    dry_os_l: Oversampler4x,
    dry_os_r: Oversampler4x,
    dry_os2_l: Oversampler4x,
    dry_os2_r: Oversampler4x,
    dc_pre_l: Biquad64,
    dc_pre_r: Biquad64,
}

impl DeadWeightDsp {
    pub fn new(sr: f64) -> Self {
        let sr = sr.max(1_000.0);
        let mut dsp = Self {
            sr,
            params: DeadWeightParams::default(),
            cal: DeadWeightCalibration::default(),
            trim_smooth: Smoother::new(sr, 10.0, 1.0),
            mix_smooth: Smoother::new(sr, 10.0, 1.0),
            bypass_smooth: Smoother::new(sr, 10.0, 0.0),
            low_l: Biquad64::identity(),
            low_r: Biquad64::identity(),
            low_dip_l: Biquad64::identity(),
            low_dip_r: Biquad64::identity(),
            mid_l: Biquad64::identity(),
            mid_r: Biquad64::identity(),
            high_l: Biquad64::identity(),
            high_r: Biquad64::identity(),
            sw1_l: Biquad64::identity(),
            sw1_r: Biquad64::identity(),
            sw2_l: Biquad64::identity(),
            sw2_r: Biquad64::identity(),
            tilt_lo_l: Biquad64::identity(),
            tilt_lo_r: Biquad64::identity(),
            tilt_hi_l: Biquad64::identity(),
            tilt_hi_r: Biquad64::identity(),
            os_l: Oversampler4x::new(),
            os_r: Oversampler4x::new(),
            dc_l: Biquad64::one_pole_highpass(sr, 3.0),
            dc_r: Biquad64::one_pole_highpass(sr, 3.0),
            os_pre_l: Oversampler4x::new(),
            os_pre_r: Oversampler4x::new(),
            dry_os_l: Oversampler4x::new(),
            dry_os_r: Oversampler4x::new(),
            dry_os2_l: Oversampler4x::new(),
            dry_os2_r: Oversampler4x::new(),
            dc_pre_l: Biquad64::one_pole_highpass(sr, 3.0),
            dc_pre_r: Biquad64::one_pole_highpass(sr, 3.0),
        };
        dsp.update_coeffs();
        dsp.snap_smoothers();
        dsp
    }

    pub fn set_sample_rate(&mut self, sr: f64) {
        self.sr = sr.max(1_000.0);
        self.trim_smooth.prepare(self.sr, 10.0);
        self.mix_smooth.prepare(self.sr, 10.0);
        self.bypass_smooth.prepare(self.sr, 10.0);
        self.dc_l = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.dc_r = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.dc_pre_l = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.dc_pre_r = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.update_coeffs();
        self.reset();
    }

    pub fn set_params(&mut self, params: DeadWeightParams) {
        self.params = params;
        self.update_coeffs();
    }

    pub fn set_calibration(&mut self, cal: DeadWeightCalibration) {
        self.cal = cal;
        self.update_coeffs();
    }

    pub fn calibration(&self) -> DeadWeightCalibration {
        self.cal
    }

    fn first_order_hpf(sr: f64, f_hz: f64) -> Biquad64 {
        let nyq = (sr * 0.48).max(20.0);
        let fc = f_hz.clamp(10.0, nyq);
        let t = (std::f64::consts::PI * fc / sr).tan();
        Biquad64::from_coeffs(1.0, -1.0, 0.0, 1.0 + t, t - 1.0, 0.0)
    }

    fn trim_db(&self) -> f64 {
        let low_n = self.params.low_db.clamp(-15.0, 15.0).abs() / 15.0;
        let high_n = self.params.high_db.clamp(-15.0, 15.0).abs() / 15.0;
        self.cal.unity_trim_db
            + if self.params.mid_sw1 { self.cal.sw1_trim_db } else { 0.0 }
            + self.cal.band_load_db * low_n * high_n
    }

    pub fn update_coeffs(&mut self) {
        let total_trim_db = self.trim_db();
        self.trim_smooth.set_target(10.0_f64.powf(total_trim_db / 20.0));
        self.mix_smooth.set_target(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.set_target(if self.params.bypass { 1.0 } else { 0.0 });

        let nyq = (self.sr * 0.46).max(60.0);
        let low_raw = self.params.low_db.clamp(-15.0, 15.0);
        let low_abs = low_raw.abs();
        let (low_scale, low_hz, dip_db_abs) = if low_abs <= 6.0 {
            let t = (low_abs / 6.0).clamp(0.0, 1.0);
            (
                self.cal.low_scale_6,
                self.cal.low_hz_6,
                self.cal.low_dip_db_at_6 * t,
            )
        } else if low_abs <= 9.0 {
            let t = ((low_abs - 6.0) / 3.0).clamp(0.0, 1.0);
            (
                self.cal.low_scale_6 + (self.cal.low_scale_mid - self.cal.low_scale_6) * t,
                self.cal.low_hz_6 + (self.cal.low_hz_mid - self.cal.low_hz_6) * t,
                self.cal.low_dip_db_at_6 + (self.cal.low_dip_db_at_9 - self.cal.low_dip_db_at_6) * t,
            )
        } else {
            let t = ((low_abs - 9.0) / 6.0).clamp(0.0, 1.0);
            (
                self.cal.low_scale_mid + (self.cal.low_scale_max - self.cal.low_scale_mid) * t,
                self.cal.low_hz_mid + (self.cal.low_hz_max - self.cal.low_hz_mid) * t,
                self.cal.low_dip_db_at_9 * (1.0 - t).max(0.0),
            )
        };
        let low_hz = low_hz.clamp(20.0, nyq);
        let low_db = low_raw * low_scale;
        let low = if low_abs > 1e-4 {
            Biquad64::low_shelf(self.sr, low_hz, self.cal.low_slope.clamp(0.25, 1.8), low_db)
        } else {
            Biquad64::identity()
        };
        let dip_db = low_raw.signum() * dip_db_abs;
        let low_dip = if dip_db.abs() > 1e-4 {
            Biquad64::peak(
                self.sr,
                self.cal.low_dip_hz.clamp(60.0, nyq),
                self.cal.low_dip_q.clamp(0.25, 4.0),
                dip_db,
            )
        } else {
            Biquad64::identity()
        };

        let idx = (self.params.mid_freq_idx as usize).min(5);
        let mid_raw = self.params.mid_db.clamp(-8.0, 8.0);
        let (base_mid_q, mid_scale) = if mid_raw >= 0.0 {
            (self.cal.mid_q_boost, self.cal.mid_scale_boost)
        } else {
            (self.cal.mid_q_cut, self.cal.mid_scale_cut)
        };
        let q_prop = 10.0_f64.powf((mid_raw.abs() - 8.0) / 40.0);
        let mid_q = base_mid_q * q_prop;
        let mid_f = self.cal.mid_freqs_hz[idx].clamp(100.0, nyq);
        let mid_db = if mid_raw >= 0.0 {
            mid_raw * mid_scale
        } else {
            -8.0 * (mid_raw.abs() / 8.0).powf(self.cal.mid_cut_pow.clamp(0.4, 2.2)) * mid_scale
        };
        let mid = if mid_raw.abs() > 1e-4 {
            Biquad64::peak(self.sr, mid_f, mid_q.clamp(0.25, 4.0), mid_db)
        } else {
            Biquad64::identity()
        };

        let high_db = self.params.high_db.clamp(-15.0, 15.0) * self.cal.high_scale;
        let high_f = self.cal.high_hz.clamp(100.0, nyq);
        let high = if high_db.abs() > 1e-4 {
            Biquad64::high_shelf(self.sr, high_f, self.cal.high_slope.clamp(0.25, 1.8), high_db)
        } else {
            Biquad64::identity()
        };

        let sw1 = if self.params.mid_sw1 {
            Biquad64::high_shelf(
                self.sr,
                self.cal.sw1_hs_hz.clamp(500.0, nyq),
                self.cal.sw1_hs_slope.clamp(0.2, 1.5),
                self.cal.sw1_hs_db,
            )
        } else {
            Biquad64::identity()
        };
        let sw2 = if self.params.mid_sw2 {
            Self::first_order_hpf(self.sr, self.cal.sw2_hpf_hz)
        } else {
            Biquad64::identity()
        };

        self.low_l.set_coeffs_keep_state(&low);
        self.low_r.set_coeffs_keep_state(&low);
        self.low_dip_l.set_coeffs_keep_state(&low_dip);
        self.low_dip_r.set_coeffs_keep_state(&low_dip);
        self.mid_l.set_coeffs_keep_state(&mid);
        self.mid_r.set_coeffs_keep_state(&mid);
        self.high_l.set_coeffs_keep_state(&high);
        self.high_r.set_coeffs_keep_state(&high);
        self.sw1_l.set_coeffs_keep_state(&sw1);
        self.sw1_r.set_coeffs_keep_state(&sw1);
        let tilt_lo = if self.cal.tilt_low_db.abs() > 1e-4 {
            Biquad64::low_shelf(self.sr, self.cal.tilt_low_hz.clamp(25.0, nyq), self.cal.tilt_low_slope.clamp(0.25, 1.8), self.cal.tilt_low_db)
        } else {
            Biquad64::identity()
        };
        let tilt_hi = if self.cal.tilt_high_db.abs() > 1e-4 {
            Biquad64::high_shelf(self.sr, self.cal.tilt_high_hz.clamp(500.0, nyq), self.cal.tilt_high_slope.clamp(0.25, 1.8), self.cal.tilt_high_db)
        } else {
            Biquad64::identity()
        };
        self.tilt_lo_l.set_coeffs_keep_state(&tilt_lo);
        self.tilt_lo_r.set_coeffs_keep_state(&tilt_lo);
        self.tilt_hi_l.set_coeffs_keep_state(&tilt_hi);
        self.tilt_hi_r.set_coeffs_keep_state(&tilt_hi);
        self.sw2_l.set_coeffs_keep_state(&sw2);
        self.sw2_r.set_coeffs_keep_state(&sw2);
    }

    /// Analytical magnitude response in dB for the current EQ and contour filter settings.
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
                    + self.mid_l.magnitude_db(f, self.sr)
                    + self.high_l.magnitude_db(f, self.sr)
                    + self.sw1_l.magnitude_db(f, self.sr)
                    + self.sw2_l.magnitude_db(f, self.sr)
                    + self.tilt_lo_l.magnitude_db(f, self.sr)
                    + self.tilt_hi_l.magnitude_db(f, self.sr);
                (db as f32) * mix
            })
            .collect()
    }

    pub fn snap_smoothers(&mut self) {
        let total_trim_db = self.trim_db();
        self.trim_smooth.reset(10.0_f64.powf(total_trim_db / 20.0));
        self.mix_smooth.reset(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.reset(if self.params.bypass { 1.0 } else { 0.0 });
    }

    pub fn reset(&mut self) {
        self.low_l.reset();
        self.low_r.reset();
        self.low_dip_l.reset();
        self.low_dip_r.reset();
        self.mid_l.reset();
        self.mid_r.reset();
        self.high_l.reset();
        self.high_r.reset();
        self.sw1_l.reset();
        self.sw1_r.reset();
        self.sw2_l.reset();
        self.sw2_r.reset();
        self.tilt_lo_l.reset();
        self.tilt_lo_r.reset();
        self.tilt_hi_l.reset();
        self.tilt_hi_r.reset();
        self.os_l.reset();
        self.os_r.reset();
        self.dc_l.reset();
        self.dc_r.reset();
        self.os_pre_l.reset();
        self.os_pre_r.reset();
        self.dry_os_l.reset();
        self.dry_os_r.reset();
        self.dry_os2_l.reset();
        self.dry_os2_r.reset();
        self.dc_pre_l.reset();
        self.dc_pre_r.reset();
        self.snap_smoothers();
    }

    #[inline]
    fn core_shape(x: f64, drive: f64, even: f64) -> f64 {
        if drive <= 1e-6 {
            return x;
        }
        let k = drive;
        let t = (k * x).tanh();
        t / k + even * (t * t) / k
    }

    #[inline]
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        let drive = self.cal.core_drive.max(0.0);
        let even = self.cal.core_even;
        let use_core = self.cal.use_harmonic_core;
        let (hc_pre, hc_post) = if use_core {
            let l_amt = (self.params.low_db.abs() / 15.0).clamp(0.0, 1.0);
            let m_amt = (self.params.mid_db.abs() / 8.0).clamp(0.0, 1.0);
            let s1 = if self.params.mid_sw1 { 1.0 } else { 0.0 };
            (
                HarmonicCoeffs {
                    k_tanh: self.cal.base_h[0].max(0.0),
                    c2: self.cal.base_h[1],
                    c3: self.cal.base_h[2],
                    c4: self.cal.base_h[3],
                    c5: self.cal.base_h[4],
                },
                HarmonicCoeffs {
                    k_tanh: 0.0,
                    c2: self.cal.low_h[0] * l_amt + self.cal.mid_h[0] * m_amt + self.cal.sw1_h[0] * s1,
                    c3: self.cal.low_h[1] * l_amt + self.cal.mid_h[1] * m_amt + self.cal.sw1_h[1] * s1,
                    c4: self.cal.low_h[2] * l_amt + self.cal.mid_h[2] * m_amt + self.cal.sw1_h[2] * s1,
                    c5: self.cal.low_h[3] * l_amt + self.cal.mid_h[3] * m_amt + self.cal.sw1_h[3] * s1,
                },
            )
        } else {
            (HarmonicCoeffs::ZERO, HarmonicCoeffs::ZERO)
        };
        let has_post = !hc_post.is_zero();
        for i in 0..n {
            let dl = left[i] as f64;
            let dr = right[i] as f64;
            let dl_a1 = self.dry_os_l.passthrough(dl);
            let dr_a1 = self.dry_os_r.passthrough(dr);
            let dl_a2 = self.dry_os2_l.passthrough(dl_a1);
            let dr_a2 = self.dry_os2_r.passthrough(dr_a1);
            let trim = self.trim_smooth.next();
            let mix = self.mix_smooth.next();
            let byp = self.bypass_smooth.next();

            let (in_l, in_r) = if use_core {
                // Baseline core sits PRE-EQ so mid cuts do not collapse H2-H5
                (
                    self.dc_pre_l.process_sample(self.os_pre_l.process_sample(dl, |s| shape_h2345(s, hc_pre))),
                    self.dc_pre_r.process_sample(self.os_pre_r.process_sample(dr, |s| shape_h2345(s, hc_pre))),
                )
            } else {
                (dl, dr)
            };
            let el = self.tilt_hi_l.process_sample(self.tilt_lo_l.process_sample(self.sw2_l.process_sample(self.sw1_l.process_sample(self.high_l.process_sample(self.mid_l.process_sample(self.low_dip_l.process_sample(self.low_l.process_sample(in_l))))))));
            let er = self.tilt_hi_r.process_sample(self.tilt_lo_r.process_sample(self.sw2_r.process_sample(self.sw1_r.process_sample(self.high_r.process_sample(self.mid_r.process_sample(self.low_dip_r.process_sample(self.low_r.process_sample(in_r))))))));
            let (wl, wr) = if use_core {
                if has_post {
                    (
                        self.dc_l.process_sample(self.os_l.process_sample(el, |s| shape_h2345(s, hc_post))) * trim,
                        self.dc_r.process_sample(self.os_r.process_sample(er, |s| shape_h2345(s, hc_post))) * trim,
                    )
                } else {
                    (el * trim, er * trim)
                }
            } else {
                (
                    (self.dc_l.process_sample(self.os_l.process_sample(el, |s| Self::core_shape(s, drive, even))) * trim).clamp(-1.0, 1.0),
                    (self.dc_r.process_sample(self.os_r.process_sample(er, |s| Self::core_shape(s, drive, even))) * trim).clamp(-1.0, 1.0),
                )
            };

            let (dl_aligned, dr_aligned) = if use_core && has_post {
                (dl_a2, dr_a2)
            } else {
                (dl_a1, dr_a1)
            };
            let ml = dl_aligned * (1.0 - mix) + wl * mix;
            let mr = dr_aligned * (1.0 - mix) + wr * mix;
            left[i] = (ml * (1.0 - byp) + dl * byp) as f32;
            right[i] = (mr * (1.0 - byp) + dr * byp) as f32;
        }
    }
}
