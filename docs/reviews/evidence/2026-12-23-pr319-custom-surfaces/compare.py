"""Check the captures of run.sh: python3 compare.py OUT > comparison.txt (needs Pillow)."""
import json, sys
from pathlib import Path
from PIL import Image

out = Path(sys.argv[1])
POINTS = json.loads((Path(__file__).resolve().parent / "points.json").read_text())
HIGHLIGHT = (250, 222, 120)  # HOVER_SIDE in desktop/src/canvas.rs.
ok = True


def check(what, good):
    global ok
    ok &= bool(good)
    print("ok  " if good else "FAIL", what)


def load(config, side, case, name):
    return Image.open(out / config / side / case / f"{name}.png").convert("RGB")


def outline(image, area):
    """Where the selection's highlight is: the bounds of its exact color inside the Map View."""
    view = image.crop(area)
    lit = view.convert("L")
    lit.putdata([255 * (p == HIGHLIGHT) for p in view.get_flattened_data()])
    box = lit.getbbox()
    return box and (box[0] + area[0], box[1] + area[1], box[2] + area[0], box[3] + area[1])


for config, p in POINTS.items():
    size, scale = config.split("@")
    w, h = map(int, size.split("x"))
    s = float(scale)
    left, right = {"1366x768@1": (211, 1004), "1366x768@1.5": (317, 824), "1280x720@1": (211, 918), "1280x720@1.5": (317, 737)}[config]
    # Below the "Selected elevation" note, which has the highlight's color, and above the status bar.
    area = (left, round(0.3 * h), right, h - round(24 * s))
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
    away, back = outline(f("5-panned-away"), area), outline(f("6-inspected-offscreen"), area)
    square = lambda r: r and abs((r[2] - r[0]) - (r[3] - r[1])) <= 1
    print(f"     {config}: highlight {away} after panning, {back} after Inspect")
    check(f"{config}: with the Map View panned, the surface is cut off or gone", not square(away))
    check(f"{config}: Inspect brings all of it back", square(back) and left < back[0] and back[2] < right)
    box = (left, area[1], right, area[3])
    check(f"{config}: Find changes nothing on the map", f("4-find-7").crop(box).tobytes() == f("3-framed").crop(box).tobytes())
    status = (0, h - round(22 * s), w // 2, h)  # The menu's shadow can reach the right half.
    names = [q.stem for q in (out / config / "after" / "surface").glob("*.png")]
    check(f"{config}: the status bar stays at Revision 0 and Saved throughout", len({f(n).crop(status).tobytes() for n in names}) == 1)
config = "1366x768@1"
# The outline adds 2 px on each side. Right of the "Selected elevation" note, the whole height of the Map View.
area = (420, 46, 1004, 744)
menu, inspected = (load(config, "after", "long", n) for n in ("1-menu", "2-inspected"))
start = load(config, "after", "long", "0-start")
west = (211, 250, 455, 650)  # The floor's western edge and the grid, without markers, highlights or the pointer.
check("long: the right-click leaves the view alone", start.crop(west).tobytes() == menu.crop(west).tobytes())
box = outline(inspected, area)
print(f"     long: highlight {box} after Inspect, the Map View ends at {area[3]}")
check("long: Inspect brings both ends into view", box and area[1] < box[1] and box[3] < area[3])
check("long: at the surface's proportions, 79.5 to 1, within a pixel", box and abs((box[3] - box[1] - 4) / 79.5 - (box[2] - box[0] - 4)) <= 1)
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
