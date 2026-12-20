"""Private headless Sway + PR #115 editor on a disposable Strata copy. Usage: run115.py OUT_DIR MODE"""
import hashlib, io, json, shutil, subprocess, sys, tempfile, time
from pathlib import Path
from PIL import Image
sys.path.insert(0, "HARNESS")
from seat import Seat

EDITOR = Path.home() / ".cache/bdrpg/worktrees/pr115-9388ac2/desktop/target/release/bdrpg-editor"
SEED = Path("HARNESS/strata-seed/project.json")
SIZE = (1280, 720)

class Run:
    def __init__(self, out):
        self.out = Path(out); self.out.mkdir(parents=True)
        self.procs = []; self.t0 = time.monotonic()
        self.project = self.out / "project"; self.project.mkdir()
        shutil.copy(SEED, self.project / "project.json")
        self.rt = Path(tempfile.mkdtemp(prefix="s.", dir="/tmp"))
        home = self.out / "home"; home.mkdir()
        self.env = {"PATH": "/usr/bin", "LANG": "C.UTF-8", "HOME": str(home), "XDG_RUNTIME_DIR": str(self.rt),
            "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1", "WLR_LIBINPUT_NO_DEVICES": "1",
            "WLR_RENDERER": "pixman", "XDG_SESSION_TYPE": "wayland",
            "RUST_LOG": "warn,wgpu=error,bevy_render::renderer=info,bevy_winit=info",
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.rt}/none", "PULSE_SERVER": f"unix:{self.rt}/none"}
    def t(self): return round(time.monotonic() - self.t0, 3)
    def log(self, event, **d):
        with (self.out / "actions.jsonl").open("a") as f: print(json.dumps(dict(t=self.t(), event=event, **d)), file=f)
    def start(self, *argv):
        lf = (self.out / (Path(argv[0]).name + ".log")).open("wb")
        p = subprocess.Popen(argv, env=self.env, cwd=self.out, stdin=subprocess.DEVNULL, stdout=lf, stderr=lf, start_new_session=True)
        lf.close(); self.procs.append(p); self.log("start", argv=[str(a) for a in argv], pid=p.pid); return p
    def sway(self):
        self.start("/usr/bin/sway", "-c", "HARNESS/sway.conf")
        end = time.monotonic() + 15
        while time.monotonic() < end:
            s = next((p for p in self.rt.glob("wayland-*") if p.is_socket()), None)
            if s: break
            time.sleep(0.05)
        self.env["WAYLAND_DISPLAY"] = s.name
        self.seat = Seat(str(s), SIZE)
    def frame(self, name=None):
        png = subprocess.run(["/usr/bin/grim", "-"], env=self.env, check=True, capture_output=True, timeout=10).stdout
        img = Image.open(io.BytesIO(png)).convert("RGB")
        colors = len(set(img.resize((64, 36)).get_flattened_data()))
        if name:
            (self.out / f"{name}.png").write_bytes(png)
            self.log("capture", name=name, colors=colors, sha256=hashlib.sha256(png).hexdigest())
        return img, colors
    def settle(self, limit=3):
        end, last, same = time.monotonic() + limit, None, 0
        while same < 2 and time.monotonic() < end:
            now = self.frame()[0].tobytes(); same = same + 1 if now == last else 0; last = now; time.sleep(0.1)
    def click(self, at, hold=0.07, pre=0.15):
        self.log("click", at=at)
        self.seat.pointer_events(("move", at)); time.sleep(pre)
        self.seat.pointer_events(("down",)); time.sleep(hold)
        self.seat.pointer_events(("up",)); time.sleep(0.2); self.settle()
    def move(self, at):
        self.log("move", at=at); self.seat.pointer_events(("move", at)); time.sleep(0.3); self.settle()
    def close(self):
        for p in reversed(self.procs):
            p.terminate()
            try: p.wait(5)
            except subprocess.TimeoutExpired: p.kill(); p.wait()
            self.log("reaped", pid=p.pid, status=p.returncode)
        shutil.rmtree(self.rt, ignore_errors=True)
        same = (self.project / "project.json").read_bytes() == SEED.read_bytes()
        self.log("project unchanged", value=same)
