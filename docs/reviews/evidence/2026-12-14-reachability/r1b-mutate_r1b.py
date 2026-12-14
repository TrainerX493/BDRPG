# R1b mutation runner: python3 -I mutate_r1b.py WORKTREE TARGET_DIR
import os, subprocess, sys
root, target = sys.argv[1], sys.argv[2]
path = os.path.join(root, "examples/reachability.rs")
orig = open(path).read()
M = [
 ("K1 return search seeded empty (Start not counted as returning)",
  "let mut returning = BTreeSet::from([start]);", "let mut returning = BTreeSet::new();"),
 ("K2 Unreachable computed against the returning set",
  ".filter(|id| !reachable.contains(id))", ".filter(|id| !returning.contains(id))"),
 ("K3 No way back rendered from the Unreachable list",
  '("No way back", &report.no_way_back),', '("No way back", &report.unreachable),'),
 ("K4 arrivals keyed by origin (edge reversed)",
  "arrivals.entry(to).or_default().insert(origin);", "arrivals.entry(origin).or_default().insert(to);"),
 ("K5 exits keyed by destination",
  "exits.entry(link.from).or_default().push(id);", "exits.entry(link.to).or_default().push(id);"),
 ("K6 depth-first instead of breadth-first exploration",
  "while let Some(origin) = queue.pop_front() {", "while let Some(origin) = queue.pop_back() {"),
]
env = dict(os.environ, CARGO_BUILD_JOBS="2", CARGO_TARGET_DIR=target)
try:
    for name, old, new in M:
        assert orig.count(old) == 1, name
        open(path, "w").write(orig.replace(old, new))
        res = []
        for t in ("reachability", "review88b_probe"):
            r = subprocess.run(["cargo", "test", "--release", "--locked", "--offline", "--test", t],
                               cwd=root, env=env, capture_output=True, text=True)
            out = r.stdout + r.stderr
            if "error[" in out:
                res.append(f"{t}: compile error"); continue
            failed = sorted({l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
            res.append(f"{t}: " + (", ".join(failed) if failed else "NOT CAUGHT"))
        print(name, "|", " | ".join(res), flush=True)
finally:
    open(path, "w").write(orig)
