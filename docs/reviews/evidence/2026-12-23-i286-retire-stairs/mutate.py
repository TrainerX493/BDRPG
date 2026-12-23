"""Break the new format and its saves one way at a time and check that a test notices.

Usage: python3 mutate.py WORKTREE   (a clean disposable checkout; each change is undone)
"""
import re, subprocess, sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
PROJECT, STORAGE, BINDING, RECORDS = "src/project.rs", "src/storage.rs", "src/storage/binding.rs", "src/records.rs"
CHANGED = "return Err(SaveError::Changed);"
MUTATIONS = [
    ("any project version opens", PROJECT, "if header.project_version != PROJECT_VERSION {", "if header.project_version > PROJECT_VERSION {", 0),
    ("Save As offers to replace an earlier project", PROJECT, "if version < PROJECT_VERSION => {\n            Err(", "if version < 1 => {\n            Err(", 0),
    ("Save As replaces an unreadable file", PROJECT, "Err(problem) => Ok(Some((bytes, problem))),", "Err(_) => Ok(None),", 0),
    ("a new project may use an existing folder", PROJECT, "if fs::symlink_metadata(directory).is_ok() {", "if false {", 0),
    ("a new folder isn't synced into its parent", STORAGE, "sync(parent(directory)).err()", "None", 0),
    ("a failed save leaves its new folder", STORAGE, "let _ = fs::remove_dir(directory);", "", 0),
    ("another project's binding is accepted", BINDING, "if !Arc::ptr_eq(&self.owner, owner) {", "if false && !Arc::ptr_eq(&self.owner, owner) {", 0),
    ("a changed file is replaced", BINDING, "if read != expected {", "if false && read != expected {", 0),
    ("a longer file is replaced", BINDING, "file.read(&mut buffer[..1])? == 0", "true", 0),
    ("a replaced file with the same bytes counts as ours", BINDING, "Ok((a.dev(), a.ino()) == (b.dev(), b.ino()))", "Ok(a.dev() == b.dev())", 0),
    ("the last look before the rename is skipped", BINDING, f"if !self.current(&dir).map_err(|_| SaveError::Changed)? {{\n                {CHANGED}", f"if false {{\n                {CHANGED}", 1),
    ("the folder isn't locked", BINDING, "libc::flock(dir.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB)", "0i32", 0),
    ("Save drops the file's permissions", BINDING, ".and_then(|meta| file.set_permissions(meta.permissions()))", ".and_then(|_| Ok(()))", 0),
    ("Save forgets the bytes it wrote", BINDING, "            self.bytes = bytes;\n            Ok(dir.sync_all().err())", "            Ok(dir.sync_all().err())", 0),
    ("the staged file stays behind", BINDING, "unsafe { libc::unlinkat(self.dir.as_raw_fd(), self.name.as_ptr(), 0) };", "", 0),
]


def test():
    done = subprocess.run(["cargo", "test", "--locked", "--offline", "--no-fail-fast", "-p", "bdrpg", "--lib", "--test", "binding",
                           "--test", "project"], cwd=root, capture_output=True, text=True)
    text = done.stdout + done.stderr
    if "test result:" not in text:
        sys.exit(f"the tests didn't run:\n{text[-3000:]}")
    return done.returncode, re.findall(r"^test (\S+)(?: - should panic)? \.\.\. FAILED", text, re.M)


code, failed = test()
print("unchanged:", "passes" if code == 0 else f"FAILS {failed}", flush=True)
caught = code == 0
for name, file, old, new, at in MUTATIONS:
    source = root / file
    original = source.read_text()
    parts = original.split(old)
    if len(parts) <= at + 1:
        sys.exit(f"{name}: the text to change isn't there")
    try:
        source.write_text(old.join(parts[:at + 1]) + new + old.join(parts[at + 1:]))
        code, failed = test()
    finally:
        source.write_text(original)
    caught &= code != 0
    print(f"{name}: {'caught by ' + ', '.join(failed) if code else 'NOT CAUGHT'}", flush=True)
sys.exit(not caught)
