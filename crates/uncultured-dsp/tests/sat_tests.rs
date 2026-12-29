use std::f64::consts::PI;
use uncultured_dsp::{TubeVoicing, UnculturedDsp, UnculturedParams};

fn sine(sr: f64, freq: f64, amp: f64, len: usize) -> (Vec<f32>, Vec<f32>) {
    let l: Vec<f32> = (0..len).map(|i| (amp * (2.0 * PI * freq * i as f64 / sr).sin()) as f32).collect();
    let r = l.clone();
    (l, r)
}

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / x.len() as f64).sqrt()
}

fn harm_db(sig: &[f32], sr: f64, f0: f64, order: usize) -> f64 {
    let n = sig.len();
    let goertzel = |f: f64| -> f64 {
        let (mut re, mut im) = (0.0_f64, 0.0_f64);
        for (i, &s) in sig.iter().enumerate() {
            let w = 0.5 * (1.0 - (2.0 * PI * i as f64 / n as f64).cos());
            let ph = 2.0 * PI * f * i as f64 / sr;
            re += (s as f64) * w * ph.cos();
            im -= (s as f64) * w * ph.sin();
        }
        (re * re + im * im).sqrt()
    };
    20.0 * (goertzel(f0 * order as f64).max(1e-12) / goertzel(f0).max(1e-12)).log10()
}

#[test]
fn bypass_is_bit_transparent() {
    let sr = 48_000.0;
    let (dl, dr) = sine(sr, 440.0, 0.3, 4096);
    let (mut l, mut r) = (dl.clone(), dr.clone());
    let mut dsp = UnculturedDsp::new(sr);
    dsp.set_params(UnculturedParams { drive: 9.0, overdrive: true, bypass: true, ..Default::default() });
    dsp.snap_smoothers();
    dsp.process_stereo(&mut l, &mut r);
    for i in 0..l.len() {
        assert!((l[i] - dl[i]).abs() < 1e-6);
    }
}

#[test]
fn drive_increases_thd_and_triode_favors_even_h2() {
    let sr = 48_000.0;
    let run = |v: TubeVoicing, d: f64| {
        let (mut l, mut r) = sine(sr, 1000.0, 0.25, 24_000);
        let mut dsp = UnculturedDsp::new(sr);
        dsp.set_params(UnculturedParams { voicing: v, drive: d, bias: 4.0, output: 5.0, ..Default::default() });
        dsp.snap_smoothers();
        dsp.process_stereo(&mut l, &mut r);
        (harm_db(&l[8000..], sr, 1000.0, 2), harm_db(&l[8000..], sr, 1000.0, 3))
    };
    let (lo_h2, _) = run(TubeVoicing::Smooth, 2.0);
    let (hi_h2, hi_h3) = run(TubeVoicing::Smooth, 7.5);
    assert!(hi_h2 > lo_h2 + 6.0, "hi={hi_h2} lo={lo_h2}");
    assert!(hi_h2 > hi_h3, "triode should favor even H2: h2={hi_h2} h3={hi_h3}");
}

#[test]
fn lpf_attenuates_high_frequencies() {
    let sr = 48_000.0;
    let run = |lpf: bool| {
        let (mut l, mut r) = sine(sr, 12_000.0, 0.15, 16_000);
        let mut dsp = UnculturedDsp::new(sr);
        dsp.set_params(UnculturedParams { lpf, drive: 2.0, output: 5.0, ..Default::default() });
        dsp.snap_smoothers();
        dsp.process_stereo(&mut l, &mut r);
        rms(&l[4000..])
    };
    assert!(run(true) < run(false) * 0.65);
}
