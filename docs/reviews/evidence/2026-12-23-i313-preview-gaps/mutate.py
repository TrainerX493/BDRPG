"""Break the change in one way at a time and check that a named test fails.

Usage: python3 mutate.py WORKTREE   (a clean disposable checkout; each change is undone)
"""
import re, subprocess, sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
FRONTS, DUNGEON, GRADE, NAV = ("desktop/src/preview/scene/ramp_fronts.rs", "src/dungeon.rs", "src/navigation/grade.rs", "src/navigation.rs")
MODEL = ["cargo", "test", "--locked", "--offline", "--test", "graded_floors"]
SCENE = ["cargo", "test", "--manifest-path", "desktop/Cargo.toml", "--locked", "--offline", "ramp_fronts"]
MUTATIONS = {
    "a wall drops the step's front": (NAV, MODEL, "if next.level > cell.level && self", "if boundary.into_iter().chain(self.boundaries().get(&next.edge(side.opposite()))).all(|b| b.kind != BoundaryKind::Wall) && next.level > cell.level && self"),
    "an opening drops it": (NAV, MODEL, "if next.level > cell.level && self", "if boundary.into_iter().chain(self.boundaries().get(&next.edge(side.opposite()))).all(|b| b.kind != BoundaryKind::Opening) && next.level > cell.level && self"),
    "a door drops it": (NAV, MODEL, "if next.level > cell.level && self", "if boundary.into_iter().chain(self.boundaries().get(&next.edge(side.opposite()))).all(|b| b.kind != BoundaryKind::Door) && next.level > cell.level && self"),
    "nearer floors don't count for steps": (NAV, MODEL, " && self.closes_gap(cell, next, ordinary_step_mm)", ""),
    "a balcony drops the front": (DUNGEON, MODEL, "cell == own || cell.level >= top", "cell == own"),
    "a floor level with the higher one counts": (DUNGEON, MODEL, "cell.level >= top", "cell.level > top"),
    "only the lower floor's column counts": (DUNGEON, MODEL, "[(a, b), (b, a)]", "[(a, b)]"),
    "only the higher floor's column counts": (DUNGEON, MODEL, "[(a, b), (b, a)]", "[(b, a)]"),
    "nearer floors don't count beside ramps": (NAV, SCENE, "                && self.closes_gap(near, far, ordinary_step_mm)", ""),
    "a marked stair's face gets a front": (GRADE, MODEL, "                || legacy_faces.contains(&(from, ascent.heading().index()))\n                || legacy_faces.contains(&(to, back.heading().index()))\n", ""),
    "a ramp gets a step's front": (GRADE, MODEL, "ramps.get(&from).is_some_and(|ramp| ramp.to == to)", "ramps.get(&from).is_some_and(|ramp| ramp.to == to && false)"),
    "a flank next to a second ramp is drawn twice": (FRONTS, SCENE, "                    if other < id {", "                    if false && other < id {"),
    "crossing floors aren't split": (FRONTS, SCENE, "let cut = crossing.unwrap_or(to);", "let _ = crossing;\n        let cut = to;"),
    "the second half slopes the wrong way": (FRONTS, SCENE, "if half == 0 { -2. } else { 2. }", "-2."),
    "the front lands on the opposite edge": (FRONTS, SCENE, "matches!(side, Side::East | Side::South)));", "matches!(side, Side::West | Side::North)));"),
    "only lower floors are closed": (FRONTS, SCENE, "from >= to || rise.abs() < 1e-9", "from >= to || rise > -1e-9"),
    "a crossing ramp counts as parallel": (FRONTS, SCENE, "Some(&(other_axis, rises)) if other_axis == axis => {", "Some(&(_, rises)) => {"),
    "the slope assumes 2 m cells": (FRONTS, SCENE, "{ 2. } / size", "{ 2. } / 2."),
    "faces are boxes": ("desktop/src/preview/scene.rs", SCENE, "Material::Other(RISER), Some(profile)", "Material::Other(RISER), Some(profile).filter(|_| false)"),
    "faces are wall gray": ("desktop/src/preview/scene.rs", SCENE, "frame.project(block, Material::Other(RISER)", "frame.project(block, Material::Other(EXTERIOR)"),
    "nothing is drawn": ("desktop/src/preview/scene.rs", SCENE, "    ramp_fronts::draw(", "    #[cfg(any())]\n    ramp_fronts::draw("),
}


def test(command):
    done = subprocess.run(command, cwd=root, capture_output=True, text=True)
    text = done.stdout + done.stderr
    if "test result:" not in text:
        sys.exit(f"the tests didn't run:\n{text[-3000:]}")
    return done.returncode, sorted(set(re.findall(r"^test (\S+) \.\.\. FAILED", text, re.M)))


caught = True
for command in (MODEL, SCENE):
    code, failed = test(command)
    print("unchanged:", "passes" if code == 0 else f"FAILS {failed}", flush=True)
    caught &= code == 0
for name, (path, command, old, new) in MUTATIONS.items():
    source = root / path
    original = source.read_text()
    if original.count(old) != 1:
        sys.exit(f"{name}: the text to change isn't there exactly once")
    try:
        source.write_text(original.replace(old, new))
        code, failed = test(command)
    finally:
        source.write_text(original)
    caught &= code != 0
    print(f"{name}: {'caught by ' + ', '.join(failed) if code else 'NOT CAUGHT'}", flush=True)
sys.exit(not caught)
