use blue_collar_dsp::{BlueCollarDsp, BlueCollarParams};
use std::f64::consts::PI;

fn sine(sr: f64, f: f64, amp: f64, n: usize) -> (Vec<f32>, Vec<f32>) {
    let l: Vec<f32> = (0..n).map(|i| (amp * (2.0 * PI * f * i as f64 / sr).sin()) as f32).collect();
    (l.clone(), l)
}
fn rms(x: &[f32]) -> f64 { (x.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / x.len() as f64).sqrt() }

#[test]
fn opto_compression_limit_and_low_sr() {
    let (mut l0, mut r0) = sine(48_000.0, 1_000.0, 0.25, 24_000);
    let mut d0 = BlueCollarDsp::new(48_000.0);
    d0.set_params(BlueCollarParams { gain: 40.0, peak_reduction: 0.0, limit_mode: false, ..Default::default() });
    d0.snap_smoothers();
    d0.process_stereo(&mut l0, &mut r0);

    let (mut l1, mut r1) = sine(48_000.0, 1_000.0, 0.25, 24_000);
    let mut d1 = BlueCollarDsp::new(48_000.0);
    d1.set_params(BlueCollarParams { gain: 40.0, peak_reduction: 60.0, limit_mode: false, ..Default::default() });
    d1.snap_smoothers();
    d1.process_stereo(&mut l1, &mut r1);
    assert!(rms(&l1[12_000..]) < rms(&l0[12_000..]) * 0.85, "PR should attenuate loud signal");
    assert!(d1.last_gr_db() > 1.0);

    let (mut l2, mut r2) = sine(48_000.0, 1_000.0, 0.25, 24_000);
    let mut d2 = BlueCollarDsp::new(48_000.0);
    d2.set_params(BlueCollarParams { gain: 40.0, peak_reduction: 60.0, limit_mode: true, ..Default::default() });
    d2.snap_smoothers();
    d2.process_stereo(&mut l2, &mut r2);
    assert!(rms(&l2[12_000..]) <= rms(&l1[12_000..]), "Limit mode should compress at least as firmly as Comp");

    let (mut ll, mut lr) = sine(8_000.0, 440.0, 0.15, 1024);
    let mut d8 = BlueCollarDsp::new(8_000.0);
    d8.set_params(BlueCollarParams { gain: 50.0, peak_reduction: 50.0, limit_mode: true, ..Default::default() });
    d8.snap_smoothers();
    d8.process_stereo(&mut ll, &mut lr);
    assert!(ll.iter().all(|s| s.is_finite()));
}
