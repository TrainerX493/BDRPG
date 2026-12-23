"""Find the Map View's top edge in each captured frame (#228).

The Map View's empty background is (24, 26, 31); the panels above it are greyer. The Map View's top
is the first row where at least 60% of the pixels between 30% and 60% of the frame's width have the
Map View's background colour. Grid lines cross that range, so not every pixel matches.
"""
import json, sys
from pathlib import Path
from PIL import Image

HERE = Path(__file__).resolve().parent
BACKGROUND = (24, 26, 31)


def map_top(path):
    im = Image.open(path).convert("RGB")
    w, h = im.size
    xs = range(int(w * 0.30), int(w * 0.60))
    for y in range(h // 2):
        if sum(im.getpixel((x, y)) == BACKGROUND for x in xs) >= 0.6 * len(xs):
            return y
    return None


def main():
    table = {}
    for run in sorted((HERE / "runs").glob("*@*")):
        tops = {}
        for png in sorted(run.glob("[0-9]-*.png")):
            tops[png.stem.split("-", 1)[1]] = map_top(png)
        table[run.name] = tops
    (HERE / "map-tops.json").write_text(json.dumps(table, indent=1))
    for name, tops in table.items():
        spread = max(tops.values()) - min(tops.values())
        print(f"{name:22} moves {spread:3} px  " + " ".join(f"{k}={v}" for k, v in tops.items()))


if __name__ == "__main__":
    main()
