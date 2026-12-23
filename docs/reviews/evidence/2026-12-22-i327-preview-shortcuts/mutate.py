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
    ("a batch keeps the first meaning of a shared key", K, "        let action = if shares {", "        let action = if false && shares {"),
    ("only the first control on a shared key can act", K, "    on(key)\n        .find(available)\n", "    on(key)\n        .take(1)\n        .find(available)\n"),
    ("Shift held to run blocks the keys", K, "without_shift(editor, key)?;", "without_shift(editor, key).filter(|_| false)?;"),
    ("a rebound Shift key can run another control", K, "available(action) && stands_in(action)", "available(action) && (stands_in(action) || true)"),
    ("Play here again runs the plain key's control", K, "starts && *action == Action::Playback(Command::Pause)", "starts"),
    ("! is not 1 while running", K, "Key::Exclamationmark => Key::Num1,", "Key::Exclamationmark => Key::Exclamationmark,"),
    ("Shift is ignored while stopped too", K, "if !key.modifiers.shift || !(running || key.logical_key == Key::Slash)", "let _ = running;\n    if !key.modifiers.shift"),
    ("? is not / on a US keyboard", K, "Key::Questionmark => Key::Slash,", "Key::Questionmark => Key::Questionmark,"),
    ("another shortcut in the batch drops the controls", K, "actions.retain(|(_, a)| !matches!(a, Action::Preview(_)));", "actions.retain(|(_, a)| !a.in_preview());"),
    ("a palette opened in the batch doesn't stop the controls", K, "dock && !editor.canvas.palette_open()", "dock"),
    ("R turns the copy while Reload has to wait", K, "Some(control) => ready.then_some(control),", "Some(control) => Some(if ready { control } else { other }),"),
    ("a control with no free key refuses the file", K, "if action.may_be_blank() {\n                changes", "if false && action.may_be_blank() {\n                changes"),
    ("R reloads while placing a copy", K, " && !editor.canvas.selecting.pasting()", ""),
    ("R never reloads", K, ".filter(|_| offered)", ".filter(|_| false && offered)"),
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
