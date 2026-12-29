"""Generate the original synthetic #334 evidence fixture (no external data)."""
import json
from pathlib import Path

D = Path(__file__).resolve().parent
DIMS = dict(cell_mm=2000, wall_height_mm=3250, wall_thickness_mm=200,
            elevation_mm=250, door_width_mm=1200, door_height_mm=2250,
            step_mm=250, eye_mm=1650, body_height_mm=1800, body_width_mm=500)

def map_fixture(map_id, name, floors, finishes, start, boundaries=()):
    return dict(id=map_id, name=name, records=dict(
        dimensions=DIMS, exterior_walls=False,
        allocations=dict(nodes=max(row[0] for row in floors),
                         boundaries=max((row[2] for row in boundaries), default=None), transitions=None),
        floors=[[i, dict(x=x, z=z, level_tenths=level)] for i,x,z,level in floors],
        smooth_uphill=[],
        boundaries=[dict(floor=i, side=side, boundary=dict(id=bid, kind=kind))
                    for i,side,bid,kind in boundaries],
        transitions=[], start=dict(floor=start, facing="east"),
        layout=dict(subdivisions=4, last_surface_id=0, last_anchor_id=0, surfaces=[], anchors=[]),
        finishes=[list(row) for row in sorted(finishes)]), metadata=None)

# Main open row: #11 .31 west <-- #10 .03 --> #12 .44 east. Intentionally
# both Step at start: a lower-end Ramp click on master repaints *both*.
# The remote branch #20--#21--#22 is separated by an empty row; #20 east
# Door and #10 north Wall are authored. Neither obstructs the main x walk.
main = map_fixture(1, "Fractional finishes", [
    (10,0,0,3), (11,-1,0,31), (12,1,0,44),
    (20,-1,-2,13), (21,0,-2,33), (22,1,-2,13),
], [(10,11,"step"),(10,12,"step"),(20,21,"ramp"),(21,22,"step")], 10,
   [(10,"north",1,"wall"),(20,"east",2,"door")])
# Unsupported choices all anchored at #100 (.03). East difference .71
# exceeds the ordinary .70 limit. South is a reciprocal-uniqueness ambiguity.
# West missing. North is deliberately valid so a tile-wide paint is detected.
unsupported = map_fixture(2, "Unsupported finish targets", [
    (100,0,0,3), (101,1,0,74), (102,0,1,23), (103,0,1,33), (104,0,-1,13),
], [(100,104,"step")], 100)
project = dict(format="bendy-dungeon-project", project_version=2, last_map_id=2,
               maps=[main, unsupported], metadata={"synthetic":"i334 finish-only evidence fixture"})
path=D / "fixture" / "project.json"
path.parent.mkdir(exist_ok=True)
path.write_text(json.dumps(project, indent=2) + "\n")
# Turns affect camera only; walk targets by ID. Camera shows uphill and each return.
(D / "route.json").write_text(json.dumps(dict(seed=334, steps=["left",11,10,"right","right",12,10])) + "\n")
