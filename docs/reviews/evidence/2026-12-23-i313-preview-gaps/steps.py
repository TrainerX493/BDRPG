"""#313: the gaps beside ramps and below doorframes, with real key input. Run through tools/native-check.py --steps.

The case is the name of native-check's OUT folder (its part before "@"): a list of keys from Play,
with a name after each stop to capture. The same keys run on the build before and after the change.
"""
import time

TURN = "Right"
UP = lambda n: ["Up"] * n
CASES = {
    # Strata, B2F Cistern: up the ramps, then the landing from both sides and its south row.
    "strata": [TURN, *UP(10), TURN, *UP(4), "1-south-from-174", *UP(1), "2-south-from-236", *UP(1),
               TURN, *UP(1), TURN, TURN, "3-east-from-213", *UP(1), TURN, "4-south-from-214", *UP(1), "Left", *UP(1),
               TURN, TURN, "5-west-from-235", TURN, *UP(1), TURN, TURN, TURN, "6-west-from-215"],
    # Culvert Crossing: along the passage to the ramp's open side, then back down onto it.
    "culvert": [TURN, *UP(4), "1-east-from-35", *UP(1), "2-east-from-36", *UP(1), "3-east-from-37", *UP(1),
                "4-east-from-38", *UP(1), "Left", *UP(1), "5-north-from-157", TURN, TURN, "6-south-from-157", *UP(1),
                TURN, "7-west-from-39"],
    # Test maps: start two cells in front of a door in the middle of a step.
    "corridor": ["1-foot", *UP(1), "2-on-the-ramp", *UP(1), "3-halfway", TURN, "4-east", "Left", "Left", "5-west",
                 TURN, *UP(1), "6-top"],
    "beside": ["1-start", *UP(1), "2-beside-the-ramp", "Left", "3-west", *UP(1), "4-after-up"],
    "door": ["1-two-cells-away", *UP(1), "2-in-front", *UP(1), "3-after-up"],
}


def act(check, key):
    """Press a key, then wait for a full second without a change."""
    before = check.pixels()
    check.key(key)
    check.until(lambda: check.pixels() != before, 10, "change of the picture")
    last, since = None, 0

    def still():
        nonlocal last, since
        now = check.pixels()
        if now != last:
            last, since = now, time.monotonic()
        return time.monotonic() - since > 1

    check.until(still, 20, "end of the step")


def run(check):
    check.move(check.size[0] * 3 // 4, check.size[1] - 4)  # Away from anything with a hint.
    time.sleep(1)
    act(check, "Space")
    for item in CASES[check.out.name.partition("@")[0]]:
        if item in ("Up", "Down", "Left", "Right"):
            act(check, item)
        else:
            check.capture(item)
