"""Construct an additional synthetic view from the published specimen in a fresh directory."""
from pathlib import Path
from hashlib import sha256
import json, sys

p = Path(sys.argv[1])
project = p / "fixtures/stepped-250/project.json"
assert sha256(project.read_bytes()).hexdigest() == "22d31c771b1512c6e7b59bee54ce870605af228544cbdf787575197bf75925ca"
data = json.loads(project.read_bytes())
records = data["maps"][0]["records"]
if sys.argv[2] in ("whole","whole-range"):
    records["spatial"]["dimensions"].update(cell_mm=1600, elevation_mm=25)
    dict(records["floors"])[21].update(z=2, level_tenths=-360 if sys.argv[2] == "whole" else -36)
elif sys.argv[2] == "flank":
    records["floors"] = [[i+1, dict(x=0,z=-i,level_tenths=level)]
                         for i,level in enumerate([0,0,0,0,5,10,10,10,10,10,10])]
    records.update(boundaries=[],start=1)
    records["spatial"].update(exterior_walls=True, smooth_uphill=[4,5])
    records["spatial"]["allocations"].update(nodes=11,boundaries=0)
else:
    raise ValueError("expected whole, whole-range or flank")
Path("mid").mkdir()
for file, raw in [("mid/project.json", (json.dumps(data, indent=2) + "\n").encode()),
                  ("tour.json", (p / "tours/stepped-250.json").read_bytes())]:
    with open(file, "xb") as out:
        out.write(raw)
    Path(file).chmod(0o400)
    print(sha256(raw).hexdigest(), file)
