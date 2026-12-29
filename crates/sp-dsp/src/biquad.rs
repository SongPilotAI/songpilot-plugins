//! 64-bit internal-state Transposed Direct Form II biquads and 3rd-order passive cascades.

use std::f64::consts::PI;

/// A 64-bit floating-point Transposed Direct Form II biquad filter.
#[derive(Clone, Copy, Debug)]
pub struct Biquad64 {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    s1: f64,
    s2: f64,
}

impl Default for Biquad64 {
    fn default() -> Self {
        Self::identity()
    }
}

impl Biquad64 {
    pub const fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            s1: 0.0,
            s2: 0.0,
        }
    }

    pub fn from_coeffs(b0: f64, b1: f64, b2: f64, a0: f64, a1: f64, a2: f64) -> Self {
        let inv_a0 = if a0.abs() > 1e-18 { 1.0 / a0 } else { 1.0 };
        Self {
            b0: b0 * inv_a0,
            b1: b1 * inv_a0,
            b2: b2 * inv_a0,
            a1: a1 * inv_a0,
            a2: a2 * inv_a0,
            s1: 0.0,
            s2: 0.0,
        }
    }

    /// Update coefficients while preserving filter state for smooth modulation.
    pub fn set_coeffs_keep_state(&mut self, next: &Self) {
        self.b0 = next.b0;
        self.b1 = next.b1;
        self.b2 = next.b2;
        self.a1 = next.a1;
        self.a2 = next.a2;
    }

    #[inline]
    pub fn reset(&mut self) {
        self.s1 = 0.0;
        self.s2 = 0.0;
    }

    #[inline]
    pub fn process_sample(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.s1;
        self.s1 = self.b1 * x - self.a1 * y + self.s2;
        self.s2 = self.b2 * x - self.a2 * y;
        y
    }

    fn clamp_freq(freq_hz: f64, sr: f64) -> f64 {
        freq_hz.clamp(1.0, (sr * 0.495).max(10.0))
    }

    /// Peaking EQ (RBJ Audio EQ Cookbook).
    pub fn peak(sr: f64, freq_hz: f64, q: f64, gain_db: f64) -> Self {
        if gain_db.abs() < 1e-6 {
            return Self::identity();
        }
        let fc = Self::clamp_freq(freq_hz, sr);
        let q = q.max(0.05);
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * fc / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;
        Self::from_coeffs(b0, b1, b2, a0, a1, a2)
    }

    /// Low-shelving EQ (RBJ Audio EQ Cookbook, shelf slope S).
    pub fn low_shelf(sr: f64, freq_hz: f64, slope: f64, gain_db: f64) -> Self {
        if gain_db.abs() < 1e-6 {
            return Self::identity();
        }
        let fc = Self::clamp_freq(freq_hz, sr);
        let s = slope.clamp(0.1, 2.0);
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * fc / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let disc = ((a + 1.0 / a) * (1.0 / s - 1.0) + 2.0).max(0.0);
        let alpha = (sin_w0 / 2.0) * disc.sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
        Self::from_coeffs(b0, b1, b2, a0, a1, a2)
    }

    /// High-shelving EQ (RBJ Audio EQ Cookbook, shelf slope S).
    pub fn high_shelf(sr: f64, freq_hz: f64, slope: f64, gain_db: f64) -> Self {
        if gain_db.abs() < 1e-6 {
            return Self::identity();
        }
        let fc = Self::clamp_freq(freq_hz, sr);
        let s = slope.clamp(0.1, 2.0);
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * fc / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let disc = ((a + 1.0 / a) * (1.0 / s - 1.0) + 2.0).max(0.0);
        let alpha = (sin_w0 / 2.0) * disc.sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
        Self::from_coeffs(b0, b1, b2, a0, a1, a2)
    }

    /// 2nd-order lowpass filter (RBJ Audio EQ Cookbook).
    pub fn lowpass(sr: f64, freq_hz: f64, q: f64) -> Self {
        let fc = Self::clamp_freq(freq_hz, sr);
        let q = q.max(0.05);
        let w0 = 2.0 * PI * fc / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let b0 = (1.0 - cos_w0) * 0.5;
        let b1 = 1.0 - cos_w0;
        let b2 = (1.0 - cos_w0) * 0.5;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;
        Self::from_coeffs(b0, b1, b2, a0, a1, a2)
    }

    /// 2nd-order highpass filter (RBJ Audio EQ Cookbook).
    pub fn highpass(sr: f64, freq_hz: f64, q: f64) -> Self {
        let fc = Self::clamp_freq(freq_hz, sr);
        let q = q.max(0.05);
        let w0 = 2.0 * PI * fc / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let b0 = (1.0 + cos_w0) * 0.5;
        let b1 = -(1.0 + cos_w0);
        let b2 = (1.0 + cos_w0) * 0.5;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;
        Self::from_coeffs(b0, b1, b2, a0, a1, a2)
    }

    /// Constant-0-dB-peak bandpass filter (RBJ Audio EQ Cookbook).
    pub fn bandpass(sr: f64, freq_hz: f64, q: f64) -> Self {
        let fc = Self::clamp_freq(freq_hz, sr);
        let q = q.max(0.05);
        let w0 = 2.0 * PI * fc / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let b0 = alpha;
        let b1 = 0.0;
        let b2 = -alpha;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;
        Self::from_coeffs(b0, b1, b2, a0, a1, a2)
    }

    /// 1st-order bilinear Butterworth lowpass filter.
    pub fn one_pole_lowpass(sr: f64, freq_hz: f64) -> Self {
        let fc = Self::clamp_freq(freq_hz, sr);
        let k = (PI * fc / sr).tan();
        let norm = 1.0 / (1.0 + k);
        Self::from_coeffs(k * norm, k * norm, 0.0, 1.0, (k - 1.0) * norm, 0.0)
    }

    /// 1st-order bilinear Butterworth highpass filter.
    pub fn one_pole_highpass(sr: f64, freq_hz: f64) -> Self {
        let fc = Self::clamp_freq(freq_hz, sr);
        let k = (PI * fc / sr).tan();
        let norm = 1.0 / (1.0 + k);
        Self::from_coeffs(norm, -norm, 0.0, 1.0, (k - 1.0) * norm, 0.0)
    }

    /// Analytical complex frequency response `(re, im)` at `freq_hz`.
    pub fn freq_response(&self, freq_hz: f64, sr: f64) -> (f64, f64) {
        let w = 2.0 * PI * freq_hz / sr;
        let cos_w = w.cos();
        let sin_w = w.sin();
        let cos_2w = (2.0 * w).cos();
        let sin_2w = (2.0 * w).sin();

        let num_re = self.b0 + self.b1 * cos_w + self.b2 * cos_2w;
        let num_im = -(self.b1 * sin_w + self.b2 * sin_2w);
        let den_re = 1.0 + self.a1 * cos_w + self.a2 * cos_2w;
        let den_im = -(self.a1 * sin_w + self.a2 * sin_2w);

        let den_sq = (den_re * den_re + den_im * den_im).max(1e-30);
        (
            (num_re * den_re + num_im * den_im) / den_sq,
            (num_im * den_re - num_re * den_im) / den_sq,
        )
    }

    /// Analytical magnitude response in dB at `freq_hz`.
    pub fn magnitude_db(&self, freq_hz: f64, sr: f64) -> f64 {
        let (re, im) = self.freq_response(freq_hz, sr);
        10.0 * (re * re + im * im).max(1e-30).log10()
    }
}

