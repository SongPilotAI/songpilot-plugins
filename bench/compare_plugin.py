#!/usr/bin/env python3
"""Render Passive Aggressive offline and compare against a reference WAV capture."""

from __future__ import annotations

import argparse
import json
import subprocess
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

from analyze import analyze_pair, load_stereo_f64


def plot_overlay(ref_res: dict, plug_res: dict, label: str, out_png: Path) -> dict:
    freqs = np.asarray(ref_res["freq_hz"])
    ref_mag = np.asarray(ref_res["mag_db"])
    plug_mag = np.asarray(plug_res["mag_db"])
    err_all = plug_mag - ref_mag

    # Evaluate primary error over the converter-flat 25 Hz..18.5 kHz passband.
    band_mask = (freqs >= 25.0) & (freqs <= 18_500.0)
    err = err_all[band_mask]
    rmse = float(np.sqrt(np.mean(err * err)))
    max_abs = float(np.max(np.abs(err)))
    rmse_full = float(np.sqrt(np.mean(err_all * err_all)))

    h_ref = ref_res["harmonics"]["tone_1000_-6"]
    h_plug = plug_res["harmonics"]["tone_1000_-6"]
    h2_err = round(float(h_plug.get("H2_dBc", -120.0) - h_ref.get("H2_dBc", -120.0)), 2)
    h3_err = round(float(h_plug.get("H3_dBc", -120.0) - h_ref.get("H3_dBc", -120.0)), 2)

    plt.rcParams.update(
        {
            "figure.facecolor": "#110e0b",
            "axes.facecolor": "#17130f",
            "axes.edgecolor": "#352b20",
            "axes.labelcolor": "#d6c8b0",
            "xtick.color": "#a3947e",
            "ytick.color": "#a3947e",
            "text.color": "#f2e7d2",
            "grid.color": "#261f17",
            "font.family": "DejaVu Sans",
        }
    )
    fig, axes = plt.subplots(3, 1, figsize=(10.5, 9.2), dpi=150)

    ax = axes[0]
    ax.semilogx(freqs, ref_mag, color="#e5b962", lw=2.3, label="Hardware Reference")
    ax.semilogx(freqs, plug_mag, color="#e8dfd0", lw=1.9, ls="--", label="Passive Aggressive")
    ax.set_title(f"{label}: Hardware Reference vs. Passive Aggressive", fontsize=13.5, fontweight="bold", pad=12)
    ax.set_ylabel("Magnitude (dB)")
    ax.set_xlim(20, 20_000)
    y_lo, y_hi = ax.get_ylim()
    if (y_hi - y_lo) < 6.0:
        y_mid = 0.5 * (y_lo + y_hi)
        ax.set_ylim(y_mid - 3.0, y_mid + 3.0)
    ax.legend(frameon=False)
    ax.grid(True, which="both", alpha=0.75)

    ax = axes[1]
    ax.axvspan(25.0, 18_500.0, color="#261f17", alpha=0.45, label="Flat passband (25 Hz–18.5 kHz)")
    ax.axhspan(-0.5, 0.5, color="#42a872", alpha=0.14, label="±0.5 dB band")
    ax.semilogx(freqs, err_all, color="#5ec48c", lw=1.9)
    ax.axhline(0.0, color="#6d5d49", lw=1.0, ls=":")
    y_lim = max(1.5, float(np.ceil(max(max_abs, float(np.max(np.abs(err_all)))) * 1.2 * 2.0) / 2.0))
    ax.set_ylim(-y_lim, y_lim)
    ax.set_ylabel("Error (dB)")
    ax.set_xlabel("Frequency (Hz)")
    ax.set_xlim(20, 20_000)
    ax.set_title(f"Magnitude Error (25 Hz-18.5 kHz) | RMSE: {rmse:.3f} dB | Max: {max_abs:.3f} dB", fontsize=10, color="#f2e7d2")
    ax.legend(loc="upper right", frameon=False, fontsize=8, ncol=2)
    ax.grid(True, which="both", alpha=0.75)

    ax = axes[2]
    orders = ["H2", "H3", "H4", "H5"]
    x = np.arange(len(orders))
    w = 0.36
    floor_db = -130.0
    ref_vals = [h_ref.get(f"{o}_dBc", floor_db) for o in orders]
    plug_vals = [h_plug.get(f"{o}_dBc", floor_db) for o in orders]
    ref_h = [max(0.0, v - floor_db) for v in ref_vals]
    plug_h = [max(0.0, v - floor_db) for v in plug_vals]
    b_ref = ax.bar(x - w / 2, ref_h, w, bottom=floor_db, color="#e5b962", label="Hardware Reference")
    b_plug = ax.bar(x + w / 2, plug_h, w, bottom=floor_db, color="#e8dfd0", label="Passive Aggressive")
    for bar, v in zip(b_ref, ref_vals):
        if v > -124.0:
            ax.text(bar.get_x() + bar.get_width() / 2, min(v + 2.2, 2.0), f"{v:.1f}", ha="center", va="bottom", fontsize=7.5, color="#f2d68d")
    for bar, v in zip(b_plug, plug_vals):
        if v > -124.0:
            ax.text(bar.get_x() + bar.get_width() / 2, min(v + 2.2, 2.0), f"{v:.1f}", ha="center", va="bottom", fontsize=7.5, color="#f2e7d2")
    ax.set_xticks(x, orders)
    ax.set_ylim(floor_db, 18)
    ax.set_yticks([-120, -100, -80, -60, -40, -20, 0])
    ax.set_ylabel("Level (dBc)")
    ax.set_title(f"1 kHz @ -6 dBFS Harmonics (ΔH2: {h2_err:+.2f} dB | ΔH3: {h3_err:+.2f} dB)", fontsize=10, color="#f2e7d2")
    ax.legend(loc="upper right", ncol=2, frameon=False)
    ax.grid(True, axis="y", alpha=0.75)

    fig.tight_layout(h_pad=2.0)
    out_png.parent.mkdir(parents=True, exist_ok=True)
    fig.savefig(str(out_png), facecolor="#110e0b")
    plt.close(fig)

    return {
        "mag_rmse_db": round(rmse, 4),
        "mag_max_abs_db": round(max_abs, 4),
        "mag_rmse_20_20k_db": round(rmse_full, 4),
        "h2_error_db": h2_err,
        "h3_error_db": h3_err,
        "ref_thd_pct": h_ref["thd_pct"],
        "plugin_thd_pct": h_plug["thd_pct"],
        "ref_imd_db": ref_res["multitone_imd_db"],
        "plugin_imd_db": plug_res["multitone_imd_db"],
    }


