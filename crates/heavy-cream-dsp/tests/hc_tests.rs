use heavy_cream_dsp::{HeavyCreamDsp, HeavyCreamParams};
use std::f64::consts::PI;

fn sine(sr: f64, f: f64, amp: f64, n: usize) -> (Vec<f32>, Vec<f32>) {
    let l: Vec<f32> = (0..n).map(|i| (amp * (2.0 * PI * f * i as f64 / sr).sin()) as f32).collect();
    (l.clone(), l)
}
fn rms(x: &[f32]) -> f64 { (x.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / x.len() as f64).sqrt() }

#[test]
fn bypass_is_bit_transparent() {
    let (dl, dr) = sine(48_000.0, 440.0, 0.25, 2048);
    let (mut l, mut r) = (dl.clone(), dr.clone());
    let mut dsp = HeavyCreamDsp::new(48_000.0);
    dsp.set_params(HeavyCreamParams { low_boost: 5.0, high_boost: 5.0, threshold: 0.8, bypass: true, ..Default::default() });
    dsp.snap_smoothers();
    dsp.process_stereo(&mut l, &mut r);
    for i in 0..l.len() { assert!((l[i] - dl[i]).abs() < 1e-6); }
}

#[test]
fn eq_and_comp_move_output_level() {
    let run = |f: f64, amp: f64, p: HeavyCreamParams| {
        let (mut l, mut r) = sine(48_000.0, f, amp, 24_000);
        let mut dsp = HeavyCreamDsp::new(48_000.0);
        dsp.set_params(p);
        dsp.snap_smoothers();
        dsp.process_stereo(&mut l, &mut r);
        rms(&l[8000..])
    };
    assert!(run(60.0, 0.1, HeavyCreamParams { low_boost: 5.0, low_freq_idx: 2, ..Default::default() }) > run(60.0, 0.1, HeavyCreamParams::default()) * 1.6);
    assert!(run(16_000.0, 0.1, HeavyCreamParams { high_boost: 5.0, high_freq_idx: 2, ..Default::default() }) > run(16_000.0, 0.1, HeavyCreamParams::default()) * 1.5);
    assert!(run(1_000.0, 0.5, HeavyCreamParams { threshold: 0.8, ratio_idx: 3, attack_idx: 0, ..Default::default() }) < run(1_000.0, 0.5, HeavyCreamParams::default()) * 0.7);
}

#[test]
fn low_sample_rate_never_panics() {
    let (mut l, mut r) = sine(8_000.0, 440.0, 0.2, 1024);
    let mut dsp = HeavyCreamDsp::new(8_000.0);
    dsp.set_params(HeavyCreamParams { low_boost: 3.0, high_boost: 3.0, threshold: 0.5, sc_hpf_idx: 0, ..Default::default() });
    dsp.snap_smoothers();
    dsp.process_stereo(&mut l, &mut r);
    assert!(l.iter().all(|s| s.is_finite()));
}
