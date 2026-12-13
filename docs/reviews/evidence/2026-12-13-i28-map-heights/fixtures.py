"""Run in an unused directory. The south row samples elevations -2 to +2."""
from pathlib import Path
import hashlib
import json

levels = {"<": -2, "-": -1, "0": 0, "+": 1, ">": 2}
plan = [
    ".<<<...000..++++.",
    "<<<<<..000..+++++",
    ".<<<...000..+++++",
    "..<....000....+..",
    "..<...00000...+..",
    "..<..0000000..+..",
    "..---000.000+++..",
    "..-..0000000..>..",
    "-----.00000..>>>.",
    "-----..000..>>>>>",
    ".----..000...>>>.",
    ".................",
    "..<..-..0..+..>..",
]
cells = [(x, z, levels[c]) for z, row in enumerate(plan, -6)
         for x, c in enumerate(row, -8) if c != "."]
# Both galleries cross the hall and meet over the opening at (0, 0).
cells += [(level * i, 0, level) for level in (-1, 1) for i in range(4)]
ids = {cell: i for i, cell in enumerate(cells, 1)}
assert len(ids) == len(cells)

boundaries = []
for z in (-3, 2):
    for x in (-1, 0, 1):
        boundary = {"id": len(boundaries) + 1, "kind": "door" if x == 0 else "wall"}
        boundaries.append({"floor": ids[x, z, 0], "side": "south", "boundary": boundary})

spatial = {
    "allocations": {"nodes": len(ids), "boundaries": len(boundaries), "transitions": None},
    # Full storeys keep stacked floors clear of low-ceiling diagnostics.
    "dimensions": {"cell_mm": 2000, "wall_height_mm": 3000, "wall_thickness_mm": 200,
                   "elevation_mm": 3200, "door_width_mm": 1200, "door_height_mm": 2200,
                   "step_mm": 250, "eye_mm": 1650, "body_height_mm": 1800,
                   "body_width_mm": 500, "tread_min_mm": 150},
    "exterior_walls": True, "stair_runs": [],
    "layout": {"subdivisions": 4, "last_surface_id": 0, "last_anchor_id": 0,
               "surfaces": [], "anchors": []},
}
records = {
    "floors": [[i, {"x": x, "z": z, "level": y}] for (x, z, y), i in ids.items()],
    "boundaries": boundaries, "transitions": [], "start": ids[0, -5, 0], "spatial": spatial,
}
court = {"id": 1, "name": "Terrace Court", "cardinal_version": 2, "records": records, "metadata": None}
project = {"format": "bendy-dungeon-project", "project_version": 1, "last_map_id": 1,
           "maps": [court], "metadata": None}

out = Path("terraces/project.json")
out.parent.mkdir(mode=0o700)
with out.open("xb") as f:
    f.write((json.dumps(project, indent=2) + "\n").encode("ascii"))
print(out, hashlib.sha256(out.read_bytes()).hexdigest())
