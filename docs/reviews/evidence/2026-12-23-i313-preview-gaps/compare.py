"""Check the captures of run.sh, and of tours.sh if TOURS is given: python3 compare.py OUT [TOURS] > comparison.txt

Needs Pillow. Every pixel that differs between the two builds must be in the 3D picture and be a
teal front now, or lie within four pixels of one: edges and thin tips are blended.
A front whose edge covers only part of a pixel may also shift it by at most 4 of 255. Counts are pixels."""
import json, sys
from pathlib import Path
from PIL import Image, ImageChops

# Where the 3D picture is, by display scale and in a tour.
PICTURE = {"1": (1014, 73, 1358, 267), "1.5": (911, 111, 1279, 318), "tour": (965, 52, 1358, 273)}
VOID = (28, 33, 43)
ok = True


def check(what, good):
    global ok
    ok &= good
    print("ok  " if good else "FAIL", what)


def teal(pixel):
    red, green, blue = pixel
    return green > red + 25 and blue > red + 20


def compare(a, b, box):
    """Changed pixels, those that were plain background, those that are a front now, and strays."""
    a, b = (Image.open(p).convert("RGB") for p in (a, b))
    bounds = ImageChops.difference(a, b).getbbox()
    if not bounds:
        return 0, 0, 0, 0
    pa, pb = a.load(), b.load()
    changed = [(x, y) for y in range(bounds[1], bounds[3]) for x in range(bounds[0], bounds[2]) if pa[x, y] != pb[x, y]]
    near = lambda x, y: any(teal(pb[u, v]) for u in range(x - 4, x + 5) for v in range(y - 4, y + 5))
    faint = lambda x, y: all(abs(p - q) <= 4 for p, q in zip(pa[x, y], pb[x, y]))
    inside = lambda x, y: box[0] <= x < box[2] and box[1] <= y < box[3]
    return (
        len(changed),
        sum(pa[at] == VOID for at in changed),
        sum(teal(pb[at]) for at in changed),
        sum(not (inside(*at) and (faint(*at) or near(*at))) for at in changed),
    )


out = Path(sys.argv[1])
for before in sorted(out.glob("*@before-*")):
    case = before.name.replace("@before", "")
    after = out / before.name.replace("before", "after")
    names = sorted(p.name for p in before.glob("*.png"))
    assert names and names == sorted(p.name for p in after.glob("*.png"))
    scale = case.rpartition("-")[2] if "map" not in case else "1"
    for name in names:
        changed, void, front, strays = compare(before / name, after / name, PICTURE[scale])
        what = f"{case} {name[:-4]}: "
        if changed:
            what += f"{changed} pixels differ, {front} are a front now, {void} were plain background; {strays} elsewhere"
        else:
            what += "the whole window is the same"
        check(what, not strays)
if sys.argv[2:]:
    tours = Path(sys.argv[2])
    for before in sorted(tours.glob("*-before-*")):
        after = tours / before.name.replace("before", "after")
        rows = lambda d: [json.loads(line) for line in (d / "trace.jsonl").read_text().splitlines()]
        frames = sorted(before.glob("[0-9]*.png"))
        found = [compare(a, after / a.name, PICTURE["tour"]) for a in frames]
        differ, strays = sum(f[0] > 0 for f in found), sum(f[3] for f in found)
        check(f"tour {before.name.replace('-before', '')}: the {len(rows(after))} trace lines are the same; "
              f"{differ} of {len(frames)} frames differ, {strays} pixels elsewhere", rows(before) == rows(after) and not strays)
sys.exit(not ok)
