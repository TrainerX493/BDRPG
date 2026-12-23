"""PR 299: the Strata sample, with real pointer and key input. Run through tools/native-check.py --steps.

The case is the name of native-check's OUT folder (its part before "@"):
save     Ctrl+S on the freshly generated project. The run's own copy is the reopened project of the other cases.
there    Start #84 to #234 facing each step, then all the way back in reverse (Down) without turning around.
back     The same way there, then turn around and walk back forwards.
looks    The same poses on the old stairs and on the ramps.
landing  The landing from its west cell #213, facing east over the head of the climb at #214.
compare  B1F Gallery under B2F Cistern, raised 0.4; then the Survey Annex.
"""
import hashlib, json, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = ["Right"] + ["Up"] * 10 + ["Right"] + ["Up"] * 7
# Where Layers' last two choices and the second reference show, in a 1366x768 window at scale 1.
FOLLOW, BAND, ANNEX = (954, 191), (954, 212), (355, 110)
WAY = [84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 114, 134, 154, 174, 236, 214, 234]


def play(check):
    """Start the walk, then rest the pointer on the status bar, where it covers nothing."""
    act(check, check.key, "Space")
    check.move(check.size[0] * 3 // 4, check.size[1] - 4)


def act(check, do, *args):
    """Press a key or click, wait for the picture to change, then for a full second without a change. The
    software renderer can take a while to start a step, so a still picture alone isn't its end."""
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


def walk(check, keys, node, facing, prefix):
    """Press each key and capture the stop it should lead to, named by Tile Space and facing."""
    turn = {"Right": 1, "Left": -1}
    at = WAY.index(node)
    for i, key in enumerate(keys, 1):
        act(check, check.key, key)
        if key in turn:
            facing = "NESW"[("NESW".index(facing) + turn[key]) % 4]
        else:
            # East and South lead away from Start, whichever way the player looks.
            at += 1 if (facing in "ES") == (key == "Up") else -1
        check.capture(f"{prefix}{i:02}-{WAY[at]}-{facing}")
    return WAY[at], facing


def there(check):
    play(check)
    check.capture("there-00-84-N")
    node, facing = walk(check, OUT, 84, "N", "there-")
    walk(check, ["Down"] * 7 + ["Left"] + ["Down"] * 10, node, facing, "reverse-")


def back(check):
    play(check)
    node, facing = walk(check, OUT, 84, "N", "there-")
    walk(check, ["Right", "Right"] + ["Up"] * 7 + ["Left"] + ["Up"] * 10, node, facing, "back-")


def looks(check):
    """The climb and the way down from the same spots. The stairs have no Tile Space halfway."""
    ramps = len(json.loads((check.project / "project.json").read_text())["maps"][0]["records"]["floors"]) == 100
    play(check)
    for key in OUT[:-4]:
        act(check, check.key, key)
    check.capture("1-up-from-154")
    act(check, check.key, "Up")
    check.capture("2-up-from-174")
    if ramps:
        act(check, check.key, "Up")
        check.capture("ramps-only-1-up-from-236")
        for i, facing in enumerate(("W", "N", "E", "S"), 2):
            act(check, check.key, "Right")
            check.capture(f"ramps-only-{i}-at-236-{facing}")
    act(check, check.key, "Up")
    act(check, check.key, "Right")
    act(check, check.key, "Right")
    check.capture("3-down-from-214")
    act(check, check.key, "Down")
    check.capture("4-down-from-234")


def landing(check):
    ramps = len(json.loads((check.project / "project.json").read_text())["maps"][0]["records"]["floors"]) == 100
    play(check)
    for key in OUT[:-1] if ramps else OUT[:-2]:
        act(check, check.key, key)
    for key in ("Right", "Up", "Right", "Right"):
        act(check, check.key, key)
    check.capture("1-east-from-213")


def compare(check):
    height, elevation, layers, reference = (871, 64), (384, 34), (962, 64), (371, 64)

    def rest(name):
        """Capture with the pointer on the status bar, so nothing is highlighted under it."""
        act(check, check.move, check.size[0] * 3 // 4, check.size[1] - 4)
        check.capture(name)
        return check.pixels()

    def type_in(field, text):
        check.click(*field)
        for key in text:
            check.key(key)
        act(check, check.key, "Enter")

    check.step("choose B1F Gallery from its row in Map List")
    act(check, check.click, 58, 121, "right")
    act(check, check.click, 130, 158)
    rest("1-gallery-at-0")
    check.step("raise it by 0.4 and look at the landing")
    type_in(height, "0.4")
    type_in(elevation, "0.4")
    rest("2-follow-at-landing")
    check.step("keep showing the Gallery's own band 0, then look at the Cistern's floor")
    act(check, check.click, *layers)
    check.capture("3-layers")
    check.click(*BAND)
    check.key("Escape")
    type_in(elevation, "-0.8")
    rest("4-fixed-at-floor")
    check.step("follow the viewed band again")
    act(check, check.click, *layers)
    check.click(*FOLLOW)
    check.key("Escape")
    rest("5-follow-at-floor")
    check.step("choose the Survey Annex")
    act(check, check.click, *reference)
    check.capture("6-references")
    act(check, check.click, *ANNEX)
    annex = rest("7-annex")
    check.step("try the greyed-out controls")
    for x in (458, 600, 729, 784, 871, 915):
        check.click(x, 64)
    if rest("8-annex-after-clicks") != annex:
        raise AssertionError("a greyed-out control did something")


def save(check):
    manifest = check.project / "project.json"
    before, inode = manifest.read_bytes(), manifest.stat().st_ino
    check.key("Ctrl+S")
    check.until(lambda: manifest.stat().st_ino != inode, 5, "saved project")
    check.capture("1-saved")
    if manifest.read_bytes() != before:
        raise AssertionError("Save changed a project that nothing had edited")


def run(check):
    manifest = check.project / "project.json"
    before = manifest.read_bytes()
    CASES[check.out.name.partition("@")[0]](check)
    if manifest.read_bytes() != before:
        raise AssertionError("the saved project changed")
    check.record("saved project", unchanged=True, sha256=hashlib.sha256(before).hexdigest())


CASES = {"save": save, "there": there, "back": back, "looks": looks, "landing": landing, "compare": compare}
