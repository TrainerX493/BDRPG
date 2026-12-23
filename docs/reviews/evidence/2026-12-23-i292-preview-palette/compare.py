"""Check the captures of run.sh: python3 compare.py OUT > comparison.txt (needs Pillow and NumPy).

Between the builds only the 3D picture may differ. The table at the end compares the constants."""
import json, sys
from pathlib import Path
import numpy as np
from PIL import Image

out = Path(sys.argv[1])
POINTS = json.loads((Path(__file__).resolve().parent.parent / "2026-12-23-i335-camera-height/points.json").read_text())
VOID = (28, 33, 43)
PALETTE = {  # before, after
    "wall": ((197, 170, 139), (166, 180, 200)),
    "exterior": ((165, 153, 139), (143, 159, 178)),
    "door": ((239, 162, 72), (236, 185, 91)),
    "tread": ((228, 204, 158), (100, 197, 189)),
    "riser": ((172, 145, 108), (76, 164, 161)),
    "floor 0": ((120, 109, 94), (86, 105, 126)),
    "floor 1": ((138, 125, 106), (103, 123, 145)),
}
ok = True


def check(what, good):
    global ok
    ok &= bool(good)
    print("ok  " if good else "FAIL", what)


def load(path):
    return np.asarray(Image.open(path).convert("RGB")).astype(int)


def luminance(c):
    c = np.asarray(c) / 255
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4) @ (0.2126, 0.7152, 0.0722)


def lab(c):
    c = np.asarray(c) / 255
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    xyz = np.array([[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]]) @ c / (0.9505, 1, 1.089)
    f = np.where(xyz > 216 / 24389, np.cbrt(xyz), (24389 / 27 * xyz + 16) / 116)
    return np.array([116 * f[1] - 16, 500 * (f[0] - f[1]), 200 * (f[1] - f[2])])


# Every screenshot of the live runs and every frame of the tours.
total = changed = 0
for run in sorted((out / "after").iterdir()):
    names = sorted(p.name for p in run.glob("*.png"))
    check(f"{run.name}: both builds made the same {len(names)} pictures", names and names == sorted(p.name for p in (out / "before" / run.name).glob("*.png")))
    boxes = []
    for name in names:
        a, b = load(out / "before" / run.name / name), load(run / name)
        total += 1
        ys, xs = np.nonzero((a != b).any(axis=2))
        if len(ys):
            changed += 1
            boxes.append((xs.min(), ys.min(), xs.max() + 1, ys.max() + 1))
    box = tuple(int(f(v)) for f, v in zip((min, min, max, max), zip(*boxes)))
    if run.name.startswith("tour"):
        check(f"{run.name}: trace.jsonl is byte-identical", (run / "trace.jsonl").read_bytes() == (out / "before" / run.name / "trace.jsonl").read_bytes())
        print(f"     {run.name}: every changed pixel is inside {box}")
        continue
    config = run.name.removeprefix("look-") if run.name != "input" else "1366x768@1"
    left, top, right, bottom = POINTS[config]["picture"]
    shift = POINTS[config].get("reload_row", 0) if run.name == "input" else 0
    check(f"{run.name}: every changed pixel is inside the 3D picture, {box}", box[0] >= left - 1 and box[1] >= top - 1 and box[2] <= right + 1 and box[3] <= bottom + shift + 1)
print(f"     {total} pairs of pictures, {changed} with a difference")

frames = [load(out / "after/input" / f"{n}.png")[46:745, 210:1005] for n in ("0-play", "1-floor", "2-floor-stroke", "3-wall", "4-panned", "5-zoomed-out", "6-zoomed-in")]
check("input: painting floors and a wall, panning and zooming each change the Map View", all((a != b).any() for a, b in zip(frames, frames[1:])))

print("\nHow far apart the colors are, before -> after (contrast ratio of luminance; CIE76 color difference):")
for one, two in (("floor 0", "floor 1"), ("wall", "floor 1"), ("exterior", "floor 1"), ("wall", "exterior"), ("door", "wall"), ("door", "exterior"),
                 ("riser", "floor 0"), ("riser", "floor 1"), ("riser", "exterior"), ("riser", "wall"), ("tread", "riser"), ("tread", "wall"), ("floor 0", None), ("floor 1", None), ("exterior", None)):
    row = []
    for side in (0, 1):
        a, b = PALETTE[one][side], PALETTE[two][side] if two else VOID
        hi, lo = sorted((float(luminance(a)), float(luminance(b))), reverse=True)
        row.append(f"{(hi + 0.05) / (lo + 0.05):.2f}, {np.linalg.norm(lab(a) - lab(b)):.0f}")
    print(f"     {one} / {two or 'void'}: {row[0]} -> {row[1]}")
sys.exit(not ok)
