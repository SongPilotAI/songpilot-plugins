//! Panic Attack: pure-MIT ultra-fast VCA/opto dynamics compressor DSP core.
//!
//! Zero hardware vendor or model trademarks appear in this crate.

pub mod feel;

use serde::{Deserialize, Serialize};
use sp_dsp::{shape_h2345, Biquad64, HarmonicCoeffs, Oversampler4x, Smoother};

/// Compression ratio ladder (8 steps, matching the classic analog curve set).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum RatioMode {
    OneToOne = 0,
    TwoToOne = 1,
    ThreeToOne = 2,
    FourToOne = 3,
    #[default]
    SixToOne = 4,
    TenToOneOpto = 5,
    TwentyToOne = 6,
    Nuke = 7,
}

impl RatioMode {
    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => Self::OneToOne,
            1 => Self::TwoToOne,
            2 => Self::ThreeToOne,
            3 => Self::FourToOne,
            4 => Self::SixToOne,
            5 => Self::TenToOneOpto,
            6 => Self::TwentyToOne,
            _ => Self::Nuke,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

/// Switchable analog harmonic coloration mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum DistMode {
    #[default]
    Clean = 0,
    Dist2 = 1,
    Dist3 = 2,
}

impl DistMode {
    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => Self::Clean,
            1 => Self::Dist2,
            _ => Self::Dist3,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

/// Complete user-facing parameter set for Panic Attack.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct CompParams {
    /// Input drive / threshold push (0..10).
    pub input: f64,
    /// Output makeup gain (0..10).
    pub output: f64,
    /// Attack time knob (0..10; lower = faster).
    pub attack: f64,
    /// Release time knob (0..10; lower = faster).
    pub release: f64,
    pub ratio: RatioMode,
    /// Sidechain detector high-pass filter (~80 Hz).
    pub det_hpf: bool,
    /// Sidechain detector band emphasis (~6 kHz).
    pub det_band_emph: bool,
    /// Audio-path high-pass filter (~80 Hz).
    pub audio_hpf: bool,
    pub dist_mode: DistMode,
    /// Aggressive high-ratio fast-release mode.
    pub all_in: bool,
    /// Parallel wet/dry mix (0..1).
    pub mix: f64,
    pub bypass: bool,
}

impl Default for CompParams {
    fn default() -> Self {
        Self {
            input: 6.5,
            output: 7.0,
            attack: 5.0,
            release: 4.0,
            ratio: RatioMode::SixToOne,
            det_hpf: false,
            det_band_emph: false,
            audio_hpf: false,
            dist_mode: DistMode::Clean,
            all_in: false,
            mix: 1.0,
            bypass: false,
        }
    }
}

/// Per-ratio gain computer parameters.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct RatioCal {
    /// Internal detector threshold in dBFS (after input drive).
    pub threshold_db: f64,
    /// Soft knee width in dB.
    pub knee_db: f64,
    /// Asymptotic compression ratio (e.g. 5.8 for 4:1 rising slope).
    pub ratio: f64,
    /// Extra progressive slope curvature above threshold (dB/dB^2 clamped).
    pub progressive_slope: f64,
    /// Input-stage internal gain trim offset in dB (some ratios engage different pads).
    pub level_offset_db: f64,
    /// Attack time multiplier relative to knob curve.
    pub attack_scale: f64,
    /// Release time multiplier relative to knob curve.
    pub release_scale: f64,
}

impl Default for RatioCal {
    fn default() -> Self {
        Self {
            threshold_db: -24.0,
            knee_db: 10.0,
            ratio: 6.0,
            progressive_slope: 0.0,
            level_offset_db: 0.0,
            attack_scale: 1.0,
            release_scale: 1.0,
        }
    }
}

