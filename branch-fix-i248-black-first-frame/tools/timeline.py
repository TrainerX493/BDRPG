"""timeline.py OUT EDITOR [ENV=VAL ...]: no input; save a frame every 0.5 s for 8 s."""
import sys, time
sys.path.insert(0, "HARNESS/tools")
from run115 import Run
out, editor, *envs = sys.argv[1:]
r = Run(out)
for e in envs:
    k, v = e.split("=", 1); r.env[k] = v
try:
    r.sway(); r.start(*(["/tmp/slow.sh"] if "SLOW" in r.env else []), editor, str(r.project), "--map", "1", "--scale", "1")
    for i in range(17):
        r.frame(f"t{i*5:03d}"); time.sleep(0.5 - 0.0)
finally:
    r.close()
