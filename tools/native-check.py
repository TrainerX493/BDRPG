#!/usr/bin/env python3
"""Check the built desktop editor with real pointer and key input on a private headless Sway.

    tools/native-check.py EDITOR PROJECT OUT [--steps FILE] [--size 1280x720] [--scale 1] [-- EDITOR ARGS]

Opens a copy of PROJECT, waits for the first picture, then paints a floor, saves, pans and zooms.
Your windows and PROJECT are never touched. With --steps, FILE's `run(check)` replaces that
input; `standard` below is an example, and Check's public methods are what it can use.
--scale is the display scale.

OUT must not exist. It gets the captures, the input trace (actions.jsonl), the logs and
result.json, whose status is one of:
    passed       exit 0
    failed       exit 1: the editor or a check failed
    not run      exit 2: a tool or an input is missing
    interrupted  exit 3: stopped from outside. Also what a killed run leaves behind.

Needs sway and grim. EDITOR is a built binary, and its --theme only works with --capture or --tour.
"""
import argparse, ctypes, glob, hashlib, json, os, re, runpy, shutil, signal, socket, struct
import subprocess, sys, tempfile, time
from pathlib import Path

EXIT = {"passed": 0, "failed": 1, "not run": 2, "interrupted": 3}
BUTTONS = {"left": 0x110, "right": 0x111, "middle": 0x112}
MODIFIERS = {"Shift": (42, 1), "Ctrl": (29, 4), "Alt": (56, 8)}
# linux/input-event-codes.h, US layout.
KEYS = {"Escape": 1, "Backspace": 14, "Tab": 15, "Enter": 28, "Space": 57, "Home": 102, "Up": 103,
        "Left": 105, "Right": 106, "End": 107, "Down": 108, "Delete": 111}
for first, row in ((2, "1234567890-="), (16, "QWERTYUIOP[]"), (30, "ASDFGHJKL;'"), (44, "ZXCVBNM,./")):
    KEYS.update({key: first + i for i, key in enumerate(row)})
KEYMAP = b'''xkb_keymap {
xkb_keycodes { include "evdev+aliases(qwerty)" };
xkb_types { include "complete" };
xkb_compat { include "complete" };
xkb_symbols { include "pc+us+inet(evdev)" };
};\0'''


class NotRun(Exception):
    pass


class Interrupted(BaseException):
    pass


class Seat:
    """A virtual mouse and keyboard, over the Wayland wire protocol."""

    def __init__(self, path, size):
        self.size, self.next_id, self.buffer = size, 2, b""
        self.sock = socket.socket(socket.AF_UNIX)
        self.sock.settimeout(10)
        self.sock.connect(str(path))
        registry = self.new()
        self.send(1, 1, struct.pack("<I", registry))
        names = {}
        for obj, op, body in self.roundtrip():
            if obj == registry and op == 0:
                name, length = struct.unpack_from("<II", body)
                names[body[8:8 + length - 1].decode()] = name

        def bind(interface):
            new, raw = self.new(), interface.encode() + b"\0"
            text = struct.pack("<I", len(raw)) + raw + b"\0" * (-len(raw) % 4)
            self.send(registry, 0, struct.pack("<I", names[interface]) + text + struct.pack("<II", 1, new))
            return new

        seat = bind("wl_seat")
        pointers, keyboards = bind("zwlr_virtual_pointer_manager_v1"), bind("zwp_virtual_keyboard_manager_v1")
        self.pointer, self.keyboard = self.new(), self.new()
        self.send(pointers, 0, struct.pack("<II", seat, self.pointer))
        self.send(keyboards, 0, struct.pack("<II", seat, self.keyboard))
        with tempfile.TemporaryFile() as f:
            f.write(KEYMAP)
            f.flush()
            keymap = self.message(self.keyboard, 0, struct.pack("<II", 1, len(KEYMAP)))
            socket.send_fds(self.sock, [keymap], [f.fileno()])
        self.roundtrip()

    def new(self):
        self.next_id += 1
        return self.next_id - 1

    @staticmethod
    def message(obj, op, body=b""):
        return struct.pack("<II", obj, (8 + len(body)) << 16 | op) + body

    def send(self, obj, op, body=b""):
        self.sock.sendall(self.message(obj, op, body))

    def roundtrip(self):
        done, events = self.new(), []
        self.send(1, 0, struct.pack("<I", done))
        while True:
            while len(self.buffer) >= 8:
                obj, word = struct.unpack_from("<II", self.buffer)
                size = word >> 16
                if len(self.buffer) < size:
                    break
                body, self.buffer = self.buffer[8:size], self.buffer[size:]
                if obj == 1 and word & 0xffff == 0:
                    raise RuntimeError(f"Wayland error {body!r}")
                if obj == done:
                    return events
                events.append((obj, word & 0xffff, body))
            data = self.sock.recv(65536)
            if not data:
                raise RuntimeError("Sway closed the connection")
            self.buffer += data

    @staticmethod
    def now():
        return time.monotonic_ns() // 1_000_000 & 0xffffffff

    def move(self, at):
        self.send(self.pointer, 1, struct.pack("<5I", self.now(), *at, *self.size))
        self.send(self.pointer, 4)
        self.roundtrip()

    def button(self, name, down):
        self.send(self.pointer, 2, struct.pack("<3I", self.now(), BUTTONS[name], down))
        self.send(self.pointer, 4)
        self.roundtrip()

    def wheel(self, steps):
        self.send(self.pointer, 3, struct.pack("<IIi", self.now(), 0, steps * 256))
        self.send(self.pointer, 4)
        self.roundtrip()

    def key(self, code, down):
        self.send(self.keyboard, 1, struct.pack("<3I", self.now(), code, down))
        self.roundtrip()

    def modifiers(self, mask):
        self.send(self.keyboard, 2, struct.pack("<4I", mask, 0, 0, 0))
        self.roundtrip()


