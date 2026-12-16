import pathlib, re, sys

path = pathlib.Path(sys.argv[1])
lines = path.read_text().splitlines()
text = "\n".join(line.partition(" ... ")[2] if line.startswith("test workspace::") else line for line in lines)
scales = ("1", "1.5")
def want(prefix, expected):
    actual = re.findall(rf"^{re.escape(prefix)}[^\n]+", text, re.M)
    expected = set(expected)
    assert set(actual) == expected and len(actual) == len(expected), (prefix, set(actual).symmetric_difference(expected))
want("sign ", (f"sign {sc} split {i} draft -0.1 result (1, Some(-10), false)" for sc in scales for i in range(4)))
want("exact ", (
    f"exact {sc} {key} pointer-first {first} result {out}"
    for sc in scales for first in ("true", "false")
    for key, out in (("Num9", "(0, None, true)"), ("ArrowUp", "(1, Some(41), false)"))
))
want("tab ", (
    f"tab {sc} {case} {order} result {('(1, Some(0), false)' if order == 'prior-frame' else '(0, None, true)') if case == 'invalid' else '(1, Some(20), false)'}"
    for sc in scales for case in ("invalid", "arrow", "arrow-no-tab")
    for order in ("pointer-first", "keys-first", "prior-frame")
))
want("enabled ", [
    "enabled true Decrement ticks -10",
    "enabled true SetValue ticks 50",
    "enabled false Decrement ticks 0",
    "enabled false SetValue ticks 0",
])
seen = set()
for row in re.findall(r"^1(?:\.5)?x split=.*$", text, re.M):
    match = re.fullmatch(
        r'(1(?:\.5)?)x split=(true|false) (\w+)->(\w+)->(\w+)->(\w+) submit=(None|Some\(Tab\)|Some\(Enter\))'
        r' rebound=(true|false) fill=(true|false) draft=([^ ]+) pre=(\d+) find=(None|Some\("1"\))'
        r'( ticks=Some\((-?\d+)\) delta=(\d+) hint=(true|false) undo=(true|false))?',
        row,
    )
    assert match, row
    sc, split, old, held, released, settled, submit, rebound, fill, draft, pre, find, painted, ticks, delta, hint, undo = match.groups()
    sig = (sc, split, old, submit, rebound)
    assert sig not in seen, sig
    seen.add(sig)
    typing = submit == "None"
    assert old == held and fill == "false", row
    assert find == ('Some("1")' if old == "find" else "None"), row
    assert float(draft.replace("−", "-")) == (-0.1 if typing else 1), row
    assert int(pre) == (40 if typing else 100), row
    assert settled == ("elevation" if typing else "exterior" if submit == "Some(Tab)" else "none"), row
    if rebound == "false":
        assert painted and int(ticks) == (-10 if typing else 100) and (delta, hint, undo) == ("1", "false", "true"), row
    else:
        assert painted is None, row
expected = {
    (sc, split, old, submit, rebound)
    for sc in scales for split in ("true", "false")
    for old, submit, rebound in [
        ("none", "None", "false"),
        ("exterior", "None", "false"),
        ("find", "None", "false"),
        ("none", "Some(Tab)", "false"),
        ("none", "Some(Enter)", "false"),
        ("none", "Some(Tab)", "true"),
        ("none", "Some(Enter)", "true"),
    ]
}
assert seen == expected, seen.symmetric_difference(expected)
print("R1: 38 exact diagnostic rows; R1b: 28 exact handoff/submission rows; both replays matched.")
