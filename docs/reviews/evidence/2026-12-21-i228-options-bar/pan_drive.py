"""Pan the Map View with a real middle-button drag on private headless Sway (#228 desktop check).

Usage: python3 -I pan_drive.py EDITOR PROJECT OUT
At 1280x720 scale 1: press Ctrl+F (Floor), capture, middle-drag from (560, 400) by (+120, +80),
capture, then Ctrl+E (Erase) and drag back by (-120, -80), capture. The floor tiles' centroid must
follow each drag, and switching to Erase must not move it.
"""
import json, struct, sys, time
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from drive import Run

BTN_MIDDLE = 0x112
TILE = (74, 70, 62)


def press(seat, button, down):
    seat.send(seat.msg(seat.pointer, 2, struct.pack("<3I", seat.now(), button, down)) + seat.msg(seat.pointer, 4))
    seat.roundtrip()


def move(seat, at):
    seat.send(seat.msg(seat.pointer, 1, struct.pack("<5I", seat.now(), *at, *seat.size)) + seat.msg(seat.pointer, 4))
    seat.roundtrip()


def drag(run, start, delta, steps=12):
    run.record("middle-drag", start=start, delta=delta)
    move(run.seat, start)
    time.sleep(0.1)
    press(run.seat, BTN_MIDDLE, 1)
    time.sleep(0.05)
    for i in range(1, steps + 1):
        move(run.seat, (start[0] + delta[0] * i // steps, start[1] + delta[1] * i // steps))
        time.sleep(0.03)
    time.sleep(0.05)
    press(run.seat, BTN_MIDDLE, 0)
    run.settle()


def rgb(run, name):
    run.frame(name)
    return Image.open(run.out / f"{name}.png").convert("RGB")


def centroid(im):
    xs = ys = n = 0
    w, h = im.size
    px = im.load()
    for y in range(80, h - 40):
        for x in range(220, 910):
            if px[x, y] == TILE:
                xs += x; ys += y; n += 1
    return (round(xs / n, 1), round(ys / n, 1), n) if n else None


def main():
    editor, project, out = sys.argv[1:4]
    out = Path(out).resolve()
    run = Run(Path(editor).resolve(), Path(project).resolve(), out, (1280, 720), 1.0)
    results = {}
    try:
        run.seat.key("F", ctrl=True)
        run.settle()
        a = rgb(run, "0-floor")
        drag(run, (560, 400), (120, 80))
        b = rgb(run, "1-panned")
        run.seat.key("E", ctrl=True)
        run.settle()
        c = rgb(run, "2-erase")
        drag(run, (680, 480), (-120, -80))
        d = rgb(run, "3-panned-back")
        results = {k: centroid(v) for k, v in (("floor", a), ("panned", b), ("erase", c), ("panned_back", d))}
        if run.editor.poll() is not None:
            raise RuntimeError("editor exited")
    finally:
        run.close()
    (out / "pan.json").write_text(json.dumps(results, indent=1))
    print(json.dumps(results))


if __name__ == "__main__":
    main()
