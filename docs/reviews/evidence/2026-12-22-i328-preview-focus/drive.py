"""#328: focus loss, Reload and click-to-resume in Preview, with real compositor input on private headless Sway.

Usage: python3 drive.py EDITOR PROJECT OUT WIDTHxHEIGHT SCALE CASE
Cases: focus, resume, reload, input (paint, pan and zoom the Map View while walking).
The project is the Cardinal corridor: #10, #20, #30 from west to east, start #10 facing North.
"""
import hashlib, io, json, shutil, signal, subprocess, sys, tempfile, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from PIL import Image
import read
from seat import Seat

GOLD = (255, 212, 116)


class Run:
    def __init__(self, editor, project, out, size, scale):
        self.processes, self.out, self.size, self.scale, self.frames = [], out, size, scale, []
        out.mkdir(parents=True)
        self.project = out / "project"
        shutil.copytree(project, self.project)
        self.manifest = (self.project / "project.json").read_bytes()
        self.rt = Path(tempfile.mkdtemp(prefix="i328.", dir="/tmp"))
        (out / "home").mkdir()
        conf = out / "sway.conf"
        # The other window is a small floating terminal over the bottom left of the Map View.
        conf.write_text(
            f"xwayland disable\noutput HEADLESS-1 mode {size[0]}x{size[1]} scale 1\ndefault_border none\n"
            "default_floating_border none\nfocus_follows_mouse no\n"
            f'for_window [app_id="foot"] floating enable, resize set 200 60, move position {size[0] * 0.3:.0f} {size[1] - 110}\n')
        self.env = {
            "PATH": "/usr/bin", "LANG": "C.UTF-8", "HOME": str(out / "home"), "XDG_RUNTIME_DIR": str(self.rt), "SWAYSOCK": str(self.rt / "ipc"),
            "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1", "WLR_LIBINPUT_NO_DEVICES": "1",
            "WLR_RENDERER": "pixman", "XDG_SESSION_TYPE": "wayland", "RUST_LOG": "warn,wgpu=error",
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.rt}/none", "PULSE_SERVER": f"unix:{self.rt}/none",
        }
        try:
            self.start("/usr/bin/sway", "-c", str(conf))
            sock = self.until(lambda: next((p for p in self.rt.glob("wayland-*") if p.is_socket()), None), 15, "Sway")
            self.env["WAYLAND_DISPLAY"] = sock.name
            self.seat = Seat(str(sock), size)
            # The editor draws while unfocused too, so open the other window first and the editor last.
            self.start("/usr/bin/foot", "-o", "colors.background=203040", "sh", "-c", "echo other window; exec sleep 600")
            self.until(lambda: "foot" in self.windows(), 15, "other window")
            self.start(str(editor), str(self.project), "--map", "1", "--scale", str(scale), "--view", "1,0,48")
            self.until(lambda: len(self.windows()) == 2 and self.shown(), 90, "first editor frame")
            self.settle()
            self.mark_dock()
        except BaseException:
            self.close()
            raise

    def shown(self):
        return len(self.frame().crop((self.size[0] // 2, 0, *self.size)).resize((64, 36)).getcolors(4096)) > 16

    def start(self, *argv):
        log = (self.out / (Path(argv[0]).name + ".log")).open("wb")
        p = subprocess.Popen(argv, env=self.env, cwd=self.out, stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
        log.close()
        self.processes.append(p)
        return p

    def sway(self, *argv):
        got = subprocess.run(["/usr/bin/swaymsg", "-r", *argv], env=self.env, capture_output=True, check=True, timeout=10)
        return json.loads(got.stdout or "null")

    def windows(self):
        """Every window's name and whether it has keyboard focus, as Sway reports it."""
        found, todo = {}, [self.sway("-t", "get_tree")]
        while todo:
            node = todo.pop()
            todo += node["nodes"] + node["floating_nodes"]
            if node.get("pid") and node["type"] in ("con", "floating_con"):
                found["foot" if node["app_id"] == "foot" else "editor"] = node["focused"]
        return found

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

    def frame(self, box=None):
        area = ["-g", "{},{} {}x{}".format(*box[:2], box[2] - box[0], box[3] - box[1])] if box else []
        raw = subprocess.run(["/usr/bin/grim", "-t", "ppm", *area, "-"], env=self.env, check=True, capture_output=True, timeout=20).stdout
        return Image.open(io.BytesIO(raw)).convert("RGB")

    def settle(self):
        """Three equal frames in a row, so no step or repaint is still under way."""
        end, last, same = time.monotonic() + 6, None, 0
        while same < 2:
            if time.monotonic() > end:
                raise TimeoutError("the picture never settled")
            now = self.frame().tobytes()
            same = same + 1 if now == last else 0
            last = now
            time.sleep(0.1)

    def mark_dock(self):
        """Preview's box: from its heading to the Inspector's, at the window's right."""
        image = self.frame()
        w, h = self.size
        right = (w // 2, 0, w, h)
        left = read.find(image, right, "Preview")[0] - 40 * self.scale
        self.dock = [int(left), 0, w, h]

    def look(self, name):
        """Keep a settled picture and what the dock and Sway say then."""
        self.settle()
        image = self.frame()
        path = self.out / f"{name}.png"
        image.save(path)
        inspector = read.find(image, self.dock, "Inspector")[1]
        dock = image.crop((self.dock[0], int(28 * self.scale), self.dock[2], inspector - int(8 * self.scale)))
        got = read.state(dock)
        bar = image.crop((0, int(self.size[1] - 24 * self.scale), *self.size))
        got["status_bar"] = " ".join(w for w, _ in read.words(bar, (0, 0, *bar.size)))
        got["focused"] = next((k for k, v in self.windows().items() if v), None)
        self.record("look", name=name, sha256=hashlib.sha256(path.read_bytes()).hexdigest(), **got)
        return got

    def at(self, text):
        image = self.frame()
        return read.find(image, self.dock, text)

    def view(self):
        """The middle of the 3D picture: between the buttons and the status line."""
        image = self.frame()
        top = read.find(image, self.dock, "Stop")[1]
        return [(self.dock[0] + self.dock[2]) // 2, (top + read.find(image, self.dock, "Space")[1]) // 2]

    def cell(self, dx=0, dz=0):
        """A map cell's middle, counted from the cell the gold marker stands in."""
        w, h = self.size
        image = self.frame().crop((0, 0, self.dock[0], h))
        px = image.load()
        # The marker's round body, not its ray: the middle of its widest run of gold.
        runs = {}
        for y in range(h):
            xs = [x for x in range(int(self.dock[0] * 0.25), image.width) if px[x, y] == GOLD]
            if xs:
                runs[y] = (min(xs), max(xs))
        y = max(runs, key=lambda y: runs[y][1] - runs[y][0])
        rows = [r for r in runs if runs[r][1] - runs[r][0] >= 8 * self.scale]
        x = min(runs[r][0] for r in rows) + 6 * self.scale
        y = (min(rows) + max(rows)) / 2
        return [round(x + 48 * self.scale * dx), round(y + 48 * self.scale * dz)]

    def off(self):
        """A place with nothing to hover, at the bottom of the right column."""
        return [self.dock[0] + 40, self.size[1] - 60]

    def move(self, at):
        self.seat.pointer_events(("move", at))
        time.sleep(0.1)

    def button(self, step, at):
        self.record(step, at=at, focused=next((k for k, v in self.windows().items() if v), None))
        self.seat.pointer_events((step,))

    def click(self, at, kind="", ctrl=False, note=""):
        if isinstance(at, str):
            note, at = at, self.at(at)
        self.record(f"{'ctrl+' if ctrl else ''}{kind}click", at=at, on=note)
        self.move(at)
        if ctrl:
            self.seat.modifier("Ctrl", True)
            time.sleep(0.05)
        self.seat.pointer_events((kind + "down",))
        time.sleep(0.07)
        self.seat.pointer_events((kind + "up",))
        time.sleep(0.05)
        if ctrl:
            self.seat.modifier("Ctrl", False)
        # Off the button or picture, so no hover shows in the next frame.
        self.move(self.off())
        self.settle()

    def key(self, name, down):
        self.record("key down" if down else "key up", key=name)
        self.seat.raw_key(name, down)
        self.seat.roundtrip()

    def tap(self, name, ctrl=False):
        self.record("key", key=name, ctrl=ctrl)
        self.seat.key(name, ctrl=ctrl)
        self.settle()

    def focus(self, window):
        self.record("switch to", window=window)
        self.sway('[app_id="foot"] focus' if window == "foot" else "[tiling] focus")

    def watch(self, seconds):
        """Sample the whole window as fast as grim allows."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            at = time.monotonic_ns() // 1_000_000
            self.frames.append((at, self.frame()))

    def keep_frames(self):
        folder = self.out / "frames"
        folder.mkdir()
        last = None
        for i, (at, image) in enumerate(self.frames):
            now = image.tobytes()
            if now != last:
                image.save(folder / f"{at}.png", compress_level=1)
            last = now
            self.record("frame", at=at, changed=folder.exists() and (folder / f"{at}.png").exists())


def focus(run):
    """Switch windows mid-step with Up held, come back with it still down, let go and press again."""
    run.click("Play")
    run.tap("Right")
    run.look("0-ready")
    run.watch(0.2)
    run.key("Up", True)
    run.watch(0.1)
    run.focus("foot")
    run.watch(1.0)
    run.look("1-away-up-held")
    run.focus("editor")
    run.watch(1.5)
    run.look("2-back-up-still-held")
    run.key("Up", False)
    run.watch(0.2)
    run.key("Up", True)
    time.sleep(0.05)
    run.key("Up", False)
    run.watch(0.8)
    run.look("3-fresh-press")
    # A turn key and a look, the same way.
    run.key("Left", True)
    time.sleep(0.05)
    run.focus("foot")
    time.sleep(0.6)
    run.focus("editor")
    time.sleep(0.8)
    run.look("4-back-left-still-held")
    run.key("Left", False)
    at = run.view()
    run.move(at)
    run.button("down", at)
    run.move([at[0] + 40, at[1]])
    time.sleep(0.2)
    run.look("5-looking")
    run.focus("foot")
    time.sleep(0.3)
    run.look("6-look-away")
    run.focus("editor")
    time.sleep(0.3)
    run.move([at[0] + 60, at[1]])
    run.look("7-look-back-button-held")
    run.button("up", at)
    run.record("switch to", window="workspace 2")
    run.sway("workspace 2")
    time.sleep(0.5)
    run.record("switch to", window="workspace 1")
    run.sway("workspace 1")
    run.focus("editor")
    run.look("8-other-workspace-and-back")


def resume(run):
    """Pause mid-step, try the gestures that must not resume, then click the view."""
    run.click("Play")
    run.tap("Right")
    pause = run.at("Pause")
    run.move(pause)
    run.watch(0.2)
    run.key("Up", True)
    time.sleep(0.09)  # One update for the key, or the click in the same one cancels it.
    run.seat.pointer_events(("down",), ("up",))
    run.record("click", at=pause, on="Pause, mid-step")
    run.move(run.off())
    run.key("Up", False)
    run.watch(0.8)
    run.look("0-paused-mid-step")
    view = run.view()
    image = run.frame()
    status = read.find(image, run.dock, "Space")
    run.click(view, ctrl=True, note="the view")
    run.look("1-ctrl-click")
    run.click(status, note="the status line below the view")
    run.look("2-click-below-the-view")
    run.click([view[0], read.find(image, run.dock, "Inspector")[1]], note="the Inspector heading")
    run.look("3-click-outside-the-dock")
    run.click(view, kind="right", note="the view")
    run.look("4-right-click")
    run.record("drag", at=view, by=[60, 0])
    run.move(view)
    run.seat.pointer_events(("down",))
    time.sleep(0.1)
    run.move([view[0] + 60, view[1]])
    run.seat.pointer_events(("up",))
    run.look("5-drag")
    run.move(view)
    time.sleep(0.9)
    run.look("6-hover")
    run.record("click", at=view, on="the view")
    run.watch(0.2)
    run.seat.pointer_events(("down",))
    time.sleep(0.07)
    run.seat.pointer_events(("up",))
    run.watch(1.0)
    run.look("7-click-in-the-view")
    run.tap("Up")
    run.look("8-up")
    run.click(run.view(), note="the playing view")
    run.look("9-click-while-playing")


def reload(run):
    """Reload that succeeds from Pause, then one that is refused while playing and while paused."""
    run.click("Play")
    run.tap("Right")
    run.tap("Up")
    run.look("0-at-20")
    here, south = run.cell(), run.cell(0, 1)
    run.tap("F", ctrl=True)
    run.click(south, note="the empty cell south of the marker")
    run.click("Pause")
    run.look("1-edited-and-paused")
    run.watch(0.2)
    run.click("Reload")
    run.watch(0.5)
    if run.look("2-reloaded-from-pause")["playback"] == "paused":
        run.click("Resume")
    run.tap("E", ctrl=True)
    run.click(here, note="the marker's own cell")
    run.look("3-own-tile-erased")
    run.watch(0.2)
    run.click("Reload")
    run.watch(0.5)
    if run.look("4-refused-while-playing")["playback"] == "playing":
        run.click("Pause")
    run.click("Reload")
    run.look("5-refused-while-paused")
    run.click("Resume")
    run.tap("Up")
    run.look("6-walks-on")


def input_check(run):
    """Paint a floor, then pan and zoom the Map View with the walk running."""
    run.click("Play")
    run.look("0-play")
    empty = run.cell(0, 1)
    run.tap("F", ctrl=True)
    run.click(empty, note="an empty cell")
    run.look("1-painted")
    run.record("middle drag", at=empty, by=[90, 60])
    run.seat.pointer_events(("move", empty))
    time.sleep(0.1)
    run.seat.pointer_events(("middle-down",))
    time.sleep(0.2)
    for i in range(1, 13):
        run.seat.pointer_events(("move", [empty[0] + 90 * i // 12, empty[1] + 60 * i // 12]))
        time.sleep(0.1)
    run.seat.pointer_events(("middle-up",))
    run.look("2-panned")
    run.record("ctrl+wheel", steps=-40)
    run.seat.ctrl_wheel(-40)
    run.look("3-zoomed")


def main():
    editor, project, out = (Path(a).resolve() for a in sys.argv[1:4])
    size = tuple(int(n) for n in sys.argv[4].split("x"))
    case = sys.argv[6]
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    run = Run(editor, project, out, size, float(sys.argv[5]))
    try:
        {"focus": focus, "resume": resume, "reload": reload, "input": input_check}[case](run)
        run.keep_frames()
        if run.processes[-1].poll() is not None:
            raise RuntimeError("editor exited")
        same = (run.project / "project.json").read_bytes() == run.manifest
        run.record("saved project", unchanged=same)
    finally:
        run.close()
    print(out.name, case, "captured; saved project unchanged:", same)


if __name__ == "__main__":
    main()
