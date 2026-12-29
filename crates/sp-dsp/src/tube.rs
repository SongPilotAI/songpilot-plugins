//! Asymmetric Class-A triode and transformer output stage with 4x oversampling.

use crate::biquad::Biquad64;
use crate::oversample::Oversampler4x;

/// Tunable physical parameters for the tube/transformer stage.
#[derive(Clone, Copy, Debug)]
pub struct TubeParams {
    /// Effective saturation drive (0.0 = transparent linear bypass).
    pub drive: f64,
    /// Asymmetric bias controlling even (H2) vs odd (H3) harmonic balance.
    pub asymmetry: f64,
    /// Subtle transformer low-frequency contour bump in dB (scaled by drive).
    pub transformer_lf_bump_db: f64,
    /// Gentle high-frequency transformer rolloff/sheen cutoff in Hz.
    pub transformer_hf_hz: f64,
}

impl Default for TubeParams {
    fn default() -> Self {
        Self {
            drive: 0.0,
            asymmetry: 0.22,
            transformer_lf_bump_db: 0.15,
            transformer_hf_hz: 24_000.0,
        }
    }
}

/// One-channel asymmetric triode + transformer stage with 4x oversampling and 5 Hz DC blocker.
#[derive(Clone, Copy, Debug)]
pub struct TubeTransformerStage {
    oversampler: Oversampler4x,
    dc_blocker: Biquad64,
    lf_contour: Biquad64,
    hf_sheen: Biquad64,
    sr: f64,
    params: TubeParams,
    cached_drive_q: i32,
    use_calibrated_voicing: bool,
    cal_hf_hz: f64,
    cal_hf_slope: f64,
    cal_hf_db: f64,
    cal_lf_bump_db: f64,
    use_calibrated_triode: bool,
    cal_k_base: f64,
    cal_k_scale: f64,
    cal_fixed_bias: f64,
    cal_knee_drive: f64,
    cal_knee_thresh: f64,
    cal_knee_soft: f64,
    cal_c4_base: f64,
    cal_c5_base: f64,
}

impl Default for TubeTransformerStage {
    fn default() -> Self {
        Self::new(48_000.0)
    }
}

impl TubeTransformerStage {
    pub fn new(sr: f64) -> Self {
        let mut stage = Self {
            oversampler: Oversampler4x::new(),
            dc_blocker: Biquad64::one_pole_highpass(sr, 5.0),
            lf_contour: Biquad64::identity(),
            hf_sheen: Biquad64::identity(),
            sr,
            params: TubeParams::default(),
            cached_drive_q: -1,
            use_calibrated_voicing: false,
            cal_hf_hz: 24_000.0,
            cal_hf_slope: 0.7,
            cal_hf_db: 0.0,
            cal_lf_bump_db: 0.0,
            use_calibrated_triode: false,
            cal_k_base: 0.05,
            cal_k_scale: 2.2,
            cal_fixed_bias: 0.0,
            cal_knee_drive: 0.0,
            cal_knee_thresh: 0.36,
            cal_knee_soft: 0.06,
            cal_c4_base: 0.0,
            cal_c5_base: 0.0,
        };
        stage.update_filters();
        stage
    }

    pub fn prepare(&mut self, sr: f64) {
        self.sr = sr.max(8_000.0);
        self.dc_blocker = Biquad64::one_pole_highpass(self.sr, 5.0);
        self.cached_drive_q = -1;
        self.reset();
        self.update_filters();
    }

    pub fn set_params(&mut self, params: TubeParams) {
        self.params = params;
        self.update_filters();
    }

    /// Enable constant transformer voicing applied whenever `drive > 0`.
    pub fn set_calibrated_voicing(
        &mut self,
        hf_hz: f64,
        hf_slope: f64,
        hf_db: f64,
        lf_bump_db: f64,
    ) {
        self.use_calibrated_voicing = true;
        self.cal_hf_hz = hf_hz;
        self.cal_hf_slope = hf_slope;
        self.cal_hf_db = hf_db;
        self.cal_lf_bump_db = lf_bump_db;
        self.cached_drive_q = -1;
        self.update_filters();
    }

    /// Enable calibrated constant-bias Class-A triode transfer curve.
    pub fn set_calibrated_triode(&mut self, k_base: f64, k_scale: f64, fixed_bias: f64) {
        self.use_calibrated_triode = true;
        self.cal_k_base = k_base;
        self.cal_k_scale = k_scale;
        self.cal_fixed_bias = fixed_bias;
        self.cal_knee_drive = 0.0;
    }

    /// Enable calibrated Class-A triode transfer with a soft high-drive asymmetric knee (H4/H5).
    pub fn set_calibrated_triode_knee(
        &mut self,
        k_base: f64,
        k_scale: f64,
        fixed_bias: f64,
        knee_drive: f64,
        knee_thresh: f64,
        knee_soft: f64,
    ) {
        self.use_calibrated_triode = true;
        self.cal_k_base = k_base;
        self.cal_k_scale = k_scale;
        self.cal_fixed_bias = fixed_bias;
        self.cal_knee_drive = knee_drive;
        self.cal_knee_thresh = knee_thresh;
        self.cal_knee_soft = knee_soft;
    }

