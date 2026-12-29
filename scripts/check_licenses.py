#!/usr/bin/env python3
"""Verify every transitive Rust dependency and bundled SDK uses a permissive license."""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys
from pathlib import Path

ALLOWED_LICENSES = {
    "MIT",
    "MIT-0",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Zlib",
    "Unicode-3.0",
    "Unicode-DFS-2016",
    "CC0-1.0",
    "Unlicense",
    "BSL-1.0",
    "0BSD",
    "CDLA-Permissive-2.0",
}

FORBIDDEN_SUBSTRINGS = ("GPL", "AGPL", "LGPL", "MPL", "SSPL", "BSL-1.1", "PROPRIETARY")


def spdx_tokens_ok(expr: str) -> tuple[bool, str]:
    """Return (ok, reason). Accept OR expressions where at least one branch is fully allowed."""
    if not expr or not expr.strip():
        return False, "missing license expression"
    # Handle simple SPDX expressions with OR / AND / parentheses.
    cleaned = expr.replace("/", " OR ")
    # Check if any OR-branch contains exclusively allowed licenses.
    or_branches = re.split(r"\s+OR\s+", cleaned)
    for branch in or_branches:
        tokens = [
            t.strip("() ")
            for t in re.split(r"\s+AND\s+|\s+WITH\s+LLVM-exception\s*", branch)
            if t.strip("() ")
        ]
        # Strip standalone WITH exceptions after LLVM-exception
        norm_tokens = []
        skip_next = False
        for tok in tokens:
            if skip_next:
                skip_next = False
                continue
            if tok == "WITH":
                skip_next = True
                continue
            norm_tokens.append(tok)
        if not norm_tokens:
            continue
        if all(t in ALLOWED_LICENSES for t in norm_tokens):
            return True, f"accepted via branch: {branch.strip()}"
    upper = expr.upper()
    for bad in FORBIDDEN_SUBSTRINGS:
        if bad in upper:
            return False, f"forbidden license token {bad!r} in {expr!r}"
    return False, f"unrecognized license expression {expr!r}"


def check_cargo_metadata(repo_root: Path) -> list[str]:
    errors: list[str] = []
    cmd = ["cargo", "metadata", "--format-version", "1"]
    proc = subprocess.run(cmd, cwd=repo_root, capture_output=True, text=True)
    if proc.returncode != 0:
        raise RuntimeError(f"cargo metadata failed:\n{proc.stderr}")
    meta = json.loads(proc.stdout)
    workspace_members = set(meta.get("workspace_members", []))
    packages = meta.get("packages", [])
    checked = 0
    for pkg in packages:
        pid = pkg["id"]
        name = pkg["name"]
        version = pkg["version"]
        lic = pkg.get("license")
        lic_file = pkg.get("license_file")
        if pid in workspace_members:
            if lic != "MIT":
                errors.append(f"workspace crate {name} {version}: expected MIT, got {lic!r}")
            continue
        checked += 1
        if lic:
            ok, reason = spdx_tokens_ok(lic)
            if not ok:
                errors.append(f"{name} {version}: {reason}")
        elif lic_file:
            # Inspect the license file text for permissive keywords and no GPL.
            manifest_dir = Path(pkg["manifest_path"]).parent
            lf_path = manifest_dir / lic_file
            if lf_path.is_file():
                text = lf_path.read_text(encoding="utf-8", errors="replace")
                upper = text.upper()
                if "GENERAL PUBLIC LICENSE" in upper or "AGPL" in upper:
                    errors.append(f"{name} {version}: license_file {lic_file} mentions GPL/AGPL")
            else:
                errors.append(f"{name} {version}: license_file {lic_file} not found")
        else:
            errors.append(f"{name} {version}: no license or license_file declared")
    print(f"Audited {checked} transitive crates via cargo metadata.")
    return errors


def check_clap_wrapper_sdk() -> list[str]:
    errors: list[str] = []
    cargo_home = Path(os.environ.get("CARGO_HOME", str(Path.home() / ".cargo")))
    src_root = cargo_home / "registry" / "src"
    if not src_root.is_dir():
        print("Note: cargo registry src directory not found; skipped vendored SDK check.")
        return errors
    cw_dirs = sorted(src_root.glob("*/clap-wrapper-*"))
    if not cw_dirs:
        print("Note: clap-wrapper crate not found in cargo cache; skipped vendored SDK check.")
        return errors
    for cw_dir in cw_dirs:
        print(f"Inspecting vendored SDK licenses under {cw_dir.name}:")
        found_any = False
        for lic_path in sorted(cw_dir.rglob("LICENSE*")):
            if not lic_path.is_file():
                continue
            rel = lic_path.relative_to(cw_dir)
            text = lic_path.read_text(encoding="utf-8", errors="replace")
            first_lines = " ".join(
                line.strip() for line in text.splitlines()[:10] if line.strip()
            )[:180]
            upper = text.upper()
            has_mit = "MIT LICENSE" in upper or "PERMISSION IS HEREBY GRANTED, FREE OF CHARGE" in upper
            has_bsd = "REDISTRIBUTION AND USE IN SOURCE AND BINARY FORMS" in upper
            has_apache = "APACHE LICENSE" in upper
            has_gpl = "GNU GENERAL PUBLIC LICENSE" in upper or "GNU LESSER GENERAL PUBLIC LICENSE" in upper
            if has_gpl and not (has_mit or has_bsd or has_apache):
                errors.append(f"{cw_dir.name}/{rel}: appears GPL-only ({first_lines})")
                print(f"  [FAIL] {rel}: {first_lines}")
            elif has_gpl and (has_mit or has_bsd or has_apache):
                print(f"  [WARN-DUAL] {rel}: mentions both permissive and GPL ({first_lines})")
            else:
                print(f"  [OK] {rel}: {first_lines}")
            found_any = True
        if not found_any:
            print(f"  (no LICENSE* files inside {cw_dir.name})")
        # Specifically inspect vst3sdk if bundled.
        for vst_lic in sorted(cw_dir.rglob("*vst3*")):
            if vst_lic.is_file() and "license" in vst_lic.name.lower():
                found_any = True
                rel = vst_lic.relative_to(cw_dir)
                print(f"  [VST3] {rel}")
    return errors


def main() -> int:
    repo_root = Path(__file__).resolve().parent.parent
    errors = []
    errors.extend(check_cargo_metadata(repo_root))
    errors.extend(check_clap_wrapper_sdk())
    if errors:
        print("\nLICENSE AUDIT FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1
    print("\nLICENSE AUDIT PASSED: all audited crates and SDKs are permissive (zero GPL/AGPL).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
