"""Read-only verification of the eaf915fa two-report subset, not an app replay."""
from hashlib import sha256
import json
from pathlib import Path
import sys


def digest(data):
    return sha256(data).hexdigest()


def read(path):
    return json.loads(path.read_bytes())


def trace(path, frames):
    tape = read(path)
    lines = tape["raw_lines"]
    assert len(lines) == tape["frames"] == frames
    assert digest(("\n".join(lines) + "\n").encode()) == tape["source_trace_sha256"]
    return [json.loads(item) for item in lines]


def support(z):
    return min(0.30, max(0, (1.0 - z + 0.25) * 0.075))


root = Path(sys.argv[1]).resolve()
manifest = root / "proof-hashes.json"
pin_sha = digest(manifest.read_bytes())
assert pin_sha == "84509057d4471a7d136002e748dcb11bff45b040d8151229da804aee97def38a"
pin = read(manifest)
assert pin["build"] == {
    "head": "eaf915fa10726845b3618fd4fa2c44d41ef95265",
    "tree": "3ab067945d45f73870fbe3d44df8ae885071b6c2",
    "binary_sha": "0f4e70ef70d1e6c0e97410c2c2fc9057035103057d4242d61e51e9b13012782b"
}
print("Native subset:", pin_sha)
assets = pin["contents_sha256"]
for filename, expected in assets.items():
    p = root / filename
    assert p.resolve().is_relative_to(root) and p.is_file() and not p.is_symlink()
    assert digest(p.read_bytes()) == expected, filename
assert len(assets) == 63
save = root / "save-inside"
side = root / "side-profiles"
pairs = 0
for folder in (save, side):
    for pair in read(folder / "manifest.json")["pairs"]:
        for key in ("before", "after"):
            assert assets[folder.name + "/" + pair[key]] == pair[key + "SHA256"]
        pairs += 1
assert pairs == pin["pairs"] == 8
print("All", len(assets), "listed digests verified;", pairs, "pairs")
receipt = read(save / "replay-hashes.json")
assert receipt["build"] == pin["build"]
assert receipt["creating_instance_two_ordinary_saves_verified_in_this_packet"] is False
fixture = save / "replay-fixture"
v2 = (fixture / "read-only-v2/project.json").read_bytes()
v3 = (fixture / "untouched-v3-control/project.json").read_bytes()
assert digest(v2) == receipt["source_sha256"]
assert json.loads(v2)["maps"][0]["cardinal_version"] == 2
assert digest(v3) == receipt["creation"]["r1f_sha256"]
assert digest(v3.replace(b',\n  "created_copy": 1', b'')) == receipt["creation"]["old_sha256"]
model = json.loads(v3)
assert model["created_copy"] == 1 and model["maps"][0]["cardinal_version"] == 3
assert v3 == (json.dumps(model, indent=2) + "\n").encode()
rec = model["maps"][0]["records"]
assert rec["spatial"]["smooth_uphill"] == [1, 2]
assert [entry[1]["level_tenths"] for entry in rec["floors"]] == [0, 6, 12, 0, 0]
# Reconstruct two claimed hashes in memory. These are not additional observed files.
rec["floors"].append([6, {"x": 2, "z": 0, "level_tenths": 2}])
rec["spatial"]["allocations"]["nodes"] = 6
predicted = (json.dumps(model, indent=2) + "\n").encode()
assert digest(predicted) == receipt["normal_save_after_reopen_sha256"]
assert digest(predicted + b"\n") == receipt["outside_sha256"]
assert receipt["refused"] and receipt["dirty_after_refusal"]
print("Menu Save prediction (#6 at 0.2):", digest(predicted))
print("Outside edit prediction (one extra LF):", digest(predicted + b"\n"))
tour = fixture / "copy-tour-trace.json"
assert read(tour)["source_trace_sha256"] == receipt["creation"]["route_trace_sha256"]
stops = [1, 2, 2, 2, 3, 2, 1]
for index, t in enumerate(trace(tour, 55)):
    step = (index + 8) // 9
    node = stops[step]
    assert (t["frame"], t["step"], t["actor"]["node"]) == (index, step, node)
    x, y, z = t["actor"]["center_m"]
    assert x == 1 and z == 3 - 2 * node
    assert abs(y - support(z)) < 1e-12
    x, y, z = t["camera"]["eye_m"]
    assert x == 1 and -3 <= z <= 1
    assert abs(y - 1.65 - support(z)) < 1e-12
    if index % 9 == 0:
        assert z == 3 - 2 * node
print("55 rows; stops, support and eye agree:", read(tour)["source_trace_sha256"])
replay = read(side / "replay.json")
assert replay["build"] == pin["build"]
traces = {}
for name, frames, ids in [("long", 64, [7, 8, 9, 10, 11, 12]), ("short", 46, [13, 14])]:
    folder = side / "replay-fixture" / name
    traces[name] = trace(folder / "view-trace.json", frames)
    stepped, smooth = (read(folder / mode / "project.json") for mode in ("stepped", "smooth"))
    for proj, expected in ((stepped, []), (smooth, ids)):
        assert proj["maps"][0]["records"]["spatial"].pop("smooth_uphill") == expected
    assert stepped == smooth
for pair, details in zip(read(side / "manifest.json")["pairs"], replay["pairs"], strict=True):
    for key, mode in (("before", "stepped"), ("after", "smooth")):
        image = details[mode]
        assert image["image_sha256"] == pair[key + "SHA256"]
        lane = "short" if pair["id"].startswith("short") else "long"
        assert image["preview_3d"]["sample"] == traces[lane][details["frame"]]
    for key in ("size", "theme", "scale", "camera", "overlays", "preview_3d", "renderer"):
        assert details["stepped"][key] == details["smooth"][key]
for mode in ("smooth", "stepped"):
    moves = [m for m in replay["short_actual_walk"] if m["mode"] == mode]
    assert [m["actual_node"] for m in moves] == [14, 15, 14, 13]
    assert [m["key"] for m in moves] == ["up", "up", "down", "down"]
    for m in moves:
        assert m["sha256"] == assets["side-profiles/travel/" + m["shot"]]
print("Matched profile records and poses; travel receipts: #13 to #14 to #15 to #14 to #13")
