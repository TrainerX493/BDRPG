"""#335: set the Preview camera height with real pointer and key input on private headless Sway.

Usage: python3 drive.py EDITOR PROJECT OUT SIDE WxH SCALE CASE
SIDE is before (a "Lower camera" checkbox) or after (Low, High and a number).
Cases: heights (both presets, and by hand after), dismiss (hint, Escape and closing the menu),
title_hint (the longest hint), walk:KEYS (one capture per key, with U for Up,
L for Left and R for Right), input (paint, pan and zoom the Map View), start (one frame).
The input trace, with each capture's hash, is actions.jsonl in OUT.
"""
import hashlib, io, json, shutil, signal, subprocess, sys, tempfile, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "2026-12-22-i314-lower-camera"))
from PIL import Image
from seat import KEYS, Seat

KEYS["6"] = 7  # As in linux/input-event-codes.h.

# Physical pixels per window size and scale, read off the captured frames.
POINTS = json.loads((HERE / "points.json").read_text())


class Run:
    def __init__(self, editor, project, out, size, scale):
        self.size = tuple(map(int, size.split("x")))
        self.points = POINTS[f"{size}@{scale}"]
        self.processes, self.out = [], out
        out.mkdir(parents=True)
        self.project = out / "project"
        shutil.copytree(project, self.project)
        self.manifest = (self.project / "project.json").read_bytes()
        self.rt = Path(tempfile.mkdtemp(prefix="i335.", dir="/tmp"))
        home = out / "home"
        home.mkdir()
        conf = out / "sway.conf"
        conf.write_text(f"xwayland disable\noutput HEADLESS-1 mode {size} scale {scale}\ndefault_border none\n")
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
            self.seat = Seat(str(sock), self.size)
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
        """Three equal frames in a row, so no step or repaint is under way. The height field is left
        out, because its caret blinks."""
        caret = self.points.get("height")
        end, last, same = time.monotonic() + 8, None, 0
        while same < 2:
            if time.monotonic() > end:
                raise TimeoutError("the picture never settled")
            image = self.frame()
            if caret:
                image.paste((0, 0, 0), (caret[0] - 40, caret[1] - 16, caret[0] + 40, caret[1] + 16))
            now = image.tobytes()
            same = same + 1 if now == last else 0
            last = now
            time.sleep(0.1)

    def click(self, point):
        at = self.points[point]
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
            time.sleep(0.1)  # One move per frame, so both builds move by the same amount.
        self.seat.pointer_events((kind + "up",))
        self.settle()


def heights(run, side):
    """Both presets and, after, the number: typed, nudged and dragged from one pose."""
    run.click("play")
    run.click("away")
    run.frame("1-low" if side == "before" else "1-high")  # The view each build starts with.
    run.click("preview")
    run.frame("2-menu")
    if side == "before":
        run.click("lower_camera")
        run.click("away")
        run.frame("3-high")
        return
    run.click("low")
    run.frame("3-low-menu")
    run.click("away")
    run.frame("4-low")
    run.click("preview")
    run.click("height")
    for key in ("0", ".", "6", "6"):  # Where High was before.
        run.key(key)
    run.key("Enter")
    run.frame("5-typed-menu")
    run.click("height")
    run.key("Up")
    run.frame("6-nudged-menu")
    run.key("Down")
    run.key("Enter")
    run.frame("7-nudged-back-menu")
    run.click("away")
    run.frame("8-typed")
    run.click("preview")
    run.drag("", run.points["height"], [-15, 0])
    run.frame("9-dragged-menu")
    run.click("high")
    run.click("away")
    run.frame("10-high-again")


def play_low(run, side):
    """Both builds with the Low view: before starts with it."""
    run.click("play")
    if side == "after":
        run.click("preview")
        run.click("low")
    run.click("away")


def dismiss(run):
    """After only: a hint, Escape while typing, and the map click that closes the menu."""
    run.click("play")
    run.click("empty_cell")  # Paints, so the map keeps its Reload row from here on.
    run.frame("0-painted")
    run.click("preview")
    run.record("hover", point="low")
    run.seat.pointer_events(("move", run.points["low"]))
    time.sleep(1)
    run.settle()
    run.frame("1-low-hint")
    run.click("height")
    run.key("0")
    run.frame("2-typed-0")
    run.key("Escape")
    run.click("empty_cell")  # Floor on floor: nothing to change.
    run.frame("3-escaped")
    run.click("preview")
    run.click("second_cell")
    run.frame("4-closed-by-map-click")
    run.click("second_cell")
    run.frame("5-painted-by-next-click")


def title_hint(run, scale):
    """After only: rest on the menu's title, one row above Low, for its hint."""
    run.click("play")
    run.click("preview")
    x, y = run.points["low"]
    # Below the number, inside the menu's edge, there is no hint.
    for name, rows in (("0-no-hint", 2.6), ("1-hint", -1)):
        at = [x, round(y + rows * 21 * scale)]
        run.record("hover", at=at)
        run.seat.pointer_events(("move", at))
        time.sleep(1)
        run.settle()
        run.frame(name)


def walk(run, side, keys):
    """The first picture of Play in a fresh editor, then one picture per key."""
    play_low(run, side)
    run.frame("00-play")
    for i, key in enumerate(keys, 1):
        run.key({"U": "Up", "L": "Left", "R": "Right"}[key])
        run.frame(f"{i:02}-{key}")


def input_check(run, side):
    """Paint a floor, then pan and zoom the Map View with the walk running."""
    play_low(run, side)
    run.frame("0-play")
    run.key("F", ctrl=True)
    run.click("empty_cell")
    run.frame("1-painted")
    run.drag("middle-", run.points["pan_from"], [90, 60])
    run.frame("2-panned")
    run.seat.pointer_events(("move", run.points["pan_from"]))
    run.record("ctrl+wheel", steps=-40)
    run.seat.ctrl_wheel(-40)
    run.settle()
    run.frame("3-zoomed")


def main():
    editor, project, out = (Path(a).resolve() for a in sys.argv[1:4])
    side, size, scale = sys.argv[4:7]
    case, _, keys = sys.argv[7].partition(":")
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    run = Run(editor, project, out, size, scale)
    try:
        if case == "walk":
            walk(run, side, keys)
        elif case == "heights":
            heights(run, side)
        elif case == "dismiss":
            dismiss(run)
        elif case == "title_hint":
            title_hint(run, float(scale))
        elif case == "input":
            input_check(run, side)
        else:
            run.frame("0-start")
            for point in filter(None, keys.split(",")):
                run.click(point)
                run.frame(point)
        if run.editor.poll() is not None:
            raise RuntimeError("editor exited")
        same = (run.project / "project.json").read_bytes() == run.manifest
        run.record("saved project", unchanged=same)
    finally:
        run.close()
    print(out.name, side, "captured; saved project unchanged:", same)


if __name__ == "__main__":
    main()
