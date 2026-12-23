"""#327: Preview controls by button and by key, with real pointer and key input on private headless Sway.

Usage: python3 drive.py EDITOR PROJECT OUT CASE WIDTHxHEIGHT SCALE
"""
import hashlib, io, json, shutil, signal, subprocess, sys, tempfile, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from PIL import Image
from seat import Seat

# Physical pixels, read off the captured frames, for each window size and scale.
POINTS = json.loads((HERE / "points.json").read_text())


class Run:
    def __init__(self, editor, project, out, size, scale, config=None):
        self.processes, self.out, self.size, self.scale = [], out, size, scale
        self.points = POINTS.get(f"{size[0]}x{size[1]}@{scale}", {})
        out.mkdir(parents=True)
        self.project = out / "project"
        shutil.copytree(project, self.project)
        self.manifest = (self.project / "project.json").read_bytes()
        self.rt = Path(tempfile.mkdtemp(prefix="i327.", dir="/tmp"))
        home = out / "home"
        home.mkdir()
        if config:
            (home / ".config/bdrpg").mkdir(parents=True)
            (home / ".config/bdrpg/shortcuts.conf").write_text(config)
        conf = out / "sway.conf"
        conf.write_text(f"xwayland disable\noutput HEADLESS-1 mode {size[0]}x{size[1]} scale {scale}\ndefault_border none\n")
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
            self.seat = Seat(str(sock), size)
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
        at = self.points[point] if isinstance(point, str) else point
        self.record("click", point=point, at=at)
        self.seat.pointer_events(("move", at))
        time.sleep(0.1)
        self.seat.pointer_events(("down",))
        time.sleep(0.07)
        self.seat.pointer_events(("up",))
        self.settle()

    def key(self, name, ctrl=False, shift=False):
        self.record("key", key=name, ctrl=ctrl, shift=shift)
        self.seat.key(name, ctrl=ctrl, shift=shift)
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