/// Analytical physical constants for Panic Attack.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PanicAttackCalibration {
    /// Logarithmic audio-taper pot laws: gain_db = taper_db * log10(max(val, 0.05) / 5.0)
    pub in_offset_db: f64,
    pub in_taper_db: f64,
    pub out_offset_db: f64,
    pub out_taper_db: f64,
    /// Static unity trim (in dB) when input=5.0, output=5.0.
    pub unity_trim_db: f64,
    /// Attack timing curve: ms = att_min_ms * exp(att_k * (attack / 10.0))
    pub att_min_ms: f64,
    pub att_k: f64,
    /// Fast-release timing curve (program-dependent branch): ms = rel_fast_min_ms * exp(rel_fast_k * rel_norm)
    pub rel_fast_min_ms: f64,
    pub rel_fast_k: f64,
    /// Slow-release memory branch (optical/sustained hang): ms = rel_slow_min_ms * exp(rel_slow_k * rel_norm)
    pub rel_slow_min_ms: f64,
    pub rel_slow_k: f64,
    /// Blend weight of slow-release envelope (0..1) on normal ratios.
    pub rel_slow_blend: f64,
    /// Release acceleration multiplier for short transients.
    pub rel_transient_speedup: f64,
    /// Opto mode (10:1) dedicated attack/release multipliers and slow memory weight.
    pub opto_slow_blend: f64,
    pub opto_release_ms: f64,
    pub opto_slow_release_ms: f64,
    /// All-In mode overrides.
    pub all_in_ratio: f64,
    pub all_in_thresh_offset_db: f64,
    pub all_in_knee_db: f64,
    pub all_in_attack_scale: f64,
    pub all_in_release_ms: f64,
    pub all_in_h2_drive: f64,
    pub all_in_h3_drive: f64,
    pub all_in_gain_offset_db: f64,
    /// Detector filter frequencies & boosts.
    pub det_hpf_hz: f64,
    pub det_emph_hz: f64,
    pub det_emph_q: f64,
    pub det_emph_db: f64,
    /// Audio path 80 Hz HPF frequency & Q.
    pub audio_hpf_hz: f64,
    pub audio_hpf_q: f64,
    /// Low-level static transformer voicing shelf (gentle analog contour).
    pub static_hf_hz: f64,
    pub static_hf_db: f64,
    /// Harmonic stage coefficients (4x oversampled).
    pub clean_h2_drive: f64,
    pub clean_h3_drive: f64,
    pub dist2_h2_drive: f64,
    pub dist2_h3_drive: f64,
    pub dist3_h2_drive: f64,
    pub dist3_h3_drive: f64,
    /// Measured analog makeup shifts when Dist 2/3 or Det 6K / slow attack are engaged.
    pub dist2_gain_db: f64,
    pub dist3_gain_db: f64,
    pub att_thresh_shift_db: f64,
    pub att_gain_shift_db: f64,
    pub det_emph_thresh_db: f64,
    /// Signal-dependent saturation scaling factor relative to compression amount.
    pub sat_gr_scale: f64,
    /// Optional full H2-H5 HarmonicCore mode (overrides legacy h2/h3 drives when true).
    pub use_harmonic_core: bool,
    pub clean_h: [f64; 5],
    pub dist2_h: [f64; 5],
    pub dist3_h: [f64; 5],
    pub all_in_h: [f64; 5],
    pub opto_h: [f64; 5],
    pub rel_ripple_h: [f64; 4],
    pub rel_ripple_pow: f64,
    pub dist2_gr_scale: f64,
    pub dist3_gr_scale: f64,
    /// Per-ratio calibrated settings (indexed by RatioMode).
    pub ratios: [RatioCal; 8],
}

