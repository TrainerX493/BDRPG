"""checks.py OUT: what the pictures must show, on every size. Prints one line per claim and exits 1 if any fails."""
import json, sys
from pathlib import Path
from PIL import Image, ImageChops

import read

out, failed = Path(sys.argv[1]), []


def dock(side, size, name, bottom="Space"):
    """The first-person picture only: right column, below the buttons, above the status line."""
    image = Image.open(out / side / size / f"{name}.png").convert("RGB")
    w, h = image.size
    left = read.find(image, (w // 2, 0, w, h), "Preview")[0]
    top = read.find(image, (w // 2, 0, w, h), "Stop")[1] + 14 * h // 480
    box = (left, top, w - 20, read.find(image, (w // 2, 0, w, h), bottom)[1] - 16 * h // 480)
    return image.crop(box), box


def window(side, size, name):
    return Image.open(out / side / size / f"{name}.png").convert("RGB")


def claim(text, ok):
    if not ok:
        failed.append(text)
    print("ok  " if ok else "FAIL", text)


def same(a, b):
    return a.size == b.size and ImageChops.difference(a, b).getbbox() is None


def still(a, b, pointers):
    """The same picture, leaving out a 60-pixel square around each place the pointer was: frames include it."""
    diff = ImageChops.difference(a[0], b[0])
    for x, y in pointers:
        x, y = x - a[1][0], y - a[1][1]
        diff.paste((0, 0, 0), (x - 30, y - 30, x + 30, y + 30))
    return a[0].size == b[0].size and diff.getbbox() is None


def pointer(side, size, case, event, offset=0):
    """Where the pointer was put in the view, from the run's own trace."""
    rows = map(json.loads, (out / side / size / case / "actions.jsonl").read_text().splitlines())
    x, y = next(r["at"] for r in rows if r["event"] == event and (event != "click" or r.get("on") == "the view"))
    return [x + offset, y]


for size in sorted(p.name for p in (out / "after").iterdir()):
    f = {n[0]: dock("after", size, f"focus/{n}") for n in ("4-back-left-still-held", "5-looking", "6-look-away", "7-look-back-button-held")}
    at = [pointer("after", size, "focus", "down", dx) for dx in (0, 40, 60)]
    claim(f"{size}: dragging looks around, focus loss faces forward again, and the old press can't look on",
          not still(f["4"], f["5"], at) and still(f["4"], f["6"], at) and still(f["4"], f["7"], at))
    r = {n[0]: dock("after", size, f"resume/{n}") for n in ("0-paused-mid-step", "1-ctrl-click", "2-click-below-the-view", "3-click-outside-the-dock",
                                                            "4-right-click", "5-drag", "7-click-in-the-view")}
    at = [pointer("after", size, "resume", "drag", dx) for dx in (0, 60)]
    claim(f"{size}: Pause froze the step partway and the click in the view finished it", not still(r["0"], r["7"], at))
    claim(f"{size}: Ctrl+click, right click, drag and clicks outside leave the frozen picture alone",
          all(still(r["0"], r[n], at) for n in "12345"))

    pairs = [(window("before", size, f"input/{n}"), window("after", size, f"input/{n}")) for n in ("0-play", "1-painted", "2-panned", "3-zoomed")]
    claim(f"{size}: painting, panning and zooming give the same window on both builds", all(same(*p) for p in pairs))
    claim(f"{size}: and each of them changed the window", all(not same(pairs[i][1], pairs[i + 1][1]) for i in range(3)))
sys.exit(bool(failed))
