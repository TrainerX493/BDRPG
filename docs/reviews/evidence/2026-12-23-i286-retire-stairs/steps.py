"""#286 in the real editor, through tools/native-check.py --steps. The case is the name of OUT's folder (before "@").

save      Paint a floor at 0.07 and press Ctrl+S, then change the file from outside and press Ctrl+S again.
outliner  The list of links in the Archive map (--map 2).
walk      Lantern Abbey in Preview: Start #288 up the ramp to #173, a turn, and back.
open      File > Open on the folder that portal.py picks: a project that an earlier version saved.
save-as   File > Save As over that project.
"""
import hashlib, time


def paint_and_save(check):
    manifest = check.project / "project.json"
    original = manifest.read_bytes()
    check.step("paint a floor at 0.07")
    check.click(21, 263)
    check.click(384, 34)
    check.key("Ctrl+A")
    for key in "0.07":
        check.key(key)
    check.key("Enter")
    check.click(300, 200)
    check.step("save")
    check.key("Ctrl+S")
    check.capture("1-after-save")
    saved = manifest.read_bytes()
    check.record("save", wrote=saved != original, sha256=hashlib.sha256(saved).hexdigest())
    if saved == original:
        return
    check.step("change the file outside the editor, then paint and save again")
    outside = saved + b"\n"
    manifest.write_bytes(outside)
    check.click(330, 200)
    check.key("Ctrl+S")
    check.capture("2-changed-outside")
    kept = manifest.read_bytes() == outside
    check.record("save over an outside change", kept_the_outside_bytes=kept)
    if not kept:
        raise AssertionError("Save replaced a file that something else had changed")


def outliner(check):
    check.click(101, 61)
    check.wheel(100, 190, 300)
    check.capture("1-outliner")


def walk(check):
    act(check, check.key, "Space")
    check.move(check.size[0] * 3 // 4, check.size[1] - 4)
    check.capture("00-start")
    for i, key in enumerate(["Up"] * 5 + ["Right"] * 2 + ["Up"] * 5 + ["Left"], 1):
        act(check, check.key, key)
        check.capture(f"{i:02}-{key}")


def act(check, do, *args):
    """Press, wait for the picture to change, then for a full second without a change."""
    before = check.pixels()
    do(*args)
    check.until(lambda: check.pixels() != before, 10, "change of the picture")
    last, since = None, 0

    def still():
        nonlocal last, since
        now = check.pixels()
        if now != last:
            last, since = now, time.monotonic()
        return time.monotonic() - since > 1

    check.until(still, 20, "end of the step")


def pick(chord):
    """Press the chord of a command that asks for a folder; portal.py answers with the old project."""

    def case(check):
        before = check.pixels()
        check.key(chord)
        check.until(lambda: check.pixels() != before, 10, "answer")
        # The dialog's text cursor blinks, so the picture may never rest.
        time.sleep(1)
        check.capture("1-answer")

    return case


CASES = {"save": paint_and_save, "outliner": outliner, "walk": walk, "open": pick("Ctrl+O"), "save-as": pick("Ctrl+Shift+S")}


def run(check):
    manifest = check.project / "project.json"
    before, case = manifest.read_bytes(), check.out.name.partition("@")[0]
    CASES[case](check)
    if case != "save" and manifest.read_bytes() != before:
        raise AssertionError("the project changed")
