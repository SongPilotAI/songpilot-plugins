//! Red Tape: pure-MIT magnetic tape bias saturator DSP core.
//!
//! Zero hardware vendor or model trademarks appear in this crate.

pub mod feel;

use serde::{Deserialize, Serialize};
use sp_dsp::{Biquad64, Oversampler4x, Smoother};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct TapeParams {
    /// Auto-compensated magnetic flux drive (-20..+20 dB; 0 dB nominal).
    pub gain_db: f64,
    /// AC bias level (-4..+6 dB asymmetric; 0 dB nominal, negative = under-biased grit, positive = over-biased sheen).
    pub bias_db: f64,
    /// Pre-element HF pre-emphasis shelf (0..8 dB; 4 dB nominal).
    pub hf_db: f64,
    /// Post-element output makeup gain (0..16 dB).
    pub output_db: f64,
    /// Parallel wet/dry mix (0..1).
    pub mix: f64,
    pub bypass: bool,
}

impl Default for TapeParams {
    fn default() -> Self {
        Self {
            gain_db: 0.0,
            bias_db: 0.0,
            hf_db: 4.0,
            output_db: 4.0,
            mix: 1.0,
            bypass: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct RedTapeCalibration {
    /// Overall static insertion trim (dB) at gain=0, bias=0, hf=4, output=4.0.
    pub unity_trim_db: f64,
    /// Linked auto-compensation factor (1.0 = exact dB-for-dB inverse of input drive).
    pub gain_comp_ratio: f64,
    /// Input drive scale into magnetic hysteresis core.
    pub flux_drive_scale: f64,
    /// Bias gain sensitivity below 0 dB (dB/dB; output rises slightly when under-biased).
    pub bias_under_gain_db_per_db: f64,
    /// Bias gain sensitivity above 0 dB (dB/dB; output drops slightly when over-biased).
    pub bias_over_gain_db_per_db: f64,
    /// Quadratic under-bias and over-bias gain curvature.
    pub bias_under_quad_db: f64,
    pub bias_over_quad_db: f64,
    /// Input-flux gain droop compensation (dB per dB^2/10 above flux_comp_knee_db).
    pub flux_comp_db_per_db: f64,
    pub flux_comp_knee_db: f64,
    /// Gain-dependent HF lift (dB at +20 dB gain above flux_comp_knee_db).
    pub gain_hf_lift_db: f64,
    /// Under-bias ferromagnetic coercive self-bias recovery.
    pub under_coercive_rec: f64,
    pub under_coercive_hc: f64,
    pub under_coercive_pow: f64,
    /// Bias-dependent HF tilt (dB/dB) added to the HF pre-emphasis shelf.
    pub bias_under_hf_db_per_db: f64,
    pub bias_over_hf_db_per_db: f64,
    /// AC over-bias linearization factor and exponent (higher = cleaner at positive bias).
    pub hyst_overbias_lin: f64,
    pub hyst_overbias_pow: f64,
    /// Generalized magnetic saturation knee exponent (0 = tanh, >0 = z / (1+|z|^p)^(1/p)).
    pub hyst_shape_p: f64,
    /// Magnetic coercivity / hysteresis odd saturation (H3/H5).
    pub hyst_odd_base: f64,
    pub hyst_odd_underbias_scale: f64,
    /// Magnetic remnant asymmetry (even H2).
    pub hyst_even_base: f64,
    pub hyst_even_underbias_scale: f64,
    /// DC-offset B-H saturation mode (H2 collapses naturally at high flux) + H4/H5 residuals.
    pub use_bias_tanh_core: bool,
    pub hyst_dc_asym_base: f64,
    pub hyst_dc_asym_under: f64,
    pub hyst_dc_asym_over: f64,
    pub hyst_c4_base: f64,
    pub hyst_c4_under: f64,
    pub hyst_c3_base: f64,
    pub hyst_c3_under: f64,
    pub hyst_c5_base: f64,
    pub hyst_c5_under: f64,
    /// Hysteresis memory lag coefficient (0..0.4; widens B-H loop at low bias / high flux).
    pub hyst_memory: f64,
    /// Pre-element HF shelf frequency (Hz), slope, and scaling around hf=4.0 dB.
    pub hf_shelf_hz: f64,
    pub hf_shelf_slope: f64,
    pub hf_shelf_scale: f64,
    /// Static passive 2-lobe head-bump fringing, gap air contour, and top-end rolloff.
    pub head_bump_hz: f64,
    pub head_bump_q: f64,
    pub head_bump_db: f64,
    pub head_dip_hz: f64,
    pub head_dip_q: f64,
    pub head_dip_db: f64,
    pub head_bump2_hz: f64,
    pub head_bump2_q: f64,
    pub head_bump2_db: f64,
    pub static_air_hz: f64,
    pub static_air_db: f64,
    pub tape_lpf_hz: f64,
    /// Level-dependent HF magnetic self-erasure strength.
    pub hf_self_erase_amt: f64,
    /// Output makeup amp gain slope (dB per knob dB relative to out_ref_db).
    pub out_slope: f64,
    pub out_ref_db: f64,
}

impl Default for RedTapeCalibration {
    fn default() -> Self {
        Self {
            unity_trim_db: 0.0,
            gain_comp_ratio: 0.9,
            flux_drive_scale: 1.0,
            bias_under_gain_db_per_db: 1.5,
            bias_over_gain_db_per_db: -1.0,
            bias_under_quad_db: 0.0,
            bias_over_quad_db: 0.0,
            flux_comp_db_per_db: -0.35,
            flux_comp_knee_db: 10.0,
            gain_hf_lift_db: 0.0,
            under_coercive_rec: 0.0,
            under_coercive_hc: 0.2,
            under_coercive_pow: 2.0,
            bias_under_hf_db_per_db: -0.75,
            bias_over_hf_db_per_db: 0.75,
            hyst_overbias_lin: 0.5,
            hyst_overbias_pow: 1.0,
            hyst_shape_p: 0.0,
            hyst_odd_base: 0.6,
            hyst_odd_underbias_scale: 0.25,
            hyst_even_base: 0.08,
            hyst_even_underbias_scale: 0.06,
            use_bias_tanh_core: false,
            hyst_dc_asym_base: 0.0,
            hyst_dc_asym_under: 0.0,
            hyst_dc_asym_over: 0.0,
            hyst_c4_base: 0.0,
            hyst_c4_under: 0.0,
            hyst_c3_base: 0.0,
            hyst_c3_under: 0.0,
            hyst_c5_base: 0.0,
            hyst_c5_under: 0.0,
            hyst_memory: 0.15,
            hf_shelf_hz: 10_000.0,
            hf_shelf_slope: 0.5,
            hf_shelf_scale: 1.0,
            head_bump_hz: 55.0,
            head_bump_q: 1.0,
            head_bump_db: 1.2,
            head_dip_hz: 110.0,
            head_dip_q: 1.2,
            head_dip_db: -0.4,
            head_bump2_hz: 180.0,
            head_bump2_q: 0.5,
            head_bump2_db: 0.0,
            static_air_hz: 12_000.0,
            static_air_db: 0.5,
            tape_lpf_hz: 20_000.0,
            hf_self_erase_amt: 0.1,
            out_slope: 1.0,
            out_ref_db: 4.0,
        }
    }
}

/// Real-time-safe stereo 4x oversampled magnetic tape hysteresis & AC-bias saturator.
pub struct RedTapeDsp {
    sr: f64,
    params: TapeParams,
    cal: RedTapeCalibration,
    in_drive_smooth: Smoother,
    post_comp_smooth: Smoother,
    mix_smooth: Smoother,
    bypass_smooth: Smoother,
    hf_pre_l: Biquad64,
    hf_pre_r: Biquad64,
    bump_l: Biquad64,
    bump_r: Biquad64,
    dip_l: Biquad64,
    dip_r: Biquad64,
    bump2_l: Biquad64,
    bump2_r: Biquad64,
    air_l: Biquad64,
    air_r: Biquad64,
    lpf_l: Biquad64,
    lpf_r: Biquad64,
    dc_l: Biquad64,
    dc_r: Biquad64,
    os_l: Oversampler4x,
    os_r: Oversampler4x,
    dry_os_l: Oversampler4x,
    dry_os_r: Oversampler4x,
    // Magnetic flux memory state per channel
    flux_l: f64,
    flux_r: f64,
    hf_env_l: f64,
    hf_env_r: f64,
    flux_env_sq: f64,
}

impl RedTapeDsp {
    pub fn new(sr: f64) -> Self {
        let sr = sr.max(8_000.0);
        let mut dsp = Self {
            sr,
            params: TapeParams::default(),
            cal: RedTapeCalibration::default(),
            in_drive_smooth: Smoother::new(sr, 12.0, 1.0),
            post_comp_smooth: Smoother::new(sr, 12.0, 1.0),
            mix_smooth: Smoother::new(sr, 10.0, 1.0),
            bypass_smooth: Smoother::new(sr, 10.0, 0.0),
            hf_pre_l: Biquad64::identity(),
            hf_pre_r: Biquad64::identity(),
            bump_l: Biquad64::identity(),
            bump_r: Biquad64::identity(),
            dip_l: Biquad64::identity(),
            dip_r: Biquad64::identity(),
            bump2_l: Biquad64::identity(),
            bump2_r: Biquad64::identity(),
            air_l: Biquad64::identity(),
            air_r: Biquad64::identity(),
            lpf_l: Biquad64::identity(),
            lpf_r: Biquad64::identity(),
            dc_l: Biquad64::one_pole_highpass(sr, 5.0),
            dc_r: Biquad64::one_pole_highpass(sr, 5.0),
            os_l: Oversampler4x::new(),
            os_r: Oversampler4x::new(),
            dry_os_l: Oversampler4x::new(),
            dry_os_r: Oversampler4x::new(),
            flux_l: 0.0,
            flux_r: 0.0,
            hf_env_l: 0.0,
            hf_env_r: 0.0,
            flux_env_sq: 0.0,
        };
        dsp.update_coeffs();
        dsp.snap_smoothers();
        dsp
    }

    pub fn set_sample_rate(&mut self, sr: f64) {
        self.sr = sr.max(8_000.0);
        self.in_drive_smooth.prepare(self.sr, 12.0);
        self.post_comp_smooth.prepare(self.sr, 12.0);
        self.mix_smooth.prepare(self.sr, 10.0);
        self.bypass_smooth.prepare(self.sr, 10.0);
        self.dc_l = Biquad64::one_pole_highpass(self.sr, 5.0);
        self.dc_r = Biquad64::one_pole_highpass(self.sr, 5.0);
        self.update_coeffs();
        self.reset();
    }

    pub fn set_params(&mut self, params: TapeParams) {
        self.params = params;
        self.update_coeffs();
    }

    pub fn set_calibration(&mut self, cal: RedTapeCalibration) {
        self.cal = cal;
        self.update_coeffs();
    }

    pub fn calibration(&self) -> RedTapeCalibration {
        self.cal
    }

    fn compute_gains_db(&self) -> (f64, f64) {
        let g = self.params.gain_db.clamp(-20.0, 20.0);
        let b = self.params.bias_db.clamp(-4.0, 6.0);
        let out_d = self.params.output_db.clamp(0.0, 16.0) - self.cal.out_ref_db;
        let pre_db = g;
        let bias_gain_db = if b < 0.0 {
            self.cal.bias_under_gain_db_per_db * b + self.cal.bias_under_quad_db * (b / 4.0).powi(2)
        } else {
            self.cal.bias_over_gain_db_per_db * b + self.cal.bias_over_quad_db * (b / 4.0).powi(2)
        };
        let g_hi = (g - self.cal.flux_comp_knee_db).max(0.0);
        let post_db = -self.cal.gain_comp_ratio * g
            + self.cal.flux_comp_db_per_db * (g_hi * g_hi / 10.0)
            + bias_gain_db
            + self.cal.out_slope * out_d
            + self.cal.unity_trim_db;
        (pre_db, post_db)
    }

    pub fn update_coeffs(&mut self) {
        let (pre_db, post_db) = self.compute_gains_db();
        self.in_drive_smooth.set_target(10.0_f64.powf(pre_db / 20.0));
        self.post_comp_smooth.set_target(10.0_f64.powf(post_db / 20.0));
        self.mix_smooth.set_target(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.set_target(if self.params.bypass { 1.0 } else { 0.0 });

        let b = self.params.bias_db.clamp(-4.0, 6.0);
        let bias_hf_db = if b < 0.0 {
            b * self.cal.bias_under_hf_db_per_db
        } else {
            b * self.cal.bias_over_hf_db_per_db
        };
        let g = self.params.gain_db.clamp(-20.0, 20.0);
        let g_hf = ((g - self.cal.flux_comp_knee_db).max(0.0) / 10.0).powi(2) * self.cal.gain_hf_lift_db;
        let hf_delta = (self.params.hf_db.clamp(0.0, 8.0) - 4.0) * self.cal.hf_shelf_scale + bias_hf_db + g_hf;
        let hf_pre = if hf_delta.abs() > 1e-4 {
            Biquad64::high_shelf(self.sr, self.cal.hf_shelf_hz.clamp(100.0, (self.sr * 0.44).max(100.0)), self.cal.hf_shelf_slope.clamp(0.25, 2.0), hf_delta)
        } else {
            Biquad64::identity()
        };
        let bump = if self.cal.head_bump_db.abs() > 1e-4 {
            Biquad64::peak(self.sr, self.cal.head_bump_hz.clamp(20.0, 250.0), self.cal.head_bump_q.clamp(0.3, 4.0), self.cal.head_bump_db)
        } else {
            Biquad64::identity()
        };
        let dip = if self.cal.head_dip_db.abs() > 1e-4 {
            Biquad64::peak(self.sr, self.cal.head_dip_hz.clamp(35.0, 400.0), self.cal.head_dip_q.clamp(0.4, 6.0), self.cal.head_dip_db)
        } else {
            Biquad64::identity()
        };
        let bump2 = if self.cal.head_bump2_db.abs() > 1e-4 {
            Biquad64::peak(self.sr, self.cal.head_bump2_hz.clamp(60.0, 500.0), self.cal.head_bump2_q.clamp(0.4, 6.0), self.cal.head_bump2_db)
        } else {
            Biquad64::identity()
        };
        let air = if self.cal.static_air_db.abs() > 1e-4 {
            Biquad64::high_shelf(self.sr, self.cal.static_air_hz.clamp(1_000.0, (self.sr * 0.45).max(1_000.0)), 0.7, self.cal.static_air_db)
        } else {
            Biquad64::identity()
        };
        let lpf = Biquad64::one_pole_lowpass(self.sr, self.cal.tape_lpf_hz.clamp(100.0, (self.sr * 0.47).max(100.0)));

        self.hf_pre_l.set_coeffs_keep_state(&hf_pre);
        self.hf_pre_r.set_coeffs_keep_state(&hf_pre);
        self.bump_l.set_coeffs_keep_state(&bump);
        self.bump_r.set_coeffs_keep_state(&bump);
        self.dip_l.set_coeffs_keep_state(&dip);
        self.dip_r.set_coeffs_keep_state(&dip);
        self.bump2_l.set_coeffs_keep_state(&bump2);
        self.bump2_r.set_coeffs_keep_state(&bump2);
        self.air_l.set_coeffs_keep_state(&air);
        self.air_r.set_coeffs_keep_state(&air);
        self.lpf_l.set_coeffs_keep_state(&lpf);
        self.lpf_r.set_coeffs_keep_state(&lpf);
    }

    pub fn snap_smoothers(&mut self) {
        let (pre_db, post_db) = self.compute_gains_db();
        self.in_drive_smooth.reset(10.0_f64.powf(pre_db / 20.0));
        self.post_comp_smooth.reset(10.0_f64.powf(post_db / 20.0));
        self.mix_smooth.reset(self.params.mix.clamp(0.0, 1.0));
        self.bypass_smooth.reset(if self.params.bypass { 1.0 } else { 0.0 });
    }

    pub fn reset(&mut self) {
        self.hf_pre_l.reset();
        self.hf_pre_r.reset();
        self.bump_l.reset();
        self.bump_r.reset();
        self.dip_l.reset();
        self.dip_r.reset();
        self.bump2_l.reset();
        self.bump2_r.reset();
        self.air_l.reset();
        self.air_r.reset();
        self.lpf_l.reset();
        self.lpf_r.reset();
        self.dc_l.reset();
        self.dc_r.reset();
        self.os_l.reset();
        self.os_r.reset();
        self.dry_os_l.reset();
        self.dry_os_r.reset();
        self.flux_l = 0.0;
        self.flux_r = 0.0;
        self.hf_env_l = 0.0;
        self.hf_env_r = 0.0;
        self.flux_env_sq = 0.0;
        self.snap_smoothers();
    }

    /// Magnetic B-H core transfer with AC-bias modulation & subtle hysteresis memory.
    #[inline]
    fn magnetic_core(x: f64, flux_state: &mut f64, k_odd: f64, k_even: f64, mem: f64) -> f64 {
        let h_eff = x + mem * (*flux_state);
        let k = k_odd.max(0.05);
        // Smooth magnetic saturation curve (exact unity small-signal slope when mem->0)
        let odd = (k * h_eff).tanh() / k;
        let t_e = (k * h_eff).tanh();
        let even = k_even * (t_e * t_e) / k;
        let b = odd + even;
        *flux_state = 0.55 * (*flux_state) + 0.45 * b;
        b / (1.0 + mem * 0.45)
    }

    /// DC-offset magnetic B-H core: H2 naturally collapses at high flux where symmetric
    /// ±B_sat clipping dominates remnant asymmetry, plus bounded quartic/quintic residuals.
    #[inline]
    fn magnetic_core_bias_tanh(
        x: f64,
        flux_state: &mut f64,
        k_odd: f64,
        dc_asym: f64,
        c3: f64,
        c4: f64,
        c5: f64,
        shape_p: f64,
        mem: f64,
    ) -> f64 {
        let h_eff = x + mem * (*flux_state);
        let k = k_odd.max(0.05);
        let dc = dc_asym.clamp(-1.2, 1.2);
        let mut b = if shape_p > 0.2 {
            let p = shape_p.clamp(0.5, 8.0);
            let sat = |u: f64| -> f64 { u / (1.0 + u.abs().powf(p)).powf(1.0 / p) };
            let sat_d = |u: f64| -> f64 { (1.0 + u.abs().powf(p)).powf(-(1.0 + 1.0 / p)) };
            let s0 = sat(k * dc);
            let slope0 = (k * sat_d(k * dc)).max(0.01);
            (sat(k * (h_eff + dc)) - s0) / slope0
        } else {
            let t0 = (k * dc).tanh();
            let slope0 = (k * (1.0 - t0 * t0)).max(0.01);
            ((k * (h_eff + dc)).tanh() - t0) / slope0
        };
        if c3.abs() > 1e-10 || c4.abs() > 1e-10 || c5.abs() > 1e-10 {
            let u2 = h_eff * h_eff;
            let d1_s = 1.0 + 0.5 * u2;
            let d3 = d1_s * d1_s.sqrt();
            let d2_s = 1.0 + 0.85 * u2;
            let d2 = d2_s * d2_s;
            let d5 = d2 * d2_s.sqrt();
            b += c3 * (u2 * h_eff) / d3 + c4 * (u2 * u2) / d2 + c5 * (u2 * u2 * h_eff) / d5;
        }
        *flux_state = 0.55 * (*flux_state) + 0.45 * b;
        b / (1.0 + mem * 0.45)
    }

    #[inline]
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if n == 0 {
            return;
        }
        let bias = self.params.bias_db.clamp(-4.0, 6.0);
        // Under-bias (<0) raises coercivity distortion; over-bias (>0) linearizes gently
        let under = (-bias).max(0.0);
        let over = bias.max(0.0);
        let over_lin = 1.0 + self.cal.hyst_overbias_lin.max(0.0) * over.powf(self.cal.hyst_overbias_pow.clamp(0.25, 3.0));
        let k_odd = (self.cal.flux_drive_scale
            * (self.cal.hyst_odd_base + self.cal.hyst_odd_underbias_scale * under)
            / over_lin)
            .clamp(0.05, 12.0);
        let k_even = ((self.cal.hyst_even_base + self.cal.hyst_even_underbias_scale * under)
            / (1.0 + 0.5 * self.cal.hyst_overbias_lin.max(0.0) * over))
            .clamp(0.0, 1.2);
        let mem = (self.cal.hyst_memory * (1.0 + 0.25 * under) / (1.0 + 0.18 * over)).clamp(0.0, 0.42);
        let use_dc = self.cal.use_bias_tanh_core;
        let dc_asym = ((self.cal.hyst_dc_asym_base + self.cal.hyst_dc_asym_under * under)
            / (1.0 + self.cal.hyst_dc_asym_over.max(0.0) * over))
            .clamp(-1.2, 1.2);
        let lin_o = 1.0 + 0.5 * self.cal.hyst_overbias_lin.max(0.0) * over;
        let c3 = (self.cal.hyst_c3_base + self.cal.hyst_c3_under * under) / lin_o;
        let c4 = (self.cal.hyst_c4_base + self.cal.hyst_c4_under * under) / lin_o;
        let c5 = (self.cal.hyst_c5_base + self.cal.hyst_c5_under * under) / lin_o;
        let shape_p = self.cal.hyst_shape_p;
        let hf_rel = (-1.0 / (0.015 * self.sr)).exp();
        let env_c = (-1.0 / (0.010 * self.sr)).exp();

        for i in 0..n {
            let dry_l = left[i] as f64;
            let dry_r = right[i] as f64;
            let dry_al = self.dry_os_l.passthrough(dry_l);
            let dry_ar = self.dry_os_r.passthrough(dry_r);
            let pre_g = self.in_drive_smooth.next();
            let post_g = self.post_comp_smooth.next();
            let mix = self.mix_smooth.next();
            let byp = self.bypass_smooth.next();

            let pl = dry_l * pre_g;
            let pr = dry_r * pre_g;

            let s_sq = 0.5 * (pl * pl + pr * pr);
            self.flux_env_sq = env_c * self.flux_env_sq + (1.0 - env_c) * s_sq;
            let coercive_g = if bias < 0.0 && self.cal.under_coercive_rec > 1e-6 {
                let env = self.flux_env_sq.max(1e-18).sqrt();
                let hc = self.cal.under_coercive_hc.max(0.01);
                let pw = self.cal.under_coercive_pow.clamp(0.25, 6.0);
                let ep = env.powf(pw);
                let hp = hc.powf(pw);
                let rec = self.cal.under_coercive_rec.clamp(0.0, 1.0) * (ep / (ep + hp));
                let rec_db = -self.cal.bias_under_gain_db_per_db * bias * rec;
                10.0_f64.powf(rec_db / 20.0)
            } else {
                1.0
            };

            // Track HF magnetic self-erasure envelope
            self.hf_env_l = (hf_rel * self.hf_env_l + (1.0 - hf_rel) * pl.abs()).min(4.0);
            self.hf_env_r = (hf_rel * self.hf_env_r + (1.0 - hf_rel) * pr.abs()).min(4.0);

            let mut fl = self.flux_l;
            let mut fr = self.flux_r;
            let (ml, mr) = if use_dc {
                (
                    self.os_l.process_sample(pl, |s| Self::magnetic_core_bias_tanh(s, &mut fl, k_odd, dc_asym, c3, c4, c5, shape_p, mem)),
                    self.os_r.process_sample(pr, |s| Self::magnetic_core_bias_tanh(s, &mut fr, k_odd, dc_asym, c3, c4, c5, shape_p, mem)),
                )
            } else {
                (
                    self.os_l.process_sample(pl, |s| Self::magnetic_core(s, &mut fl, k_odd, k_even, mem)),
                    self.os_r.process_sample(pr, |s| Self::magnetic_core(s, &mut fr, k_odd, k_even, mem)),
                )
            };
            self.flux_l = fl;
            self.flux_r = fr;

            let wl = self.lpf_l.process_sample(self.hf_pre_l.process_sample(self.air_l.process_sample(self.bump2_l.process_sample(self.dip_l.process_sample(self.bump_l.process_sample(self.dc_l.process_sample(ml)))))));
            let wr = self.lpf_r.process_sample(self.hf_pre_r.process_sample(self.air_r.process_sample(self.bump2_r.process_sample(self.dip_r.process_sample(self.bump_r.process_sample(self.dc_r.process_sample(mr)))))));

            // Gentle dynamic HF compression (oxide self-erasure)
            let erase_l = 1.0 / (1.0 + self.cal.hf_self_erase_amt * self.hf_env_l * 0.25);
            let erase_r = 1.0 / (1.0 + self.cal.hf_self_erase_amt * self.hf_env_r * 0.25);

            let wet_l = (wl * erase_l * post_g * coercive_g).clamp(-1.0, 1.0);
            let wet_r = (wr * erase_r * post_g * coercive_g).clamp(-1.0, 1.0);

            let mixed_l = dry_al * (1.0 - mix) + wet_l * mix;
            let mixed_r = dry_ar * (1.0 - mix) + wet_r * mix;
            left[i] = (mixed_l * (1.0 - byp) + dry_l * byp) as f32;
            right[i] = (mixed_r * (1.0 - byp) + dry_r * byp) as f32;
        }
        if self.flux_l.abs() < 1e-18 { self.flux_l = 0.0; }
        if self.flux_r.abs() < 1e-18 { self.flux_r = 0.0; }
    }
}

pub fn named_preset(name: &str) -> Option<TapeParams> {
    let p = match name {
        "nominal" => TapeParams::default(),
        "warm_bus" => TapeParams { gain_db: 7.2, bias_db: 0.0, hf_db: 4.0, output_db: 4.0, ..Default::default() },
        "underbias_grit" => TapeParams { gain_db: 10.0, bias_db: -3.8, hf_db: 4.0, output_db: 4.0, ..Default::default() },
        "overbias_sheen" => TapeParams { gain_db: 10.0, bias_db: 5.8, hf_db: 4.0, output_db: 4.0, ..Default::default() },
        "bright_tape" => TapeParams { gain_db: 7.2, bias_db: 0.0, hf_db: 7.8, output_db: 4.0, ..Default::default() },
        "tape_crush" => TapeParams { gain_db: 15.2, bias_db: -2.2, hf_db: 6.24, output_db: 6.72, ..Default::default() },
        _ => return None,
    };
    Some(p)
}