impl Default for PanicAttackCalibration {
    fn default() -> Self {
        Self {
            in_offset_db: 0.0,
            in_taper_db: 40.0,
            out_offset_db: 0.0,
            out_taper_db: 40.0,
            unity_trim_db: 0.0,
            att_min_ms: 0.5,
            att_k: 3.5,
            rel_fast_min_ms: 30.0,
            rel_fast_k: 2.5,
            rel_slow_min_ms: 50.0,
            rel_slow_k: 3.5,
            rel_slow_blend: 0.35,
            rel_transient_speedup: 1.3,
            opto_slow_blend: 0.4,
            opto_release_ms: 25.0,
            opto_slow_release_ms: 180.0,
            all_in_ratio: 20.0,
            all_in_thresh_offset_db: 4.0,
            all_in_knee_db: 2.0,
            all_in_attack_scale: 1.0,
            all_in_release_ms: 15.0,
            all_in_h2_drive: 0.03,
            all_in_h3_drive: 0.25,
            all_in_gain_offset_db: 0.0,
            det_hpf_hz: 80.0,
            det_emph_hz: 6000.0,
            det_emph_q: 0.8,
            det_emph_db: 6.0,
            audio_hpf_hz: 80.0,
            audio_hpf_q: 0.707,
            static_hf_hz: 20_000.0,
            static_hf_db: 0.0,
            clean_h2_drive: 0.005,
            clean_h3_drive: 0.015,
            dist2_h2_drive: 0.12,
            dist2_h3_drive: 0.03,
            dist3_h2_drive: 0.03,
            dist3_h3_drive: 0.22,
            dist2_gain_db: 0.0,
            dist3_gain_db: 0.0,
            att_thresh_shift_db: 0.0,
            att_gain_shift_db: 0.0,
            det_emph_thresh_db: 0.0,
            sat_gr_scale: 0.05,
            use_harmonic_core: false,
            clean_h: [0.0; 5],
            dist2_h: [0.0; 5],
            dist3_h: [0.0; 5],
            all_in_h: [0.0; 5],
            opto_h: [0.0; 5],
            rel_ripple_h: [0.0; 4],
            rel_ripple_pow: 2.0,
            dist2_gr_scale: 0.0,
            dist3_gr_scale: 0.0,
            ratios: [
                // 0: 1:1 (gentle saturation / bus safety)
                RatioCal { threshold_db: -20.0, knee_db: 12.0, ratio: 1.05, progressive_slope: 0.0, level_offset_db: 0.0, attack_scale: 1.0, release_scale: 1.0 },
                // 1: 2:1
                RatioCal { threshold_db: -20.0, knee_db: 12.0, ratio: 2.0, progressive_slope: 0.0, level_offset_db: 0.0, attack_scale: 1.0, release_scale: 1.0 },
                // 2: 3:1
                RatioCal { threshold_db: -20.0, knee_db: 10.0, ratio: 3.0, progressive_slope: 0.0, level_offset_db: 0.0, attack_scale: 1.0, release_scale: 1.0 },
                // 3: 4:1
                RatioCal { threshold_db: -20.0, knee_db: 8.0, ratio: 4.0, progressive_slope: 0.0, level_offset_db: 0.0, attack_scale: 1.0, release_scale: 1.0 },
                // 4: 6:1
                RatioCal { threshold_db: -20.0, knee_db: 6.0, ratio: 6.0, progressive_slope: 0.0, level_offset_db: 0.0, attack_scale: 1.0, release_scale: 1.0 },
                // 5: 10:1 Opto
                RatioCal { threshold_db: -20.0, knee_db: 10.0, ratio: 10.0, progressive_slope: 0.0, level_offset_db: 0.0, attack_scale: 1.0, release_scale: 1.0 },
                // 6: 20:1
                RatioCal { threshold_db: -20.0, knee_db: 4.0, ratio: 20.0, progressive_slope: 0.0, level_offset_db: 0.0, attack_scale: 1.0, release_scale: 1.0 },
                // 7: NUKE
                RatioCal { threshold_db: -20.0, knee_db: 2.0, ratio: 40.0, progressive_slope: 0.0, level_offset_db: 0.0, attack_scale: 1.0, release_scale: 1.0 },
            ],
        }
    }
}

/// Real-time-safe stereo VCA/opto compressor with 4x oversampled harmonic stage.
pub struct PanicAttackDsp {
    sr: f64,
    params: CompParams,
    cal: PanicAttackCalibration,
    in_gain_smooth: Smoother,
    out_gain_smooth: Smoother,
    mix_smooth: Smoother,
    bypass_smooth: Smoother,
    aud_hpf_l: Biquad64,
    aud_hpf_r: Biquad64,
    det_hpf_l: Biquad64,
    det_hpf_r: Biquad64,
    det_emph_l: Biquad64,
    det_emph_r: Biquad64,
    static_hf_l: Biquad64,
    static_hf_r: Biquad64,
    dc_l: Biquad64,
    dc_r: Biquad64,
    os_l: Oversampler4x,
    os_r: Oversampler4x,
    dry_os_l: Oversampler4x,
    dry_os_r: Oversampler4x,
    // Detector / envelope state
    sc_rms_sq: f64,
    env_fast_db: f64,
    env_slow_db: f64,
    gr_db_last: f64,
}

