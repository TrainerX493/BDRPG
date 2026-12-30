"""Real input-method (zwp_input_method_v2) text, cursor shapes and touchless hover, through native-check --steps."""
import struct, subprocess, time


def run(check):
    s = check.seat
    events = []
    plain = s.roundtrip
    def rt():
        got = plain(); events.extend(got); return got
    s.roundtrip = rt
    reg = s.new(); s.send(1, 1, struct.pack("<I", reg))
    names = {}
    for obj, op, body in rt():
        if obj == reg and op == 0:
            n, l = struct.unpack_from("<II", body); names[body[8:8 + l - 1].decode()] = n
    def bind(i):
        new, raw = s.new(), i.encode() + b"\0"
        s.send(reg, 0, struct.pack("<I", names[i]) + struct.pack("<I", len(raw)) + raw + b"\0" * (-len(raw) % 4) + struct.pack("<II", 1, new))
        return new
    seat = bind("wl_seat"); mgr = bind("zwp_input_method_manager_v2")
    im = s.new(); s.send(mgr, 0, struct.pack("<II", seat, im)); rt()
    check.record("globals", names=sorted(names)); print("im events", [(o, op) for o, op, _ in events if o != reg][-8:], "im id", im)
    def ops(): return [op for obj, op, _ in events if obj == im]
    def text(t):
        r = t.encode() + b"\0"; return struct.pack("<I", len(r)) + r + b"\0" * (-len(r) % 4)
    def commit(): rt(); s.send(im, 3, struct.pack("<I", ops().count(5))); rt()
    def log(what): check.record("im", what=what, activate=ops().count(0), deactivate=ops().count(1)); print(what, "activate", ops().count(0), "deactivate", ops().count(1), flush=True)
    def cursor(name):
        p = check.out / f"{name}.png"; time.sleep(.3); check.grim("-c", str(p))
    w, h = check.size
    import glob
    sock = glob.glob(str(check.runtime / "sway-ipc.*"))[0]
    for ws in ("2", "1"):  # refocus, so sway tells the editor's text input about the input method
        subprocess.run(["swaymsg", "-s", sock, "workspace", ws], check=True, capture_output=True); time.sleep(.6)
    check.settle()
    check.step("cursor shapes")
    for i, (x, y) in enumerate(((384, 34), (100, 61), (600, 400), (232, 300), (91, 12), (900, 300))):
        check.move(x, y); cursor(f"cursor-{i}")
    log("before focus")
    check.step("elevation field by IME")
    check.click(384, 34); check.key("Ctrl+A"); rt(); log("elevation focused")
    s.send(im, 1, text("0.7") + struct.pack("<ii", 0, 3)); commit(); time.sleep(.4); check.grim(str(check.out / "preedit.png"))
    s.send(im, 1, text("") + struct.pack("<ii", 0, 0)); s.send(im, 0, text("0.75")); commit(); time.sleep(.4)
    check.key("Enter"); check.move(w * 2 // 5, h - 3); check.capture("ime-elevation"); log("elevation entered")
    check.step("search by IME")
    check.click(101, 61); check.click(80, 100); rt(); log("search focused")
    s.send(im, 0, text("28é")); commit(); time.sleep(.4)
    check.key("Enter"); check.move(w * 2 // 5, h - 3); check.capture("ime-search")
    check.key("Escape"); check.click(600, 400); rt(); log("left the field")
