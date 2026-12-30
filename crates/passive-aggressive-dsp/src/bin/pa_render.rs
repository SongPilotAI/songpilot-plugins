//! Offline WAV renderer CLI for Passive Aggressive measurement & calibration.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use passive_aggressive_dsp::{
    named_preset, EqParams, PassiveAggressiveDsp, PassiveCalibration,
};

struct Args {
    input: PathBuf,
    output: PathBuf,
    preset: Option<String>,
    params_path: Option<PathBuf>,
    calibration_path: Option<PathBuf>,
}

fn parse_args() -> Result<Args, String> {
    let mut input = None;
    let mut output = None;
    let mut preset = None;
    let mut params_path = None;
    let mut calibration_path = None;

    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--in" => input = it.next().map(PathBuf::from),
            "--out" => output = it.next().map(PathBuf::from),
            "--preset" => preset = it.next(),
            "--params" => params_path = it.next().map(PathBuf::from),
            "--calibration" => calibration_path = it.next().map(PathBuf::from),
            "-h" | "--help" => {
                return Err(
                    "Usage: pa-render --in <in.wav> --out <out.wav> [--preset <name> | --params <json>] [--calibration <json>]"
                        .to_string(),
                );
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Args {
        input: input.ok_or("missing --in <wav>")?,
        output: output.ok_or("missing --out <wav>")?,
        preset,
        params_path,
        calibration_path,
    })
}

fn read_wav_stereo(path: &PathBuf) -> Result<(u32, Vec<f32>, Vec<f32>), String> {
    let mut reader = WavReader::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let spec = reader.spec();
    let sr = spec.sample_rate;
    let ch = spec.channels as usize;
    if ch == 0 || ch > 2 {
        return Err(format!("unsupported channel count: {ch}"));
    }

    let interleaved: Vec<f32> = match spec.sample_format {
        SampleFormat::Float => reader
            .samples::<f32>()
            .map(|s| s.map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, _>>()?,
        SampleFormat::Int => {
            let scale = (1_i64 << (spec.bits_per_sample - 1)) as f64;
            reader
                .samples::<i32>()
                .map(|s| s.map(|v| (v as f64 / scale) as f32).map_err(|e| e.to_string()))
                .collect::<Result<Vec<_>, _>>()?
        }
    };

    let frames = interleaved.len() / ch;
    let mut left = Vec::with_capacity(frames);
    let mut right = Vec::with_capacity(frames);
    for frame in interleaved.chunks_exact(ch) {
        left.push(frame[0]);
        right.push(if ch == 2 { frame[1] } else { frame[0] });
    }
    Ok((sr, left, right))
}

fn write_wav_24bit_stereo(path: &PathBuf, sr: u32, left: &[f32], right: &[f32]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
        }
    }
    let spec = WavSpec {
        channels: 2,
        sample_rate: sr,
        bits_per_sample: 24,
        sample_format: SampleFormat::Int,
    };
    let mut writer =
        WavWriter::create(path, spec).map_err(|e| format!("create {}: {e}", path.display()))?;
    let max_pos = (1_i32 << 23) - 1;
    let min_neg = -(1_i32 << 23);
    for (&l, &r) in left.iter().zip(right.iter()) {
        let li = (l.clamp(-1.0, 1.0) as f64 * max_pos as f64)
            .round()
            .clamp(min_neg as f64, max_pos as f64) as i32;
        let ri = (r.clamp(-1.0, 1.0) as f64 * max_pos as f64)
            .round()
            .clamp(min_neg as f64, max_pos as f64) as i32;
        writer.write_sample(li).map_err(|e| e.to_string())?;
        writer.write_sample(ri).map_err(|e| e.to_string())?;
    }
    writer.finalize().map_err(|e| e.to_string())
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    let (sr, mut left, mut right) = read_wav_stereo(&args.input)?;

    let params: EqParams = if let Some(params_path) = &args.params_path {
        let raw = fs::read_to_string(params_path)
            .map_err(|e| format!("read {}: {e}", params_path.display()))?;
        serde_json::from_str(&raw).map_err(|e| format!("parse params JSON: {e}"))?
    } else if let Some(preset) = &args.preset {
        named_preset(preset).ok_or_else(|| format!("unknown preset: {preset}"))?
    } else {
        EqParams::default()
    };

    let calibration: PassiveCalibration = if let Some(cal_path) = &args.calibration_path {
        let raw = fs::read_to_string(cal_path)
            .map_err(|e| format!("read {}: {e}", cal_path.display()))?;
        serde_json::from_str(&raw).map_err(|e| format!("parse calibration JSON: {e}"))?
    } else {
        PassiveCalibration::default()
    };

    let mut dsp = PassiveAggressiveDsp::new(sr as f64);
    dsp.set_calibration(calibration);
    dsp.set_params(params);
    dsp.update_coeffs();
    dsp.reset();

    const BLOCK: usize = 512;
    let total = left.len();
    let mut at = 0;
    while at < total {
        let end = (at + BLOCK).min(total);
        dsp.process_stereo(&mut left[at..end], &mut right[at..end]);
        at = end;
    }

    write_wav_24bit_stereo(&args.output, sr, &left, &right)?;
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("pa-render error: {msg}");
            ExitCode::FAILURE
        }
    }
}
