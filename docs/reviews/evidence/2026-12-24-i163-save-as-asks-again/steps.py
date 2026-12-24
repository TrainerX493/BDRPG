"""#163 in the real editor, through tools/native-check.py --steps: the project in the folder that Save As
asked about changes while its question is open.

There is no folder picker on the private display, so the editor asks for a typed path. It starts as the
open project's folder, and the "x" typed after it makes that "projectx", which this makes first.
run.sh puts beside the project the case and the side (which build this is), and two versions of another
project, first.json and second.json.
"""
import json

# The button's middle in the question, and in the one that comes back, whose extra line moves it.
BUTTONS = {
    ("replaced", 1.0): (480, 416), ("repaired", 1.0): (517, 432), "again 1.0": (480, 425),
    ("replaced", 1.5): (378, 431), ("repaired", 1.5): (435, 443), "again 1.5": (378, 443),
}


def run(check):
    inputs, scale = check.options.project.parent, check.options.scale
    case, side = (inputs / "case").read_text().split()
    first, second = ((inputs / name).read_bytes() for name in ("first.json", "second.json"))
    # What Save As finds, and what is there by the press.
    found, by_then = {"replaced": (first, second), "repaired": (first[:len(first) // 2], first)}[case]
    target = check.out / "projectx"
    file = target / "project.json"
    target.mkdir()
    file.write_bytes(found)
    mine = {m["name"] for m in json.loads((check.project / "project.json").read_text())["maps"]}

    def shot(name):
        # The dialog's text cursor may blink, so don't wait for a still picture here.
        check.move(640, check.size[1] - 3)
        check.capture(name)

    def state():
        data = file.read_bytes()
        try:
            names = {m["name"] for m in json.loads(data)["maps"]}
        except ValueError:
            names = None
        holds = {first: "their first version", second: "their second version"}.get(data)
        holds = holds or ("my project" if names == mine else "something else")
        return f"{holds}; folder: {' '.join(sorted(p.name for p in target.iterdir()))}"

    log = check.out / "outcome.txt"

    def note(when):
        with log.open("a") as f:
            print(f"{case}, {side}, scale {scale:g}, {when}: {state()}", file=f)

    check.step("type the folder")
    before = check.pixels()
    check.key("Ctrl+Shift+S")
    check.until(lambda: check.pixels() != before, 10, "folder question")
    check.key("End")
    check.key("X")
    check.key("Enter")
    shot("1-question")
    check.step("change the project there")
    # As an editor saves: a whole new file, renamed over the old one.
    staged = target / "staged"
    staged.write_bytes(by_then)
    staged.replace(file)
    note("before the press")
    check.step("press the button")
    check.click(*BUTTONS[case, scale])
    check.settle()
    shot("2-after-the-press")
    note("after the press")
    if side == "before":
        return
    if file.read_bytes() != by_then or len(list(target.iterdir())) != 1:
        raise AssertionError("something was written before the second answer")
    check.step("press Replace on the question asked again")
    check.click(*BUTTONS[f"again {scale}"])
    check.settle()
    shot("3-after-the-second-press")
    note("after the second press")
    if file.read_bytes() in (first, second):
        raise AssertionError("the second answer didn't save")
