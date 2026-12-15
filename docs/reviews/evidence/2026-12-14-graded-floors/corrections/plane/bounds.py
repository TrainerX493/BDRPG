from fractions import Fraction as F

# Highest plane point under the leading edge when a roof interval ceases to overlap.
def support(rise, width, roof_end, cell):
    return rise * min(1, max(0, (F(roof_end) + width - F(cell, 2)) / cell))

assert [support(150, 250, x, 2000) for x in [1000, 3000, 5000]] == [F(75, 4), 150, 150]
assert 150 + F(150 * 250, 2000) == F(675, 4)
assert support(F(1506, 10), 500, 1500, 2000) + 2008 == F(20833, 10)

m = lambda j: support(175, 500, F(j * 2001, 65522), 2001) - 25
assert m(25748) < 0
assert m(25749) == F(4925, 65554761)

# A roof does not collide before its near face enters the footprint.
# When the support rise first threatens roof #2, roof #1 is still farther ahead.
near_exact = F(2003, 2) + 2003 * (81 * F(237, 10) - 1801) / (9 * F(237, 10))
assert F(69231 * 2003, 65530) < near_exact
assert F(69232 * 2003, 65530) - near_exact == F(2003, 139775490)

for width, expected in [(500, 250), (520, 251)]:
    assert 225 + F(200 * width, 4000) == expected
print("Exact roof fit, tiny actual overlap, ordinal-vs-near-tie, and 250/251 mm side thresholds match.")
