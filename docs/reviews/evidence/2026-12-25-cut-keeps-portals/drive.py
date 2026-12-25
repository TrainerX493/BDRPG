"""Steps for tools/native-check.py on the Archive map that `walk create` writes. run.sh starts them.

The Archive has five floors in columns 0-2, rows 0-1, the Start on (0, 1) and one portal from
(2, 0) to (0, 1). OUT is named WINDOW-CASE-SIDE. What happened goes to outcome.json."""
import json, time
from pathlib import Path


def run(check):
    window, case, side = check.out.name.rsplit("-", 2)
    at = json.loads(Path(__file__).with_name("points.json").read_text())[window]
    (ox, oy), cell = at["origin"], at["cell"]
    file = check.project / "project.json"
    result = {}

    def spot(x, z):
        """The middle of a cell on screen."""
        return round(ox + (x + 0.5) * cell), round(oy + (z + 0.5) * cell)

    def select(a, b):
        check.key("Ctrl+M")
        (x, y), (u, v) = spot(*a), spot(*b)
        check.drag(x, y, u - x, v - y)

    def capture(name):
        check.move(check.size[0] // 2, 10)
        time.sleep(1)
        check.capture(name)

    def paste(x, z):
        check.key("Ctrl+V")
        check.click(*spot(x, z))
        check.key("Escape")

    def saved(when):
        """Save, then list the open map's portals as [from cell, to cell]."""
        check.key("Ctrl+S")
        time.sleep(1)
        records = json.loads(file.read_text())["maps"][at["map"]]["records"]
        cells = {key: [c["x"], c["z"]] for key, c in records["floors"]}
        portals = {str(key): [cells[t["from"]], cells[t["to"]]] for key, t in transitions(records)}
        result[when] = {"floors": len(cells), "portals": portals}

    check.step("turn on Links, which draws a portal as a violet arrow")
    check.click(*at["overlays"])
    check.click(*at["links"])
    check.key("Escape")
    if case == "whole":
        check.step("cut every floor, which asks about the Start, then paste the room twice")
        select((0, 0), (2, 1))
        check.key("Ctrl+X")
        capture("asked")
        check.click(*at["cut"])
        capture("cut")
        saved("after the cut")
        paste(1, 1)
        paste(6, 3)
        capture("pasted twice")
        saved("after two pastes")
        for _ in range(3):
            check.key("Ctrl+Z")
        saved("after three Undos")
        for _ in range(3):
            check.key("Ctrl+Shift+Z")
        saved("after three Redos")
    elif case == "part":
        check.step("cut the floors without (0, 1), where the portal ends")
        select((1, 0), (2, 1))
        check.key("Ctrl+X")
        capture("asked")
        check.click(*at["cut"])
        capture("cut")
        paste(6, 3)
        saved("after the paste")
    else:
        check.step("paste a second room, which has no Start, then move it with cut and paste")
        select((0, 0), (2, 1))
        check.key("Ctrl+C")
        paste(6, 1)
        saved("before the move")
        select((4, 0), (8, 2))
        check.key("Delete")
        capture("delete asked")
        check.key("Escape")
        check.key("Ctrl+X")
        capture("cut pressed")
        if side == "before":
            check.click(*at["cut"])
        capture("cut")
        paste(6, 4)
        capture("moved")
        saved("after the move")
    (check.out / "outcome.json").write_text(json.dumps(result) + "\n")


def transitions(records):
    listed = records["transitions"]
    return [(t["id"], t) if isinstance(t, dict) else t for t in listed]
