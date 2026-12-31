"""Rename the first map, type a new name without Enter and close the window as a compositor does.

Records what the editor did: it either quit at once, or asked. After a question it cancels, closes
again and saves. The trace ends with the map names in the project file.
"""
import json
import subprocess
import time


def names(check):
    return [m["name"] for m in json.loads((check.project / "project.json").read_text())["maps"]]


def run(check):
    editor = dict(check.processes)["editor"]

    def close():
        sock = next(check.runtime.glob("sway-ipc*.sock"))
        check.record("close window")
        subprocess.run(["swaymsg", "-s", str(sock), "kill"], check=True, capture_output=True)
        time.sleep(1.5)

    def ended():
        check.record("editor quit", code=editor.wait(10), names_in_file=names(check))
        check.processes.remove(("editor", editor))

    check.record("start", names_in_file=names(check))
    check.step("type a name")
    check.click(*ROW, "right")
    check.capture("1-menu")
    check.click(*RENAME)
    for key in "GARDEN":
        check.key(key)
    check.capture("2-typed")

    check.step("close the window")
    close()
    if editor.poll() is not None:
        return ended()
    check.settle()
    check.capture("3-asked")

    check.step("cancel, then close again and save")
    check.click(*CANCEL)
    check.move(640, 717)
    check.capture("4-cancelled")
    close()
    check.settle()
    # Check.click waits for a still picture, and the editor quits here.
    check.record("click", at=SAVE, button="left")
    check.move(*SAVE)
    check.seat.button("left", True)
    time.sleep(0.07)
    check.seat.button("left", False)
    ended()


ROW, RENAME, CANCEL, SAVE = (55, 100), (87, 160), (535, 384), (427, 384)
