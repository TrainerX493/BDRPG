"""Independent finite observations for the unsigned diagnostic-choice proposal."""

from collections import Counter
from hashlib import sha256
import os
from pathlib import Path
from random import Random
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parent
TARGET = dict(t="Tile", s="Start", e="Boundary", l="Link")
PROBLEM = dict(r="Rejected", b="BlockedLink", i="InvalidStairRun", a="AbstractStair",
               f="ObstructedFloor", s="StartProblem")
DIRECTION = {".": "NoLink", "n": "Neighbor", "x": "Transition"}


def publish(page, inspected, rows, kind=None, revision=0):
    return "p", page, revision, inspected, tuple(rows), kind


def choose(row, related=None):
    return "c", row, related


def label(record):
    return "." if record is None else record[0] + "/".join(map(str, record[1:]))


def result(status, display):
    if display is None:
        return status + ":-;"
    m, r, t, k = display
    key = "-" if k is None else f"{k[0]}:{label(k[1])}:{label(k[2])}"
    return f"{status}:{m}/{r}:{label(t)}:{key};"


def observe(events):
    display, memory, visible = None, {}, []
    trace = []
    for e in events:
        if e[0] == "p":
            _, m, rev, target, rows, filter_kind = e
            visible = [row for row in rows if filter_kind is None or row[0][0] == filter_kind]
            if m in memory and memory[m][:2] != (rev, target):
                del memory[m]
            preferred = memory.get(m, (None, None, None))[2]
            scores = []
            for slot, (key, related) in enumerate(visible):
                if key == preferred:
                    scores.append((0, slot))
                elif target is not None and key[1] == target:
                    scores.append((1, slot))
                elif target is not None and target in related:
                    scores.append((2, slot))
            selected = visible[min(scores)[1]][0] if scores else None
            display = m, rev, target, selected
            status = "p"
        elif display is None:
            status = "x"
        elif e[1] >= len(visible):
            status = "y"
        else:
            key, related = visible[e[1]]
            if e[2] is not None and e[2] >= len(related):
                status = "z"
            else:
                m, rev = display[:2]
                target = key[1] if e[2] is None else related[e[2]]
                display = m, rev, target, key
                memory.pop(m, None)
                if key[0] != "r":
                    memory[m] = rev, target, key
                status = "a"
        trace.append((status, display))
    return trace


def nat(x):
    assert type(x) is int and 0 <= x < 2**32
    return f"{x}n"


def many(cells):
    return " <> ".join([*cells, "Nil{}"])


def maybe(item, format_item):
    return "None{}" if item is None else "Some{" + format_item(item) + "}"


def tagged(items, table):
    return "M." + table[items[0]] + "{" + ", ".join(map(nat, items[1:])) + "}"


def target(t):
    return tagged(t, TARGET)


def kind(k):
    return "M." + PROBLEM[k] + "{}"


def row(item):
    (category, t, d), related = item
    key = "M.Identity{" + ", ".join((kind(category), maybe(t, target), tagged(d, DIRECTION))) + "}"
    return "M.Row{" + key + ", " + many(map(target, related)) + "}"


def event(e):
    if e[0] == "c":
        return "M.Choose{" + nat(e[1]) + ", " + maybe(e[2], nat) + "}"
    _, m, rev, t, rows, k = e
    return "M.Publish{M.Page{" + ", ".join((
        nat(m), nat(rev), maybe(t, target), many(map(row, rows)), maybe(k, kind))) + "}}"


