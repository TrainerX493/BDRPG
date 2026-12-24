import time

def run(c):
    c.key("Space")
    c.step("walk, strafe, turn and run from Start")
    start = time.monotonic()
    frames = 0
    with (c.out / "frames.rgb").open("wb") as f:
        def capture_until(end):
            nonlocal frames
            while time.monotonic() < end:
                f.write(c.pixels())
                c.record("frame", number=frames)
                frames += 1
                time.sleep(max(0, start + frames / 24 - time.monotonic()))
        capture_until(start + 0.4)
        for chord, duration in [("W", .04), ("Shift+S", .04), ("D", .04), ("Shift+Q", 1.35), ("Shift+E", 1.35), ("A", .04)]:
            c.record("press", key=chord)
            c.press(chord)
            capture_until(time.monotonic() + duration)
            c.release()
            c.record("release", key=chord)
            capture_until(time.monotonic() + .55)
    c.settle()
    c.capture("end")
