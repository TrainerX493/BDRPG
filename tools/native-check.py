#!/usr/bin/env python3
"""Check the built desktop editor with real pointer and key input on a private headless Sway.

    tools/native-check.py EDITOR PROJECT OUT [--steps FILE] [--size 1280x720] [--scale 1] [-- EDITOR ARGS]

Opens a copy of PROJECT, waits for the first picture, then paints a floor, saves, pans, zooms, and
walks and turns in Preview if the opened map has a start. That start must be playable: check a map
with custom surfaces or a blocked start with --steps instead.
Your windows and PROJECT are never touched. With --steps, FILE's `run(check)` replaces that
input; `standard` below is an example, and Check's public methods are what it can use.
Commands it starts see the private display, not yours.
--scale is the display scale.

OUT must not exist. It gets the captures, the input trace (actions.jsonl), the logs and
result.json, whose status is one of:
    passed       exit 0
    failed       exit 1: the editor or a check failed
    not run      exit 2: a tool or an input is missing or unusable
    interrupted  exit 3: stopped from outside. Also what a killed run leaves behind.

Needs sway and grim. EDITOR is a built binary, and its --theme only works with --capture or --tour.
"""
import argparse, glob, hashlib, json, os, re, runpy, shutil, signal, socket, struct
import subprocess, sys, tempfile, time
from collections import Counter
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


# Owns the socket folder, Sway and the editor. It cleans up when nothing holds its input open any
# more, so killing this script is enough. PR_SET_PDEATHSIG can't do it: Linux clears that for a sway
# with file capabilities.
GUARD = '''trap "" TERM INT HUP PIPE
dir=$(mktemp -d /tmp/nc.XXXXXX); echo "$dir"
while read -r pid; do pids="$pids $pid"; done
[ -z "$pids" ] || kill -9 $pids
rm -rf "$dir"'''
# Gives the guard its process ID before it becomes the program, so the guard can't miss one.
LAUNCH = 'echo $$; exec "$@" >"$0" 2>&1'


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
        self.result = {
            "status": "interrupted", "step": "start",
            "reason": "no reason recorded: still running, or killed before it could finish",
        }
        self.processes, self.seat, self.guard, self.runtime, self.held = [], None, None, None, []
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

    def pixels(self):
        """The picture's RGB bytes, row by row."""
        _, size, _, data = self.grim("-t", "ppm", "-").split(b"\n", 3)
        if tuple(map(int, size.split())) != self.size:
            raise RuntimeError(f"the picture is {size.decode()}, not {self.options.size}")
        return data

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
        done = subprocess.run([self.tools["grim"], *args], capture_output=True, timeout=20)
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
        process = subprocess.Popen(["/bin/sh", "-c", LAUNCH, str(self.out / f"{name}.log"), *argv], cwd=self.out,
                                   stdin=subprocess.DEVNULL, stdout=self.guard.stdin, start_new_session=True)
        self.processes.append((name, process))

    def open(self):
        options = self.options
        if not re.fullmatch(r"[1-9]\d{0,4}x[1-9]\d{0,4}", options.size):
            raise NotRun(f"--size {options.size} is not WIDTHxHEIGHT")
        if not 0 < options.scale <= 10:
            raise NotRun(f"--scale {options.scale} is not between 0 and 10")
        if not 0 < options.limit <= 86400:
            raise NotRun(f"--limit {options.limit} is not between 1 and 86400 seconds")
        signal.alarm(options.limit)
        self.size = tuple(map(int, options.size.split("x")))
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
        self.guard = subprocess.Popen(["/bin/sh", "-c", GUARD], env={"PATH": os.defpath}, stdin=subprocess.PIPE,
                                      stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, start_new_session=True)
        self.runtime = Path(self.guard.stdout.readline().decode().strip())
        if not self.runtime.is_absolute():
            raise RuntimeError("can't make a folder in /tmp")
        home = self.out / "home"
        home.mkdir()
        config = self.out / "sway.conf"
        config.write_text(f"xwayland disable\noutput HEADLESS-1 mode {options.size} scale {options.scale:g}\n"
                          "default_border none\n")
        env = {
            "PATH": os.environ["PATH"], "LANG": "C.UTF-8", "HOME": str(home), "XDG_RUNTIME_DIR": str(self.runtime),
            "XDG_SESSION_TYPE": "wayland", "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1",
            "WLR_LIBINPUT_NO_DEVICES": "1", "WLR_RENDERER": renderer,
            "RUST_LOG": "warn,bevy_render::renderer=info",
            "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.runtime}/none", "PULSE_SERVER": f"unix:{self.runtime}/none",
        }
        os.environ.clear()
        os.environ.update(env)
        self.step("start Sway")
        self.start("sway", self.tools["sway"], "-c", str(config))
        display = self.until(lambda: next((p for p in self.runtime.glob("wayland-*") if p.is_socket()), None), 15, "display")
        os.environ["WAYLAND_DISPLAY"] = display.name
        self.step("open the editor")
        view = [] if options.steps else ["--view", f"{empty_column(self.project)},0,28"]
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
        if not self.guard:
            return
        if self.seat:
            self.seat.sock.close()
        self.guard.stdin.close()
        for _, process in self.processes:
            process.wait(10)
        if self.guard.wait(10):
            raise RuntimeError(f"can't remove {self.runtime}")


