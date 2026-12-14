"""Executable counterexamples to *modified* additive planner equalities."""

from hashlib import sha256
import importlib.util
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT))
from checks import ONE, TWO, UNDO, REDO, checked, finish, offer, view
from journal import journal

NORMAL = (view(2), offer(1), finish(2))
SEEK = (view(2), offer(1), finish(2, 4))
WRONG = (view(2), offer(1), finish(1))
VISIT = NORMAL + (UNDO, view(), offer(5), REDO)
SEAM = """for burst in bursts:
"""
TESTS = [
    ("ignore every fact", "for fact in burst:", "for fact in ():", ONE, NORMAL, 1),
    ("always paint the first map", "now, past, _, _ = self.maps[self.active]",
     "now, past, _, _ = self.maps[0]", TWO, NORMAL, 3),
    ("borrow another proposal owner", "self.pending[:2] != (actor, ordinal)",
     "self.pending[1] != ordinal", ONE, SEEK, 3),
    ("forget the proposal ordinal", "self.pending[:2] != (actor, ordinal)",
     "self.pending[0] != actor", ONE, WRONG, 3),
    ("destroy Redo on cancel", "commands.append((\"Cancel\", self.pending))",
     'commands.append(("Cancel", self.pending))\n'
     '            current = self.maps[self.active]\n'
     '            self.maps[self.active] = (*current[:4], (), current[-1])', ONE, VISIT, 7),
    ("read-only accepts a stamp", "pitch < 2", "pitch < 1", ONE,
     (view(q=1), offer(1), finish(2)), 2),
    ("restore the allocation mark on Undo", "key, hi, next_map, past, future, dirty",
     "key, max((t[0] for t in next_map[1]), default=0), next_map, past, future, dirty",
     ONE, NORMAL + (UNDO,), 4),
    ("discard a pending batch at the seam", SEAM, SEAM + "        planner.pending = None\n",
     ONE, NORMAL, 3),
    ("issue a second command", 'commands.append(("Paint", key, self.last_revision, batch))',
     'commands.extend([("Paint", key, self.last_revision, batch)] * 2)', ONE, NORMAL, 3),
]


def run():
    source = (ROOT / "plan.py").read_bytes()
    if sha256(source).hexdigest() != "8db65d05eab6e6385e7589d5fedc40a76ff35d99f8ff16d1028f232ec9d1fdd6":
        raise ValueError("inspect changed candidate and re-derive substitutions")
    text = source.decode("utf-8")
    for label, old, new, seed, facts, first in TESTS:
        assert text.count(old) == 1
        checked(seed, facts, (2,))
        init, expected = journal(seed, facts)
        with TemporaryDirectory(prefix="journal-variant-") as temp:
            path = Path(temp) / "variant.py"
            changed = text.replace(old, new)
            if label == "always paint the first map":
                store = "self.maps[self.active] = key, hi, updated,"
                assert changed.count(store) == 1
                changed = changed.replace(store, "self.maps[0] = key, hi, updated,")
            path.write_text(changed)
            spec = importlib.util.spec_from_file_location("variant", path)
            variant = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(variant)
            start, got = variant.plan(seed, (facts[:2], facts[2:]))
        # The mutation must actually execute and return a different observation.
        assert init == start and expected[:first-1] == got[:first-1]
        assert len(got) < first or expected[first-1] != got[first-1]
        want = expected[first-1]
        if label == "always paint the first map":
            documents = got[first-1][-1][-1]
            assert got[first-1][2][-1] == ("Paint", 71, 1, ((2, 2, 0, 0),))
            assert want[2][-1] == ("Paint", 9, 1, ((5, 2, 0, 0),))
            assert tuple(m[0] for m in documents) == (71, 9)
            assert documents[0][2] == (1, ((1, 0, 0, 0), (2, 2, 0, 0)))
            assert documents[1] == init[-1][1]
            assert want[-1][-1][0] == init[-1][0]
            assert want[-1][-1][1] != init[-1][1]
        if len(got) < first:
            defect = "missing receipt"
        else:
            actual = got[first-1]
            if actual[3] != want[3]:
                defect = f"outcome {actual[3]} instead of {want[3]}"
            elif actual[2] != want[2]:
                if len(actual[2]) != len(want[2]):
                    defect = f"{len(actual[2])} commands instead of {len(want[2])}"
                else:
                    defect = f"last command {actual[2][-1]} instead of {want[2][-1]}"
            else:
                assert actual[:4] == want[:4]
                bad_map, good_map = actual[-1][-1][0], want[-1][-1][0]
                if label.startswith("destroy"):
                    assert not bad_map[4] and good_map[4]
                    defect = "lost one Redo"
                else:
                    assert bad_map[1] == 0 and good_map[1] == 1
                    defect = "mark 0 instead of 1"
        if label == "always paint the first map":
            defect += "; only map 71 changed, map 9 intact"
        print(f"{label}: #{first} {defect}")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    run()
