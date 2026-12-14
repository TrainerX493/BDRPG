"""Finite tests for the proposed mathematical journal, not editor replays."""

from collections import Counter
from hashlib import sha256
from pathlib import Path
from random import Random
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from journal import journal
from plan import plan

MAX = (1 << 64) - 1
EDGE = 1 << 31
ONE = (0, ((71, 0, ()),))
TWO = (1, ((71, 1, ((1, 0, 0, 0),)), (9, 4, ((1, 0, 0, 0),))))
UNDO = ("Undo",)
REDO = ("Redo",)


def view(x=0, z=0, level=0, q=10, w=100, h=100, offset=0, count=2):
    return ("Show", x, z, level, q, w, h, offset, count)


def offer(e, u=0, v=0, a=1):
    return ("Propose", a, e, u, v)


def finish(p, a=1):
    return ("Settle", a, p)


def independent_controls():
    for seed in [
        (0, ()), (-1, ONE[1]), (1, ONE[1]), (0, ONE[1] * 2),
        (0, ((0, 1, ()),)), (0, ((1, MAX + 1, ()),)), (0, ((2, -1, ()),)),
        (0, ((2, 0, ((1, 0, 0, 0),)),)), (0, ((2, 2, ((1, 0, 0, 0), (1, 1, 0, 0))),)),
        (0, ((2, 2, ((1, 0, 0, 0), (2, 0, 0, 0))),)),
        (0, ((2, 1, ((1, EDGE, 0, 0),)),)), (0, ((2, 1, ((1, 0, 0, -32769),)),)),
    ]:
        assert journal(seed, ()) == plan(seed, ((),)) == ("BadSeed",)
    # A different display can follow a proposal, without retargeting its stamp.
    facts = (("Brush", 2), view(w=1, h=1), offer(2), view(90), finish(3, 9), finish(3))
    rows = checked(TWO, facts)
    assert rows[4][3] == ("Refused", "Foreign")
    assert rows[-1][2][1] == ("Paint", 9, 1, ((5, 1, 0, 0), (6, 0, 1, 0), (7, 1, 1, 0)))
    assert rows[-1][4][5][0][1] == 1
    # A failed batch can have a nonempty free prefix. None of it may publish.
    almost = (0, ((2, MAX - 2, ()),))
    rows = checked(almost, (("Brush", 2), view(), offer(2), finish(3)))
    assert rows[-1][3] == ("Refused", "Exhausted", (0, 1, 0))
    assert rows[-1][4] == rows[1][4]
    assert [c[0] for c in rows[-1][2]] == ["Attempt"]
    # Clipping at the positive domain boundary is not integer wrap.
    rows = checked(ONE, (("Brush", 2), view(EDGE-1, EDGE-1, -12), offer(2), finish(3)))
    assert rows[-1][2][-1][-1] == ((1, EDGE-1, EDGE-1, -12),)
    # Distinct requests in a pending state either refuse or cancel only it.
    first = (view(), offer(1), finish(2), UNDO)
    for cancel in (UNDO, REDO, ("Revoke", 1, 6)):
        rows = checked(ONE, first + (view(4), offer(5), offer(4), offer(5), cancel, REDO))
        assert [r[3] for r in rows[6:9]] == [
            ("Refused", "Stale"), ("Refused", "Busy"), ("Cancelled",)]
        assert rows[8][4][5] == rows[3][4][5]
        assert rows[9][2] == (("Travel", 71, "Redo", 0, 1),)
    # A branch raises the mark again. IDs and revisions are not interchangeable.
    rows = checked(TWO, (view(1), offer(1), finish(2), UNDO, view(2), offer(5), finish(6), REDO))
    after_undo = rows[3][4][-1][1]
    assert after_undo[1] == 5 and after_undo[2][0] == 0 and after_undo[-1]
    assert rows[6][2][-1] == ("Paint", 9, 2, ((6, 2, 0, 0),))
    assert rows[7][3] == ("Refused", "Empty")
    # Switching cancels first; a commit on the peer map preserves this map's future.
    rows = checked(TWO, (view(1), offer(1), finish(2), UNDO, view(), offer(5),
                         ("Tab", 5, 0), view(-1), offer(8), finish(9),
                         view(offset=1), ("Tab", 11, 0), REDO))
    assert [c[0] for c in rows[6][2]] == ["Cancel", "Switch"]
    assert rows[9][2][-1] == ("Paint", 71, 2, ((2, -1, 0, 0),))
    assert rows[-1][2] == (("Travel", 9, "Redo", 0, 1),)
    # These intent outcomes do not assert a mapping from a native control.
    for published in (view(q=1), view(level=13), view(level=-13)):
        rows = checked(ONE, (published, offer(1)))
        assert rows[-1][3] == ("Refused", "ReadOnly") and rows[-1][4] == rows[0][4]
    for x in [-EDGE - 1, EDGE, 10**36]:
        assert checked(ONE, (view(x), offer(1)))[1][3] == ("Refused", "Outside")
    # Reachable history saturates. The 51st request cannot access an older state.
    series = tuple(f for j in range(55) for f in (view(j), offer(3*j+1), finish(3*j+2)))
    rows = checked(ONE, series + (UNDO,) * 51 + (REDO,) * 51)
    assert rows[214][4][5][0][2][0] == 5 and rows[214][4][5][0][1] == 55
    assert rows[215][3] == rows[-1][3] == ("Refused", "Empty")
    assert rows[-1][4] == rows[164][4]
    print("manual: bad seeds, owner, displayed cells, overflow, history branch, maps, depth passed")


