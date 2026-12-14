"""Check the unsigned package, then falsify disposable variants, not proofs."""

import hashlib
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

STAMP = "d310f980e24142da2e935eec9b15026c2883a0c890784c7ea833e29ac59d37ee"
LOCAL = ("identity_law.bend", "identity_spec.bend", "identity.bend", "README.md", "smoke.bend")
EXTERNAL = ("bend2/base.bend", "bend2/bendtt.lean", "bin/bend")
RECORD = "UNSIGNED.sha256"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def manifest(model, tool):
    pairs = [(model, name) for name in LOCAL] + [(tool, name) for name in EXTERNAL]
    return "".join(f"{digest(root / name)}  {name}\n" for root, name in pairs).encode()


def check(model, tool):
    if digest(model / RECORD) != STAMP:
        raise ValueError("manifest differs from decision input")
    if manifest(model, tool) != (model / RECORD).read_bytes():
        raise ValueError("input mismatch")


def reject(model, tool, reason):
    try:
        check(model, tool)
    except ValueError as failure:
        if str(failure) != reason:
            raise
    else:
        raise AssertionError("accepted changed input")


def replace_once(path, before, after):
    raw = path.read_bytes()
    assert raw.count(before) == 1
    path.write_bytes(raw.replace(before, after))


def controls(model, tool):
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from observe import actual, choose, encode, observe, publish

    tile = ("t", 2)
    a = ("b", tile, ("n", 2, 3))
    b = ("b", tile, ("n", 2, 4))
    rows = ((("f", tile, (".",)), ()), (a, (("t", 3),)), (b, (("t", 4),)))
    page = publish(4, tile, rows, "b", 2)
    events = [choose(0), page, choose(1), choose(1, 1), publish(9, tile, rows, "b", 2),
              publish(4, tile, rows, "s", 2), choose(0), page, publish(4, tile, rows, "b", 3), page]
    # Hand expectation, including refusals and rollback. A final-only check misses entry 8.
    first = (4, 2, tile, a)
    selected = (4, 2, tile, b)
    hidden = (4, 2, tile, None)
    wanted = [("x", None), ("p", first), ("a", selected), ("z", selected), ("p", (9, 2, tile, a)),
              ("p", hidden), ("y", hidden), ("p", selected), ("p", (4, 3, tile, a)), ("p", first)]
    assert observe(events) == wanted
    wrong = wanted.copy()
    wrong[7] = ("p", first)
    good, bad = encode(wanted), encode(wrong)
    assert good != bad and good.split(";")[-2] == bad.split(";")[-2]

    with TemporaryDirectory(prefix="identity-contract-") as tmp:
        copy = Path(tmp)

        def restore():
            for name in (*LOCAL, RECORD):
                (copy / name).write_bytes((model / name).read_bytes())

        restore()
        check(copy, tool)
        replace_once(copy / "identity_law.bend", b"S.exact(entries)", b"M.run(entries)")
        reject(copy, tool, "input mismatch")
        (copy / RECORD).write_bytes(manifest(copy, tool))
        reject(copy, tool, "manifest differs from decision input")
        print("Reflexive declaration rejected, with both original and regenerated lists.")

        for ledger, ranking in ((False, False), (True, False), (False, True), (True, True)):
            restore()
            if ledger:
                replace_once(copy / "identity.bend", b"Nat.is_eq(x, u) && Nat.is_eq(y, v)", b"Nat.is_eq(x, u)")
            if ranking:
                replace_once(copy / "identity_spec.bend", b"[1n, a, b]", b"[1n, a]")
            assert digest(copy / "identity_law.bend") == digest(model / "identity_law.bend")
            if ledger or ranking:
                reject(copy, tool, "input mismatch")
            else:
                check(copy, tool)
            # Evaluate the definitions, not the declaration. A syntax error is not a counterexample.
            [output] = actual(tool, copy, [events])
            left, right = output.split(" | ")
            assert left == (bad if ledger else good) and right == (bad if ranking else good)
            print(f"omit destination ledger={ledger} ranking={ranking}:",
                  "pins", "reject" if ledger or ranking else "match",
                  "entry 8", left.split(";")[7], "|", right.split(";")[7])
        assert left == right and left != good
        print("Two wrong lists agree. Both differ from the hand expectation; entry 10 agrees throughout.")
    check(model, tool)


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) not in (2, 3) or (len(sys.argv) == 3 and sys.argv[2] != "--pins-only"):
        raise SystemExit("Use python3 -IB integrity.py <identity directory> [--pins-only]")
    root = Path(sys.argv[1]).resolve()
    home = Path(os.environ["BEND_HOME"]).resolve()
    check(root, home)
    if len(sys.argv) == 2:
        controls(root, home)
