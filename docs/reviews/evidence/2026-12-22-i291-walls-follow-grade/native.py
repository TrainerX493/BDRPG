"""native.py EDITOR PROJECT MAP OUT STEPS.json : real pointer and key input to a disposable project copy on private headless Sway."""
import hashlib, io, json, os, shutil, subprocess, sys, tempfile, time
from pathlib import Path
from PIL import Image
from seat import Seat
HERE = Path(__file__).resolve().parent; SIZE = (1366, 768)
def main(editor, project, map_id, out, steps):
    out = Path(out); shutil.rmtree(out, ignore_errors=True); out.mkdir(parents=True); shutil.copytree(project, out / "project")
    rt = Path(tempfile.mkdtemp(prefix="s.", dir="/tmp")); home = rt / "home"; home.mkdir()
    env = {"PATH": "/usr/bin:/bin", "LANG": "C.UTF-8", "HOME": str(home), "XDG_RUNTIME_DIR": str(rt), "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1",
           "WLR_LIBINPUT_NO_DEVICES": "1", "WLR_RENDERER": "pixman", "XDG_SESSION_TYPE": "wayland", "RUST_LOG": "warn,wgpu=error",
           "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/none", "PULSE_SERVER": f"unix:{rt}/none"}
    log = open(out / "log", "wb"); act = open(out / "actions.jsonl", "w"); procs = []
    def start(*a):
        p = subprocess.Popen(a, env=env, stdin=subprocess.DEVNULL, stdout=log, stderr=log); procs.append(p); return p
    def frame():
        return Image.open(io.BytesIO(subprocess.run(["/usr/bin/grim", "-"], env=env, check=True, capture_output=True, timeout=10).stdout)).convert("RGB")
    def settle(limit=3):
        end, last, same = time.monotonic() + limit, None, 0
        while same < 2 and time.monotonic() < end:
            now = frame().tobytes(); same = same + 1 if now == last else 0; last = now; time.sleep(.08)
    try:
        start("/usr/bin/sway", "-c", str(HERE / "sway.conf"))
        end = time.monotonic() + 15
        while not (s := [p for p in rt.glob("wayland-*") if p.is_socket()]):
            if time.monotonic() > end: raise TimeoutError("sway")
            time.sleep(.05)
        env["WAYLAND_DISPLAY"] = s[0].name; seat = Seat(str(s[0]), SIZE)
        ed = start(editor, str(out / "project"), "--map", map_id, "--scale", "1")
        end = time.monotonic() + 60
        while len(set(frame().resize((64, 36)).get_flattened_data())) < 17:
            if time.monotonic() > end: raise TimeoutError("editor")
            time.sleep(.2)
        settle()
        for step in json.loads(Path(steps).read_text()):
            kind, *a = step; print(json.dumps(step), file=act, flush=True)
            if kind == "click":
                seat.pointer_events(("move", a)); time.sleep(.12); seat.pointer_events(("down",)); time.sleep(.07); seat.pointer_events(("up",)); settle()
            elif kind == "drag":
                seat.pointer_events(("move", a[0:2])); time.sleep(.1); btn = a[4] if len(a) > 4 else 0x110; seat.button(btn, 1)
                for i in range(1, 9):
                    seat.pointer_events(("move", [round(a[0] + (a[2] - a[0]) * i / 8), round(a[1] + (a[3] - a[1]) * i / 8)])); time.sleep(.04)
                seat.button(btn, 0); settle()
            elif kind == "scroll": seat.scroll(a[0:2], a[2]); settle()
            elif kind == "key": seat.key(a[0], ctrl=len(a) > 1); settle(1)
            elif kind == "wait": time.sleep(a[0])
            elif kind == "shot":
                frame().save(out / f"{a[0]}.png")
        print("alive", ed.poll() is None, "project unchanged", all((out / "project" / f.relative_to(project)).read_bytes() == f.read_bytes() for f in Path(project).rglob("*") if f.is_file()))
    finally:
        for p in reversed(procs):
            p.terminate()
            try: p.wait(3)
            except subprocess.TimeoutExpired: p.kill(); p.wait()
        shutil.rmtree(rt, ignore_errors=True)
main(sys.argv[1], Path(sys.argv[2]), *sys.argv[3:])
