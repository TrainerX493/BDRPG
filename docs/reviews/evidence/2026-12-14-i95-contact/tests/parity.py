"""Recheck the unsigned contact proposal against an independent exact oracle."""

from collections import Counter
from fractions import Fraction as Q
from hashlib import sha256
from math import gcd, lcm
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parent))
from compare import generated, compare, standing  # noqa: E402

DRIVER = r"""import Base
import ./contact.bend as M
import ./contact_spec.bend as S

def render(r: M.Answer) -> String:
  match r:
    case M.Clear{}:
      "."
    case M.Blocked{leg, distance, rank, tag}:
      Nat.show(leg) ++ ":" ++ Nat.show(distance) ++ ":" ++ Nat.show(rank) ++ ":" ++ Nat.show(tag)

def row(+body: M.Body, +scene: List<&2, M.Solid>, +q: M.Query) -> String:
  render(M.first(body, scene, q)) ++ " " ++ render(S.exact(body, scene, q)) ++ "\n"

def main() -> IO(Unit):
  do IO<Unit>:
"""

def scaled(xs):
    # Divide by the largest common rational step to limit midpoint enumeration.
    d = lcm(*(Q(x).denominator for x in xs))
    return Q(d, gcd(*(int(Q(x) * d) for x in xs)))

def nat(x):
    # The pinned front end parses literal naturals only through 2**32 - 1.
    if Q(x).denominator != 1 or not 0 <= x < 2**32:
        raise ValueError("unsupported natural literal", x)
    return str(int(x)) + "n"

def listing(items):
    return " <> ".join([*items, "Nil{}"])

def case(boxes, path, h, height, stand=False):
    expected = compare(boxes, path, h, height)
    assert len(boxes) < 2**36 and len(path) < 2**36
    # Scale X and Z alike to preserve the square cross section. Translation
    # avoids negative positions but allows the body to reach past the origin.
    vals = [list(v) for v in zip(*path)] if path else [[], [], []]
    for _, box in boxes:
        for axis, (lo, hi) in enumerate(box):
            vals[axis] += [lo, hi]
    shift = [min(row, default=0) for row in vals]
    sx = scaled([h, *vals[0], *vals[2]])
    scale = (sx, scaled([height, *vals[1]]), sx)

    def coord(x, i):
        return nat((x - shift[i]) * scale[i])

    def point(p):
        return "M.Point{" + ", ".join(coord(x, i) for i, x in enumerate(p)) + "}"

    tags = {}
    solids = []
    for tag, box in boxes:
        number = tags.setdefault(tag, 41 + 17 * len(tags))
        lo = point([pair[0] for pair in box])
        lengths = [nat((b - a) * scale[i] - int(i != 1)) for i, (a, b) in enumerate(box)]
        solids.append("M.Solid{" + ", ".join([nat(number), lo, *lengths]) + "}")
    body = "M.Body{" + nat(h * sx - 1) + ", " + nat(height * scale[1] - 1) + "}"
    if stand:
        assert len(path) == 1
        expected = standing(boxes, path[0], h, height)
        query = "M.Stand{" + point(path[0]) + "}"
    elif not path:
        query = "M.EmptyRoute{}"
    else:
        steps = []
        for p, q in zip(path, path[1:]):
            i = next((j for j in range(3) if p[j] != q[j]), 0)
            steps.append("M." + "XYZ"[i] + "{" + coord(q[i], i) + "}")
        query = "M.Route{" + point(path[0]) + ", " + listing(steps) + "}"
    want = "."
    if expected is not None:
        leg, time, rank, tag = expected
        distance = 0 if stand else time * sum(
            abs(a - b) * k for a, b, k in zip(path[leg], path[leg + 1], scale)
        )
        nat(distance)
        want = f"{leg}:{int(distance)}:{rank}:{tags[tag]}"
    return f"    IO.write(row({body}, {listing(solids)}, {query}))\n", want

