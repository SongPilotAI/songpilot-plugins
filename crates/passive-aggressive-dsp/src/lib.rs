//! Four-band parallel passive tube mastering equalizer DSP core.
//!
//! Pure MIT license. Zero external hardware brand names or trademarks.

pub mod feel;

use serde::{Deserialize, Serialize};
use sp_dsp::{
    Biquad64, CascadeFilter, InductorCoreParams, InductorCoreStage, Smoother, TubeParams,
    TubeTransformerStage,
};

pub use feel::DisplayMode;

/// Exact 11-step overlapping band frequency grids (Hz).
pub const LOW_FREQS: [f64; 11] = [
    22.0, 33.0, 47.0, 68.0, 100.0, 150.0, 220.0, 330.0, 470.0, 680.0, 1000.0,
];
pub const LOW_MID_FREQS: [f64; 11] = [
    82.0, 120.0, 180.0, 270.0, 390.0, 560.0, 820.0, 1200.0, 1800.0, 2700.0, 3900.0,
];
pub const HIGH_MID_FREQS: [f64; 11] = [
    220.0, 330.0, 470.0, 680.0, 1000.0, 1500.0, 2200.0, 3300.0, 4700.0, 6800.0, 10000.0,
];
pub const HIGH_FREQS: [f64; 11] = [
    560.0, 820.0, 1200.0, 1800.0, 2700.0, 3900.0, 5600.0, 8200.0, 12000.0, 16000.0, 27000.0,
];

pub const BAND_FREQS: [[f64; 11]; 4] = [LOW_FREQS, LOW_MID_FREQS, HIGH_MID_FREQS, HIGH_FREQS];

