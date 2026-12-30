//! Headless CLI runner for all 11 pure-MIT SongPilot Audio DSP cores.
//!
//! Subcommands:
//!   catalog
//!   process --in <path> --out <path> --sr <u32> --channels <1|2>
//!           [--measure-frames <usize>] --chain <json_or_@path>
//!
//! Audio format: planar little-endian f32 ([ch0][ch1] for stereo, [ch0] for mono).

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use blue_collar_dsp::{BlueCollarDsp, BlueCollarParams};
use channel_nine_dsp::{ChannelNineDsp, ChannelNineParams};
use dead_weight_dsp::{DeadWeightDsp, DeadWeightParams};
use glue_factory_dsp::{GlueFactoryDsp, GlueFactoryParams};
use heavy_cream_dsp::{HeavyCreamDsp, HeavyCreamParams};
use low_blow_dsp::{LowBlowDsp, LowBlowParams};
use panic_attack_dsp::{CompParams, DistMode, PanicAttackDsp, RatioMode};
use passive_aggressive_dsp::{BandMode, BandParams, BandShape, EqParams, PassiveAggressiveDsp, Voicing};
use red_tape_dsp::{RedTapeDsp, TapeParams};
use serde::{Deserialize, Serialize};
use short_fuse_dsp::{ShortFuseDsp, ShortFuseParams};
use uncultured_dsp::{PresenceMode, TubeVoicing, UnculturedDsp, UnculturedParams};

const TARGET_RMS_DB: f64 = -18.0;
const BLOCK_SIZE: usize = 256;
const CAL_MAX_SECONDS: usize = 12;
const CAL_ITERS: usize = 12;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CatalogEntry {
    unit: &'static str,
    code: &'static str,
    name: &'static str,
    web_slug: &'static str,
    category: &'static str,
    modes: &'static [&'static str],
    default_mode: &'static str,
}