def samples():
    # #82: the same inspected object can be related to opposite directions.
    # The original ordered pair is present on return. Keep only relevant rows.
    t, u, door = ("t", 21), ("t", 22), ("e", 7, 57)
    ab = ("b", t, ("n", 21, 22))
    ba = ("b", u, ("n", 22, 21))
    pair = ((ab, (u, door)), (ba, (t, door)))
    to_first = publish(1, u, pair)
    other = publish(2, None, ())
    begin = (publish(1, None, pair), choose(0, 0))
    switch = (*begin, other, to_first)
    assert [x for _, x in observe(switch)] == [
        (1, 0, None, None), (1, 0, u, ab), (2, 0, None, None), (1, 0, u, ab)]
    yield switch

    # #82: filtering can change the display but not the explicit choice.
    v = ("t", 11)
    official = ("s", ("s", 11), (".",))
    blocked = ("f", v, (".",))
    both = ((official, (v,)), (blocked, ()))
    unfiltered = publish(2, v, both)
    restore = (publish(2, None, both), choose(0, 0), publish(2, v, both, "f"),
               unfiltered, publish(1, None, ()), unfiltered)
    assert [d[-1] for _, d in observe(restore)] == [
        None, official, blocked, official, None, official]
    yield restore
    # Repeated IDs elsewhere, changed revision and inspected target, temporary
    # omissions, explicit choice while filtered, reorder, rejection, invalid
    # selection, map-level subject and two records with identical keys.
    its = publish(2, u, pair)
    for changes, expected in [
        ((its, choose(1)), ab),
        ((publish(1, u, pair, revision=1),), ba),
        ((publish(1, t, pair),), ba),
        ((publish(1, u, ()),), ab),
        ((publish(1, u, pair, "b"), choose(1)), ba),
        ((publish(1, u, pair[::-1]),), ab),
        ((publish(1, u, ((("r", u, (".",)), ()),)), choose(0)), ba),
        ((choose(2), choose(0, 9)), ab),
    ]:
        route = (*begin, *changes, to_first)
        assert observe(route)[-1][1][-1] == expected
        yield route
    yield ()
    yield (choose(0), choose(0, 3), other, choose(0))
    yield (publish(0, None, ((("s", None, (".",)), ()),)), choose(0))
    yield (publish(1, t, ((ab, ()), (ab, (u,)))), choose(1, 0), to_first)
    # Sequence order breaks ties between two rows in the same fallback class.
    yield (publish(1, door, pair), publish(1, door, pair[::-1]))


def generated():
    rng = Random(96)
    # Ordinary semantic labels and hostile combinations. Not every arbitrary
    # catalogue can be built by a particular dungeon compiler.
    targets = (("t", 2), ("t", 1), ("s", 1), ("l", 1), ("e", 4, 2), ("e", 4, 3))
    links = ((".",), ("x", 1), ("n", 1, 2), ("n", 2, 1))
    for i in range(144):
        pool = []
        for _ in range(i % 5):
            key = (rng.choice(list(PROBLEM)), rng.choice((*targets, None)), rng.choice(links))
            related = tuple(rng.choice(targets) for _ in range(rng.randrange(3)))
            pool.append((key, related))
        if pool and i % 3 == 0:
            pool.append(rng.choice(pool))
        rng.shuffle(pool)
        t = rng.choice((*targets, None))
        m, rev = rng.randrange(1, 4), rng.randrange(3)
        route = [publish(m, t, pool)]
        for j in range(1 + i % 9):
            if rng.randrange(2):
                route.append(choose(rng.randrange(1 + len(pool)), rng.choice((None, None, 0, 1))))
            else:
                rng.shuffle(pool)
                f = rng.choice((None, None, rng.choice(list(PROBLEM))))
                route.append(publish(m + int(j % 3 == 0), rng.choice((t, rng.choice(targets))),
                                     pool, f, rev if j % 5 == 0 else 0))
        yield tuple(route)


def actual(tool, work, events):
    program = (ROOT / "render.bend").read_text()
    for route in events:
        program += "    IO.write(test(" + many(map(event, route)) + "))\n"
    (work / "sample.bend").write_text(program)
    run = subprocess.run((tool / "bin/bend", "sample.bend"), cwd=work, text=True,
                         env=dict(os.environ, BEND_HOME=str(tool), BEND_NO_TELEMETRY="1"),
                         timeout=30, capture_output=True)
    if run.returncode or run.stderr:
        raise ValueError((run.returncode, run.stdout[-800:], run.stderr[-800:]))
    return run.stdout.splitlines()


def encode(observations):
    return "".join(result(status, display) for status, display in observations)


def replay(model, tool, cases):
    counts = Counter()
    with TemporaryDirectory(prefix="choice-evidence-") as d:
        work = Path(d)
        for name in ("identity.bend", "identity_spec.bend"):
            (work / name).write_bytes((model / name).read_bytes())
        for j in range(0, len(cases), 6):
            group = cases[j:j + 6]
            rows = actual(tool, work, group)
            if len(rows) != len(group):
                raise ValueError((j, len(rows), len(group)))
            for i, (route, got) in enumerate(zip(group, rows)):
                wanted = observe(route)
                trace = encode(wanted)
                if got != trace + " | " + trace:
                    raise AssertionError((j+i, route, got, trace))
                if j+i < 2:
                    print(f"projection {j+i+1}: {trace}")
                counts.update(s for s, _ in wanted)
    print(f"All {len(cases)} sequences agreed. Status counts:", dict(sorted(counts.items())))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    corpus = [*samples(), *generated()]
    print("seed 96, SHA-256", sha256(repr(corpus).encode()).hexdigest(), flush=True)
    replay(Path(sys.argv[1]), Path(os.environ["BEND_HOME"]).resolve(), corpus)
