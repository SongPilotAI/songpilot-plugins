use channel_nine_dsp::{ChannelNineDsp, ChannelNineParams};
use std::f64::consts::PI;

fn sine(sr: f64, f: f64, amp: f64, n: usize) -> (Vec<f32>, Vec<f32>) {
    let l: Vec<f32> = (0..n).map(|i| (amp * (2.0 * PI * f * i as f64 / sr).sin()) as f32).collect();
    (l.clone(), l)
}
fn rms(x: &[f32]) -> f64 { (x.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / x.len() as f64).sqrt() }

#[test]
fn shelves_mid_and_low_sr() {
    let run = |f: f64, p: ChannelNineParams| {
        let (mut l, mut r) = sine(48_000.0, f, 0.1, 16_000);
        let mut dsp = ChannelNineDsp::new(48_000.0);
        dsp.set_params(p);
        dsp.snap_smoothers();
        dsp.process_stereo(&mut l, &mut r);
        rms(&l[4000..])
    };
    assert!(run(60.0, ChannelNineParams { low_db: 8.0, ..Default::default() }) > run(60.0, ChannelNineParams::default()) * 1.6);
    assert!(run(1_750.0, ChannelNineParams { mid_db: 9.0, mid_freq_idx: 5, ..Default::default() }) > run(1_750.0, ChannelNineParams::default()) * 1.6);
    assert!(run(12_000.0, ChannelNineParams { high_db: 8.0, ..Default::default() }) > run(12_000.0, ChannelNineParams::default()) * 1.6);
    let (mut ll, mut lr) = sine(8_000.0, 440.0, 0.1, 1024);
    let mut d8 = ChannelNineDsp::new(8_000.0);
    d8.set_params(ChannelNineParams { input_step: 2, low_db: 6.0, mid_db: -6.0, mid_freq_idx: 2, high_db: 6.0, ..Default::default() });
    d8.snap_smoothers();
    d8.process_stereo(&mut ll, &mut lr);
    assert!(ll.iter().all(|s| s.is_finite()));
}
