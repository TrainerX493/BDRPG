"""Compile the first reviewer's independent check against its own clean release."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

source = Path(__file__).resolve().with_name("diagnostic_gallery_r1.rs")
if len(sys.argv) != 2:
    raise SystemExit("Pass the folder with both galleries and the 34 capture pairs.")
if subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() != "2c6d23cca67926e9ebb7975fbc12730cc27c0a4f":
    raise SystemExit("Run in the original R1 checkout, before the presentation fields changed.")
if subprocess.check_output(["git", "status", "--porcelain"]):
    raise SystemExit("Use a clean R1 checkout.")

build = subprocess.check_output([
    "cargo", "build", "--manifest-path", "desktop/Cargo.toml", "--release",
    "--locked", "--offline", "--message-format=json",
], env=dict(os.environ, CARGO_BUILD_JOBS="2"), text=True)
externals = {"egui", "editor_model", "bdrpg", "blake3", "serde_json"}
paths = set()
libs = {}
for line in build.splitlines():
    event = json.loads(line)
    if event["reason"] != "compiler-artifact":
        continue
    for filename in event["filenames"]:
        lib = Path(filename)
        if lib.suffix not in {".rlib", ".so", ".dylib"}:
            continue
        paths.add(lib.parent)
        name = event["target"]["name"]
        if name in externals and lib.suffix == ".rlib":
            if name in libs and libs[name] != lib:
                raise SystemExit(f"More than one release artifact for {name}")
            libs[name] = lib
if libs.keys() != externals:
    raise SystemExit(f"Missing artifacts for {externals - libs.keys()}")

with tempfile.TemporaryDirectory() as tmp:
    binary = Path(tmp, "diagnostic_gallery")
    cmd = ["rustc", "--edition=2021", str(source), "-o", str(binary)]
    for dep in sorted(paths):
        cmd += ["-L", f"dependency={dep}"]
    for name, lib in sorted(libs.items()):
        cmd += ["--extern", f"{name}={lib}"]
    subprocess.run(cmd, env=dict(os.environ, ROOT=str(Path.cwd())), check=True)
    subprocess.run([binary, Path(sys.argv[1]).resolve()], check=True)
