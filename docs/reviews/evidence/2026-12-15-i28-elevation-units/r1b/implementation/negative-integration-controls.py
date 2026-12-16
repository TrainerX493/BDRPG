#!/usr/bin/env python3
"""Run five elevation mutations against a clean 1fc4fc0 checkout in a disposable copy."""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import re

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("checkout", type=Path, help="clean 1fc4fc0 worktree")
parser.add_argument("scratch", type=Path, help="existing disposable directory, outside the worktree")
args = parser.parse_args()
worktree = args.checkout.resolve(strict=True)
scratch = args.scratch.resolve(strict=True)
assert scratch.is_dir() and not scratch.is_relative_to(worktree)
head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=worktree, text=True).strip()
assert head == "1fc4fc0c81da3c5b5c359b495a9655043a1a9e1b", head
assert not subprocess.check_output(["git", "status", "--porcelain=v1"], cwd=worktree)
source = scratch / "negative-src"
source.mkdir(mode=0o700)
env = os.environ.copy()
for key in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"]:
    env.pop(key, None)
env.update(CARGO_TARGET_DIR=str(scratch / "target"), CARGO_BUILD_JOBS="2",
           CARGO_NET_OFFLINE="true", CARGO_PROFILE_DEV_DEBUG="0", CARGO_TERM_COLOR="never")
pick = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "crates/editor-model/",
        "desktop/Cargo.toml", "desktop/Cargo.lock", "desktop/build.rs", "desktop/src/",
        "src/", "fixtures/"]
files = subprocess.check_output(["git", "ls-files", "-z", "--", *pick], cwd=worktree).split(b"\0")
paths = set(filter(None, map(os.fsdecode, files))) | {"desktop/src/elevation.rs"}
for relative in paths:
    path = worktree / relative
    assert path.is_file() and not path.is_symlink(), relative
    dest = source / relative
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(path, dest)

main = "desktop/src/main.rs"
scene = "desktop/src/preview/scene.rs"
checks = [
    ("display-scale", {
        "desktop/src/elevation.rs": [("TICKS_PER_UNIT: i32 = 100", "TICKS_PER_UNIT: i32 = 10")],
    }, ["paint_elevation_display_round_trips", "graded_capture_keeps_script_units"]),
    ("drop-hundredths", {
        "desktop/src/workspace/elevation.rs": [
            ("Elevation::from_tenths(sign * ticks).filter",
             "Elevation::from_tenths(sign * (ticks / 10 * 10)).filter"),
        ],
    }, ["paint_elevation_takes_exact_hundredths", "paint_elevation_keeps_legacy_levels_and_reopens"]),
    ("reinterpret-machine", {
        main: [('value("--elevation")?\n                        .parse()\n                        .map_err(|_| bad("--elevation"))?',
                'value("--elevation")?\n                        .parse::<Elevation>()\n                        .ok()\n                        .and_then(|raw| Elevation::from_tenths(raw.tenths() * 10))\n                        .ok_or_else(|| bad("--elevation"))?')],
        "desktop/src/capture.rs": [
            ("    match level.whole_level() {\n        Some(n) => json!(n),\n"
             "        None => json!(f64::from(level.tenths()) / 10.0),\n    }",
             "    json!(crate::elevation::display_elevation(level))"),
        ],
    }, ["capture_elevation_accepts_whole_levels",
        "graded_capture_keeps_script_units", "plane_camera_reports_the_upper_lintel"]),
    ("old-guide-decade", {
        scene: [("let tenths_per_meter = tenth_pitch.recip();",
                 "let tenths_per_meter = 10.0 * tenth_pitch.recip();")],
    }, ["wall_guides_count_ten_intervals"]),
    ("hide-oblique-footprint", {
        scene: [
            ("tenths_per_meter * (2. * half_change / remaining),", "0.,"),
        ],
    }, ["oblique_wall_guides_resolve_on_the_near_region", "oblique_wall_guides_use_both_screen_axes"]),
]

for label, edits, selectors in checks:
    saved = {}
    try:
        for path, replacements in edits.items():
            file = source / path
            saved[file] = file.read_text()
            text = saved[file]
            for old, new in replacements:
                assert text.count(old) == 1, (path, old, text.count(old))
                text = text.replace(old, new)
            file.write_text(text)
        result = subprocess.run(["cargo", "+1.100.1", "test", "--manifest-path", "desktop/Cargo.toml",
                                 "--locked", "--offline", "--bin", "bdrpg-editor",
                                 "--", *selectors, "--test-threads=1"], cwd=source, env=env,
                                text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        log = scratch / f"negative-{label}.log"
        log.write_text(result.stdout)
        killed = re.findall(r"^test (\S+) \.\.\. FAILED$", result.stdout, re.M)
        assert result.returncode == 101 and "test result: FAILED" in result.stdout, log.name
        assert all(any(selector in name for name in killed) for selector in selectors), (
            log.name, selectors, killed)
        print(f"KILLED {label}: {', '.join(killed)}")
    finally:
        for file, text in saved.items():
            file.write_text(text)
