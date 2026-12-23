"""Each change to the new behaviour must fail a named test. Run from desktop/ in a disposable worktree."""
import subprocess
PANEL, MAIN, INPUT, KEYS = "src/preview/panel.rs", "src/main.rs", "src/input.rs", "src/focus_keys.rs"
MUTATIONS = {
    "M1 focus loss pauses again": (MAIN, "        editor.play.release_inputs();", "        editor.play.pause();"),
    "M2 focus loss lets go of nothing": (MAIN, "        editor.play.release_inputs();", ""),
    "M3 the wall nudge outlives focus": (PANEL, "        self.held = None;\n        self.bump = None;", "        self.held = None;"),
    "M4 Reload keeps the pause": (PANEL, "            Ok(player) => *self = Self::start(session, player),",
        "            Ok(player) => {\n                let paused = self.paused;\n                *self = Self { paused, ..Self::start(session, player) };\n            }"),
    "M5 a refused Reload pauses": (PANEL, "            Err(reason) => {\n                self.reload_refused", "            Err(reason) => {\n                self.set_paused(true);\n                self.reload_refused"),
    "M6 a refused Reload plays a paused walk": (PANEL, "            Err(reason) => {\n                self.reload_refused", "            Err(reason) => {\n                self.set_paused(false);\n                self.reload_refused"),
    "M7 a refused Reload drops its reason": (PANEL, "                self.reload_refused = Some((session.revision(), self.player.node, reason));", "                let _ = reason;"),
    "M8 a click in the view does nothing": (PANEL, "command.is_some_and(|id| id == resume.id || id == paused_view())", "command == Some(resume.id)"),
    "M9 Ctrl+click resumes": (PANEL, "allowed && !ui.input(ctrl_click)", "allowed"),
    "M10 the click that closes a menu resumes": (PANEL, "allowed && !ui.input(ctrl_click)", "!ui.input(ctrl_click)"),
    "M11 no hint on the paused view": (PANEL, '                    beside(&view, "Click to resume.");', "                    let _ = &view;"),
    "M12 a key down since before focus counts as a press": (INPUT, "key.repeat || self.already_down.contains(&key.key_code)", "key.repeat"),
    "M13 that key never counts again": (INPUT, "            self.already_down.retain(|down| *down != key.key_code);", ""),
    "M14 leaving again keeps the old keys marked": (INPUT, "        self.already_down.clear();", ""),
    "M15 winit's focus event is ignored": (KEYS, "keys.forget_already_down()", "()"),
}
SOURCES = {p: open(p).read() for p in (PANEL, MAIN, INPUT, KEYS)}
for name, (path, old, new) in MUTATIONS.items():
    assert SOURCES[path].count(old) == 1, name
for name, (path, old, new) in MUTATIONS.items():
    try:
        open(path, "w").write(SOURCES[path].replace(old, new))
        r = subprocess.run(["cargo", "test", "--locked", "--offline", "preview::"], capture_output=True, text=True)
    finally:
        open(path, "w").write(SOURCES[path])
    failed = sorted({l.strip() for l in r.stdout.splitlines() if l.startswith("    preview::")})
    print(name, "->", *(failed or ["NO FAILURE" if r.returncode == 0 else "BUILD ERROR " + r.stderr[-800:]]), sep="\n    ", flush=True)