impl PanicAttackDsp {
    pub fn new(sr: f64) -> Self {
        let sr = sr.max(8_000.0);
        let mut dsp = Self {
            sr,
            params: CompParams::default(),
            cal: PanicAttackCalibration::default(),
            in_gain_smooth: Smoother::new(sr, 10.0, 1.0),
            out_gain_smooth: Smoother::new(sr, 10.0, 1.0),
            mix_smooth: Smoother::new(sr, 10.0, 1.0),
            bypass_smooth: Smoother::new(sr, 10.0, 0.0),
            aud_hpf_l: Biquad64::identity(),
            aud_hpf_r: Biquad64::identity(),
            det_hpf_l: Biquad64::identity(),
            det_hpf_r: Biquad64::identity(),
            det_emph_l: Biquad64::identity(),
            det_emph_r: Biquad64::identity(),
            static_hf_l: Biquad64::identity(),
            static_hf_r: Biquad64::identity(),
            dc_l: Biquad64::one_pole_highpass(sr, 6.0),
            dc_r: Biquad64::one_pole_highpass(sr, 6.0),
            os_l: Oversampler4x::new(),
            os_r: Oversampler4x::new(),
            dry_os_l: Oversampler4x::new(),
            dry_os_r: Oversampler4x::new(),
            sc_rms_sq: 0.0,
            env_fast_db: 0.0,
            env_slow_db: 0.0,
            gr_db_last: 0.0,
        };
        dsp.update_coeffs();
        dsp.snap_smoothers();
        dsp
    }

    pub fn set_sample_rate(&mut self, sr: f64) {
        self.sr = sr.max(8_000.0);
        self.in_gain_smooth.prepare(self.sr, 10.0);
        self.out_gain_smooth.prepare(self.sr, 10.0);
        self.mix_smooth.prepare(self.sr, 10.0);
        self.bypass_smooth.prepare(self.sr, 10.0);
        self.dc_l = Biquad64::one_pole_highpass(self.sr, 6.0);
        self.dc_r = Biquad64::one_pole_highpass(self.sr, 6.0);
        self.update_coeffs();
        self.reset();
    }

    pub fn set_params(&mut self, params: CompParams) {
        self.params = params;
        self.update_coeffs();
    }

    pub fn params(&self) -> CompParams {
        self.params
    }

    pub fn set_calibration(&mut self, cal: PanicAttackCalibration) {
        self.cal = cal;
        self.update_coeffs();
    }

    pub fn calibration(&self) -> PanicAttackCalibration {
        self.cal
    }

    /// Most recent instantaneous gain reduction in dB (negative when compressing).
    #[inline]
    pub fn gain_reduction_db(&self) -> f64 {
        self.gr_db_last
    }

    fn input_gain_db(&self) -> f64 {
        let v = self.params.input.clamp(0.05, 10.0);
        let rcal = &self.cal.ratios[self.params.ratio.index()];
        self.cal.in_offset_db + self.cal.in_taper_db * (v / 5.0).log10() + rcal.level_offset_db
    }

    fn output_gain_db(&self) -> f64 {
        let v = self.params.output.clamp(0.05, 10.0);
        let dist_trim = match self.params.dist_mode {
            DistMode::Clean => 0.0,
            DistMode::Dist2 => self.cal.dist2_gain_db,
            DistMode::Dist3 => self.cal.dist3_gain_db,
        };
        let all_in_trim = if self.params.all_in { self.cal.all_in_gain_offset_db } else { 0.0 };
        let att_trim = if (self.params.attack - 5.0).abs() > 0.5 && self.params.ratio != RatioMode::TenToOneOpto {
            self.cal.att_gain_shift_db
        } else {
            0.0
        };
        self.cal.unity_trim_db
            + self.cal.out_offset_db
            + self.cal.out_taper_db * (v / 5.0).log10()
            + dist_trim
            + all_in_trim
            + att_trim
    }

