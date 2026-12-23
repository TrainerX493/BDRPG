"""Each change must fail a named test. Run from desktop/ in a disposable worktree: mutate.py [M12 ...]"""
import subprocess, sys
L, F, P, C = (f"src/preview/panel{p}.rs" for p in ("/look", "/look_preferences", "", "/commands"))
MUTATIONS = {
    "M1 up and down share a limit": (L, "        let limit = if self.y < 0. {\n            settings.up", "        let limit = if self.y < 0. {\n            settings.down"),
    "M2 a drag past the limit is remembered": (L, "(self.y + more.y).clamp(-0.5, 0.5)", "(self.y + more.y)"),
    "M3 the next drag starts over": (L, "                from: self.at,", "                from: Drag::default(),"),
    "M4 letting go never faces forward": (L, "if self.held.is_none() && settings.returns == Return::Release {", "if false {"),
    "M5 letting go always faces forward": (L, "if self.held.is_none() && settings.returns == Return::Release {", "if self.held.is_none() {"),
    "M6 the last movement before a release is lost": (L, "if self.at != held.from || delta.length() > click {", "if false {"),
    "M7 an unsteady click turns the view": (L, "if self.at != held.from || delta.length() > click {", "if true {"),
    "M8 a side needs three quarters of the way": (L, "(yaw / FRAC_PI_2).round() as i32", "(yaw / FRAC_PI_2 * 0.67).round() as i32"),
    "M9 walking ignores the side in view": (P, "                walk.player.turn(turn);\n", ""),
    "M10 Back turns to the view too": (P, "if matches!(control, Control::Forward | Control::Run) {\n                turn", "if !matches!(control, Control::Left | Control::Right) {\n                turn"),
    "M11 the key's choice turns steps as well": (P, "if settings.returns == Return::Move {", "if settings.returns != Return::Release {"),
    "M12 a wall in view leaves you facing ahead": (P, "            Err(refusal) => {\n                if look", "            Err(refusal) => {\n                walk.player = from;\n                if look"),
    "M13 the turn at a wall is instant": (P, "if look != (0., 0.) {", "if false {"),
    "M14 the view jumps instead of easing back": (P, "(motion.look.0 * left, motion.look.1 * left)", "(0. * left, motion.look.1 * left)"),
    "M15 the tilt jumps back": (P, "(motion.look.0 * left, motion.look.1 * left)", "(motion.look.0 * left, 0. * left)"),
    "M16 Reload faces forward": (P, "                    look,\n                    ..Self::start(session, player)", "                    ..Self::start(session, player)"),
    "M17 focus loss and Pause face forward": (P, "        self.look.release();\n        self.held = None;", "        self.look.face_forward();\n        self.held = None;"),
    "M18 the window's edge faces forward": (P, "            walk.look.release();\n", "            walk.look.face_forward();\n"),
    "M19 a new choice keeps the old view": (P, "if (settings.mode, settings.returns) != (before.mode, before.returns) {", "if settings.mode != before.mode {"),
    "M20 the key does nothing": (C, "(Command::FaceForward, Some(walk)) => walk.look.face_forward(),", "(Command::FaceForward, Some(_)) => {}"),
    "M21 no hint while turned": (P, "Some(key) if self.look.turned() =>", "Some(key) if false =>"),
    "M22 limits aren't saved": (F, "            if degrees != usual {", "            if false {"),
    "M23 any number is a limit": (F, "filter(|&d| d <= Self::STEEPEST)", "filter(|_| true)"),
    "M24 saves during a drag": ("src/workspace.rs", "if !ui.input(|i| i.pointer.any_down()) {", "if true {"),
    "M25 the menu closes on a click in a number": (L, "PopupCloseBehavior::CloseOnClickOutside", "PopupCloseBehavior::CloseOnClick"),
    "M26 the Shortcuts list opens short": ("src/shortcuts.rs", "                .min_scrolled_height(height)\n", ""),
    "M27 Teleport keeps the view": (P, "            paused: true,\n            view,", "            paused: true,\n            look: std::mem::take(&mut self.look),\n            view,"),
    "M28 an old file moves no key": ("src/shortcuts.rs", '    "Preview face forward",\n    "Select",', '    "Preview alternate reload",\n    "Select",'),
}
missed = False
for name, (path, old, new) in MUTATIONS.items():
    if sys.argv[1:] and name.split()[0] not in sys.argv[1:]:
        continue
    source = open(path).read()
    assert source.count(old) == 1, (name, source.count(old))
    try:
        open(path, "w").write(source.replace(old, new))
        r = subprocess.run(["cargo", "test", "--locked", "--offline", "--", "look", "preview::panel::tests::native",
                            "preview::panel::tests::commands", "shortcuts", "dialogs"], capture_output=True, text=True)
        failed = sorted({l.strip() for l in r.stdout.splitlines() if l.startswith("    ") and "::" in l and " " not in l.strip()})
        missed |= not failed
        print(name, "->", *(failed or ["NO FAILURE" if r.returncode == 0 else "BUILD ERROR " + r.stderr[-800:]]), sep="\n    ", flush=True)
    finally:
        open(path, "w").write(source)
sys.exit(missed)  # Also when a breakage didn't build.