#[derive(Clone, Debug, Serialize)]
struct CatalogOutput {
    version: &'static str,
    plugins: Vec<CatalogEntry>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChainStep {
    unit: String,
    #[serde(default)]
    mode: Option<String>,
    amount: f64,
    #[serde(default)]
    low_db: Option<f64>,
    #[serde(default)]
    mid_db: Option<f64>,
    #[serde(default)]
    high_db: Option<f64>,
    #[serde(default = "default_mix")]
    mix: f64,
}

fn default_mix() -> f64 {
    1.0
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct StepTelemetry {
    unit: String,
    mode: String,
    amount: f64,
    mix: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    gr_db: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    target_gr_db: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    calibrated_param: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    skipped: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
struct ProcessOutput {
    applied: Vec<StepTelemetry>,
}

fn catalog_entries() -> Vec<CatalogEntry> {
    vec![
        CatalogEntry {
            unit: "passive_aggressive",
            code: "PA-4P",
            name: "Passive Aggressive",
            web_slug: "passive-aggressive",
            category: "mastering_eq",
            modes: &["mastering", "standard"],
            default_mode: "mastering",
        },
        CatalogEntry {
            unit: "panic_attack",
            code: "PK-1N",
            name: "Panic Attack",
            web_slug: "panic-attack",
            category: "compressor",
            modes: &["warm", "opto", "punch", "all_in", "nuke"],
            default_mode: "warm",
        },
        CatalogEntry {
            unit: "uncultured",
            code: "UC-2T",
            name: "Uncultured",
            web_slug: "uncultured",
            category: "saturator",
            modes: &["smooth", "crunch", "raw", "overdrive"],
            default_mode: "smooth",
        },
        CatalogEntry {
            unit: "red_tape",
            code: "RT-MB",
            name: "Red Tape",
            web_slug: "red-tape",
            category: "tape",
            modes: &["balanced", "gritty", "glossy"],
            default_mode: "balanced",
        },
        CatalogEntry {
            unit: "dead_weight",
            code: "DW-3L",
            name: "Dead Weight",
            web_slug: "dead-weight",
            category: "mastering_eq",
            modes: &["open", "low_cut", "soft_top", "band_limited"],
            default_mode: "open",
        },
        CatalogEntry {
            unit: "heavy_cream",
            code: "HC-2M",
            name: "Heavy Cream",
            web_slug: "heavy-cream",
            category: "bus_channel",
            modes: &["glue", "punch", "master"],
            default_mode: "glue",
        },
        CatalogEntry {
            unit: "glue_factory",
            code: "GF-BV",
            name: "Glue Factory",
            web_slug: "glue-factory",
            category: "bus_compressor",
            modes: &["classic", "gentle", "punch", "clamp"],
            default_mode: "classic",
        },
        CatalogEntry {
            unit: "short_fuse",
            code: "SF-FL",
            name: "Short Fuse",
            web_slug: "short-fuse",
            category: "limiter",
            modes: &["4:1", "8:1", "12:1", "20:1", "all"],
            default_mode: "4:1",
        },
        CatalogEntry {
            unit: "low_blow",
            code: "LB-PE",
            name: "Low Blow",
            web_slug: "low-blow",
            category: "program_eq",
            modes: &["sub_weight", "punch", "air"],
            default_mode: "sub_weight",
        },
        CatalogEntry {
            unit: "blue_collar",
            code: "BC-OL",
            name: "Blue Collar",
            web_slug: "blue-collar",
            category: "leveler",
            modes: &["compress", "limit"],
            default_mode: "compress",
        },
        CatalogEntry {
            unit: "channel_nine",
            code: "CN-3C",
            name: "Channel Nine",
            web_slug: "channel-nine",
            category: "console_eq",
            modes: &["warm", "line", "drive"],
            default_mode: "warm",
        },
    ]
}

fn find_entry(unit: &str) -> Result<CatalogEntry, String> {
    catalog_entries()
        .into_iter()
        .find(|e| e.unit == unit)
        .ok_or_else(|| format!("unknown plugin unit: {unit}"))
}

fn resolve_mode(entry: &CatalogEntry, requested: Option<&str>) -> Result<String, String> {
    let mode = requested.unwrap_or(entry.default_mode);
    if entry.modes.contains(&mode) {
        Ok(mode.to_string())
    } else {
        Err(format!(
            "invalid mode '{mode}' for unit '{}'; allowed: {:?}",
            entry.unit, entry.modes
        ))
    }
}

fn active_rms(left: &[f32], right: &[f32]) -> Option<f64> {
    let mut peak = 0.0f64;
    for (&l, &r) in left.iter().zip(right.iter()) {
        if !l.is_finite() || !r.is_finite() {
            continue;
        }
        let a = (l.abs() as f64).max(r.abs() as f64);
        if a > peak {
            peak = a;
        }
    }
    if !peak.is_finite() || peak < 1e-6 {
        return None;
    }
    let gate = peak * 0.01;
    let mut sum_sq = 0.0f64;
    let mut count = 0usize;
    for (&l, &r) in left.iter().zip(right.iter()) {
        if !l.is_finite() || !r.is_finite() {
            continue;
        }
        let lv = l as f64;
        let rv = r as f64;
        if lv.abs().max(rv.abs()) >= gate {
            sum_sq += 0.5 * (lv * lv + rv * rv);
            count += 1;
        }
    }
    if count == 0 {
        return None;
    }
    let rms = (sum_sq / count as f64).sqrt();
    if rms.is_finite() && rms >= 1e-7 {
        Some(rms)
    } else {
        None
    }
}

fn calibration_window(left: &[f32], right: &[f32], sr: u32) -> (Vec<f32>, Vec<f32>) {
    let n = left.len().min(right.len());
    let max_len = (sr as usize).saturating_mul(CAL_MAX_SECONDS).max(BLOCK_SIZE);
    if n <= max_len {
        return (left[..n].to_vec(), right[..n].to_vec());
    }
    // Take loudest contiguous chunks of 1 s up to max_len so dynamics calibration
    // tracks active musical passages even when a stem has long silent intros.
    let chunk = (sr as usize).max(BLOCK_SIZE);
    let num_chunks = n / chunk;
    let take = (max_len / chunk).max(1).min(num_chunks);
    let mut scored: Vec<(usize, f64)> = (0..num_chunks)
        .map(|ci| {
            let s = ci * chunk;
            let e = s + chunk;
            let mut sum_sq = 0.0f64;
            for i in s..e {
                let l = left[i] as f64;
                let r = right[i] as f64;
                sum_sq += 0.5 * (l * l + r * r);
            }
            (ci, sum_sq)
        })
        .collect();
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(take);
    scored.sort_by_key(|a| a.0);
    let mut wl = Vec::with_capacity(take * chunk);
    let mut wr = Vec::with_capacity(take * chunk);
    for (ci, _) in scored {
        let s = ci * chunk;
        let e = s + chunk;
        wl.extend_from_slice(&left[s..e]);
        wr.extend_from_slice(&right[s..e]);
    }
    (wl, wr)
}

fn measure_avg_gr<F>(wl: &[f32], wr: &[f32], mut run_block: F) -> f64
where
    F: FnMut(&mut [f32], &mut [f32]) -> f64,
{
    let n = wl.len().min(wr.len());
    if n == 0 {
        return 0.0;
    }
    let mut peak = 0.0f64;
    for i in 0..n {
        let a = (wl[i].abs() as f64).max(wr[i].abs() as f64);
        if a > peak {
            peak = a;
        }
    }
    let gate = peak * 0.01;
    let mut lbuf = vec![0.0f32; BLOCK_SIZE];
    let mut rbuf = vec![0.0f32; BLOCK_SIZE];
    let mut gr_sum = 0.0f64;
    let mut gr_count = 0usize;
    let mut pos = 0usize;
    while pos < n {
        let len = (n - pos).min(BLOCK_SIZE);
        lbuf[..len].copy_from_slice(&wl[pos..pos + len]);
        rbuf[..len].copy_from_slice(&wr[pos..pos + len]);
        let mut active = false;
        for i in 0..len {
            if (lbuf[i].abs() as f64).max(rbuf[i].abs() as f64) >= gate {
                active = true;
                break;
            }
        }
        let gr = run_block(&mut lbuf[..len], &mut rbuf[..len]);
        if active && gr.is_finite() {
            gr_sum += gr.abs();
            gr_count += 1;
        }
        pos += len;
    }
    if gr_count == 0 {
        0.0
    } else {
        gr_sum / gr_count as f64
    }
}

fn binary_search_param<F>(
    lo_init: f64,
    hi_init: f64,
    target_gr: f64,
    higher_means_more: bool,
    mut eval: F,
) -> (f64, f64)
where
    F: FnMut(f64) -> f64,
{
    let mut lo = lo_init;
    let mut hi = hi_init;
    let mut best_param = 0.5 * (lo + hi);
    let mut best_gr = 0.0;
    let mut best_err = f64::INFINITY;
    for _ in 0..CAL_ITERS {
        let mid = 0.5 * (lo + hi);
        let gr = eval(mid);
        let err = (gr - target_gr).abs();
        if err < best_err {
            best_err = err;
            best_param = mid;
            best_gr = gr;
        }
        if gr < target_gr {
            if higher_means_more {
                lo = mid;
            } else {
                hi = mid;
            }
        } else if higher_means_more {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    (best_param, best_gr)
}

fn scale_buffer(buf: &mut [f32], gain: f64) {
    let g = gain as f32;
    for s in buf.iter_mut() {
        *s *= g;
    }
}

fn sanitize_sample(s: f32) -> f32 {
    if s.is_finite() { s } else { 0.0 }
}

fn sanitize_buffer(buf: &mut [f32]) {
    for s in buf.iter_mut() {
        *s = sanitize_sample(*s);
    }
}

fn rms_match_wet(
    wet_l: &mut [f32],
    wet_r: &mut [f32],
    target_rms: f64,
    in_scale: f64,
    measure_frames: usize,
) {
    sanitize_buffer(wet_l);
    sanitize_buffer(wet_r);
    let m = measure_frames.min(wet_l.len()).min(wet_r.len());
    let gain = if let Some(out_rms) = active_rms(&wet_l[..m], &wet_r[..m]) {
        (target_rms / out_rms).clamp(0.05, 20.0) / in_scale
    } else {
        1.0 / in_scale
    };
    scale_buffer(wet_l, gain);
    scale_buffer(wet_r, gain);
}

fn blend_and_sanitize_in_place(
    dst_l: &mut [f32],
    dst_r: &mut [f32],
    wet_l: &[f32],
    wet_r: &[f32],
    mix: f64,
    oversampled: bool,
) {
    let wm = mix as f32;
    let dm = (1.0 - mix) as f32;
    let n = dst_l.len().min(dst_r.len()).min(wet_l.len()).min(wet_r.len());
    let mut dry_os_l = oversampled.then(sp_dsp::Oversampler4x::new);
    let mut dry_os_r = oversampled.then(sp_dsp::Oversampler4x::new);
    for i in 0..n {
        let mut dl = sanitize_sample(dst_l[i]);
        let mut dr = sanitize_sample(dst_r[i]);
        if mix < 1.0 {
            if let (Some(ol), Some(or)) = (dry_os_l.as_mut(), dry_os_r.as_mut()) {
                dl = ol.passthrough(dl as f64) as f32;
                dr = or.passthrough(dr as f64) as f32;
            }
        }
        let wl = sanitize_sample(wet_l[i]);
        let wr = sanitize_sample(wet_r[i]);
        let l = dl * dm + wl * wm;
        let r = dr * dm + wr * wm;
        dst_l[i] = sanitize_sample(l);
        dst_r[i] = sanitize_sample(r);
    }
}

fn run_blocks<F>(
    wet_l: &mut [f32],
    wet_r: &mut [f32],
    measure_frames: usize,
    mut proc_block: F,
) -> f64
where
    F: FnMut(&mut [f32], &mut [f32]) -> Option<f64>,
{
    let n = wet_l.len().min(wet_r.len());
    let m = measure_frames.min(n);
    let mut peak = 0.0f64;
    for i in 0..m {
        let l = wet_l[i];
        let r = wet_r[i];
        if !l.is_finite() || !r.is_finite() {
            continue;
        }
        let a = (l.abs() as f64).max(r.abs() as f64);
        if a > peak {
            peak = a;
        }
    }
    let gate = peak * 0.01;
    let mut pos = 0usize;
    let mut gr_sum = 0.0f64;
    let mut gr_count = 0usize;
    while pos < n {
        let end = (pos + BLOCK_SIZE).min(n);
        let meas_end = end.min(m);
        let mut active = false;
        if peak >= 1e-6 && pos < meas_end {
            for i in pos..meas_end {
                let l = wet_l[i];
                let r = wet_r[i];
                if !l.is_finite() || !r.is_finite() {
                    continue;
                }
                if (l.abs() as f64).max(r.abs() as f64) >= gate {
                    active = true;
                    break;
                }
            }
        }
        if let Some(gr) = proc_block(&mut wet_l[pos..end], &mut wet_r[pos..end]) {
            if active && gr.is_finite() {
                gr_sum += gr.abs();
                gr_count += 1;
            }
        }
        pos = end;
    }
    if gr_count == 0 {
        0.0
    } else {
        gr_sum / gr_count as f64
    }
}

fn tone_defaults(step: &ChainStep, default_low: f64, default_mid: f64, default_high: f64) -> (f64, f64, f64) {
    let all_omitted = step.low_db.is_none() && step.mid_db.is_none() && step.high_db.is_none();
    if all_omitted {
        (
            default_low * step.amount,
            default_mid * step.amount,
            default_high * step.amount,
        )
    } else {
        (
            step.low_db.unwrap_or(0.0).clamp(-6.0, 6.0),
            step.mid_db.unwrap_or(0.0).clamp(-6.0, 6.0),
            step.high_db.unwrap_or(0.0).clamp(-6.0, 6.0),
        )
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn apply_step(
    left: &mut [f32],
    right: &mut [f32],
    sr: u32,
    measure_frames: usize,
    step: &ChainStep,
) -> Result<StepTelemetry, String> {
    if !step.amount.is_finite() || !(0.0..=1.0).contains(&step.amount) {
        return Err(format!("amount must be within 0..1, got {}", step.amount));
    }
    if !step.mix.is_finite() || !(0.0..=1.0).contains(&step.mix) {
        return Err(format!("mix must be within 0..1, got {}", step.mix));
    }
    for (label, val) in [
        ("lowDb", step.low_db),
        ("midDb", step.mid_db),
        ("highDb", step.high_db),
    ] {
        if let Some(v) = val {
            if !v.is_finite() || !(-6.0..=6.0).contains(&v) {
                return Err(format!("{label} must be within -6..6, got {v}"));
            }
        }
    }

    let entry = find_entry(&step.unit)?;
    let mode = resolve_mode(&entry, step.mode.as_deref())?;

    if step.amount <= 0.0 || step.mix <= 0.0 {
        return Ok(StepTelemetry {
            unit: step.unit.clone(),
            mode,
            amount: step.amount,
            mix: step.mix,
            gr_db: None,
            target_gr_db: None,
            calibrated_param: None,
            skipped: Some(true),
        });
    }

    let m = measure_frames.min(left.len()).min(right.len());
    let Some(in_rms) = active_rms(&left[..m], &right[..m]) else {
        return Ok(StepTelemetry {
            unit: step.unit.clone(),
            mode,
            amount: step.amount,
            mix: step.mix,
            gr_db: None,
            target_gr_db: None,
            calibrated_param: None,
            skipped: Some(true),
        });
    };

    let target_rms = 10.0f64.powf(TARGET_RMS_DB / 20.0);
    let in_scale = target_rms / in_rms;
    let mut wet_l = left.to_vec();
    let mut wet_r = right.to_vec();
    sanitize_buffer(&mut wet_l);
    sanitize_buffer(&mut wet_r);
    scale_buffer(&mut wet_l, in_scale);
    scale_buffer(&mut wet_r, in_scale);
    let sr_f = sr as f64;

    let (gr_db, target_gr_db, calibrated_param) = match step.unit.as_str() {
        "blue_collar" => {
            let limit_mode = mode == "limit";
            let target_gr = step.amount * 10.0;
            let (wl, wr) = calibration_window(&wet_l[..m], &wet_r[..m], sr);
            let (param, _) = binary_search_param(0.0, 100.0, target_gr, true, |pr| {
                let mut dsp = BlueCollarDsp::new(sr_f);
                dsp.set_params(BlueCollarParams {
                    gain: 35.0,
                    peak_reduction: pr,
                    limit_mode,
                    mix: 1.0,
                    bypass: false,
                });
                measure_avg_gr(&wl, &wr, |bl, br| {
                    dsp.process_stereo(bl, br);
                    dsp.last_gr_db()
                })
            });
            let mut dsp = BlueCollarDsp::new(sr_f);
            dsp.set_params(BlueCollarParams {
                gain: 35.0,
                peak_reduction: param,
                limit_mode,
                mix: 1.0,
                bypass: false,
            });
            let measured = run_blocks(&mut wet_l, &mut wet_r, m, |bl, br| {
                dsp.process_stereo(bl, br);
                Some(dsp.last_gr_db())
            });
            rms_match_wet(&mut wet_l, &mut wet_r, target_rms, in_scale, m);
            (Some(round2(measured)), Some(round2(target_gr)), Some(round2(param)))
        }
        "short_fuse" => {
            let (ratio_idx, attack, release) = match mode.as_str() {
                "8:1" => (2, 4.5, 6.0),
                "12:1" => (3, 5.0, 6.2),
                "20:1" => (4, 5.5, 6.5),
                "all" => (5, 6.0, 6.8),
                _ => (1, 4.0, 6.0),
            };
            let target_gr = step.amount * 12.0;
            let (wl, wr) = calibration_window(&wet_l[..m], &wet_r[..m], sr);
            let (param, _) = binary_search_param(0.0, 10.0, target_gr, true, |input| {
                let mut dsp = ShortFuseDsp::new(sr_f);
                dsp.set_params(ShortFuseParams {
                    input,
                    output: 5.0,
                    attack,
                    release,
                    ratio_idx,
                    link: true,
                    mix: 1.0,
                    bypass: false,
                });
                measure_avg_gr(&wl, &wr, |bl, br| {
                    dsp.process_stereo(bl, br);
                    dsp.last_gr_db()
                })
            });
            let mut dsp = ShortFuseDsp::new(sr_f);
            dsp.set_params(ShortFuseParams {
                input: param,
                output: 5.0,
                attack,
                release,
                ratio_idx,
                link: true,
                mix: 1.0,
                bypass: false,
            });
            let measured = run_blocks(&mut wet_l, &mut wet_r, m, |bl, br| {
                dsp.process_stereo(bl, br);
                Some(dsp.last_gr_db())
            });
            rms_match_wet(&mut wet_l, &mut wet_r, target_rms, in_scale, m);
            (Some(round2(measured)), Some(round2(target_gr)), Some(round2(param)))
        }
        "glue_factory" => {
            let (ratio_idx, attack_idx, release_idx, sc_hpf) = match mode.as_str() {
                "gentle" => (0, 5, 4, true),
                "punch" => (1, 5, 2, true),
                "clamp" => (2, 2, 1, false),
                _ => (1, 4, 4, true),
            };
            let target_gr = step.amount * 6.0;
            let (wl, wr) = calibration_window(&wet_l[..m], &wet_r[..m], sr);
            let (param, _) = binary_search_param(-15.0, 15.0, target_gr, false, |threshold_db| {
                let mut dsp = GlueFactoryDsp::new(sr_f);
                dsp.set_params(GlueFactoryParams {
                    threshold_db,
                    ratio_idx,
                    attack_idx,
                    release_idx,
                    makeup_db: 0.0,
                    sc_hpf,
                    mix: 1.0,
                    bypass: false,
                });
                measure_avg_gr(&wl, &wr, |bl, br| {
                    dsp.process_stereo(bl, br);
                    dsp.last_gr_db()
                })
            });
            let mut dsp = GlueFactoryDsp::new(sr_f);
            dsp.set_params(GlueFactoryParams {
                threshold_db: param,
                ratio_idx,
                attack_idx,
                release_idx,
                makeup_db: 0.0,
                sc_hpf,
                mix: 1.0,
                bypass: false,
            });
            let measured = run_blocks(&mut wet_l, &mut wet_r, m, |bl, br| {
                dsp.process_stereo(bl, br);
                Some(dsp.last_gr_db())
            });
            rms_match_wet(&mut wet_l, &mut wet_r, target_rms, in_scale, m);
            (Some(round2(measured)), Some(round2(target_gr)), Some(round2(param)))
        }
        "panic_attack" => {
            let (ratio, attack, release, dist_mode, all_in, det_hpf, max_gr) = match mode.as_str() {
                "opto" => (RatioMode::TenToOneOpto, 5.0, 6.0, DistMode::Clean, false, true, 12.0),
                "punch" => (RatioMode::SixToOne, 6.0, 3.0, DistMode::Dist2, false, true, 12.0),
                "all_in" => (RatioMode::TenToOneOpto, 3.5, 2.5, DistMode::Dist3, true, true, 16.0),
                "nuke" => (RatioMode::Nuke, 2.0, 2.0, DistMode::Dist3, true, true, 16.0),
                _ => (RatioMode::FourToOne, 5.0, 4.0, DistMode::Dist2, false, true, 12.0),
            };
            let target_gr = step.amount * max_gr;
            let (wl, wr) = calibration_window(&wet_l[..m], &wet_r[..m], sr);
            let (param, _) = binary_search_param(0.0, 10.0, target_gr, true, |input| {
                let mut dsp = PanicAttackDsp::new(sr_f);
                dsp.set_params(CompParams {
                    input,
                    output: 6.0,
                    attack,
                    release,
                    ratio,
                    det_hpf,
                    det_band_emph: false,
                    audio_hpf: false,
                    dist_mode,
                    all_in,
                    mix: 1.0,
                    bypass: false,
                });
                measure_avg_gr(&wl, &wr, |bl, br| {
                    dsp.process_stereo(bl, br);
                    dsp.gain_reduction_db()
                })
            });
            let mut dsp = PanicAttackDsp::new(sr_f);
            dsp.set_params(CompParams {
                input: param,
                output: 6.0,
                attack,
                release,
                ratio,
                det_hpf,
                det_band_emph: false,
                audio_hpf: false,
                dist_mode,
                all_in,
                mix: 1.0,
                bypass: false,
            });
            let measured = run_blocks(&mut wet_l, &mut wet_r, m, |bl, br| {
                dsp.process_stereo(bl, br);
                Some(dsp.gain_reduction_db())
            });
            rms_match_wet(&mut wet_l, &mut wet_r, target_rms, in_scale, m);
            (Some(round2(measured)), Some(round2(target_gr)), Some(round2(param)))
        }
        "heavy_cream" => {
            let (ratio_idx, attack_idx, release_idx, sc_hpf_idx, eq_first) = match mode.as_str() {
                "punch" => (2, 5, 2, 1, false),
                "master" => (0, 4, 4, 1, true),
                _ => (1, 4, 4, 1, false),
            };
            let low_boost = (step.low_db.unwrap_or(0.0).max(0.0) / 6.0) * 5.0;
            let high_boost = (step.high_db.unwrap_or(0.0).max(0.0) / 6.0) * 5.0;
            let target_gr = step.amount * 5.0;
            let (wl, wr) = calibration_window(&wet_l[..m], &wet_r[..m], sr);
            let (param, _) = binary_search_param(0.0, 1.0, target_gr, true, |threshold| {
                let mut dsp = HeavyCreamDsp::new(sr_f);
                dsp.set_params(HeavyCreamParams {
                    low_boost,
                    low_freq_idx: 2,
                    high_freq_idx: 2,
                    high_boost,
                    output: 5.0,
                    threshold,
                    attack_idx,
                    release_idx,
                    ratio_idx,
                    sc_hpf_idx,
                    eq_first,
                    mix: 1.0,
                    bypass: false,
                });
                measure_avg_gr(&wl, &wr, |bl, br| {
                    dsp.process_stereo(bl, br);
                    dsp.last_gr_db()
                })
            });
            let mut dsp = HeavyCreamDsp::new(sr_f);
            dsp.set_params(HeavyCreamParams {
                low_boost,
                low_freq_idx: 2,
                high_freq_idx: 2,
                high_boost,
                output: 5.0,
                threshold: param,
                attack_idx,
                release_idx,
                ratio_idx,
                sc_hpf_idx,
                eq_first,
                mix: 1.0,
                bypass: false,
            });
            let measured = run_blocks(&mut wet_l, &mut wet_r, m, |bl, br| {
                dsp.process_stereo(bl, br);
                Some(dsp.last_gr_db())
            });
            rms_match_wet(&mut wet_l, &mut wet_r, target_rms, in_scale, m);
            (Some(round2(measured)), Some(round2(target_gr)), Some(round2(param)))
        }
        "uncultured" => {
            let (voicing, overdrive) = match mode.as_str() {
                "crunch" => (TubeVoicing::Crunch, false),
                "raw" => (TubeVoicing::Raw, false),
                "overdrive" => (TubeVoicing::Crunch, true),
                _ => (TubeVoicing::Smooth, false),
            };
            let drive = (2.0 + step.amount * 6.5).clamp(0.0, 10.0);
            let bias = (5.0 - step.amount * 1.5).clamp(0.0, 10.0);
            let mut dsp = UnculturedDsp::new(sr_f);
            dsp.set_params(UnculturedParams {
                voicing,
                drive,
                bias,
                output: 4.5,
                presence: PresenceMode::Off,
                lpf: false,
                overdrive,
                mix: 1.0,
                bypass: false,
            });
            run_blocks(&mut wet_l, &mut wet_r, m, |bl, br| {
                dsp.process_stereo(bl, br);
                None
            });
            rms_match_wet(&mut wet_l, &mut wet_r, target_rms, in_scale, m);
            (None, None, Some(round2(drive)))
        }
        "red_tape" => {
            let bias_db = match mode.as_str() {
                "gritty" => -2.5,
                "glossy" => 3.0,
                _ => 0.0,
            };
            let gain_db = (-4.0 + step.amount * 18.0).clamp(-20.0, 20.0);
            let hf_db = (4.0 + step.high_db.unwrap_or(0.0) * 0.65).clamp(0.0, 8.0);
            let mut dsp = RedTapeDsp::new(sr_f);
            dsp.set_params(TapeParams {
                gain_db,
                bias_db,
                hf_db,
                output_db: 4.0,
                mix: 1.0,
                bypass: false,
            });
            run_blocks(&mut wet_l, &mut wet_r, m, |bl, br| {
                dsp.process_stereo(bl, br);
                None
            });
            rms_match_wet(&mut wet_l, &mut wet_r, target_rms, in_scale, m);
            (None, None, Some(round2(gain_db)))
        }
        "passive_aggressive" => {
            let voicing = if mode == "standard" {
                Voicing::Standard
            } else {
                Voicing::Mastering
            };
            let max_gain = voicing.max_gain_db();
            let mut dsp = PassiveAggressiveDsp::new(sr_f);
            let taper = dsp.calibration().gain_taper_exp.max(0.1);
            let y_max = (10.0_f64.powf(max_gain / 20.0) - 1.0).max(1e-6);
            let (low_db, mid_db, high_db) = tone_defaults(step, 1.5, 0.0, 1.5);
            let make_band = |db: f64, shape: BandShape, freq_idx: usize| -> BandParams {
                if db.abs() < 0.05 {
                    BandParams {
                        mode: BandMode::Off,
                        shape,
                        freq_idx,
                        gain_norm: 0.0,
                        bandwidth_norm: 0.5,
                    }
                } else {
                    // Invert the gain taper so gain_norm maps directly to the requested dB.
                    let y_target = 10.0_f64.powf(db.abs() / 20.0) - 1.0;
                    let gain_norm = (y_target / y_max).clamp(0.0, 1.0).powf(1.0 / taper);
                    BandParams {
                        mode: if db > 0.0 {
                            BandMode::Boost
                        } else {
                            BandMode::Cut
                        },
                        shape,
                        freq_idx,
                        gain_norm,
                        bandwidth_norm: 0.45,
                    }
                }
            };
            let mid_low = if mid_db < 0.0 { mid_db } else { 0.0 };
            let mid_high = if mid_db > 0.0 { mid_db } else { 0.0 };
            dsp.set_params(EqParams {
                voicing,
                bypass: false,
                tube_drive: (0.1 + step.amount * 0.35).clamp(0.0, 1.0),
                output_trim_db: 0.0,
                hpf_idx: 0,
                lpf_idx: 0,
                bands: [
                    make_band(low_db, BandShape::Shelf, 4),   // 100 Hz
                    make_band(mid_low, BandShape::Bell, 4),   // 390 Hz
                    make_band(mid_high, BandShape::Bell, 5),  // 1500 Hz
                    make_band(high_db, BandShape::Shelf, 7),  // 8200 Hz
                ],
            });
            run_blocks(&mut wet_l, &mut wet_r, m, |bl, br| {
                dsp.process_stereo(bl, br);
                None
            });
            // Preserve exact EQ dB boosts/cuts by undoing only input normalization.
            scale_buffer(&mut wet_l, 1.0 / in_scale);
            scale_buffer(&mut wet_r, 1.0 / in_scale);
            (None, None, None)
        }
        "dead_weight" => {
            let (mid_sw1, mid_sw2) = match mode.as_str() {
                "low_cut" => (false, true),
                "soft_top" => (true, false),
                "band_limited" => (true, true),
                _ => (false, false),
            };
            let (low_db, mid_db, high_db) = tone_defaults(step, 1.5, 0.0, 1.5);
            let mut dsp = DeadWeightDsp::new(sr_f);
            dsp.set_params(DeadWeightParams {
                low_db: low_db.clamp(-15.0, 15.0),
                mid_db: mid_db.clamp(-8.0, 8.0),
                mid_freq_idx: 2, // 1.5 kHz
                mid_sw1,
                mid_sw2,
                high_db: high_db.clamp(-15.0, 15.0),
                mix: 1.0,
                bypass: false,
            });
            run_blocks(&mut wet_l, &mut wet_r, m, |bl, br| {
                dsp.process_stereo(bl, br);
                None
            });
            scale_buffer(&mut wet_l, 1.0 / in_scale);
            scale_buffer(&mut wet_r, 1.0 / in_scale);
            (None, None, None)
        }
        "low_blow" => {
            let (low_freq_idx, high_boost_freq_idx) = match mode.as_str() {
                "punch" => (3, 2), // 100 Hz, 5 kHz
                "air" => (1, 5),   // 30 Hz, 12 kHz
                _ => (2, 4),       // 60 Hz, 10 kHz
            };
            let (low_db, _mid_db, high_db) = tone_defaults(step, 2.0, 0.0, 2.0);
            let low_boost = if low_db > 0.0 {
                (low_db / 6.0 * 6.0).clamp(0.0, 10.0)
            } else {
                0.0
            };
            let low_cut = if low_db < 0.0 {
                (-low_db / 6.0 * 6.0).clamp(0.0, 10.0)
            } else {
                0.0
            };
            let high_boost = if high_db > 0.0 {
                (high_db / 6.0 * 6.0).clamp(0.0, 10.0)
            } else {
                0.0
            };
            let high_cut = if high_db < 0.0 {
                (-high_db / 6.0 * 6.0).clamp(0.0, 10.0)
            } else {
                0.0
            };
            let mut dsp = LowBlowDsp::new(sr_f);
            dsp.set_params(LowBlowParams {
                low_boost,
                low_cut,
                low_freq_idx,
                bandwidth: 5.0,
                high_boost,
                high_boost_freq_idx,
                high_cut,
                high_cut_freq_idx: 3, // 10 kHz
                mix: 1.0,
                bypass: false,
            });
            run_blocks(&mut wet_l, &mut wet_r, m, |bl, br| {
                dsp.process_stereo(bl, br);
                None
            });
            scale_buffer(&mut wet_l, 1.0 / in_scale);
            scale_buffer(&mut wet_r, 1.0 / in_scale);
            (None, None, None)
        }
        "channel_nine" => {
            let input_step = match mode.as_str() {
                "line" => 0,
                "drive" => 2,
                _ => 1, // warm
            };
            let (low_db, mid_db, high_db) = tone_defaults(step, 1.0, 0.0, 1.0);
            let mid_freq_idx = if mid_db.abs() >= 0.05 { 3 } else { 0 }; // 3.5 kHz or OFF
            let mut dsp = ChannelNineDsp::new(sr_f);
            dsp.set_params(ChannelNineParams {
                input_step,
                low_db: low_db.clamp(-16.0, 16.0),
                mid_db: mid_db.clamp(-18.0, 18.0),
                mid_freq_idx,
                high_db: high_db.clamp(-16.0, 16.0),
                mix: 1.0,
                bypass: false,
            });
            run_blocks(&mut wet_l, &mut wet_r, m, |bl, br| {
                dsp.process_stereo(bl, br);
                None
            });
            scale_buffer(&mut wet_l, 1.0 / in_scale);
            scale_buffer(&mut wet_r, 1.0 / in_scale);
            (None, None, None)
        }
        other => return Err(format!("unhandled unit: {other}")),
    };

    blend_and_sanitize_in_place(
        left,
        right,
        &wet_l,
        &wet_r,
        step.mix,
        step.unit != "passive_aggressive",
    );

    Ok(StepTelemetry {
        unit: step.unit.clone(),
        mode,
        amount: step.amount,
        mix: step.mix,
        gr_db,
        target_gr_db,
        calibrated_param,
        skipped: None,
    })
}

fn read_planar_f32(path: &Path, channels: usize) -> Result<(Vec<f32>, Vec<f32>), String> {
    let bytes = fs::read(path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    if bytes.len() % 4 != 0 {
        return Err("input byte length must be a multiple of 4 (f32)".into());
    }
    let total = bytes.len() / 4;
    if total == 0 || total % channels != 0 {
        return Err("input sample count must be non-zero and divisible by channels".into());
    }
    let frames = total / channels;
    let mut left = Vec::with_capacity(frames);
    for i in 0..frames {
        let off = i * 4;
        left.push(sanitize_sample(f32::from_le_bytes([
            bytes[off],
            bytes[off + 1],
            bytes[off + 2],
            bytes[off + 3],
        ])));
    }
    let right = if channels == 2 {
        let mut r = Vec::with_capacity(frames);
        for i in 0..frames {
            let off = (frames + i) * 4;
            r.push(sanitize_sample(f32::from_le_bytes([
                bytes[off],
                bytes[off + 1],
                bytes[off + 2],
                bytes[off + 3],
            ])));
        }
        r
    } else {
        left.clone()
    };
    Ok((left, right))
}

fn write_planar_f32(path: &Path, left: &[f32], right: &[f32], channels: usize) -> Result<(), String> {
    let mut out = Vec::with_capacity(left.len() * channels * 4);
    for &s in left {
        out.extend_from_slice(&s.to_le_bytes());
    }
    if channels == 2 {
        for &s in right {
            out.extend_from_slice(&s.to_le_bytes());
        }
    }
    fs::write(path, out).map_err(|e| format!("failed to write {}: {e}", path.display()))
}

fn cmd_process(args: &[String]) -> Result<(), String> {
    let mut in_path: Option<String> = None;
    let mut out_path: Option<String> = None;
    let mut sr: Option<u32> = None;
    let mut channels: Option<usize> = None;
    let mut measure_frames: Option<usize> = None;
    let mut chain_arg: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let val = args
            .get(i + 1)
            .ok_or_else(|| format!("missing value for {flag}"))?;
        match flag {
            "--in" => in_path = Some(val.clone()),
            "--out" => out_path = Some(val.clone()),
            "--sr" => sr = Some(val.parse().map_err(|_| format!("invalid --sr: {val}"))?),
            "--channels" => {
                channels = Some(
                    val.parse()
                        .map_err(|_| format!("invalid --channels: {val}"))?,
                )
            }
            "--measure-frames" => {
                measure_frames = Some(
                    val.parse()
                        .map_err(|_| format!("invalid --measure-frames: {val}"))?,
                )
            }
            "--chain" => chain_arg = Some(val.clone()),
            other => return Err(format!("unknown flag: {other}")),
        }
        i += 2;
    }

    let in_path = in_path.ok_or("missing --in")?;
    let out_path = out_path.ok_or("missing --out")?;
    let sr = sr.ok_or("missing --sr")?;
    let channels = channels.ok_or("missing --channels")?;
    let chain_arg = chain_arg.ok_or("missing --chain")?;

    if !(8000..=192000).contains(&sr) {
        return Err(format!("--sr out of range (8000..=192000): {sr}"));
    }
    if channels != 1 && channels != 2 {
        return Err(format!("--channels must be 1 or 2, got {channels}"));
    }

    let chain_json = if let Some(path) = chain_arg.strip_prefix('@') {
        fs::read_to_string(path).map_err(|e| format!("failed to read chain file {path}: {e}"))?
    } else {
        chain_arg
    };
    let chain: Vec<ChainStep> =
        serde_json::from_str(&chain_json).map_err(|e| format!("invalid chain JSON: {e}"))?;

    let (mut left, mut right) = read_planar_f32(Path::new(&in_path), channels)?;
    let frames = left.len();
    let m = measure_frames.unwrap_or(frames).min(frames);

    let mut applied = Vec::with_capacity(chain.len());
    for step in &chain {
        applied.push(apply_step(&mut left, &mut right, sr, m, step)?);
    }

    write_planar_f32(Path::new(&out_path), &left, &right, channels)?;
    let out = ProcessOutput { applied };
    println!(
        "{}",
        serde_json::to_string(&out).map_err(|e| format!("failed to serialize output: {e}"))?
    );
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(|s| s.as_str()) else {
        eprintln!("usage: songpilot-dsp-cli <catalog|process ...>");
        return ExitCode::FAILURE;
    };

    let res = match cmd {
        "catalog" => {
            let out = CatalogOutput {
                version: env!("CARGO_PKG_VERSION"),
                plugins: catalog_entries(),
            };
            match serde_json::to_string(&out) {
                Ok(json) => {
                    println!("{json}");
                    Ok(())
                }
                Err(e) => Err(format!("failed to serialize catalog: {e}")),
            }
        }
        "process" => cmd_process(&args[1..]),
        other => Err(format!("unknown subcommand: {other}")),
    };

    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synth_music(sr: u32, seconds: f32) -> (Vec<f32>, Vec<f32>) {
        let n = (sr as f32 * seconds) as usize;
        let mut l = Vec::with_capacity(n);
        let mut r = Vec::with_capacity(n);
        for i in 0..n {
            let t = i as f64 / sr as f64;
            let env = if (t % 0.5) < 0.12 { 0.7 } else { 0.25 };
            let sig_l = env
                * (0.55 * (2.0 * std::f64::consts::PI * 90.0 * t).sin()
                    + 0.35 * (2.0 * std::f64::consts::PI * 440.0 * t).sin()
                    + 0.18 * (2.0 * std::f64::consts::PI * 4200.0 * t).sin());
            let sig_r = env
                * (0.55 * (2.0 * std::f64::consts::PI * 90.0 * t).sin()
                    + 0.35 * (2.0 * std::f64::consts::PI * 442.0 * t).sin()
                    + 0.18 * (2.0 * std::f64::consts::PI * 4200.0 * t).sin());
            l.push(sig_l as f32);
            r.push(sig_r as f32);
        }
        (l, r)
    }

    fn rms(xs: &[f32]) -> f64 {
        let sum: f64 = xs.iter().map(|&x| (x as f64) * (x as f64)).sum();
        (sum / xs.len().max(1) as f64).sqrt()
    }

    #[test]
    fn catalog_has_eleven_units_with_valid_defaults() {
        let entries = catalog_entries();
        assert_eq!(entries.len(), 11);
        for entry in &entries {
            assert!(!entry.modes.is_empty());
            assert!(entry.modes.contains(&entry.default_mode));
        }
    }

    #[test]
    fn all_eleven_units_run_cleanly_and_match_mix_zero() {
        let sr = 44100;
        let (dry_l, dry_r) = synth_music(sr, 2.0);
        for entry in catalog_entries() {
            let mut l = dry_l.clone();
            let mut r = dry_r.clone();
            let step = ChainStep {
                unit: entry.unit.to_string(),
                mode: Some(entry.default_mode.to_string()),
                amount: 0.5,
                low_db: None,
                mid_db: None,
                high_db: None,
                mix: 1.0,
            };
            let tel = apply_step(&mut l, &mut r, sr, dry_l.len(), &step).expect("apply ok");
            assert_eq!(tel.unit, entry.unit);
            assert!(l.iter().all(|s| s.is_finite()));
            assert!(r.iter().all(|s| s.is_finite()));
            assert!(rms(&l) > 0.01, "{} output collapsed", entry.unit);

            // mix=0 must preserve input exactly.
            let mut ml = dry_l.clone();
            let mut mr = dry_r.clone();
            let dry_step = ChainStep { mix: 0.0, ..step };
            let dry_tel =
                apply_step(&mut ml, &mut mr, sr, dry_l.len(), &dry_step).expect("dry ok");
            assert_eq!(dry_tel.skipped, Some(true));
            assert_eq!(ml, dry_l);
            assert_eq!(mr, dry_r);
        }
    }

    #[test]
    fn dynamics_units_converge_near_target_gr_and_preserve_rms() {
        let sr = 44100;
        let (dry_l, dry_r) = synth_music(sr, 3.0);
        let in_rms = active_rms(&dry_l, &dry_r).unwrap();
        for unit in [
            "blue_collar",
            "short_fuse",
            "glue_factory",
            "panic_attack",
            "heavy_cream",
        ] {
            let mut l = dry_l.clone();
            let mut r = dry_r.clone();
            let step = ChainStep {
                unit: unit.to_string(),
                mode: None,
                amount: 0.5,
                low_db: None,
                mid_db: None,
                high_db: None,
                mix: 1.0,
            };
            let tel = apply_step(&mut l, &mut r, sr, dry_l.len(), &step).expect("apply ok");
            let gr = tel.gr_db.expect("gr telemetry");
            let target = tel.target_gr_db.expect("target gr telemetry");
            let out_rms = active_rms(&l, &r).unwrap();
            let diff_db = 20.0 * (out_rms / in_rms).log10();
            println!("{unit}: gr={gr:.2} target={target:.2} param={:?} rms_drift={diff_db:.2}dB", tel.calibrated_param);
            assert!(
                (gr - target).abs() <= 1.25,
                "{unit}: gr={gr} target={target}"
            );
            assert!(
                diff_db.abs() < 1.0,
                "{unit}: rms drift {diff_db:.2} dB"
            );
        }
    }

    #[test]
    fn eq_units_shift_level_with_boost_vs_cut() {
        let sr = 44100;
        let (dry_l, dry_r) = synth_music(sr, 1.5);
        for unit in ["passive_aggressive", "dead_weight", "low_blow", "channel_nine"] {
            let mut bl = dry_l.clone();
            let mut br = dry_r.clone();
            let boost = ChainStep {
                unit: unit.to_string(),
                mode: None,
                amount: 0.6,
                low_db: Some(4.0),
                mid_db: Some(0.0),
                high_db: Some(4.0),
                mix: 1.0,
            };
            apply_step(&mut bl, &mut br, sr, dry_l.len(), &boost).expect("boost ok");

            let mut cl = dry_l.clone();
            let mut cr = dry_r.clone();
            let cut = ChainStep {
                low_db: Some(-4.0),
                high_db: Some(-4.0),
                ..boost
            };
            apply_step(&mut cl, &mut cr, sr, dry_l.len(), &cut).expect("cut ok");

            let boost_rms = rms(&bl);
            let cut_rms = rms(&cl);
            println!("{unit}: boost_rms={boost_rms:.4} cut_rms={cut_rms:.4} ratio={:.2}", boost_rms / cut_rms);
            assert!(
                boost_rms > cut_rms * 1.15,
                "{unit}: boost_rms={boost_rms:.4} cut_rms={cut_rms:.4}"
            );
        }
    }

    #[test]
    fn saturators_preserve_rms_and_stay_finite() {
        let sr = 44100;
        let (dry_l, dry_r) = synth_music(sr, 1.5);
        let in_rms = active_rms(&dry_l, &dry_r).unwrap();
        for unit in ["uncultured", "red_tape"] {
            let mut l = dry_l.clone();
            let mut r = dry_r.clone();
            let step = ChainStep {
                unit: unit.to_string(),
                mode: None,
                amount: 0.7,
                low_db: None,
                mid_db: None,
                high_db: Some(1.5),
                mix: 1.0,
            };
            apply_step(&mut l, &mut r, sr, dry_l.len(), &step).expect("sat ok");
            let out_rms = active_rms(&l, &r).unwrap();
            let diff_db = 20.0 * (out_rms / in_rms).log10();
            assert!(diff_db.abs() < 1.0, "{unit}: rms drift {diff_db:.2} dB");
        }
    }

    #[test]
    fn silence_passes_through_without_error() {
        let sr = 44100;
        let zeros = vec![0.0f32; 4096];
        let mut l = zeros.clone();
        let mut r = zeros.clone();
        let step = ChainStep {
            unit: "blue_collar".to_string(),
            mode: None,
            amount: 0.8,
            low_db: None,
            mid_db: None,
            high_db: None,
            mix: 1.0,
        };
        let tel = apply_step(&mut l, &mut r, sr, zeros.len(), &step).expect("silent ok");
        assert_eq!(tel.skipped, Some(true));
        assert_eq!(l, zeros);
        assert_eq!(r, zeros);
    }

    #[test]
    fn rejects_invalid_mode_and_bounds() {
        let sr = 44100;
        let (mut l, mut r) = synth_music(sr, 0.2);
        let n = l.len();
        let bad_mode = ChainStep {
            unit: "blue_collar".to_string(),
            mode: Some("bogus".to_string()),
            amount: 0.5,
            low_db: None,
            mid_db: None,
            high_db: None,
            mix: 1.0,
        };
        assert!(apply_step(&mut l, &mut r, sr, n, &bad_mode).is_err());

        let bad_amount = ChainStep {
            mode: None,
            amount: 1.5,
            ..bad_mode
        };
        assert!(apply_step(&mut l, &mut r, sr, n, &bad_amount).is_err());
    }

    #[test]
    fn dynamics_non_default_modes_and_half_mix_converge_and_preserve_rms() {
        let sr = 44100;
        let (dry_l, dry_r) = synth_music(sr, 3.0);
        let in_rms = active_rms(&dry_l, &dry_r).unwrap();
        let cases = [
            ("blue_collar", "limit", 0.5, 1.0),
            ("short_fuse", "all", 0.5, 0.5),
            ("glue_factory", "clamp", 0.5, 1.0),
            ("panic_attack", "nuke", 0.5, 0.5),
            ("heavy_cream", "punch", 0.5, 1.0),
        ];
        for (unit, mode, amount, mix) in cases {
            let mut l = dry_l.clone();
            let mut r = dry_r.clone();
            let step = ChainStep {
                unit: unit.to_string(),
                mode: Some(mode.to_string()),
                amount,
                low_db: None,
                mid_db: None,
                high_db: None,
                mix,
            };
            let tel = apply_step(&mut l, &mut r, sr, dry_l.len(), &step).expect("apply ok");
            let gr = tel.gr_db.expect("gr telemetry");
            let target = tel.target_gr_db.expect("target gr telemetry");
            let out_rms = active_rms(&l, &r).unwrap();
            let diff_db = 20.0 * (out_rms / in_rms).log10();
            println!(
                "{unit}/{mode} mix={mix}: gr={gr:.2} target={target:.2} param={:?} rms_drift={diff_db:.2}dB",
                tel.calibrated_param
            );
            assert!(
                (gr - target).abs() <= 1.25,
                "{unit}/{mode}: gr={gr} target={target}"
            );
            assert!(
                diff_db.abs() < 1.0,
                "{unit}/{mode}: rms drift {diff_db:.2} dB"
            );
        }
    }

    #[test]
    fn quiet_and_hot_stems_preserve_rms_and_stay_finite() {
        let sr = 44100;
        let (base_l, base_r) = synth_music(sr, 2.5);
        let base_rms = active_rms(&base_l, &base_r).unwrap();
        let levels = [(-60.0f64, "quiet"), (-2.0f64, "hot")];
        let cases = [
            ("panic_attack", Some("nuke"), 0.9),
            ("short_fuse", Some("all"), 0.9),
            ("blue_collar", Some("compress"), 0.6),
            ("red_tape", Some("balanced"), 0.7),
        ];
        for (target_db, label) in levels {
            let scale = 10.0f64.powf(target_db / 20.0) / base_rms;
            let mut src_l = base_l.clone();
            let mut src_r = base_r.clone();
            scale_buffer(&mut src_l, scale);
            scale_buffer(&mut src_r, scale);
            let in_rms = active_rms(&src_l, &src_r).unwrap();
            for (unit, mode, amount) in cases {
                let mut l = src_l.clone();
                let mut r = src_r.clone();
                let step = ChainStep {
                    unit: unit.to_string(),
                    mode: mode.map(str::to_string),
                    amount,
                    low_db: None,
                    mid_db: None,
                    high_db: None,
                    mix: 1.0,
                };
                let tel = apply_step(&mut l, &mut r, sr, src_l.len(), &step).expect("apply ok");
                assert!(
                    l.iter().chain(r.iter()).all(|s| s.is_finite()),
                    "{unit} ({label}): non-finite output"
                );
                let out_rms = active_rms(&l, &r).unwrap();
                let diff_db = 20.0 * (out_rms / in_rms).log10();
                println!(
                    "{unit} ({label} {target_db:.0} dBFS): gr={:?} target={:?} rms_drift={diff_db:.2}dB",
                    tel.gr_db, tel.target_gr_db
                );
                assert!(
                    diff_db.abs() < 1.0,
                    "{unit} ({label}): rms drift {diff_db:.2} dB"
                );
            }
        }
    }

    #[test]
    fn sparse_stem_gr_telemetry_ignores_silence_and_tail() {
        let sr = 44100;
        let intro = vec![0.0f32; sr as usize * 3 / 2];
        let tail = vec![0.0f32; sr as usize * 2];
        let (music_l, music_r) = synth_music(sr, 2.0);
        let measure_frames = intro.len() + music_l.len();

        let mut l = Vec::with_capacity(measure_frames + tail.len());
        l.extend_from_slice(&intro);
        l.extend_from_slice(&music_l);
        l.extend_from_slice(&tail);

        let mut r = Vec::with_capacity(measure_frames + tail.len());
        r.extend_from_slice(&intro);
        r.extend_from_slice(&music_r);
        r.extend_from_slice(&tail);

        let step = ChainStep {
            unit: "glue_factory".to_string(),
            mode: Some("classic".to_string()),
            amount: 0.6,
            low_db: None,
            mid_db: None,
            high_db: None,
            mix: 1.0,
        };
        let tel = apply_step(&mut l, &mut r, sr, measure_frames, &step).expect("sparse ok");
        let gr = tel.gr_db.expect("gr telemetry");
        let target = tel.target_gr_db.expect("target gr telemetry");
        println!("sparse glue_factory: gr={gr:.2} target={target:.2}");
        assert!(
            (gr - target).abs() <= 1.25,
            "sparse glue_factory: gr={gr} target={target}"
        );
    }

    #[test]
    fn nan_and_inf_samples_are_sanitized_and_skipped() {
        let sr = 44100;
        let (mut l, mut r) = synth_music(sr, 1.0);
        let clean_rms = active_rms(&l, &r).unwrap();
        l[10] = f32::NAN;
        r[20] = f32::INFINITY;
        l[500] = f32::NEG_INFINITY;

        let rms_with_bad = active_rms(&l, &r).expect("active_rms skips non-finite");
        let rms_err_db = (20.0 * (rms_with_bad / clean_rms).log10()).abs();
        assert!(rms_err_db < 0.1, "unexpected rms shift: {rms_err_db:.3} dB");

        let tmp = std::env::temp_dir().join(format!(
            "songpilot-dsp-cli-sanitize-{}.f32",
            std::process::id()
        ));
        write_planar_f32(&tmp, &l, &r, 2).expect("write ok");
        let (rl, rr) = read_planar_f32(&tmp, 2).expect("read ok");
        let _ = fs::remove_file(&tmp);
        assert_eq!(rl[10], 0.0);
        assert_eq!(rr[20], 0.0);
        assert_eq!(rl[500], 0.0);
        assert!(rl.iter().chain(rr.iter()).all(|s| s.is_finite()));

        let step = ChainStep {
            unit: "blue_collar".to_string(),
            mode: Some("compress".to_string()),
            amount: 0.5,
            low_db: None,
            mid_db: None,
            high_db: None,
            mix: 0.8,
        };
        let n = l.len();
        apply_step(&mut l, &mut r, sr, n, &step).expect("apply ok with non-finite input");
        assert!(l.iter().chain(r.iter()).all(|s| s.is_finite()));
        let out_rms = active_rms(&l, &r).unwrap();
        let diff_db = 20.0 * (out_rms / clean_rms).log10();
        assert!(diff_db.abs() < 1.0, "rms drift {diff_db:.2} dB");
    }

    #[test]
    fn cli_mix_half_preserves_phase_coherence_at_5khz() {
        let sr = 48_000u32;
        let n = 8_192usize;
        let dry_l: Vec<f32> = (0..n)
            .map(|i| (0.2 * (2.0 * std::f64::consts::PI * 5_000.0 * i as f64 / sr as f64).sin()) as f32)
            .collect();
        let dry_r = dry_l.clone();
        let mut l = dry_l.clone();
        let mut r = dry_r.clone();
        let step = ChainStep {
            unit: "glue_factory".to_string(),
            mode: Some("gentle".to_string()),
            amount: 0.0,
            low_db: None,
            mid_db: None,
            high_db: None,
            mix: 0.5,
        };
        apply_step(&mut l, &mut r, sr, n, &step).expect("apply ok");
        let dry_rms = active_rms(&dry_l[4_096..], &dry_r[4_096..]).unwrap();
        let mix_rms = active_rms(&l[4_096..], &r[4_096..]).unwrap();
        assert!(
            mix_rms > dry_rms * 0.85,
            "expected phase-coherent 50/50 mix at 5 kHz: mix_rms={mix_rms} dry_rms={dry_rms}"
        );
    }
}
