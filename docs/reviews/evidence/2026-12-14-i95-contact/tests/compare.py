"""#95: bounded comparison on exact unexpanded boxes. No Rust, index or proof."""
from collections import Counter
from fractions import Fraction as Q
from itertools import pairwise
from random import Random


def body(p, h, height):
    x, y, z = p
    return ((x - h, x + h), (y, y + height), (z - h, z + h))


def intersects(open_body, solid):
    for (a, b), (lo, hi) in zip(open_body, solid):
        point = Q(max(a, lo) + min(b, hi), 2)
        if not (a < point < b and lo <= point <= hi):
            return False
    return True


def standing(boxes, p, h, height):
    pose = body(p, h, height)
    for rank, (tag, solid) in enumerate(boxes):
        if intersects(pose, solid):
            return 0, 0, rank, tag


def oracle(boxes, path, h, height):
    for leg, (p, q) in enumerate(pairwise(path)):
        start, end = body(p, h, height), body(q, h, height)
        cuts = {0, 1}
        for _, solid in boxes:
            for a, b, faces in zip(start, end, solid):
                if a != b:
                    for u, v in zip(a, b):
                        for face in faces:
                            t = Q(face - u, v - u)
                            if 0 < t < 1:
                                cuts.add(t)
        # Intersections are open in time relative to [0,1]. Sample cells, not endpoints.
        for left, right in pairwise(sorted(cuts)):
            t = Q(left + right, 2)
            mid = tuple(a + (b - a) * t for a, b in zip(p, q))
            hit = standing(boxes, mid, h, height)
            if hit is not None:
                return leg, left, hit[2], hit[3]


def candidate(boxes, path, h, height, priority=lambda hit: hit[:2]):
    offsets = ((-h, h), (0, height), (-h, h))
    for leg, (p, q) in enumerate(pairwise(path)):
        length = sum(abs(b - a) for a, b in zip(p, q))
        hits = []
        for rank, (tag, solid) in enumerate(boxes):
            entry = 0
            for a, b, (u, v), (lo, hi) in zip(p, q, offsets, solid):
                if a == b:
                    if a + v <= lo or a + u >= hi:
                        break
                    continue
                if b < a:
                    a, b, u, v, lo, hi = -a, -b, -v, -u, -hi, -lo
                first, last = max(a, lo - v), min(b, hi - u)
                if first >= last:
                    break
                entry = first - a
            else:
                hits.append((entry, rank, tag))
        if hits:
            travel, rank, tag = min(hits, key=priority)
            return leg, Q(travel, length) if length else 0, rank, tag


def compare(boxes, path, h=250, height=1800):
    # Prerequisites for these typed synthetic inputs, not a map validator.
    numbers = (int, Q)
    assert all(isinstance(x, numbers) and x > 0 for x in (h, height))
    assert all(len(p) == 3 and all(isinstance(x, numbers) for x in p) for p in path)
    assert all(sum(a != b for a, b in zip(p, q)) <= 1 for p, q in pairwise(path))
    for _, solid in boxes:
        assert len(solid) == 3
        assert all(isinstance(x, numbers) for interval in solid for x in interval)
        assert all(lo <= hi if i == 1 else lo < hi for i, (lo, hi) in enumerate(solid))
    expected = oracle(boxes, path, h, height)
    got = candidate(boxes, path, h, height)
    assert got == expected, (boxes, path, h, height, expected, got)
    for p in path:
        at = standing(boxes, p, h, height)
        assert candidate(boxes, (p, p), h, height) == at
        if expected is None and len(path) >= 2:
            assert at is None
    back = oracle(boxes, path[::-1], h, height)
    assert candidate(boxes, path[::-1], h, height) == back
    assert (expected is None) == (back is None)
    return expected


def generated(capture=None):
    rng = Random(95)
    counts = Counter()

    def value():
        return Q(rng.randint(-9, 9), rng.choice((1, 2, 3, 7)))

    for case in range(192):
        h, height = abs(value()) + 1, abs(value()) + 1
        path = []
        for _ in range(case % 8):
            p = list(path[-1]) if path else [value() for _ in range(3)]
            p[rng.randrange(3)] += value()
            path.append(tuple(p))
        boxes = []
        for i in range(rng.randrange(7)):
            spans = []
            for axis in range(3):
                low = value()
                width = 0 if axis == 1 and rng.randrange(2) else abs(value()) + 1
                spans.append((low, low + width))
            boxes.append((i % 3, spans))
        if boxes and case % 3 == 0:
            boxes.append(("copy", boxes[0][1]))

        if capture is not None:
            capture(boxes, path, h, height)
        hit = compare(boxes, path, h, height)
        counts["no legs" if len(path) < 2 else "clear" if hit is None else "blocked"] += 1
        if hit is not None:
            counts["later leg"] += hit[0] > 0
            counts["positive entry"] += hit[1] > 0
        counts["boxes"] += len(boxes)
        counts["flat"] += sum(s[1][0] == s[1][1] for _, s in boxes)
        for a, b in pairwise(path):
            counts["legs"] += 1
            counts["stationary"] += a == b
        # Same geometry in new coordinates; tags are opaque, not embedded positions.
        factors, shift = (3, 5, 3), (5760, -3100, 11)
        moved = [(tag, [(a * k + d, b * k + d) for (a, b), k, d in zip(s, factors, shift)])
                 for tag, s in boxes]
        route = [tuple(x * k + d for x, k, d in zip(p, factors, shift)) for p in path]
        assert compare(moved, route, h * 3, height * 5) == hit
    print("seed 95, 192 originals:", dict(counts))


