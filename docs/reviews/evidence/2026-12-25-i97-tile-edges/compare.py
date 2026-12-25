"""Compare two files that positions.rs wrote. usage: python3 -I compare.py ONE TWO"""
import collections
import sys

one, two = (open(name).read().splitlines() for name in sys.argv[1:])
assert len(one) == len(two)
count = collections.Counter(maps=len(one))
for a, b in zip(one, two):
    a, b = a.split("|"), b.split("|")
    assert a[:2] == b[:2]
    count["maps with ramps"] += a[1] != "0"
    count["maps with another position"] += a[2] != b[2]
    count["blocked floors"] += a[3].count(";")
    count["maps with another blocked floor"] += a[3] != b[3]
    walks = list(zip(a[4].split(";")[:-1], b[4].split(";")[:-1], strict=True))
    count["walks"] += len(walks)
    for x, y in walks:
        if x != y:
            kind = "to clear" if y.endswith("=Walk") else "to blocked" if x.endswith("=Walk") else "names another solid"
            count[kind] += 1
print(dict(count))