    fn update_filters(&mut self) {
        let d = self.params.drive.max(0.0);
        let q = (d * 1000.0).round() as i32;
        if q == self.cached_drive_q {
            return;
        }
        self.cached_drive_q = q;
        if d < 1e-4 {
            self.lf_contour.set_coeffs_keep_state(&Biquad64::identity());
            self.hf_sheen.set_coeffs_keep_state(&Biquad64::identity());
        } else if self.use_calibrated_voicing {
            let lf = if self.cal_lf_bump_db.abs() > 1e-4 {
                Biquad64::peak(self.sr, 22.0, 0.7, self.cal_lf_bump_db)
            } else {
                Biquad64::identity()
            };
            let hf_hz = self.cal_hf_hz.clamp(100.0, (self.sr * 0.47).max(100.0));
            let hf = if self.cal_hf_db.abs() > 1e-4 {
                Biquad64::high_shelf(self.sr, hf_hz, self.cal_hf_slope, self.cal_hf_db)
            } else {
                Biquad64::identity()
            };
            self.lf_contour.set_coeffs_keep_state(&lf);
            self.hf_sheen.set_coeffs_keep_state(&hf);
        } else {
            let bump_db = self.params.transformer_lf_bump_db * d.min(1.5);
            let lf = Biquad64::peak(self.sr, 48.0, 0.7, bump_db);
            let hf_hz = self.params.transformer_hf_hz.min(self.sr * 0.47);
            let hf = if hf_hz > 4_000.0 {
                Biquad64::high_shelf(self.sr, hf_hz, 0.7, -0.35 * d.min(1.5))
            } else {
                Biquad64::identity()
            };
            self.lf_contour.set_coeffs_keep_state(&lf);
            self.hf_sheen.set_coeffs_keep_state(&hf);
        }
    }

    #[inline]
    pub fn reset(&mut self) {
        self.oversampler.reset();
        self.dc_blocker.reset();
        self.lf_contour.reset();
        self.hf_sheen.reset();
    }

    /// Bias-shifted Class-A triode transfer normalized for exact small-signal unity gain.
    #[inline]
    fn triode_shape(x: f64, k: f64, asym: f64) -> f64 {
        let bias = asym * k.min(1.5) * 0.5;
        let t0 = bias.tanh();
        let slope0 = k * (1.0 - t0 * t0).max(0.15);
        // Positive swing compresses slightly softer than negative swing (even-order H2).
        let curved = k * x + bias;
        let y = (curved.tanh() - t0) / slope0;
        // Blend tiny soft-knee cubic warmth for gentle H3 richness at higher drive.
        let clip_mix = (k * 0.08).min(0.18);
        let soft = x / (1.0 + (k * 0.35 * x) * (k * 0.35 * x)).sqrt();
        y * (1.0 - clip_mix) + soft * clip_mix
    }

    /// Set quiescent H4/H5 residual coefficients active at all drive levels > 0.
    pub fn set_quiescent_h45(&mut self, c4_base: f64, c5_base: f64) {
        self.cal_c4_base = c4_base;
        self.cal_c5_base = c5_base;
    }

    /// Constant-bias Class-A triode transfer normalized for exact small-signal unity gain,
    /// with optional high-drive soft asymmetric grid-current knee and quiescent H4/H5 tail.
    #[inline]
    fn triode_shape_calibrated(
        x: f64,
        k: f64,
        bias: f64,
        knee_amt: f64,
        thr: f64,
        soft: f64,
        c4_base: f64,
        c5_base: f64,
    ) -> f64 {
        let t0 = bias.tanh();
        let slope0 = (k * (1.0 - t0 * t0)).max(0.01);
        let mut y = ((k * x + bias).tanh() - t0) / slope0;
        if knee_amt > 1e-6 {
            let s = soft.max(1e-3);
            let base = 0.5 * (-thr + (thr * thr + s * s).sqrt());
            let ex_p = 0.5 * ((x - thr) + ((x - thr) * (x - thr) + s * s).sqrt()) - base;
            let ex_n = 0.5 * ((-x - thr) + ((-x - thr) * (-x - thr) + s * s).sqrt()) - base;
            y -= knee_amt * (ex_p - 0.22 * ex_n);
        }
        if c4_base.abs() > 1e-10 || c5_base.abs() > 1e-10 {
            let x2 = x * x;
            let d2_s = 1.0 + 0.85 * x2;
            let d2 = d2_s * d2_s;
            let d5 = d2 * d2_s.sqrt();
            y += c4_base * (x2 * x2) / d2 + c5_base * (x2 * x2 * x) / d5;
        }
        y
    }

    #[inline]
    pub fn process_sample(&mut self, x: f64) -> f64 {
        let drive = self.params.drive;
        if drive <= 1e-6 {
            return x;
        }
        // Subtle LF/HF transformer voicing before/around the nonlinear core.
        let pre = self.lf_contour.process_sample(x);
        let sat = if self.use_calibrated_triode {
            let k = (self.cal_k_base + self.cal_k_scale * drive).max(0.01);
            let bias = self.cal_fixed_bias;
            let d_hot = ((drive - 0.25) / 0.75).clamp(0.0, 1.0);
            let knee_amt = self.cal_knee_drive * d_hot.powf(1.5);
            let thr = self.cal_knee_thresh;
            let soft = self.cal_knee_soft;
            let c4_base = self.cal_c4_base;
            let c5_base = self.cal_c5_base;
            self.oversampler
                .process_sample(pre, |s| {
                    Self::triode_shape_calibrated(s, k, bias, knee_amt, thr, soft, c4_base, c5_base)
                })
        } else {
            let k = 0.05 + drive * 2.2;
            let asym = self.params.asymmetry;
            self.oversampler
                .process_sample(pre, |s| Self::triode_shape(s, k, asym))
        };
        let dc_clean = self.dc_blocker.process_sample(sat);
        self.hf_sheen.process_sample(dc_clean)
    }
}
