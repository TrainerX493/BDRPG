"""Samples the Preview picture while it moves: walk, blocked nudge, turn, look around."""
import json, time
X, Y, W, H = 928, 73, 344, 194
DOCK = b'\x1b' * 3  # the empty dock behind the picture

def sample(c, name, ms, act):
    t0 = time.monotonic(); rows = []; act()
    while (time.monotonic() - t0) * 1000 < ms:
        a = (time.monotonic() - t0) * 1000
        raw = c.grim("-t", "ppm", "-g", f"{X},{Y} {W}x{H}", "-").split(b"\n", 3)[3]
        b = (time.monotonic() - t0) * 1000
        colors = {raw[i:i+3] for i in range(0, len(raw), 3)}
        colors = 0 if colors == {DOCK} else len(colors)
        rows.append([round(a), round(b), colors])
    c.release()
    blank = sum(r[2] == 0 for r in rows)
    print(f"{name}: {blank} of {len(rows)} blank", [(r[0], r[2]) for r in rows], flush=True)
    c.settle()

def run(c):
    c.click(945, 61)
    c.move(400, 700); c.capture("play")
    def tap(k):
        def f():
            c.press(k); time.sleep(.03); c.release()
        return f
    sample(c, "walk", 500, tap("Up"))
    sample(c, "walk2", 500, tap("Up"))
    for i in range(3): sample(c, f"blocked{i}", 500, tap("Up"))
    sample(c, "turn", 500, tap("Right"))
    sample(c, "turnback", 500, tap("Left"))
    def look():
        c.seat.move((X+W//2, Y+H//2)); time.sleep(.1); c.seat.button("left", True); time.sleep(.1)
    look()
    t=[0]
    rows=[]
    for i in range(1,16):
        c.seat.move((X+W//2+i*6, Y+H//2+i*2))
        raw = c.grim("-t", "ppm", "-g", f"{X},{Y} 80x{H}", "-").split(b"\n", 3)[3]
        rows.append(0 if raw == DOCK * (len(raw) // 3) else len({raw[i:i+3] for i in range(0, len(raw), 3)}))
    c.capture("looking")
    print("look:", sum(r==0 for r in rows), "of", len(rows), "blank", rows, flush=True)
    c.seat.button("left", False); c.settle(); c.capture("end")