def main() -> None:
    repo_root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(description="Compare Passive Aggressive against a reference WAV.")
    parser.add_argument("--dry", required=True, type=Path)
    parser.add_argument("--ref", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path, help="Output prefix (writes .json and .png)")
    parser.add_argument("--preset", default=None)
    parser.add_argument("--params", type=Path, default=None)
    parser.add_argument("--calibration", type=Path, default=None)
    parser.add_argument("--pa-render", type=Path, default=repo_root / "target" / "release" / "pa-render")
    args = parser.parse_args()

    manifest_path = args.dry.with_name("dry_reel_manifest.json")
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))

    rendered_wav = args.out.with_name(args.out.name + "_plugin.wav")
    rendered_wav.parent.mkdir(parents=True, exist_ok=True)
    cmd = [str(args.pa_render), "--in", str(args.dry), "--out", str(rendered_wav)]
    if args.params:
        cmd += ["--params", str(args.params)]
    elif args.preset:
        cmd += ["--preset", args.preset]
    if args.calibration:
        cmd += ["--calibration", str(args.calibration)]

    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise RuntimeError(f"pa-render failed:\n{proc.stderr}")

    sr_d, dry = load_stereo_f64(args.dry)
    sr_r, ref = load_stereo_f64(args.ref)
    sr_p, plug = load_stereo_f64(rendered_wav)
    if not (sr_d == sr_r == sr_p):
        raise ValueError(f"sample rate mismatch: dry={sr_d} ref={sr_r} plug={sr_p}")

    ref_res = analyze_pair(dry, ref, sr_d, manifest)
    plug_res = analyze_pair(dry, plug, sr_d, manifest)
    label = args.preset or (args.params.stem if args.params else args.ref.stem)
    summary = plot_overlay(ref_res, plug_res, label, args.out.with_suffix(".png"))

    report = {"label": label, "summary": summary, "reference": ref_res, "plugin": plug_res}
    out_json = args.out.with_suffix(".json")
    out_json.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {out_json} and {args.out.with_suffix('.png')}")
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()
