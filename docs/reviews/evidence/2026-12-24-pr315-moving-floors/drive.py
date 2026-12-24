"""Steps for tools/native-check.py on the project that fixture.py writes. run.sh starts them.

OUT is named WINDOW-CASE-SIDE. What each step saved goes to outcome.json; run.sh collects it."""
import json, time
from pathlib import Path


def run(check):
    window, case, side = check.out.name.rsplit("-", 2)
    at = json.loads(Path(__file__).with_name("points.json").read_text())[window]
    cell, result = at["cell"], {}
    ox, oy = at["origin"]
    file = check.project / "project.json"

    def spot(x, z):
        """The middle of a cell on screen."""
        return round(ox + (x + 0.5) * cell), round(oy + (z + 0.5) * cell)

    def capture(name, hover=None):
        check.move(*(hover or (check.size[0] // 2, 10)))
        time.sleep(1)
        check.capture(name)

    def paint(a, b=None):
        (x, y), (u, v) = spot(*a), spot(*(b or a))
        check.drag(x, y, u - x, v - y) if b else check.click(x, y)

    def saved(name):
        """Save, then list each column's floors and the authored sides, by ID."""
        check.key("Ctrl+S")
        time.sleep(1)
        records = json.loads(file.read_text())["maps"][at["map"][case]]["records"]
        cells = {i: c for i, c in records["floors"]}
        columns = {}
        for i, c in cells.items():
            columns.setdefault(f"({c['x']}, {c['z']})", []).append(f"#{i} at {c['level_tenths'] / 100:.2f}")
        sides = [f"{b['boundary']['kind']} #{b['boundary']['id']} {b['side']} of floor #{b['floor']}"
                 f" at {cells[b['floor']]['level_tenths'] / 100:.2f}" for b in records["boundaries"]]
        result[name] = {"painted columns": {k: v for k, v in columns.items() if k in PAINTED[case]}, "sides": sides}

    if case == "raise":
        check.step("paint 0.30 over three floors at 0.20 in one drag")
        capture("hover", spot(1, 0))
        paint((1, 0), (3, 0))
        capture("raised")
        saved("after painting")
        check.step("undo, then redo")
        check.key("Ctrl+Z")
        saved("after Undo")
        check.key("Ctrl+Shift+Z")
        saved("after Redo")
        check.step("play, and walk north from #13 to the painted row")
        check.click(*at["play"])
        time.sleep(1)
        check.key("Up")
        time.sleep(1)
        capture("facing-the-painted-row")
        check.key("Up")
        time.sleep(1)
        capture("walked-onto-it")
    elif case == "shared":
        check.step("paint 0.30 over #9 alone, then over #14 across the shared wall")
        paint((3, 1))
        saved("after one side")
        capture("one-side")
        paint((3, 2))
        saved("after both sides")
        capture("both-sides")
    elif case == "far":
        check.step("paint 1.00 over a floor at 0.20")
        paint((1, 1))
        capture("stacked")
        saved("after painting")
    else:
        check.step("paint 0.50 between two stacked floors")
        capture("hover", spot(1, 1))
        paint((1, 1))
        capture("two-could-move")
        saved("after the stack")
        check.step("paint 0.50 where the neighbor already has a wall")
        capture("hover-taken-side", spot(3, 1))
        paint((3, 1))
        capture("side-taken")
        saved("after the walls")
    (check.out / "outcome.json").write_text(json.dumps(result) + "\n")


PAINTED = {"raise": ["(1, 0)", "(2, 0)", "(3, 0)"], "shared": ["(3, 1)", "(3, 2)"], "far": ["(1, 1)"],
           "refused": ["(1, 1)", "(3, 1)"]}
