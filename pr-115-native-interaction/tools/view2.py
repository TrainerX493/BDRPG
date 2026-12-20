"""Variants of the View click. MODE: burst (move+down+up in one write) | nomove (down+up, no move first) | quick (capture 50 ms after)"""
import sys, time
sys.path.insert(0, "HARNESS/tools")
from run115 import Run, EDITOR
out, mode = sys.argv[1], sys.argv[2]
r = Run(out)
try:
    r.sway(); r.start(str(EDITOR), str(r.project), "--map", "1", "--scale", "1")
    end = time.monotonic() + 30
    while r.frame()[1] < 100 and time.monotonic() < end: pass
    time.sleep(1); r.settle(); r.frame("0-before")
    r.log("click", mode=mode)
    if mode == "burst":
        r.seat.pointer_events(("move", (91, 11)), ("down",), ("up",))
    elif mode == "downup":
        r.seat.pointer_events(("move", (91, 11))); time.sleep(0.15); r.seat.pointer_events(("down",), ("up",))
    elif mode == "quick":
        r.seat.pointer_events(("move", (91, 11))); time.sleep(0.15); r.seat.pointer_events(("down",)); time.sleep(0.07); r.seat.pointer_events(("up",))
        time.sleep(0.05); r.frame("1-quick")
    time.sleep(1.5); r.frame("2-later")
finally:
    r.close()
