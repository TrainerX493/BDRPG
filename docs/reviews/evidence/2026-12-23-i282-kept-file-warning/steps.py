"""#282 in the real editor, through tools/native-check.py --steps: Save As over a damaged project file.

There is no folder picker on the private display, so the editor asks for a typed path. It starts as the
open project's folder, and the "x" typed after it makes that "projectx", which this makes and damages first.
"""
DAMAGED = b"not a project"


def run(check):
    target = check.out / "projectx"
    target.mkdir()
    (target / "project.json").write_bytes(DAMAGED)

    def shot(name):
        # The dialog's text cursor may blink, so don't wait for a still picture here.
        check.move(640, check.size[1] - 3)
        check.capture(name)

    check.step("type the damaged folder")
    before = check.pixels()
    check.key("Ctrl+Shift+S")
    check.until(lambda: check.pixels() != before, 10, "folder question")
    check.key("End")
    check.key("X")
    shot("1-path")
    check.key("Enter")
    shot("2-unreadable")
    check.step("Keep a copy and save")
    check.click(517, 432)  # at 1366x768
    check.until(lambda: (target / "project.unreadable-1.json").exists(), 10, "kept copy")
    check.settle()
    shot("3-warning")
    if (target / "project.unreadable-1.json").read_bytes() != DAMAGED:
        raise AssertionError("the kept copy differs from the damaged file")
    if b'"project_version":' not in (target / "project.json").read_bytes().replace(b" ", b""):
        raise AssertionError("the project wasn't saved")
