use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::PathBuf;

use dead_weight_dsp::{DeadWeightCalibration, DeadWeightDsp, DeadWeightParams};

fn read_wav_stereo_f32(path: &PathBuf) -> Result<(u32, Vec<f32>, Vec<f32>), String> {
    let mut r = BufReader::new(File::open(path).map_err(|e| e.to_string())?);
    let mut hdr = [0u8; 12];
    r.read_exact(&mut hdr).map_err(|e| e.to_string())?;
    let (mut sr, mut ch, mut bits, mut data) = (48_000u32, 2u16, 24u16, Vec::new());
    loop {
        let mut id = [0u8; 4];
        if r.read_exact(&mut id).is_err() { break; }
        let mut szb = [0u8; 4];
        r.read_exact(&mut szb).map_err(|e| e.to_string())?;
        let sz = u32::from_le_bytes(szb) as usize;
        let mut buf = vec![0u8; sz];
        r.read_exact(&mut buf).map_err(|e| e.to_string())?;
        if sz % 2 == 1 { let mut pad = [0u8; 1]; let _ = r.read_exact(&mut pad); }
        if &id == b"fmt " {
            ch = u16::from_le_bytes([buf[2], buf[3]]);
            sr = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]);
            bits = u16::from_le_bytes([buf[14], buf[15]]);
        } else if &id == b"data" {
            data = buf;
            break;
        }
    }
    let bps = (bits / 8) as usize;
    let frames = data.len() / (bps * ch as usize);
    let mut l = Vec::with_capacity(frames);
    let mut rr = Vec::with_capacity(frames);
    for i in 0..frames {
        let sample = |c: usize| -> f32 {
            let off = (i * ch as usize + c) * bps;
            match bits {
                16 => i16::from_le_bytes([data[off], data[off + 1]]) as f32 / 32768.0,
                24 => {
                    let v = (data[off] as i32) | ((data[off + 1] as i32) << 8) | ((data[off + 2] as i32) << 16);
                    let v = if v & 0x80_0000 != 0 { v | !0xFF_FFFF } else { v };
                    v as f32 / 8_388_608.0
                }
                32 => f32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]),
                _ => 0.0,
            }
        };
        l.push(sample(0));
        rr.push(if ch > 1 { sample(1) } else { sample(0) });
    }
    Ok((sr, l, rr))
}

fn write_wav_stereo_24(path: &PathBuf, sr: u32, l: &[f32], r: &[f32]) -> Result<(), String> {
    let n = l.len().min(r.len());
    let data_bytes = (n * 6) as u32;
    let mut w = BufWriter::new(File::create(path).map_err(|e| e.to_string())?);
    w.write_all(b"RIFF").map_err(|e| e.to_string())?;
    w.write_all(&(36 + data_bytes).to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(b"WAVEfmt ").map_err(|e| e.to_string())?;
    w.write_all(&16u32.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&1u16.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&2u16.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&sr.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&(sr * 6).to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&6u16.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&24u16.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(b"data").map_err(|e| e.to_string())?;
    w.write_all(&data_bytes.to_le_bytes()).map_err(|e| e.to_string())?;
    for i in 0..n {
        for s in [l[i], r[i]] {
            let v = (s.clamp(-1.0, 1.0) as f64 * 8_388_607.0).round().clamp(-8_388_608.0, 8_388_607.0) as i32;
            w.write_all(&[(v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8]).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let (mut inp, mut out, mut params_path, mut cal_path) = (None, None, None, None);
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--in" => { inp = Some(PathBuf::from(&args[i + 1])); i += 2; }
            "--out" => { out = Some(PathBuf::from(&args[i + 1])); i += 2; }
            "--params" => { params_path = Some(PathBuf::from(&args[i + 1])); i += 2; }
            "--calibration" => { cal_path = Some(PathBuf::from(&args[i + 1])); i += 2; }
            other => return Err(format!("unknown arg: {other}")),
        }
    }
    let (sr, mut l, mut r) = read_wav_stereo_f32(&inp.ok_or("missing --in")?)?;
    let mut dsp = DeadWeightDsp::new(sr as f64);
    if let Some(cp) = cal_path {
        let cal: DeadWeightCalibration = serde_json::from_str(&std::fs::read_to_string(cp).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        dsp.set_calibration(cal);
    }
    if let Some(pp) = params_path {
        let p: DeadWeightParams = serde_json::from_str(&std::fs::read_to_string(pp).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        dsp.set_params(p);
    }
    dsp.snap_smoothers();
    dsp.process_stereo(&mut l, &mut r);
    write_wav_stereo_24(&out.ok_or("missing --out")?, sr, &l, &r)
}
