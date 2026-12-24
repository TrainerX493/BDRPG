"""Each change must fail a named test. Run from the root of a disposable worktree: mutate.py [M2 ...]"""
import subprocess, sys
S, L, D = "crates/editor-model/src/stroke.rs", "crates/editor-model/src/lib.rs", "src/dungeon.rs"
C, I, G = "desktop/src/canvas.rs", "desktop/src/inspect.rs", "desktop/src/diagnoses.rs"
MUTATIONS = {
    "M1 an exact floor no longer wins": (S, "if map.at(cell).is_some() {", "if false {"),
    "M2 the range ends at 0.69": (S, "floors_within_ticks(cell, DEFAULT_ORDINARY_STEP_TICKS)", "floors_within_ticks(cell, DEFAULT_ORDINARY_STEP_TICKS - 1)"),
    "M3 the range ends at 0.71": (S, "floors_within_ticks(cell, DEFAULT_ORDINARY_STEP_TICKS)", "floors_within_ticks(cell, DEFAULT_ORDINARY_STEP_TICKS + 1)"),
    "M4 the first of two floors moves": (S, "(Some(_), Some(_)) => FloorPaintTarget::Ambiguous", "(Some((_, id)), Some(_)) => FloorPaintTarget::Replace(id)"),
    "M5 floors outside the editable range move": (S, ".filter(|(other, _)| editable_elevation(other.level))", ".filter(|_| true)"),
    "M6 paint stacks as it did before": (S, "(Some((_, id)), None) => FloorPaintTarget::Replace(id)", "(Some(_), None) => FloorPaintTarget::New"),
    "M8 a redrawn line keeps its old moves": (S, "        self.floor_moves.clear();\n", ""),
    "M9 a redrawn line keeps its old refusal": (S, "        self.ambiguous_replacement = None;\n", ""),
    "M10 an ambiguous cell is skipped": (L, "if let Some(cell) = stroke.ambiguous_replacement {\n            let error", "if let Some(cell) = stroke.ambiguous_replacement.filter(|_| false) {\n            let error"),
    "M11 the click test ignores ambiguity": (L, "if let Some(cell) = stroke.ambiguous_replacement {\n            return", "if let Some(cell) = stroke.ambiguous_replacement.filter(|_| false) {\n            return"),
    "M12 the click test ignores a taken side": (L, "self.map().dungeon().edited(edits).err()", "self.map().dungeon().edited(edits).err().filter(|_| false)"),
    "M13 moved floors take the brush's finish": (L, "if let Edit::Paint(id, _) = edits[index] {\n                    edits.push(Edit::SetSmoothUphill(id, true));\n                }", "match edits[index].clone() {\n                    Edit::Paint(id, _) => edits.push(Edit::SetSmoothUphill(id, true)),\n                    Edit::MoveFloorElevations(ids, _) => {\n                        for id in ids {\n                            edits.push(Edit::SetSmoothUphill(id, true));\n                        }\n                    }\n                    _ => {}\n                }"),
    "M14 a shared side leaves with either floor": (D, ".is_some_and(|neighbor| !moves.contains_key(&neighbor))", ".is_some_and(|_| false)"),
    "M15 sides stay behind": (D, "            self.boundaries.insert(target, boundary);\n        }\n        Ok(())", "            let _ = (target, boundary);\n        }\n        Ok(())"),
    "M16 a moved side replaces another": (D, "if self.boundaries.contains_key(&target) || !new_edges.insert(target) {", "if !new_edges.insert(target) {"),
    "M17 two moved sides share a place": (D, "if self.boundaries.contains_key(&target) || !new_edges.insert(target) {", "if self.boundaries.contains_key(&target) || (!new_edges.insert(target) && false) {"),
    "M18 a floor may be listed twice": (D, "if !seen.insert(id) {", "if !seen.insert(id) && false {"),
    "M19 a floor moves onto another": (D, "if self.at(to).is_some() || !destinations.insert(to) {", "if !destinations.insert(to) {"),
    "M20 two stacked floors move to one place": (D, "if self.at(to).is_some() || !destinations.insert(to) {", "if self.at(to).is_some() || (!destinations.insert(to) && false) {"),
    "M21 the old place stays taken": (D, "        for (&id, &(old, to)) in &moves {\n            self.occupants.remove(&old);", "        for (&id, &(_, to)) in &moves {"),
    "M22 the hint ignores the typed height": (C, "level: brush,\n            };\n            let target = floor_paint_target", "level: session.elevation,\n            };\n            let target = floor_paint_target"),
    "M23 no heights in the hint": (C, "if target == Some(FloorPaintTarget::Ambiguous) {", "if false {"),
    "M24 every tool gets the hint": (C, "if session.tool == Tool::Floor {\n            // Same", "if true {\n            // Same"),
    "M25 a selected side is lost when it moves": (I, ".find_map(|(&edge, side)| (side.id == id).then_some(Self::Boundary(edge, id)))", ".find_map(|(&edge, side)| (side.id == id && false).then_some(Self::Boundary(edge, id)))"),
    "M27 the refusal gives no advice": (G, "; erase one in ({}, {})\"", " ({}, {})\""),
    "M28 the hint promises a refused click": (C, "if let Some(error) = session.refusal_at(point, brush) {", "if let Some(error) = session.refusal_at(point, brush).filter(|_| false) {"),
    "M29 a drag gives no warning": (C, "Some(_) => session.stroke_refusal().map(refused),", "Some(_) => None,"),
    "M30 a rectangle gives no warning": (S, "self.cell_rectangle().filter(|_| self.tool == Tool::Floor)?", "self.cell_rectangle().filter(|_| false)?"),
    "M31 a refused move names no floor": (L, "if ids.len() == 1 && map", "if ids.len() == 9 && map"),
}
# The desktop tests of this change; the whole suite takes two minutes for each mutation.
DESKTOP_TESTS = ["paint_hover", "same_band_hover", "could_move_two_floors", "remembered_boundary"]
missed = False
for name, (path, old, new) in MUTATIONS.items():
    if sys.argv[1:] and name.split()[0] not in sys.argv[1:]:
        continue
    source = open(path).read()
    assert source.count(old) == 1, (name, source.count(old))
    command = ["cargo", "test", "--locked", "--offline"]
    command += ["--manifest-path", "desktop/Cargo.toml", "--", *DESKTOP_TESTS] if path.startswith("desktop") else ["-p", "editor-model"]
    try:
        open(path, "w").write(source.replace(old, new))
        r = subprocess.run(command, capture_output=True, text=True)
        failed = sorted({l.split()[1] for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
        missed |= not failed
        print(name, "->", *(failed or ["NO FAILURE" if r.returncode == 0 else "BUILD ERROR " + r.stderr[-800:]]), sep="\n    ", flush=True)
    finally:
        open(path, "w").write(source)
sys.exit(missed)
