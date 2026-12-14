"""Run beside the synthetic terraces/ folder from the T17 fixture generator."""
import copy
import hashlib
import json
from pathlib import Path

source = Path("terraces/project.json").read_bytes()
if hashlib.sha256(source).hexdigest() != "50f3aeb721a06b522d5df3f84f1bed1482f135dde9a6dac6afc87b77b8f9346b":
    raise SystemExit("Generate the T17 terraces fixture in an empty folder first.")

project = json.loads(source)
court = project["maps"][0]
court.update(id=2, name="Courtyard")
gallery = copy.deepcopy(court)
gallery.update(id=1, name="Gallery")
records = gallery["records"]
records.update(
    floors=[
        [2, {"x": 6, "z": -4, "level": -2}],
        [8, {"x": 5, "z": -4, "level": 4}],
        [91, {"x": 5, "z": -4, "level": -2}],
    ],
    boundaries=[
        {"floor": 91, "side": "north", "boundary": {"id": 8, "kind": "opening"}},
        {"floor": 2, "side": "west", "boundary": {"id": 7, "kind": "door"}},
    ],
    transitions=[
        {"id": 3, "from": 2, "to": 8, "kind": "stair"},
        {"id": 5, "from": 8, "to": 2, "kind": "portal"},
    ],
    start=91,
)
records["spatial"]["allocations"].update(nodes=91, boundaries=8, transitions=5)
records["spatial"]["dimensions"]["elevation_mm"] = 500
project.update(last_map_id=2, maps=[gallery, court])

out = Path("gallery/project.json")
out.parent.mkdir(mode=0o700)
with out.open("xb") as f:
    f.write((json.dumps(project, indent=2) + "\n").encode("ascii"))
print(out, hashlib.sha256(out.read_bytes()).hexdigest())
