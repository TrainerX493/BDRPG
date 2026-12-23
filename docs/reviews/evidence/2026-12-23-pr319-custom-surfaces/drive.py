"""PR 319: inspect and frame a custom surface from Diagnostics, with real pointer and key input.

Usage: python3 drive.py EDITOR PROJECT OUT SIDE WxH SCALE CASE
Cases: surface (the row's menu, both choices, Find and an offscreen surface; the before build has
only the old menu), long (after only: Inspect a surface that runs out of view while the blocked path
doesn't; needs fixture-long), input (paint, pan and zoom the Map View).
It drives a private headless Sway with the Run class of the #335 evidence. The input trace, with
each capture's hash, is actions.jsonl in OUT.
"""
import importlib.util, json, signal, struct, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("drive335", HERE.parent / "2026-12-23-i335-camera-height/drive.py")
base = importlib.util.module_from_spec(spec)
spec.loader.exec_module(base)
base.POINTS = json.loads((HERE / "points.json").read_text())
BTN_RIGHT = 0x111
# In points.json, "height" is the caret Run.settle leaves out: here the Find field's.


def right_click(run, at):
    seat = run.seat
    seat.pointer_events(("move", at))
    time.sleep(0.1)
    for state in (1, 0):
        seat.send(seat.msg(seat.pointer, 2, struct.pack("<3I", seat.now(), BTN_RIGHT, state)) + seat.msg(seat.pointer, 4))
        seat.roundtrip()
        time.sleep(0.07)
    run.settle()


def menu(run, item=None):
    """Right-click the first Diagnostics row, then choose the item in that place of its menu."""
    x, y = run.points["row"]
    run.record("right-click", at=[x, y])
    right_click(run, [x, y])
    if item is not None:
        at = [x + run.points["menu"][0], y + run.points["menu"][1][item]]
        run.record("choose", item=item, at=at)
        run.seat.pointer_events(("move", at))
        time.sleep(0.1)
        run.seat.pointer_events(("down",))
        time.sleep(0.07)
        run.seat.pointer_events(("up",))
        run.settle()


def park(run):
    """Rest the pointer where nothing reacts to it."""
    run.seat.pointer_events(("move", run.points["park"]))
    time.sleep(0.8)
    run.settle()


def surface(run, side):
    park(run)
    run.frame("0-start")
    menu(run)
    run.frame("1-menu")
    if side == "before":
        return
    # Frame problem, the diagnosed Tile Space, the other one, Inspect surface, Inspect and frame.
    run.key("Escape")
    menu(run, 3)
    park(run)
    run.frame("2-inspected")
    menu(run, 4)
    park(run)
    run.frame("3-framed")
    run.click("find")
    run.key("7")
    park(run)
    run.frame("4-find-7")
    run.drag("middle-", run.points["pan_from"], run.points["pan_away"])
    run.frame("5-panned-away")
    menu(run, 3)
    park(run)
    run.frame("6-inspected-offscreen")
    menu(run, 0)
    park(run)
    run.frame("7-frame-problem")


def long(run):
    park(run)
    run.frame("0-start")
    menu(run)
    run.frame("1-menu")
    run.key("Escape")
    menu(run, 3)
    park(run)
    run.frame("2-inspected")


def input_check(run):
    park(run)
    run.frame("0-start")
    run.key("E", ctrl=True)
    run.click("cell")
    run.frame("1-erased")
    run.key("F", ctrl=True)
    run.click("cell")
    run.frame("2-painted")
    run.drag("middle-", run.points["pan_from"], [90, 60])
    run.frame("3-panned")
    run.record("ctrl+wheel", steps=-40)
    run.seat.ctrl_wheel(-40)
    run.settle()
    run.frame("4-zoomed")


def main():
    editor, project, out = (Path(a).resolve() for a in sys.argv[1:4])
    side, size, scale, case = sys.argv[4:8]
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    run = base.Run(editor, project, out, size, scale)
    try:
        if case == "surface":
            surface(run, side)
        elif case == "long":
            long(run)
        elif case == "input":
            input_check(run)
        else:
            run.frame("0-start")
        if run.editor.poll() is not None:
            raise RuntimeError("editor exited")
        same = (run.project / "project.json").read_bytes() == run.manifest
        run.record("saved project", unchanged=same)
    finally:
        run.close()
    print(size, scale, side, case, "captured; saved project unchanged:", same)


if __name__ == "__main__":
    main()
