#!/usr/bin/env python3
"""Record one native editor tour, preserving a matched JSONL trace and its frames."""
import argparse
import json
import math
from pathlib import Path
import shlex
import shutil
import subprocess
import struct
import sys
import zlib


EDITOR = Path(__file__).resolve().parents[1] / "desktop/target/release/bdrpg-editor"


def read_take(folder):
    with (folder / "trace.jsonl").open() as handle:
        poses = [json.loads(line) for line in handle]
    if len(poses) < 2 or len(poses) != len(list(folder.glob("*.png"))):
        raise ValueError(f"{folder}: missing or extra frames")
    for i, pose in enumerate(poses):
        stem = folder / f"{i:04}"
        meta = json.loads(stem.with_suffix(".json").read_text())
        view = meta["preview_3d"]
        with stem.with_suffix(".png").open("rb") as image:
            header = image.read(24)
            checksum = zlib.crc32(header)
            for chunk in iter(lambda: image.read(65536), b""):
                checksum = zlib.crc32(chunk, checksum)
        if checksum != meta.get("png_crc32"):
            raise ValueError(f"{folder}: missing or mismatched PNG checksum at frame {i}; record again")
        if (len(header) != 24 or not header.startswith(b"\x89PNG\r\n\x1a\n") or
                list(struct.unpack(">II", header[16:])) != meta["size"] or
                pose["frame"] != i or view["sample"] != pose or
                meta["simulation_steps"] != pose["step"] or meta["seed"] != pose["seed"] or
                view["frames"] != len(poses)):
            raise ValueError(f"{folder}: frame {i} does not match the trace")
        key = (meta["visible_input_blake3"], view["script_blake3"], meta["size"], view["fps"],
               view["viewport_points"], meta["scale"], meta["theme"], meta["camera"], meta["overlays"],
               meta["elevation"], meta["seed"])
        if i == 0:
            first = key
        elif first != key:
            raise ValueError(f"{folder}: capture settings or camera viewport changed at frame {i}")
    return first, poses


def peak_motion(poses):
    eyes = [pose["camera"]["eye_m"] for pose in poses]
    return max(math.dist(a, b) for a, b in zip(eyes, eyes[1:]))


def record():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project")
    parser.add_argument("script")
    parser.add_argument("output", type=Path, help="new directory; existing paths are refused")
    parser.add_argument("--compare", type=Path, help="earlier take of the same script and map")
    args = parser.parse_args()
    if not EDITOR.is_file() or not shutil.which("ffmpeg"):
        parser.error("build the release editor and install ffmpeg first")
    out = args.output
    if args.compare:
        previous, before = read_take(args.compare)
    subprocess.run([EDITOR, args.project, "--size", "1366x768", "--scale", "1",
                    "--color-elevations", "on", "--tour", args.script, out], check=True)
    key, frames = read_take(out)
    invocation = shlex.join(["python3", *sys.argv])
    with (out / "command.txt").open("x") as command:
        print(invocation, file=command)
    subprocess.run(["ffmpeg", "-nostdin", "-n", "-loglevel", "error", "-framerate", str(key[3]),
                    "-i", "%04d.png", "-frames:v", str(len(frames)), "-an", "-c:v", "libx264",
                    "-pix_fmt", "yuv420p", "-crf", "16", "-movflags", "+faststart", "tour.mp4"],
                   cwd=out, check=True)
    print(f"{out}/tour.mp4: {len(frames)} frames at {key[3]} fps")
    if args.compare:
        if previous != key:
            raise ValueError("comparison needs the same visible input, script and capture settings")
        metric = dict(name="Peak camera travel per frame", better="lower", unit="m",
                      before=peak_motion(before), after=peak_motion(frames),
                      command=invocation)
        with (out / "metrics.json").open("x") as handle:
            json.dump(dict(title="Scripted camera travel", metrics=[metric]), handle, indent=2)
            handle.write("\n")
        print("Trace identical" if (out / "trace.jsonl").read_bytes() ==
              (args.compare / "trace.jsonl").read_bytes() else "Trace differs; compare trace.jsonl")


if __name__ == "__main__":
    try:
        record()
    except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError) as error:
        sys.exit(f"Tour: {error}")
