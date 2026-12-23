"""Switch brushes with real key presses (Ctrl+letter, Shift for Door and Clear) on private headless Sway and measure how far the Map View moves (#228).

Usage: python3 -I drive.py EDITOR PROJECT OUT WIDTH HEIGHT SCALE
Captures one frame per brush. For each, it finds the vertical shift that best lines up a strip of the
Map View with the Floor frame's strip; 0 means the Map View did not move.
"""
import hashlib, io, json, shutil, subprocess, sys, tempfile, time
from pathlib import Path
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from seat import Seat

# The brush shortcuts since #287: Ctrl and the letter, with Shift for Door and Clear.
BRUSHES = [("Floor", "F", False), ("Erase", "E", False), ("Wall", "W", False), ("Door", "D", True),
           ("Clear", "C", True), ("Fill", "B", False), ("Select", "M", False), ("Floor again", "F", False)]


class Run:
    def __init__(self, editor, project, out, size, scale):
        self.out, self.size, self.processes = out, size, []
        out.mkdir(parents=True)
        self.rt = Path(tempfile.mkdtemp(prefix="i228.", dir="/tmp"))
        conf = out / "sway.conf"
        conf.write_text(f"xwayland disable\noutput HEADLESS-1 mode {size[0]}x{size[1]} scale {scale}\ndefault_border none\n")
        home = out / "home"
        home.mkdir()
        self.env = {
            "PATH": "/usr/bin", "LANG": "C.UTF-8", "HOME": str(home), "XDG_RUNTIME_DIR": str(self.rt),
            "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1", "WLR_LIBINPUT_NO_DEVICES": "1",
            "WLR_RENDERER": "pixman", "XDG_SESSION_TYPE": "wayland", "RUST_LOG": "warn,wgpu=error",
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.rt}/none", "PULSE_SERVER": f"unix:{self.rt}/none",
        }
        self.start("/usr/bin/sway", "-c", str(conf))
        sock = self.until(lambda: next((p for p in self.rt.glob("wayland-*") if p.is_socket()), None), 15, "Sway")
        self.env["WAYLAND_DISPLAY"] = sock.name
        self.seat = Seat(str(sock), size)
        self.editor = self.start(str(editor), str(project))
        self.until(lambda: len(set(self.frame().resize((64, 36)).get_flattened_data())) > 16, 90, "the editor's first frame")
        self.settle()

    def start(self, *argv):
        log = (self.out / (Path(argv[0]).name + ".log")).open("wb")
        p = subprocess.Popen(argv, env=self.env, cwd=self.out, stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
        log.close()
        self.processes.append(p)
        self.record("start", pid=p.pid, argv=[str(a) for a in argv])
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
                p.kill()
                p.wait()
            self.record("reaped", pid=p.pid, status=p.returncode)
        self.seat.sock.close() if hasattr(self, "seat") else None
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
        png = subprocess.run(["/usr/bin/grim", "-"], env=self.env, check=True, capture_output=True, timeout=10).stdout
        if name:
            (self.out / f"{name}.png").write_bytes(png)
            self.record("capture", name=name, sha256=hashlib.sha256(png).hexdigest())
        return Image.open(io.BytesIO(png)).convert("L")

    def settle(self):
        end, last, same = time.monotonic() + 3, None, 0
        while same < 2 and time.monotonic() < end:
            now = self.frame().tobytes()
            same = same + 1 if now == last else 0
            last = now
            time.sleep(0.1)


def shift(a, b, x0, x1, y0, y1, limit=60):
    """The vertical shift of b against a, in pixels, that best matches the strip a[y0:y1, x0:x1]."""
    A, B = a.load(), b.load()
    best = None
    for d in range(-limit, limit + 1):
        cost = 0
        for y in range(y0, y1, 2):
            for x in range(x0, x1, 3):
                cost += abs(A[x, y] - B[x, y + d])
        if best is None or cost < best[1]:
            best = (d, cost)
    return best


def main():
    editor, project, out, w, h, scale = sys.argv[1:7]
    size = (int(w), int(h))
    out = str(Path(out).resolve())
    run = Run(Path(editor).resolve(), Path(project).resolve(), Path(out), size, float(scale))
    results = []
    try:
        frames = {}
        for i, (name, key, with_shift) in enumerate(BRUSHES):
            run.record("key", brush=name, key=("Ctrl+Shift+" if with_shift else "Ctrl+") + key)
            run.seat.key(key, ctrl=True, shift=with_shift)
            run.settle()
            frames[name] = run.frame(f"{i}-{name.replace(' ', '-').lower()}")
        base = frames["Floor"]
        # A strip in the Map View, well below the options bar and clear of the side columns.
        x0, x1 = int(size[0] * 0.30), int(size[0] * 0.55)
        y0, y1 = int(size[1] * 0.35), int(size[1] * 0.55)
        for name, _, _ in BRUSHES:
            d, cost = shift(base, frames[name], x0, x1, y0, y1)
            results.append(dict(brush=name, shift_px=d, residual=cost))
        if size == (1280, 720) and float(scale) == 1:
            # An input check at the default window: paint with a real click, then zoom in.
            run.seat.key("F", ctrl=True)
            run.settle()
            cell, zoom_in = (700, 520), (263, 34)
            before = run.frame()
            for name, at in (("9-painted", cell), ("10-zoomed", zoom_in)):
                run.record("click", at=at)
                run.seat.pointer_events(("move", at))
                time.sleep(0.1)
                run.seat.pointer_events(("down",))
                time.sleep(0.07)
                run.seat.pointer_events(("up",))
                run.settle()
                after = run.frame(name)
                x, y = cell
                changed = sum(abs(a - b) for a, b in zip(before.crop((x - 8, y - 8, x + 8, y + 8)).tobytes(),
                                                          after.crop((x - 8, y - 8, x + 8, y + 8)).tobytes()))
                results.append(dict(input=name, at=at, pixels_changed_near_cell=changed))
                before = after
        if run.editor.poll() is not None:
            raise RuntimeError("editor exited")
    finally:
        run.close()
    (Path(out) / "shifts.json").write_text(json.dumps(dict(size=size, scale=float(scale), editor=str(editor), results=results), indent=1))
    print(json.dumps(results))


if __name__ == "__main__":
    main()
