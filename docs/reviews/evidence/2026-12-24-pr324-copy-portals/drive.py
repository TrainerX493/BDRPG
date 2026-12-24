"""Steps for tools/native-check.py on the Archive map that `walk create` writes. run.sh starts them.

The Archive has five floors in columns 0-2, rows 0-1, and one portal from (2, 0) to (0, 1).
OUT is named WINDOW-CASE-SIDE. What happened goes to outcome.json; run.sh collects it."""
import json, time
from pathlib import Path


def run(check):
    window, case, side = check.out.name.rsplit("-", 2)
    at = json.loads(Path(__file__).with_name("points.json").read_text())[window]
    (ox, oy), cell = at["origin"], at["cell"]
    file = check.project / "project.json"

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

    def saved():
        """Save, then list the open map's portals as [from cell, to cell]."""
        check.key("Ctrl+S")
        time.sleep(1)
        records = json.loads(file.read_text())["maps"][at["map"]]["records"]
        cells = {key: [c["x"], c["z"]] for key, c in records["floors"]}
        portals = {str(key): [cells[t["from"]], cells[t["to"]]] for key, t in transitions(records)}
        return {"floors": len(cells), "portals": portals}

    check.step("turn on Links, which draws a portal as a violet arrow")
    check.click(*at["overlays"])
    check.click(*at["links"])
    check.key("Escape")
    result = {}
    if case == "whole":
        check.step("copy every floor, turn it once and paste it at (6, 0)")
        select((0, 0), (2, 1))
        check.key("Ctrl+C")
        capture("copied")
        check.key("Ctrl+V")
        check.key("R")
        check.move(*spot(6, 1))
        time.sleep(1)
        check.capture("preview")
        check.click(*spot(6, 1))
        check.key("Escape")
        capture("pasted")
        result["after the paste"] = saved()
        check.step("undo, then redo")
        check.key("Ctrl+Z")
        result["after Undo"] = saved()
        check.key("Ctrl+Shift+Z")
        capture("redone")
        result["after Redo"] = saved()
    elif case == "part":
        check.step("copy the floors without (0, 1), where the portal ends")
        select((1, 0), (2, 1))
        check.key("Ctrl+C")
        capture("copied")
        check.key("Ctrl+V")
        check.click(*spot(6, 1))
        check.key("Escape")
        capture("pasted")
        result["after the paste"] = saved()
    else:
        check.step("cut every floor and paste it back at (6, 1)")
        select((0, 0), (2, 1))
        check.key("Ctrl+X")
        capture("asked")
        check.click(*at["cut"])
        capture("cut")
        check.key("Ctrl+V")
        check.click(*spot(6, 1))
        check.key("Escape")
        capture("pasted")
        result["after the paste"] = saved()
    (check.out / "outcome.json").write_text(json.dumps(result) + "\n")


def transitions(records):
    listed = records["transitions"]
    return [(t["id"], t) if isinstance(t, dict) else t for t in listed]
