"""Break the editor in one way at a time; the comparison with SM1's Bend model must fail each time.

    python3 -I faults.py BEND [WORD-IN-A-NAME ...]

Run it from the root of a disposable clone, with the pinned bend. For each fault it says how many of
the histories differ, twice: with the answers in histories.txt, and with new answers of the model to
what the broken editor itself did. The second shows that the model alone says no, and not only that
the editor did something else than when histories.txt was made. One fault stops the test before the
model is asked. At the end it gives `Session` one more function that can change it, in five ways and
places. The second test of that file must notice each.
"""
import os, pathlib, re, subprocess, sys

L, P, D, R, B = "crates/editor-model/src/lib.rs", "src/project.rs", "src/dungeon.rs", "src/records.rs", "src/storage/binding.rs"
MARK = "        self.maps_changed || !self.unsaved.is_empty()\n"
COMPARE = "        if self.saved.get(&self.map) == Some(dungeon) {\n"
COPIES = """            .iter()
            .map(|(&id, map)| (id, map.dungeon().clone()))
            .collect();
        self.unsaved.clear();"""
FORGETS = "        self.unsaved.clear();\n        self.maps_changed = false;\n"
UNDONE = "        revisions.current = revisions.undone.pop().expect(\"undo follows a commit\");\n        self.refresh();\n"
REDONE = "        revisions.current = revisions.redone.pop().expect(\"redo follows an undo\");\n        self.refresh();\n"
SAVE = "        let report = self.project.save_bound(&mut self.binding)?;\n        self.mark_saved();\n"
SAVE_AS = "        let (binding, report) = self.project.save_as(directory, found)?;\n"
MOVES = "        self.binding = binding;\n        self.directory = directory.into();\n"
OWN = "        if self.is_open_directory(directory) {\n            return self.save();\n"
OPENS = "        self.elevation = start_elevation(map.dungeon());\n        self.map = id;\n"
RECORDS = "                    records: map.dungeon.records(),\n"
EDITS = "        let map = self.maps.get_mut(&id).ok_or(MapEditError::UnknownMap(id))?;\n"
DELETES = "        self.maps_changed = true;\n        self.saved.remove(&id);\n        self.unsaved.remove(&id);\n"
LOOKS = """        check(path, directory, expected)?;
        #[cfg(any(test, feature = "save-step-test-hooks"))]
        super::steps::before(super::steps::SaveStep::Rename);
"""


def records(change):
    return P, RECORDS, "                    records: {\n                        let mut records = map.dungeon.records();\n                        " + change + "\n                        records\n                    },\n"


