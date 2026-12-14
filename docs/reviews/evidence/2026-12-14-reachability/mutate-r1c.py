# Mutations for the R1c fix (one link back per space). Run in a disposable worktree whose
# tests/ also holds the two reviewer probes, copied as tests/probe_review88.rs
# (r1-probe_review88.rs) and tests/review88b_probe.rs (r1b-review88b_probe.rs):
#   python3 -I mutate-r1c.py WORKTREE [ID ...]
# It builds in $CARGO_TARGET_DIR when that is set. N3 is the R1 reviewer's mutant, rewritten
# for the new code; Q1-Q3 break the route rebuilt from the links back.
import os, subprocess, sys

root = sys.argv[1]
path = os.path.join(root, "examples/reachability.rs")
orig = open(path).read()
M = [
    ("N3 only first-arrival (tree) moves kept for the return search",
     "            arrivals.entry(to).or_default().insert(origin);\n            if let Entry::Vacant(slot) = parents.entry(to) {",
     "            if let Entry::Vacant(slot) = parents.entry(to) {\n                arrivals.entry(to).or_default().insert(origin);"),
    ("Q1 rebuilt route not reversed",
     "    route.reverse();\n", ""),
    ("Q2 rebuilt route drops its last link",
     "    route.reverse();\n", "    route.reverse();\n    route.pop();\n"),
    ("Q3 every space recorded as reached straight from Start",
     "slot.insert(Some((origin, id)));", "slot.insert(Some((start, id)));"),
]
env = dict(os.environ, CARGO_BUILD_JOBS="2")
selected = sys.argv[2:]
tests = ["--test", "reachability", "--test", "probe_review88", "--test", "review88b_probe"]
for name, old, new in M:
    if selected and name.split()[0] not in selected:
        continue
    assert orig.count(old) == 1, name
    open(path, "w").write(orig.replace(old, new))
    r = subprocess.run(["cargo", "test", "--no-fail-fast", "--release", "--locked", "--offline", *tests],
                       cwd=root, env=env, capture_output=True, text=True)
    out = r.stdout + r.stderr
    failed = sorted({l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
    if "error[" in out:
        verdict = "compile error"
    elif failed:
        verdict = "caught by " + ", ".join(failed)
    elif r.returncode != 0:
        verdict = "caught (test binary failed)"
    else:
        verdict = "NOT CAUGHT"
    print(f"{name}: {verdict}", flush=True)
open(path, "w").write(orig)
