"""#292: the Preview palette with real pointer and key input on private headless Sway.

Usage: python3 drive.py EDITOR PROJECT OUT WxH SCALE CASE
Cases: look:KEYS (Play with the default camera, then one capture per key, with U, D, L and R for
the arrows) and input (paint a floor and a wall, pan and zoom the Map View, then Reload and walk).
Uses drive.py, points.json and seat.py from the #335 and #314 evidence. Both builds have the
same controls, so both get exactly the same input. The input trace, with each capture's hash, is
actions.jsonl in OUT.
"""
import importlib.util, signal, sys
from pathlib import Path

spec = importlib.util.spec_from_file_location("drive335", Path(__file__).resolve().parent.parent / "2026-12-23-i335-camera-height/drive.py")
drive335 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(drive335)
ARROWS = {"U": "Up", "D": "Down", "L": "Left", "R": "Right"}


def play(run):
    """Start the walk, then rest the pointer on the status bar, where it covers and presses nothing."""
    run.click("play")
    at = [run.size[0] * 3 // 4, run.size[1] - 8]
    run.record("rest", at=at)
    run.seat.pointer_events(("move", at))
    run.settle()


def look(run, keys):
    play(run)
    run.frame("00-play")
    for i, key in enumerate(keys, 1):
        run.key(ARROWS[key])
        run.frame(f"{i:02}-{key}")


def input_check(run):
    play(run)
    run.frame("0-play")
    run.key("F", ctrl=True)
    run.click("empty_cell")
    run.frame("1-floor")
    run.drag("", run.points["second_cell"], [160, 0])
    run.frame("2-floor-stroke")
    run.key("W", ctrl=True)
    run.click("empty_cell")
    run.frame("3-wall")
    run.drag("middle-", run.points["pan_from"], [90, 60])
    run.frame("4-panned")
    run.seat.pointer_events(("move", run.points["pan_from"]))
    run.record("ctrl+wheel", steps=-40)
    run.seat.ctrl_wheel(-40)
    run.settle()
    run.frame("5-zoomed-out")
    run.record("ctrl+wheel", steps=20)
    run.seat.ctrl_wheel(20)
    run.settle()
    run.frame("6-zoomed-in")
    run.click("away")
    run.key("Right")
    run.frame("7-walk-turned")
    run.key("Up")
    run.frame("8-walk-step")


editor, project, out = (Path(a).resolve() for a in sys.argv[1:4])
size, scale = sys.argv[4:6]
case, _, keys = sys.argv[6].partition(":")
signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
run = drive335.Run(editor, project, out, size, scale)
try:
    look(run, keys) if case == "look" else input_check(run)
    if run.editor.poll() is not None:
        raise RuntimeError("editor exited")
    same = (run.project / "project.json").read_bytes() == run.manifest
    run.record("saved project", unchanged=same)
finally:
    run.close()
print(out, "captured; saved project unchanged:", same)