def buttons(run, row=0):
    """The centres of the buttons in a Preview row, left to right, found by their fill."""
    s, image = float(run.scale), run.frame()
    y = round((54 + 21 * row) * s)
    ground, spans = (27, 27, 27), []
    for x in range(run.points["dock"], run.size[0] - 4):
        if image.getpixel((x, y)) == ground:
            continue
        if spans and x - spans[-1][1] <= 4 * s:
            spans[-1][1] = x
        else:
            spans.append([x, x])
    return [[(a + b) // 2, y + round(7 * s)] for a, b in spans if b - a > 20 * s]


def shot(run, name):
    run.seat.pointer_events(("move", run.points["away"]))
    run.settle()
    run.frame(name)


def select(run):
    run.click("outliner")
    run.click("tile")
    shot(run, "0-stopped")


def edit(run):
    """Paint one floor in the closed courtyard, so the walk's map is out of date."""
    run.key("F", ctrl=True)
    run.click("hole")


# Each step: the button's row and place in it, and its key. Reload has a row of its own above.
STEPS = [
    ("1-play", (0, 0), dict(name="Space")),
    ("2-pause", (0, 0), dict(name="Space")),
    ("3-teleport", (0, 2), dict(name="T")),
    ("4-resume", (0, 0), dict(name="Space")),
    ("5-edited", None, None),
    ("6-reload", (0, 0), dict(name="R")),
    ("7-stop", (0, 1), dict(name="K")),
    ("8-play-here", (0, 1), dict(name="Space", shift=True)),
    ("9-stop", (0, 1), dict(name="K")),
]


def walk(run, by_key):
    select(run)
    for name, (row, place), key in ((n, b or (0, 0), k) for n, b, k in STEPS):
        if key is None:
            edit(run)
        elif by_key:
            run.key(**key)
        else:
            run.click(buttons(run, row)[place])
        shot(run, name)


def by_button(run):
    walk(run, False)


def by_key(run):
    walk(run, True)


def stills(run):
    """The control rows as a new user sees them, with the default keys."""
    select(run)
    run.click(buttons(run)[0])
    shot(run, "1-play")
    run.click(buttons(run)[0])
    shot(run, "2-pause")
    run.click(buttons(run)[0])
    edit(run)
    shot(run, "5-edited")
    run.click("edit")
    run.click("shortcuts")
    shot(run, "6-dialog")


def one_by_one(run):
    """Press every key in each state of the walk, where only some have a control to run."""
    select(run)
    keys = [dict(name="Space"), dict(name="Space", shift=True), dict(name="/"), dict(name="R")]
    for state in ["stopped", "playing"]:
        if state == "playing":
            run.click(buttons(run)[0])
            shot(run, "playing")
        for i, key in enumerate(keys):
            run.key(**key)
            shot(run, f"{state}-{i}-{'shift-' if key.get('shift') else ''}{key['name'].replace('/', 'slash')}")


def rebind(run):
    """Give Reload the key J in Edit > Shortcuts, then try the old key and the new one."""
    select(run)
    run.key("Space")
    edit(run)
    shot(run, "1-edited")
    run.click("edit")
    run.click("shortcuts")
    shot(run, "2-dialog")
    run.click("reload_row")
    shot(run, "3-recording")
    run.key("J")
    shot(run, "4-recorded")
    run.click("save")
    shot(run, "5-saved")
    run.key("R")
    shot(run, "6-old-key")
    run.key("J")
    shot(run, "7-new-key")
    run.record("shortcuts.conf", lines=[l for l in (run.out / "home/.config/bdrpg/shortcuts.conf").read_text().splitlines() if l.startswith("Preview")])


def running(run):
    """Keep Shift+Up down to run, and use the keys meanwhile."""
    def hold(down):
        run.record("hold" if down else "release", keys="Shift+Up")
        if down:
            run.seat.raw_key("Shift", 1)
        else:
            run.seat.raw_key("Up", 0)
            run.seat.raw_key("Shift", 0)
        run.seat.modifiers(1 if down else 0)
        if down:
            run.seat.raw_key("Up", 1)
        run.seat.roundtrip()
        time.sleep(0.35)

    def tap(name):
        run.record("key while Shift+Up is down", key=name)
        run.seat.raw_key(name, 1)
        run.seat.roundtrip()
        time.sleep(0.05)
        run.seat.raw_key(name, 0)
        run.seat.roundtrip()
        run.settle()

    select(run)
    run.key("Space")
    hold(True)
    tap("Space")
    shot(run, "1-space-while-running")
    hold(False)
    run.key("Space")
    for i, name in ((2, "/"), (3, "R")):
        edit(run) if i == 2 else run.key("Z", ctrl=True)
        shot(run, f"{i}-edited")
        hold(True)
        tap(name)
        hold(False)
        shot(run, f"{i}-{name.replace('/', 'slash')}-while-running")


def typing(run):
    """The same keys go to a focused text field, and to a dialog, not to Preview."""
    select(run)
    run.click("find")
    for key in ["R", "/", "Space", "K"]:
        run.key(key)
    shot(run, "1-find")
    run.key("Escape")
    run.key("Space")
    shot(run, "2-after-esc")


def input_check(run):
    """Paint a floor, then pan and zoom the Map View with the walk running."""
    run.click(buttons(run)[0])
    edit(run)
    shot(run, "1-painted")
    run.drag("middle-", [600, 600], [90, 60])
    shot(run, "2-panned")
    run.seat.pointer_events(("move", [600, 600]))
    run.record("ctrl+wheel", steps=-40)
    run.seat.ctrl_wheel(-40)
    run.settle()
    shot(run, "3-zoomed")


def main():
    editor, project, out = (Path(a).resolve() for a in sys.argv[1:4])
    case, size, scale = sys.argv[4:]
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    # Stop and Teleport have no key until the user gives them one. The unchanged editor would refuse the file.
    config = "Preview stop=K\nPreview teleport=T\n" if case in ("by_key", "by_button") and "after" in editor.name else None
    run = Run(editor, project, out, tuple(map(int, size.split("x"))), scale, config)
    try:
        globals()[case](run)
        if run.editor.poll() is not None:
            raise RuntimeError("editor exited")
        same = (run.project / "project.json").read_bytes() == run.manifest
        run.record("saved project", unchanged=same)
    finally:
        run.close()
    print(case, size, scale, "captured; saved project unchanged:", same)


if __name__ == "__main__":
    main()
