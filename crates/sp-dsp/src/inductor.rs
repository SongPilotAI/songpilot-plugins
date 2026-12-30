//! Passive ferromagnetic inductor core saturation (Rayleigh hysteresis) with 4x oversampling.

use crate::biquad::Biquad64;
use crate::oversample::Oversampler4x;

/// Parameters controlling passive inductor core nonlinearity.
#[derive(Clone, Copy, Debug)]
pub struct InductorCoreParams {
    /// Active engagement amount (0.0 = bit-exact transparent bypass).
    pub amount: f64,
    /// Odd-order Rayleigh hysteresis coefficient (H3 + H5).
    pub odd_drive: f64,
    /// Even-order asymmetric core coefficient (H2 + H4).
    pub even_drive: f64,
    /// Quartic even-order core saturation coefficient (H4 tail).
    pub even4_drive: f64,
    /// Soft knee denominator for even-order core onset.
    pub even_knee: f64,
    /// Faraday flux weighting shelf frequency (Hz).
    pub flux_shelf_hz: f64,
    /// Low-frequency flux boost in dB (pre-weighted before core, inverse post-weighted after).
    pub flux_lf_db: f64,
}

impl Default for InductorCoreParams {
    fn default() -> Self {
        Self {
            amount: 0.0,
            odd_drive: 0.02,
            even_drive: 0.012,
            even4_drive: 0.0,
            even_knee: 0.08,
            flux_shelf_hz: 380.0,
            flux_lf_db: 12.0,
        }
    }
}

/// One-channel passive inductor core saturator with flat linear transfer (inverse-weighted residual).
#[derive(Clone, Copy, Debug)]
pub struct InductorCoreStage {
    oversampler: Oversampler4x,
    flux_pre: Biquad64,
    flux_post: Biquad64,
    dc_blocker: Biquad64,
    sr: f64,
    params: InductorCoreParams,
    cached_key: (i32, i32),
}

impl Default for InductorCoreStage {
    fn default() -> Self {
        Self::new(48_000.0)
    }
}

impl InductorCoreStage {
    pub fn new(sr: f64) -> Self {
        let sr = sr.max(8_000.0);
        let mut stage = Self {
            oversampler: Oversampler4x::new(),
            flux_pre: Biquad64::identity(),
            flux_post: Biquad64::identity(),
            dc_blocker: Biquad64::one_pole_highpass(sr, 5.0),
            sr,
            params: InductorCoreParams::default(),
            cached_key: (-1, -1),
        };
        stage.update_filters();
        stage
    }

    pub fn prepare(&mut self, sr: f64) {
        self.sr = sr.max(8_000.0);
        self.dc_blocker = Biquad64::one_pole_highpass(self.sr, 5.0);
        self.cached_key = (-1, -1);
        self.reset();
        self.update_filters();
    }

    pub fn set_params(&mut self, params: InductorCoreParams) {
        self.params = params;
        self.update_filters();
    }

    fn update_filters(&mut self) {
        let key = (
            self.params.flux_shelf_hz.round() as i32,
            (self.params.flux_lf_db * 100.0).round() as i32,
        );
        if key == self.cached_key {
            return;
        }
        self.cached_key = key;
        if self.params.flux_lf_db.abs() < 1e-4 {
            self.flux_pre.set_coeffs_keep_state(&Biquad64::identity());
            self.flux_post.set_coeffs_keep_state(&Biquad64::identity());
        } else {
            let fc = self.params.flux_shelf_hz.clamp(40.0, (self.sr * 0.4).max(40.0));
            let pre = Biquad64::low_shelf(self.sr, fc, 0.707, self.params.flux_lf_db);
            let post = Biquad64::low_shelf(self.sr, fc, 0.707, -self.params.flux_lf_db);
            self.flux_pre.set_coeffs_keep_state(&pre);
            self.flux_post.set_coeffs_keep_state(&post);
        }
    }

    #[inline]
    pub fn reset(&mut self) {
        self.oversampler.reset();
        self.flux_pre.reset();
        self.flux_post.reset();
        self.dc_blocker.reset();
    }

    #[inline]
    fn rayleigh_residual(u: f64, odd_g: f64, even_g: f64, even4_g: f64, s0: f64) -> f64 {
        let u2 = u * u;
        let r = (u2 + 1e-6).sqrt();
        let r_lim = r / (1.0 + 0.15 * r);
        let odd = -odd_g * u * r_lim;
        let even = even_g * (u2 * r_lim) / (r + s0.max(1e-4));
        let even4 = even4_g * (u2 * u2) / (1.0 + 0.35 * u2);
        odd + even + even4
    }

    #[inline]
    pub fn process_sample(&mut self, x: f64) -> f64 {
        let amt = self.params.amount;
        if amt <= 1e-6 {
            return x;
        }
        let u = self.flux_pre.process_sample(x);
        let odd_g = (self.params.odd_drive * amt).max(0.0);
        let even_g = (self.params.even_drive * amt).max(0.0);
        let even4_g = (self.params.even4_drive * amt).max(0.0);
        let s0 = self.params.even_knee;
        let nl = self
            .oversampler
            .process_sample(u, |s| Self::rayleigh_residual(s, odd_g, even_g, even4_g, s0));
        let deweighted = self.flux_post.process_sample(nl);
        let res = self.dc_blocker.process_sample(deweighted);
        x + res
    }
}
