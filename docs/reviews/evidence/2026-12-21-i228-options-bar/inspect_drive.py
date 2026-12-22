"""Review probe (R1, by the independent reviewer): Select, turn on Range, Erase, then enter Inspect by clicking the Outliner tab, capturing each frame. Brush keys are Ctrl+M and Ctrl+E since #287.

Usage: python3 -I inspect_drive.py EVIDENCE_DIR EDITOR PROJECT OUT WIDTH HEIGHT SCALE RANGE_X RANGE_Y OUTLINER_X OUTLINER_Y
"""
import json, sys, time
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from drive import Run
from measure import map_top

ev, editor, project, out, w, h, scale, range_x, range_y, outl_x, outl_y = sys.argv[1:12]
size = (int(w), int(h))
run = Run(Path(editor).resolve(), Path(project).resolve(), Path(out).resolve(), size, float(scale))
def click(at):
    run.record("click", at=at)
    run.seat.pointer_events(("move", at)); time.sleep(0.1)
    run.seat.pointer_events(("down",)); time.sleep(0.07)
    run.seat.pointer_events(("up",)); run.settle()
try:
    names = []
    run.seat.key("M", ctrl=True); run.settle(); run.frame("0-select"); names.append("0-select")
    click((int(range_x), int(range_y))); run.frame("1-select-range"); names.append("1-select-range")
    run.seat.key("E", ctrl=True); run.settle(); run.frame("2-erase-range"); names.append("2-erase-range")
    click((int(outl_x), int(outl_y))); run.frame("3-inspect"); names.append("3-inspect")
finally:
    run.close()
tops = {n: map_top(Path(out) / f"{n}.png") for n in names}
print(json.dumps(tops))
