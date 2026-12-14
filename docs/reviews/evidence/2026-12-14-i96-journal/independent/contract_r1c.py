"""R1c: public CLI byte checks on disposable inputs and hand-specified finite cases."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

kit = Path(sys.argv[1]).resolve()
home = Path(os.environ["BEND_HOME"])
sys.path[:0] = [str(kit / "identity_checks"), str(kit / "semantics")]
from observe import actual
from journal import journal
from plan import plan

source = kit / "identity"
record = "UNSIGNED.sha256"
local = ["identity_law.bend", "identity_spec.bend", "identity.bend", "README.md", "smoke.bend"]
external = ["bend2/base.bend", "bend2/bendtt.lean", "bin/bend"]
def check(root, message=None):
    proc = subprocess.run([sys.executable, "-IB", kit / "identity_checks/integrity.py",
                           root, "--pins-only"], capture_output=True, text=True, timeout=15)
    if message is None:
        assert proc.returncode == 0 and not proc.stdout and not proc.stderr
    else:
        assert proc.returncode == 1 and proc.stderr.rstrip().endswith("ValueError: " + message), proc

def rehash(root):
    paths = [(root, name) for name in local] + [(home, name) for name in external]
    return "".join(f"{hashlib.sha256((p / name).read_bytes()).hexdigest()}  {name}\n" for p, name in paths).encode()

assert rehash(source) == (source / record).read_bytes()
assert hashlib.sha256(rehash(source)).hexdigest() == "d310f980e24142da2e935eec9b15026c2883a0c890784c7ea833e29ac59d37ee"
check(source)
# Literal outputs below do not call the finite observer, its score function or encoder.
t = ("t", 2)
pair = ((("f", t, (".",)), ()), (("b", t, ("n", 2, 3)), (("t", 3),)),
        (("b", t, ("n", 2, 4)), (("t", 4),)))
p = ("p", 4, 2, t, pair, "b")
ten = [("c", 0, None), p, ("c", 1, None), ("c", 1, 1), ("p", 9, 2, t, pair, "b"),
       ("p", 4, 2, t, pair, "s"), ("c", 0, None), p, ("p", 4, 3, t, pair, "b"), p]
right = ("x:-;p:4/2:t2:b:t2:n2/3;a:4/2:t2:b:t2:n2/4;z:4/2:t2:b:t2:n2/4;"
         "p:9/2:t2:b:t2:n2/3;p:4/2:t2:-;y:4/2:t2:-;p:4/2:t2:b:t2:n2/4;"
         "p:4/3:t2:b:t2:n2/3;p:4/2:t2:b:t2:n2/3;")
wrong = right.replace("p:4/2:t2:b:t2:n2/4;", "p:4/2:t2:b:t2:n2/3;")
assert [i for i,(a,b) in enumerate(zip(right.split(";"), wrong.split(";")), 1) if a!=b] == [8]

# Duplicate keys refer to different related objects. Rejected is accepted but must
# displace the previous preference without itself overriding later fallback.
edge, obj = ("e", 4, 0), ("l", 2)
d = ("i", edge, ("x", 1))
rows = ((("i", edge, ("x", 0)), (obj,)), (("s", None, (".",)), (t,)),
        (d, (obj,)), (d, (t,)), (("r", t, (".",)), ()))
extra = [("p", 0, 4, obj, rows, None), ("c", 3, 0), ("p", 0, 4, t, rows, None),
         ("c", 2, 1), ("c", 4, None), ("p", 0, 4, t, rows[:-1], None),
         ("p", 0, 4, t, ((("f", t, (".",)), ()),) + rows, None)]
expect = ("p:0/4:l2:i:e4/0:x0;a:0/4:t2:i:e4/0:x1;p:0/4:t2:i:e4/0:x1;"
          "z:0/4:t2:i:e4/0:x1;a:0/4:t2:r:t2:.;p:0/4:t2:s:.:.;p:0/4:t2:f:t2:.;")
left_change = (2, "Nat.is_eq(x, u) && Nat.is_eq(y, v)", "Nat.is_eq(x, u)")
right_change = (1, "[1n, a, b]", "[1n, a]")
variants = {
    "original": (),
    "left": (left_change,),
    "right": (right_change,),
    "both": (left_change, right_change),
    "reflexive": ((0, "S.exact(entries)", "M.run(entries)"),),
    "priority": ((2, "Identity, hit, other", "Identity, other, hit"),),
    "peer": ((2, "case None{}:\n      forget(tabs, m)", "case None{}:\n      Nil{}"),),
    "hidden": ((2, "save(prior, m, r, t, tabs)", "save(hit, m, r, t, tabs)"),
               (2, "  hit = Maybe.bind", "  +hit = Maybe.bind")),
    "revision": ((2, " && Nat.is_eq(r, rev) && ", " && "),),
}
for label, changes in variants.items():
    with TemporaryDirectory() as tmp:
        root = Path(tmp)
        for name in local + [record]:
            (root / name).write_bytes((source / name).read_bytes())
        for i, old, new in changes:
            f = root / local[i]
            contents = f.read_text()
            assert contents.count(old) == 1
            f.write_text(contents.replace(old, new))
        if changes:
            check(root, "input mismatch")
            (root / record).write_bytes(rehash(root))
            check(root, "manifest differs from decision input")
        else:
            check(root)
        if label in ("original", "left", "right", "both"):
            a, b = actual(home, root, [ten, extra])
            assert a == (wrong if left_change in changes else right) + " | " + (wrong if right_change in changes else right)
            assert b == expect + " | " + expect
            print(label, "entry 8:", *(row.split(";")[7] for row in a.split(" | ")))
print("CLI: original accepted; 8 altered inputs rejected with stale and regenerated manifests.")
print("Both lists matched all 7 hand-derived duplicate, related, refusal and preference-clear observations.")

# Concurrent Redo on two documents. A consumed last ID survives an undo,
# a peer edit, cancellation of a pending replacement, and an exhausted attempt.
M = (1 << 64) - 1
seed = 0, ((9, M-1, ()), (14, 0, ()))
show = ("Show", 0, 0, 0, 2, 1, 1, 0, 2)
offer = lambda epoch: ("Propose", 0, epoch, 0, 0)
settle = lambda n: ("Settle", 0, n)
facts = (show, offer(1), settle(2), ("Undo",), show, ("Tab",5,1),
         show, offer(7), settle(8), ("Undo",), show, offer(11), settle(2),
         ("Tab",11,0), show, offer(15), settle(16), ("Redo",), show, ("Tab",19,1), ("Redo",))
observed = journal(seed, facts)
assert observed == plan(seed, (facts[:12], (), facts[12:16], (), facts[16:]))
_, receipts = observed
assert receipts[12][3:] == (("Refused", "Foreign"), receipts[11][4])
assert receipts[13][2] == (("Cancel", receipts[11][4][3]), ("Switch", 14, 9))
assert receipts[16][2:] == ((("Attempt", receipts[15][4][3]),), ("Refused", "Exhausted", (0,0,0)), receipts[14][4])
assert receipts[17][2] == (("Travel", 9, "Redo", 0, 1),)
assert receipts[20][2] == (("Travel", 14, "Redo", 0, 2),)
end_maps = ((9, M, (1, ((M, 0, 0, 0),)), ((0, ()),), (), True),
            (14, 1, (2, ((1, 0, 0, 0),)), ((0, ()),), (), True))
assert receipts[-1][4] == (14, 1, None, None, 2, end_maps)
print("Journal: 21 facts, two pending Redos restored separately; final map marks M and 1.")
check(source)
