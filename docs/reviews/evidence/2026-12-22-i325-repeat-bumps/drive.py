"""#325 real-input check on private headless Sway, adapted from the #118 drive.py: hold Up into a door that is too low, hold Down into a wall, hold Down with a clear step."""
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
        shutil.copytree(HERE / "low", self.out / "project")
        self.rt = Path(tempfile.mkdtemp(prefix="i325.", dir="/tmp"))
        home = self.out / "home"
        home.mkdir()
        self.env = {
            "PATH": "/usr/bin", "LANG": "C.UTF-8", "HOME": str(home), "XDG_RUNTIME_DIR": str(self.rt),
            "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1", "WLR_LIBINPUT_NO_DEVICES": "1",
            "WLR_RENDERER": "gles2", "WLR_NO_HARDWARE_CURSORS": "1", "WGPU_BACKEND": "vulkan", "VK_DRIVER_FILES": "/usr/share/vulkan/icd.d/intel_icd.json", "XDG_SESSION_TYPE": "wayland", "RUST_LOG": "warn,wgpu=error",
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.rt}/none", "PULSE_SERVER": f"unix:{self.rt}/none",
        }
        self.start("/usr/bin/sway", "-c", str(HERE / "sway.conf"))
        sock = self.until(lambda: next((p for p in self.rt.glob("wayland-*") if p.is_socket()), None), 15, "Sway")
        self.env["WAYLAND_DISPLAY"] = sock.name
        self.seat = Seat(str(sock), SIZE)
        self.start(str(HERE / f"editor-{side}"), str(self.out / "project"), "--scale", "1", "--color-elevations", "on")
        self.until(lambda: len(set(self.frame().resize((64, 36)).get_flattened_data())) > 16, 40, "first frame")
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



def rest(run, name):
    """Move the pointer off the dock, settle, and keep the resting picture the samples are compared with."""
    run.settle(); run.frame(name)
    return run.frame(area=POINTS["dock"])


def door(run):
    """Two steps to #242, then hold Up into Door #1, which is 1 mm too low."""
    run.click(POINTS["play"]); run.tap("Up"); run.tap("Up"); run.tap("Up")
    still = rest(run, "still")
    return still, "Up"


def back(run):
    """Hold Down at Start, against the wall behind it."""
    run.click(POINTS["play"]); run.tap("Down")
    return rest(run, "still"), "Down"


def clear(run):
    """Hold Down two steps in: one step back, no more."""
    run.click(POINTS["play"]); run.tap("Up"); run.tap("Up")
    return rest(run, "still"), "Down"


def main():
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    case, side = sys.argv[1:]
    run, seen = Run(side, case), []
    try:
        still, key = globals()[case](run)
        run.hold(key, True); begin = time.monotonic_ns() // 1_000_000
        run.watch(3, seen)
        run.hold(key, False); end = time.monotonic_ns() // 1_000_000
        run.watch(1, seen)
        run.settle(); run.frame("released")
        (run.out / "frames").mkdir()
        nudges, leaning, settled = [], False, None
        picture = lambda image: image.crop((8, 25, 352, 219))
        for i, (at, image) in enumerate(seen):
            image.save(run.out / "frames" / f"{i:04}.png"); run.record("frame", i=i, at=at)
            moved = picture(image).tobytes() != picture(still).tobytes()
            if moved and not leaning:
                nudges.append(at - begin)
            leaning = moved
        result = dict(case=case, side=side, key=key, held_ms=end - begin, samples=len(seen), left_rest_at_ms=nudges,
                      gaps_ms=[b - a for a, b in zip(nudges, nudges[1:])], back_at_rest=not leaning)
        with (HERE / "timeline.jsonl").open("a") as f:
            print(json.dumps(result), file=f)
        print(json.dumps(result), flush=True)
    finally:
        run.close()


if __name__ == "__main__":
    main()