/// 2nd- or 3rd-order passive Butterworth HPF/LPF cascade (12 or 18 dB/oct),
/// or calibrated passive 1-pole HPF / 3rd-order Chebyshev LC LPF with insertion loss.
#[derive(Clone, Copy, Debug)]
pub struct CascadeFilter {
    enabled: bool,
    stage1: Biquad64,
    stage2: Biquad64,
    gain_lin: f64,
}

impl Default for CascadeFilter {
    fn default() -> Self {
        Self::bypass()
    }
}

impl CascadeFilter {
    pub const fn bypass() -> Self {
        Self {
            enabled: false,
            stage1: Biquad64::identity(),
            stage2: Biquad64::identity(),
            gain_lin: 1.0,
        }
    }

    /// Configure as 18 dB/oct (3rd-order) Butterworth highpass.
    pub fn set_highpass_18(&mut self, sr: f64, freq_hz: Option<f64>) {
        match freq_hz {
            Some(fc) if fc > 0.0 && fc < sr * 0.49 => {
                let s1 = Biquad64::one_pole_highpass(sr, fc);
                let s2 = Biquad64::highpass(sr, fc, 1.0);
                self.stage1.set_coeffs_keep_state(&s1);
                self.stage2.set_coeffs_keep_state(&s2);
                self.gain_lin = 1.0;
                self.enabled = true;
            }
            _ => {
                self.enabled = false;
                self.gain_lin = 1.0;
                self.reset();
            }
        }
    }

    /// Configure as 18 dB/oct (3rd-order) Butterworth lowpass.
    /// Frequencies at or above Nyquist*0.95 gracefully bypass so ultrasonic
    /// steps (e.g., 40 kHz / 52 kHz at 48 kHz SR) do not collapse into aliasing.
    pub fn set_lowpass_18(&mut self, sr: f64, freq_hz: Option<f64>) {
        match freq_hz {
            Some(fc) if fc > 0.0 && fc < sr * 0.475 => {
                let s1 = Biquad64::one_pole_lowpass(sr, fc);
                let s2 = Biquad64::lowpass(sr, fc, 1.0);
                self.stage1.set_coeffs_keep_state(&s1);
                self.stage2.set_coeffs_keep_state(&s2);
                self.gain_lin = 1.0;
                self.enabled = true;
            }
            _ => {
                self.enabled = false;
                self.gain_lin = 1.0;
                self.reset();
            }
        }
    }

