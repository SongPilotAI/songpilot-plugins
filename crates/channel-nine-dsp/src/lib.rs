//! Channel Nine: pure-MIT classic class-A three-band console equalizer DSP core.
//!
//! Models transformer flat tilt, resonant inductor low shelf with reciprocal overshoot
//! and boost/cut asymmetry, asymmetric proportional-Q mid bell with inductor frequency
//! scaling and engage-network trim shelf, and broad high shelf with passband pivot trim.
//! Zero hardware vendor, model, or geographic trademarks appear in this crate.

pub mod feel;

use serde::{Deserialize, Serialize};
use sp_dsp::{shape_h2345, Biquad64, HarmonicCoeffs, Oversampler4x, Smoother};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelNineParams {
    pub input_step: u32,    // 0=0dB/Line, 1=+10dB/Warm, 2=+20dB/Drive
    pub low_db: f64,        // -16..+16 dB
    pub mid_db: f64,        // -18..+18 dB
    pub mid_freq_idx: u32,  // 0=OFF, 1=7.0, 2=5.0, 3=3.5, 4=2.5, 5=1.75 kHz
    pub high_db: f64,       // -16..+16 dB
    pub mix: f64,
    pub bypass: bool,
}

impl Default for ChannelNineParams {
    fn default() -> Self {
        Self { input_step: 0, low_db: 0.0, mid_db: 0.0, mid_freq_idx: 0, high_db: 0.0, mix: 1.0, bypass: false }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelNineCalibration {
    pub unity_trim_db: f64,
    /// Transformer flat response tilt.
    pub tilt_low_hz: f64,
    pub tilt_low_slope: f64,
    pub tilt_low_db: f64,
    pub tilt_high_hz: f64,
    pub tilt_high_slope: f64,
    pub tilt_high_db: f64,
    /// Resonant inductor low shelf + peaking/reciprocal overshoot.
    pub low_hz: f64,
    pub low_slope: f64,
    pub low_pk_hz: f64,
    pub low_pk_q: f64,
    pub low_pk_ratio: f64,
    pub low_dip_hz: f64,
    pub low_dip_q: f64,
    pub low_dip_ratio: f64,
    pub low_scale_pos: f64,
    pub low_scale_neg: f64,
    /// Asymmetric inductor mid bell + frequency-dependent Q + engage shelf.
    pub mid_freqs_hz: [f64; 6],
    pub mid_q_pos: f64,
    pub mid_q_neg: f64,
    pub mid_q_freq_exp: f64,
    pub mid_q_gain_exp: f64,
    pub mid_scale_pos: f64,
    pub mid_scale_neg: f64,
    pub mid_eng_db: f64,
    pub mid_eng_cut_extra_db: f64,
    pub mid_eng_low_db: f64,
    pub mid_eng_low_hz: f64,
    pub mid_eng_hz: f64,
    pub mid_eng_slope: f64,
    /// Broad high shelf + passband pivot trim (dB per dB of high_db).
    pub high_hz: f64,
    pub high_slope: f64,
    pub high_scale: f64,
    pub high_scale_neg: f64,
    pub high_pivot_trim: f64,
    /// Class-A output stage saturation.
    pub core_drive: f64,
    pub core_even: f64,
    pub core_odd: f64,
    pub input_drive_mults: [f64; 3],
    pub use_harmonic_core: bool,
    pub h_core: [f64; 5],
    pub h_high_c: [f64; 4],
}

impl Default for ChannelNineCalibration {
    fn default() -> Self {
        Self {
            unity_trim_db: 0.0,
            tilt_low_hz: 120.0,
            tilt_low_slope: 0.5,
            tilt_low_db: 0.0,
            tilt_high_hz: 16_000.0,
            tilt_high_slope: 0.5,
            tilt_high_db: 0.0,
            low_hz: 60.0,
            low_slope: 0.5,
            low_pk_hz: 80.0,
            low_pk_q: 0.7,
            low_pk_ratio: 0.25,
            low_dip_hz: 240.0,
            low_dip_q: 0.6,
            low_dip_ratio: 0.15,
            low_scale_pos: 1.0,
            low_scale_neg: 1.0,
            mid_freqs_hz: feel::MID_FREQ_HZ,
            mid_q_pos: 0.8,
            mid_q_neg: 1.0,
            mid_q_freq_exp: 0.0,
            mid_q_gain_exp: 0.35,
            mid_scale_pos: 1.0,
            mid_scale_neg: 1.0,
            mid_eng_db: 0.0,
            mid_eng_cut_extra_db: 0.0,
            mid_eng_low_db: 0.0,
            mid_eng_low_hz: 120.0,
            mid_eng_hz: 16_000.0,
            mid_eng_slope: 0.5,
            high_hz: 12_000.0,
            high_slope: 0.5,
            high_scale: 1.0,
            high_scale_neg: 1.0,
            high_pivot_trim: 0.0,
            core_drive: 0.03,
            core_even: 0.025,
            core_odd: 0.01,
            input_drive_mults: [1.0, 2.0, 4.0],
            use_harmonic_core: false,
            h_core: [0.0; 5],
            h_high_c: [0.0; 4],
        }
    }
}

pub struct ChannelNineDsp {
    sr: f64,
    params: ChannelNineParams,
    cal: ChannelNineCalibration,
    trim_smooth: Smoother,
    mix_smooth: Smoother,
    bypass_smooth: Smoother,
    tilt_lo_l: Biquad64, tilt_lo_r: Biquad64,
    tilt_hi_l: Biquad64, tilt_hi_r: Biquad64,
    low_l: Biquad64, low_r: Biquad64,
    low_pk_l: Biquad64, low_pk_r: Biquad64,
    low_dip_l: Biquad64, low_dip_r: Biquad64,
    mid_eng_l: Biquad64, mid_eng_r: Biquad64,
    mid_eng_lo_l: Biquad64, mid_eng_lo_r: Biquad64,
    mid_l: Biquad64, mid_r: Biquad64,
    high_l: Biquad64, high_r: Biquad64,
    os_l: Oversampler4x, os_r: Oversampler4x,
    dry_os_l: Oversampler4x, dry_os_r: Oversampler4x,
    dc_l: Biquad64, dc_r: Biquad64,
}

impl ChannelNineDsp {
    pub fn new(sr: f64) -> Self {
        let sr = sr.max(1_000.0);
        let mut d = Self {
            sr,
            params: ChannelNineParams::default(),
            cal: ChannelNineCalibration::default(),
            trim_smooth: Smoother::new(sr, 10.0, 1.0),
            mix_smooth: Smoother::new(sr, 10.0, 1.0),
            bypass_smooth: Smoother::new(sr, 10.0, 0.0),
            tilt_lo_l: Biquad64::identity(), tilt_lo_r: Biquad64::identity(),
            tilt_hi_l: Biquad64::identity(), tilt_hi_r: Biquad64::identity(),
            low_l: Biquad64::identity(), low_r: Biquad64::identity(),
            low_pk_l: Biquad64::identity(), low_pk_r: Biquad64::identity(),
            low_dip_l: Biquad64::identity(), low_dip_r: Biquad64::identity(),
            mid_eng_l: Biquad64::identity(), mid_eng_r: Biquad64::identity(),
            mid_eng_lo_l: Biquad64::identity(), mid_eng_lo_r: Biquad64::identity(),
            mid_l: Biquad64::identity(), mid_r: Biquad64::identity(),
            high_l: Biquad64::identity(), high_r: Biquad64::identity(),
            os_l: Oversampler4x::new(),
            os_r: Oversampler4x::new(),
            dry_os_l: Oversampler4x::new(),
            dry_os_r: Oversampler4x::new(),
            dc_l: Biquad64::one_pole_highpass(sr, 3.0),
            dc_r: Biquad64::one_pole_highpass(sr, 3.0),
        };
        d.update_coeffs();
        d.snap_smoothers();
        d
    }

    pub fn set_sample_rate(&mut self, sr: f64) {
        self.sr = sr.max(1_000.0);
        self.trim_smooth.prepare(self.sr, 10.0);
        self.mix_smooth.prepare(self.sr, 10.0);
        self.bypass_smooth.prepare(self.sr, 10.0);
        self.dc_l = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.dc_r = Biquad64::one_pole_highpass(self.sr, 3.0);
        self.update_coeffs();
        self.reset();
    }

    pub fn set_params(&mut self, p: ChannelNineParams) {
        self.params = p;
        self.update_coeffs();
    }

    pub fn set_calibration(&mut self, c: ChannelNineCalibration) {
        self.cal = c;
        self.update_coeffs();
    }

    fn trim_target(&self) -> f64 {
        let hdb_raw = self.params.high_db.clamp(-16.0, 16.0);
        10.0_f64.powf((self.cal.unity_trim_db + hdb_raw * self.cal.high_pivot_trim) / 20.0)
    }

    pub fn update_coeffs(&mut self) {
        self.trim_smooth.set_target(self.trim_target());
        self.mix_smooth.set_target(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.set_target(if self.params.bypass { 1.0 } else { 0.0 });
        let nyq = (self.sr * 0.46).max(60.0);

        let tilt_lo = if self.cal.tilt_low_db.abs() > 1e-4 {
            Biquad64::low_shelf(self.sr, self.cal.tilt_low_hz.clamp(40.0, nyq.max(40.0)), self.cal.tilt_low_slope.clamp(0.25, 1.8), self.cal.tilt_low_db)
        } else {
            Biquad64::identity()
        };
        let tilt_hi = if self.cal.tilt_high_db.abs() > 1e-4 && self.sr * 0.45 >= 10_000.0 {
            Biquad64::high_shelf(self.sr, self.cal.tilt_high_hz.clamp(1_000.0, nyq.max(1_000.0)), self.cal.tilt_high_slope.clamp(0.25, 1.8), self.cal.tilt_high_db)
        } else {
            Biquad64::identity()
        };

        let lraw = self.params.low_db.clamp(-16.0, 16.0);
        let ldb = lraw * if lraw >= 0.0 { self.cal.low_scale_pos } else { self.cal.low_scale_neg };
        let (low, low_pk, low_dip) = if ldb.abs() > 1e-4 {
            (
                Biquad64::low_shelf(self.sr, self.cal.low_hz.clamp(25.0, nyq.max(25.0)), self.cal.low_slope.clamp(0.25, 1.8), ldb),
                if (ldb * self.cal.low_pk_ratio).abs() > 1e-4 {
                    Biquad64::peak(self.sr, self.cal.low_pk_hz.clamp(25.0, nyq.max(25.0)), self.cal.low_pk_q.clamp(0.25, 4.0), ldb * self.cal.low_pk_ratio)
                } else {
                    Biquad64::identity()
                },
                if (ldb * self.cal.low_dip_ratio).abs() > 1e-4 {
                    Biquad64::peak(self.sr, self.cal.low_dip_hz.clamp(40.0, nyq.max(40.0)), self.cal.low_dip_q.clamp(0.25, 4.0), -ldb * self.cal.low_dip_ratio)
                } else {
                    Biquad64::identity()
                },
            )
        } else {
            (Biquad64::identity(), Biquad64::identity(), Biquad64::identity())
        };

        let mi = (self.params.mid_freq_idx as usize).min(5);
        let (mid_eng, mid_eng_lo, mid) = if mi > 0 {
            let mraw = self.params.mid_db.clamp(-18.0, 18.0);
            let eng_db = self.cal.mid_eng_db + self.cal.mid_eng_cut_extra_db * (-mraw / 9.0).clamp(0.0, 1.0);
            let eng = if eng_db.abs() > 1e-4 {
                Biquad64::low_shelf(self.sr, self.cal.mid_eng_hz.clamp(200.0, nyq.max(200.0)), self.cal.mid_eng_slope.clamp(0.25, 1.8), eng_db)
            } else {
                Biquad64::identity()
            };
            let eng_lo = if self.cal.mid_eng_low_db.abs() > 1e-4 {
                Biquad64::low_shelf(self.sr, self.cal.mid_eng_low_hz.clamp(30.0, nyq.max(30.0)), 0.707, self.cal.mid_eng_low_db)
            } else {
                Biquad64::identity()
            };
            let mdb = mraw * if mraw >= 0.0 { self.cal.mid_scale_pos } else { self.cal.mid_scale_neg };
            let hz = self.cal.mid_freqs_hz[mi].clamp(100.0, nyq.max(100.0));
            let base_q = if mdb >= 0.0 { self.cal.mid_q_pos } else { self.cal.mid_q_neg };
            let q = (base_q * (3_500.0 / hz).powf(self.cal.mid_q_freq_exp) * (mdb.abs().max(1.0) / 9.0).powf(self.cal.mid_q_gain_exp)).clamp(0.18, 4.5);
            let bell = if mdb.abs() > 1e-4 { Biquad64::peak(self.sr, hz, q, mdb) } else { Biquad64::identity() };
            (eng, eng_lo, bell)
        } else {
            (Biquad64::identity(), Biquad64::identity(), Biquad64::identity())
        };

        let hraw = self.params.high_db.clamp(-16.0, 16.0);
        let hdb = hraw * if hraw >= 0.0 { self.cal.high_scale } else { self.cal.high_scale_neg };
        let high = if hdb.abs() > 1e-4 {
            Biquad64::high_shelf(self.sr, self.cal.high_hz.clamp(200.0, nyq.max(200.0)), self.cal.high_slope.clamp(0.25, 1.8), hdb)
        } else {
            Biquad64::identity()
        };

        self.tilt_lo_l.set_coeffs_keep_state(&tilt_lo);
        self.tilt_lo_r.set_coeffs_keep_state(&tilt_lo);
        self.tilt_hi_l.set_coeffs_keep_state(&tilt_hi);
        self.tilt_hi_r.set_coeffs_keep_state(&tilt_hi);
        self.low_l.set_coeffs_keep_state(&low);
        self.low_r.set_coeffs_keep_state(&low);
        self.low_pk_l.set_coeffs_keep_state(&low_pk);
        self.low_pk_r.set_coeffs_keep_state(&low_pk);
        self.low_dip_l.set_coeffs_keep_state(&low_dip);
        self.low_dip_r.set_coeffs_keep_state(&low_dip);
        self.mid_eng_l.set_coeffs_keep_state(&mid_eng);
        self.mid_eng_r.set_coeffs_keep_state(&mid_eng);
        self.mid_eng_lo_l.set_coeffs_keep_state(&mid_eng_lo);
        self.mid_eng_lo_r.set_coeffs_keep_state(&mid_eng_lo);
        self.mid_l.set_coeffs_keep_state(&mid);
        self.mid_r.set_coeffs_keep_state(&mid);
        self.high_l.set_coeffs_keep_state(&high);
        self.high_r.set_coeffs_keep_state(&high);
    }

    /// Analytical magnitude response in dB for the 3-band Class-A console EQ.
    pub fn frequency_response_db(&self, freqs_hz: &[f32]) -> Vec<f32> {
        if self.params.bypass {
            return vec![0.0; freqs_hz.len()];
        }
        let mix = self.params.mix.clamp(0.0, 1.0) as f32;
        freqs_hz
            .iter()
            .map(|&f| {
                let f = (f as f64).clamp(10.0, self.sr * 0.48);
                let db = self.tilt_lo_l.magnitude_db(f, self.sr)
                    + self.tilt_hi_l.magnitude_db(f, self.sr)
                    + self.low_l.magnitude_db(f, self.sr)
                    + self.low_pk_l.magnitude_db(f, self.sr)
                    + self.low_dip_l.magnitude_db(f, self.sr)
                    + self.mid_eng_l.magnitude_db(f, self.sr)
                    + self.mid_eng_lo_l.magnitude_db(f, self.sr)
                    + self.mid_l.magnitude_db(f, self.sr)
                    + self.high_l.magnitude_db(f, self.sr);
                (db as f32) * mix
            })
            .collect()
    }

    pub fn snap_smoothers(&mut self) {
        self.trim_smooth.reset(self.trim_target());
        self.mix_smooth.reset(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.reset(if self.params.bypass { 1.0 } else { 0.0 });
    }

    pub fn reset(&mut self) {
        self.tilt_lo_l.reset();
        self.tilt_lo_r.reset();
        self.tilt_hi_l.reset();
        self.tilt_hi_r.reset();
        self.low_l.reset();
        self.low_r.reset();
        self.low_pk_l.reset();
        self.low_pk_r.reset();
        self.low_dip_l.reset();
        self.low_dip_r.reset();
        self.mid_eng_l.reset();
        self.mid_eng_r.reset();
        self.mid_eng_lo_l.reset();
        self.mid_eng_lo_r.reset();
        self.mid_l.reset();
        self.mid_r.reset();
        self.high_l.reset();
        self.high_r.reset();
        self.os_l.reset();
        self.os_r.reset();
        self.dry_os_l.reset();
        self.dry_os_r.reset();
        self.dc_l.reset();
        self.dc_r.reset();
        self.snap_smoothers();
    }

    #[inline]
    fn class_a(x: f64, k: f64, even: f64, odd: f64) -> f64 {
        let mut y = if k <= 1e-6 {
            x
        } else {
            let t = (k * x).tanh();
            t / k + even * (t * t) / k
        };
        if odd > 1e-8 {
            let c = odd.clamp(0.0, 1.0);
            y = (y - c * (x * x * x)).clamp(-1.5, 1.5);
        }
        y
    }

    #[inline]
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        let mult = self.cal.input_drive_mults[(self.params.input_step as usize).min(2)];
        let drive = (self.cal.core_drive * mult).max(0.0);
        let even = self.cal.core_even;
        let odd = self.cal.core_odd * mult;
        let use_core = self.cal.use_harmonic_core;
        let h_amt = self.params.high_db.abs() / 8.0;
        let hc = HarmonicCoeffs {
            k_tanh: (self.cal.h_core[0] * mult).max(0.0),
            c2: self.cal.h_core[1] * mult + self.cal.h_high_c[0] * h_amt,
            c3: self.cal.h_core[2] * mult + self.cal.h_high_c[1] * h_amt,
            c4: self.cal.h_core[3] * mult + self.cal.h_high_c[2] * h_amt,
            c5: self.cal.h_core[4] * mult + self.cal.h_high_c[3] * h_amt,
        };
        for i in 0..n {
            let (dl, dr) = (left[i] as f64, right[i] as f64);
            let dl_aligned = self.dry_os_l.passthrough(dl);
            let dr_aligned = self.dry_os_r.passthrough(dr);
            let (trim, mix, byp) = (self.trim_smooth.next(), self.mix_smooth.next(), self.bypass_smooth.next());

            let el = self.tilt_hi_l.process_sample(self.tilt_lo_l.process_sample(dl));
            let el = self.low_dip_l.process_sample(self.low_pk_l.process_sample(self.low_l.process_sample(el)));
            let el = self.high_l.process_sample(self.mid_l.process_sample(self.mid_eng_lo_l.process_sample(self.mid_eng_l.process_sample(el))));
            let er = self.tilt_hi_r.process_sample(self.tilt_lo_r.process_sample(dr));
            let er = self.low_dip_r.process_sample(self.low_pk_r.process_sample(self.low_r.process_sample(er)));
            let er = self.high_r.process_sample(self.mid_r.process_sample(self.mid_eng_lo_r.process_sample(self.mid_eng_r.process_sample(er))));
            let (wl, wr) = if use_core {
                (
                    self.dc_l.process_sample(self.os_l.process_sample(el, |s| shape_h2345(s * 2.0, hc) * 0.5)) * trim,
                    self.dc_r.process_sample(self.os_r.process_sample(er, |s| shape_h2345(s * 2.0, hc) * 0.5)) * trim,
                )
            } else {
                (
                    (self.dc_l.process_sample(self.os_l.process_sample(el, |s| Self::class_a(s, drive, even, odd))) * trim).clamp(-1.0, 1.0),
                    (self.dc_r.process_sample(self.os_r.process_sample(er, |s| Self::class_a(s, drive, even, odd))) * trim).clamp(-1.0, 1.0),
                )
            };
            left[i] = ((dl_aligned * (1.0 - mix) + wl * mix) * (1.0 - byp) + dl * byp) as f32;
            right[i] = ((dr_aligned * (1.0 - mix) + wr * mix) * (1.0 - byp) + dr * byp) as f32;
        }
    }
}