# name: (file, old text, new text)
FAULTS = {
    # The mark
    "only the open map's changes show": (L, MARK, "        self.maps_changed || self.unsaved.contains(&self.map)\n"),
    "new, renamed and deleted maps don't show": (L, MARK, "        !self.unsaved.is_empty()\n"),
    "two unsaved maps hide each other": (L, MARK, "        self.maps_changed || self.unsaved.len() % 2 == 1\n"),
    "a change never shows": (L, "            self.unsaved.insert(self.map);\n", ""),
    "a change shows until a save": (L, COMPARE, "        if self.saved.get(&self.map) == Some(dungeon) && !self.unsaved.contains(&self.map) {\n"),
    "used numbers aren't compared": (L, COMPARE, """        let bare = |map: &Dungeon| {
            let mut map = map.records();
            map.allocations = Default::default();
            map
        };
        if self.saved.get(&self.map).map(bare) == Some(bare(dungeon)) {
"""),
    "only floors are compared": (L, COMPARE, "        if self.saved.get(&self.map).is_some_and(|saved| saved.floors() == dungeon.floors()) {\n"),
    "Steps and Ramps aren't compared": (L, COMPARE, """        let bare = |map: &Dungeon| {
            let mut map = map.records();
            map.finishes.clear();
            map
        };
        if self.saved.get(&self.map).map(bare) == Some(bare(dungeon)) {
"""),
    "the wall height isn't compared": (L, COMPARE, """        let bare = |map: &Dungeon| {
            let mut map = map.records();
            map.dimensions.wall_height_mm = 0;
            map
        };
        if self.saved.get(&self.map).map(bare) == Some(bare(dungeon)) {
"""),
    "Undo doesn't compare": (L, UNDONE, UNDONE.replace("self.refresh()", "self.compiled = self.map().dungeon().compile()")),
    "Redo doesn't compare": (L, REDONE, REDONE.replace("self.refresh()", "self.compiled = self.map().dungeon().compile()")),
    "opening a map forgets the others' changes": (L, OPENS, OPENS + "        self.unsaved.clear();\n"),
    "a new map isn't noted": (L, "        self.maps_changed = true;\n        Ok(id)\n", "        Ok(id)\n"),
    "a new name isn't noted": (L, "        self.project.rename_map(id, name.into());\n        self.maps_changed = true;\n", "        self.project.rename_map(id, name.into());\n"),
    "a new name marks the map as changed instead": (L, "        self.project.rename_map(id, name.into());\n        self.maps_changed = true;\n", "        self.project.rename_map(id, name.into());\n        self.unsaved.insert(id);\n"),
    "the same name again counts as a new one": (L, ".is_none_or(|map| map.name == name)", ".is_none()"),
    "a deleted map isn't noted": (L, DELETES, DELETES.split("\n", 1)[1]),
    "deleting a map forgets every change": (L, DELETES, "        self.saved.remove(&id);\n        self.unsaved.clear();\n"),
    "a project opens with the mark": (L, "            maps_changed: false,\n", "            maps_changed: true,\n"),
    # What a save does to it
    "a save that fails takes the mark away": (L, SAVE, "        let report = self.project.save_bound(&mut self.binding);\n        self.mark_saved();\n        let report = report?;\n"),
    "a Save As that fails takes the mark away": (L, SAVE_AS, "        let saved = self.project.save_as(directory, found);\n        self.mark_saved();\n        let (binding, report) = saved?;\n"),
    "a save leaves the mark": (L, FORGETS, ""),
    "a save forgets the changes, but not a new name": (L, FORGETS, "        self.unsaved.clear();\n"),
    "a save doesn't renew the copies": (L, "        self.saved = self\n            .project\n            .maps()\n" + COPIES, "        self.unsaved.clear();"),
    "a save renews only the open map's copy": (L, COPIES, COPIES.replace(".iter()", ".iter()\n            .filter(|(&id, _)| id == self.map || !self.saved.contains_key(&id))").replace("            .collect();", "            .chain(self.saved.iter().filter(|(&id, _)| id != self.map).map(|(&id, map)| (id, map.clone())))\n            .collect();")),
    # The project's folder
    "after Save As, Save still writes the old file": (L, MOVES, "        let _ = binding;\n        self.directory = directory.into();\n"),
    "after Save As, the editor names the old folder": (L, MOVES, "        self.binding = binding;\n"),
    "a Save As that fails still moves the project": (L, SAVE_AS, "        let saved = self.project.save_as(directory, found);\n        self.directory = directory.into();\n        let (binding, report) = saved?;\n"),
    "Save As without changes writes nothing": (L, SAVE_AS, "        if !self.unsaved() {\n            self.directory = directory.into();\n            return Ok(SaveReport { kept: None, unsynced: None });\n        }\n" + SAVE_AS),
    "Save As to the project's own folder only takes the mark away": (L, OWN, "        if self.is_open_directory(directory) {\n            self.mark_saved();\n            return Ok(SaveReport { kept: None, unsynced: None });\n"),
    # The project
    "an edit also changes the first map": (P, EDITS, """        if let Some((&first, map)) = self.maps.iter_mut().next() {
            if let Some(edited) = map.dungeon.edited(edits).ok().filter(|_| first != id) {
                map.dungeon = edited;
            }
        }
""" + EDITS),
    "Undo gives used numbers back": (D, "        snapshot.allocations = snapshot.allocations.union(self.allocations);\n", ""),
    "a deleted map stays in the project": (P, "        self.maps.remove(&id)\n", """        let map = self.maps.get_mut(&id)?;
        map.history = UndoLog::default();
        Some(ProjectMap {
            name: map.name.clone(),
            dungeon: map.dungeon.clone(),
            history: UndoLog::default(),
            metadata: map.metadata.clone(),
        })
"""),
    # The file
    "the file has the old names of unchanged maps": (P, "                    name: map.name.clone(),\n", "                    name: if map.can_undo() { map.name.clone() } else { \"Map 1\".into() },\n"),
    "the file has only maps that were changed, and the first": (P, "                .maps\n                .iter()\n                .map(", "                .maps\n                .iter()\n                .filter(|(id, map)| map.can_undo() || self.maps.keys().next() == Some(id))\n                .map("),
    "the file has the last map's number as the highest": (P, "            last_map_id: self.last_map_id,\n            maps: self", "            last_map_id: self.maps.keys().last().map_or(0, |id| id.0),\n            maps: self"),
    "the file has only the numbers on the map as used": records("records.allocations = Default::default();"),
    "the file has no portals": records("records.transitions.clear();"),
    "the file has no Custom Surfaces and anchors": records("records.layout.surfaces.clear();\n                        records.layout.anchors.clear();"),
    "the file has no Steps and Ramps": records("records.finishes.clear();"),
    "the file has no Start": records("records.start = None;"),
    "the file has the default sizes": records("records.dimensions = Default::default();"),
    "the file has no metadata of the maps": (P, "                    metadata: map.metadata.clone(),\n                })\n                .collect(),\n", "                    metadata: Metadata::default(),\n                })\n                .collect(),\n"),
    "reading forgets the used numbers": (R, "        map.allocations = records.allocations;\n", ""),
    "the rename in a save isn't checked": (B, """            .publish(expected.is_none())
            .map_err(|err| match err.kind() {
                io::ErrorKind::AlreadyExists => SaveError::Changed,
                _ => SaveError::BeforeReplace(err),
            })?;
""", "            .publish(expected.is_none())\n            .unwrap_or(());\n"),
    "a save that sees the other program's file late replaces it, and then stops": (B, LOOKS, LOOKS.replace("check(path, directory, expected)?;", """if let Err(err) = check(path, directory, expected) {
            let _ = staging.publish(expected.is_none());
            return Err(err);
        }""")),
    "a save writes what it wrote before": (B, "        let (baseline, unsynced) = replace(&self.directory, Some(&self.baseline), |_| encode())?;\n",
        "        let old = self.baseline.bytes().to_vec();\n        let (baseline, unsynced) = replace(&self.directory, Some(&self.baseline), |_| encode().map(|_| old))?;\n"),
}
NEW = "\nimpl Session {\n    pub fn anew(&mut self) {}\n}\n"
# what: (file, what to add at its end)
WAYS = {
    "a new function": (L, NEW),
    "a new const function": (L, NEW.replace("pub fn", "pub const fn")),
    "one in another file": ("crates/editor-model/src/anew.rs", NEW),
    "one in a new folder": ("crates/editor-model/src/anew/mod.rs", NEW),
    "one under another name of Session": ("crates/editor-model/src/fill.rs", NEW.replace("Session", "crate::Session")),
}
# What the test says when the broken editor's own histories are asked about anew.
DIFFER = r"\d+ of 80 histories differ, such as .*: the editor has .*, and the model says "
OTHER = {"a save that sees the other program's file late replaces it, and then stops": "the save stopped, but replaced the file"}
TEST = "cargo test --locked --offline -p editor-model --test saved_mark".split()
PACKAGE = pathlib.Path("verification/saved-mark-163")
TMP = pathlib.Path("target/tmp")


