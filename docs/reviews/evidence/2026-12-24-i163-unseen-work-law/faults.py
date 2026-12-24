"""Break the saving code in one way at a time; the comparison with the Bend model must fail each time.

Run from the root of a disposable clone: faults.py [WORD-IN-A-NAME ...]
"""
import re, subprocess, sys

B, S, P = "src/storage/binding.rs", "src/storage.rs", "src/project.rs"
L = "crates/editor-model/src/lib.rs"
LOOK = "        check(path, directory, expected)?;"
FIRST = "SaveStep::Compare);\n" + LOOK
SECOND = "SaveStep::CompareAgain);\n" + LOOK
UNLOCK = "\n        let _ = directory.unlock();"
BUSY = """            SaveError::BeforeReplace(match err {
                TryLockError::Error(err) => err,
                TryLockError::WouldBlock => io::Error::new(
                    io::ErrorKind::WouldBlock,
                    "another program is saving in this folder",
                ),
            })
"""
COPY = "kept = Some(directory.join(preserve_unreadable(folder, old.bytes())?));"
OWN = """        match (
            fs::canonicalize(directory),
            fs::canonicalize(&self.directory),
        ) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }"""
FAULTS = {
    # As in the README's table of wrong ways of saving.
    "no lock": (B, "directory.try_lock().map_err(", "Ok::<(), TryLockError>(()).map_err("),
    "the lock is let go after the first look": (B, FIRST, FIRST + UNLOCK),
    "no second look": (B, SECOND, "SaveStep::CompareAgain);"),
    "any file will do": (B, "Some(old) => old.is_in(directory).unwrap_or(false)", "Some(_) => open_manifest(directory).is_ok()"),
    "the same bytes will do": (B, [
        ("if !same_file(&file, &self.manifest)? {", "if false {"),
        ("&& same_file(&self.manifest, &open_manifest(directory)?)?)", ")"),
    ]),
    "the same file will do, whatever it holds": (B, [
        ("file.read_exact(read)?;", "let _ = file.read(read)?;"),
        ("if read != expected {", "if false {"),
        ("file.read(&mut buffer[..1])? == 0\n", "true\n"),
    ]),
    "Yes counts for whatever is there by then": (P, "        match found {\n            Found::Nothing => in_folder(", "        let found = match found {\n            Found::Nothing => found,\n            _ => Found::look(directory)?,\n        };\n        match found {\n            Found::Nothing => in_folder("),
    "New replaces a project": (L, "project.save_as(directory, Found::Nothing);", "project.save_as(directory, Found::look(directory).unwrap_or(Found::Nothing));"),
    "a plain rename where nothing was": (B, ".publish(expected.is_none())", ".publish(false)"),
    "no copy": (P, COPY, "let _ = (old, folder, preserve_unreadable);"),
    "the copy is of what is there by then": (P, "old.bytes())?));", "&{ let _ = old; fs::read(folder.join(MANIFEST))? })?));"),
    "saved, and nothing written": (B, "let flags = if create {", "if !create {\n                return Ok(());\n            }\n            let flags = if create {"),
    "a refusal whenever there is a file to replace": (B, "        if unchanged {\n", "        if unchanged && expected.is_none() {\n"),
    # Others.
    "the lock is let go after the second look": (B, SECOND, SECOND + UNLOCK),
    "the lock is never let go": (B, "let _ = directory.unlock();", ""),
    "no first look": (B, FIRST, "SaveStep::Compare);"),
    "a refusal whenever it made the folder": (S, "        Ok(()) => {}\n        Err(err) if !fresh", "        Ok(()) => {\n            let _ = fs::remove_dir(directory);\n            return Err(SaveError::Changed);\n        }\n        Err(err) if !fresh"),
    "the file may be in another folder": (B, "if !same_file(directory, &self.directory)? {", "if false {"),
    "the path may lead elsewhere": (B, "} && open_directory(path)\n            .and_then(|now| same_file(directory, &now))\n            .unwrap_or(false);", "};"),
    "a new project doesn't look for one, and only its rename refuses": (B, "Ok(()) => Ok(false),", "Ok(()) => Ok(true),"),
    "the copy follows the folder's path": (P, "preserve_unreadable(folder,", "preserve_unreadable(directory,"),
    "the copy lacks a byte": (P, "old.bytes())?));", "&old.bytes()[1..])?));"),
    "the saved version isn't remembered": (B, "self.baseline = baseline;", "let _ = baseline;"),
    "the new file is left behind": (B, "if !self.published {", "if false {"),
    "Save writes the first name": (P, "binding.save(&self.owner, || self.encode())", """binding.save(&self.owner, || {
            let mut old = Self::from_manifest(serde_json::from_slice(&self.encode()?)?)?;
            old.maps.values_mut().for_each(|map| map.name = "Map 1".into());
            old.encode()
        })"""),
    "an older project is taken for an unreadable one": (P, "if version < PROJECT_VERSION =>\n            {", "if version < PROJECT_VERSION && false =>\n            {"),
    "an unreadable file is taken for a project": (P, "Err(problem) => Ok(Self::Unreadable(\n                baseline,\n                UnreadableManifest { path, problem },\n            )),", "Err(problem) => {\n                let _ = (path, problem);\n                Ok(Self::Project(baseline))\n            }"),
    "a busy folder is taken for a changed one": (B, BUSY, "            match err {\n                TryLockError::Error(err) => SaveError::BeforeReplace(err),\n                TryLockError::WouldBlock => SaveError::Changed,\n            }\n"),
    "a refused Save takes what is there now for its own, so the next Save replaces it": (B, "let (baseline, unsynced) = replace(&self.directory, Some(&self.baseline), |_| encode())?;", """let (baseline, unsynced) = match replace(&self.directory, Some(&self.baseline), |_| encode()) {
            Err(SaveError::Changed) => {
                let path = self.directory.join("project.json");
                if let Ok(now) = Baseline::read(&self.directory, || Ok((std::fs::File::open(&path)?, std::fs::read(&path)?))) {
                    self.baseline = now;
                }
                return Err(SaveError::Changed);
            }
            done => done?,
        };"""),
    "a Save that stops loses the changes": (L, "self.project.save_bound(&mut self.binding)?;", """self.project.save_bound(&mut self.binding).inspect_err(|_| {
            self.project.rename_map(self.map, "Map 1".into());
        })?;"""),
    "a Save As that stops or asks loses the changes": (L, "self.project.save_as(directory, found)?;", """self.project.save_as(directory, found).inspect_err(|_| {
            self.project.rename_map(self.map, "Map 1".into());
        })?;"""),
    "Save As stays with the old project": (L, "        self.binding = binding;\n", "        let _ = binding;\n"),
    "Save As doesn't know its own folder": (L, "(Ok(a), Ok(b)) => a == b,", "(Ok(a), Ok(b)) => a == b && false,"),
    "Save As knows its own folder only by name": (L, OWN, "        directory == self.directory"),
}
TEST = "cargo test --locked --offline -p editor-model --test unseen_work".split()

missed = []
for name, (path, *change) in FAULTS.items():
    if sys.argv[1:] and not any(word in name for word in sys.argv[1:]):
        continue
    source = broken = open(path).read()
    for old, new in change[0] if len(change) == 1 else [change]:
        assert broken.count(old) == 1, (name, broken.count(old))
        broken = broken.replace(old, new)
    try:
        open(path, "w").write(broken)
        r = subprocess.run(TEST, capture_output=True, text=True, timeout=900)
    finally:
        open(path, "w").write(source)
    caught = re.search(r"(\d+) of (\d+) histories end differently, such as\n(.*\n.*\n.*\n)", r.stdout)
    if not caught:
        missed.append(name)
        print(f"{name}: " + ("NOT CAUGHT" if "test result: ok" in r.stdout else "NO ANSWER " + (r.stderr + r.stdout)[-1500:]), flush=True)
        continue
    print(f"{name}: {caught[1]} of {caught[2]} end differently, such as\n    " + "\n    ".join(caught[3].splitlines()), flush=True)
print(f"all {len(FAULTS)} caught" if not (missed or sys.argv[1:]) else f"not caught: {missed}")
sys.exit(bool(missed))
