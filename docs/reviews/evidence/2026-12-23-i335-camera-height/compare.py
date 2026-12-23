"""Check the captures of run.sh: python3 compare.py OUT > comparison.txt (needs Pillow).

The 1.00 mark is measured in the captured pixels: the darkest row of the 3D picture's middle
column within half a tenth of where the mark should be. The player stands 2.9 m from the wall."""
import json, math, sys
from pathlib import Path
from PIL import Image, ImageChops

out = Path(sys.argv[1])
POINTS = json.loads((Path(__file__).resolve().parent / "points.json").read_text())
FLOOR, UNIT, DISTANCE = 0.5, 2.5, 2.9  # Elevation, meters per 1.00, meters to the wall's face.
ok = True


def check(what, good):
    global ok
    ok &= good
    print("ok  " if good else "FAIL", what)


def load(config, side, case, name):
    return Image.open(out / config / side / case / f"{name}.png").convert("RGB")


def picture_differs_only(a, b, box, eye):
    """Equal outside the 3D picture and the Eye readout, which only the new build has."""
    diff = ImageChops.difference(a, b)
    if box:
        # One pixel more on each side: the picture's edges fall between pixels.
        diff.paste((0, 0, 0), (box[0] - 1, box[1] - 1, box[2] + 1, box[3] + 1))
    diff.paste((0, 0, 0), eye)
    # One run in a few draws one edge pixel of the gold marker differently after a zoom, also
    # between two runs of the old build.
    at = diff.getbbox()
    if at and (at[2] - at[0]) * (at[3] - at[1]) == 1:
        print(f"     one pixel differs, at {at[:2]}")
        return True
    return at is None


def mark(image, box, height):
    """Rows from the middle of the picture to the 1.00 mark; below is positive."""
    left, top, right, bottom = box
    focal = 0.5 * (right - left) / math.tan(math.radians(40))
    middle = (top + bottom) / 2
    row = lambda at: middle - (at - FLOOR - height) * UNIT / DISTANCE * focal
    rows = range(round(row(1.05)), round(row(0.95)) + 1)
    x = (left + right) // 2
    light = {y: sum(image.getpixel((x, y))) for y in rows}
    darkest = [y for y in rows if light[y] == min(light.values())]
    return sum(darkest) / len(darkest) + 0.5 - middle


for config in POINTS:
    box, eye = (tuple(POINTS[config][k]) for k in ("picture", "eye"))
    f = lambda side, name: load(config, side, "heights", name)
    same = (("1-low", "4-low"), ("3-high", "8-typed"))  # The old High was 0.66, now typed.
    check(f"{config}: Low and a typed 0.66 show the pictures Low and High had before", all(
        f("before", b).crop(box).tobytes() == f("after", a).crop(box).tobytes() for b, a in same))
    check(f"{config}: the rest of the window is the same, apart from the Eye readout", all(
        picture_differs_only(f("before", b), f("after", a), box, eye) for b, a in same))
    check(f"{config}: the starting view is High, which comes back exactly", f("after", "1-high").tobytes() == f("after", "10-high-again").tobytes())
    check(f"{config}: High is a new picture", f("after", "1-high").crop(box).tobytes() not in [f("before", n).crop(box).tobytes() for n in ("1-low", "3-high")])
    typed = f("after", "8-typed").crop(box).tobytes()
    check(f"{config}: nudged up and back is the same picture", f("after", "5-typed-menu").crop(box).tobytes() == f("after", "7-nudged-back-menu").crop(box).tobytes() == typed)
    check(f"{config}: the menu leaves the picture uncovered", f("after", "3-low-menu").crop(box).tobytes() == f("after", "4-low").crop(box).tobytes())
    check(f"{config}: a nudge and a drag each move the picture", len({typed, *(f("after", n).crop(box).tobytes() for n in ("6-nudged-menu", "9-dragged-menu"))}) == 3)
    for label, name, height in (("Low 0.30", "4-low", 0.30), ("High 0.50", "1-high", 0.50), ("typed 0.66", "8-typed", 0.66)):
        off = mark(f("after", name), box, height)
        print(f"     {config} {label}: the 1.00 mark is {abs(off):.1f} px {'below' if off > 0 else 'above'} the middle of the {box[3] - box[1]} px picture")
        if height == 0.50:
            check(f"{config}: with High the 1.00 mark crosses the middle, within 1 px", abs(off) <= 1)
    # The menu's rows for Low, High and the number, 21 points apart. The pointer is on the title above.
    scale, (x, y) = float(config.split("@")[1]), POINTS[config]["low"]
    rows = (round(x - 10 * scale), round(y - 7 * scale), box[0] - round(24 * scale), round(y + 52 * scale))
    plain, hint = (load(config, "after", "title_hint", n) for n in ("0-no-hint", "1-hint"))
    check(f"{config}: the title's hint shows and covers none of the numbers", plain.tobytes() != hint.tobytes() and plain.crop(rows).tobytes() == hint.crop(rows).tobytes())
config = "1366x768@1"
box, eye = (tuple(POINTS[config][k]) for k in ("picture", "eye"))
for case in ("walk", "abbey", "input"):
    names = sorted(p.stem for p in (out / config / "after" / case).glob("*.png"))
    assert names and names == sorted(p.stem for p in (out / config / "before" / case).glob("*.png"))
    shift = POINTS[config]["reload_row"]
    for name in names:
        # Painting adds the Reload row, which moves the picture down.
        d = shift if case == "input" and name > "1" else 0
        eye_at = (eye[0], eye[1] + d, eye[2], eye[3] + d)
        a, b = load(config, "before", case, name), load(config, "after", case, name)
        check(f"{case} {name}: the whole window matches, apart from the Eye readout", picture_differs_only(a, b, None, eye_at))
frames = [load(config, "after", "input", n).crop((210, 46, 1005, 745)).tobytes() for n in names]
check("input: painting, panning and zooming each change the Map View", all(a != b for a, b in zip(frames, frames[1:])))
g = lambda name: load(config, "after", "dismiss", name)
moved = tuple(v + (shift if i % 2 else 0) for i, v in enumerate(box))
check("dismiss: Escape goes back to the height before typing", g("2-typed-0").crop(moved).tobytes() != g("0-painted").crop(moved).tobytes() == g("3-escaped").crop(moved).tobytes())
# The status bar names the revision, which every edit raises.
status = (0, 746, 1366, 768)
check("dismiss: the map click that closes the menu paints nothing", g("4-closed-by-map-click").crop(status).tobytes() == g("0-painted").crop(status).tobytes())
check("dismiss: the next click paints", g("5-painted-by-next-click").crop(status).tobytes() != g("4-closed-by-map-click").crop(status).tobytes())
sys.exit(not ok)
