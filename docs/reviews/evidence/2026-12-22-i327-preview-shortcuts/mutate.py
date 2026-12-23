"""mutate.py WORKTREE [N/M]: break one behaviour at a time and name the tests that notice. Run on a disposable copy."""
import re, subprocess, sys
from pathlib import Path
root = Path(sys.argv[1]) / "desktop"
K, C, P = "src/shortcuts.rs", "src/preview/panel/commands.rs", "src/preview/panel.rs"
MUTANTS = [
    ("Play ignores whether a walk is on", C, "Command::Play => walk.is_none() && from_start", "Command::Play => from_start"),
    ("Pause works while paused", C, "walk.is_some_and(|walk| !walk.paused)", "walk.is_some()"),
    ("Reload works on an unchanged map", C, "walk.is_some_and(|walk| walk.outdated(session))", "walk.is_some()"),
    ("Teleport works while playing", C, "walk.is_some_and(|walk| walk.paused) && inspected", "walk.is_some() && inspected"),
    ("a hidden dock still takes keys", K, "let dock = editor.right_open\n        && editor.tour", "let dock = editor.tour"),
    ("an open menu still lets keys through", K, "        && !egui::Popup::is_any_open(ctx)\n        && ctx.input(preview_input);", "        && ctx.input(preview_input);"),
    ("a stroke still lets keys through", K, "        && editor.tour.is_none()\n        && !was_drawing", "        && editor.tour.is_none()"),
    ("the palette still lets keys through", K, "        && !was_open\n        && editor.canvas.blocked", "        && editor.canvas.blocked"),
    ("a batch keeps the first meaning of a shared key", K, "editor.keymap.sharing(command).find(|&c| ready(c))", "Some(command).filter(|&c| ready(c))"),
    ("R reloads while placing a copy", K, "if !editor.canvas.selecting.pasting()\n                && ", "if "),
    ("R never reloads", K, "Some(control.filter(ready).unwrap_or(other))", "{ let _ = ready; Some(other) }"),
    ("any two Preview controls may share a key", C, "self != other && toggles(self) && toggles(other)", "{ let _ = toggles; self != other }"),
    ("any action may be blank", K, "None if value.is_empty() && binding.action.may_be_blank()", "None if value.is_empty()"),
    ("Backspace does nothing", K, "if key == CLEAR && action.may_be_blank()", "if false && key == CLEAR && action.may_be_blank()"),
    ("the hint ignores the alternate key", K, "if command == Command::Reload {", "if false && command == Command::Reload {"),
    ("keys always sit beside the buttons", C, "beside: buttons + gaps <= ui.available_width()", "beside: buttons + gaps <= f32::INFINITY"),
    ("no hover hint in a narrow row", C, "Some(hint) if !self.beside => response.on_hover_text(hint)", "Some(_) if !self.beside => response"),
    ("Play here's default key is Space", K, "Some((Modifiers::SHIFT, Key::Space))", "Some((Modifiers::ALT, Key::Space))"),
    ("a new default rejects an older file", K, '    "Preview reload",\n    "Preview alternate reload",\n    "Select"', '    RUN,\n    "Preview alternate reload",\n    "Select"'),
]
picked = MUTANTS
if len(sys.argv) > 2:
    n, m = map(int, sys.argv[2].split("/")); picked = MUTANTS[n::m]
missed = 0
for name, file, old, new in picked:
    path = root / file; text = path.read_text()
    assert text.count(old) == 1, (name, text.count(old))
    path.write_text(text.replace(old, new))
    try:
        out = subprocess.run(["cargo", "test", "--locked", "--offline", "--", "commands::", "shortcuts::"], cwd=root, capture_output=True, text=True)
        log = out.stdout + out.stderr
        failed = sorted(set(re.findall(r"^test (\S+) \.\.\. FAILED", log, re.M)))
        built = "test result:" in log
    finally:
        path.write_text(text)
    missed += not (built and failed)
    print(("CAUGHT" if failed else "MISSED" if built else "NOT BUILT"), "-", name, "-", ", ".join(f.split("::")[-1] for f in failed), flush=True)
print("missed:", missed)
