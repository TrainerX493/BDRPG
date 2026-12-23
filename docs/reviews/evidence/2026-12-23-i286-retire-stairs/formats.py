"""formats.py BEFORE_WALK AFTER_WALK SAMPLES: which build opens which project, and what the samples hold.

SAMPLES holds folders that each side's sample generators wrote: stairs-* from before the samples lost
their stairs, before-* from master b719690, after-* from this change.
"""
import hashlib, json, subprocess, sys
from pathlib import Path

before_walk, after_walk, samples = map(Path, sys.argv[1:])


def digest(folder):
    return {f.name: hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(folder.iterdir())}


def tries(name, build, folder):
    files = digest(folder)
    done = subprocess.run([build.resolve(), "project", folder.name, "1"], cwd=samples, capture_output=True, text=True)
    said = (done.stderr or done.stdout).strip().splitlines()[0]
    assert digest(folder) == files, folder
    print(f"{name} build, {folder.name}: exit {done.returncode}, files unchanged: {said}")


def flat(records):
    """One map as the new format writes it, from either format."""
    if "spatial" not in records:
        return records
    spatial = records.pop("spatial")
    assert spatial.pop("stair_runs") == []
    del spatial["dimensions"]["tread_min_mm"]
    start = records.pop("start")
    facing = spatial.pop("start_facing", "north")
    for _, cell in records["floors"]:
        cell.setdefault("level_tenths", cell.pop("level", 0) * 10)
    spatial.setdefault("smooth_uphill", [])
    return records | spatial | {"start": start and {"floor": start, "facing": facing}}


for folder in sorted(samples.iterdir()):
    if not folder.name.startswith("after-"):
        tries("after", after_walk, folder)
    else:
        tries("before", before_walk, folder)
for folder in sorted(samples.glob("after-*")):
    maps = [json.loads((samples / f"{side}-{folder.name[6:]}" / "project.json").read_text())["maps"] for side in ("before", "after")]
    for old, new in zip(*maps, strict=True):
        assert (old["id"], old["name"]) == (new["id"], new["name"])
        old, records = flat(old["records"]), new["records"]
        assert old.keys() == records.keys()
        differ = [f"{key} {old[key]} -> {records[key]}" for key in old if old[key] != records[key]]
        print(f"{new['name']}: {'; '.join(differ) or 'same content in both formats'}")
