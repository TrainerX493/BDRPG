"""Acceptance: View -> Compare with map -> B1F Gallery, then Show off. Points passed as JSON argv[2]."""
import sys, time, json
sys.path.insert(0, "HARNESS/tools")
from run115 import Run, EDITOR
out = sys.argv[1]; steps = json.loads(sys.argv[2])
r = Run(out)
try:
    r.sway(); r.start(str(EDITOR), str(r.project), "--map", "1", "--scale", "1", *sys.argv[3:])
    end = time.monotonic() + 30
    while r.frame()[1] < 100 and time.monotonic() < end: pass
    time.sleep(1); r.settle(); r.frame("00-start")
    for i, (kind, at, name) in enumerate(steps, 1):
        (r.click if kind == "click" else r.move)(tuple(at))
        time.sleep(0.5); r.settle(); r.frame(f"{i:02d}-{name}")
    if r.procs[-1].poll() is not None: raise RuntimeError("editor exited")
finally:
    r.close()
