"""compare.py OUT: what each pair of runs shows, frame by frame."""
import json, sys
from pathlib import Path
from PIL import Image, ImageChops
out = Path(sys.argv[1]); here = Path(__file__).resolve().parent
points = json.loads((here / "points.json").read_text())


def differ(a, b, skip=(), noise=0):
    diff = ImageChops.difference(*(Image.open(p).convert("RGB") for p in (a, b)))
    for box in skip:
        diff.paste((0, 0, 0), tuple(map(round, box)))
    # Text atlases laid out in another order change a few single pixels by 1 of 255.
    return diff.point(lambda v: v if v > noise else 0).getbbox()


bad = 0
for size in ("1280x720", "1366x768"):
    for scale in ("1", "1.5"):
        s, (w, h) = float(scale), map(int, size.split("x"))
        run = lambda side, case: out / side / f"{size}-{scale}" / case
        names = sorted(p.name for p in run("after", "by_key").glob("*.png"))
        pair = lambda n, noise: differ(run("after", "by_button") / n, run("after", "by_key") / n, noise=noise)
        exact = [n for n in names if not pair(n, 0)]
        # Runs of the same keys vary by this much too (README), so it isn't a difference between button and key.
        near = [n for n in names if n not in exact and not pair(n, 1)]
        bad += len(names) - len(exact) - len(near)
        print(f"{size} at {scale}: button and key end on the same window, pixel for pixel, in {len(exact)} of {len(names)} steps"
              + "".join(f"; {n} is off by 1 of 255 in {pair(n, 0)}" for n in near))
        # The control rows are the only part of the window that the change draws differently.
        rows = (points[f"{size}@{scale}"]["dock"], 50 * s, w, 94 * s)
        same = [n for n in names if not differ(run("before", "by_button") / n, run("after", "by_button") / n, [rows], 1)]
        bad += len(names) - len(same)
        print(f"{size} at {scale}: before and after match outside the control rows in {len(same)} of {len(names)} steps")
        # The status line, and the parked pointer, which Sway sometimes draws a frame late.
        x, y = points[f"{size}@{scale}"]["away"]
        hide = [(0, h - 25 * s, w, h), (x - 5, y - 5, x + 40, y + 40)]
        for state in ("stopped", "playing"):
            first = "0-stopped.png" if state == "stopped" else "playing.png"
            for side in ("before", "after"):
                folder = run(side, "one_by_one"); said = []
                last = folder / first
                for p in sorted(folder.glob(f"{state}-*.png")):
                    said.append(p.stem.split("-", 2)[2] + (" acts" if differ(last, p, hide) else " does nothing"))
                    last = p
                print(f"  {side}, {state}: " + ", ".join(said))
for n in ("1-painted.png", "2-panned.png", "3-zoomed.png"):
    a, b = (out / side / "1366x768-1/input_check" / n for side in ("before", "after"))
    box = differ(a, b, [(1014, 50, 1366, 94)], 1)
    bad += box is not None
    print("paint, pan and zoom,", n, "matches outside the control rows" if box is None else f"differs in {box}")
print("mismatches:", bad)
