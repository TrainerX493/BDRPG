import subprocess, sys, os
root = sys.argv[1]
path = os.path.join(root, "examples/reachability.rs")
orig = open(path).read()
M = [
 ("M1 links followed both ways (direction ignored)",
  "arrivals.entry(to).or_default().insert(origin);",
  "arrivals.entry(to).or_default().insert(origin);\n            arrivals.entry(origin).or_default().insert(to);"),
 ("M2 traversal verdict ignored (any link with the right origin counts)",
  "if player.try_follow(id, |_| true).is_err() {\n                continue;\n            }\n            let to = player.current();",
  "let _ = player.try_follow(id, |_| true);\n            let to = map.links()[&id].to;"),
 ("M3 return search walks forward moves instead of backward",
  "for &from in arrivals.get(&to).into_iter().flatten() {",
  "for &from in arrivals.iter().filter(|(_, o)| o.contains(&to)).map(|(t, _)| t) {"),
 ("M4 unreachable left empty",
  ".filter(|id| !reachable.contains(id))",
  ".filter(|_| false)"),
 ("M5 every reachable space counted as returning",
  "no_way_back: reachable.difference(&returning).copied().collect(),",
  "no_way_back: BTreeSet::new(),"),
 ("M6 obstruction note dropped",
  'write!(line, ", obstructed by {cause:?}").unwrap();',
  "let _ = cause;"),
 ("M7 only direct exits from Start explored",
  "queue.push_back(to);\n            }\n        }\n    }",
  "if origin == start { queue.push_back(to); }\n            }\n        }\n    }"),
]
env = dict(os.environ, CARGO_BUILD_JOBS="2", CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", os.path.expanduser("~/.cache/bdrpg/probe-reach-target")))
for name, old, new in M:
    assert orig.count(old) == 1, name
    open(path, "w").write(orig.replace(old, new))
    r = subprocess.run(["cargo","test","--locked","--offline","--test","reachability"], cwd=root, env=env, capture_output=True, text=True)
    out = r.stdout + r.stderr
    failed = sorted({l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
    compiled = "error[" not in out
    print(f"{name}: {'compile error' if not compiled else ('caught by ' + ', '.join(failed) if failed else 'NOT CAUGHT')}")
open(path, "w").write(orig)
