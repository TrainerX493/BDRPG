"""idlecpu.py OUT EDITOR: CPU seconds the editor uses from 4 s to 12 s with no input."""
import sys, time, os
sys.path.insert(0, "HARNESS/tools")
from run115 import Run
out, editor = sys.argv[1:]
r = Run(out)
def cpu(pid):
    f = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
    return (int(f[11]) + int(f[12])) / os.sysconf("SC_CLK_TCK")
try:
    r.sway(); p = r.start(editor, str(r.project), "--map", "1", "--scale", "1")
    time.sleep(4); a = cpu(p.pid); time.sleep(8); b = cpu(p.pid)
    print(f"{editor.rsplit('/',1)[1]}: {b-a:.2f} CPU s over 8 s idle", flush=True)
finally:
    r.close()
