use std::f64::consts::PI;

use passive_aggressive_dsp::feel::{
    band_name, format_bandwidth, format_bypass, format_filter, format_gain, format_mode,
    format_shape, format_tube_drive, format_voicing, DisplayMode,
};
use passive_aggressive_dsp::{
    named_preset, BandMode, BandParams, BandShape, EqParams, PassiveAggressiveDsp, Voicing,
};

fn measure_gain_db(params: EqParams, sr: f64, freq_hz: f64) -> f64 {
    let mut dsp = PassiveAggressiveDsp::new(sr);
    dsp.set_params(params);
    dsp.update_coeffs();
    dsp.reset();

    let n = 24_000;
    let skip = 12_000;
    let mut left = Vec::with_capacity(n);
    let mut right = Vec::with_capacity(n);
    for i in 0..n {
        let s = (0.25 * (2.0 * PI * freq_hz * i as f64 / sr).sin()) as f32;
        left.push(s);
        right.push(s);
    }
    let dry_sq: f64 = left[skip..].iter().map(|&v| (v as f64).powi(2)).sum();
    dsp.process_stereo(&mut left, &mut right);
    let wet_sq: f64 = left[skip..].iter().map(|&v| (v as f64).powi(2)).sum();
    10.0 * (wet_sq / dry_sq.max(1e-30)).max(1e-30).log10()
}

#[test]
fn flat_unity_within_005_db() {
    let flat = named_preset("flat").unwrap();
    for f in [30.0, 100.0, 1000.0, 8000.0, 16_000.0] {
        let db = measure_gain_db(flat, 48_000.0, f);
        assert!(db.abs() < 0.05, "flat @ {f} Hz = {db:.4} dB");
    }
}

#[test]
fn shelf_has_resonant_counter_dip() {
    let mut p = named_preset("flat").unwrap();
    p.bands[0] = BandParams {
        mode: BandMode::Boost,
        shape: BandShape::Shelf,
        freq_idx: 3, // 68 Hz
        gain_norm: 0.8,
        bandwidth_norm: 1.0,
    };
    let low_db = measure_gain_db(p, 48_000.0, 28.0);
    let dip_db = measure_gain_db(p, 48_000.0, 85.0);
    let bump_db = measure_gain_db(p, 48_000.0, 350.0);
    assert!(low_db > 3.0, "expected low shelf boost, got {low_db:.2} dB");
    assert!(dip_db < -0.5, "expected counter-dip near 85 Hz, got {dip_db:.2} dB");
    assert!(bump_db > 0.5, "expected secondary overshoot near 350 Hz, got {bump_db:.2} dB");
}

#[test]
fn bell_bandwidth_couples_to_max_gain() {
    let mut wide = named_preset("flat").unwrap();
    wide.bands[2] = BandParams {
        mode: BandMode::Boost,
        shape: BandShape::Bell,
        freq_idx: 6, // 2.2 kHz
        gain_norm: 1.0,
        bandwidth_norm: 0.0,
    };
    let mut narrow = wide;
    narrow.bands[2].bandwidth_norm = 1.0;

    let wide_db = measure_gain_db(wide, 48_000.0, 2200.0);
    let narrow_db = measure_gain_db(narrow, 48_000.0, 2200.0);
    assert!(
        narrow_db > wide_db + 4.0,
        "expected narrow bell louder than wide bell: narrow={narrow_db:.2} dB, wide={wide_db:.2} dB"
    );
}

#[test]
fn parallel_boost_and_cut_interact_smoothly() {
    let mut boost_only = named_preset("flat").unwrap();
    boost_only.voicing = Voicing::Standard;
    boost_only.bands[0] = BandParams {
        mode: BandMode::Boost,
        shape: BandShape::Shelf,
        freq_idx: 3, // 68 Hz
        gain_norm: 0.7,
        bandwidth_norm: 0.6,
    };
    let mut both = boost_only;
    both.bands[1] = BandParams {
        mode: BandMode::Cut,
        shape: BandShape::Bell,
        freq_idx: 2, // 180 Hz
        gain_norm: 0.6,
        bandwidth_norm: 0.6,
    };
    let b_180 = measure_gain_db(boost_only, 48_000.0, 180.0);
    let both_180 = measure_gain_db(both, 48_000.0, 180.0);
    let both_30 = measure_gain_db(both, 48_000.0, 30.0);
    assert!(both_30 > 2.0, "expected sub lift kept, got {both_30:.2} dB");
    assert!(both_180 < b_180 - 1.5, "expected cut at 180 Hz: boost={b_180:.2}, both={both_180:.2}");
}

#[test]
fn hpf_and_lpf_voicing_slopes() {
    let p = named_preset("hpf_22_lpf_12k").unwrap();
    let g25 = measure_gain_db(p, 48_000.0, 25.0);
    let g12k = measure_gain_db(p, 48_000.0, 12_000.0);
    let g18k = measure_gain_db(p, 48_000.0, 18_000.0);
    assert!(g25 < -2.5 && g25 > -4.5, "g25={g25:.2} dB");
    assert!(g12k < -2.5 && g12k > -5.5, "g12k={g12k:.2} dB");
    assert!(g18k < -17.0, "g18k={g18k:.2} dB");
}

