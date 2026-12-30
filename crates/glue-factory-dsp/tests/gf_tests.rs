use glue_factory_dsp::{GlueFactoryDsp, GlueFactoryParams};
use std::f64::consts::PI;

fn sine(sr: f64, f: f64, amp: f64, n: usize) -> (Vec<f32>, Vec<f32>) {
    let l: Vec<f32> = (0..n).map(|i| (amp * (2.0 * PI * f * i as f64 / sr).sin()) as f32).collect();
    (l.clone(), l)
}
fn rms(x: &[f32]) -> f64 { (x.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / x.len() as f64).sqrt() }

#[test]
fn bypass_and_compression_and_low_sr() {
    let (dl, dr) = sine(48_000.0, 1_000.0, 0.5, 24_000);
    let (mut bl, mut br) = (dl.clone(), dr.clone());
    let mut dsp = GlueFactoryDsp::new(48_000.0);
    dsp.set_params(GlueFactoryParams { threshold_db: -12.0, ratio_idx: 2, bypass: true, ..Default::default() });
    dsp.snap_smoothers(); dsp.process_stereo(&mut bl, &mut br);
    assert!((bl[1000] - dl[1000]).abs() < 1e-6);

    let (mut cl, mut cr) = (dl.clone(), dr.clone());
    dsp.set_params(GlueFactoryParams { threshold_db: -12.0, ratio_idx: 2, attack_idx: 0, bypass: false, ..Default::default() });
    dsp.snap_smoothers(); dsp.process_stereo(&mut cl, &mut cr);
    assert!(rms(&cl[8000..]) < rms(&dl[8000..]) * 0.6);

    let (mut ll, mut lr) = sine(8_000.0, 440.0, 0.2, 1024);
    let mut dsp8 = GlueFactoryDsp::new(8_000.0);
    dsp8.set_params(GlueFactoryParams { sc_hpf: true, ..Default::default() });
    dsp8.snap_smoothers(); dsp8.process_stereo(&mut ll, &mut lr);
    assert!(ll.iter().all(|s| s.is_finite()));
}
