"""Require typed observations that falsify mutated identity equations."""

import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parent))
from observe import actual, choose, encode, observe, publish, samples


def examples():
    switch, restore, *_ = samples()
    # Choose #21->22 while inspecting #22. Falling back to a matching
    # subject instead of honoring the explicit choice reverses the link.
    flipped = ("b", ("t", 22), ("n", 22, 21))
    yield ("prefer matching subject over choice", switch,
           "Identity, hit, other", "Identity, other, hit", 3, flipped)
    # Same IDs, other tab. Keeping only the most recent map loses the choice.
    yield ("forget inactive tab", switch,
           "case None{}:\n      forget(tabs, m)", "case None{}:\n      Nil{}", 3, flipped)
    floor = ("f", ("t", 11), (".",))
    yield ("forget hidden choice", restore,
           "save(prior, m, r, t, tabs)", "save(hit, m, r, t, tabs)", 3, floor)
    # Two alternatives can have the very same subject. Distinguish the
    # destination as well as the object in the Inspector.
    a = ("t", 2)
    first = ("b", a, ("n", 2, 3))
    second = ("b", a, ("n", 2, 4))
    rows = ((first, ()), (second, ()))
    page = publish(1, a, rows)
    trace = (page, choose(1), page)
    yield ("ignore destination", trace,
           "Nat.is_eq(x, u) && Nat.is_eq(y, v)", "Nat.is_eq(x, u)", 2, first)
    revised = (page, choose(1), publish(1, a, rows, revision=1))
    yield ("reuse choice on new revision", revised,
           " && Nat.is_eq(r, rev) && ", " && ", 2, second)


def run(model, tool):
    source = (model / "identity.bend").read_text()
    spec = (model / "identity_spec.bend").read_text()
    with TemporaryDirectory(prefix="diagnostic-witness-") as d:
        work = Path(d)
        (work / "identity_spec.bend").write_text(spec)
        for label, events, old, new, index, wrong in examples():
            assert source.count(old) == 1, old
            baseline = observe(events)
            expected = encode(baseline)
            (work / "identity.bend").write_text(source)
            assert actual(tool, work, [events]) == [expected + " | " + expected]
            changed = source.replace(old, new)
            if label == "forget hidden choice":
                # This variant stores the visible hit in addition to displaying it.
                assert changed.count("  hit = Maybe.bind") == 1
                changed = changed.replace("  hit = Maybe.bind", "  +hit = Maybe.bind")
            (work / "identity.bend").write_text(changed)
            [row] = actual(tool, work, [events])
            mutant, reference = row.split(" | ")
            assert reference == expected
            bad = mutant.split(";")
            good = reference.split(";")
            assert len(bad) == len(good) and bad[:index] == good[:index]
            status, (m, r, t, k) = baseline[index]
            assert k != wrong
            assert bad[index] + ";" == encode([(status, (m, r, t, wrong))])
            print(f"{label}: #{index+1} {bad[index]} instead of {good[index]}")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    run(Path(sys.argv[1]), Path(os.environ["BEND_HOME"]).resolve())
