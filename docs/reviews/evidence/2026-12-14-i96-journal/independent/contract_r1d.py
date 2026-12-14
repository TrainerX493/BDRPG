"""R1d: duplicate outcome labels and a repeated-key example. No editor launch."""
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

if not __debug__:
    raise SystemExit("Assertions required")

kit = Path(sys.argv[1]).resolve()
sys.path[:0] = [str(kit), str(kit / "identity_checks")]
from archive import exits
from observe import actual

logs = (kit.parent / "2026-12-12-i44-input/results.log").read_bytes()
assert hashlib.sha256(logs).hexdigest() == "09d67aa2718a9c6bcef07cedb3b9c02fdba33a9d609993476b9d3a42d15e346d"
lines = logs.decode().splitlines()
ref = [re.fullmatch(r"(before|after) (.*?) exit=(0|101)(?: .*)?", s).groups() for s in lines]
assert len(ref) == len({(stage, label) for stage, label, code in ref}) == 44
a = {stage: {label: int(code) for st, label, code in ref if stage == st} for stage in ("before", "after")}
assert len(a["before"]) == 22 and a["before"].keys() == a["after"].keys()
assert sum(v != 0 for v in a["before"].values()) == 8 and not any(a["after"].values())
for stage in a:
    assert exits(lines, stage) == exits(lines[::-1], stage) == a[stage]
    direct = ["before before same exit=101", "before same exit=0", "after before same exit=0", "after same exit=101"]
    assert exits(direct, stage) == ({"before same": 101, "same": 0} if stage == "before" else {"before same": 0, "same": 101})

num = 0
for stage, label, code in ref:
    other = "after" if stage == "before" else "before"
    for c in (0, 101):
        dup = lines + [f"{stage} {label} exit={c} duplicate"]
        assert exits(dup, other) == a[other]
        try:
            exits(dup, stage)
        except ValueError as err:
            assert str(err) == f"duplicate {stage} outcome: {label}"
        else:
            raise AssertionError((stage, label, c))
        num += 1
assert num == 88
print("22 labels paired; 8 -> 0 nonzero. Reject all 88 duplicates; unaffected peer, reversed order and prefix labels OK.")
src = (kit / "archive.py").read_text()
assert src.count("if label in values:") == 1
with tempfile.TemporaryDirectory() as d:
    mutant = Path(d) / "archive.py"
    mutant.write_text(src.replace("if label in values:", "if key in values:"))
    res = subprocess.run([sys.executable, "-IB", mutant], capture_output=True, text=True, timeout=10)
    assert not res.stdout and res.returncode == 1 and res.stderr.rstrip().endswith("AssertionError: duplicate outcome accepted")
    print("No archive argument, original defect restored:", res.returncode, res.stderr.splitlines()[-1])

# Same selected key, different related object: Tile 2 and Start 2 are distinct.
t1, t2, s2 = ("t", 1), ("t", 2), ("s", 2)
B = ("b", t1, ("n", 1, 2))
S = (("s", s2, (".",)), (t2,))
A = (("f", t2, (".",)), ())
origin = ((B, (t2,)), S, (B, (s2,)), A)
new = (S, (B, ()), A)
q = ("p", 3, 7, s2, new, None)
xs = [("p", 3, 7, t2, origin, "b"), ("c", 1, 0), q, ("c", 1, 0), ("p", 8, 7, s2, new, None),
      ("p", 3, 7, s2, (S, A), None), q, ("p", 3, 7, t2, new, None), q]
expected = ("p:3/7:t2:b:t1:n1/2;a:3/7:s2:b:t1:n1/2;p:3/7:s2:b:t1:n1/2;z:3/7:s2:b:t1:n1/2;"
            "p:8/7:s2:s:s2:.;p:3/7:s2:s:s2:.;p:3/7:s2:b:t1:n1/2;p:3/7:t2:f:t2:.;p:3/7:s2:s:s2:.;")
with tempfile.TemporaryDirectory() as d:
    cwd = Path(d)
    for name in ("identity.bend", "identity_spec.bend"):
        (cwd / name).write_bytes((kit / "identity" / name).read_bytes())
    [out] = actual(Path(os.environ["BEND_HOME"]), cwd, [xs])
assert out == expected + " | " + expected, out
print(out)
