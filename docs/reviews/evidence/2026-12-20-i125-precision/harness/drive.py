"""Drive one bdrpg-editor in a private headless Sway from commands in a FIFO.

Usage: drive.py EDITOR OUT_DIR PROJECT_DIR FIFO [editor args...]
Commands: click X Y | drag X0 Y0 X1 Y1 | rapid KEY... | clickrapid X Y KEY... | shifttab | key NAME [ctrl] | type TEXT | shot NAME | wait SECONDS | quit
"""
import hashlib, io, json, os, shutil, subprocess, sys, tempfile, time
from pathlib import Path
from PIL import Image
import struct
from seat import KEYS, Seat

HERE = Path(__file__).resolve().parent
SIZE = (1280, 720)
editor, out, project, fifo = (Path(a) for a in sys.argv[1:5])
extra = sys.argv[5:]
out.mkdir(parents=True, exist_ok=True)
rt = Path(tempfile.mkdtemp(prefix="i125.", dir="/tmp"))
home = out / "home"
home.mkdir(exist_ok=True)
env = {
    "PATH": "/usr/bin", "LANG": "C.UTF-8", "HOME": str(home), "XDG_RUNTIME_DIR": str(rt),
    "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1", "WLR_LIBINPUT_NO_DEVICES": "1",
    "WLR_RENDERER": "pixman", "XDG_SESSION_TYPE": "wayland", "RUST_LOG": "warn,wgpu=error",
    "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/none", "PULSE_SERVER": f"unix:{rt}/none",
}
procs = []

def record(event, **data):
    with (out / "actions.jsonl").open("a") as f:
        print(json.dumps(dict(ns=time.monotonic_ns(), event=event, **data)), file=f)

def start(*argv):
    log = (out / (Path(argv[0]).name + ".log")).open("ab")
    p = subprocess.Popen(argv, env=env, cwd=out, stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
    procs.append(p)
    record("start", pid=p.pid, argv=[str(a) for a in argv])
    return p

def until(test, seconds, what):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if got := test():
            return got
        time.sleep(0.05)
    raise TimeoutError(f"no {what} within {seconds} s")

def frame(name=None):
    png = subprocess.run(["/usr/bin/grim", "-"], env=env, check=True, capture_output=True, timeout=10).stdout
    if name:
        (out / f"{name}.png").write_bytes(png)
        record("capture", name=name, sha256=hashlib.sha256(png).hexdigest())
    return Image.open(io.BytesIO(png)).convert("RGB")

def settle():
    end, last, same = time.monotonic() + 2, None, 0
    while same < 2 and time.monotonic() < end:
        now = frame().tobytes()
        same = same + 1 if now == last else 0
        last = now
        time.sleep(0.08)

try:
    start("/usr/bin/sway", "-c", str(HERE / "sway.conf"))
    sock = until(lambda: next((p for p in rt.glob("wayland-*") if p.is_socket()), None), 15, "Sway")
    env["WAYLAND_DISPLAY"] = sock.name
    seat = Seat(str(sock), SIZE)
    start(str(editor), str(project), *extra)
    until(lambda: len(set(frame().resize((64, 36)).getdata())) > 16, 90, "the editor's first frame")
    settle()
    record("ready")
    (out / "READY").write_text("1")
    while True:
        with open(fifo) as f:
            for line in f:
                cmd = line.split()
                if not cmd:
                    continue
                record("cmd", line=line.strip())
                if cmd[0] == "click":
                    at = (int(cmd[1]), int(cmd[2]))
                    seat.pointer_events(("move", at)); time.sleep(0.1)
                    seat.pointer_events(("down",)); time.sleep(0.07)
                    seat.pointer_events(("up",)); settle()
                elif cmd[0] == "drag":
                    x0, y0, x1, y1 = (int(v) for v in cmd[1:5])
                    seat.pointer_events(("move", (x0, y0))); time.sleep(0.1)
                    seat.pointer_events(("down",)); time.sleep(0.1)
                    for i in range(1, 21):
                        seat.pointer_events(("move", (x0 + (x1 - x0) * i // 20, y0 + (y1 - y0) * i // 20)))
                        time.sleep(0.03)
                    time.sleep(0.1)
                    seat.pointer_events(("up",)); settle()
                elif cmd[0] == "rapid":
                    # Every press and release in one write, as a fast typist's batch.
                    seat.send(b"".join(
                        seat.msg(seat.keyboard, 1, struct.pack("<3I", seat.now(), KEYS[name], state))
                        for name in cmd[1:] for state in (1, 0)))
                    seat.roundtrip(); settle()
                elif cmd[0] == "clickrapid":
                    # A click and keys in one write, so they can share one frame.
                    at = (int(cmd[1]), int(cmd[2]))
                    seat.pointer_events(("move", at)); time.sleep(0.1)
                    out_ = b""
                    for st in (1, 0):
                        out_ += seat.msg(seat.pointer, 2, struct.pack("<3I", seat.now(), 0x110, st)) + seat.msg(seat.pointer, 4)
                    out_ += b"".join(seat.msg(seat.keyboard, 1, struct.pack("<3I", seat.now(), KEYS[name], state))
                        for name in cmd[3:] for state in (1, 0))
                    seat.send(out_); seat.roundtrip(); settle()
                elif cmd[0] == "shifttab":
                    seat.raw_key("Shift", 1)
                    seat.send(seat.msg(seat.keyboard, 2, struct.pack("<4I", 1, 0, 0, 0)))
                    seat.raw_key("Tab", 1); time.sleep(0.03); seat.raw_key("Tab", 0)
                    seat.raw_key("Shift", 0)
                    seat.send(seat.msg(seat.keyboard, 2, struct.pack("<4I", 0, 0, 0, 0)))
                    seat.roundtrip(); settle()
                elif cmd[0] == "key":
                    seat.key(cmd[1], ctrl=len(cmd) > 2); settle()
                elif cmd[0] == "type":
                    for c in line.split(" ", 1)[1].rstrip("\n"):
                        seat.key(c)
                    settle()
                elif cmd[0] == "shot":
                    settle(); frame(cmd[1])
                elif cmd[0] == "wait":
                    time.sleep(float(cmd[1])); settle()
                elif cmd[0] == "quit":
                    raise SystemExit
                (out / "DONE").write_text(line)
finally:
    for p in reversed(procs):
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill(); p.wait()
        record("reaped", pid=p.pid, status=p.returncode)
    shutil.rmtree(rt, ignore_errors=True)
