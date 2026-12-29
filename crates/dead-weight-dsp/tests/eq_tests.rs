use dead_weight_dsp::{DeadWeightDsp, DeadWeightParams};
use std::f64::consts::PI;

fn sine(sr: f64, f: f64, amp: f64, n: usize) -> (Vec<f32>, Vec<f32>) {
    let l: Vec<f32> = (0..n).map(|i| (amp * (2.0 * PI * f * i as f64 / sr).sin()) as f32).collect();
    let r = l.clone();
    (l, r)
}
fn rms(x: &[f32]) -> f64 { (x.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / x.len() as f64).sqrt() }

#[test]
fn bypass_is_bit_transparent() {
    let (dl, dr) = sine(48_000.0, 440.0, 0.25, 2048);
    let (mut l, mut r) = (dl.clone(), dr.clone());
    let mut dsp = DeadWeightDsp::new(48_000.0);
    dsp.set_params(DeadWeightParams { low_db: 12.0, high_db: 12.0, bypass: true, ..Default::default() });
    dsp.snap_smoothers();
    dsp.process_stereo(&mut l, &mut r);
    for i in 0..l.len() { assert!((l[i] - dl[i]).abs() < 1e-6); }
}

#[test]
fn low_and_high_shelves_move_gain() {
    let run = |f: f64, p: DeadWeightParams| {
        let (mut l, mut r) = sine(48_000.0, f, 0.1, 16_000);
        let mut dsp = DeadWeightDsp::new(48_000.0);
        dsp.set_params(p);
        dsp.snap_smoothers();
        dsp.process_stereo(&mut l, &mut r);
        rms(&l[4000..])
    };
    assert!(run(50.0, DeadWeightParams { low_db: 9.0, ..Default::default() }) > run(50.0, DeadWeightParams::default()) * 1.8);
    assert!(run(14_000.0, DeadWeightParams { high_db: 9.0, ..Default::default() }) > run(14_000.0, DeadWeightParams::default()) * 1.8);
}

#[test]
fn sw1_high_cut_and_sw2_low_cut_work() {
    let run = |f: f64, p: DeadWeightParams| {
        let (mut l, mut r) = sine(48_000.0, f, 0.1, 16_000);
        let mut dsp = DeadWeightDsp::new(48_000.0);
        dsp.set_params(p);
        dsp.snap_smoothers();
        dsp.process_stereo(&mut l, &mut r);
        rms(&l[4000..])
    };
    let flat_hi = run(16_000.0, DeadWeightParams::default());
    let sw1_hi = run(16_000.0, DeadWeightParams { mid_sw1: true, ..Default::default() });
    assert!(sw1_hi < flat_hi * 0.72, "sw1_hi={sw1_hi} flat_hi={flat_hi}");
    let flat_lo = run(30.0, DeadWeightParams::default());
    let sw2_lo = run(30.0, DeadWeightParams { mid_sw2: true, ..Default::default() });
    assert!(sw2_lo < flat_lo * 0.45, "sw2_lo={sw2_lo} flat_lo={flat_lo}");
}

#[test]
fn low_sample_rate_never_panics() {
    let (mut l, mut r) = sine(8_000.0, 440.0, 0.1, 1024);
    let mut dsp = DeadWeightDsp::new(8_000.0);
    dsp.set_params(DeadWeightParams { low_db: 6.0, mid_db: -4.0, high_db: 6.0, ..Default::default() });
    dsp.snap_smoothers();
    dsp.process_stereo(&mut l, &mut r);
    assert!(l.iter().all(|s| s.is_finite()));
}
