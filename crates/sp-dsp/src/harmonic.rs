//! Smooth, bounded, zero-allocation H2–H5 harmonic waveshaper primitive.

/// Coefficients for the rational-damped harmonic core.
///
/// Designed to run inside [`crate::Oversampler4x`] followed by a DC blocker.
#[derive(Clone, Copy, Debug, Default)]
pub struct HarmonicCoeffs {
    /// Soft odd limiter knee (`0.0` = linear base).
    pub k_tanh: f64,
    /// H2 even-order coefficient (signed).
    pub c2: f64,
    /// H3 odd-order residual coefficient (signed).
    pub c3: f64,
    /// H4 quartic even-order coefficient (signed).
    pub c4: f64,
    /// H5 quintic odd-order coefficient (signed).
    pub c5: f64,
}

impl HarmonicCoeffs {
    pub const ZERO: Self = Self {
        k_tanh: 0.0,
        c2: 0.0,
        c3: 0.0,
        c4: 0.0,
        c5: 0.0,
    };

    #[inline]
    pub fn is_zero(&self) -> bool {
        self.k_tanh <= 1e-6
            && self.c2.abs() <= 1e-10
            && self.c3.abs() <= 1e-10
            && self.c4.abs() <= 1e-10
            && self.c5.abs() <= 1e-10
    }
}

/// Apply smooth, strictly bounded H2/H3/H4/H5 harmonic shaping.
///
/// Exact small-signal slope is `1.0` when `k_tanh >= 0`.
#[inline]
pub fn shape_h2345(x: f64, h: HarmonicCoeffs) -> f64 {
    let base = if h.k_tanh > 1e-6 {
        (h.k_tanh * x).tanh() / h.k_tanh
    } else {
        x
    };
    let x2 = x * x;
    let d2 = 1.0 + 0.5 * x2;
    let d3 = d2 * d2.sqrt();
    let d4_s = 1.0 + 0.85 * x2;
    let d4 = d4_s * d4_s;
    let d5 = d4 * d4_s.sqrt();
    let e2 = h.c2 * x2 / d2;
    let o3 = h.c3 * (x2 * x) / d3;
    let e4 = h.c4 * (x2 * x2) / d4;
    let o5 = h.c5 * (x2 * x2 * x) / d5;
    let y = base + e2 + o3 + e4 + o5;
    let ay = y.abs();
    if ay > 8.0 {
        y.signum() * (8.0 + 4.0 * ((ay - 8.0) / 4.0).tanh())
    } else {
        y
    }
}
