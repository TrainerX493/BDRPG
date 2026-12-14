"""Independent verdicts for the retained crossing_verdicts.rs traces."""
import csv
from collections import Counter
from fractions import Fraction
from itertools import product
from math import ceil
import sys

bases = [-32768, -32000, -1000, -18, -1, 0, 1, 232, 1000, 32732]
heights = [1799, 1800, 1801]
expected = {}
for key in product(bases, [7, 17], [1, 2], [3, 4], heights):
    base, rise, source, _, body = key
    n = ceil(Fraction(100 * rise, 250))
    # Even the shorter first strides cover the whole crossing (see README).
    assert 1000 < 1750 < 4250 < 1000 + 20500 // (n - 1)
    assert -750 < 750 < 1250 < -750 + 12500 // (n - 1)
    foot = Fraction(100 * (base * n + rise), n)
    roof = Fraction(100 * ((base + 18) * n + rise), n)
    expected[key] = (["Stair", "1", str(3 - source)] if foot + body <= roof
                     else ["StairTread(2)", "0", str(source)])

with open(sys.argv[1], newline="", encoding="ascii") as trace:
    rows = csv.reader(trace, strict=True)
    header = "base,rise,lower_from,upper_from,body_mm,physical,permission_calls,actor,matches"
    if next(rows) != header.split(","):
        raise ValueError("unexpected columns")
    wrong = Counter()
    for row in rows:
        key = tuple(map(int, row[:5]))
        if len(row) != 9 or key not in expected:
            raise ValueError("malformed, duplicate or unexpected case")
        actual = row[5:8]
        if actual not in (["Stair", "1", str(3 - key[2])], ["StairTread(2)", "0", str(key[2])]):
            raise ValueError("unexpected traversal, permission count or actor")
        if actual != expected.pop(key):
            wrong[key[-1]] += 1
    if expected:
        raise ValueError("missing cases")
print("wrong by body height:", {h: wrong[h] for h in heights})

sys.exit(3 if wrong else 0)
