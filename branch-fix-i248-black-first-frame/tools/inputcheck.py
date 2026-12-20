"""inputcheck.py OUT EDITOR: paint a stroke, scroll-pan, middle-drag pan, Ctrl+scroll zoom; capture after each."""
import sys, time, struct
sys.path.insert(0, "HARNESS/tools")
from run115 import Run
out, editor = sys.argv[1:]
r = Run(out)
BTN_MIDDLE = 0x112
def axis(value, horizontal=False):
    s = r.seat
    s.send(s.msg(s.pointer, 5, struct.pack("<I", 0)) +  # axis_source wheel
           s.msg(s.pointer, 3, struct.pack("<IIi", s.now(), 1 if horizontal else 0, int(value * 256))) +
           s.msg(s.pointer, 7, struct.pack("<IIii", s.now(), 1 if horizontal else 0, int(value * 256), 1 if value > 0 else -1)) +
           s.msg(s.pointer, 4))
    s.roundtrip()
def button(code, down):
    s = r.seat
    s.send(s.msg(s.pointer, 2, struct.pack("<3I", s.now(), code, down)) + s.msg(s.pointer, 4)); s.roundtrip()
try:
    r.sway(); r.start(editor, str(r.project), "--map", "1", "--scale", "1")
    end = time.monotonic() + 30
    while r.frame()[1] < 100 and time.monotonic() < end: pass
    time.sleep(1.5); r.settle(); r.frame("0-start")
    # Paint: drag with the default Floor brush across empty cells below the map.
    r.log("paint stroke", frm=[300, 600], to=[400, 600])
    r.seat.pointer_events(("move", (300, 600))); time.sleep(0.15)
    r.seat.pointer_events(("down",)); time.sleep(0.1)
    for x in range(300, 401, 10):
        r.seat.pointer_events(("move", (x, 600))); time.sleep(0.03)
    r.seat.pointer_events(("up",)); time.sleep(0.5); r.settle(); r.frame("1-painted")
    # Pan by scrolling over the Map View.
    r.log("scroll pan", at=[630, 400], value=-30)
    r.seat.pointer_events(("move", (630, 400))); time.sleep(0.15)
    for _ in range(3): axis(30); time.sleep(0.05)
    time.sleep(0.4); r.settle(); r.frame("2-scroll-pan")
    # Pan with a middle drag.
    r.log("middle drag", frm=[630, 400], to=[530, 350])
    button(BTN_MIDDLE, 1); time.sleep(0.1)
    for i in range(1, 11):
        r.seat.pointer_events(("move", (630 - 10 * i, 400 - 5 * i))); time.sleep(0.03)
    button(BTN_MIDDLE, 0); time.sleep(0.4); r.settle(); r.frame("3-middle-pan")
    # Zoom with Ctrl+scroll.
    r.log("ctrl scroll zoom", at=[530, 350])
    s = r.seat
    s.raw_key("Ctrl", 1); s.send(s.msg(s.keyboard, 2, struct.pack("<4I", 4, 0, 0, 0))); s.roundtrip(); time.sleep(0.05)
    for _ in range(3): axis(-30); time.sleep(0.05)
    s.raw_key("Ctrl", 0); s.send(s.msg(s.keyboard, 2, struct.pack("<4I", 0, 0, 0, 0))); s.roundtrip()
    time.sleep(0.4); r.settle(); r.frame("4-ctrl-zoom")
    if r.procs[-1].poll() is not None: raise RuntimeError("editor exited")
finally:
    r.close()
