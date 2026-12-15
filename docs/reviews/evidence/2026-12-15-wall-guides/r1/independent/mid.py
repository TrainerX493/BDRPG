"""Construct an additional synthetic view from the published specimen in a fresh directory."""
from pathlib import Path
from hashlib import sha256
import json, sys

p = Path(sys.argv[1])
project = p / "fixtures/stepped-250/project.json"
assert sha256(project.read_bytes()).hexdigest() == "22d31c771b1512c6e7b59bee54ce870605af228544cbdf787575197bf75925ca"
data = json.loads(project.read_bytes())
records = data["maps"][0]["records"]
records["spatial"]["dimensions"]["cell_mm"] = 1600
dict(records["floors"])[21]["z"] = 2
Path("mid").mkdir()
for file, raw in [("mid/project.json", (json.dumps(data, indent=2) + "\n").encode()),
                  ("tour.json", (p / "tours/stepped-250.json").read_bytes())]:
    with open(file, "xb") as out:
        out.write(raw)
    Path(file).chmod(0o400)
    print(sha256(raw).hexdigest(), file)