    /// Configure as calibrated 1-pole passive highpass with optional switch insertion loss.
    pub fn set_passive_highpass(
        &mut self,
        sr: f64,
        freq_hz: Option<f64>,
        freq_mult: f64,
        insertion_loss_db: f64,
    ) {
        match freq_hz {
            Some(fc) if fc > 0.0 && fc * freq_mult > 0.0 && fc * freq_mult < sr * 0.49 => {
                let s1 = Biquad64::one_pole_highpass(sr, fc * freq_mult);
                let s2 = Biquad64::identity();
                self.stage1.set_coeffs_keep_state(&s1);
                self.stage2.set_coeffs_keep_state(&s2);
                self.gain_lin = 10.0_f64.powf(insertion_loss_db / 20.0);
                self.enabled = true;
            }
            _ => {
                self.enabled = false;
                self.gain_lin = 1.0;
                self.reset();
            }
        }
    }

    /// Configure as calibrated 3rd-order resonant passive LC lowpass with optional insertion loss.
    /// Bypasses cleanly when the second pole reaches near-Nyquist.
    pub fn set_passive_lowpass(
        &mut self,
        sr: f64,
        freq_hz: Option<f64>,
        pole1_mult: f64,
        pole2_mult: f64,
        pole2_q: f64,
        insertion_loss_db: f64,
    ) {
        match freq_hz {
            Some(fc) if fc > 0.0 && fc * pole2_mult > 0.0 && fc * pole2_mult < sr * 0.475 => {
                let p1 = (fc * pole1_mult).clamp(10.0, sr * 0.475);
                let p2 = fc * pole2_mult;
                let s1 = Biquad64::one_pole_lowpass(sr, p1);
                let s2 = Biquad64::lowpass(sr, p2, pole2_q);
                self.stage1.set_coeffs_keep_state(&s1);
                self.stage2.set_coeffs_keep_state(&s2);
                self.gain_lin = 10.0_f64.powf(insertion_loss_db / 20.0);
                self.enabled = true;
            }
            _ => {
                self.enabled = false;
                self.gain_lin = 1.0;
                self.reset();
            }
        }
    }

    /// Configure as calibrated 4th-order resonant passive LC ladder lowpass.
    /// If `pole1_q <= 0.0`, falls back to the 3rd-order 1-pole + biquad topology.
    pub fn set_passive_lowpass_4th(
        &mut self,
        sr: f64,
        freq_hz: Option<f64>,
        pole1_mult: f64,
        pole1_q: f64,
        pole2_mult: f64,
        pole2_q: f64,
        insertion_loss_db: f64,
    ) {
        if pole1_q <= 0.0 {
            self.set_passive_lowpass(sr, freq_hz, pole1_mult, pole2_mult, pole2_q, insertion_loss_db);
            return;
        }
        match freq_hz {
            Some(fc)
                if fc > 0.0
                    && fc * pole1_mult > 0.0
                    && fc * pole1_mult < sr * 0.475
                    && fc * pole2_mult > 0.0
                    && fc * pole2_mult < sr * 0.475 =>
            {
                let p1 = (fc * pole1_mult).clamp(10.0, sr * 0.475);
                let p2 = (fc * pole2_mult).clamp(10.0, sr * 0.475);
                let s1 = Biquad64::lowpass(sr, p1, pole1_q.clamp(0.3, 6.0));
                let s2 = Biquad64::lowpass(sr, p2, pole2_q.clamp(0.3, 6.0));
                self.stage1.set_coeffs_keep_state(&s1);
                self.stage2.set_coeffs_keep_state(&s2);
                self.gain_lin = 10.0_f64.powf(insertion_loss_db / 20.0);
                self.enabled = true;
            }
            _ => {
                self.enabled = false;
                self.gain_lin = 1.0;
                self.reset();
            }
        }
    }

    #[inline]
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Analytical magnitude response in dB at `freq_hz`.
    pub fn magnitude_db(&self, freq_hz: f64, sr: f64) -> f64 {
        if !self.enabled {
            return 0.0;
        }
        self.stage1.magnitude_db(freq_hz, sr)
            + self.stage2.magnitude_db(freq_hz, sr)
            + 20.0 * self.gain_lin.max(1e-12).log10()
    }

    #[inline]
    pub fn reset(&mut self) {
        self.stage1.reset();
        self.stage2.reset();
    }

    #[inline]
    pub fn process_sample(&mut self, x: f64) -> f64 {
        if !self.enabled {
            return x;
        }
        let y = self.stage1.process_sample(x);
        self.stage2.process_sample(y) * self.gain_lin
    }
}
