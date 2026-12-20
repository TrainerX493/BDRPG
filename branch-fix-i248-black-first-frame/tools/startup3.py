"""startup3.py OUT EDITOR [ENV=VAL ...]: no input; log grey/black/editor transitions for 14 s."""
import sys, time
sys.path.insert(0, "HARNESS/tools")
from run115 import Run
out, editor, *envs = sys.argv[1:]
r = Run(out); seq = []
for e in envs:
    k, v = e.split("=", 1); r.env[k] = v
try:
    r.sway(); r.start(*(["/tmp/slow.sh"] if "SLOW" in r.env else []), editor, str(r.project), "--map", "1", "--scale", "1")
    end = time.monotonic() + 14
    while time.monotonic() < end:
        img, c = r.frame(); top = sorted(img.getcolors(1 << 21), reverse=True)[0][1]
        s = "gray" if top == (63, 63, 63) else "black" if c < 12 else "editor" if c > 100 else f"other{top}/{c}"
        if not seq or seq[-1][1] != s:
            seq.append((r.t(), s)); r.frame(f"{len(seq):02d}-{s}")
finally:
    r.close()
print(seq, flush=True)
