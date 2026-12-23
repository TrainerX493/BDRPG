"""Each change must fail a named test. Run from desktop/ in a disposable worktree: mutate.py [M2 ...]"""
import subprocess, sys
D, I, N, G, C = ("src/workspace/diagnostics.rs", "src/inspect.rs", "src/workspace/inventory.rs",
                 "src/diagnoses.rs", "src/canvas.rs")
MUTATIONS = {
    "M1 the surface is not a related object": (G, "                self.relate(Target::CustomSurface(id));\n", ""),
    "M2 a missing surface frames the diagnosed problem": (D, "        Some(target @ Target::CustomSurface(_)) => target.bounds(map),\n", ""),
    "M3 plain Inspect always frames": (D, "            target,\n            frame: false,", "            target,\n            frame: true,"),
    "M4 Inspect and frame leaves a visible view alone": (D, "Action::Frame | Action::Related { frame: true, .. }", "Action::Frame"),
    "M5 floors get the framing choice too": (D, "matches!(target, Target::CustomSurface(_)).then(||", "true.then(||"),
    "M6 offscreen surfaces are not brought into view": (D, "(offscreen || matches!", "(false && offscreen || matches!"),
    "M7 bounds ignore the map's subdivisions": (I, "f64::from(layout.subdivisions())", "4f64"),
    "M8 bounds snap to whole cells": (I, "(x as f64 / subdivisions) as f32", "(x as f64 / subdivisions).floor() as f32"),
    "M9 the surface shows another elevation": (I, "                    surface.level,\n                    Rect::from_min_max(point", "                    bdrpg::spatial::Elevation::from_level(0),\n                    Rect::from_min_max(point"),
    "M10 the Inspector names it a Tile Space": (N, 'format!("Custom surface #{}", id.0)', 'format!("Tile Space #{}", id.0)'),
    "M11 Find says the surface is a hidden row": (N, "let status = if matches!(target, Target::CustomSurface(_)) {", "let status = if false {"),
    "M12 the Inspector swaps x and z in the subgrid bounds": (N, '"Subgrid ({x}, {z}) to ({u}, {v}) · {} per cell\\n{}"', '"Subgrid ({z}, {x}) to ({u}, {v}) · {} per cell\\n{}"'),
    "M13 the map shows no outline": (C, "            if let Some(bounds) = target.bounds(map) {\n                painter.rect_stroke(", "            if let Some(bounds) = target.bounds(map).filter(|_| false) {\n                painter.rect_stroke("),
    "M14 the blocked path decides whether to move the view": (D, "    let offscreen = drawn.is_some_and(|(frame, view)| {\n", "    let offscreen = drawn.is_some_and(|(frame, view)| {\n        let bounds = self::bounds(row, map).unwrap_or(bounds);\n"),
    "M15 only the near corner counts as in view": (D, "\n            || !frame.contains(view.to_screen(frame, bounds.max))", ""),
    "M16 only the far corner counts as in view": (D, "!frame.contains(view.to_screen(frame, bounds.min))\n            || ", ""),
}
missed = False
for name, (path, old, new) in MUTATIONS.items():
    if sys.argv[1:] and name.split()[0] not in sys.argv[1:]:
        continue
    source = open(path).read()
    assert source.count(old) == 1, (name, source.count(old))
    try:
        open(path, "w").write(source.replace(old, new))
        r = subprocess.run(["cargo", "test", "--locked", "--offline", "--", "custom", "diagnoses", "diagnostics", "inspect"], capture_output=True, text=True)
        failed = sorted({l.strip() for l in r.stdout.splitlines() if l.startswith("    ") and "::" in l and " " not in l.strip()})
        missed |= not failed
        print(name, "->", *(failed or ["NO FAILURE" if r.returncode == 0 else "BUILD ERROR " + r.stderr[-800:]]), sep="\n    ", flush=True)
    finally:
        open(path, "w").write(source)
sys.exit(missed)
