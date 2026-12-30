use std::f64::consts::PI;

use sp_dsp::{
    shape_h2345, Biquad64, CascadeFilter, HarmonicCoeffs, InductorCoreParams, InductorCoreStage,
    Oversampler4x, Smoother, TubeParams, TubeTransformerStage,
};

fn rms_db(xs: &[f64]) -> f64 {
    let mean_sq = xs.iter().map(|v| v * v).sum::<f64>() / xs.len() as f64;
    10.0 * mean_sq.max(1e-30).log10()
}

fn goertzel_mag(xs: &[f64], sr: f64, freq_hz: f64) -> f64 {
    let n = xs.len() as f64;
    let w = 2.0 * PI * freq_hz / sr;
    let cos_w = w.cos();
    let coeff = 2.0 * cos_w;
    let mut s1 = 0.0;
    let mut s2 = 0.0;
    for (i, &x) in xs.iter().enumerate() {
        // Hann window for clean leakage rejection
        let win = 0.5 * (1.0 - (2.0 * PI * i as f64 / (n - 1.0)).cos());
        let s0 = x * win + coeff * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    let power = s1 * s1 + s2 * s2 - coeff * s1 * s2;
    2.0 * power.max(0.0).sqrt() / (n * 0.5)
}

#[test]
fn biquad_magnitude_accuracy() {
    let sr = 48_000.0;
    let peak = Biquad64::peak(sr, 1000.0, 1.5, 6.0);
    assert!((peak.magnitude_db(1000.0, sr) - 6.0).abs() < 0.05);
    assert!(peak.magnitude_db(20.0, sr).abs() < 0.05);

    let ls = Biquad64::low_shelf(sr, 100.0, 0.9, 6.0);
    assert!((ls.magnitude_db(20.0, sr) - 6.0).abs() < 0.15);
    assert!((ls.magnitude_db(100.0, sr) - 3.0).abs() < 0.15);
    assert!(ls.magnitude_db(10_000.0, sr).abs() < 0.05);

    let hs = Biquad64::high_shelf(sr, 10_000.0, 0.9, -4.0);
    assert!(hs.magnitude_db(100.0, sr).abs() < 0.05);
    assert!((hs.magnitude_db(10_000.0, sr) - (-2.0)).abs() < 0.15);
}

#[test]
fn cascade_butterworth_18db_oct() {
    let sr = 48_000.0;
    let mut hp = CascadeFilter::bypass();
    hp.set_highpass_18(sr, Some(100.0));
    let mut lp = CascadeFilter::bypass();
    lp.set_lowpass_18(sr, Some(4000.0));

    let measure_gain_db = |filter: &mut CascadeFilter, freq: f64| -> f64 {
        filter.reset();
        let n = 16_384;
        let skip = 4_096;
        let mut xs = Vec::with_capacity(n);
        let mut ys = Vec::with_capacity(n);
        for i in 0..n {
            let x = (2.0 * PI * freq * i as f64 / sr).sin();
            xs.push(x);
            ys.push(filter.process_sample(x));
        }
        rms_db(&ys[skip..]) - rms_db(&xs[skip..])
    };

    assert!((measure_gain_db(&mut hp, 100.0) - (-3.01)).abs() < 0.1);
    assert!((measure_gain_db(&mut hp, 50.0) - (-18.1)).abs() < 0.3);
    assert!((measure_gain_db(&mut lp, 4000.0) - (-3.01)).abs() < 0.1);
    // Exact 3rd-order bilinear-warped Butterworth at 8 kHz (fc=4 kHz, sr=48 kHz) is -20.05 dB.
    let lp_8k = measure_gain_db(&mut lp, 8000.0);
    assert!((lp_8k - (-20.05)).abs() < 0.25, "lp_8k={lp_8k:.3} dB");
}

#[test]
fn oversampler_dc_unity_and_passband_flat() {
    let sr = 48_000.0;
    let mut os = Oversampler4x::new();
    let mut dc_out = 0.0;
    for _ in 0..2048 {
        dc_out = os.process_sample(1.0, |s| s);
    }
    assert!((dc_out - 1.0).abs() < 1e-4, "dc_out={dc_out}");

    for freq in [20.0, 100.0, 1000.0, 10_000.0, 18_000.0] {
        os.reset();
        let n = 12_288;
        let skip = 4_096;
        let mut xs = Vec::with_capacity(n);
        let mut ys = Vec::with_capacity(n);
        for i in 0..n {
            let x = (2.0 * PI * freq * i as f64 / sr).sin();
            xs.push(x);
            ys.push(os.process_sample(x, |s| s));
        }
        let diff = (rms_db(&ys[skip..]) - rms_db(&xs[skip..])).abs();
        assert!(diff < 0.05, "freq={freq} Hz diff={diff:.5} dB");
    }
}

#[test]
fn oversampler_rejects_aliasing() {
    let sr = 48_000.0;
    let freq = 10_000.0;
    // 3rd harmonic of 10 kHz = 30 kHz -> aliases to 18 kHz without oversampling.
    let n = 16_384;
    let skip = 4_096;
    let mut naive = Vec::with_capacity(n);
    let mut oversampled = Vec::with_capacity(n);
    let mut os = Oversampler4x::new();
    for i in 0..n {
        let x = 0.9 * (2.0 * PI * freq * i as f64 / sr).sin();
        naive.push((2.5 * x).tanh());
        oversampled.push(os.process_sample(x, |s| (2.5 * s).tanh()));
    }
    let alias_naive = 20.0 * goertzel_mag(&naive[skip..], sr, 18_000.0).max(1e-12).log10();
    let alias_os = 20.0 * goertzel_mag(&oversampled[skip..], sr, 18_000.0).max(1e-12).log10();
    assert!(
        alias_os < alias_naive - 40.0,
        "expected >=40 dB alias reduction: naive={alias_naive:.1} dB, os={alias_os:.1} dB"
    );
}

#[test]
fn tube_stage_generates_h2_h3_with_low_dc() {
    let sr = 48_000.0;
    let mut stage = TubeTransformerStage::new(sr);
    stage.set_params(TubeParams {
        drive: 0.85,
        asymmetry: 0.35,
        transformer_lf_bump_db: 0.0,
        transformer_hf_hz: 24_000.0,
    });
    let n = 24_000;
    let skip = 12_000; // allow 5 Hz DC blocker to settle
    let mut ys = Vec::with_capacity(n);
    for i in 0..n {
        let x = 0.5 * (2.0 * PI * 1000.0 * i as f64 / sr).sin();
        ys.push(stage.process_sample(x));
    }
    let tail = &ys[skip..];
    let h1 = goertzel_mag(tail, sr, 1000.0);
    let h2 = goertzel_mag(tail, sr, 2000.0);
    let h3 = goertzel_mag(tail, sr, 3000.0);
    let h2_db = 20.0 * (h2 / h1).max(1e-12).log10();
    let h3_db = 20.0 * (h3 / h1).max(1e-12).log10();
    let dc = tail.iter().sum::<f64>() / tail.len() as f64;
    assert!(h2_db > -55.0, "expected audible H2, got {h2_db:.1} dB");
    assert!(h3_db > -70.0, "expected measurable H3, got {h3_db:.1} dB");
    assert!(dc.abs() < 1e-3, "expected negligible DC, got {dc:.6}");
}

#[test]
fn smoother_converges_without_overshoot() {
    let mut sm = Smoother::new(48_000.0, 10.0, 0.0);
    sm.set_target(1.0);
    let mut prev = 0.0;
    for _ in 0..4800 {
        let v = sm.next();
        assert!(v >= prev && v <= 1.0);
        prev = v;
    }
    assert!((prev - 1.0).abs() < 1e-4);
}

#[test]
fn inductor_core_bypass_exact_and_lf_weighted_harmonics() {
    let sr = 48_000.0;
    let mut stage = InductorCoreStage::new(sr);
    // Zero amount must be bit-exact transparent.
    for i in 0..256 {
        let x = 0.5 * (2.0 * PI * 100.0 * i as f64 / sr).sin();
        assert_eq!(stage.process_sample(x), x);
    }

    stage.set_params(InductorCoreParams {
        amount: 1.0,
        odd_drive: 0.02,
        even_drive: 0.012,
        even4_drive: 0.0,
        even_knee: 0.08,
        flux_shelf_hz: 380.0,
        flux_lf_db: 12.0,
    });

    let measure_h = |st: &mut InductorCoreStage, f0: f64| -> (f64, f64, f64) {
        st.reset();
        let n = 24_000;
        let skip = 12_000;
        let mut ys = Vec::with_capacity(n);
        for i in 0..n {
            let x = 0.5 * (2.0 * PI * f0 * i as f64 / sr).sin();
            ys.push(st.process_sample(x));
        }
        let tail = &ys[skip..];
        let h1 = goertzel_mag(tail, sr, f0);
        let h3 = 20.0 * (goertzel_mag(tail, sr, f0 * 3.0) / h1).max(1e-12).log10();
        let h5 = 20.0 * (goertzel_mag(tail, sr, f0 * 5.0) / h1).max(1e-12).log10();
        let dc = tail.iter().sum::<f64>() / tail.len() as f64;
        (h3, h5, dc)
    };

    let (h3_100, h5_100, dc_100) = measure_h(&mut stage, 100.0);
    let (h3_1k, _, dc_1k) = measure_h(&mut stage, 1000.0);
    assert!(
        h3_100 > h3_1k + 4.0,
        "expected LF-weighted H3: 100Hz={h3_100:.1} dBc vs 1kHz={h3_1k:.1} dBc"
    );
    assert!(
        h5_100 > h3_100 - 25.0 && h5_100 < h3_100,
        "expected Rayleigh H5 trail below H3: h3={h3_100:.1}, h5={h5_100:.1}"
    );
    assert!(dc_100.abs() < 1e-3 && dc_1k.abs() < 1e-3);

    // Quartic even-order term should raise H4 cleanly without creating DC drift.
    let measure_h4 = |st: &mut InductorCoreStage, even4_drive: f64| -> f64 {
        st.set_params(InductorCoreParams {
            amount: 1.0,
            odd_drive: 0.02,
            even_drive: 0.012,
            even4_drive,
            even_knee: 0.08,
            flux_shelf_hz: 380.0,
            flux_lf_db: 12.0,
        });
        st.reset();
        let n = 24_000;
        let skip = 12_000;
        let mut ys = Vec::with_capacity(n);
        for i in 0..n {
            let x = 0.5 * (2.0 * PI * 1000.0 * i as f64 / sr).sin();
            ys.push(st.process_sample(x));
        }
        let tail = &ys[skip..];
        let h1 = goertzel_mag(tail, sr, 1000.0);
        20.0 * (goertzel_mag(tail, sr, 4000.0) / h1).max(1e-12).log10()
    };
    let h4_base = measure_h4(&mut stage, 0.0);
    let h4_raised = measure_h4(&mut stage, 0.01);
    assert!(
        h4_raised > h4_base + 10.0,
        "expected quartic term to raise H4: base={h4_base:.1} dBc vs raised={h4_raised:.1} dBc"
    );
}

#[test]
fn harmonic_core_unity_slope_bounded_and_independent_orders() {
    let h_zero = HarmonicCoeffs::ZERO;
    let eps = 1e-6;
    let slope = (shape_h2345(eps, h_zero) - shape_h2345(-eps, h_zero)) / (2.0 * eps);
    assert!((slope - 1.0).abs() < 1e-6, "slope={slope}");

    let h_big = HarmonicCoeffs { k_tanh: 1.5, c2: 0.25, c3: 0.25, c4: 0.25, c5: 0.25 };
    let yp = shape_h2345(16.0, h_big);
    let yn = shape_h2345(-16.0, h_big);
    assert!(yp.is_finite() && yp.abs() <= 12.0);
    assert!(yn.is_finite() && yn.abs() <= 12.0);

    let sr = 48_000.0;
    let n = 4800;
    let measure = |h: HarmonicCoeffs, order: usize| -> f64 {
        let mut ys = Vec::with_capacity(n);
        for i in 0..n {
            let x = 0.5 * (2.0 * PI * 1000.0 * i as f64 / sr).sin();
            ys.push(shape_h2345(x, h));
        }
        let h1 = goertzel_mag(&ys, sr, 1000.0);
        let hk = goertzel_mag(&ys, sr, 1000.0 * order as f64);
        20.0 * (hk / h1).max(1e-12).log10()
    };
    assert!(measure(HarmonicCoeffs { c2: 0.02, ..h_zero }, 2) > measure(h_zero, 2) + 40.0);
    assert!(measure(HarmonicCoeffs { c3: 0.02, ..h_zero }, 3) > measure(h_zero, 3) + 40.0);
    assert!(measure(HarmonicCoeffs { c4: 0.02, ..h_zero }, 4) > measure(h_zero, 4) + 40.0);
    assert!(measure(HarmonicCoeffs { c5: 0.02, ..h_zero }, 5) > measure(h_zero, 5) + 40.0);
}

#[test]
fn cascade_passive_lowpass_4th_resonant_and_nyquist_safe() {
    let sr = 48_000.0;
    let mut lp = CascadeFilter::bypass();
    lp.set_passive_lowpass_4th(sr, Some(12_000.0), 0.95, 1.4, 1.05, 1.2, -0.8);
    let mut max_abs = 0.0_f64;
    for i in 0..2048 {
        let x = (2.0 * PI * 10_000.0 * i as f64 / sr).sin();
        let y = lp.process_sample(x);
        assert!(y.is_finite());
        max_abs = max_abs.max(y.abs());
    }
    assert!(max_abs > 0.5 && max_abs < 5.0, "max_abs={max_abs}");

    // Near-Nyquist disables cleanly.
    lp.set_passive_lowpass_4th(sr, Some(24_000.0), 1.0, 1.0, 1.0, 1.0, -0.8);
    assert!(!lp.is_enabled());
}

#[test]
fn oversampler_passthrough_aligns_parallel_dry_wet_mix() {
    let sr = 48_000.0;
    let freqs = [20.0, 100.0, 500.0, 1_000.0, 2_500.0, 4_500.0, 5_000.0, 5_500.0, 10_000.0, 18_000.0];
    let n = 12_288;
    let skip = 4_096;
    for freq in freqs {
        let mut wet_os = Oversampler4x::new();
        let mut dry_os = Oversampler4x::new();
        let mut xs = Vec::with_capacity(n);
        let mut ys = Vec::with_capacity(n);
        for i in 0..n {
            let x = (2.0 * PI * freq * i as f64 / sr).sin();
            let wet = wet_os.process_sample(x, |s| s);
            let dry_aligned = dry_os.passthrough(x);
            xs.push(x);
            ys.push(0.5 * dry_aligned + 0.5 * wet);
        }
        let notch_db = (rms_db(&ys[skip..]) - rms_db(&xs[skip..])).abs();
        assert!(
            notch_db < 0.05,
            "freq={freq} Hz parallel dry/wet deviation={notch_db:.5} dB"
        );
    }
}
