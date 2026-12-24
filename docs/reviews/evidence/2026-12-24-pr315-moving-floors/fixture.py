"""Write the two-map project the runs use: python3 fixture.py NEW_DIR

Map 1, Hall: 5 by 3 floors at 0.20, #1 to #15 row by row. The north sides of #2, #3 and #4 have an
authored wall, door and clear gap (#1 to #3), and wall #4 is shared by #9 and #14. The Start is #13,
facing north. Map 2, Refusals: #2 and #3 are stacked at 0.20 and 0.90. #4 at 0.20 and #5 at 0.50
are neighbors, and each has a wall of its own on the side between them."""
import json, sys
from pathlib import Path

DIMENSIONS = dict(cell_mm=2000, wall_height_mm=3000, wall_thickness_mm=200, elevation_mm=250, door_width_mm=1200,
                  door_height_mm=2200, step_mm=250, eye_mm=1650, body_height_mm=1800, body_width_mm=500)


def game_map(id, name, floors, sides, start):
    return {"id": id, "name": name, "records": {
        "dimensions": DIMENSIONS, "exterior_walls": True,
        "allocations": {"nodes": len(floors), "boundaries": len(sides), "transitions": None},
        "floors": [[i, {"x": x, "z": z, "level_tenths": ticks}] for i, (x, z, ticks) in enumerate(floors, 1)],
        "smooth_uphill": [],
        "boundaries": [{"floor": floor, "side": side, "boundary": {"id": i, "kind": kind}}
                       for i, (floor, side, kind) in enumerate(sides, 1)],
        "transitions": [], "start": {"floor": start, "facing": "north"},
        "layout": {"subdivisions": 4, "last_surface_id": 0, "last_anchor_id": 0, "surfaces": [], "anchors": []}}}


hall = [(x, z, 20) for z in range(3) for x in range(5)]
sides = [(2, "north", "wall"), (3, "north", "door"), (4, "north", "opening"), (9, "south", "wall")]
refusals = [(0, 1, 20), (1, 1, 20), (1, 1, 90), (3, 1, 20), (3, 0, 50)]
out = Path(sys.argv[1])
out.mkdir()
(out / "project.json").write_text(json.dumps({
    "format": "bendy-dungeon-project", "project_version": 2, "last_map_id": 2,
    "maps": [game_map(1, "Hall", hall, sides, 13),
             game_map(2, "Refusals", refusals, [(4, "north", "wall"), (5, "south", "wall")], 1)]}, indent=1) + "\n")
