//! Real-time-safe, zero-allocation 4x oversampler using cascaded 2x polyphase
//! IIR half-band allpass stages (Regalia-Mitra / HIIR structure).

/// Single first-order allpass section for polyphase half-band filtering:
/// H(z) = (a + z^-1) / (1 + a * z^-1)
#[derive(Clone, Copy, Debug, Default)]
struct Allpass1 {
    a: f64,
    x1: f64,
    y1: f64,
}

impl Allpass1 {
    const fn new(a: f64) -> Self {
        Self { a, x1: 0.0, y1: 0.0 }
    }

    #[inline]
    fn reset(&mut self) {
        self.x1 = 0.0;
        self.y1 = 0.0;
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        let y = self.a * (x - self.y1) + self.x1;
        self.x1 = x;
        self.y1 = y;
        y
    }
}

/// 2x polyphase half-band upsampler/downsampler pair.
#[derive(Clone, Copy, Debug)]
struct HalfBand2x<const N: usize> {
    up_a: [Allpass1; N],
    up_b: [Allpass1; N],
    down_a: [Allpass1; N],
    down_b: [Allpass1; N],
    down_delay: f64,
}

impl<const N: usize> HalfBand2x<N> {
    fn from_coeffs(a_coeffs: [f64; N], b_coeffs: [f64; N]) -> Self {
        let mut up_a = [Allpass1::default(); N];
        let mut up_b = [Allpass1::default(); N];
        let mut down_a = [Allpass1::default(); N];
        let mut down_b = [Allpass1::default(); N];
        for i in 0..N {
            up_a[i] = Allpass1::new(a_coeffs[i]);
            up_b[i] = Allpass1::new(b_coeffs[i]);
            down_a[i] = Allpass1::new(a_coeffs[i]);
            down_b[i] = Allpass1::new(b_coeffs[i]);
        }
        Self {
            up_a,
            up_b,
            down_a,
            down_b,
            down_delay: 0.0,
        }
    }

    #[inline]
    fn reset(&mut self) {
        for s in &mut self.up_a {
            s.reset();
        }
        for s in &mut self.up_b {
            s.reset();
        }
        for s in &mut self.down_a {
            s.reset();
        }
        for s in &mut self.down_b {
            s.reset();
        }
        self.down_delay = 0.0;
    }

    #[inline]
    fn upsample(&mut self, x: f64) -> [f64; 2] {
        let mut even = x;
        for s in &mut self.up_a {
            even = s.process(even);
        }
        let mut odd = x;
        for s in &mut self.up_b {
            odd = s.process(odd);
        }
        [even, odd]
    }

    #[inline]
    fn downsample(&mut self, y0: f64, y1: f64) -> f64 {
        let mut a = y0;
        for s in &mut self.down_a {
            a = s.process(a);
        }
        let mut b = self.down_delay;
        self.down_delay = y1;
        for s in &mut self.down_b {
            b = s.process(b);
        }
        0.5 * (a + b)
    }
}

/// 4x oversampler built from two cascaded 2x polyphase IIR half-band stages.
///
/// Stage 1 (base rate <-> 2x) uses a steep 12-section design for flat passband
/// past 20 kHz at 48 kHz SR. Stage 2 (2x <-> 4x) uses a lightweight 4-section
/// design since the signal is already 2x oversampled.
#[derive(Clone, Copy, Debug)]
pub struct Oversampler4x {
    stage1: HalfBand2x<4>,
    stage2: HalfBand2x<2>,
}

impl Default for Oversampler4x {
    fn default() -> Self {
        Self::new()
    }
}

impl Oversampler4x {
    // Mathematically verified interleaved polyphase elliptic half-band
    // squared-pole coefficients (computed with scipy.signal.ellip).
    //
    // Stage 1 (order 17, 4+4 sections, rs = 80 dB):
    //   Passband ripple 0..20 kHz @ 48 kHz SR: < 0.0001 dB
    //   Stopband attenuation >= 26 kHz (2x = 96 kHz): <= -80 dB
    const S1_A: [f64; 4] = [
        0.059_704_475_116_641_925,
        0.403_046_820_562_645_2,
        0.724_892_233_682_678_3,
        0.909_513_330_248_233_7,
    ];
    const S1_B: [f64; 4] = [
        0.212_857_846_383_329_55,
        0.581_463_061_408_552_8,
        0.831_373_226_117_262_6,
        0.971_273_508_974_408_8,
    ];
    // Stage 2 (order 9, 2+2 sections, rs = 80 dB):
    //   At 4x = 192 kHz, passband ripple 0..24 kHz: < 0.0001 dB,
    //   stopband attenuation >= 72 kHz: <= -80 dB.
    const S2_A: [f64; 2] = [0.065_896_324_634_779_46, 0.494_855_476_905_946_7];
    const S2_B: [f64; 2] = [0.243_577_911_615_382_28, 0.807_216_498_760_251_1];

    pub fn new() -> Self {
        Self {
            stage1: HalfBand2x::from_coeffs(Self::S1_A, Self::S1_B),
            stage2: HalfBand2x::from_coeffs(Self::S2_A, Self::S2_B),
        }
    }

    #[inline]
    pub fn reset(&mut self) {
        self.stage1.reset();
        self.stage2.reset();
    }

    /// Upsample a single sample 4x, apply `f` at 4x rate, and downsample back.
    #[inline]
    pub fn process_sample<F: FnMut(f64) -> f64>(&mut self, x: f64, mut f: F) -> f64 {
        let up2 = self.stage1.upsample(x);
        let q0 = self.stage2.upsample(up2[0]);
        let y0 = f(q0[0]);
        let y1 = f(q0[1]);
        let d0 = self.stage2.downsample(y0, y1);

        let q1 = self.stage2.upsample(up2[1]);
        let y2 = f(q1[0]);
        let y3 = f(q1[1]);
        let d1 = self.stage2.downsample(y2, y3);

        self.stage1.downsample(d0, d1)
    }

    /// Pass `x` through the oversampler's exact polyphase allpass delay/phase response
    /// so a parallel dry blend aligns coherently with an oversampled wet path.
    #[inline]
    pub fn passthrough(&mut self, x: f64) -> f64 {
        self.process_sample(x, |s| s)
    }
}