def floors(project):
    maps = json.loads((project / "project.json").read_text())["maps"]
    return [floor for m in maps for _, floor in m["records"]["floors"]]


def empty_column(project):
    """An x with no floor of any map near it."""
    return max((floor["x"] for floor in floors(project)), default=0) + 60


def standard(check):
    """Paint, save, pan and zoom the Map View, then move in Preview, checking that each did its own job."""
    width, height = check.size
    x, y = width * 2 // 5, height * 3 // 5
    reach = round(60 * check.options.scale)
    dx, dy = round(45 * check.options.scale), round(30 * check.options.scale)

    def look(name):
        # With the pointer on the status bar, no hover highlight is in the picture.
        check.move(x, height - 3)
        check.capture(name)
        return check.pixels()

    def color(picture, x, y):
        at = (y * width + x) * 3
        return picture[at:at + 3]

    def tile_width(picture, x, y):
        """How far the painted tile's color runs left and right of a point. 0 if it isn't there."""
        left = right = x
        while color(picture, left - 1, y) == tile:
            left -= 1
        while color(picture, right, y) == tile:
            right += 1
        return right - left

    check.step("1-paint")
    check.key("Ctrl+F")
    before = look("1-empty")
    check.click(x, y)
    painted = look("1-paint")
    changed = [(i, j) for j in range(y - reach, y + reach) for i in range(x - reach, x + reach)
               if color(before, i, j) != color(painted, i, j)]
    if not changed:
        raise AssertionError("the click painted nothing")
    x, y = ((min(axis) + max(axis)) // 2 for axis in zip(*changed))
    tile = color(painted, x, y)
    first = tile_width(painted, x, y)

    check.step("2-save")
    count = len(floors(check.project))
    check.key("Ctrl+S")
    check.until(lambda: len(floors(check.project)) != count, 5, "saved floor")
    if len(floors(check.project)) != count + 1:
        raise AssertionError(f"{count} floors became {len(floors(check.project))}, expected one more")

    check.step("3-pan")
    check.drag(x, y, dx, dy, "middle")
    x, y = x + dx, y + dy
    panned = tile_width(look("3-pan"), x, y)
    if abs(panned - first) > 2:
        raise AssertionError(f"the tile didn't follow the drag: {first} px wide before, {panned} px at the new place")

    check.step("4-zoom")
    check.wheel(x, y, -40, "Ctrl")
    zoomed = tile_width(look("4-zoom"), x, y)
    if zoomed < first + 3:
        raise AssertionError(f"the tile didn't grow under the pointer: {first} px wide before, {zoomed} px after")

    check.step("5-preview")
    maps = {m["id"]: m for m in json.loads((check.project / "project.json").read_text())["maps"]}
    args = check.options.editor_args
    opened = int(args[args.index("--map") + 1]) if "--map" in args else min(maps)
    if not maps[opened]["records"].get("start"):
        check.record("skipped", step="5-preview", reason="the map has no start")
        return
    # A strip of the right column, inside Preview's picture. Rows that lack the empty dock's color are the picture.
    left, right = (width - round(inset * check.options.scale) for inset in (300, 20))

    def strip(picture, row):
        return picture[(row * width + left) * 3:(row * width + right) * 3]

    empty = check.pixels()
    stopped = b"".join(strip(empty, row) for row in range(height))
    dock = Counter(stopped[i:i + 3] for i in range(0, len(stopped), 3)).most_common(1)[0][0]
    check.key("Space")
    playing = look("5-play")
    rows, run = [], []
    for row in range(height):
        line = strip(playing, row)
        run = [] if dock in (line[i:i + 3] for i in range(0, len(line), 3)) else [*run, row]
        rows = max(rows, run, key=len)
    if len(rows) < 100 * check.options.scale:
        raise AssertionError("Play showed no picture. This check needs a start you can play from")
    # Blank means the empty dock again, as in #408. A picture that turned another flat color doesn't count.
    blank_line = dock * (right - left)
    for key in ("Up", "Right"):
        check.record("key", key=key)
        still = check.pixels()
        check.press(key)
        time.sleep(0.03)
        check.release()
        end, samples = time.monotonic() + 0.6, []
        while time.monotonic() < end:
            samples.append(check.pixels())
        check.settle()
        check.capture(f"5-{key.lower()}")
        blank = sum(all(strip(now, row) == blank_line for row in rows) for now in samples)
        moved = any(strip(now, row) != strip(still, row) for now in samples for row in rows)
        check.record("samples", key=key, taken=len(samples), blank=blank)
        if not moved:
            raise AssertionError(f"{key} didn't move the view")
        if blank:
            raise AssertionError(f"the picture was blank in {blank} of {len(samples)} samples after {key}")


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
    try:
        check.close()
    except Exception as error:
        status, reason = "failed", f"{reason or 'the checks passed'}, but cleanup failed: {error}"
    check.result.update(status=status, reason=reason)
    check.save_result()
    at = f" at {check.result['step']}: {reason}" if reason else ""
    print(f"{status}{at}\n{check.out / 'result.json'}", flush=True)
    return EXIT[status]


if __name__ == "__main__":
    sys.exit(main())
