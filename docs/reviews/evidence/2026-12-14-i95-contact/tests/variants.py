"""Seek actual disagreeing answers, not rejected proof scripts or failed compilations."""

import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parity import case, replay

# In these examples positions, dimensions and offsets are already integral.
# Horizontal half-width one, height two. The first source is tag 41, second 58.
# A wall and a thin overhead surface both cover the body's interior at y = 1.
W = ("wall", ((3, 4), (0, 2), (0, 1)))
T = ("roof", ((3, 4), (1, 1), (0, 1)))
F = ("far", ((4, 5), (1, 1), (0, 1)))
O = (0, 0, 0)
P = (3, 0, 0)

def witness(label, old, new, boxes, path, bad, stand=False):
    query, want = case(boxes, path, 1, 2, stand)
    assert bad != want
    return label, old, new, query, want, bad

FIRST = "scan(scene, body, q, 0n)"
SOLID = "Solid{tag, low, dx, dy, dz} = solid"
TAG = "contact(i, j, k, leg, rank, tag)"
PRED = "Nat.is_lt(lo, Nat.add(Nat.max(p, q), above))"
TESTS = [
    witness("allow everything", FIRST, "Clear{}", [W], [O, P], "."),
    witness("block everything", FIRST, "Blocked{0n, 0n, 0n, 0n}", [W], [O, (1, 0, 0)], "0:0:0:0"),
    witness("ignore wall 41", SOLID + "\n", SOLID.replace("tag", "+tag") + "\n",
            [W, F], [O, (5, 0, 0)], "0:3:1:58"),
    witness("round odd low x up", "i = axis(x, u, a,",
            "+low_x = {a : Nat}\n  i = axis(x, u, Nat.add(low_x, Nat.mod(low_x, 2n)),",
            [W], [O, P], "."),
    witness("graze counts as hit", PRED, PRED.replace("is_lt", "is_le"), [W], [O, (2, 0, 0)], "0:2:0:41"),
    witness("last rank on tie", "Nat.is_le(d, e)", "Nat.is_lt(d, e)", [W, T], [O, P], "0:2:1:58"),
    witness("list rank before time", "Nat.is_le(d, e)", "Nat.is_le(d, Nat.add(d, e))",
            [F, W], [O, (5, 0, 0)], "0:3:0:41"),
    witness("standing always clear", "segment(body, s, p, p, 0n, rank)", "Clear{}", [W], [P], ".", True),
    witness("lose obstruction tag", TAG, TAG.replace("rank, tag", "rank, 0n"), [W], [O, P], "0:2:0:0"),
    witness("reset leg index", "s, 1n+leg, rank", "s, 0n, rank", [W], [O, O, P], "0:2:0:41"),
]

def run(model, tool):
    baseline = (model / "contact.bend").read_text()
    spec = (model / "contact_spec.bend").read_text()
    replay(model, tool, [(query, want) for _, _, _, query, want, _ in TESTS])
    for label, old, new, query, want, bad in TESTS:
        assert baseline.count(old) == 1
        changed = baseline.replace(old, new)
        if label == "ignore wall 41":
            assert changed.count(TAG) == 1
            changed = changed.replace(TAG, "Bool.pick(Answer, Nat.is_eq(tag, 41n), Clear{}, " + TAG + ")")
        with TemporaryDirectory(prefix="contact-variant-") as tmp:
            private = Path(tmp)
            (private / "contact.bend").write_text(changed)
            (private / "contact_spec.bend").write_text(spec)
            replay(private, tool, [(query, want)], changed=bad)
            print(f"{label}: variant {bad}, specified {want}", flush=True)

if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    run(Path(sys.argv[1]), Path(os.environ["BEND_HOME"]).resolve())
