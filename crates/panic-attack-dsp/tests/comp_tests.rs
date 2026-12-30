use panic_attack_dsp::{CompParams, DistMode, PanicAttackDsp, RatioMode};
use std::f64::consts::PI;

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / x.len() as f64).sqrt()
}

fn sine(sr: f64, freq: f64, amp: f64, len: usize) -> (Vec<f32>, Vec<f32>) {
    let mut l = Vec::with_capacity(len);
    for i in 0..len {
        l.push((amp * (2.0 * PI * freq * i as f64 / sr).sin()) as f32);
    }
    let r = l.clone();
    (l, r)
}

fn harmonic_ratio_db(sig: &[f32], sr: f64, f0: f64, order: usize) -> f64 {
    let n = sig.len();
    let goertzel = |f: f64| -> f64 {
        let mut re = 0.0_f64;
        let mut im = 0.0_f64;
        for (i, &s) in sig.iter().enumerate() {
            let w = 0.5 * (1.0 - (2.0 * PI * i as f64 / n as f64).cos());
            let ph = 2.0 * PI * f * i as f64 / sr;
            re += (s as f64) * w * ph.cos();
            im -= (s as f64) * w * ph.sin();
        }
        (re * re + im * im).sqrt()
    };
    let h1 = goertzel(f0).max(1e-12);
    let hn = goertzel(f0 * order as f64).max(1e-12);
    20.0 * (hn / h1).log10()
}

#[test]
fn bypass_is_bit_transparent_and_finite() {
    let sr = 48_000.0;
    let (dry_l, dry_r) = sine(sr, 440.0, 0.35, 4096);
    let mut l = dry_l.clone();
    let mut r = dry_r.clone();
    let mut dsp = PanicAttackDsp::new(sr);
    dsp.set_params(CompParams {
        input: 9.0,
        output: 9.0,
        ratio: RatioMode::Nuke,
        bypass: true,
        ..Default::default()
    });
    dsp.snap_smoothers();
    dsp.process_stereo(&mut l, &mut r);
    for i in 0..l.len() {
        assert!(l[i].is_finite() && r[i].is_finite());
        assert!((l[i] - dry_l[i]).abs() < 1e-6);
    }
}

#[test]
fn higher_input_and_ratio_reduce_gain_monotonically() {
    let sr = 48_000.0;
    let run_gr = |input: f64, ratio: RatioMode| {
        let (mut l, mut r) = sine(sr, 1000.0, 0.25, 24_000);
        let mut dsp = PanicAttackDsp::new(sr);
        dsp.set_params(CompParams {
            input,
            output: 5.0,
            attack: 2.0,
            release: 4.0,
            ratio,
            ..Default::default()
        });
        dsp.snap_smoothers();
        dsp.process_stereo(&mut l, &mut r);
        dsp.gain_reduction_db()
    };
    let gr_low_in = run_gr(4.0, RatioMode::FourToOne);
    let gr_hi_in = run_gr(7.5, RatioMode::FourToOne);
    assert!(gr_hi_in < gr_low_in - 3.0, "hi_in={gr_hi_in} low_in={gr_low_in}");

    let gr_2 = run_gr(6.5, RatioMode::TwoToOne);
    let gr_nuke = run_gr(6.5, RatioMode::Nuke);
    assert!(gr_nuke < gr_2 - 1.5, "nuke={gr_nuke} 2:1={gr_2}");
}

#[test]
fn detector_hpf_and_band_emphasis_shape_gr() {
    let sr = 48_000.0;
    let run_gr = |freq: f64, det_hpf: bool, det_emph: bool| {
        let (mut l, mut r) = sine(sr, freq, 0.25, 24_000);
        let mut dsp = PanicAttackDsp::new(sr);
        dsp.set_params(CompParams {
            input: 6.5,
            output: 6.5,
            ratio: RatioMode::SixToOne,
            det_hpf,
            det_band_emph: det_emph,
            ..Default::default()
        });
        dsp.snap_smoothers();
        dsp.process_stereo(&mut l, &mut r);
        dsp.gain_reduction_db()
    };
    let gr_50_flat = run_gr(50.0, false, false);
    let gr_50_hp = run_gr(50.0, true, false);
    assert!(gr_50_hp > gr_50_flat + 1.5, "hp={gr_50_hp} flat={gr_50_flat}");

    let gr_6k_flat = run_gr(6000.0, false, false);
    let gr_6k_emph = run_gr(6000.0, false, true);
    assert!(gr_6k_emph < gr_6k_flat - 2.0, "emph={gr_6k_emph} flat={gr_6k_flat}");
}

