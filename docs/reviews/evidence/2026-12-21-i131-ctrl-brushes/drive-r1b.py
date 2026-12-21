"""#131 real-input check on private headless Sway: brush keys, text field ownership, old file."""
import hashlib, io, json, shutil, signal, subprocess, sys, tempfile, time
from pathlib import Path
from PIL import Image
from seat import Seat

HERE = Path(__file__).resolve().parent
SIZE = (1366, 768)
SEED = (HERE / "seed.json").read_bytes()
POINTS = json.loads((HERE / "points.json").read_text()) if (HERE / "points.json").exists() else {}


class Run:
    def __init__(self):
        self.processes, self.rt = [], None

    def open(self, editor, out, config=None):
        self.out = out
        out.mkdir(parents=True)
        self.project = out / "project"
        self.project.mkdir()
        (self.project / "project.json").write_bytes(SEED)
        self.rt = Path(tempfile.mkdtemp(prefix="i131.", dir="/tmp"))
        home = out / "home"
        (home / ".config/bdrpg").mkdir(parents=True)
        if config is not None:
            (home / ".config/bdrpg/shortcuts.conf").write_text(config)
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
        self.editor = self.start(str(editor), str(self.project), "--map", "7", "--scale", "1")
        self.until(lambda: len(set(self.frame().resize((64, 36)).get_flattened_data())) > 16, 120, "the editor's first frame")
        self.settle()

    def start(self, *argv):
        log = (self.out / (Path(argv[0]).name + ".log")).open("wb")
        p = subprocess.Popen(argv, env=self.env, cwd=self.out, stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
        log.close()
        self.processes.append(p)
        self.record("start", pid=p.pid, argv=argv)
        return p

    def record(self, event, **data):
        with (self.out / "actions.jsonl").open("a") as f:
            print(json.dumps(dict(ns=time.monotonic_ns(), event=event, **data)), file=f)

    def close(self):
        for p in reversed(self.processes):
            p.terminate()
            try:
                p.wait(5)
            except subprocess.TimeoutExpired:
                p.kill(); p.wait()
            self.record("reaped", pid=p.pid, status=p.returncode)
        if hasattr(self, "seat"):
            self.seat.sock.close()
        if self.rt is not None:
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
        end, last, same = time.monotonic() + 3, None, 0
        while same < 2 and time.monotonic() < end:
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

    def key(self, name, ctrl=False, shift=False):
        self.record("key", key=name, ctrl=ctrl, shift=shift)
        self.seat.key(name, ctrl=ctrl, shift=shift)
        self.settle()


def keys_case(side):
    out = HERE / "runs" / f"{side}-keys"
    run = Run()
    try:
        run.open(HERE / f"editor-{side}", out)
        run.frame("0-start")
        run.key("W"); run.frame("1-plain-W")
        run.key("W", ctrl=True); run.frame("2-ctrl-W")
        run.key("D", ctrl=True, shift=True); run.frame("3-ctrl-shift-D")
        run.key("D", ctrl=True); run.frame("4-ctrl-D")
        if "elevation" in POINTS:
            run.click(POINTS["elevation"]); run.frame("5-elevation-focused")
            run.key("B", ctrl=True); run.frame("6-ctrl-B-in-field")
            run.key("Escape")
            run.key("B", ctrl=True); run.frame("7-ctrl-B-after-escape")
        if "edit" in POINTS:
            run.click(POINTS["edit"]); run.frame("8-edit-menu")
            if "shortcuts" in POINTS:
                run.click(POINTS["shortcuts"]); run.frame("9-shortcuts-dialog")
        if run.editor.poll() is not None:
            raise RuntimeError("editor exited")
    finally:
        run.close()


def restart(run):
    run.editor.terminate(); run.editor.wait(10)
    run.record("editor stopped", status=run.editor.returncode)
    run.editor = run.start(str(run.editor_path), str(run.project), "--map", "7", "--scale", "1")
    time.sleep(1)
    run.until(lambda: len(set(run.frame().resize((64, 36)).get_flattened_data())) > 16, 120, "the restarted editor")
    run.settle()


def save_cycle_case(side):
    """Old file: Save with no edit, restart; give Floor plain F, save, restart; save again."""
    out = HERE / "runs" / f"{side}-save-cycle"
    config = (HERE / "old-shortcuts.conf").read_text().replace("Quick Tool Palette=Ctrl+F", "Quick Tool Palette=P")
    run = Run()
    conf = out / "home/.config/bdrpg/shortcuts.conf"
    try:
        run.editor_path = HERE / f"editor-{side}"
        run.open(run.editor_path, out, config)
        run.frame("0-start-notice")
        run.click(POINTS["edit"]); run.click(POINTS["shortcuts"]); run.frame("1-dialog-save-offered")
        run.click(POINTS["save"]); run.frame("2-saved")
        shutil.copy(conf, out / "after-first-save.conf")
        restart(run); run.frame("3-restart-no-notice")
        run.click(POINTS["edit"]); run.click(POINTS["shortcuts"])
        run.click(POINTS["floor_row"]); run.key("F"); run.frame("4-floor-on-F")
        run.click(POINTS["save"]); run.frame("5-saved-F")
        run.click(POINTS["edit"]); run.click(POINTS["shortcuts"])
        run.click(POINTS["floor_row"]); run.key("G"); run.click(POINTS["save"]); run.frame("6-second-save-G")
        shutil.copy(conf, out / "after-second-save.conf")
        restart(run); run.frame("7-restart-floor-G")
        run.key("W", ctrl=True); run.key("G"); run.frame("8-ctrl-W-then-G")
        marker = out / "home/.config/bdrpg/shortcuts.format"
        run.record("marker", present=marker.exists(), text=marker.read_text() if marker.exists() else None)
    finally:
        run.close()


def own_letter_case(side):
    """Reviewer R1b: old file, save with no edit, give Floor its own plain F, save, change Rotate's
    neighbour row again and save (second save), restart: Floor keeps F, no notice, F picks Floor."""
    out = HERE / "runs" / f"{side}-own-letter"
    config = (HERE / "old-shortcuts.conf").read_text().replace("Quick Tool Palette=Ctrl+F", "Quick Tool Palette=P")
    run = Run()
    conf = out / "home/.config/bdrpg/shortcuts.conf"
    try:
        run.editor_path = HERE / f"editor-{side}"
        run.open(run.editor_path, out, config)
        run.frame("0-start-notice")
        run.click(POINTS["edit"]); run.click(POINTS["shortcuts"]); run.frame("1-dialog")
        run.click(POINTS["floor_row"]); run.key("F"); run.frame("2-floor-on-F")
        run.click(POINTS["save"]); run.frame("3-saved-F")
        shutil.copy(conf, out / "after-first-save.conf")
        run.click(POINTS["edit"]); run.click(POINTS["shortcuts"]); run.frame("4-dialog-again")
        run.click(POINTS["floor_row"]); run.key("F", ctrl=True); run.frame("5-floor-ctrl-F")
        run.click(POINTS["floor_row"]); run.key("F"); run.frame("6-floor-F-again")
        run.click(POINTS["save"]); run.frame("7-second-save")
        shutil.copy(conf, out / "after-second-save.conf")
        restart(run); run.frame("8-restart")
        run.key("W", ctrl=True); run.frame("9-ctrl-W")
        run.key("F"); run.frame("10-plain-F")
        run.key("W", ctrl=True); run.key("F", ctrl=True); run.frame("11-ctrl-F")
        marker = out / "home/.config/bdrpg/shortcuts.format"
        run.record("marker", present=marker.exists(), text=marker.read_text() if marker.exists() else None)
        shutil.copy(conf, out / "final.conf")
    finally:
        run.close()


def old_file_case(side):
    out = HERE / "runs" / f"{side}-old-file"
    config = (HERE / "old-shortcuts.conf").read_text()
    run = Run()
    try:
        run.open(HERE / f"editor-{side}", out, config)
        run.frame("0-start-notice")
        run.key("W", ctrl=True); run.frame("1-ctrl-W")
        run.key("F"); run.frame("2-plain-F")
        run.key("F", ctrl=True); run.frame("3-ctrl-F-palette")
        run.record("hover", at=[667, 349])
        run.seat.pointer_events(("move", (667, 349)))
        time.sleep(1.2); run.settle(); run.frame("4-palette-wall-tooltip")
        shutil.copy(out / "home/.config/bdrpg/shortcuts.conf", out / "shortcuts-after.conf")
    finally:
        run.close()


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    which, side = sys.argv[1:]
    {"keys": keys_case, "old-file": old_file_case, "save-cycle": save_cycle_case, "own-letter": own_letter_case}[which](side)
    print(which, side, "captured", flush=True)
