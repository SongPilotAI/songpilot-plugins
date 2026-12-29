//! Click-free exponential one-pole parameter smoother.

/// Smooths stepped or automated control values toward a target.
#[derive(Clone, Copy, Debug)]
pub struct Smoother {
    value: f64,
    target: f64,
    coeff: f64,
}

impl Default for Smoother {
    fn default() -> Self {
        Self::new(48_000.0, 15.0, 0.0)
    }
}

impl Smoother {
    pub fn new(sr: f64, time_ms: f64, initial: f64) -> Self {
        let coeff = Self::compute_coeff(sr, time_ms);
        Self {
            value: initial,
            target: initial,
            coeff,
        }
    }

    fn compute_coeff(sr: f64, time_ms: f64) -> f64 {
        let samples = (sr * time_ms * 0.001).max(1.0);
        (-1.0 / samples).exp()
    }

    pub fn prepare(&mut self, sr: f64, time_ms: f64) {
        self.coeff = Self::compute_coeff(sr, time_ms);
    }

    #[inline]
    pub fn set_target(&mut self, target: f64) {
        self.target = target;
    }

    #[inline]
    pub fn reset(&mut self, value: f64) {
        self.value = value;
        self.target = value;
    }

    #[inline]
    pub fn current(&self) -> f64 {
        self.value
    }

    #[inline]
    pub fn is_settled(&self) -> bool {
        (self.target - self.value).abs() < 1e-7
    }

    #[inline]
    pub fn next(&mut self) -> f64 {
        self.value = self.target + self.coeff * (self.value - self.target);
        if (self.target - self.value).abs() < 1e-9 {
            self.value = self.target;
        }
        self.value
    }
}
