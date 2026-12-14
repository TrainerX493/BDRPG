"""R1b: literal terminal field pairs + exact finite Floor outcomes, no editor."""
import itertools
from collections import Counter
from pathlib import Path
import sys

kit = Path(sys.argv[1]).resolve()
sys.path.insert(0, str(kit / "semantics"))
from journal import journal
from plan import plan

# The archived verdict tokens are neither parsed nor used for matching.
palette = (kit.parent / "2026-12-13-palette" / "checks.log").read_text().splitlines()
counts = Counter()
for start, size, marker in [(18, 16, " (tool,"), (52, 36, " want="), (126, 16, " want=")]:
    labels = set()
    for i in range(start - 1, start - 1 + size * 2, 2):
        old, new = palette[i:i+2]
        name = old[2:].partition(marker)[0].strip()
        assert new[2:].partition(marker)[0].strip() == name and name not in labels
        labels.add(name)
        if start == 18:
            assert "(Floor, 1, true, false) floors_after_fresh=1" in new
            counts["wall"] += "(Floor, 3, false, true)" in old
            counts["wrong tool"] += "(Erase, 1, true, false)" in old
        else:
            actual = old.split(" got=")[1]
            if start == 52:
                counts["erase"] += actual.startswith("Erase:2 open=false redo=true ")
                counts["history"] += actual.startswith(("Floor:1 open=false redo=true ", "Floor:3 open=false redo=false "))
                counts["still open"] += actual.startswith("Floor:2 open=true redo=true ")
                assert new.split(" got=")[1].startswith(("Floor:2 open=false redo=true ", "Wall:2 open=false redo=true "))
            else:
                assert " got=Floor:2 open=false redo=true " in new
                assert "floors=[(1, 0, 0), (2, 1, 0)] dirty=false " in new
                counts["same count"] += "floors=[(1, 0, 0), (4," in old and "(2, 1, 0)" not in old
                counts["open only on recorded fields"] += actual.startswith("Floor:2 open=true redo=true ") and "floors=[(1, 0, 0), (2, 1, 0)] dirty=false " in old
    assert len(labels) == size
assert tuple(counts.values()) == (4, 12, 20, 8, 8, 2, 4)
print("68 distinct paired labels across three archived subsets:", dict(counts))

# Vary clipping, occupancy at the proposed level, and remaining ID capacity independently.
# No existing tile at another level interferes. Every target is on the middle map.
M = 2**64 - 1
L, H = -(2**31), 2**31 - 1
peer = (12, 1, ((1, 0, 0, 0),))
last = (M, 0, ())
tally = Counter()
for x, z, level in itertools.product((L, H-1, H), (L, H-1, H), (-12, 0, 12)):
    cells = tuple((a, b, level) for b in (z, z+1) for a in (x, x+1) if H >= max(a, b))
    for occupied, room in itertools.product(itertools.product((False, True), repeat=len(cells)), range(5)):
        mark = M - room
        free = tuple(c for c, used in zip(cells, occupied) if not used)
        initial = ((1, x, z, level + 1),) + tuple((2+j, *c) for j, (c, used) in enumerate(zip(cells, occupied)) if used)
        seed = 1, (peer, (4, mark, initial[::-1]), last)
        shown = ("Show", x-1, z-1, level, 160, 320, 320, 0, 3)
        prop = (0, 3, (2, 4, 0, 2, shown), 319, 160, cells)
        facts = (("Brush", 2), shown, ("Propose", 0, 2, 319, 160), ("Settle", 0, 3))
        report = journal(seed, facts)
        assert plan(seed, (facts[:2], (), facts[2:3], (), facts[3:])) == report
        start, receipts = report
        assert receipts[2][2] == (("Stage", prop),)
        _, _, effects, result, state = receipts[3]
        assert effects[0] == ("Attempt", prop)
        if not free or len(free) > room:
            assert result == (("Refused", "Exhausted", free[room]) if free else ("Same",))
            assert state == receipts[1][-1] and len(effects) == 1
        else:
            additions = tuple((mark+i, *c) for i, c in enumerate(free, 1))
            target = (4, mark+len(free), (1, initial+additions), ((0, initial),), (), True)
            assert effects[1:] == (("Paint", 4, 1, additions),) and result == ("Changed",)
            assert state == (4, 2, None, None, 1, (start[-1][0], target, start[-1][2]))
        tally[result[0]] += 1
assert sum(tally.values()) == 1230 and len(tally) == 3
print("1,230 synthetic cases at domain edges on the middle of three maps:", dict(tally))
