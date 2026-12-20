"""Run an ordinary Wall Height Apply with the #160 Sway seat and fixture."""
import hashlib, io, json, shutil, signal, subprocess, sys, tempfile, time
from pathlib import Path
from PIL import Image
from seat import Seat

HERE = Path(__file__).resolve().parent
SIZE = (1280, 720)
SEED = (HERE / "seed.json").read_bytes()
POINTS = json.loads((HERE / "points.json").read_text())
CHANGE, FIELD, APPLY = (POINTS[k] for k in ("change", "field", "apply"))
L, T, R, B = APPLY
MID = (T + B) // 2
INSIDE = ((L + R) // 2, MID)


class Run:
    def __init__(self):
        self.processes = []
        self.rt = None

    def open(self, editor, out):
        self.out = out
        out.mkdir(parents=True)
        self.project = out / "project"
        self.project.mkdir()
        (self.project / "project.json").write_bytes(SEED)
        self.rt = Path(tempfile.mkdtemp(prefix="i160.", dir="/tmp"))
        home = out / "home"
        home.mkdir()
        self.env = {
            "PATH": "/usr/bin", "LANG": "C.UTF-8", "HOME": str(home), "XDG_RUNTIME_DIR": str(self.rt),
            "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1", "WLR_LIBINPUT_NO_DEVICES": "1",
            "WLR_RENDERER": "gles2", "XDG_SESSION_TYPE": "wayland", "RUST_LOG": "warn,wgpu=error,bevy_render::renderer=info",
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.rt}/none", "PULSE_SERVER": f"unix:{self.rt}/none",
        }
        self.start("/usr/bin/sway", "-c", str(HERE / "sway.conf"))
        sock = self.until(lambda: next((p for p in self.rt.glob("wayland-*") if p.is_socket()), None), 15, "Sway")
        self.env["WAYLAND_DISPLAY"] = sock.name
        self.seat = Seat(str(sock), SIZE)
        self.editor = self.start(str(editor), str(self.project), "--map", "7", "--scale", "1")
        self.until(lambda: len(set(self.frame().resize((64, 36)).get_flattened_data())) > 16, 60, "the editor's first frame")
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
                p.kill()
                p.wait()
            self.record("reaped", pid=p.pid, status=p.returncode)
        if hasattr(self, "seat"):
            self.seat.sock.close()
        if self.rt is not None:
            shutil.rmtree(self.rt)
            self.record("runtime removed", path=str(self.rt))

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
        return Image.open(io.BytesIO(png)).convert("RGB")

    def settle(self):
        """Wait until three frames in a row match, ignoring a blinking text cursor after 2 s."""
        end, last, same = time.monotonic() + 2, None, 0
        while same < 2 and time.monotonic() < end:
            now = self.frame().tobytes()
            same = same + 1 if now == last else 0
            last = now
            time.sleep(0.08)

    def click(self, at):
        self.record("click", at=at)
        self.seat.pointer_events(("move", at))
        time.sleep(0.1)
        self.seat.pointer_events(("down",))
        time.sleep(0.07)
        self.seat.pointer_events(("up",))
        self.settle()

    def ready(self):
        """Open Wall height and type 3.750."""
        self.click(CHANGE)
        self.click(FIELD)
        self.record("type", keys="End, Backspace x5, 3.750")
        self.seat.key("End")
        for _ in range(5):
            self.seat.key("Backspace")
        for c in "3.750":
            self.seat.key(c)
        self.settle()

    def save(self):
        self.record("save", keys="Ctrl+S")
        self.seat.key("S", ctrl=True)

    def saved(self):
        return json.loads((self.project / "project.json").read_bytes())


def case(side, i):
    out = HERE / "runs" / f"{side}-{i}"
    run = Run()
    try:
        run.open(HERE / f"editor-{side}", out)
        run.frame("0-before")
        run.ready()
        run.frame("1-ready")
        run.click(INSIDE)
        run.frame("2-applied")
        source = (run.project / "project.json").read_bytes()
        (out / "pre-save.json").write_bytes(source)
        if source != SEED:
            raise RuntimeError("Apply wrote to the file")
        run.save()
        run.until(lambda: run.saved() != json.loads(SEED), 10, "Save")
        run.settle()
        run.frame("3-saved")
        if run.editor.poll() is not None:
            raise RuntimeError("editor exited")
    finally:
        run.close()
    print(f"{side}-{i} captured", flush=True)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    side, *numbers = sys.argv[1:]
    if side not in ("stock", "observed", "deferred"):
        raise ValueError(side)
    for i in map(int, numbers or range(1,6)):
        case(side, i)
