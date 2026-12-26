import json
import os
from pathlib import Path

inputs = Path(os.environ["W"]) / "inputs"
for name, value in {
    "duplicate": [[1, 2, "step"], [1, 2, "ramp"]],
    "reversed-pair": [[3, 1, "step"]],
    "self": [[2, 2, "step"]],
    "missing": [[1, 22, "ramp"]],
    "invalid": [[1, 2, "stair"]],
    "diagonal": [[2, 4, "step"]],
    "unknown": [],
    "null": None,
    "extra": [[1, 3, "step", 0]],
    "v1": [],
}.items():
    data = json.loads((inputs / "cross/project.json").read_text())
    if name == "v1":
        data["project_version"] = 1
    else:
        field = "finish" if name == "unknown" else "finishes"
        data["maps"][0]["records"][field] = value
    (inputs / name).mkdir()
    (inputs / name / "project.json").write_text(json.dumps(data))
