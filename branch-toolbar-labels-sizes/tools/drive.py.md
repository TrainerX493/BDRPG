# drive.py

```
"""Click the renamed toolbar controls with Sway's virtual pointer and keyboard."""
import hashlib, io, json, shutil, subprocess, sys, tempfile, time
from pathlib import Path
from PIL import Image
sys.path.insert(0, str(Path(__file__).resolve().parent))
from seat import Seat

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
SIZE = (1366, 768)
EDITOR = Path(sys.argv[1]).resolve()
OUT = ROOT / sys.argv[2]
POINTS = {"draw_size": (910, 34), "steps": (612, 34), "zoom_in": (263, 34), "zoom_out": (282, 34),
          "auto_wall": (534, 34), "field": (385, 34)}


class Run:
    def __init__(self):
        self.procs, self.rt = [], None

    def open(self):
        OUT.mkdir(parents=True)
        self.project = OUT / "fixture"
        shutil.copytree(ROOT / "fixture", self.project)
        self.rt = Path(tempfile.mkdtemp(prefix="tb.", dir="/tmp"))
        (OUT / "home").mkdir()
        self.env = {"PATH": "/usr/bin", "LANG": "C.UTF-8", "HOME": str(OUT / "home"), "XDG_RUNTIME_DIR": str(self.rt),
                    "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1", "WLR_LIBINPUT_NO_DEVICES": "1",
                    "WLR_RENDERER": "pixman", "XDG_SESSION_TYPE": "wayland", "RUST_LOG": "warn,wgpu=error",
                    "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.rt}/none", "PULSE_SERVER": f"unix:{self.rt}/none"}
        self.start("/usr/bin/sway", "-c", str(HERE / "sway.conf"))
        sock = self.until(lambda: next((p for p in self.rt.glob("wayland-*") if p.is_socket()), None), 15, "Sway")
        self.env["WAYLAND_DISPLAY"] = sock.name
        self.seat = Seat(str(sock), SIZE)
        self.start(str(EDITOR), "fixture", "--map", "1", "--scale", "1")
        self.until(lambda: len(set(self.frame().resize((64, 36)).get_flattened_data())) > 16, 90, "first frame")
        time.sleep(1)
        self.settle()

    def start(self, *argv):
        log = (OUT / (Path(argv[0]).name + ".log")).open("wb")
        p = subprocess.Popen(argv, env=self.env, cwd=OUT, stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
        self.procs.append(p)
        self.record("start", argv=list(argv))
        return p

    def record(self, event, **data):
        with (OUT / "actions.jsonl").open("a") as f:
            print(json.dumps(dict(ns=time.monotonic_ns(), event=event, **data)), file=f)

    def close(self):
        for p in reversed(self.procs):
            p.terminate()
            try:
                p.wait(5)
            except subprocess.TimeoutExpired:
                p.kill(); p.wait()
        if self.rt:
            shutil.rmtree(self.rt)

    @staticmethod
    def until(test, seconds, what):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if got := test():
                return got
            time.sleep(0.05)
        raise TimeoutError(what)

    def frame(self, name=None):
        png = subprocess.run(["/usr/bin/grim", "-"], env=self.env, check=True, capture_output=True, timeout=10).stdout
        if name:
            (OUT / f"{name}.png").write_bytes(png)
            self.record("capture", name=name, sha256=hashlib.sha256(png).hexdigest())
        return Image.open(io.BytesIO(png)).convert("RGB")

    def settle(self):
        end, last, same = time.monotonic() + 3, None, 0
        while same < 2 and time.monotonic() < end:
            now = self.frame().tobytes()
            same = same + 1 if now == last else 0
            last = now
            time.sleep(0.1)

    def click(self, name):
        at = POINTS[name]
        self.record("click", target=name, at=at)
        self.seat.pointer_events(("move", at))
        time.sleep(0.1)
        self.seat.pointer_events(("down",))
        time.sleep(0.07)
        self.seat.pointer_events(("up",))
        time.sleep(0.2)
        self.seat.pointer_events(("move", (700, 400)))
        self.settle()


run = Run()
try:
    run.open()
    run.frame("00-start")
    for i in range(1, 4):
        run.click("draw_size")
        run.frame(f"0{i}-draw-size-click-{i}")
    run.click("steps")
    run.frame("04-ramps")
    run.click("steps")
    run.frame("05-steps-again")
    run.click("zoom_in")
    run.frame("06-zoom-in")
    run.click("zoom_out")
    run.frame("07-zoom-out")
    run.click("auto_wall")
    run.frame("08-auto-wall-on")
    run.click("field")
    run.record("type", keys="End, Backspace x5, -1.2, Enter")
    run.seat.key("End")
    for _ in range(5):
        run.seat.key("Backspace")
    for c in "-1.2":
        run.seat.key(c)
    run.seat.key("Enter")
    run.settle()
    run.frame("09-elevation-minus-1.2")
finally:
    run.close()
print("done")
```