def corpus():
    cases = []
    def take(boxes, path, h, height):
        cases.append(case(boxes, path, h, height))
        if path:
            cases.append(case(boxes, [path[-1]], h, height, True))
    generated(take)
    # Keep the #99 horizontal boundary, the exact obstruction-order tie,
    # a short-leg reversal and the two-airspace-height threshold families.
    for m, s in [(43, 66), (44, 66), (45, 66), (4, 6)]:
        box = [("slab", ((Q(2880 * m, s), 2880), (250, 250), (0, 2880)))]
        route = [(-1440, 0, 1440), (1440, 0, 1440)]
        take(box, route, 480, 1800)
        take(box, route[::-1], 480, 1800)
    wall = ("wall", ((1920, 3840), (0, 3000), (0, 2880)))
    roof = ("slab", ((1920, 2880), (1250, 1250), (0, 2880)))
    walk = [(1440, 1000, 1440), (4320, 1000, 1440)]
    for boxes in ([wall, roof], [roof, wall]):
        take(boxes, walk, 250, 1800)
        take(boxes, walk[::-1], 250, 1800)
    # #84: lift, then the entire contact window of the first crossing.
    # A central strip of the upper tread covers the whole transverse footprint.
    for rise in [Q(700, 3), Q(1700, 7)]:
        for height in [1799, 1800, 1801]:
            hi = rise + 1800
            strip = [(2, ((2000, 4000), (hi, hi), (750, 1250)))]
            path = [(1000, 0, 1000), (1000, rise, 1000), (4250, rise, 1000)]
            take(strip, path, 250, height)
            take(strip, path[::-1], 250, height)
    # #34: the near beam blocks a rise, the far beam obstructs standing
    # at the high end. Reversal must name the other obstruction.
    near = ("near", ((1500, 2000), (2000, 2000), (0, 2000)))
    far = ("far", ((3000, 4000), (2000, 2000), (0, 2000)))
    step = [(1000, 0, 1000), (1750, 0, 1000),
            (1750, 250, 1000), (3000, 250, 1000)]
    for boxes in ([near, far], [far, near]):
        take(boxes, step, 250, 1800)
        take(boxes, step[::-1], 250, 1800)
    touch = (7, ((1,2), (1,1), (-1,1)))
    overlap = (9, ((0,2), (1,1), (-1,1)))
    for end in [(4,0,0), (0,0,0), (-1,0,0)]:
        take([touch, overlap], [(0,0,0), end], 1, 2)
    return cases

def replay(model, tool, cases, batch=12, changed=None):
    with TemporaryDirectory(prefix="probe-contact-") as dest:
        work = Path(dest)
        for name in ["contact.bend", "contact_spec.bend"]:
            (work / name).write_bytes((model / name).read_bytes())
        for start in range(0, len(cases), batch):
            rows, truth = zip(*cases[start:start + batch])
            (work / "queries.bend").write_text(DRIVER + "".join(rows))
            trial = subprocess.run([tool / "bin/bend", "queries.bend"], cwd=work,
                                   env=dict(os.environ, BEND_HOME=str(tool), BEND_NO_TELEMETRY="1"),
                                   text=True, capture_output=True, timeout=30)
            if trial.returncode != 0:
                raise RuntimeError((start, trial.returncode, trial.stderr[-600:], trial.stdout[-600:]))
            actual = trial.stdout.splitlines()
            if len(actual) != len(truth):
                raise ValueError((start, len(truth), len(actual), actual[:2]))
            for i, (line, want) in enumerate(zip(actual, truth)):
                if line != (changed or want) + " " + want:
                    raise ValueError((start + i, rows[i], want, line))

if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    rows = corpus()
    print("queries", len(rows), Counter("clear" if w == "." else "blocked" for _, w in rows))
    print("corpus SHA-256", sha256(repr(rows).encode("ascii")).hexdigest(), flush=True)
    replay(Path(sys.argv[1]), Path(os.environ["BEND_HOME"]).resolve(), rows)
    print("model and specification both match every exact observation")
