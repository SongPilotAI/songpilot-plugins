//! Uncultured — pure-MIT dual-channel all-tube harmonic saturator DSP core.
//!
//! Zero hardware vendor or model trademarks appear in this crate.

pub mod feel;

use serde::{Deserialize, Serialize};
use sp_dsp::{shape_h2345, Biquad64, HarmonicCoeffs, Oversampler4x, Smoother};

/// Three switchable valve transfer topologies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum TubeVoicing {
    #[default]
    Smooth = 0, // Triode (even-harmonic dominant)
    Crunch = 1, // Pentode 1 (rich even + odd harmonic bloom)
    Raw = 2,    // Pentode 2 (odd-dominant aggressive contour)
}

impl TubeVoicing {
    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => Self::Smooth,
            1 => Self::Crunch,
            _ => Self::Raw,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

/// Passive presence contour voicing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum PresenceMode {
    #[default]
    Off = 0,
    Mid = 1,
    High = 2,
}

impl PresenceMode {
    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => Self::Off,
            1 => Self::Mid,
            _ => Self::High,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct UnculturedParams {
    pub voicing: TubeVoicing,
    /// Drive (0..10; maps to valve input stage drive).
    pub drive: f64,
    /// Bias (0..10; lower = starved/gritty asymmetric knee, mid = nominal, higher = hotter current).
    pub bias: f64,
    /// Output makeup level (0..10).
    pub output: f64,
    pub presence: PresenceMode,
    /// Passive high-cut softening filter.
    pub lpf: bool,
    /// High-gain overdrive voicing.
    pub overdrive: bool,
    /// Parallel wet/dry mix (0..1).
    pub mix: f64,
    pub bypass: bool,
}

impl Default for UnculturedParams {
    fn default() -> Self {
        Self {
            voicing: TubeVoicing::Smooth,
            drive: 5.0,
            bias: 4.0,
            output: 3.8,
            presence: PresenceMode::Off,
            lpf: false,
            overdrive: false,
            mix: 1.0,
            bypass: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct VoicingCal {
    /// Gain trim in dB at nominal drive/output.
    pub gain_offset_db: f64,
    /// Input drive scale into waveshaper.
    pub drive_scale: f64,
    /// Exponential drive sensitivity (per 0..1 normalized drive).
    pub drive_exp_db: f64,
    /// Quadratic drive taper (dB * (drv_norm - 0.5)^2).
    pub drive_quad_db: f64,
    /// Extra sub-HPF cutoff (Hz) engaged linearly with starved bias (bias < 4).
    pub bias_starve_sub_hpf_hz: f64,
    /// Base grid asymmetry bias (produces H2).
    pub asym_bias: f64,
    /// Extra odd-order clipping weight (produces H3/H5).
    pub odd_weight: f64,
    /// Transformer LF shelf (dB), resonant LF peak, coupling-cap sub HPF, & HF shelf.
    pub lf_shelf_db: f64,
    pub lf_peak_hz: f64,
    pub lf_peak_q: f64,
    pub lf_peak_db: f64,
    pub sub_hpf_hz: f64,
    pub hf_shelf_hz: f64,
    pub hf_shelf_db: f64,
    /// Midrange dip (dB) for Raw / PK voicing around 2 kHz.
    pub mid_dip_db: f64,
    /// Optional resonant mid peak (e.g. Raw / P2 ~700 Hz peak).
    pub mid_peak_hz: f64,
    pub mid_peak_q: f64,
    pub mid_peak_db: f64,
    /// Per-voicing bias gain sensitivity (dB per unit around bias = 4.0).
    pub bias_gain_db_per_unit: f64,
    /// Full H2-H5 HarmonicCore coefficients [k_tanh, c2, c3, c4, c5] and bias slopes.
    pub h_core: [f64; 5],
    pub h_bias_c: [f64; 4],
    pub h_k_drive_scale: f64,
    pub h_c_drive_pow: f64,
    pub dc_bias: f64,
}

impl Default for VoicingCal {
    fn default() -> Self {
        Self {
            gain_offset_db: -18.0,
            drive_scale: 2.2,
            drive_exp_db: 22.0,
            drive_quad_db: 0.0,
            bias_starve_sub_hpf_hz: 0.0,
            asym_bias: 0.35,
            odd_weight: 0.45,
            lf_shelf_db: 1.6,
            lf_peak_hz: 68.0,
            lf_peak_q: 1.2,
            lf_peak_db: 0.0,
            sub_hpf_hz: 0.0,
            hf_shelf_hz: 8_000.0,
            hf_shelf_db: 2.8,
            mid_dip_db: 0.0,
            mid_peak_hz: 700.0,
            mid_peak_q: 3.0,
            mid_peak_db: 0.0,
            bias_gain_db_per_unit: -2.6367,
            h_core: [0.0; 5],
            h_bias_c: [0.0; 4],
            h_k_drive_scale: 0.0,
            h_c_drive_pow: 1.0,
            dc_bias: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct UnculturedCalibration {
    pub out_slope_db: f64,
    pub out_ref: f64,
    /// Bias knob effect on gain and odd/even balance around bias=4.0.
    pub bias_gain_db_per_unit: f64,
    pub bias_starve_odd_scale: f64,
    pub bias_asym_scale: f64,
    /// Overdrive mode pre-gain boost (dB) and hard-clip mix.
    pub overdrive_gain_db: f64,
    pub overdrive_clip_drive: f64,
    /// Passive 1-pole LPF cutoff (Hz) and transformer HF shunt attenuation when engaged.
    pub lpf_hz: f64,
    pub lpf_hf_atten_db: f64,
    /// Full HarmonicCore mode flag and overdrive residual.
    pub use_harmonic_core: bool,
    pub od_h_core: [f64; 5],
    pub od_dc_bias: f64,
    pub out_taper_quad: f64,
    /// Presence shelf / bell parameters.
    pub pres_mid_hz: f64,
    pub pres_mid_db: f64,
    pub pres_high_hz: f64,
    pub pres_high_db: f64,
    pub voicings: [VoicingCal; 3],
}

impl Default for UnculturedCalibration {
    fn default() -> Self {
        Self {
            out_slope_db: 3.8479,
            out_ref: 3.8,
            bias_gain_db_per_unit: -3.761,
            bias_starve_odd_scale: 0.25,
            bias_asym_scale: 0.08,
            overdrive_gain_db: 25.0345,
            overdrive_clip_drive: 1.925,
            lpf_hz: 18_537.9,
            lpf_hf_atten_db: -6.287,
            use_harmonic_core: true,
            od_h_core: [0.272196, -0.905396, -1.2, 0.8, 0.505382],
            od_dc_bias: 2.0,
            out_taper_quad: 0.0,
            pres_mid_hz: 10_000.0,
            pres_mid_db: 0.0733,
            pres_high_hz: 8_500.0,
            pres_high_db: 0.45,
            voicings: [
                // Smooth (Triode)
                VoicingCal {
                    gain_offset_db: -18.7871,
                    drive_scale: 1.0,
                    drive_exp_db: 29.4871,
                    drive_quad_db: -1.2085,
                    bias_starve_sub_hpf_hz: 1.74,
                    asym_bias: 0.42,
                    odd_weight: 0.28,
                    lf_shelf_db: 0.7303,
                    lf_peak_hz: 51.89, lf_peak_q: 0.4, lf_peak_db: 1.6775, sub_hpf_hz: 20.83, hf_shelf_hz: 4_906.5,
                    hf_shelf_db: 2.9675,
                    mid_dip_db: 0.0,
                    mid_peak_hz: 700.0,
                    mid_peak_q: 3.0,
                    mid_peak_db: 0.0,
                    bias_gain_db_per_unit: -2.0184,
                    h_core: [0.5371, 0.055356, -0.023794, 0.094648, 0.269778],
                    h_bias_c: [0.135439, 0.12462, -0.151464, -0.145362],
                    h_k_drive_scale: 0.309066, h_c_drive_pow: 0.1, dc_bias: 0.357086,
                },
                // Crunch (Pentode 1)
                VoicingCal {
                    gain_offset_db: -18.4647,
                    drive_scale: 1.4,
                    drive_exp_db: 27.868,
                    drive_quad_db: 0.0,
                    bias_starve_sub_hpf_hz: 22.14,
                    asym_bias: 0.38,
                    odd_weight: 0.55,
                    lf_shelf_db: 0.0,
                    lf_peak_hz: 65.29, lf_peak_q: 0.4851, lf_peak_db: 2.148, sub_hpf_hz: 6.29, hf_shelf_hz: 4_371.0,
                    hf_shelf_db: 2.3384,
                    mid_dip_db: 0.0,
                    mid_peak_hz: 700.0,
                    mid_peak_q: 3.0,
                    mid_peak_db: 0.0,
                    bias_gain_db_per_unit: -3.761,
                    h_core: [0.031149, -0.058621, -0.390482, 0.273622, -0.029409],
                    h_bias_c: [0.064663, 0.234467, -0.212888, -0.45],
                    h_k_drive_scale: 0.45419, h_c_drive_pow: 0.40586, dc_bias: 1.8,
                },
                // Raw (Pentode 2 / PK)
                VoicingCal {
                    gain_offset_db: -17.4256,
                    drive_scale: 1.5,
                    drive_exp_db: 24.6066,
                    drive_quad_db: 0.0,
                    bias_starve_sub_hpf_hz: 0.0,
                    asym_bias: 0.14,
                    odd_weight: 0.85,
                    lf_shelf_db: 0.0,
                    lf_peak_hz: 64.95, lf_peak_q: 0.4, lf_peak_db: 2.2229, sub_hpf_hz: 9.05, hf_shelf_hz: 4_429.6,
                    hf_shelf_db: 2.7289,
                    mid_dip_db: 0.3301,
                    mid_peak_hz: 687.0,
                    mid_peak_q: 3.3835,
                    mid_peak_db: 13.7904,
                    bias_gain_db_per_unit: -3.761,
                    h_core: [0.0, 0.071439, -0.408426, 0.34898, -0.083321],
                    h_bias_c: [0.0, 0.0, 0.0, 0.0],
                    h_k_drive_scale: 0.837919, h_c_drive_pow: 1.08435, dc_bias: 0.670378,
                },
            ],
        }
    }
}

/// Real-time-safe stereo 4x oversampled all-tube harmonic saturator.
pub struct UnculturedDsp {
    sr: f64,
    params: UnculturedParams,
    cal: UnculturedCalibration,
    pre_gain_smooth: Smoother,
    out_gain_smooth: Smoother,
    mix_smooth: Smoother,
    bypass_smooth: Smoother,
    sub_l: Biquad64,
    sub_r: Biquad64,
    lf_pk_l: Biquad64,
    lf_pk_r: Biquad64,
    lf_l: Biquad64,
    lf_r: Biquad64,
    hf_l: Biquad64,
    hf_r: Biquad64,
    mid_l: Biquad64,
    mid_r: Biquad64,
    mid_pk_l: Biquad64,
    mid_pk_r: Biquad64,
    pres_l: Biquad64,
    pres_r: Biquad64,
    lpf_l: Biquad64,
    lpf_r: Biquad64,
    dc_l: Biquad64,
    dc_r: Biquad64,
    os_l: Oversampler4x,
    os_r: Oversampler4x,
}

impl UnculturedDsp {
    pub fn new(sr: f64) -> Self {
        let sr = sr.max(8_000.0);
        let mut dsp = Self {
            sr,
            params: UnculturedParams::default(),
            cal: UnculturedCalibration::default(),
            pre_gain_smooth: Smoother::new(sr, 12.0, 1.0),
            out_gain_smooth: Smoother::new(sr, 12.0, 1.0),
            mix_smooth: Smoother::new(sr, 10.0, 1.0),
            bypass_smooth: Smoother::new(sr, 10.0, 0.0),
            sub_l: Biquad64::identity(),
            sub_r: Biquad64::identity(),
            lf_pk_l: Biquad64::identity(),
            lf_pk_r: Biquad64::identity(),
            lf_l: Biquad64::identity(),
            lf_r: Biquad64::identity(),
            hf_l: Biquad64::identity(),
            hf_r: Biquad64::identity(),
            mid_l: Biquad64::identity(),
            mid_r: Biquad64::identity(),
            mid_pk_l: Biquad64::identity(),
            mid_pk_r: Biquad64::identity(),
            pres_l: Biquad64::identity(),
            pres_r: Biquad64::identity(),
            lpf_l: Biquad64::identity(),
            lpf_r: Biquad64::identity(),
            dc_l: Biquad64::one_pole_highpass(sr, 6.0),
            dc_r: Biquad64::one_pole_highpass(sr, 6.0),
            os_l: Oversampler4x::new(),
            os_r: Oversampler4x::new(),
        };
        dsp.update_coeffs();
        dsp.snap_smoothers();
        dsp
    }

    pub fn set_sample_rate(&mut self, sr: f64) {
        self.sr = sr.max(8_000.0);
        self.pre_gain_smooth.prepare(self.sr, 12.0);
        self.out_gain_smooth.prepare(self.sr, 12.0);
        self.mix_smooth.prepare(self.sr, 10.0);
        self.bypass_smooth.prepare(self.sr, 10.0);
        self.dc_l = Biquad64::one_pole_highpass(self.sr, 6.0);
        self.dc_r = Biquad64::one_pole_highpass(self.sr, 6.0);
        self.update_coeffs();
        self.reset();
    }

    pub fn set_params(&mut self, params: UnculturedParams) {
        self.params = params;
        self.update_coeffs();
    }

    pub fn set_calibration(&mut self, cal: UnculturedCalibration) {
        self.cal = cal;
        self.update_coeffs();
    }

    pub fn calibration(&self) -> UnculturedCalibration {
        self.cal
    }

    fn compute_gains_db(&self) -> (f64, f64) {
        let vc = &self.cal.voicings[self.params.voicing.index()];
        let drv_norm = self.params.drive.clamp(0.0, 10.0) / 10.0;
        let drv_c = drv_norm - 0.5;
        let bias_d = self.params.bias.clamp(0.0, 10.0) - 4.0;
        let od_db = if self.params.overdrive { self.cal.overdrive_gain_db } else { 0.0 };
        let pre_db = vc.drive_exp_db * drv_c + vc.drive_quad_db * drv_c * drv_c + vc.bias_gain_db_per_unit * bias_d + od_db;
        let out_d = self.params.output.clamp(0.0, 10.0) - self.cal.out_ref;
        let out_db = vc.gain_offset_db + self.cal.out_slope_db * out_d + self.cal.out_taper_quad * out_d * out_d;
        (pre_db, out_db)
    }

    pub fn update_coeffs(&mut self) {
        let (pre_db, out_db) = self.compute_gains_db();
        self.pre_gain_smooth.set_target(10.0_f64.powf(pre_db / 20.0));
        self.out_gain_smooth.set_target(10.0_f64.powf(out_db / 20.0));
        self.mix_smooth.set_target(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.set_target(if self.params.bypass { 1.0 } else { 0.0 });

        let vc = &self.cal.voicings[self.params.voicing.index()];
        let bias_d = self.params.bias.clamp(0.0, 10.0) - 4.0;
        let starve = (-bias_d / 4.0).clamp(0.0, 1.0);
        let sub_fc = vc.sub_hpf_hz + vc.bias_starve_sub_hpf_hz * starve;
        let sub = if sub_fc > 1.0 {
            Biquad64::one_pole_highpass(self.sr, sub_fc.clamp(5.0, 120.0))
        } else {
            Biquad64::identity()
        };
        let lf_pk = if vc.lf_peak_db.abs() > 1e-4 {
            Biquad64::peak(self.sr, vc.lf_peak_hz.clamp(25.0, 250.0), vc.lf_peak_q.clamp(0.3, 4.0), vc.lf_peak_db)
        } else {
            Biquad64::identity()
        };
        let lf = if vc.lf_shelf_db.abs() > 1e-4 {
            Biquad64::low_shelf(self.sr, 120.0, 0.7, vc.lf_shelf_db)
        } else {
            Biquad64::identity()
        };
        let eff_hf_db = vc.hf_shelf_db + if self.params.lpf { self.cal.lpf_hf_atten_db } else { 0.0 };
        let hf = if eff_hf_db.abs() > 1e-4 {
            Biquad64::high_shelf(self.sr, vc.hf_shelf_hz.clamp(1_000.0, (self.sr * 0.45).max(1_000.0)), 0.65, eff_hf_db)
        } else {
            Biquad64::identity()
        };
        let mid = if vc.mid_dip_db.abs() > 1e-4 {
            Biquad64::peak(self.sr, 2_000.0, 0.65, vc.mid_dip_db)
        } else {
            Biquad64::identity()
        };
        let mid_pk = if vc.mid_peak_db.abs() > 0.01 {
            Biquad64::peak(
                self.sr,
                vc.mid_peak_hz.clamp(120.0, (self.sr * 0.42).max(120.0)),
                vc.mid_peak_q.clamp(0.4, 12.0),
                vc.mid_peak_db.clamp(-18.0, 24.0),
            )
        } else {
            Biquad64::identity()
        };
        let pres = match self.params.presence {
            PresenceMode::Off => Biquad64::identity(),
            PresenceMode::Mid => Biquad64::peak(self.sr, self.cal.pres_mid_hz.clamp(500.0, 12_000.0), 0.75, self.cal.pres_mid_db),
            PresenceMode::High => Biquad64::high_shelf(self.sr, self.cal.pres_high_hz.clamp(100.0, (self.sr * 0.45).max(100.0)), 0.7, self.cal.pres_high_db),
        };
        let lpf = if self.params.lpf {
            Biquad64::one_pole_lowpass(self.sr, self.cal.lpf_hz.clamp(100.0, (self.sr * 0.45).max(100.0)))
        } else {
            Biquad64::identity()
        };

        self.sub_l.set_coeffs_keep_state(&sub);
        self.sub_r.set_coeffs_keep_state(&sub);
        self.lf_pk_l.set_coeffs_keep_state(&lf_pk);
        self.lf_pk_r.set_coeffs_keep_state(&lf_pk);
        self.lf_l.set_coeffs_keep_state(&lf);
        self.lf_r.set_coeffs_keep_state(&lf);
        self.hf_l.set_coeffs_keep_state(&hf);
        self.hf_r.set_coeffs_keep_state(&hf);
        self.mid_l.set_coeffs_keep_state(&mid);
        self.mid_r.set_coeffs_keep_state(&mid);
        self.mid_pk_l.set_coeffs_keep_state(&mid_pk);
        self.mid_pk_r.set_coeffs_keep_state(&mid_pk);
        self.pres_l.set_coeffs_keep_state(&pres);
        self.pres_r.set_coeffs_keep_state(&pres);
        self.lpf_l.set_coeffs_keep_state(&lpf);
        self.lpf_r.set_coeffs_keep_state(&lpf);
    }

    pub fn snap_smoothers(&mut self) {
        let (pre_db, out_db) = self.compute_gains_db();
        self.pre_gain_smooth.reset(10.0_f64.powf(pre_db / 20.0));
        self.out_gain_smooth.reset(10.0_f64.powf(out_db / 20.0));
        self.mix_smooth.reset(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.reset(if self.params.bypass { 1.0 } else { 0.0 });
    }

    pub fn reset(&mut self) {
        self.sub_l.reset();
        self.sub_r.reset();
        self.lf_pk_l.reset();
        self.lf_pk_r.reset();
        self.lf_l.reset();
        self.lf_r.reset();
        self.hf_l.reset();
        self.hf_r.reset();
        self.mid_l.reset();
        self.mid_r.reset();
        self.mid_pk_l.reset();
        self.mid_pk_r.reset();
        self.pres_l.reset();
        self.pres_r.reset();
        self.lpf_l.reset();
        self.lpf_r.reset();
        self.dc_l.reset();
        self.dc_r.reset();
        self.os_l.reset();
        self.os_r.reset();
        self.snap_smoothers();
    }

    /// Dual-stage tube valve transfer normalized for clean small-signal unity slope.
    #[inline]
    fn valve_shape(x: f64, drive_k: f64, asym: f64, odd_w: f64) -> f64 {
        let k = drive_k.max(0.05);
        let bias = asym.clamp(-1.4, 1.4);
        let t0 = bias.tanh();
        let slope0 = (k * (1.0 - t0 * t0)).max(1e-4);
        // Asymmetric Class-A / triode-pentode branch (even + odd harmonics)
        let tri = ((k * x + bias).tanh() - t0) / slope0;
        // Symmetric odd-clipping pentode branch (H3/H5 saturation)
        let k_odd = k * 1.15;
        let pent = (k_odd * x).tanh() / k_odd;
        let w = odd_w.clamp(0.0, 1.0);
        let y = (1.0 - w) * tri + w * pent;
        // Soft guard keeping extreme overdrive peaks smooth without adding false odd H3 in Triode
        y / (1.0 + 0.002 * y * y).sqrt()
    }

    #[inline]
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if n == 0 {
            return;
        }
        let vc = &self.cal.voicings[self.params.voicing.index()];
        let drv_norm = self.params.drive.clamp(0.0, 10.0) / 10.0;
        let bias_d = self.params.bias.clamp(0.0, 10.0) - 4.0;
        // Starved bias (< 4) pushes slightly harder odd saturation; hot bias opens asymmetry
        let starve = (-bias_d / 4.0).clamp(0.0, 1.0);
        let odd_w = (vc.odd_weight + self.cal.bias_starve_odd_scale * starve).clamp(0.0, 0.98);
        let asym = (vc.asym_bias + self.cal.bias_asym_scale * bias_d).clamp(-1.2, 1.2);
        let mut drive_k = vc.drive_scale * (0.25 + 1.45 * drv_norm);
        if self.params.overdrive {
            drive_k *= self.cal.overdrive_clip_drive;
        }

        let use_core = self.cal.use_harmonic_core;
        let (hc, kt, dc_b) = if use_core {
            let od = if self.params.overdrive { self.cal.od_h_core } else { [0.0; 5] };
            let starve = (-bias_d / 4.0).clamp(0.0, 1.0);
            let k_t = (vc.h_core[0] + vc.h_k_drive_scale * drv_norm + od[0]).max(0.0);
            let ds = (0.35 + 0.65 * drv_norm).powf(vc.h_c_drive_pow.clamp(0.0, 3.0));
            let dc_b = (vc.dc_bias + if self.params.overdrive { self.cal.od_dc_bias } else { 0.0 }).clamp(-2.5, 2.5);
            (
                HarmonicCoeffs {
                    k_tanh: 0.0,
                    c2: vc.h_core[1] * ds + vc.h_bias_c[0] * starve + od[1],
                    c3: vc.h_core[2] * ds + vc.h_bias_c[1] * starve + od[2],
                    c4: vc.h_core[3] * ds + vc.h_bias_c[2] * starve + od[3],
                    c5: vc.h_core[4] * ds + vc.h_bias_c[3] * starve + od[4],
                },
                k_t,
                dc_b,
            )
        } else {
            (HarmonicCoeffs::ZERO, 0.0, 0.0)
        };

        for i in 0..n {
            let dry_l = left[i] as f64;
            let dry_r = right[i] as f64;
            let pre_g = self.pre_gain_smooth.next();
            let out_g = self.out_gain_smooth.next();
            let mix = self.mix_smooth.next();
            let byp = self.bypass_smooth.next();

            let (wl, wr) = if use_core {
                let eval_tube = |s: f64| -> f64 {
                    let base = if kt > 1e-6 {
                        let t0 = (kt * dc_b).tanh();
                        let slope0 = (kt * (1.0 - t0 * t0)).max(0.05);
                        ((kt * (s + dc_b)).tanh() - t0) / slope0
                    } else {
                        s
                    };
                    if s.abs() <= 8.0 {
                        let y = base + (shape_h2345(s, hc) - s);
                        let ay = y.abs();
                        if ay > 8.0 { y.signum() * (8.0 + 4.0 * ((ay - 8.0) / 4.0).tanh()) } else { y }
                    } else {
                        let x2 = s * s;
                        let d2 = 1.0 + 0.5 * x2;
                        let d3 = d2 * d2.sqrt();
                        let d4_s = 1.0 + 0.85 * x2;
                        let d4 = d4_s * d4_s;
                        let d5 = d4 * d4_s.sqrt();
                        let y = base + hc.c2 * x2 / d2 + hc.c3 * (x2 * s) / d3 + hc.c4 * (x2 * x2) / d4 + hc.c5 * (x2 * x2 * s) / d5;
                        let ay = y.abs();
                        if ay > 8.0 { y.signum() * (8.0 + 4.0 * ((ay - 8.0) / 4.0).tanh()) } else { y }
                    }
                };
                (
                    self.os_l.process_sample(dry_l * pre_g, eval_tube),
                    self.os_r.process_sample(dry_r * pre_g, eval_tube),
                )
            } else {
                (
                    self.os_l.process_sample(dry_l * pre_g, |s| Self::valve_shape(s, drive_k, asym, odd_w)),
                    self.os_r.process_sample(dry_r * pre_g, |s| Self::valve_shape(s, drive_k, asym, odd_w)),
                )
            };

            // Remove DC offset from asymmetric tube conduction, then apply passive transformer voicing
            let tl = self.lpf_l.process_sample(self.pres_l.process_sample(self.mid_pk_l.process_sample(self.mid_l.process_sample(self.hf_l.process_sample(self.lf_l.process_sample(self.lf_pk_l.process_sample(self.sub_l.process_sample(self.dc_l.process_sample(wl)))))))));
            let tr = self.lpf_r.process_sample(self.pres_r.process_sample(self.mid_pk_r.process_sample(self.mid_r.process_sample(self.hf_r.process_sample(self.lf_r.process_sample(self.lf_pk_r.process_sample(self.sub_r.process_sample(self.dc_r.process_sample(wr)))))))));

            let wet_l = (tl * out_g).clamp(-1.0, 1.0);
            let wet_r = (tr * out_g).clamp(-1.0, 1.0);

            let mixed_l = dry_l * (1.0 - mix) + wet_l * mix;
            let mixed_r = dry_r * (1.0 - mix) + wet_r * mix;
            left[i] = (mixed_l * (1.0 - byp) + dry_l * byp) as f32;
            right[i] = (mixed_r * (1.0 - byp) + dry_r * byp) as f32;
        }
    }
}

pub fn named_preset(name: &str) -> Option<UnculturedParams> {
    let p = match name {
        "triode_warm" => UnculturedParams { voicing: TubeVoicing::Smooth, drive: 5.0, bias: 4.0, output: 3.8, ..Default::default() },
        "triode_hot" => UnculturedParams { voicing: TubeVoicing::Smooth, drive: 7.8, bias: 4.0, output: 3.0, ..Default::default() },
        "p1_crunch" => UnculturedParams { voicing: TubeVoicing::Crunch, drive: 4.5, bias: 4.0, output: 3.8, ..Default::default() },
        "p1_starved" => UnculturedParams { voicing: TubeVoicing::Crunch, drive: 4.5, bias: 1.2, output: 4.2, ..Default::default() },
        "raw_bite" => UnculturedParams { voicing: TubeVoicing::Raw, drive: 7.2, bias: 4.0, output: 2.8, ..Default::default() },
        "tube_smash" => UnculturedParams { voicing: TubeVoicing::Crunch, drive: 6.2, bias: 2.2, output: 3.4, lpf: true, ..Default::default() },
        _ => return None,
    };
    Some(p)
}
