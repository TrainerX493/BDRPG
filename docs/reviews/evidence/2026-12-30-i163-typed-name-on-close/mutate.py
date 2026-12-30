"""Break one thing at a time and run the five new tests. Restores each file afterwards. Use a disposable worktree."""
import re, subprocess, sys
from pathlib import Path
W = Path(__file__).resolve().parents[4]
CALL = "    crate::workspace::finish_rename(editor);\n"
D, S, M, L = "desktop/src/dialogs.rs", "desktop/src/workspace.rs", "desktop/src/main.rs", "crates/editor-model/src/lib.rs"
WAIT = "let wait = !editor.close_pending && editor.renaming.is_some();"
MUTATIONS = {
    "without the fix": [(D, CALL, "")],
    "only the window's close enters the name": [
        (D, CALL, ""), (M, "            if !wait {\n", "            if !wait {\n                workspace::finish_rename(&mut editor);\n")],
    "New drops the name": [(D, CALL, "    if matches!(after, After::New(_)) {\n        editor.renaming = None;\n    }\n" + CALL)],
    "the close doesn't wait for the last keys": [(M, WAIT, "let wait = false;")],
    "the close waits until the name field is done": [(M, WAIT, "let wait = editor.renaming.is_some();")],
    "the close waits without asking for a frame": [
        (M, "            redraw.write(RequestRedraw);\n            wait\n", "            if !wait {\n                redraw.write(RequestRedraw);\n            }\n            wait\n")],
    "the name is dropped, not entered": [(D, CALL, "    editor.renaming = None;\n")],
    "the name is entered after the question is decided": [
        (D, CALL, ""), (D, "        perform(editor, after);\n    }\n}\n\nfn perform", "        perform(editor, after);\n    }\n    crate::workspace::finish_rename(editor);\n}\n\nfn perform")],
    "a name being typed always counts as unsaved": [
        (D, CALL + "    if editor.session.unsaved()", "    let naming = editor.renaming.is_some();\n" + CALL + "    if naming || editor.session.unsaved()")],
    "an unchanged name counts as a change": [(L, ".is_none_or(|map| map.name == name)", ".is_none()")],
    "a blank name is accepted": [(L, "        if name.is_empty()\n            || self\n", "        if self\n")],
    "Escape enters the name": [(S, "        if ui.input(|i| i.key_pressed(Key::Escape)) {\n            editor.renaming = None;", "        if ui.input(|i| i.key_pressed(Key::Escape)) && false {\n            editor.renaming = None;")],
}
for name, edits in MUTATIONS.items():
    kept = {f: (W / f).read_text() for f, _, _ in edits}
    try:
        for f, old, new in edits:
            text = (W / f).read_text()
            assert text.count(old) == 1, (name, f, text.count(old))
            (W / f).write_text(text.replace(old, new))
        run = subprocess.run(["cargo", "test", "--locked", "--offline", "--", "closing_the_window", "opening_another_project_while"],
                             cwd=W / "desktop", capture_output=True, text=True)
    finally:
        for f, text in kept.items():
            (W / f).write_text(text)
    out = run.stdout + run.stderr
    print(f"## {name}")
    if "error" in out and "test result" not in out:
        print("DID NOT COMPILE\n" + out[-1500:])
    for line in re.findall(r"^test .* \.\.\. \w+$|^test result.*?failed", out, re.M):
        print(line.replace("workspace::tests::guards::", ""))
    for line in re.findall(r"panicked at .*\n.*", out):
        print("    " + line.replace("\n", " ")[:230])
    sys.stdout.flush()
