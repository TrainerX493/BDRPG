# capture.py

```
"""Paired --capture stills of the toolbar on a private headless Sway."""
import os, shutil, subprocess, sys, tempfile, time
from pathlib import Path
HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
EDITORS = {"before": Path(sys.argv[1]), "after": Path(sys.argv[2])}
OUT = ROOT / "stills"
OUT.mkdir(exist_ok=True)
rt = Path(tempfile.mkdtemp(prefix="cap.", dir="/tmp"))
env = {"PATH": "/usr/bin", "LANG": "C.UTF-8", "HOME": str(ROOT / "home"), "XDG_RUNTIME_DIR": str(rt),
       "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1", "WLR_LIBINPUT_NO_DEVICES": "1",
       "WLR_RENDERER": "pixman", "XDG_SESSION_TYPE": "wayland", "RUST_LOG": "warn,wgpu=error"}
(ROOT / "home").mkdir(exist_ok=True)
sway = subprocess.Popen(["/usr/bin/sway", "-c", str(HERE / "sway.conf")], env=env, stdout=open(ROOT / "sway.log", "wb"), stderr=subprocess.STDOUT)
try:
    for _ in range(300):
        socks = [p for p in rt.glob("wayland-*") if p.is_socket()]
        if socks: break
        time.sleep(0.05)
    env["WAYLAND_DISPLAY"] = socks[0].name
    cases = [("s1-e0", "1", "0"), ("s15-e0", "1.5", "0"), ("s1-exact", "1", "-11.7"), ("s15-exact", "1.5", "-11.7"), ("s1-widest", "1", "-119.9"), ("s15-widest", "1.5", "-119.9")]
    for side, editor in EDITORS.items():
      for size in ("1366x768", "1280x720"):
        for name, scale, elevation in cases:
            png = OUT / f"{side}-{size}-{name}.png"
            r = subprocess.run([str(editor), "fixture", "--capture", str(png), "--size", size, "--scale", scale,
                                "--map", "1", "--elevation", elevation, "--theme", "dark"],
                               env=env, cwd=ROOT, capture_output=True, timeout=120)
            print(side, size, name, r.returncode, r.stderr.decode()[-300:], flush=True)
finally:
    sway.terminate(); sway.wait(5); shutil.rmtree(rt)
```
