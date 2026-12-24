"""#118 real-input check on private headless Sway: hold Up, tap, change pace with Shift, hold into the wall."""
import hashlib, io, json, shutil, signal, subprocess, sys, tempfile, time
from pathlib import Path
from PIL import Image
from seat import Seat

HERE = Path(__file__).resolve().parent
SIZE = (1366, 768)
POINTS = json.loads((HERE / "points.json").read_text()) if (HERE / "points.json").exists() else {}


class Run:
    def __init__(self, side, case):
        self.processes, self.rt = [], None
        self.out = HERE / "runs" / f"{side}-{case}"
        self.out.mkdir(parents=True)
        shutil.copytree(HERE / "abbey", self.out / "project")
        self.rt = Path(tempfile.mkdtemp(prefix="i118.", dir="/tmp"))
        home = self.out / "home"
        home.mkdir()
        self.env = {
            "PATH": "/usr/bin", "LANG": "C.UTF-8", "HOME": str(home), "XDG_RUNTIME_DIR": str(self.rt),
            "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1", "WLR_LIBINPUT_NO_DEVICES": "1",
            "WLR_RENDERER": "pixman", "XDG_SESSION_TYPE": "wayland", "RUST_LOG": "warn,wgpu=error",
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.rt}/none", "PULSE_SERVER": f"unix:{self.rt}/none",
        }
        self.start("/usr/bin/sway", "-c", str(HERE / "sway.conf"))
        sock = self.until(lambda: next((p for p in self.rt.glob("wayland-*") if p.is_socket()), None), 15, "Sway")
        self.env["WAYLAND_DISPLAY"] = sock.name
        self.seat = Seat(str(sock), SIZE)
        self.start(str(HERE / f"editor-{side}"), str(self.out / "project"), "--scale", "1", "--color-elevations", "on")
        self.until(lambda: len(set(self.frame().resize((64, 36)).get_flattened_data())) > 16, 120, "first frame")
        self.settle()

    def start(self, *argv):
        with (self.out / (Path(argv[0]).name + ".log")).open("wb") as log:
            p = subprocess.Popen(argv, env=self.env, cwd=self.out, stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
        self.processes.append(p)
        return p

    def record(self, event, **data):
        with (self.out / "actions.jsonl").open("a") as f:
            print(json.dumps(dict(ms=time.monotonic_ns() // 1_000_000, event=event, **data)), file=f)

    def close(self):
        for p in reversed(self.processes):
            p.terminate()
            try:
                p.wait(5)
            except subprocess.TimeoutExpired:
                p.kill(); p.wait()
        if hasattr(self, "seat"):
            self.seat.sock.close()
        shutil.rmtree(self.rt)

    @staticmethod
    def until(test, seconds, what):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if got := test():
                return got
            time.sleep(0.05)
        raise TimeoutError(f"no {what} within {seconds} s")

    def frame(self, name=None, area=None):
        # ppm skips compression, so samples come quickly.
        area = ["-g", "{},{} {}x{}".format(*area)] if area else []
        raw = subprocess.run(["/usr/bin/grim", "-t", "ppm", *area, "-"], env=self.env, check=True, capture_output=True, timeout=20).stdout
        image = Image.open(io.BytesIO(raw)).convert("RGB")
        if name:
            image.save(self.out / f"{name}.png")
            self.record("capture", name=name, sha256=hashlib.sha256((self.out / f"{name}.png").read_bytes()).hexdigest())
        return image

    def settle(self):
        end, last, same = time.monotonic() + 4, None, 0
        while same < 3 and time.monotonic() < end:
            now = self.frame().tobytes()
            same = same + 1 if now == last else 0
            last = now
            time.sleep(0.1)

    def click(self, at):
        self.record("click", at=at)
        self.seat.pointer_events(("move", at))
        time.sleep(0.1)
        self.seat.pointer_events(("down",))
        time.sleep(0.07)
        self.seat.pointer_events(("up",))
        self.settle()

    def hold(self, key, down):
        self.record("down" if down else "up", key=key)
        self.seat.hold(key, down)

    def tap(self, key):
        self.hold(key, True)
        time.sleep(0.06)
        self.hold(key, False)
        self.settle()

    def watch(self, seconds, into):
        """Sample the Preview dock and record when each frame was taken."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            at = time.monotonic_ns() // 1_000_000
            into.append((at, self.frame(area=POINTS["dock"])))


def look(run, _):
    run.frame("start")


def manual(run, _):
    """One press at a time: a reference picture for every Tile Space, then the wall."""
    run.click(POINTS["play"]); run.frame("at0")
    for i in range(1, 9):
        run.tap("Up"); run.frame(f"at{i}")


def finish(run, seen):
    folder = run.out / "frames"; folder.mkdir()
    for i, (at, image) in enumerate(seen):
        image.save(folder / f"{i:04}.png")
        run.record("frame", i=i, at=at)


def hold(run, seen):
    run.click(POINTS["play"])
    run.hold("Up", True); run.watch(6, seen)
    run.frame("held-6s")
    run.hold("Up", False); run.settle(); run.watch(1, seen)
    run.frame("released")


def early(run, seen):
    """Let go partway, wait, then tap once."""
    run.click(POINTS["play"])
    run.hold("Up", True); run.watch(0.7, seen)
    run.hold("Up", False); run.watch(1.2, seen); run.frame("released")
    run.tap("Up"); run.frame("tapped")


def pace(run, seen):
    run.click(POINTS["play"])
    run.hold("Up", True); run.watch(0.8, seen)
    run.hold("Shift", True); run.watch(0.5, seen)
    run.hold("Shift", False); run.watch(3, seen)
    run.hold("Shift", True); run.watch(1.5, seen)
    run.hold("Up", False); run.hold("Shift", False); run.settle(); run.watch(0.5, seen)
    run.frame("released")


def turn(run, seen):
    """Turning ends the walk even with Up still down; a fresh press starts it again."""
    run.click(POINTS["play"])
    run.hold("Up", True); run.watch(0.4, seen)
    run.hold("Right", True); time.sleep(0.06); run.hold("Right", False); run.watch(1.5, seen)
    run.settle(); run.frame("turned-up-still-down")
    run.hold("Up", False)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    case, side = sys.argv[1:]
    run, seen = Run(side, case), []
    try:
        globals()[case](run, seen)
        if seen:
            finish(run, seen)
    finally:
        run.close()
    print(case, side, "captured", len(seen), flush=True)
