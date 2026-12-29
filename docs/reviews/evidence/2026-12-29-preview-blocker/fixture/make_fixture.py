"""Author scaffold: proposed synthetic #155 native fixture; no execution of editor."""
import copy
import json
from pathlib import Path
D = Path(__file__).resolve().parent
dims = dict(cell_mm=2000, wall_height_mm=3000, wall_thickness_mm=200,
            elevation_mm=250, door_width_mm=1200, door_height_mm=1799,
            step_mm=250, eye_mm=1650, body_height_mm=2100, body_width_mm=500)

def map_record(map_id, name, floors, boundaries=(), *, exterior=False, dimensions=dims):
    return dict(id=map_id, name=name, records=dict(
        dimensions=copy.deepcopy(dimensions), exterior_walls=exterior,
        allocations=dict(nodes=max(floor[0] for floor in floors),
                         boundaries=max((row[2] for row in boundaries), default=None),
                         transitions=None),
        floors=[[i, dict(x=x, z=z, level_tenths=raw)] for i,x,z,raw in floors],
        smooth_uphill=[],
        boundaries=[dict(floor=i, side=side, boundary=dict(id=bid, kind=kind))
                    for i,side,bid,kind in boundaries],
        transitions=[], start=dict(floor=8, facing="north"),
        layout=dict(subdivisions=4, last_surface_id=0, last_anchor_id=0,
                    surfaces=[], anchors=[]),
        finishes=[]), metadata=None)

# Start (8, 0,0), north authored wall 7, east low door 17, west
# overhead floor #21 at whole level 8 = raw 80 = 2000mm, body 2100mm.
# IDs deliberately not equal; south clear route, and separate sentinel
# Tile #25 for preexisting selection, held erase, copy/redo checks.
cross = [(8,0,0,0),(10,0,-1,0),(12,1,0,0),(13,-1,0,0),
         (20,0,1,0),(21,-1,0,80),(25,2,2,0)]
wall_and_door = [(8,"north",7,"wall"),(8,"east",17,"door")]
main = map_record(1,"Blockers",cross,wall_and_door)
same = map_record(2,"Same IDs",cross,wall_and_door)
generated = map_record(3,"Generated",[(8,0,0,0)],exterior=True)
missing = map_record(4,"No route",[(8,0,0,0)],exterior=False)
project = dict(format="bendy-dungeon-project",project_version=2,last_map_id=4,
               maps=[main,same,generated,missing],
               metadata={"synthetic":"i155 exact authored blocker native evidence"})
path = D/"fixture"/"project.json"
path.parent.mkdir(exist_ok=True)
path.write_text(json.dumps(project,indent=2)+"\n")
