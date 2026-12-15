"""Link the unmodified renderer against dependencies from that checkout's exact release build."""
import json
import shutil
import subprocess
import sys
from pathlib import Path

packet, checkout, artifacts, name = map(Path, sys.argv[1:])
assert name.name in ("before", "after")
out = packet / ("bench-" + name.name)
out.mkdir(0o700)
source = checkout / "desktop/src/preview/scene.rs"
(out / "scene").mkdir()
shutil.copyfile(source, out / "scene.rs")
shutil.copyfile(source.parent / "scene/grade_walls.rs", out / "scene/grade_walls.rs")
shutil.copyfile(packet / "bench.rs", out / "main.rs")

records = [json.loads(line) for line in artifacts.read_text().splitlines()]
all_files = [Path(f) for r in records if r.get("reason") == "compiler-artifact"
             for f in r.get("filenames", ())]
paths = sorted({str(p.parent) for p in all_files if p.suffix in (".rlib", ".rmeta", ".so")})
externs = {}
for r in records:
    if r.get("reason") != "compiler-artifact":
        continue
    name = r["target"]["name"]
    if name in ("bevy_egui", "bdrpg"):
        for f in r["filenames"]:
            if f.endswith(".rlib"):
                assert name not in externs
                externs[name] = f
assert set(externs) == {"bevy_egui", "bdrpg"}, externs
cmd = ["rustc", "--edition=2021", "-O", str(out / "main.rs"), "-o", str(out / "run")]
if out.name == "bench-after":
    cmd.extend(["--cfg", "physical_wall_sampling"])
for name, path in externs.items():
    assert Path(path).is_relative_to(checkout)
    cmd.extend(["--extern", f"{name}={path}"])
for path in paths:
    cmd.extend(["-L", f"dependency={path}"])
subprocess.run(cmd, cwd=checkout, check=True)