def reject(name, truth, mutant):
    def outcome(hit):
        return "Clear" if hit is None else f"Blocked({hit[3]})"
    assert outcome(truth) != outcome(mutant), (name, truth, mutant)
    print(f"{name:25} {outcome(truth):18} {outcome(mutant)}")


def witnesses():
    print("Mutation                  Exact              Mutant")
    wall = ("wall", ((1900, 2100), (0, 3000), (0, 2000)))
    slab = ("slab", ((1500, 2500), (2250, 2250), (0, 2000)))
    path = [(1000, 1000, 1000), (3000, 1000, 1000)]
    high = [(1000, 3000, 1000), (3000, 3000, 1000)]
    clear = compare([wall], high)
    blocked = compare([wall], path)
    assert clear is None and blocked == (0, Q(13, 40), 0, "wall")
    reject("always blocked", clear, (0, 0, 0, "wall"))
    reject("always clear", blocked, None)

    def skip_walls(scene):
        return candidate([(k, s) for k, s in scene if k != "wall"], path, 250, 1800)

    reject("ignore wall", blocked, skip_walls([wall]))
    assert skip_walls([wall, slab])[3] == "slab"
    first = compare([wall, slab], path)
    assert first == (0, Q(1, 8), 1, "slab")
    reject("insertion before time", first,
           candidate([wall, slab], path, 250, 1800, lambda hit: hit[1]))

    # Arrival at a roof edge and a separate wall/slab tie in a 2880 mm cell.
    arrival = [(-1440, 0, 1440), (1440, 0, 1440)]
    walk = [(1440, 1000, 1440), (4320, 1000, 1440)]
    wide = ("wall", ((1920, 3840), (0, 3000), (0, 2880)))

    def roof(edge, y, dx=0):
        return ("roof", ((edge + dx, 2880 + dx), (y, y), (0, 2880)))

    for m, s in [(43, 66), (44, 66), (45, 66), (4, 6)]:
        edge = Q(m * 2880, s)
        for dx in (0, 5760):
            shifted = [(x + dx, y, z) for x, y, z in arrival]
            scene = [roof(edge, 250, dx)]
            go = compare(scene, shifted, 480)
            at = standing(scene, shifted[-1], 480, 1800)
            assert (go is None) == (at is None) == (m != 43)
        contact = compare([wide, roof(edge, 1250)], walk)
        assert contact[3] == ("roof" if m == 43 else "wall")

    graze = [roof(1920, 250)]
    tie = [wide, roof(1920, 1250)]
    winner = compare(tie, walk)
    assert winner == (0, Q(23, 288), 0, "wall")
    reject("last wins tie", winner, candidate(tie, walk, 250, 1800,
                                              lambda hit: (hit[0], -hit[1])))
    wrong = Q.from_float(44 * (2880 / 66))  # Deliberate binary64 placement error only.
    reject("rounded graze", compare(graze, arrival, 480),
           candidate([roof(wrong, 250)], arrival, 480, 1800))
    reject("rounded tie", winner, candidate([wide, roof(wrong, 1250)], walk, 250, 1800))
    pose = body(arrival[-1], 480, 1800)
    closed = all(a <= hi and b >= lo for (a, b), (lo, hi) in zip(pose, graze[0][1]))
    assert candidate(graze, arrival, 480, 1800) is None
    reject("closed standing only", standing(graze, arrival[-1], 480, 1800),
           (0, 0, 0, "roof") if closed else None)

    for n, rise in [(3, 700), (7, 1700)]:
        y, stride = Q(rise, n), 20500 // (n - 1)
        route = [(1000, 0, 1000), (1000, y, 1000), (1000 + stride, y, 1000)]
        depth = 12500 // (n - 1)
        upper = ("tread", ((2000, 4000), (y + 1800, y + 1800), (-750, -750 + depth)))
        for height in [1799, 1800, 1801]:
            hit = compare([upper], route, height=height)
            assert hit == (None if height <= 1800 else (1, Q(750, stride), 0, "tread"))

    low, high = Q(1, 1023), 1800 + Q(1, 1024)
    thin = [("tread", ((0, 2), (high, high), (0, 2)))]
    under = [(1, low, 1)] * 2
    reject("shrink by 10^-6 mm", compare(thin, under, 1),
           candidate(thin, under, 1, 1800 - Q(1, 10**6)))

    p, q = (0, 0, 0), (4, 0, 0)
    touch = ("touch", ((1, 2), (1, 1), (-1, 1)))
    inside = ("inside", ((0, 2), (1, 1), (-1, 1)))
    assert compare([touch, inside], [p, q], 1, 2) == (0, 0, 0, "touch")
    assert compare([touch, inside], [p, p], 1, 2) == (0, 0, 1, "inside")
    assert compare([inside], [p], 1, 2) is None
    late = ("touch", ((3, 5), (5, 5), (1, 2)))
    turn = [p, p, q, (4, 4, 0), (4, 4, 6)]
    assert compare([late, late], turn, 1, 2) == (3, 0, 0, "touch")
    pair = [late, ("early", ((2, 3), (1, 1), (-1, 1)))]
    first = compare(pair, turn, 1, 2)
    assert first == (1, Q(1, 4), 1, "early")
    assert candidate(pair, turn[::-1], 1, 2)[3] == "touch"
    hits = (candidate(pair, leg, 1, 2) for leg in pairwise(turn))
    reject("time before leg", first, min(filter(None, hits), key=lambda hit: hit[1]))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    witnesses()
    generated()