/// 6-position passive HPF/LPF switches (0 = Off).
pub const HPF_MASTERING: [Option<f64>; 6] = [None, Some(12.0), Some(16.0), Some(23.0), Some(30.0), Some(39.0)];
pub const LPF_MASTERING: [Option<f64>; 6] = [
    None,
    Some(15_000.0),
    Some(20_000.0),
    Some(27_000.0),
    Some(40_000.0),
    Some(52_000.0),
];
pub const HPF_STANDARD: [Option<f64>; 6] = [None, Some(22.0), Some(39.0), Some(68.0), Some(120.0), Some(220.0)];
pub const LPF_STANDARD: [Option<f64>; 6] = [
    None,
    Some(6_000.0),
    Some(7_500.0),
    Some(9_000.0),
    Some(12_000.0),
    Some(18_000.0),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Voicing {
    Mastering,
    Standard,
}

impl Voicing {
    pub fn from_index(idx: u32) -> Self {
        if idx == 0 {
            Self::Mastering
        } else {
            Self::Standard
        }
    }

    pub fn to_index(self) -> u32 {
        match self {
            Self::Mastering => 0,
            Self::Standard => 1,
        }
    }

    pub fn max_gain_db(self) -> f64 {
        match self {
            Self::Mastering => 11.0,
            Self::Standard => 20.0,
        }
    }

    pub fn hpf_freq(self, idx: usize) -> Option<f64> {
        let i = idx.min(5);
        match self {
            Self::Mastering => HPF_MASTERING[i],
            Self::Standard => HPF_STANDARD[i],
        }
    }

    pub fn lpf_freq(self, idx: usize) -> Option<f64> {
        let i = idx.min(5);
        match self {
            Self::Mastering => LPF_MASTERING[i],
            Self::Standard => LPF_STANDARD[i],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BandMode {
    Off,
    Boost,
    Cut,
}

impl BandMode {
    pub fn from_index(idx: u32) -> Self {
        match idx {
            1 => Self::Boost,
            2 => Self::Cut,
            _ => Self::Off,
        }
    }

    pub fn to_index(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::Boost => 1,
            Self::Cut => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BandShape {
    Shelf,
    Bell,
}

impl BandShape {
    pub fn from_index(idx: u32) -> Self {
        if idx == 0 {
            Self::Shelf
        } else {
            Self::Bell
        }
    }

    pub fn to_index(self) -> u32 {
        match self {
            Self::Shelf => 0,
            Self::Bell => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct BandParams {
    pub mode: BandMode,
    pub shape: BandShape,
    pub freq_idx: usize,
    /// Normalized gain 0.0..=1.0 (scaled by voicing max gain and bandwidth coupling).
    pub gain_norm: f64,
    /// Normalized bandwidth 0.0 (widest / Vague) ..= 1.0 (narrowest / Specific).
    pub bandwidth_norm: f64,
}

impl Default for BandParams {
    fn default() -> Self {
        Self {
            mode: BandMode::Off,
            shape: BandShape::Bell,
            freq_idx: 4,
            gain_norm: 0.0,
            bandwidth_norm: 0.5,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct EqParams {
    pub voicing: Voicing,
    pub bypass: bool,
    pub tube_drive: f64,
    pub output_trim_db: f64,
    pub hpf_idx: usize,
    pub lpf_idx: usize,
    pub bands: [BandParams; 4],
}

impl Default for EqParams {
    fn default() -> Self {
        Self {
            voicing: Voicing::Mastering,
            bypass: false,
            tube_drive: 0.15,
            output_trim_db: 0.0,
            hpf_idx: 0,
            lpf_idx: 0,
            bands: [
                BandParams {
                    mode: BandMode::Off,
                    shape: BandShape::Shelf,
                    freq_idx: 3, // 68 Hz
                    gain_norm: 0.0,
                    bandwidth_norm: 0.5,
                },
                BandParams {
                    mode: BandMode::Off,
                    shape: BandShape::Bell,
                    freq_idx: 4, // 390 Hz
                    gain_norm: 0.0,
                    bandwidth_norm: 0.5,
                },
                BandParams {
                    mode: BandMode::Off,
                    shape: BandShape::Bell,
                    freq_idx: 6, // 2.2 kHz
                    gain_norm: 0.0,
                    bandwidth_norm: 0.5,
                },
                BandParams {
                    mode: BandMode::Off,
                    shape: BandShape::Shelf,
                    freq_idx: 8, // 12 kHz
                    gain_norm: 0.0,
                    bandwidth_norm: 0.5,
                },
            ],
        }
    }
}

/// Tunable physical constants fitted against real hardware measurements.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PassiveCalibration {
    pub tube_drive_scale: f64,
    pub tube_asymmetry: f64,
    pub use_calibrated_tube: bool,
    pub tube_k_base: f64,
    pub tube_k_scale: f64,
    pub tube_fixed_bias: f64,
    pub tube_knee_drive: f64,
    pub tube_knee_thresh: f64,
    pub tube_knee_soft: f64,
    pub tube_c4_base: f64,
    pub tube_c5_base: f64,
    pub transformer_lf_bump_db: f64,
    pub transformer_hf_hz: f64,
    pub transformer_hf_slope: f64,
    pub transformer_hf_db: f64,
    pub inductor_odd_drive: f64,
    pub inductor_even_drive: f64,
    pub inductor_even4_drive: f64,
    pub inductor_even_knee: f64,
    pub inductor_flux_hz: f64,
    pub inductor_flux_lf_db: f64,
    pub inductor_cut_scale: f64,
    pub inductor_g_sat: f64,
    pub inductor_band_weights: [f64; 4],
    pub gain_taper_exp: f64,
    pub bell_freq_mult: f64,
    pub bell_q_min: f64,
    pub bell_q_max: f64,
    pub bell_wide_gain_scale: f64,
    pub bell_gain_q_exp: f64,
    pub shelf_bw_pow: f64,
    pub hs_bw_pow: f64,
    pub ls_gain_fc_exp: f64,
    pub ls_narrow_gain_fc_exp: f64,
    pub ls_dip_gain_fc_exp: f64,
    pub ls_fc_wide_mult: f64,
    pub ls_fc_narrow_mult: f64,
    pub ls_slope_wide: f64,
    pub ls_slope_narrow: f64,
    pub ls_gain_wide: f64,
    pub ls_gain_narrow: f64,
    pub ls_dip_freq_mult: f64,
    pub ls_dip_freq_mid_mult: f64,
    pub ls_dip_q: f64,
    pub ls_dip_ratio: f64,
    pub ls_dip_pow: f64,
    pub ls_bump_freq_mult: f64,
    pub ls_bump_freq_mid_mult: f64,
    pub ls_bump_q: f64,
    pub ls_bump_ratio: f64,
    pub ls_bump_pow: f64,
    pub hs_fc_wide_mult: f64,
    pub hs_fc_narrow_mult: f64,
    pub hs_slope_wide: f64,
    pub hs_slope_narrow: f64,
    pub hs_gain_wide: f64,
    pub hs_gain_narrow: f64,
    pub hs_dip_freq_mult: f64,
    pub hs_dip_q: f64,
    pub hs_dip_ratio: f64,
    pub hs_bump_freq_mult: f64,
    pub hs_bump_q: f64,
    pub hs_bump_ratio: f64,
    pub parallel_coupling: f64,
    pub parallel_cut_load_alpha: f64,
    pub filter_insertion_loss_db: f64,
    pub hpf_freq_mult: f64,
    pub lpf_pole1_mult: f64,
    pub lpf_pole1_q: f64,
    pub lpf_pole2_mult: f64,
    pub lpf_pole2_q: f64,
    pub lpf_pole3_mult: f64,
    pub lpf_pole3_q: f64,
    // Legacy aliases retained for backwards JSON compatibility.
    pub shelf_dip_ratio: f64,
    pub shelf_dip_freq_mult: f64,
}

impl Default for PassiveCalibration {
    fn default() -> Self {
        Self {
            tube_drive_scale: 1.0,
            tube_asymmetry: 0.24,
            use_calibrated_tube: true,
            tube_k_base: 0.102596,
            tube_k_scale: 0.005,
            tube_fixed_bias: 0.011977,
            tube_knee_drive: 0.014125,
            tube_knee_thresh: 0.408988,
            tube_knee_soft: 0.01,
            tube_c4_base: 0.0004995,
            tube_c5_base: 0.0117344,
            transformer_lf_bump_db: 0.02227,
            transformer_hf_hz: 6088.66,
            transformer_hf_slope: 0.46018,
            transformer_hf_db: 0.58598,
            inductor_odd_drive: 0.042429,
            inductor_even_drive: 0.03118,
            inductor_even4_drive: 0.0,
            inductor_even_knee: 2.00947,
            inductor_flux_hz: 274.36,
            inductor_flux_lf_db: 8.7294,
            inductor_cut_scale: 0.23709,
            inductor_g_sat: 1.5,
            inductor_band_weights: [1.0, 1.05755, 0.26289, 0.0],
            gain_taper_exp: 3.10323,
            bell_freq_mult: 1.09335,
            bell_q_min: 0.22539,
            bell_q_max: 0.37788,
            bell_wide_gain_scale: 0.79873,
            bell_gain_q_exp: 0.67008,
            shelf_bw_pow: 0.15001,
            hs_bw_pow: 0.15001,
            ls_gain_fc_exp: 0.49859,
            ls_narrow_gain_fc_exp: 0.0,
            ls_dip_gain_fc_exp: 0.0,
            ls_fc_wide_mult: 3.49727,
            ls_fc_narrow_mult: 0.96519,
            ls_slope_wide: 0.55427,
            ls_slope_narrow: 0.64203,
            ls_gain_wide: 0.92598,
            ls_gain_narrow: 1.0862,
            ls_dip_freq_mult: 0.84627,
            ls_dip_freq_mid_mult: 0.69737,
            ls_dip_q: 0.45536,
            ls_dip_ratio: 0.7882,
            ls_dip_pow: 0.42305,
            ls_bump_freq_mult: 3.09133,
            ls_bump_freq_mid_mult: 3.43844,
            ls_bump_q: 0.32791,
            ls_bump_ratio: 0.33472,
            ls_bump_pow: 0.53601,
            hs_fc_wide_mult: 0.55503,
            hs_fc_narrow_mult: 1.22141,
            hs_slope_wide: 0.38626,
            hs_slope_narrow: 0.75172,
            hs_gain_wide: 0.93222,
            hs_gain_narrow: 0.65987,
            hs_dip_freq_mult: 0.15,
            hs_dip_q: 0.2,
            hs_dip_ratio: 0.07797,
            hs_bump_freq_mult: 0.22872,
            hs_bump_q: 0.41392,
            hs_bump_ratio: 0.21823,
            parallel_coupling: 0.0,
            parallel_cut_load_alpha: 0.0,
            filter_insertion_loss_db: -0.91922,
            hpf_freq_mult: 1.05082,
            lpf_pole1_mult: 1.1913,
            lpf_pole1_q: 0.32,
            lpf_pole2_mult: 0.93751,
            lpf_pole2_q: 1.72821,
            lpf_pole3_mult: 1.51869,
            lpf_pole3_q: 3.63811,
            shelf_dip_ratio: 0.78807,
            shelf_dip_freq_mult: 0.84627,
        }
    }
}

/// Single band filter branch (primary filter + optional shelf counter-dip and secondary overshoot).
#[derive(Clone, Copy, Debug, Default)]
struct BandBranch {
    active: bool,
    is_cut: bool,
    primary: Biquad64,
    counter_dip: Biquad64,
    use_counter_dip: bool,
    overshoot: Biquad64,
    use_overshoot: bool,
}

impl BandBranch {
    #[inline]
    fn reset(&mut self) {
        self.primary.reset();
        self.counter_dip.reset();
        self.overshoot.reset();
    }

    #[inline]
    fn process_full(&mut self, x: f64) -> f64 {
        if !self.active {
            return x;
        }
        let y = self.primary.process_sample(x);
        let z = if self.use_counter_dip {
            self.counter_dip.process_sample(y)
        } else {
            y
        };
        if self.use_overshoot {
            self.overshoot.process_sample(z)
        } else {
            z
        }
    }

    #[inline]
    fn process_delta(&mut self, x: f64) -> f64 {
        if !self.active {
            return 0.0;
        }
        self.process_full(x) - x
    }
}

#[derive(Clone, Copy, Debug)]
struct ChannelState {
    bands: [BandBranch; 4],
    inductor: InductorCoreStage,
    hpf: CascadeFilter,
    lpf: CascadeFilter,
    lpf_extra: Biquad64,
    tube: TubeTransformerStage,
}

impl ChannelState {
    fn new(sr: f64) -> Self {
        Self {
            bands: [BandBranch::default(); 4],
            inductor: InductorCoreStage::new(sr),
            hpf: CascadeFilter::bypass(),
            lpf: CascadeFilter::bypass(),
            lpf_extra: Biquad64::identity(),
            tube: TubeTransformerStage::new(sr),
        }
    }

    fn prepare(&mut self, sr: f64) {
        for b in &mut self.bands {
            b.reset();
        }
        self.inductor.prepare(sr);
        self.hpf.reset();
        self.lpf.reset();
        self.lpf_extra.reset();
        self.tube.prepare(sr);
    }

    fn reset(&mut self) {
        for b in &mut self.bands {
            b.reset();
        }
        self.inductor.reset();
        self.hpf.reset();
        self.lpf.reset();
        self.lpf_extra.reset();
        self.tube.reset();
    }

    #[inline]
    fn process_sample(&mut self, x: f64, boost_parallel_weight: f64, cut_load_alpha: f64) -> f64 {
        // Differential parallel Boost + shunt-Cut bus:
        // Cut bands cascade on the shunt cut bus so overlapping cuts never invert phase.
        // Passive voltage-divider loading attenuates boost branch input by `cut_load_alpha`.
        let mut cut_out = x;
        for b in &mut self.bands {
            if b.active && b.is_cut {
                cut_out = b.process_full(cut_out);
            }
        }
        let boost_in = if cut_load_alpha > 1e-6 {
            x * (1.0 - cut_load_alpha) + cut_out * cut_load_alpha
        } else {
            x
        };
        let mut boost_delta = 0.0;
        for b in &mut self.bands {
            if b.active && !b.is_cut {
                boost_delta += b.process_delta(boost_in);
            }
        }
        let eq_out = cut_out + boost_delta * boost_parallel_weight;
        let ind_out = self.inductor.process_sample(eq_out);
        let hp_out = self.hpf.process_sample(ind_out);
        let lp_out = self.lpf_extra.process_sample(self.lpf.process_sample(hp_out));
        self.tube.process_sample(lp_out)
    }
}

/// Stereo four-band parallel passive tube mastering equalizer.
pub struct PassiveAggressiveDsp {
    sr: f64,
    params: EqParams,
    calibration: PassiveCalibration,
    left: ChannelState,
    right: ChannelState,
    trim_smoother: Smoother,
    wet_smoother: Smoother,
    parallel_weight: f64,
    coeffs_dirty: bool,
}

impl PassiveAggressiveDsp {
    pub fn new(sr: f64) -> Self {
        let sr = sr.max(8_000.0);
        let params = EqParams::default();
        let calibration = PassiveCalibration::default();
        let mut dsp = Self {
            sr,
            params,
            calibration,
            left: ChannelState::new(sr),
            right: ChannelState::new(sr),
            trim_smoother: Smoother::new(sr, 12.0, 1.0),
            wet_smoother: Smoother::new(sr, 8.0, 1.0),
            parallel_weight: 1.0,
            coeffs_dirty: true,
        };
        dsp.update_coeffs();
        dsp
    }

    pub fn prepare(&mut self, sr: f64) {
        self.sr = sr.max(8_000.0);
        self.left.prepare(self.sr);
        self.right.prepare(self.sr);
        self.trim_smoother.prepare(self.sr, 12.0);
        self.wet_smoother.prepare(self.sr, 8.0);
        self.coeffs_dirty = true;
        self.update_coeffs();
    }

    pub fn reset(&mut self) {
        self.left.reset();
        self.right.reset();
        let trim_lin = 10.0_f64.powf(self.params.output_trim_db / 20.0);
        self.trim_smoother.reset(trim_lin);
        self.wet_smoother.reset(if self.params.bypass { 0.0 } else { 1.0 });
    }

    pub fn set_params(&mut self, params: EqParams) {
        self.params = params;
        self.trim_smoother
            .set_target(10.0_f64.powf(params.output_trim_db / 20.0));
        self.wet_smoother
            .set_target(if params.bypass { 0.0 } else { 1.0 });
        self.coeffs_dirty = true;
    }

    pub fn set_calibration(&mut self, calibration: PassiveCalibration) {
        self.calibration = calibration;
        self.coeffs_dirty = true;
    }

    pub fn params(&self) -> EqParams {
        self.params
    }

    pub fn calibration(&self) -> PassiveCalibration {
        self.calibration
    }

    pub fn update_coeffs(&mut self) {
        let cal = self.calibration;
        let max_db = self.params.voicing.max_gain_db();
        let y_max = 10.0_f64.powf(max_db / 20.0) - 1.0;
        let y_ref = (10.0_f64.powf(20.0 / 20.0) - 1.0) * 0.5_f64.powf(cal.gain_taper_exp);
        let mut boost_count = 0usize;
        let mut inductor_amount = 0.0_f64;

        for (band_idx, band) in self.params.bands.iter().enumerate() {
            let freq = BAND_FREQS[band_idx][band.freq_idx.min(10)];
            let g_norm = band.gain_norm.clamp(0.0, 1.0);
            let bw = band.bandwidth_norm.clamp(0.0, 1.0);
            let sign = match band.mode {
                BandMode::Off => 0.0,
                BandMode::Boost => 1.0,
                BandMode::Cut => -1.0,
            };

            if sign == 0.0 || g_norm < 1e-4 {
                self.left.bands[band_idx].active = false;
                self.right.bands[band_idx].active = false;
                continue;
            }
            let is_cut = band.mode == BandMode::Cut;
            if !is_cut {
                boost_count += 1;
            }
            let dir_scale = if is_cut { cal.inductor_cut_scale } else { 1.0 };
            let g_eff_ind = if cal.inductor_g_sat > 1e-6 {
                (g_norm / (g_norm + cal.inductor_g_sat)) * (0.5 + cal.inductor_g_sat)
            } else {
                g_norm
            };
            inductor_amount += cal.inductor_band_weights[band_idx] * g_eff_ind * dir_scale;

            let y_eff = y_max * g_norm.powf(cal.gain_taper_exp);
            let g_eff = 20.0 * (1.0 + y_eff).log10();
            let y_ratio = (y_eff / y_ref.max(1e-4)).clamp(0.15, 10.0);
            let (primary, counter_dip, use_dip, overshoot, use_overshoot) = match band.shape {
                BandShape::Bell => {
                    // Authentic passive interaction: BW=0.5 hits 1.0x gain scale, wider BW softens.
                    let gain_scale =
                        cal.bell_wide_gain_scale + 2.0 * (1.0 - cal.bell_wide_gain_scale) * bw;
                    let gain_db = sign * g_eff * gain_scale;
                    let q_base =
                        cal.bell_q_min * (cal.bell_q_max / cal.bell_q_min.max(0.05)).powf(bw);
                    let q = (q_base * y_ratio.powf(cal.bell_gain_q_exp)).clamp(0.12, 4.0);
                    let fc = (freq * cal.bell_freq_mult).clamp(20.0, self.sr * 0.47);
                    (
                        Biquad64::peak(self.sr, fc, q, gain_db),
                        Biquad64::identity(),
                        false,
                        Biquad64::identity(),
                        false,
                    )
                }
                BandShape::Shelf => {
                    let is_low_side = band_idx <= 1;
                    let bw_c = bw.powf(if is_low_side { cal.shelf_bw_pow } else { cal.hs_bw_pow });
                    let (
                        f_wide, f_narrow, s_wide, s_narrow, g_wide, g_narrow,
                        dip_m, dip_q, dip_r, dip_pow, bmp_m, bmp_q, bmp_r, bmp_pow,
                    ) = if is_low_side {
                        let g_shift = y_ratio.powf(-cal.ls_gain_fc_exp).clamp(0.25, 3.0);
                        let g_shift_n = y_ratio.powf(-cal.ls_narrow_gain_fc_exp).clamp(0.25, 3.0);
                        let g_shift_d = y_ratio.powf(-cal.ls_dip_gain_fc_exp).clamp(0.25, 3.0);
                        let f_wide_eff = cal.ls_fc_wide_mult * g_shift;
                        let f_narrow_eff = cal.ls_fc_narrow_mult * g_shift_n;
                        let t_mid = ((bw - 0.5) * 2.0).clamp(0.0, 1.0);
                        let dm = cal.ls_dip_freq_mid_mult
                            * (cal.ls_dip_freq_mult / cal.ls_dip_freq_mid_mult.max(0.05))
                                .powf(t_mid)
                            * g_shift_d;
                        let bm = cal.ls_bump_freq_mid_mult
                            * (cal.ls_bump_freq_mult / cal.ls_bump_freq_mid_mult.max(0.05))
                                .powf(t_mid)
                            * g_shift;
                        (
                            f_wide_eff, f_narrow_eff,
                            cal.ls_slope_wide, cal.ls_slope_narrow,
                            cal.ls_gain_wide, cal.ls_gain_narrow,
                            dm, cal.ls_dip_q, cal.ls_dip_ratio, cal.ls_dip_pow,
                            bm, cal.ls_bump_q, cal.ls_bump_ratio, cal.ls_bump_pow,
                        )
                    } else {
                        (
                            cal.hs_fc_wide_mult, cal.hs_fc_narrow_mult,
                            cal.hs_slope_wide, cal.hs_slope_narrow,
                            cal.hs_gain_wide, cal.hs_gain_narrow,
                            cal.hs_dip_freq_mult, cal.hs_dip_q, cal.hs_dip_ratio, cal.hs_bw_pow,
                            cal.hs_bump_freq_mult, cal.hs_bump_q, cal.hs_bump_ratio, cal.hs_bw_pow,
                        )
                    };
                    let f_mult = f_wide * (f_narrow / f_wide.max(0.05)).powf(bw_c);
                    let slope = s_wide + (s_narrow - s_wide) * bw_c;
                    let g_sc = g_wide + (g_narrow - g_wide) * bw_c;
                    let main_fc = (freq * f_mult).clamp(20.0, self.sr * 0.47);
                    let main_gain = sign * g_eff * g_sc;
                    let main = if is_low_side {
                        Biquad64::low_shelf(self.sr, main_fc, slope, main_gain)
                    } else {
                        Biquad64::high_shelf(self.sr, main_fc, slope, main_gain)
                    };

                    // Signature passive RLC resonant counter-dip and secondary inward overshoot.
                    let dip_gain = -sign * g_eff * dip_r * bw.powf(dip_pow);
                    let use_dip = dip_gain.abs() > 0.02;
                    let dip = if use_dip {
                        let dip_freq = (freq * dip_m).clamp(20.0, self.sr * 0.47);
                        Biquad64::peak(self.sr, dip_freq, dip_q, dip_gain)
                    } else {
                        Biquad64::identity()
                    };

                    let bmp_gain = sign * g_eff * bmp_r * bw.powf(bmp_pow);
                    let use_bmp = bmp_gain.abs() > 0.02;
                    let bmp = if use_bmp {
                        let bmp_freq = (freq * bmp_m).clamp(20.0, self.sr * 0.47);
                        Biquad64::peak(self.sr, bmp_freq, bmp_q, bmp_gain)
                    } else {
                        Biquad64::identity()
                    };

                    (main, dip, use_dip, bmp, use_bmp)
                }
            };

            self.left.bands[band_idx].active = true;
            self.left.bands[band_idx].is_cut = is_cut;
            self.left.bands[band_idx].primary.set_coeffs_keep_state(&primary);
            self.left.bands[band_idx]
                .counter_dip
                .set_coeffs_keep_state(&counter_dip);
            self.left.bands[band_idx].use_counter_dip = use_dip;
            self.left.bands[band_idx]
                .overshoot
                .set_coeffs_keep_state(&overshoot);
            self.left.bands[band_idx].use_overshoot = use_overshoot;

            self.right.bands[band_idx].active = true;
            self.right.bands[band_idx].is_cut = is_cut;
            self.right.bands[band_idx].primary.set_coeffs_keep_state(&primary);
            self.right.bands[band_idx]
                .counter_dip
                .set_coeffs_keep_state(&counter_dip);
            self.right.bands[band_idx].use_counter_dip = use_dip;
            self.right.bands[band_idx]
                .overshoot
                .set_coeffs_keep_state(&overshoot);
            self.right.bands[band_idx].use_overshoot = use_overshoot;
        }

        // Parallel admittance loading across simultaneous boost branches.
        self.parallel_weight = if boost_count > 1 {
            1.0 / (1.0 + cal.parallel_coupling * (boost_count - 1) as f64 * 0.15)
        } else {
            1.0
        };

        let ind_params = InductorCoreParams {
            amount: inductor_amount.clamp(0.0, 2.5),
            odd_drive: cal.inductor_odd_drive,
            even_drive: cal.inductor_even_drive,
            even4_drive: cal.inductor_even4_drive,
            even_knee: cal.inductor_even_knee,
            flux_shelf_hz: cal.inductor_flux_hz,
            flux_lf_db: cal.inductor_flux_lf_db,
        };
        self.left.inductor.set_params(ind_params);
        self.right.inductor.set_params(ind_params);

        let hpf = self.params.voicing.hpf_freq(self.params.hpf_idx);
        let lpf = self.params.voicing.lpf_freq(self.params.lpf_idx);
        let hpf_active =
            hpf.is_some_and(|fc| fc > 0.0 && fc * cal.hpf_freq_mult < self.sr * 0.49);
        let lpf_active =
            lpf.is_some_and(|fc| fc > 0.0 && fc * cal.lpf_pole2_mult < self.sr * 0.475);
        // Apply passive filter switch insertion loss once when either filter is engaged.
        let hp_loss = if hpf_active {
            cal.filter_insertion_loss_db
        } else {
            0.0
        };
        let lp_loss = if !hpf_active && lpf_active {
            cal.filter_insertion_loss_db
        } else {
            0.0
        };
        self.left
            .hpf
            .set_passive_highpass(self.sr, hpf, cal.hpf_freq_mult, hp_loss);
        self.right
            .hpf
            .set_passive_highpass(self.sr, hpf, cal.hpf_freq_mult, hp_loss);
        self.left.lpf.set_passive_lowpass_4th(
            self.sr,
            lpf,
            cal.lpf_pole1_mult,
            cal.lpf_pole1_q,
            cal.lpf_pole2_mult,
            cal.lpf_pole2_q,
            lp_loss,
        );
        self.right.lpf.set_passive_lowpass_4th(
            self.sr,
            lpf,
            cal.lpf_pole1_mult,
            cal.lpf_pole1_q,
            cal.lpf_pole2_mult,
            cal.lpf_pole2_q,
            lp_loss,
        );
        let lp3 = match lpf {
            Some(fc) if cal.lpf_pole3_q > 0.0 && fc * cal.lpf_pole3_mult > 0.0 && fc * cal.lpf_pole3_mult < self.sr * 0.475 => {
                Biquad64::lowpass(self.sr, (fc * cal.lpf_pole3_mult).clamp(10.0, self.sr * 0.475), cal.lpf_pole3_q.clamp(0.3, 6.0))
            }
            _ => Biquad64::identity(),
        };
        self.left.lpf_extra.set_coeffs_keep_state(&lp3);
        self.right.lpf_extra.set_coeffs_keep_state(&lp3);

        let tube_params = TubeParams {
            drive: (self.params.tube_drive.clamp(0.0, 1.0)) * cal.tube_drive_scale,
            asymmetry: cal.tube_asymmetry,
            transformer_lf_bump_db: cal.transformer_lf_bump_db,
            transformer_hf_hz: cal.transformer_hf_hz,
        };
        if cal.use_calibrated_tube {
            self.left.tube.set_calibrated_voicing(
                cal.transformer_hf_hz,
                cal.transformer_hf_slope,
                cal.transformer_hf_db,
                cal.transformer_lf_bump_db,
            );
            self.right.tube.set_calibrated_voicing(
                cal.transformer_hf_hz,
                cal.transformer_hf_slope,
                cal.transformer_hf_db,
                cal.transformer_lf_bump_db,
            );
            self.left.tube.set_calibrated_triode_knee(
                cal.tube_k_base,
                cal.tube_k_scale,
                cal.tube_fixed_bias,
                cal.tube_knee_drive,
                cal.tube_knee_thresh,
                cal.tube_knee_soft,
            );
            self.right.tube.set_calibrated_triode_knee(
                cal.tube_k_base,
                cal.tube_k_scale,
                cal.tube_fixed_bias,
                cal.tube_knee_drive,
                cal.tube_knee_thresh,
                cal.tube_knee_soft,
            );
            self.left.tube.set_quiescent_h45(cal.tube_c4_base, cal.tube_c5_base);
            self.right.tube.set_quiescent_h45(cal.tube_c4_base, cal.tube_c5_base);
        }
        self.left.tube.set_params(tube_params);
        self.right.tube.set_params(tube_params);

        self.coeffs_dirty = false;
    }

    /// Process stereo buffers in-place with zero heap allocation.
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        if self.coeffs_dirty {
            self.update_coeffs();
        }
        let n = left.len().min(right.len());
        let pw = self.parallel_weight;
        let alpha = self.calibration.parallel_cut_load_alpha.clamp(0.0, 1.0);
        for i in 0..n {
            let dry_l = left[i] as f64;
            let dry_r = right[i] as f64;
            let trim = self.trim_smoother.next();
            let wet = self.wet_smoother.next();
            if wet <= 1e-6 && self.wet_smoother.is_settled() {
                left[i] = dry_l as f32;
                right[i] = dry_r as f32;
                continue;
            }
            let proc_l = self.left.process_sample(dry_l, pw, alpha) * trim;
            let proc_r = self.right.process_sample(dry_r, pw, alpha) * trim;
            left[i] = (dry_l + (proc_l - dry_l) * wet) as f32;
            right[i] = (dry_r + (proc_r - dry_r) * wet) as f32;
        }
    }

    /// Analytical magnitude response in dB for the active EQ + passive filter network.
    pub fn frequency_response_db(&mut self, freqs_hz: &[f32]) -> Vec<f32> {
        if self.params.bypass {
            return vec![0.0; freqs_hz.len()];
        }
        if self.coeffs_dirty {
            self.update_coeffs();
        }
        let pw = self.parallel_weight;
        let alpha = self.calibration.parallel_cut_load_alpha.clamp(0.0, 1.0);
        let cmul = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
        freqs_hz
            .iter()
            .map(|&f| {
                let f = (f as f64).clamp(10.0, self.sr * 0.48);
                let mut h_cut = (1.0, 0.0);
                for b in &self.left.bands {
                    if b.active && b.is_cut {
                        let mut hb = b.primary.freq_response(f, self.sr);
                        if b.use_counter_dip {
                            hb = cmul(hb, b.counter_dip.freq_response(f, self.sr));
                        }
                        if b.use_overshoot {
                            hb = cmul(hb, b.overshoot.freq_response(f, self.sr));
                        }
                        h_cut = cmul(h_cut, hb);
                    }
                }
                let h_boost_in = (1.0 - alpha + alpha * h_cut.0, alpha * h_cut.1);
                let mut delta = (0.0, 0.0);
                for b in &self.left.bands {
                    if b.active && !b.is_cut {
                        let mut hb = b.primary.freq_response(f, self.sr);
                        if b.use_counter_dip {
                            hb = cmul(hb, b.counter_dip.freq_response(f, self.sr));
                        }
                        if b.use_overshoot {
                            hb = cmul(hb, b.overshoot.freq_response(f, self.sr));
                        }
                        let d = (hb.0 - 1.0, hb.1);
                        let term = cmul(h_boost_in, d);
                        delta.0 += term.0;
                        delta.1 += term.1;
                    }
                }
                let h_eq = (h_cut.0 + pw * delta.0, h_cut.1 + pw * delta.1);
                let eq_db = 10.0 * (h_eq.0 * h_eq.0 + h_eq.1 * h_eq.1).max(1e-30).log10();
                (eq_db
                    + self.left.hpf.magnitude_db(f, self.sr)
                    + self.left.lpf.magnitude_db(f, self.sr)
                    + self.left.lpf_extra.magnitude_db(f, self.sr)) as f32
            })
            .collect()
    }
}

/// Convenience helper for computing the analytical EQ curve for `params` without audio state.
pub fn eq_curve_db(params: EqParams, freqs_hz: &[f32], sr: f64) -> Vec<f32> {
    if params.bypass {
        return vec![0.0; freqs_hz.len()];
    }
    let mut dsp = PassiveAggressiveDsp::new(sr);
    dsp.set_params(params);
    dsp.frequency_response_db(freqs_hz)
}

/// Built-in presets for offline measurement, smoke tests, and comparisons.
pub fn named_preset(name: &str) -> Option<EqParams> {
    let mut p = EqParams {
        tube_drive: 0.0,
        ..EqParams::default()
    };
    match name {
        "flat" => Some(p),
        "low_shelf_68_boost" => {
            p.voicing = Voicing::Standard;
            p.bands[0] = BandParams {
                mode: BandMode::Boost,
                shape: BandShape::Shelf,
                freq_idx: 3, // 68 Hz
                gain_norm: 0.5,
                bandwidth_norm: 1.0,
            };
            p.tube_drive = 0.15;
            Some(p)
        }
        "low_bell_100_cut" => {
            p.voicing = Voicing::Standard;
            p.bands[0] = BandParams {
                mode: BandMode::Cut,
                shape: BandShape::Bell,
                freq_idx: 4, // 100 Hz
                gain_norm: 0.5,
                bandwidth_norm: 0.5,
            };
            p.tube_drive = 0.15;
            Some(p)
        }
        "pultec_style_shelf" => {
            p.voicing = Voicing::Standard;
            p.bands[0] = BandParams {
                mode: BandMode::Boost,
                shape: BandShape::Shelf,
                freq_idx: 3, // 68 Hz
                gain_norm: 0.65,
                bandwidth_norm: 0.75,
            };
            p.bands[1] = BandParams {
                mode: BandMode::Cut,
                shape: BandShape::Bell,
                freq_idx: 2, // 180 Hz
                gain_norm: 0.35,
                bandwidth_norm: 0.5,
            };
            p.bands[3] = BandParams {
                mode: BandMode::Boost,
                shape: BandShape::Shelf,
                freq_idx: 8, // 12 kHz
                gain_norm: 0.45,
                bandwidth_norm: 0.6,
            };
            p.tube_drive = 0.15;
            Some(p)
        }
        "high_air_12k" => {
            p.voicing = Voicing::Standard;
            p.bands[3] = BandParams {
                mode: BandMode::Boost,
                shape: BandShape::Shelf,
                freq_idx: 8, // 12 kHz
                gain_norm: 0.5,
                bandwidth_norm: 0.0,
            };
            p.tube_drive = 0.15;
            Some(p)
        }
        "hot_tube" => {
            p.voicing = Voicing::Standard;
            p.tube_drive = 1.0;
            p.output_trim_db = 3.89;
            Some(p)
        }
        "hpf_22_lpf_12k" => {
            p.voicing = Voicing::Standard;
            p.hpf_idx = 1; // 22 Hz
            p.lpf_idx = 4; // 12 kHz
            p.tube_drive = 0.15;
            Some(p)
        }
        "hpf_39_lpf_18k" => {
            p.voicing = Voicing::Standard;
            p.hpf_idx = 2; // 39 Hz
            p.lpf_idx = 5; // 18 kHz
            p.tube_drive = 0.15;
            Some(p)
        }
        _ => None,
    }
}