def run(*more, **env):
    r = subprocess.run([*TEST, "--", *more], capture_output=True, text=True, timeout=900, env={**os.environ, **env})
    return r.returncode, r.stdout + r.stderr


def says(out):
    """How many histories differ, and the first."""
    differ = re.search(r"(\d+ of \d+) histories differ, such as\n(.*)", out)
    if differ:
        return f"{differ[1]} histories differ, such as {differ[2]}"
    stops = re.search(r"panicked at (.*):\d+:\n(.*)", out)
    return f"it stops at {stops[1]}: {stops[2]}" if stops else None


def main():
    bend = pathlib.Path(sys.argv[1]).resolve()
    words = sys.argv[2:]
    missed = []
    for name, (path, old, new) in FAULTS.items():
        if words and not any(word in name for word in words):
            continue
        source = pathlib.Path(path).read_text()
        assert source.count(old) == 1, (name, source.count(old))
        try:
            pathlib.Path(path).write_text(source.replace(old, new))
            code, out = run("the_mark")
            pinned = says(out) if code else None
            if pinned is None:
                missed.append(name)
                print(f"{name}: " + (f"NO ANSWER\n{out[-2500:]}" if code else "NOT CAUGHT"), flush=True)
                continue
            code, out = run("--ignored")
            own = says(out)
            if code == 0:
                histories = (TMP / "saved-mark.txt").read_text().splitlines(keepends=True)
                answers = ""
                for at in range(0, len(histories), 20):
                    (TMP / "part.txt").write_text("".join(histories[at:at + 20]))
                    answers += subprocess.run([bend, PACKAGE / "answers.bend", TMP / "part.txt"], check=True, capture_output=True, text=True).stdout
                (TMP / "own.txt").write_text(answers)
                own = says(run("the_mark", SAVED_MARK_ANSWERS=str((TMP / "own.txt").resolve()))[1])
        finally:
            pathlib.Path(path).write_text(source)
        if not re.search(OTHER.get(name, DIFFER), own or ""):
            missed.append(name)
        print(f"{name}\n    histories.txt: {pinned}\n    asked anew:    {own or 'NOTHING DIFFERS'}", flush=True)
    count = sum(not words or any(word in name for word in words) for name in FAULTS)
    print(f"{count - len(missed)} of {count} caught" + (f", not: {missed}" if missed else ""))
    for what, (path, new) in WAYS.items() if not words else ():
        path = pathlib.Path(path)
        source = path.read_text() if path.exists() else None
        path.parent.mkdir(exist_ok=True)
        try:
            path.write_text((source or "") + new)
            code, out = run("the_histories_use")
        finally:
            path.write_text(source) if source else path.unlink()
        print(f"{what}: {says(out) if code else 'NOT NOTICED'}", flush=True)
        missed += [what] * (code == 0)
    sys.exit(bool(missed))


main()
