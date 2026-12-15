#!/usr/bin/env python3
"""Apply one mutation, run its test command, record whether the named tests failed, revert."""
import json, subprocess, sys, os
REPO = os.environ.get("REPO", ".")
M = [
 ("M1", "desktop/src/compare.rs",
  "} => band(level.tenths() + height_tenths) == i32::from(active_band),",
  "} => band(level.tenths()) + band(height_tenths) == i32::from(active_band),",
  "desktop", "cargo test --bin bdrpg-editor compare::tests"),
 ("M2", "desktop/src/compare.rs",
  "            session.map_revision(settings.reference),\n            unsupported",
  "            session.revision(),\n            unsupported",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M3", "desktop/src/workspace.rs",
  "    if let Some(lost) = editor.canvas.comparisons.prune(project, active) {",
  "    if let Some(lost) = None::<bdrpg::project::MapId>.filter(|_| { let _ = (project, active); false }) {",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M4", "desktop/src/compare.rs",
  "                visible: true,\n                offset: Offset::default(),\n                band: Band::Follow,\n",
  "                visible: true,\n",
  "desktop", "cargo test --bin bdrpg-editor compare::tests"),
 ("M5", "src/navigation.rs",
  "        self.exterior_walls()\n            && self.boundaries().get(&cell.edge(side)).is_none()\n",
  "        self.exterior_walls()\n",
  ".", "cargo test --test traversal"),
 ("M6", "desktop/src/capture.rs",
  "                bdrpg::project::canonical_records(reference.dungeon()),\n            ))",
  "                bdrpg::project::canonical_records(session.map().dungeon()),\n            ))",
  "desktop", "cargo test --bin bdrpg-editor capture::"),
 ("M7", "crates/editor-model/src/lib.rs",
  "        self.revisions.get(&id).map_or(0, |r| r.current)",
  "        let _ = id;\n        self.revisions.get(&self.map_id()).map_or(0, |r| r.current)",
  ".", "cargo test -p editor-model --test session"),
 ("M8", "desktop/src/compare.rs",
  "if !ok(whole, 7) || !ok(fraction, 1) {",
  "if !ok(whole, 7) || !ok(fraction, 2) {",
  "desktop", "cargo test --bin bdrpg-editor compare::tests"),
]
only = sys.argv[1:]
results = []
for name, path, old, new, cwd, cmd in M:
    if only and name not in only: continue
    full = os.path.join(REPO, path)
    src = open(full).read()
    assert src.count(old) == 1, (name, src.count(old))
    open(full, "w").write(src.replace(old, new))
    try:
        env = dict(os.environ, CARGO_BUILD_JOBS="2")
        p = subprocess.run(cmd, shell=True, cwd=os.path.join(REPO, cwd), capture_output=True, text=True, env=env, timeout=3000)
        out = p.stdout + p.stderr
        failed = [l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.rstrip().endswith("FAILED")]
        summary = [l for l in out.splitlines() if l.startswith("test result") or l.startswith("error")]
        r = dict(mutation=name, file=path, command=f"(cd {cwd} && {cmd})", exit=p.returncode, failed_tests=failed, summary=summary[-3:])
    finally:
        open(full, "w").write(src)
    print(json.dumps(r), flush=True)
    results.append(r)
