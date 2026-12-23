"""R2 probe: hold Up in the real editor, sample frames while held, uncheck the box, hold again.
hold_probe.py EDITOR PROJECT OUT
Needs drive.py, seat.py and points.json from the evidence folder beside it."""
import sys, time, json
from pathlib import Path
import drive
ed, proj, out = (Path(a).resolve() for a in sys.argv[1:4])
r = drive.Run(ed, proj, out)
BOX = (1014, 73, 1358, 267)
def hold(tag, seconds):
    seen, t0 = [], time.monotonic()
    r.seat.raw_key("Up", 1); r.seat.roundtrip()
    while time.monotonic() - t0 < seconds:
        f = r.frame(); seen.append((round(time.monotonic() - t0, 2), hash(f.crop(BOX).tobytes()), f))
    r.seat.raw_key("Up", 0); r.seat.roundtrip(); r.settle()
    end = r.frame(tag + "-released")
    rest = hash(end.crop(BOX).tobytes())
    late = [s for s in seen if s[0] > seconds - 2.5]
    flips = sum((a[1] == rest) != (b[1] == rest) for a, b in zip(late, late[1:]))
    odd = next((s for s in late if s[1] != rest), None)
    if odd: odd[2].save(out / f"{tag}-mid-nudge.png")
    print(tag, "samples", len(seen), "distinct pictures", len({s[1] for s in seen}), "| last 2.5 s:", len(late), "samples, rest<->nudge changes", flips)
    # After release nothing more may move.
    time.sleep(1); print(tag, "still after release:", r.frame().tobytes() == end.tobytes())
try:
    r.click("play"); r.click("away"); r.frame("start")
    hold("lower", 7)
    r.click("preview"); r.click("lower_camera"); r.click("away"); r.frame("unchecked-at-wall")
    r.click("stop"); r.click("play"); r.click("away"); r.frame("higher-start")
    hold("higher", 7)
    print("saved unchanged:", (r.project / "project.json").read_bytes() == r.manifest)
finally:
    r.close()
