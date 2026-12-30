"""Break one thing at a time and run the three new tests. Restores each file afterwards. Use a disposable worktree."""
import re, subprocess, sys
from pathlib import Path
W = Path(__file__).resolve().parents[4]
CALL = "    crate::workspace::finish_rename(editor);\n"
D, S, M, L = "desktop/src/dialogs.rs", "desktop/src/workspace.rs", "desktop/src/main.rs", "crates/editor-model/src/lib.rs"
MUTATIONS = {
    "without the fix": [(D, CALL, "")],
    "only the window's close enters the name": [
        (D, CALL, ""), (M, "        None => {\n            dialogs::request(", "        None => {\n            workspace::finish_rename(&mut editor);\n            dialogs::request(")],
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
        run = subprocess.run(["cargo", "test", "--locked", "--offline", "--", "naming_a_map_asks", "no_new_name_typed"],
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
