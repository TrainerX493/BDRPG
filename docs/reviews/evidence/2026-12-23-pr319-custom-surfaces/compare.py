"""Check the captures of run.sh: python3 compare.py OUT > comparison.txt (needs Pillow)."""
import json, sys
from pathlib import Path
from PIL import Image

out = Path(sys.argv[1])
POINTS = json.loads((Path(__file__).resolve().parent / "points.json").read_text())
ok = True


def check(what, good):
    global ok
    ok &= bool(good)
    print("ok  " if good else "FAIL", what)


def load(config, side, case, name):
    return Image.open(out / config / side / case / f"{name}.png").convert("RGB")


def outline(image, area):
    """The highlight's rectangle: long straight runs of its color inside the Map View."""
    view = image.crop(area)
    w, h = view.size
    px = view.load()
    lit = lambda p: p[0] > 190 and p[1] > 170 and 60 < p[2] < 190 and p[0] - p[2] > 50
    longest = lambda cells: max((len(r) for r in "".join("x" if c else " " for c in cells).split()), default=0)
    rows = [y for y in range(h) if longest(lit(px[x, y]) for x in range(w)) >= 10]
    cols = [x for x in range(w) if longest(lit(px[x, y]) for y in range(h)) >= 10]
    return (cols[0] + area[0], rows[0] + area[1], cols[-1] + 1 + area[0], rows[-1] + 1 + area[1]) if rows and cols else None


for config, p in POINTS.items():
    size, scale = config.split("@")
    w, h = map(int, size.split("x"))
    s = float(scale)
    left, right = {"1366x768@1": (211, 1004), "1366x768@1.5": (317, 824), "1280x720@1": (211, 918), "1280x720@1.5": (317, 737)}[config]
    # Below the "Selected elevation" note, above the status bar.
    area = (left, round((46 if s == 1 else 110) + 26 * s), right, h - round(24 * s))
    f = lambda name, side="after": load(config, side, "surface", name)
    check(f"{config}: both builds open with the same window", f("0-start").tobytes() == f("0-start", "before").tobytes())
    old, new = f("1-menu", "before"), f("1-menu")
    x, y = p["row"]
    items = (x + round(8 * s), y + round(5 * s), x + round(120 * s), y + round(62 * s))
    check(f"{config}: the menu's first three choices are the same", old.crop(items).tobytes() == new.crop(items).tobytes())
    check(f"{config}: the menu is longer than before", old.tobytes() != new.tobytes())
    seen, framed = outline(f("2-inspected"), area), outline(f("3-framed"), area)
    print(f"     {config}: highlight {seen} after Inspect, {framed} after Inspect and frame, the Map View is {area}")
    check(f"{config}: Inspect highlights a square half a cell wide", seen and abs((seen[2] - seen[0]) - (seen[3] - seen[1])) <= 1)
    center = lambda r: ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
    check(f"{config}: Inspect and frame enlarges it", framed and framed[2] - framed[0] > 2 * (seen[2] - seen[0]))
    middle = (left + right) / 2
    check(f"{config}: and centers it across the Map View, within 3 px", abs(center(framed)[0] - middle) <= 3)
    check(f"{config}: with the Map View panned, the surface is cut off", outline(f("5-panned-away"), area) != framed)
    check(f"{config}: Inspect brings it back to the framed place", outline(f("6-inspected-offscreen"), area) == framed)
    box = (left, area[1], right, area[3])
    check(f"{config}: Find changes nothing on the map", f("4-find-7").crop(box).tobytes() == f("3-framed").crop(box).tobytes())
    status = (0, h - round(22 * s), w, h)
    names = [q.stem for q in (out / config / "after" / "surface").glob("*.png")]
    check(f"{config}: the status bar stays at Revision 0 and Saved throughout", len({f(n).crop(status).tobytes() for n in names}) == 1)
config = "1366x768@1"
names = sorted(q.stem for q in (out / config / "after" / "input").glob("*.png"))
frames = [load(config, "after", "input", n) for n in names]
check("input: five frames", len(names) == 5)
for name, image in zip(names, frames):
    check(f"input {name}: the whole window matches the old build", image.tobytes() == load(config, "before", "input", name).tobytes())
view = [i.crop((211, 46, 1004, 744)).tobytes() for i in frames]
check("input: erasing, painting, panning and zooming each change the Map View", all(a != b for a, b in zip(view, view[1:])))
for trace in sorted(out.glob("*/*/*/actions.jsonl")):
    last = json.loads(trace.read_text().splitlines()[-1])
    check(f"{trace.parent.relative_to(out)}: saved project unchanged", last["event"] == "saved project" and last["unchanged"])
sys.exit(not ok)