#[test]
fn stereo_symmetry_and_no_nan_under_extremes() {
    let mut dsp = PassiveAggressiveDsp::new(48_000.0);
    let p = EqParams {
        voicing: Voicing::Standard,
        bypass: false,
        tube_drive: 1.0,
        output_trim_db: 6.0,
        hpf_idx: 5,
        lpf_idx: 1,
        bands: [BandParams {
            mode: BandMode::Boost,
            shape: BandShape::Shelf,
            freq_idx: 10,
            gain_norm: 1.0,
            bandwidth_norm: 1.0,
        }; 4],
    };
    dsp.set_params(p);
    let mut l = vec![0.5_f32; 4096];
    let mut r = l.clone();
    dsp.process_stereo(&mut l, &mut r);
    for (&lv, &rv) in l.iter().zip(r.iter()) {
        assert!(lv.is_finite() && rv.is_finite());
        assert!((lv - rv).abs() < 1e-6);
    }
}

#[test]
fn feel_and_specs_labels_match_contract() {
    assert_eq!(band_name(0, DisplayMode::Feel), "Weight");
    assert_eq!(band_name(1, DisplayMode::Feel), "Body");
    assert_eq!(band_name(2, DisplayMode::Feel), "Bite");
    assert_eq!(band_name(3, DisplayMode::Feel), "Air");
    assert_eq!(band_name(0, DisplayMode::Specs), "Low");
    assert_eq!(band_name(1, DisplayMode::Specs), "Low-Mid");
    assert_eq!(band_name(2, DisplayMode::Specs), "High-Mid");
    assert_eq!(band_name(3, DisplayMode::Specs), "High");

    assert_eq!(format_mode(0, DisplayMode::Feel), "Off");
    assert_eq!(format_mode(1, DisplayMode::Feel), "More");
    assert_eq!(format_mode(2, DisplayMode::Feel), "Less");
    assert_eq!(format_mode(0, DisplayMode::Specs), "Off");
    assert_eq!(format_mode(1, DisplayMode::Specs), "Boost");
    assert_eq!(format_mode(2, DisplayMode::Specs), "Cut");

    assert_eq!(format_shape(0, 0, 68.0, DisplayMode::Feel), "Below 68 Hz");
    assert_eq!(format_shape(0, 3, 12_000.0, DisplayMode::Feel), "Above 12 kHz");
    assert_eq!(format_shape(1, 1, 270.0, DisplayMode::Feel), "Around 270 Hz");
    assert_eq!(format_shape(0, 0, 68.0, DisplayMode::Specs), "Shelf");
    assert_eq!(format_shape(1, 1, 270.0, DisplayMode::Specs), "Bell");

    assert_eq!(format_gain(0.0, false, 11.0, DisplayMode::Feel), "Flat");
    assert_eq!(format_gain(0.2, false, 11.0, DisplayMode::Feel), "Touch");
    assert_eq!(format_gain(0.4, false, 11.0, DisplayMode::Feel), "Gentle");
    assert_eq!(format_gain(0.65, false, 11.0, DisplayMode::Feel), "Bold");
    assert_eq!(format_gain(1.0, false, 11.0, DisplayMode::Feel), "Heavy");
    assert_eq!(format_gain(0.4, true, 11.0, DisplayMode::Feel), "Trim");
    assert_eq!(format_gain(0.65, true, 11.0, DisplayMode::Feel), "Scoop");
    assert_eq!(format_gain(1.0, true, 11.0, DisplayMode::Feel), "Deep");
    assert_eq!(format_gain(0.5, false, 11.0, DisplayMode::Specs), "+5.5 dB");
    assert_eq!(format_gain(0.5, true, 11.0, DisplayMode::Specs), "-5.5 dB");

    assert_eq!(format_bandwidth(0.1, DisplayMode::Feel), "Wide");
    assert_eq!(format_bandwidth(0.35, DisplayMode::Feel), "Smooth");
    assert_eq!(format_bandwidth(0.6, DisplayMode::Feel), "Focused");
    assert_eq!(format_bandwidth(0.9, DisplayMode::Feel), "Tight");
    assert_eq!(format_bandwidth(0.5, DisplayMode::Specs), "50%");

    assert_eq!(format_tube_drive(0.0, DisplayMode::Feel), "Clean");
    assert_eq!(format_tube_drive(0.25, DisplayMode::Feel), "Warm");
    assert_eq!(format_tube_drive(0.55, DisplayMode::Feel), "Rich");
    assert_eq!(format_tube_drive(1.0, DisplayMode::Feel), "Hot");
    assert_eq!(format_tube_drive(0.0, DisplayMode::Specs), "0%");
    assert_eq!(format_tube_drive(1.0, DisplayMode::Specs), "100%");

    assert_eq!(format_bypass(false, DisplayMode::Feel), "Active");
    assert_eq!(format_bypass(true, DisplayMode::Feel), "Bypassed");
    assert_eq!(format_bypass(false, DisplayMode::Specs), "Active");
    assert_eq!(format_bypass(true, DisplayMode::Specs), "Bypassed");

    assert_eq!(format_filter(None, true, DisplayMode::Feel), "Off");
    assert_eq!(format_filter(Some(39.0), true, DisplayMode::Feel), "Cut Below 39 Hz");
    assert_eq!(format_filter(Some(18_000.0), false, DisplayMode::Feel), "Soften Above 18 kHz");
    assert_eq!(format_filter(None, true, DisplayMode::Specs), "Off");
    assert_eq!(format_filter(Some(39.0), true, DisplayMode::Specs), "39 Hz");
    assert_eq!(format_filter(Some(18_000.0), false, DisplayMode::Specs), "18 kHz");

    assert_eq!(format_voicing(0, DisplayMode::Feel), "Mastering");
    assert_eq!(format_voicing(1, DisplayMode::Feel), "Mixing");
    assert_eq!(format_voicing(0, DisplayMode::Specs), "Mastering");
    assert_eq!(format_voicing(1, DisplayMode::Specs), "Standard");
}
