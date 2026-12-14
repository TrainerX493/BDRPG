"""Build two disposable diagnostic galleries beside a fresh demo_project abbey."""
import copy
import hashlib
import json
from pathlib import Path

original = Path("abbey/project.json").read_bytes()
if hashlib.sha256(original).hexdigest() != "16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe":
    raise SystemExit("Expected the unmodified Lantern Abbey example.")
abbey = json.loads(original)["maps"][0]


def case(number, title, floors, start, stairs=(), enabled=(), limit=False):
    spatial = copy.deepcopy(abbey["records"]["spatial"])
    spatial["exterior_walls"] = False
    spatial["stair_runs"] = list(enabled)
    maximum = 2**64 - 1
    spatial["allocations"] = {
        "nodes": max(node for node, *_ in floors),
        "boundaries": maximum if limit else 0,
        "transitions": max((i for i, _, _ in stairs), default=0),
    }
    records = {
        "floors": [[i, {"x": x, "z": z, "level": y}] for i, x, z, y in floors],
        "boundaries": [{"floor": 1, "side": "north", "boundary": {"id": maximum, "kind": "wall"}}] if limit else [],
        "transitions": [{"id": i, "from": a, "to": b, "kind": "stair"} for i, a, b in stairs],
        "start": start,
        "spatial": spatial,
    }
    return dict(abbey, id=number, name=title, records=records)


def generate(folder, repaired):
    hall = copy.deepcopy(abbey)
    hall["records"]["spatial"]["dimensions"]["door_height_mm"] = 1800 if repaired else 1799
    deck = case(2, "Low catwalk", [(101, 0, 0, 0), (102, 3, 0, 0), (201, 0, 0, 8 if repaired else 7)], 101)
    stairs = case(3, "Stair study", [(1, 0, 0, 0), (2, 1, 0, 4), (3, 4, 0, 0), (4, 5, 0 if repaired else 1, 4)], 1,
                  [(17, 1, 2), (23, 3, 4)], [17, 23] if repaired else [23])
    entry = case(4, "Arrival hall", [(11, 0, 0, 0), (12, 1, 0, 0)], 11 if repaired else None)
    # The north wall can be changed, but no new side can be allocated.
    yard = case(5, "Last wall", [(1, 0, 0, 0)], 1, limit=True)
    project = dict(json.loads(original), last_map_id=5, maps=[hall, deck, stairs, entry, yard])
    dest = Path(folder) / "project.json"
    dest.parent.mkdir(mode=0o700)
    with dest.open("xb") as f:
        f.write((json.dumps(project, indent=2) + "\n").encode("ascii"))
    print(dest, hashlib.sha256(dest.read_bytes()).hexdigest())


generate("checks", False)
generate("repaired", True)