class Check:
    """The running editor. Points are physical pixels from the top left of the picture."""

    def __init__(self, options):
        self.options, self.out = options, options.out
        self.size = tuple(map(int, options.size.split("x")))
        self.result = {
            "status": "interrupted", "step": "start",
            "reason": "no reason recorded: still running, or killed before it could finish",
        }
        self.processes, self.seat, self.runtime, self.held = [], None, None, []
        self.out.mkdir(parents=True)
        self.save_result()

    # For --steps.

    def step(self, name):
        """Name what comes next, so a failure or a stop says where it happened."""
        self.result["step"] = name
        self.save_result()
        print(f"{name} ...", flush=True)

    def click(self, x, y, button="left"):
        self.record("click", at=[x, y], button=button)
        self.seat.move((x, y))
        time.sleep(0.1)
        self.seat.button(button, True)
        time.sleep(0.07)
        self.seat.button(button, False)
        self.settle()

    def move(self, x, y):
        self.record("move", at=[x, y])
        self.seat.move((x, y))
        self.settle()

    def drag(self, x, y, dx, dy, button="left", moves=12):
        self.record("drag", at=[x, y], by=[dx, dy], button=button)
        self.seat.move((x, y))
        time.sleep(0.1)
        self.seat.button(button, True)
        time.sleep(0.2)
        for i in range(1, moves + 1):
            self.seat.move((x + dx * i // moves, y + dy * i // moves))
            time.sleep(0.05)
        self.seat.button(button, False)
        self.settle()

    def key(self, chord):
        """Press and release a key or a chord, such as "Ctrl+Shift+D"."""
        self.record("key", key=chord)
        self.press(chord)
        time.sleep(0.03)
        self.release()
        self.settle()

    def press(self, chord):
        """Hold a chord down until `release`. The picture may keep changing, so this doesn't settle."""
        *modifiers, last = chord.split("+")
        codes = [MODIFIERS[m] for m in modifiers]
        codes.append(MODIFIERS.get(last) or (KEYS[last], 0))
        for code, _ in codes:
            self.seat.key(code, True)
            self.held.append(code)
        self.seat.modifiers(sum(mask for _, mask in codes))

    def release(self):
        while self.held:
            self.seat.key(self.held.pop(), False)
        self.seat.modifiers(0)

    def wheel(self, x, y, steps, modifier=None):
        self.record("wheel", at=[x, y], steps=steps, modifier=modifier)
        self.seat.move((x, y))
        if modifier:
            self.press(modifier)
            time.sleep(0.1)
        self.seat.wheel(steps)
        time.sleep(0.2)
        if modifier:
            self.release()
        self.settle()

    def capture(self, name):
        """Save the picture as NAME.png."""
        path = self.out / f"{name}.png"
        self.grim(str(path))
        self.record("capture", name=name, sha256=sha256(path))

    def pixels(self, x=0, y=0, width=None, height=None):
        """The RGB bytes of the picture, or of a part of it."""
        _, size, _, data = self.grim("-s", str(self.options.scale), "-t", "ppm", "-").split(b"\n", 3)
        if width is None:
            return data
        stride = int(size.split()[0]) * 3
        return b"".join(data[row * stride + x * 3:row * stride + (x + width) * 3] for row in range(y, y + height))

    def settle(self, seconds=8):
        """Wait for three equal pictures in a row."""
        last, same = None, 0

        def still():
            nonlocal last, same
            now = self.pixels()
            last, same = now, same + 1 if now == last else 0
            return same >= 2

        self.until(still, seconds, "still picture")

    def until(self, test, seconds, what):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            for name, process in self.processes:
                if process.poll() is not None:
                    raise RuntimeError(f"{name} exited with {process.returncode}: {self.last_error(name)}")
            if found := test():
                return found
            time.sleep(0.05)
        raise TimeoutError(f"no {what} within {seconds} s")

    # The run itself.

    def grim(self, *args):
        done = subprocess.run([self.tools["grim"], *args], env=self.env, capture_output=True, timeout=20)
        if done.returncode:
            raise RuntimeError(f"grim: {done.stderr.decode(errors='replace').strip()}")
        return done.stdout

    def record(self, event, **data):
        with (self.out / "actions.jsonl").open("a") as f:
            print(json.dumps({"ms": time.monotonic_ns() // 1_000_000, "event": event, **data}), file=f)

    def save_result(self):
        partial = self.out / "result.json.part"
        partial.write_text(json.dumps(self.result, indent=2) + "\n")
        partial.replace(self.out / "result.json")

    def last_error(self, name):
        lines = [line for line in self.log(name).splitlines() if line.strip()]
        errors = [line for line in lines if re.search("error|panicked|requires|must|unreachable", line, re.I)]
        return " | ".join((errors or lines)[:4])[:600] or "it logged nothing"

    def log(self, name):
        text = (self.out / f"{name}.log").read_text(errors="replace")
        return re.sub(r"\x1b\[[0-9;]*m", "", text)

    def start(self, name, *argv):
        def end_with_parent():
            ctypes.CDLL(None).prctl(1, signal.SIGTERM)  # PR_SET_PDEATHSIG

        with (self.out / f"{name}.log").open("wb") as log:
            process = subprocess.Popen(argv, env=self.env, cwd=self.out, stdin=subprocess.DEVNULL, stdout=log,
                                       stderr=log, start_new_session=True, preexec_fn=end_with_parent)
        self.processes.append((name, process))

    def open(self):
        options = self.options
        self.tools = {name: shutil.which(name) for name in ("sway", "grim")}
        missing = [name for name, path in self.tools.items() if not path]
        if missing:
            raise NotRun(f"{' and '.join(missing)} not installed")
        if not os.access(options.editor, os.X_OK) or options.editor.is_dir():
            raise NotRun(f"no built editor at {options.editor}")
        if not (options.project / "project.json").is_file():
            raise NotRun(f"no project.json in {options.project}")
        if options.steps and not options.steps.is_file():
            raise NotRun(f"no steps file at {options.steps}")
        self.project = self.out / "project"
        shutil.copytree(options.project, self.project)
        # A GPU's Vulkan driver can't show a window on Sway's pixman renderer (ERROR_SURFACE_LOST_KHR).
        renderer = options.renderer or ("gles2" if glob.glob("/dev/dri/renderD*") else "pixman")
        self.result.update(
            editor_sha256=sha256(options.editor), project_sha256=sha256(self.project / "project.json"),
            size=options.size, scale=options.scale, renderer=renderer, editor_args=options.editor_args,
            steps_sha256=sha256(options.steps) if options.steps else None,
        )
        # Linux caps a socket path at 107 bytes, so this can't live under OUT.
        self.runtime = Path(tempfile.mkdtemp(prefix="nc.", dir="/tmp"))
        home = self.out / "home"
        home.mkdir()
        config = self.out / "sway.conf"
        config.write_text(f"xwayland disable\noutput HEADLESS-1 mode {options.size} scale {options.scale:g}\n"
                          "default_border none\n")
        self.env = {
            "PATH": os.environ["PATH"], "LANG": "C.UTF-8", "HOME": str(home), "XDG_RUNTIME_DIR": str(self.runtime),
            "XDG_SESSION_TYPE": "wayland", "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1",
            "WLR_LIBINPUT_NO_DEVICES": "1", "WLR_RENDERER": renderer,
            "RUST_LOG": "warn,bevy_render::renderer=info",
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.runtime}/none", "PULSE_SERVER": f"unix:{self.runtime}/none",
        }
        self.step("start Sway")
        self.start("sway", self.tools["sway"], "-c", str(config))
        display = self.until(lambda: next((p for p in self.runtime.glob("wayland-*") if p.is_socket()), None), 15, "display")
        self.env["WAYLAND_DISPLAY"] = display.name
        self.step("open the editor")
        view = [] if options.steps else ["--view", "{},{},{}".format(*EMPTY)]
        self.start("editor", str(options.editor), str(self.project), *view, *options.editor_args)
        self.until(self.drawn, 60, "editor picture")
        self.settle()
        if adapter := re.search(r'AdapterInfo \{ name: "([^"]*)".*?driver_info: "([^"]*)"', self.log("editor")):
            self.result["gpu"] = " · ".join(adapter.groups())
        self.seat = Seat(display, self.size)
        self.capture("0-start")

    def drawn(self):
        picture = self.pixels()
        return len({picture[i:i + 3] for i in range(0, len(picture), 3 * 97)}) > 16

    def close(self):
        for _, process in reversed(self.processes):
            process.terminate()
            try:
                process.wait(5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
        if self.seat:
            self.seat.sock.close()
        if self.runtime:
            shutil.rmtree(self.runtime)


# Far from any fixture's floors, at 28 points per cell.
EMPTY = (200, 200, 28)


def standard(check):
    """Paint, save, pan and zoom the Map View, checking that each one took effect."""
    x, y = check.size[0] * 2 // 5, check.size[1] * 3 // 5
    around = (x - 60, y - 60, 120, 120)

    def floors():
        maps = json.loads((check.project / "project.json").read_text())["maps"]
        return sum(len(m["records"]["floors"]) for m in maps)

    def changes(name, action):
        # The pointer rests on the same spot each time, so its highlight can't pass for a change.
        check.step(name)
        check.move(x, y)
        before = check.pixels(*around)
        action()
        check.move(x, y)
        check.capture(name)
        if check.pixels(*around) == before:
            raise AssertionError(f"{name}: the Map View didn't change")

    before = floors()
    check.key("Ctrl+F")
    changes("1-paint", lambda: check.click(x, y))
    check.step("2-save")
    check.key("Ctrl+S")
    check.until(lambda: floors() != before, 5, "saved floor")
    if floors() != before + 1:
        raise AssertionError(f"2-save: {before} floors became {floors()}, expected one more")
    changes("3-pan", lambda: check.drag(x, y, 45, 30, "middle"))
    changes("4-zoom", lambda: check.wheel(x, y, -40, "Ctrl"))


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def main():
    argv, editor_args = sys.argv[1:], []
    if "--" in argv:
        split = argv.index("--")
        argv, editor_args = argv[:split], argv[split + 1:]
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for name in ("editor", "project", "out"):
        parser.add_argument(name, type=lambda p: Path(p).resolve())
    parser.add_argument("--steps", type=lambda p: Path(p).resolve())
    parser.add_argument("--size", default="1280x720")
    parser.add_argument("--scale", type=float, default=1)
    parser.add_argument("--renderer", choices=("gles2", "pixman"), help="Sway's renderer; by default gles2 with a GPU")
    parser.add_argument("--limit", type=int, default=300, help="seconds before the run fails (default 300)")
    options = parser.parse_args(argv)
    options.editor_args = editor_args
    if not re.fullmatch(r"[1-9]\d*x[1-9]\d*", options.size) or options.scale <= 0:
        parser.error("--size is WIDTHxHEIGHT and --scale is above 0")
    if options.out.exists():
        parser.error(f"{options.out} already exists")
    if options.project in options.out.parents:
        parser.error("OUT can't be inside PROJECT")

    check = Check(options)
    signals = (signal.SIGTERM, signal.SIGINT, signal.SIGHUP)

    def stop(number, _):
        for s in (*signals, signal.SIGALRM):
            signal.signal(s, signal.SIG_IGN)
        if number == signal.SIGALRM:
            raise TimeoutError(f"the run took over {options.limit} s")
        raise Interrupted(f"stopped by {signal.Signals(number).name}")

    for s in (*signals, signal.SIGALRM):
        signal.signal(s, stop)
    signal.alarm(options.limit)
    status, reason = "passed", None
    try:
        check.open()
        (runpy.run_path(str(options.steps))["run"] if options.steps else standard)(check)
        check.until(lambda: True, 1, "running editor")
    except Interrupted as error:
        status, reason = "interrupted", str(error)
    except NotRun as error:
        status, reason = "not run", str(error)
    except (Exception, SystemExit) as error:
        status, reason = "failed", f"{type(error).__name__}: {error}"
    signal.alarm(0)
    for s in signals:
        signal.signal(s, signal.SIG_IGN)
    check.result.update(status=status, reason=reason)
    check.save_result()
    check.close()
    at = f" at {check.result['step']}: {reason}" if reason else ""
    print(f"{status}{at}\n{check.out / 'result.json'}", flush=True)
    return EXIT[status]


if __name__ == "__main__":
    sys.exit(main())
