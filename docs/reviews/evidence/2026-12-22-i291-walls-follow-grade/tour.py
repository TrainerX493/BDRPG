"""tour.py EDITOR PROJECT MAP TOUR.json OUT_DIR : record one scripted Preview walk on a private headless Sway."""
import os, shutil, subprocess, sys, tempfile, time
from pathlib import Path
HERE = Path(__file__).resolve().parent
def main(editor, project, map_id, tour, out):
    rt = Path(tempfile.mkdtemp(prefix="s.", dir="/tmp")); home = rt / "home"; home.mkdir()
    env = {"PATH": "/usr/bin:/bin", "LANG": "C.UTF-8", "HOME": str(home), "XDG_RUNTIME_DIR": str(rt),
           "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1", "WLR_LIBINPUT_NO_DEVICES": "1", "WLR_RENDERER": "pixman",
           "XDG_SESSION_TYPE": "wayland", "RUST_LOG": "warn,wgpu=error", "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/none", "PULSE_SERVER": f"unix:{rt}/none"}
    log = open(str(out) + ".log", "wb")
    sway = subprocess.Popen(["/usr/bin/sway", "-c", str(HERE / "sway.conf")], env=env, stdin=subprocess.DEVNULL, stdout=log, stderr=log)
    try:
        end = time.monotonic() + 15
        while not (s := [p for p in rt.glob("wayland-*") if p.is_socket()]):
            if time.monotonic() > end: raise TimeoutError("sway")
            time.sleep(.05)
        env["WAYLAND_DISPLAY"] = s[0].name
        r = subprocess.run([editor, project, "--map", map_id, "--size", "1366x768", "--scale", "1", "--color-elevations", "on", "--tour", tour, out],
                           env=env, stdin=subprocess.DEVNULL, stdout=log, stderr=log, timeout=900)
        print(out, "exit", r.returncode, len(list(Path(out).glob("*.png"))) if Path(out).exists() else 0)
    finally:
        sway.terminate()
        try: sway.wait(3)
        except subprocess.TimeoutExpired: sway.kill(); sway.wait()
        shutil.rmtree(rt, ignore_errors=True)
main(*map(str, sys.argv[1:]))