def checked(seed, facts, cuts=()):
    expected = journal(seed, facts)
    assert expected != ("BadSeed",)
    points = (0,) + cuts + (len(facts),)
    grouped = tuple(facts[a:b] for a, b in zip(points, points[1:]))
    assert tuple(f for group in grouped for f in group) == facts
    for bursts in ((facts,), tuple((f,) for f in facts), grouped):
        actual = plan(seed, bursts)
        assert actual == expected, (seed, facts, cuts)
        assert all(type(m[-1]) is bool for state in (actual[0], *(r[4] for r in actual[1]))
                   for m in state[-1])
    return expected[1]


def generated():
    rng = Random(96)
    outcomes, effects = Counter(), Counter()
    fingerprint = sha256()
    for n in range(384):
        registry = tuple((ident, rng.choice((1, 5, MAX - 2, MAX)),
                          ((1, rng.randrange(-1, 2), 0, rng.choice((0, 1))),))
                         for ident in rng.sample(range(1, 100), 1 + n % 4))
        seed = rng.randrange(len(registry)), registry
        facts = []
        for _ in range(n % 13):
            branch = rng.randrange(6)
            epoch = len(facts) + 1
            owner = rng.randrange(3)
            size = rng.randrange(1, 3)
            show = view(rng.choice((0, 1, -1, EDGE-1)), rng.choice((-1, 0, 2)),
                        rng.choice((0, 1, 12, -12, 13)), rng.choice((1, 2, 3, 160)),
                        320, 320, rng.randrange(len(registry)), rng.randrange(1, 5))
            if branch == 0:
                facts.extend((show, ("Tab", epoch, rng.randrange(2)), rng.choice((UNDO, REDO))))
            elif branch == 1:
                facts.extend((("Brush", size), show, offer(epoch), ("Revoke", owner, 0)))
            elif branch == 2:
                facts.extend((show, offer(epoch, a=owner), view(-1, 5),
                              finish(epoch+1, owner+1), finish(epoch+1, owner)))
            elif branch == 3:
                facts.extend((show, offer(epoch), rng.choice((("Revoke", 1, epoch+1),
                              ("Brush", size), REDO, UNDO, offer(epoch), ("Tab", epoch, 0)))))
            elif branch == 4:
                facts.extend((show, offer(epoch, rng.randrange(322), rng.randrange(322), owner),
                              finish(epoch+1, owner)))
            else:
                facts.extend((show, offer(epoch, a=owner), finish(epoch+1, owner),
                              rng.choice((UNDO, REDO, ("Brush", size), ("Tab", epoch, 1)))))
        facts = tuple(facts)
        cuts = tuple(sorted(rng.randrange(len(facts)+1) for _ in range(7)))
        rows = checked(seed, facts, cuts)
        assert len(rows) == len(facts)
        fingerprint.update(repr((seed, facts, cuts)).encode("ascii"))
        for i, (ordinal, fact, commands, outcome, state) in enumerate(rows):
            assert (ordinal, fact) == (i+1, facts[i])
            effects.update(c[0] for c in commands)
            outcomes.update([outcome[:2]])
    assert set(effects) == {"Switch", "Resize", "Travel", "Stage", "Attempt", "Cancel", "Paint"}
    assert all(outcomes[("Refused", reason)] for reason in
               ("Stale", "Outside", "ReadOnly", "Busy", "Empty", "Missing", "Foreign", "Exhausted"))
    print("seed 96, 384 streams, three partitions each, facts", sum(outcomes.values()))
    print("inputs SHA-256", fingerprint.hexdigest())
    print("commands", dict(sorted(effects.items())))
    print("outcomes", dict(sorted(outcomes.items())))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    independent_controls()
    generated()
