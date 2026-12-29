use low_blow_dsp::{LowBlowDsp, LowBlowParams};
use std::f64::consts::PI;

fn sine(sr: f64, f: f64, amp: f64, n: usize) -> (Vec<f32>, Vec<f32>) {
    let l: Vec<f32> = (0..n).map(|i| (amp * (2.0 * PI * f * i as f64 / sr).sin()) as f32).collect();
    (l.clone(), l)
}
fn rms(x: &[f32]) -> f64 { (x.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / x.len() as f64).sqrt() }

#[test]
fn boost_cut_and_low_sr() {
    let run = |f: f64, p: LowBlowParams| {
        let (mut l, mut r) = sine(48_000.0, f, 0.1, 16_000);
        let mut dsp = LowBlowDsp::new(48_000.0);
        dsp.set_params(p); dsp.snap_smoothers(); dsp.process_stereo(&mut l, &mut r); rms(&l[4000..])
    };
    assert!(run(30.0, LowBlowParams { low_boost: 8.0, low_freq_idx: 2, ..Default::default() }) > run(30.0, LowBlowParams::default()) * 1.8);
    assert!(run(10_000.0, LowBlowParams { high_boost: 8.0, high_boost_freq_idx: 4, ..Default::default() }) > run(10_000.0, LowBlowParams::default()) * 1.8);
    let (mut ll, mut lr) = sine(8_000.0, 440.0, 0.1, 1024);
    let mut d8 = LowBlowDsp::new(8_000.0);
    d8.set_params(LowBlowParams { low_boost: 5.0, low_cut: 5.0, high_boost: 5.0, high_cut: 5.0, ..Default::default() });
    d8.snap_smoothers(); d8.process_stereo(&mut ll, &mut lr);
    assert!(ll.iter().all(|s| s.is_finite()));
}
