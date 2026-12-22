"""R1b review probe: Select, drag a rectangle over the map, Ctrl+C, Ctrl+V to enter paste, then Erase; capture each.
Usage: python3 -I paste_drive.py EVIDENCE_DIR EDITOR PROJECT OUT W H SCALE X0 Y0 X1 Y1"""
import json, sys, time
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import seat
seat.KEYS["V"] = 47
from drive import Run
from measure import map_top
ev, editor, project, out, w, h, scale, x0, y0, x1, y1 = sys.argv[1:12]
run = Run(Path(editor).resolve(), Path(project).resolve(), Path(out).resolve(), (int(w), int(h)), float(scale))
names = []
def snap(n):
    run.frame(n); names.append(n)
try:
    run.seat.key("M"); run.settle(); snap("0-select")
    a, b = (int(x0), int(y0)), (int(x1), int(y1))
    run.record("drag", a=a, b=b)
    run.seat.pointer_events(("move", a)); time.sleep(0.1)
    run.seat.pointer_events(("down",)); time.sleep(0.1)
    for i in range(1, 11):
        run.seat.pointer_events(("move", (a[0] + (b[0]-a[0])*i//10, a[1] + (b[1]-a[1])*i//10))); time.sleep(0.03)
    run.seat.pointer_events(("up",)); run.settle(); snap("1-selected")
    run.record("key", name="Ctrl+C"); run.seat.key("C", ctrl=True); run.settle()
    run.record("key", name="Ctrl+V"); run.seat.key("V", ctrl=True); run.settle(); snap("2-paste")
    run.seat.key("Escape"); run.settle(); run.seat.key("E"); run.settle(); snap("3-erase")
finally:
    run.close()
print(json.dumps({n: map_top(Path(out) / f"{n}.png") for n in names}))
