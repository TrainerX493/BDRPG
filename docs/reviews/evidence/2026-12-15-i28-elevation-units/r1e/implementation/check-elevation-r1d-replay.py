#!/usr/bin/env python3
"""Check actual cancellation outcomes and compact/delayed timing pairs at both scales."""
import re
import sys
from pathlib import Path

def captures(pattern, line):
    match = re.fullmatch(pattern, line)
    assert match, line
    return match.groups()

def record(rows, key, outcome):
    assert key not in rows, key
    rows[key] = outcome

owner = {}
timing = {}
for line in Path(sys.argv[1]).read_text().splitlines():
    if line.startswith("owner "):
        scale, mode, *outcome = captures(
            r"owner (1(?:\.5)?) (\S+) tool=(\w+) ticks=(-?\d+) delta=(\d+) "
            r"focus=(true|false) final_len=(\d+) final_delta=(\d+) restored=(true|false)",
            line,
        )
        record(owner, (scale, mode), tuple(outcome))
    if line.startswith("timing "):
        scale, budget, mode, delay, *outcome = captures(
            r"timing (1(?:\.5)?) ([12]) (\S+) (true|false) (\w+) (\w+) "
            r'ticks=(-?\d+) painted=(\[(?:-?\d+)?\]) find=(None|Some\("1"\)) '
            r"hint=(true|false) wall_changed=(true|false) smooth=(true|false) delta=(\d+)",
            line,
        )
        record(timing, (scale, budget, mode, delay), tuple(outcome))

idle = ("Floor", "40", "0", "false", "3", "0", "false")
owners = {mode: idle for mode in ("plain", "move", "default-plain", "reclick", "canvas")}
for mode in ("repress", "repress-held", "default-repress", "repress-delay"):
    owners[mode] = (*idle[:3], "true", *idle[4:])
for mode in ("release-w", "release-w-later", "focused-w"):
    owners[mode] = ("Wall", *idle[1:])
owners["before-release"] = ("Fill", "40", "0", "false", "0", "1", "true")
owners["canvas-delay"] = ("Floor", "100", "0", "false", "4", "1", "true")
owners["canvas-no-cancel"] = ("Floor", "100", "1", "false", "4", "1", "true")
scales = ("1", "1.5")
assert set(owner) == {(scale, mode) for scale in scales for mode in owners}, owner.keys()
for (scale, mode), outcome in owner.items():
    assert outcome == owners[mode], (scale, mode, outcome, owners[mode])

smooth = ("smooth", "Floor", "100", "[]", "None", "false", "false", "true", "0")
bad_tab = ("other", "Floor", "40", "[40]", "None", "false", "false", "false", "1")
outcomes = {
    "floor": ("other", "Floor", "-5", "[-5]", "None", "false", "false", "false", "1"),
    "fill": ("other", "Fill", "-5", "[-5]", "None", "false", "false", "false", "1"),
    "bad": ("other", "Floor", "40", "[]", "None", "true", "false", "false", "0"),
    "bad-tab": bad_tab,
    "find": ("other", "Floor", "-5", "[]", 'Some("1")', "false", "false", "false", "0"),
    "prior-wall": smooth,
    "prior-smooth": smooth,
    "one-tab": ("wall", "Floor", "100", "[]", "None", "false", "true", "false", "1"),
    "two-tab": smooth,
    "two-tab+enter": smooth,
    "two-tab+space": smooth,
    "invalid-nudge-tab": bad_tab,
}
assert set(timing) == {
    (scale, budget, mode, delay)
    for scale in scales for budget in ("1", "2") for mode in outcomes for delay in ("false", "true")
}, timing.keys()
for (scale, budget, mode, delay), outcome in timing.items():
    expected = outcomes[mode]
    # The one-pass case explicitly uses SurrenderFocusOn::Never.
    if budget == "1" and mode in ("bad-tab", "invalid-nudge-tab"):
        expected = ("wall", *expected[1:])
    assert outcome == expected, (scale, budget, mode, delay, outcome, expected)

print("R1d: 30 cancellation-owner assertions and all 96 timed rows (48 matched pairs) satisfied.")
