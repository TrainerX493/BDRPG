"""Break the change in one way at a time and check that a named test fails.

Usage: python3 mutate.py WORKTREE   (a clean disposable checkout; each change is undone)
"""
import re, subprocess, sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
FRONTS, GRADE, NAV = ("desktop/src/preview/scene/ramp_fronts.rs", "src/navigation/grade.rs", "src/navigation.rs")
MODEL = ["cargo", "test", "--locked", "--offline", "--test", "graded_floors"]
SCENE = ["cargo", "test", "--manifest-path", "desktop/Cargo.toml", "--locked", "--offline", "ramp_fronts"]
MUTATIONS = {
    "a door drops the step's front again": (NAV, MODEL, "            stepped_faces.push((from, to, side));", "            if travel == Travel::Walk { stepped_faces.push((from, to, side)); }"),
    "a blocked door drops it": (GRADE, MODEL, " || matches!(links[&key].travel, Travel::Door(_))", ""),
    "a blocked step at a ramp's end drops it": (GRADE, MODEL, "                beside_ramp\n", "                beside_ramp && false\n"),
    "a door facing an opening gets a front": (NAV, MODEL, ".all(|b| b.kind != BoundaryKind::Opening)", ".all(|b| b.kind != BoundaryKind::Opening || travel != Travel::Walk)"),
    "a door step ignores a second floor": (GRADE, MODEL, "                || !unique_on_face(dungeon, links, to, back)\n", ""),
    "a flank next to a second ramp is drawn twice": (FRONTS, SCENE, "                    if other < id {", "                    if false && other < id {"),
    "openings are closed": (FRONTS, SCENE, "== Some(BoundaryKind::Opening);", "== Some(BoundaryKind::Opening) && false;"),
    "an opening on the far face is missed": (FRONTS, SCENE, "                || open(beside, side.opposite())\n", ""),
    "a second floor on one side is ignored": (FRONTS, SCENE, "found.next().filter(|_| found.next().is_none())", "found.next()"),
    "crossing floors aren't split": (FRONTS, SCENE, "let cut = crossing.unwrap_or(to);", "let _ = crossing;\n        let cut = to;"),
    "the second half slopes the wrong way": (FRONTS, SCENE, "if half == 0 { -2. } else { 2. }", "-2."),
    "the front lands on the opposite edge": (FRONTS, SCENE, "matches!(side, Side::East | Side::South)));", "matches!(side, Side::West | Side::North)));"),
    "only lower floors are closed": (FRONTS, SCENE, "from >= to || rise.abs() < 1e-9", "from >= to || rise > -1e-9"),
    "the far side's second floor is ignored": (FRONTS, SCENE, "if only_neighbor(map, other, side.opposite()) != Some(id)", "if false"),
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
