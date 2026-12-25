"""Compare two files that positions.rs wrote. usage: python3 -I compare.py ONE TWO

Stops if a map doesn't have the same subdivisions, number of ramps and walks in both."""
import collections
import sys

one, two = (open(name).read().splitlines() for name in sys.argv[1:])
assert len(one) == len(two)
count = collections.Counter(maps=len(one))
for a, b in zip(one, two):
    a, b = a.split("|"), b.split("|")
    # The subdivisions and the number of ramps.
    assert a[:2] == b[:2]
    count["maps with ramps"] += a[1] != "0"
    count["maps with another fingerprint of the positions"] += a[2] != b[2]
    count["blocked floors"] += a[3].count(";")
    count["maps with another blocked floor"] += a[3] != b[3]
    walks, others = ([walk.split("=") for walk in line[4].split(";")[:-1]] for line in (a, b))
    assert [walk for walk, _ in walks] == [walk for walk, _ in others]
    count["walks"] += len(walks)
    for (_, x), (_, y) in zip(walks, others):
        if x != y:
            kind = "to clear" if y == "Walk" else "to blocked" if x == "Walk" else "names another solid"
            count[kind] += 1
print(dict(count))
