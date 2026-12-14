"""Run beside a fresh Lantern Abbey and the T17 terraces fixture."""
import hashlib
import json
from pathlib import Path


def source(name, digest):
    raw = Path(name, "project.json").read_bytes()
    if hashlib.sha256(raw).hexdigest() != digest:
        raise SystemExit(f"Expected the unmodified {name} example.")
    return json.loads(raw)


project = source("abbey", "16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe")
abbey = project["maps"][0]
court = source("terraces", "50f3aeb721a06b522d5df3f84f1bed1482f135dde9a6dac6afc87b77b8f9346b")["maps"][0]
maps = [
    abbey,
    dict(court, id=2),
    dict(court, id=3, name="Upper Walk", records=dict(court["records"], start=117)),
    dict(abbey, id=4, name="Bell Tower"),
    dict(abbey, id=5, name="Tide Hall"),
    dict(court, id=6, name="Lower Court"),
    dict(court, id=7, name="North Stairs"),
    dict(abbey, id=8, name="Gallery beyond the restored western colonnade"),
]
for name, n in [("tour", 3), ("many", 8)]:
    dest = Path(name, "project.json")
    dest.parent.mkdir(mode=0o700)
    with dest.open("xb") as f:
        data = dict(project, last_map_id=n, maps=maps[:n])
        f.write((json.dumps(data, indent=2) + "\n").encode("ascii"))
    print(dest, hashlib.sha256(dest.read_bytes()).hexdigest())
