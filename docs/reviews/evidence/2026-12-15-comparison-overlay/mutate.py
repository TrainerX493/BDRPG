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
  "                session.map_revision(settings.reference),\n                Some(filter),",
  "                session.revision(),\n                Some(filter),",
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
 # Reviewer R1's surviving mutations (CO-2), restated for the two-pass code, and CO-1.
 ("M9", "desktop/src/compare.rs",
  "let shift = vec2(settings.offset.x as f32, settings.offset.z as f32);",
  "let shift = vec2(settings.offset.z as f32, settings.offset.x as f32);",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M10", "desktop/src/compare.rs",
  "        self.view.to_screen(self.frame, p + self.shift)",
  "        self.view.to_screen(self.frame, p - self.shift)",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M11", "desktop/src/compare.rs",
  "            seen: visible.translate(-shift),",
  "            seen: visible.translate(shift),",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M12", "desktop/src/compare.rs",
  "            alpha: f32::from(settings.opacity.min(100)) / 100.,",
  "            alpha: 0.45,",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M13", "desktop/src/compare.rs",
  "(shown.unsupported.is_none() && settings.visible && settings.opacity > 0)",
  "(shown.unsupported.is_none() && settings.opacity > 0)",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M14", "desktop/src/compare.rs",
  "        if !settings.boundaries {\n            return;\n        }\n        for &(edge, line)",
  "        for &(edge, line)",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M15", "desktop/src/compare.rs",
  "        if !settings.floors || settings.outline_only {",
  "        if !settings.floors {",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M16", "desktop/src/compare.rs",
  "        if !settings.floors || settings.outline_only {",
  "        if settings.outline_only {",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M17", "desktop/src/compare.rs",
  "        if settings.floors {\n            for &(a, b) in &self.plan.outline {",
  "        if true {\n            for &(a, b) in &self.plan.outline {",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M18", "desktop/src/canvas.rs",
  "        for &(floor, _) in &self.plan.floors {\n            draw(&mut mesh, floor, active);\n        }\n",
  "",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare",
  [("        for &(floor, color) in &self.plan.ghosts {\n",
    "        for &(floor, _) in &self.plan.floors {\n            draw(&mut mesh, floor, active);\n        }\n        for &(floor, color) in &self.plan.ghosts {\n")]),
 # Review R2's surviving mutations (CO-11, CO-12), restated for the shared placement.
 ("M19", "desktop/src/compare.rs",
  "|p: Pos2| place.to_screen(p));\n        let ink",
  "|p: Pos2| view.to_screen(frame, p));\n        let ink",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M20", "desktop/src/compare.rs",
  "(place.alpha, place.seen, |p: Pos2| place.to_screen(p));\n        let ink",
  "(place.alpha, visible, |p: Pos2| place.to_screen(p));\n        let ink",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 # Both guards against drawing an earlier reference's plan under a map whose units differ.
 ("M21", "desktop/src/compare.rs",
  "        if unsupported.is_some() {\n            self.plan = Plan::default();\n        }\n",
  "",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare",
  [("(shown.unsupported.is_none() && settings.visible && settings.opacity > 0)",
    "(settings.visible && settings.opacity > 0)")]),
 ("M22", "desktop/src/workspace/compare.rs",
  "    let supported = unsupported.is_none();",
  "    let supported = { let _ = &unsupported; true };",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
 ("M23", "desktop/src/workspace/compare.rs",
  "    next.band = next.band.clamped();\n",
  "",
  "desktop", "cargo test --bin bdrpg-editor workspace::tests::compare"),
]
only = sys.argv[1:]
results = []
for name, path, old, new, cwd, cmd, *more in M:
    if only and name not in only: continue
    full = os.path.join(REPO, path)
    src = open(full).read()
    mutated = src
    for a, b in [(old, new)] + (more[0] if more else []):
        assert mutated.count(a) == 1, (name, mutated.count(a))
        mutated = mutated.replace(a, b)
    open(full, "w").write(mutated)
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
