"""Break each protected behaviour in turn and name the tests that notice. Run from anywhere; restores every file."""
import os, subprocess, sys
os.chdir(sys.argv[1] + "/desktop")
PANEL, KEYS, INPUT = "src/preview/panel.rs", "src/shortcuts.rs", "src/input.rs"
MUTATIONS = {
    "M1 only Run holds": (PANEL, "matches!(control, Control::Forward | Control::Run).then_some(control)", "matches!(control, Control::Run).then_some(control)"),
    "M2 Back holds too": (PANEL, "matches!(control, Control::Forward | Control::Run).then_some(control)", "Some(control)"),
    "M3 a blocked step ends the hold": (PANEL, "                if walk.bump.is_none() {\n                    walk.held = None;", "                {\n                    walk.held = None;"),
    "M4 the next step doesn't wait for this one": (PANEL, "let ready = walk.motion.is_none() && walk.bump.is_none();", "let ready = walk.bump.is_none();"),
    "M5 a nudge restarts before it ends": (PANEL, "let ready = walk.motion.is_none() && walk.bump.is_none();", "let ready = walk.motion.is_none();"),
    "M6 a pace change ends the hold": (PANEL, "walk.held = walk.held.and(held);", "walk.held = walk.held.filter(|&c| held == Some(c));"),
    "M7 letting go doesn't end the hold": (PANEL, "walk.held = walk.held.and(held);", "walk.held = walk.held.map(|c| held.unwrap_or(c));"),
    "M8 held nudges ignore the pace": (PANEL, "interval: if walk.held.is_some() {\n                        STEP / speed", "interval: if walk.held.is_some() {\n                        STEP"),
    "M9 a running nudge is cut off, not shortened": (PANEL, "let length = bump.interval.min(NUDGE);", "let length = NUDGE;"),
    "M10 any modifier may come and go": (KEYS, "seen.iter().try_fold(control, |_, &mods| pace(key, mods))", "seen.last().and_then(|&mods| pace(key, mods))"),
    "M11 Forward and Run may mix keys": (KEYS, "let pace = |key, modifiers| {", "let pace = |_key: Key, modifiers: Modifiers| {\n            let key = if modifiers.shift { Control::Run } else { Control::Forward };\n            let key = self.binding(Action::Preview(key)).logical_key;"),
    "M12 a dialog doesn't end the hold": (KEYS, "        editor.play.hold(&editor.session, None);\n", ""),
    "M13 a refusal without a nudge keeps the hold": (PANEL, "                if walk.bump.is_none() {\n                    walk.held = None;\n                }\n", ""),
    "M14 the modifier history grows": (INPUT, "            seen.retain(|state| *state != modifiers);\n", ""),
}
only = sys.argv[2:]  # For example M11; all of them by default.
for name, (path, old, new) in MUTATIONS.items():
    if only and name.split()[0] not in only:
        continue
    source = open(path).read()
    assert source.count(old) == 1, (name, source.count(old))
    open(path, "w").write(source.replace(old, new))
    try:
        run = subprocess.run(["cargo", "test", "--locked", "--offline", "-q", "--", "_hold", "stale_preview", "hold_", "holding_", "releasing_forward", "shift_", "native_run", "native_tap", "missing_route", "blocked_steps", "wall_contact"], capture_output=True, text=True, timeout=300)
        text = run.stdout + run.stderr
        failed = sorted({line.strip() for line in text.splitlines() if line.startswith(("    preview::", "    input::", "    a_long_hold", "    shortcuts::"))})
        print(name, "->", ", ".join(failed) or ("BUILD ERROR " + text[-900:] if run.returncode else "NOT CAUGHT"), flush=True)
    finally:
        open(path, "w").write(source)
