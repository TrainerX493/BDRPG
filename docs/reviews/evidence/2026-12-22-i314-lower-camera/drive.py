"""#314: Play in Preview with real pointer and key input on private headless Sway.

Usage: python3 drive.py EDITOR PROJECT OUT CASE
Cases: menu, compact (menu on a 1.5x display), input (paint, pan and zoom the Map View),
open (Play here, then a second project), hold (keep Up down to the wall), or walk:KEYS, one capture per key, with U for Up,
L for Left and R for Right.
"""
import hashlib, io, json, shutil, signal, subprocess, sys, tempfile, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from PIL import Image
from seat import Seat

SIZE = (1366, 768)
# Physical pixels at 1366x768, read off the captured frames. points.json holds them per scale.
POINTS = json.loads((Path(__file__).resolve().parent / "points.json").read_text())


class Run:
    def __init__(self, editor, project, out, scale="1"):
        self.processes, self.out, self.scale = [], out, scale
        out.mkdir(parents=True)
        self.project = out / "project"
        shutil.copytree(project, self.project)
        self.manifest = (self.project / "project.json").read_bytes()
        self.rt = Path(tempfile.mkdtemp(prefix="i314.", dir="/tmp"))
        home = out / "home"
        home.mkdir()
        conf = out / "sway.conf"
        conf.write_text(f"xwayland disable\noutput HEADLESS-1 mode {SIZE[0]}x{SIZE[1]} scale {scale}\ndefault_border none\n")
        self.env = {
            "PATH": "/usr/bin", "LANG": "C.UTF-8", "HOME": str(home), "XDG_RUNTIME_DIR": str(self.rt),
            "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1", "WLR_LIBINPUT_NO_DEVICES": "1",
            "WLR_RENDERER": "pixman", "XDG_SESSION_TYPE": "wayland", "RUST_LOG": "warn,wgpu=error",
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.rt}/none", "PULSE_SERVER": f"unix:{self.rt}/none",
        }
        try:
            self.start("/usr/bin/sway", "-c", str(conf))
            sock = self.until(lambda: next((p for p in self.rt.glob("wayland-*") if p.is_socket()), None), 15, "Sway")
            self.env["WAYLAND_DISPLAY"] = sock.name
            self.seat = Seat(str(sock), SIZE)
            self.editor = self.start(str(editor), str(self.project), "--map", "1")
            self.until(lambda: len(self.frame().resize((64, 36)).getcolors(4096)) > 16, 90, "first editor frame")
            self.settle()
        except BaseException:
            self.close()
            raise

    def start(self, *argv):
        log = (self.out / (Path(argv[0]).name + ".log")).open("wb")
        p = subprocess.Popen(argv, env=self.env, cwd=self.out, stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
        log.close()
        self.processes.append(p)
        self.record("start", program=Path(argv[0]).name)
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
                p.kill()
                p.wait()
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

    def frame(self, name=None):
        png = subprocess.run(["/usr/bin/grim", "-"], env=self.env, check=True, capture_output=True, timeout=20).stdout
        if name:
            (self.out / f"{name}.png").write_bytes(png)
            self.record("capture", name=name, sha256=hashlib.sha256(png).hexdigest())
        return Image.open(io.BytesIO(png)).convert("RGB")

    def settle(self):
        """Three equal frames in a row, so no step or repaint is still under way."""
        end, last, same = time.monotonic() + 6, None, 0
        while same < 2:
            if time.monotonic() > end:
                raise TimeoutError("the picture never settled")
            now = self.frame().tobytes()
            same = same + 1 if now == last else 0
            last = now
            time.sleep(0.12)

    def click(self, point):
        at = POINTS[self.scale][point] if isinstance(point, str) else point
        self.record("click", point=point, at=at)
        self.seat.pointer_events(("move", at))
        time.sleep(0.1)
        self.seat.pointer_events(("down",))
        time.sleep(0.07)
        self.seat.pointer_events(("up",))
        self.settle()

    def key(self, name, ctrl=False):
        self.record("key", key=name, ctrl=ctrl)
        self.seat.key(name, ctrl=ctrl)
        self.settle()

    def drag(self, kind, start, delta, steps=12):
        self.record(kind or "left", drag_from=start, by=delta)
        self.seat.pointer_events(("move", start))
        time.sleep(0.1)
        self.seat.pointer_events((kind + "down",))
        time.sleep(0.2)
        for i in range(1, steps + 1):
            self.seat.pointer_events(("move", [s + d * i // steps for s, d in zip(start, delta)]))
            time.sleep(0.1)  # One move per frame, so both builds pan by the same amount.
        self.seat.pointer_events((kind + "up",))
        self.settle()


def walk(run, keys):
    """The first picture of Play in a fresh editor, then one picture per key."""
    run.click("play")
    run.click("away")
    run.frame("00-play")
    for i, key in enumerate(keys, 1):
        run.key({"U": "Up", "L": "Left", "R": "Right"}[key])
        run.frame(f"{i:02}-{key}")


def menu(run):
    """The checkbox as it starts, one click on it, Stop, Play, and one click back."""
    run.click("play")
    run.click("away")
    run.frame("0-start")
    run.click("preview")
    run.frame("1-menu-open")
    run.click("lower_camera")
    run.click("away")
    run.frame("2-toggled")
    run.click("stop")
    run.click("play")
    run.click("away")
    run.frame("3-stop-and-play")
    run.click("preview")
    run.click("lower_camera")
    run.click("away")
    run.frame("4-toggled-back")


def open_other(run):
    """Play here in a fresh editor, uncheck the box, open another project and look again."""
    shutil.copytree(run.project, run.out / "bob")
    run.click("outliner")
    run.click("first_tile")
    run.click("play_here")
    run.click("away")
    run.frame("0-play-here")
    run.click("preview")
    run.click("lower_camera")
    run.click("away")
    run.frame("1-toggled")
    run.key("O", ctrl=True)
    for key in "BOB":
        run.key(key)
    run.key("Enter")
    run.click("play")
    run.click("away")
    run.frame("2-play-in-other-project")
    run.click("preview")
    run.frame("3-menu-in-other-project")


def hold(run):
    """Keep Up down until the walk reaches a wall and bumps it, then let go."""
    run.click("play")
    run.click("away")
    run.record("hold", key="Up", seconds=6)
    run.seat.raw_key("Up", 1)
    run.seat.roundtrip()
    time.sleep(6)
    run.seat.raw_key("Up", 0)
    run.seat.roundtrip()
    run.settle()
    run.frame("0-held-to-the-wall")


def input_check(run):
    """Paint a floor, then pan and zoom the Map View with the walk running."""
    run.click("play")
    run.frame("0-play")
    run.key("F", ctrl=True)
    run.click("empty_cell")
    run.frame("1-painted")
    run.drag("middle-", POINTS[run.scale]["pan_from"], [90, 60])
    run.frame("2-panned")
    run.seat.pointer_events(("move", POINTS[run.scale]["pan_from"]))
    run.record("ctrl+wheel", steps=-40)
    run.seat.ctrl_wheel(-40)
    run.settle()
    run.frame("3-zoomed")


def main():
    editor, project, out = (Path(a).resolve() for a in sys.argv[1:4])
    case, _, keys = sys.argv[4].partition(":")
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    run = Run(editor, project, out, "1.5" if case == "compact" else "1")
    try:
        if case == "walk":
            walk(run, keys)
        else:
            {"menu": menu, "compact": menu, "input": input_check, "open": open_other, "hold": hold}[case](run)
        if run.editor.poll() is not None:
            raise RuntimeError("editor exited")
        same = (run.project / "project.json").read_bytes() == run.manifest
        run.record("saved project", unchanged=same)
    finally:
        run.close()
    print(case, "captured; saved project unchanged:", same)


if __name__ == "__main__":
    main()
