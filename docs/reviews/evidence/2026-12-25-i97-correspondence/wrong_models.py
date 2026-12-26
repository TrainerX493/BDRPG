"""Change a signed model in a scratch copy, one thing at a time, and count the pinned
answers that change.

usage, from the repository root: BEND=/path/to/bend python3 -I wrong_models.py QUESTIONS SCRATCH
QUESTIONS has the folders scenes, maps and plans that the package's README makes."""
import glob
import os
import shutil
import subprocess
import sys

QUESTIONS, SCRATCH = sys.argv[1:]
PINNED = "verification/production-97"
CONTACT = "verification/wall-grazing-162/model/approved_contact/contact.bend"
PLAN = "verification/connections.bend"
PLAN_ANSWERS = "verification/connection_parity.bend"
RUNS = {
    CONTACT: [("scenes", f"{PINNED}/contact.bend"), ("maps", f"{PINNED}/contact.bend")],
    PLAN: [("plans", PLAN_ANSWERS), ("headings", f"{PINNED}/headings.bend")],
}
CASES = [
    ("later solid wins a tie", CONTACT, "Nat.is_le(d, e)", "Nat.is_lt(d, e)"),
    ("touching a low face counts", CONTACT, "Nat.is_lt(lo, Nat.add(Nat.max(p, q), above))", "Nat.is_le(lo, Nat.add(Nat.max(p, q), above))"),
    ("touching a high face counts", CONTACT, "Nat.is_lt(Nat.min(p, q), end)", "Nat.is_le(Nat.min(p, q), end)"),
    ("distance left out", CONTACT, "Blocked{leg, Nat.add(a, Nat.add(b, c)), rank, tag}", "Blocked{leg, 0n, rank, tag}"),
    ("body without width", CONTACT, "+r = {1n+w : Nat}", "+r = {0n : Nat}"),
    ("body without height", CONTACT, "j = axis(y, v, b, dy, 0n, 1n+h)", "j = axis(y, v, b, dy, 0n, 1n)"),
    ("legs not compared", CONTACT, "wins = Nat.is_lt(i, j) || (Nat.is_eq(i, j) && Nat.is_le(d, e))", "wins = Nat.is_le(d, e)"),
    ("only the first solid", CONTACT, "earlier(test(q, body, s, rank), scan(rest, body, q, 1n+rank))", "test(q, body, s, rank)"),
    ("reach is exclusive", PLAN, "Nat.is_le(dist(a, b), reach)", "Nat.is_lt(dist(a, b), reach)"),
    ("only one's own wall counts", PLAN, "Bool.or(is_wall(face_kind(lower)), is_wall(face_kind(upper)))", "is_wall(face_kind(lower))"),
    ("the upper door wins", PLAN, "    case True{}:\n      crossing.ordered(a, b)\n    case False{}:\n      crossing.ordered(b, a)", "    case True{}:\n      crossing.ordered(b, a)\n    case False{}:\n      crossing.ordered(a, b)"),
    ("portals left out", PLAN, "List.append(&2, Connection, steps(m, fs), jumps(js))", "steps(m, fs)"),
    ("shared edges allowed", PLAN, "Bool.and(floors_ok(fs), Bool.and(boundaries_ok(fs, bs), jumps_ok(fs, js)))", "Bool.and(floors_ok(fs), jumps_ok(fs, js))"),
    ("turn limit is exclusive", PLAN, "Nat.is_le(arc(h, req), max)", "Nat.is_lt(arc(h, req), max)"),
    ("no way round past north", PLAN, "Nat.min(gap(a, b), Nat.sub(32n, gap(a, b)))", "gap(a, b)"),
    ("first near exit wins", PLAN, "only.pick(h, all_same(t, h))", "Some{h}"),
    ("the wanted exit isn't preferred", PLAN, "choose.pick(exits, req, max, member(exits, req))", "choose.pick(exits, req, max, False{})"),
]


def stage(model=None, old=None, new=None):
    shutil.rmtree(SCRATCH, ignore_errors=True)
    for path in [CONTACT, PLAN, PLAN_ANSWERS, f"{PINNED}/contact.bend", f"{PINNED}/headings.bend"]:
        source = open(path).read()
        if path == model:
            assert source.count(old) == 1, old
            source = source.replace(old, new)
        os.makedirs(os.path.dirname(f"{SCRATCH}/{path}"), exist_ok=True)
        open(f"{SCRATCH}/{path}", "w").write(source)


def changed(model):
    counts = []
    for name, program in RUNS[model]:
        files = sorted(glob.glob(os.path.abspath(f"{QUESTIONS}/{name}/*")))
        run = subprocess.run(
            [os.environ["BEND"], program, *files], cwd=SCRATCH, text=True, capture_output=True,
        )
        got, want = run.stdout.splitlines(), open(f"{PINNED}/{name}.txt").read().splitlines()
        assert run.returncode == 0 and len(got) == len(want), run.stderr[-500:]
        counts.append(f"{sum(a != b for a, b in zip(got, want))} of {len(want)} {name}")
    return ", ".join(counts)


stage()
print("unchanged:", changed(CONTACT), "|", changed(PLAN))
for label, *change in CASES:
    stage(*change)
    print(f"{label}: {changed(change[0])}", flush=True)
