"""Steps for tools/native-check.py on the Strata sample. run.sh starts them.

OUT is named WINDOW-CASE-SIDE. What happened goes to outcome.json; run.sh collects it."""
import json, time
from pathlib import Path


def run(check):
    def capture(name):
        time.sleep(1)  # A busy machine can take a moment to draw what a click did.
        check.capture(name)

    window, case, side = check.out.name.rsplit("-", 2)
    at = json.loads(Path(__file__).with_name("points.json").read_text())[window]
    width = check.size[0]

    def part(area):
        picture, (x0, y0, x1, y1) = check.pixels(), at[area]
        return b"".join(picture[(y * width + x0) * 3:(y * width + x1) * 3] for y in range(y0, y1))

    def look(name, area):
        """A capture, and its pixels in an area, with the pointer parked on the menu bar."""
        check.move(width // 2, 10)
        capture(name)
        return part(area)

    file = check.project / "project.json"
    saved, status = file.read_bytes(), look("start", "status")
    result = {}
    if case == "settings":
        check.step("choose Reference band")
        check.click(*at["layers"])
        capture("open")
        legend = part("legend")  # The menu's first row.
        check.click(*at["band"])
        capture("band")
        result["the menu is open after choosing Reference band"] = part("legend") == legend
        if side == "after":
            check.step("type a band and change Outline only in the same menu")
            check.click(*at["number"])
            check.key("Ctrl+A")
            check.key("0")
            check.key("Enter")
            capture("zero")
            check.click(*at["outline"])
            capture("outline")
            result["the menu is open after two more changes"] = part("legend") == legend
            check.step("press Esc")
            check.key("Escape")
            capture("escape")
            result["the menu is open after Esc"] = part("legend") == legend
    elif case == "drag":
        def stroke():
            check.drag(*at["empty"], round(80 * check.options.scale), 0)

        check.key("Ctrl+F")
        before = look("before", "map")
        check.step("drag on the map with the menu open")
        check.click(*at["layers"])
        capture("open")
        legend = part("legend")
        stroke()
        capture("dragged")
        result["the menu is open after a drag on the map"] = part("legend") == legend
        check.step("press Esc and drag again")
        check.key("Escape")
        result["the drag changed the map view"] = look("closed", "map") != before
        stroke()
        result["a drag after Esc changed the map view"] = look("next", "map") != before
    else:
        key, spot = {"paint": ("Ctrl+F", "empty"), "erase": ("Ctrl+E", "floor"), "select": ("Ctrl+M", "floor")}[case]
        check.key(key)
        before = look("before", "map")
        check.step("close the menu with a click on the map")
        check.click(*at["layers"])
        capture("open")
        check.click(*at[spot])
        result["the closing click changed the map view"] = look("closed", "map") != before
        result["the closing click changed the status bar"] = look("closed-status", "status") != status
        check.step("click again")
        check.click(*at[spot])
        result["the next click changed the map view"] = look("next", "map") != before
    if case in ("settings", "select"):
        result["the status bar still says Revision 0 and Saved"] = look("end", "status") == status
    result["project.json is unchanged"] = file.read_bytes() == saved
    (check.out / "outcome.json").write_text(json.dumps(result, indent=2) + "\n")