    pub fn update_coeffs(&mut self) {
        let in_lin = 10.0_f64.powf(self.input_gain_db() / 20.0);
        let out_lin = 10.0_f64.powf(self.output_gain_db() / 20.0);
        self.in_gain_smooth.set_target(in_lin);
        self.out_gain_smooth.set_target(out_lin);
        self.mix_smooth.set_target(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.set_target(if self.params.bypass { 1.0 } else { 0.0 });

        let aud_hpf = if self.params.audio_hpf {
            Biquad64::highpass(self.sr, self.cal.audio_hpf_hz.clamp(20.0, 300.0), self.cal.audio_hpf_q.clamp(0.4, 1.5))
        } else {
            Biquad64::identity()
        };
        self.aud_hpf_l.set_coeffs_keep_state(&aud_hpf);
        self.aud_hpf_r.set_coeffs_keep_state(&aud_hpf);

        let det_hpf = if self.params.det_hpf {
            Biquad64::highpass(self.sr, self.cal.det_hpf_hz.clamp(20.0, 400.0), 0.707)
        } else {
            Biquad64::identity()
        };
        self.det_hpf_l.set_coeffs_keep_state(&det_hpf);
        self.det_hpf_r.set_coeffs_keep_state(&det_hpf);

        let det_emph = if self.params.det_band_emph {
            Biquad64::peak(
                self.sr,
                self.cal.det_emph_hz.clamp(1_000.0, 14_000.0),
                self.cal.det_emph_q.clamp(0.3, 3.0),
                self.cal.det_emph_db.clamp(-6.0, 18.0),
            )
        } else {
            Biquad64::identity()
        };
        self.det_emph_l.set_coeffs_keep_state(&det_emph);
        self.det_emph_r.set_coeffs_keep_state(&det_emph);

        let static_hf = if self.cal.static_hf_db.abs() > 1e-4 {
            Biquad64::high_shelf(self.sr, self.cal.static_hf_hz.clamp(100.0, (self.sr * 0.46).max(100.0)), 0.7, self.cal.static_hf_db)
        } else {
            Biquad64::identity()
        };
        self.static_hf_l.set_coeffs_keep_state(&static_hf);
        self.static_hf_r.set_coeffs_keep_state(&static_hf);
    }

    pub fn snap_smoothers(&mut self) {
        self.in_gain_smooth.reset(10.0_f64.powf(self.input_gain_db() / 20.0));
        self.out_gain_smooth.reset(10.0_f64.powf(self.output_gain_db() / 20.0));
        self.mix_smooth.reset(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.reset(if self.params.bypass { 1.0 } else { 0.0 });
    }

    pub fn reset(&mut self) {
        self.aud_hpf_l.reset();
        self.aud_hpf_r.reset();
        self.det_hpf_l.reset();
        self.det_hpf_r.reset();
        self.det_emph_l.reset();
        self.det_emph_r.reset();
        self.static_hf_l.reset();
        self.static_hf_r.reset();
        self.dc_l.reset();
        self.dc_r.reset();
        self.os_l.reset();
        self.os_r.reset();
        self.dry_os_l.reset();
        self.dry_os_r.reset();
        self.sc_rms_sq = 0.0;
        self.env_fast_db = 0.0;
        self.env_slow_db = 0.0;
        self.gr_db_last = 0.0;
        self.snap_smoothers();
    }

    #[inline]
    fn compute_target_gr_db(&self, level_db: f64) -> f64 {
        let rcal = &self.cal.ratios[self.params.ratio.index()];
        let (mut thr, knee, ratio) = if self.params.all_in {
            (
                rcal.threshold_db + self.cal.all_in_thresh_offset_db,
                self.cal.all_in_knee_db.max(0.5),
                self.cal.all_in_ratio.max(1.01),
            )
        } else {
            (rcal.threshold_db, rcal.knee_db.max(0.5), rcal.ratio.max(1.01))
        };
        // Classic slow-attack ceiling lift (attack > 5 raises effective clamp slightly)
        let att_excess = ((self.params.attack.clamp(0.0, 10.0) - 5.0) / 5.0).max(0.0);
        thr += self.cal.att_thresh_shift_db * att_excess;
        if self.params.det_band_emph {
            thr += self.cal.det_emph_thresh_db;
        }
        let eff_ratio = (ratio + rcal.progressive_slope * (level_db - thr).max(0.0)).max(1.01);
        let slope = 1.0 - 1.0 / eff_ratio;
        let x = level_db - thr;
        let half_w = 0.5 * knee;
        if x <= -half_w {
            0.0
        } else if x >= half_w {
            -slope * x
        } else {
            let t = x + half_w;
            -slope * (t * t) / (2.0 * knee)
        }
    }

    #[inline]
    fn nonlinear_shape(x: f64, h2: f64, h3: f64) -> f64 {
        // Strictly monotonic bounded odd saturation (tanh blend) + bounded even asymmetry (H2).
        // Zero foldover at any input amplitude.
        const K_ODD: f64 = 3.2;
        const K_EVEN: f64 = 2.6;
        let c_odd = h3.clamp(0.0, 0.98);
        let odd = (1.0 - c_odd) * x + c_odd * ((K_ODD * x).tanh() / K_ODD);
        let t_even = (K_EVEN * x).tanh();
        let even = (h2.clamp(0.0, 0.6) / K_EVEN) * (t_even * t_even);
        odd + even
    }

    #[inline]
    fn harmonic_coeffs(&self, gr_db_abs: f64) -> (f64, f64) {
        let (mut h2, mut h3) = match self.params.dist_mode {
            DistMode::Clean => (self.cal.clean_h2_drive, self.cal.clean_h3_drive),
            DistMode::Dist2 => (self.cal.dist2_h2_drive, self.cal.dist2_h3_drive),
            DistMode::Dist3 => (self.cal.dist3_h2_drive, self.cal.dist3_h3_drive),
        };
        if self.params.all_in {
            h2 = self.cal.all_in_h2_drive;
            h3 += self.cal.all_in_h3_drive;
        }
        let gr_boost = 1.0 + self.cal.sat_gr_scale * gr_db_abs.min(24.0);
        (h2 * gr_boost, h3 * gr_boost)
    }

    #[inline]
    fn harmonic_coeffs_core(&self, gr_db_abs: f64, rel_fast_ms: f64) -> HarmonicCoeffs {
        let arr = if self.params.all_in {
            self.cal.all_in_h
        } else if self.params.ratio == RatioMode::TenToOneOpto && self.params.dist_mode == DistMode::Clean {
            self.cal.opto_h
        } else {
            match self.params.dist_mode {
                DistMode::Clean => self.cal.clean_h,
                DistMode::Dist2 => self.cal.dist2_h,
                DistMode::Dist3 => self.cal.dist3_h,
            }
        };
        let gr_scale = match self.params.dist_mode {
            DistMode::Dist2 => self.cal.dist2_gr_scale,
            DistMode::Dist3 => self.cal.dist3_gr_scale,
            DistMode::Clean => self.cal.sat_gr_scale,
        };
        let gr_boost = 1.0 + gr_scale * gr_db_abs.min(24.0);
        let ripple = if self.params.all_in || self.params.ratio == RatioMode::TenToOneOpto {
            0.0
        } else {
            (gr_db_abs.min(24.0) / 10.0)
                * ((48.0 / rel_fast_ms.max(15.0))
                    .powf(self.cal.rel_ripple_pow.clamp(0.0, 2.0))
                    - 1.0)
                    .max(0.0)
        };
        HarmonicCoeffs {
            k_tanh: arr[0].max(0.0),
            c2: arr[1] * gr_boost + self.cal.rel_ripple_h[0] * ripple,
            c3: arr[2] * gr_boost + self.cal.rel_ripple_h[1] * ripple,
            c4: arr[3] * gr_boost + self.cal.rel_ripple_h[2] * ripple,
            c5: arr[4] * gr_boost + self.cal.rel_ripple_h[3] * ripple,
        }
    }

    #[inline]
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if n == 0 {
            return;
        }

        let rcal = &self.cal.ratios[self.params.ratio.index()];
        let att_norm = self.params.attack.clamp(0.0, 10.0) / 10.0;
        let rel_norm = self.params.release.clamp(0.0, 10.0) / 10.0;
        let is_opto = self.params.ratio == RatioMode::TenToOneOpto;

        let mut att_ms = self.cal.att_min_ms * (self.cal.att_k * att_norm).exp() * rcal.attack_scale;
        if self.params.all_in {
            att_ms *= self.cal.all_in_attack_scale;
        }
        att_ms = att_ms.clamp(0.15, 120.0);

        let (rel_fast_ms, rel_slow_ms, slow_blend) = if self.params.all_in {
            (self.cal.all_in_release_ms.clamp(3.0, 200.0), (self.cal.all_in_release_ms * 2.5).clamp(8.0, 500.0), 0.12)
        } else if is_opto {
            (self.cal.opto_release_ms.clamp(4.0, 300.0), self.cal.opto_slow_release_ms.clamp(25.0, 1200.0), self.cal.opto_slow_blend.clamp(0.0, 0.9))
        } else {
            let rf = self.cal.rel_fast_min_ms * (self.cal.rel_fast_k * rel_norm).exp() * rcal.release_scale;
            let rs = self.cal.rel_slow_min_ms * (self.cal.rel_slow_k * rel_norm).exp() * rcal.release_scale;
            (rf.clamp(5.0, 600.0), rs.clamp(20.0, 2500.0), self.cal.rel_slow_blend.clamp(0.0, 0.9))
        };

        let att_coeff = (-1.0 / (att_ms * 0.001 * self.sr)).exp();
        let rel_fast_coeff = (-1.0 / (rel_fast_ms * 0.001 * self.sr)).exp();
        let rel_slow_coeff = (-1.0 / (rel_slow_ms * 0.001 * self.sr)).exp();
        let sc_rms_coeff = (-1.0 / (0.0020 * self.sr)).exp();
        let trans_speed = self.cal.rel_transient_speedup.clamp(1.0, 4.0);

        for i in 0..n {
            let dry_l = left[i] as f64;
            let dry_r = right[i] as f64;
            let dry_al = self.dry_os_l.passthrough(dry_l);
            let dry_ar = self.dry_os_r.passthrough(dry_r);
            let in_g = self.in_gain_smooth.next();
            let out_g = self.out_gain_smooth.next();
            let mix = self.mix_smooth.next();
            let byp = self.bypass_smooth.next();

            // Audio path optional HPF + calibrated input drive
            let al = self.aud_hpf_l.process_sample(dry_l) * in_g;
            let ar = self.aud_hpf_r.process_sample(dry_r) * in_g;

            // Stereo-linked sidechain detector with optional HPF + 6 kHz band emphasis
            let sl = self.det_emph_l.process_sample(self.det_hpf_l.process_sample(al));
            let sr_s = self.det_emph_r.process_sample(self.det_hpf_r.process_sample(ar));
            let sc_sq = 0.5 * (sl * sl + sr_s * sr_s);
            self.sc_rms_sq = sc_rms_coeff * self.sc_rms_sq + (1.0 - sc_rms_coeff) * sc_sq;
            // Pure 2 ms RMS sidechain sensing avoids rectified half-cycle trough ripple on fast releases
            let det_amp = self.sc_rms_sq.sqrt().max(1e-10);
            let det_db = 20.0 * det_amp.log10();

            let target_gr_db = self.compute_target_gr_db(det_db);

            // Fast envelope
            if target_gr_db < self.env_fast_db {
                self.env_fast_db = att_coeff * self.env_fast_db + (1.0 - att_coeff) * target_gr_db;
            } else {
                // Program-dependent release: when slow memory isn't deeply charged, recover faster
                let diff = (self.env_fast_db - self.env_slow_db).abs();
                let rc = if diff > 3.0 && !self.params.all_in {
                    let fast_ms = (rel_fast_ms / trans_speed).max(4.0);
                    (-1.0 / (fast_ms * 0.001 * self.sr)).exp()
                } else {
                    rel_fast_coeff
                };
                self.env_fast_db = rc * self.env_fast_db + (1.0 - rc) * target_gr_db;
            }

            // Slow optical/sustained memory envelope charges at attack speed, releases slow
            if target_gr_db < self.env_slow_db {
                self.env_slow_db =
                    att_coeff * self.env_slow_db + (1.0 - att_coeff) * target_gr_db;
            } else {
                self.env_slow_db =
                    rel_slow_coeff * self.env_slow_db + (1.0 - rel_slow_coeff) * target_gr_db;
            }

            let gr_db = (1.0 - slow_blend) * self.env_fast_db + slow_blend * self.env_slow_db;
            self.gr_db_last = gr_db;
            let gr_lin = 10.0_f64.powf(gr_db / 20.0);

            // Apply VCA gain reduction (normalize back by input drive before output amp? No, keep exact dB gain law!)
            let comp_l = al * gr_lin;
            let comp_r = ar * gr_lin;

            // Scale into nominal internal clipping headroom for harmonic stage
            let wet_pre_l = self.static_hf_l.process_sample(comp_l);
            let wet_pre_r = self.static_hf_r.process_sample(comp_r);

            let (nl_l, nl_r, wet_oversampled) = if self.cal.use_harmonic_core {
                let hc = self.harmonic_coeffs_core(-gr_db, rel_fast_ms);
                if !hc.is_zero() {
                    let sl = self.dc_l.process_sample(self.os_l.process_sample(wet_pre_l, |u| shape_h2345(u * 4.0, hc) * 0.25));
                    let sr = self.dc_r.process_sample(self.os_r.process_sample(wet_pre_r, |u| shape_h2345(u * 4.0, hc) * 0.25));
                    (sl, sr, true)
                } else {
                    (wet_pre_l, wet_pre_r, false)
                }
            } else {
                let (h2, h3) = self.harmonic_coeffs(-gr_db);
                let use_os = h2.abs() > 1e-6 || h3.abs() > 1e-6;
                let l = if use_os {
                    self.dc_l.process_sample(self.os_l.process_sample(wet_pre_l, |u| Self::nonlinear_shape(u, h2, h3)))
                } else {
                    wet_pre_l
                };
                let r = if use_os {
                    self.dc_r.process_sample(self.os_r.process_sample(wet_pre_r, |u| Self::nonlinear_shape(u, h2, h3)))
                } else {
                    wet_pre_r
                };
                (l, r, use_os)
            };

            let wet_l = nl_l * out_g;
            let wet_r = nl_r * out_g;
            let (blend_dry_l, blend_dry_r) = if wet_oversampled { (dry_al, dry_ar) } else { (dry_l, dry_r) };
            let mixed_l = blend_dry_l * (1.0 - mix) + wet_l * mix;
            let mixed_r = blend_dry_r * (1.0 - mix) + wet_r * mix;

            let out_l = mixed_l * (1.0 - byp) + dry_l * byp;
            let out_r = mixed_r * (1.0 - byp) + dry_r * byp;
            left[i] = out_l as f32;
            right[i] = out_r as f32;
        }

        // Denormal guard
        if self.sc_rms_sq < 1e-24 {
            self.sc_rms_sq = 0.0;
        }
        if self.env_fast_db.abs() < 1e-12 {
            self.env_fast_db = 0.0;
        }
        if self.env_slow_db.abs() < 1e-12 {
            self.env_slow_db = 0.0;
        }
    }
}

/// Built-in presets matching key musical starting points.
pub fn named_preset(name: &str) -> Option<CompParams> {
    let p = match name {
        "unity_1to1" => CompParams { input: 5.0, output: 5.0, attack: 5.0, release: 5.0, ratio: RatioMode::OneToOne, ..Default::default() },
        "glue_2to1" => CompParams { input: 6.5, output: 6.5, attack: 5.0, release: 4.0, ratio: RatioMode::TwoToOne, ..Default::default() },
        "punch_4to1" => CompParams { input: 6.5, output: 6.5, attack: 5.0, release: 4.0, ratio: RatioMode::FourToOne, ..Default::default() },
        "opto_10to1" => CompParams { input: 6.5, output: 7.5, attack: 10.0, release: 0.0, ratio: RatioMode::TenToOneOpto, ..Default::default() },
        "nuke" => CompParams { input: 6.5, output: 8.0, attack: 5.0, release: 4.0, ratio: RatioMode::Nuke, ..Default::default() },
        "warm_dist2" => CompParams { input: 6.5, output: 6.5, attack: 5.0, release: 4.0, ratio: RatioMode::FourToOne, dist_mode: DistMode::Dist2, ..Default::default() },
        "tape_dist3" => CompParams { input: 6.5, output: 6.5, attack: 5.0, release: 4.0, ratio: RatioMode::FourToOne, dist_mode: DistMode::Dist3, ..Default::default() },
        "all_in" => CompParams { input: 6.5, output: 7.0, attack: 5.0, release: 4.0, ratio: RatioMode::FourToOne, all_in: true, ..Default::default() },
        "drum_smash" => CompParams { input: 7.8, output: 7.5, attack: 7.5, release: 2.0, ratio: RatioMode::SixToOne, det_hpf: true, dist_mode: DistMode::Dist2, ..Default::default() },
        _ => return None,
    };
    Some(p)
}
