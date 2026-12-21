"""Native checks for #225 on private headless Sway, with directory fsync failed by failsync.so."""
import hashlib, io, json, shutil, signal, subprocess, sys, tempfile, time
from pathlib import Path
from PIL import Image
from seat import Seat

HERE = Path(__file__).resolve().parent
SIZE = (1280, 720)


class Run:
    def __init__(self, out):
        self.processes, self.rt, self.out = [], None, out

    def open(self, editor, seed, fail_sync=True):
        out = self.out
        out.mkdir(parents=True)
        self.project = out / "project"
        self.project.mkdir()
        (self.project / "project.json").write_bytes((HERE / seed).read_bytes())
        self.rt = Path(tempfile.mkdtemp(prefix="i225.", dir="/tmp"))
        home = out / "home"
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
        extra = {"LD_PRELOAD": str(HERE / "failsync.so"),
                 "FAILSYNC_DIRS": f"{out.resolve()}:{self.project.resolve()}:{(out / 'copy').resolve()}"} if fail_sync else {}
        self.editor = self.start(str(editor), str(self.project), "--map", "7", "--scale", "1", extra=extra)
        self.until(lambda: len(set(self.frame().resize((64, 36)).get_flattened_data())) > 16, 90, "first frame")
        self.settle()

    def start(self, *argv, extra=None):
        log = (self.out / (Path(argv[0]).name + ".log")).open("wb")
        p = subprocess.Popen(argv, env=self.env | (extra or {}), cwd=self.out, stdin=subprocess.DEVNULL,
                             stdout=log, stderr=log, start_new_session=True)
        log.close()
        self.processes.append(p)
        self.record("start", pid=p.pid, argv=argv, extra_env=extra or {})
        return p

    def record(self, event, **data):
        with (self.out / "actions.jsonl").open("a") as f:
            print(json.dumps(dict(ns=time.monotonic_ns(), event=event, **data)), file=f)

    def close(self):
        for p in reversed(self.processes):
            if p.poll() is None:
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
        end, last, same = time.monotonic() + 2, None, 0
        while same < 2 and time.monotonic() < end:
            now = self.frame().tobytes()
            same = same + 1 if now == last else 0
            last = now
            time.sleep(0.08)

    def click(self, at, what=""):
        self.record("click", at=at, what=what)
        self.seat.pointer_events(("move", at))
        time.sleep(0.1)
        self.seat.pointer_events(("down",))
        time.sleep(0.07)
        self.seat.pointer_events(("up",))
        self.settle()

    def key(self, name, ctrl=False):
        self.record("key", name=name, ctrl=ctrl)
        self.seat.key(name, ctrl=ctrl)
        self.settle()

    def type(self, text):
        self.record("type", text=text)
        for c in text:
            self.seat.key(c)
        self.settle()

    def alive(self):
        time.sleep(1.0)
        return self.editor.poll() is None


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
