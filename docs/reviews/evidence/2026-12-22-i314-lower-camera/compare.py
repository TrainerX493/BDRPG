"""Compare the captures of run.sh: python3 compare.py OUT > comparison.txt"""
import sys
from pathlib import Path
from PIL import Image, ImageChops

out = Path(sys.argv[1])
# Bounds of the 3D picture in the 1366x768 frame, per display scale.
PICTURE = {"1": (1014, 73, 1358, 267), "1.5": (910, 109, 1280, 319)}


def load(side, case, name):
    return Image.open(out / side / case / f"{name}.png").convert("RGB")


def outside(a, b, box):
    diff = ImageChops.difference(a, b)
    diff.paste((0, 0, 0), box)
    return diff.getbbox()


ok = True


def check(what, good):
    global ok
    ok &= good
    print("ok  " if good else "FAIL", what)


for case, scale in (("menu", "1"), ("compact", "1.5")):
    f = lambda side, name: load(side, case, name).tobytes()
    check(f"{case}: the new default is not the old one", f("after", "0-start") != f("before", "0-start"))
    check(f"{case}: unchecked in the new build = the old default, whole window", f("after", "2-toggled") == f("before", "0-start"))
    check(f"{case}: the new default = checked in the old build, whole window", f("after", "0-start") == f("before", "2-toggled"))
    check(f"{case}: the choice survives Stop and Play", f("after", "3-stop-and-play") == f("after", "2-toggled"))
    check(f"{case}: checking it again restores the start", f("after", "4-toggled-back") == f("after", "0-start"))
f = lambda side, name: load(side, "open", name).tobytes()
check("open: Play here starts low, as checked in the old build", f("after", "0-play-here") == f("before", "1-toggled"))
check("open: unchecked = the old default", f("after", "1-toggled") == f("before", "0-play-here"))
check("open: another project starts low again", load("after", "open", "2-play-in-other-project").crop(PICTURE["1"]) == load("after", "menu", "0-start").crop(PICTURE["1"]))
for case, scale in (("abbey", "1"), ("culvert", "1"), ("hold", "1"), ("input", "1")):
    names = sorted(p.stem for p in (out / "after" / case).glob("*.png"))
    assert names and names == sorted(p.stem for p in (out / "before" / case).glob("*.png"))
    for name in names:
        a, b = load("before", case, name), load("after", case, name)
        box = PICTURE[scale]
        if case == "input" and name > "1":
            box = (box[0], box[1] + 21, box[2], box[3] + 21)  # Below the Reload row.
        moved = ImageChops.difference(a.crop(box), b.crop(box)).getbbox() is not None
        check(f"{case} {name}: same window outside the 3D picture, picture {'differs' if moved else 'is the same'}", outside(a, b, box) is None and moved)
frames = [load("after", "input", n).crop((210, 46, 1005, 745)).tobytes() for n in names]
check("input: painting, panning and zooming each change the Map View", all(a != b for a, b in zip(frames, frames[1:])))
sys.exit(not ok)
