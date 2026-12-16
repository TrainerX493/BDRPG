#!/usr/bin/env python3
"""Check unchanged R1c diagnostic rows at both scales, not just exit status."""
from pathlib import Path
from collections import defaultdict
import re
import sys

text = Path(sys.argv[1]).read_text()
rows = defaultdict(list)
for line in text.splitlines():
    prefix = line.split(" ", 1)[0]
    if prefix in ("probe", "nav", "cancel", "layout"):
        rows[prefix].append(line)
assert {k: len(v) for k, v in rows.items()} == {
    "probe": 48, "nav": 36, "cancel": 10, "layout": 30
}, {k: len(v) for k, v in rows.items()}

def parse(pattern, row):
    match = re.fullmatch(pattern, row)
    assert match, row
    return match.groups()

def unique(index, parts, row):
    assert parts not in index, row
    index[parts] = row

scales = ("1", "1.5")
seen = {}
dest = defaultdict(set)
for row in rows["nav"]:
    scale, seq, timing, a, b, c, ticks, walls, smooth, rev, undo = parse(
        r"nav (1(?:\.5)?) (\S+) (\S+) (.+?)→(.+?)→(.+?) ticks=(\d+) "
        r"exterior_changed=(true|false) smooth=(true|false) delta=(\d+) undo=(true|false)", row)
    unique(seen, (scale, seq, timing), row)
    if seq == "RF":
        # Egui accepts return to the spinner only after its native previous-focus
        # bookkeeping has seen the predecessor through a pass. Compare the raw
        # timing control, not rested vs immediate as if they were equivalent.
        assert c == ("height" if timing == "rested" else "exterior"), row
    else:
        dest[scale, seq].add(c)
    assert int(ticks) == (40 if seq == "FF-empty" else 100), row
    if seq == "F":
        assert (c, walls, smooth, rev, undo) == ("exterior", "true", "false", "1", "true"), row
    elif seq in ("FF", "FF-empty"):
        assert (c, walls, smooth, rev, undo) == ("smooth", "false", "true", "0", "false"), row
    else:
        assert (walls, smooth, rev, undo) == ("false", "false", "0", "false"), row
assert len(seen) == 36 and all(len(values) == 1 for values in dest.values()), dest
assert set(seen) == {
    (sc, seq, timing) for sc in scales for seq in ("FF", "FR", "RF", "RR", "F", "FF-empty")
    for timing in ("split", "batched", "rested")
}, seen

seen = {}
for row in rows["cancel"]:
    scale, mode, focused, fill, ticks, rev = parse(
        r"cancel (1(?:\.5)?) (\S+) focused=(true|false) fill=(true|false) ticks=(\d+) revision=(\d+)", row)
    unique(seen, (scale, mode), row)
    assert (focused, ticks, rev) == ("false", "40", "0"), row
    assert (fill == "true") == (mode == "before-release"), row
assert set(seen) == {
    (sc, mode) for sc in scales
    for mode in ("group", "split", "before-escape", "before-release", "escape-only")
}, seen

seen = {}
dest = defaultdict(set)
for row in rows["layout"]:
    if " drag " in row:
        sc, budget, extra, before, after = parse(r"layout (1(?:\.5)?) ([12]) (\w+) drag (\d+)→(\d+)", row)
        unique(seen, (sc, budget, extra, "drag"), row)
        assert before == "7" and after != before, row
    else:
        sc, budget, extra, seq, focus, ticks, walls, smooth, rev = parse(
            r"layout (1(?:\.5)?) ([12]) (\w+) (\w+) (.+?) ticks=(\d+) "
            r"wall_changed=(true|false) smooth=(true|false) delta=(\d+)", row)
        unique(seen, (sc, budget, extra, seq), row)
        if seq == "RF":
            assert focus == ("height" if budget == "2" and extra == "true" else "exterior"), row
        else:
            dest[sc, seq].add(focus)
        assert (ticks, walls, rev) == ("100", "false", "0"), row
        assert (smooth == "true") == (seq == "FF"), row
        if seq == "FF":
            assert focus == "smooth", row
assert set(seen) == {
    (sc, budget, extra, seq) for sc in scales for budget, extra in [("2", "false"), ("2", "true"), ("1", "true")]
    for seq in ("FF", "FR", "RR", "RF", "drag")
} and all(len(values) == 1 for values in dest.values()), dest

seen = {}
dest = defaultdict(set)
for row in rows["probe"]:
    scale, owner, case, split, a, b, c, ticks, find, fill, walls, smooth, rev, undo = parse(
        r"probe (1(?:\.5)?) (\w+) (\w+) split=(\w+) (.+?)→(.+?)→(.+?) ticks=(\d+) "
        r'find=(None|Some\("1"\)) fill=(true|false) wall_changed=(true|false) smooth=(true|false) '
        r"delta=(\d+) undo=(true|false)", row)
    unique(seen, (scale, owner, case, split), row)
    dest[scale, owner, case].add(c)
    assert (fill, walls, rev, undo) == ("false", "false", "0", "false"), row
    assert (smooth == "true") == (case == "double_space"), row
    if case in ("double", "double_space"):
        assert c == "smooth", row
    assert int(ticks) == (40 if case == "early_escape" else 100), row
    assert (find == 'Some("1")') == (owner == "find"), row
assert len(seen) == 48 and all(len(values) == 1 for values in dest.values()), dest
for test in ("r1c117_tick_sweep", "r1c117_guides"):
    assert re.search(rf"^test .+::{test} \.\.\. ok$", text, re.M), test
print("R1c: 124 timed diagnostic rows plus exact tick-sweep and guide assertions matched.")