#[test]
fn dist2_boosts_even_h2_and_dist3_boosts_odd_h3() {
    let sr = 48_000.0;
    let run_harm = |dist_mode: DistMode, all_in: bool| {
        let (mut l, mut r) = sine(sr, 1000.0, 0.25, 24_000);
        let mut dsp = PanicAttackDsp::new(sr);
        dsp.set_params(CompParams {
            input: 6.5,
            output: 6.5,
            ratio: RatioMode::FourToOne,
            dist_mode,
            all_in,
            ..Default::default()
        });
        dsp.snap_smoothers();
        dsp.process_stereo(&mut l, &mut r);
        let tail = &l[12_000..];
        (
            harmonic_ratio_db(tail, sr, 1000.0, 2),
            harmonic_ratio_db(tail, sr, 1000.0, 3),
        )
    };
    let (c_h2, c_h3) = run_harm(DistMode::Clean, false);
    let (d2_h2, _) = run_harm(DistMode::Dist2, false);
    let (_, d3_h3) = run_harm(DistMode::Dist3, false);
    let (_, br_h3) = run_harm(DistMode::Clean, true);

    assert!(d2_h2 > c_h2 + 6.0, "d2_h2={d2_h2} c_h2={c_h2}");
    assert!(d3_h3 > c_h3 + 4.0, "d3_h3={d3_h3} c_h3={c_h3}");
    assert!(br_h3 > c_h3 + 4.0, "br_h3={br_h3} c_h3={c_h3}");
}

#[test]
fn attack_and_release_knobs_affect_envelope_speed() {
    let sr = 48_000.0;
    let make_step = || {
        let mut l = vec![0.0_f32; 48_000];
        for i in 0..48_000 {
            let amp = if (4800..19_200).contains(&i) { 0.5 } else { 0.05 };
            l[i] = (amp * (2.0 * PI * 1000.0 * i as f64 / sr).sin()) as f32;
        }
        let r = l.clone();
        (l, r)
    };
    let run_seg = |attack: f64, release: f64| {
        let (mut l, mut r) = make_step();
        let mut dsp = PanicAttackDsp::new(sr);
        dsp.set_params(CompParams {
            input: 6.5,
            output: 6.5,
            attack,
            release,
            ratio: RatioMode::SixToOne,
            ..Default::default()
        });
        dsp.snap_smoothers();
        dsp.process_stereo(&mut l, &mut r);
        (rms(&l[4800..5280]), rms(&l[19_200..21_600]))
    };
    let (att_fast_rms, rel_fast_rms) = run_seg(0.5, 0.5);
    let (att_slow_rms, rel_slow_rms) = run_seg(9.5, 9.5);
    assert!(att_fast_rms < att_slow_rms, "fast_att={att_fast_rms} slow_att={att_slow_rms}");
    assert!(rel_fast_rms > rel_slow_rms, "fast_rel={rel_fast_rms} slow_rel={rel_slow_rms}");
}

#[test]
fn mix_half_preserves_phase_coherence_with_and_without_oversampling() {
    use panic_attack_dsp::PanicAttackCalibration;

    let sr = 48_000.0;
    for use_core_zero in [false, true] {
        let (dry_l, dry_r) = sine(sr, 5_000.0, 0.01, 8_192);
        let (mut l, mut r) = (dry_l.clone(), dry_r.clone());
        let mut dsp = PanicAttackDsp::new(sr);
        let mut cal = PanicAttackCalibration::default();
        cal.use_harmonic_core = use_core_zero;
        dsp.set_calibration(cal);
        dsp.set_params(CompParams {
            input: 5.0,
            output: 5.0,
            ratio: RatioMode::OneToOne,
            dist_mode: DistMode::Clean,
            mix: 0.5,
            ..Default::default()
        });
        dsp.snap_smoothers();
        dsp.process_stereo(&mut l, &mut r);
        let dry_rms = rms(&dry_l[4_096..]);
        let mix_rms = rms(&l[4_096..]);
        assert!(
            mix_rms > dry_rms * 0.70,
            "use_core_zero={use_core_zero}: mix_rms={mix_rms} dry_rms={dry_rms}"
        );
    }
}
