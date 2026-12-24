"""mutate.py WORKTREE: break the save message in one way at a time and run the save tests."""
import subprocess, sys
from pathlib import Path
desk = Path(sys.argv[1]) / "desktop"; src = desk / "src/dialogs.rs"; good = src.read_text()
ERR = '''    if let Some(err) = &unsynced {
        note += &format!(", but the system could not confirm the file reached the disk: {err}");
    }
'''
KEPT = '''    if let Some(name) = report.kept.as_deref().and_then(Path::file_name) {
        note += &format!(". The old file is kept as {}", name.to_string_lossy());
    }
'''
CMT = "    // Last, so the doubt above can't read as being about this file: it was synced first.\n"
M = [
 ("the old order, kept file before the doubt", ERR + CMT + KEPT, KEPT + ERR),
 ("no kept file named when the sync is unconfirmed (the reported bug)", "if let Some(name) = report.kept.as_deref()", "if let Some(name) = report.kept.as_deref().filter(|_| unsynced.is_none())"),
 ("no kept file named when the sync is confirmed", "if let Some(name) = report.kept.as_deref()", "if let Some(name) = report.kept.as_deref().filter(|_| unsynced.is_some())"),
 ("pop-up without the kept file, status bar with it", '        heading: "Project saved",\n        note,', '        heading: "Project saved",\n        note: note.split(". The old").next().unwrap().into(),'),
 ("status bar without the kept file, pop-up with it", "editor.message = Some(note.clone());\n    editor.ask(Dialog::Warning {\n        heading: \"Project saved\"", "editor.message = Some(note.split(\". The old\").next().unwrap().into());\n    editor.ask(Dialog::Warning {\n        heading: \"Project saved\""),
 ("the full path in place of the name", ".and_then(Path::file_name) {\n        note += &format!(\". The old", ".map(Path::as_os_str) {\n        note += &format!(\". The old"),
 ("always the first kept name", "name.to_string_lossy());\n    }\n    if unsynced", "name.to_string_lossy().replace('2', \"1\"));\n    }\n    if unsynced"),
]
try:
    for name, old, new in M:
        assert good.count(old) == 1, name
        src.write_text(good.replace(old, new))
        r = subprocess.run(["cargo", "test", "--locked", "save_tests"], cwd=desk, capture_output=True, text=True)
        failed = sorted({l.split()[1].split("::")[-1] for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
        ran = "test result:" in r.stdout
        print(f"{'caught' if failed else 'NOT CAUGHT' if ran else 'DID NOT BUILD'}: {name}: {', '.join(failed) or r.stderr[-400:]}", flush=True)
finally:
    src.write_text(good)
