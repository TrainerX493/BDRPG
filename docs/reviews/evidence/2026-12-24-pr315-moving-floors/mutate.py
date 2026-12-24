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
    "M7 each floor moves alone": (S, "self.edits.push(Edit::MoveFloorElevations(\n                std::mem::take(&mut self.floor_moves),\n                self.level,\n            ));", "for id in std::mem::take(&mut self.floor_moves) {\n                self.edits.push(Edit::MoveFloorElevations(vec![id], self.level));\n            }"),
    "M8 a redrawn line keeps its old moves": (S, "        self.floor_moves.clear();\n", ""),
    "M9 a redrawn line keeps its old refusal": (S, "        self.ambiguous_replacement = None;\n", ""),
    "M10 an ambiguous cell is skipped": (L, "if let Some(cell) = stroke.ambiguous_replacement {", "if let Some(cell) = stroke.ambiguous_replacement.filter(|_| false) {"),
    "M11 the click test ignores ambiguity": (L, "stroke.ambiguous_replacement.is_none()\n                && ", ""),
    "M12 the click test ignores a taken side": (L, "&& self.map().dungeon().edited(edits).is_ok()", ""),
    "M13 moved floors take the brush's finish": (L, "if let Edit::Paint(id, _) = edits[index] {\n                    edits.push(Edit::SetSmoothUphill(id, true));\n                }", "match edits[index].clone() {\n                    Edit::Paint(id, _) => edits.push(Edit::SetSmoothUphill(id, true)),\n                    Edit::MoveFloorElevations(ids, _) => {\n                        for id in ids {\n                            edits.push(Edit::SetSmoothUphill(id, true));\n                        }\n                    }\n                    _ => {}\n                }"),
    "M14 a shared side leaves with either floor": (D, ".is_some_and(|neighbor| !moves.contains_key(&neighbor))", ".is_some_and(|_| false)"),
    "M15 sides stay behind": (D, "            self.boundaries.insert(target, boundary);\n        }\n        Ok(())", "            let _ = (target, boundary);\n        }\n        Ok(())"),
    "M16 a moved side replaces another": (D, "if self.boundaries.contains_key(&target) || !new_edges.insert(target) {", "if !new_edges.insert(target) {"),
    "M17 two moved sides share a place": (D, "if self.boundaries.contains_key(&target) || !new_edges.insert(target) {", "if self.boundaries.contains_key(&target) {"),
    "M18 a floor may be listed twice": (D, "if !seen.insert(id) {", "if !seen.insert(id) && false {"),
    "M19 a floor moves onto another": (D, "if self.at(to).is_some() || !destinations.insert(to) {", "if !destinations.insert(to) {"),
    "M20 two stacked floors move to one place": (D, "if self.at(to).is_some() || !destinations.insert(to) {", "if self.at(to).is_some() {"),
    "M21 the old place stays taken": (D, "        for (&id, &(old, to)) in &moves {\n            self.occupants.remove(&old);", "        for (&id, &(_, to)) in &moves {"),
    "M22 the hint ignores the typed height": (C, "level: brush,\n            };\n            match floor_paint_target", "level: session.elevation,\n            };\n            match floor_paint_target"),
    "M23 no hint for two floors": (C, "return Some(\"Multiple nearby Tile Spaces · Paint refused here\".into());", ""),
    "M24 every tool gets the hint": (C, "if session.tool == Tool::Floor {\n            // Classify", "if true {\n            // Classify"),
    "M25 a selected side is lost when it moves": (I, ".find_map(|(&edge, side)| (side.id == id).then_some(Self::Boundary(edge, id)))", ".find_map(|(&edge, side)| (side.id == id && false).then_some(Self::Boundary(edge, id)))"),
    "M26 the Inspector forgets where the side went": (C, "            *target = resolved;\n", "            let _ = (&target, resolved);\n"),
    "M27 the refusal gives no advice": (G, "; erase one first\"", "\""),
}
missed = False
for name, (path, old, new) in MUTATIONS.items():
    if sys.argv[1:] and name.split()[0] not in sys.argv[1:]:
        continue
    source = open(path).read()
    assert source.count(old) == 1, (name, source.count(old))
    command = ["cargo", "test", "--locked", "--offline"]
    command += ["--manifest-path", "desktop/Cargo.toml"] if path.startswith("desktop") else ["-p", "editor-model"]
    try:
        open(path, "w").write(source.replace(old, new))
        r = subprocess.run(command, capture_output=True, text=True)
        failed = sorted({l.split()[1] for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
        missed |= not failed
        print(name, "->", *(failed or ["NO FAILURE" if r.returncode == 0 else "BUILD ERROR " + r.stderr[-800:]]), sep="\n    ", flush=True)
    finally:
        open(path, "w").write(source)
sys.exit(missed)
