"""Each change must fail a named test. Run from desktop/ in a disposable worktree: mutate.py [M12 ...]"""
import subprocess, sys
L, F, P, C = (f"src/preview/panel{p}.rs" for p in ("/look", "/look_preferences", "", "/commands"))
MUTATIONS = {
    "M1 up and down share a limit": (L, "        let limit = if self.y < 0. {\n            settings.up", "        let limit = if self.y < 0. {\n            settings.down"),
    "M2 a drag past the limit is remembered": (L, "(self.y + more.y).clamp(-end(settings.up), end(settings.down))", "(self.y + more.y)"),
    "M3 the next drag starts over": (L, "                from: self.at,", "                from: Drag::default(),"),
    "M4 letting go never faces forward": (L, "if self.held.is_none() && settings.returns == Return::Release {", "if false {"),
    "M5 letting go always faces forward": (L, "if self.held.is_none() && settings.returns == Return::Release {", "if self.held.is_none() {"),
    "M6 the last movement before a release is lost": (L, "if self.at != held.from || delta.length() > click {", "if false {"),
    "M7 an unsteady click turns the view": (L, "if self.at != held.from || delta.length() > click {", "if true {"),
    "M8 a side needs three quarters of the way": (L, "(yaw / FRAC_PI_2).round() as i32", "(yaw / FRAC_PI_2 * 0.67).round() as i32"),
    "M9 walking ignores the side in view": (P, "                walk.player.turn(turn);\n", ""),
    "M10 Back turns to the view too": (P, "if matches!(control, Control::Forward | Control::Run) {\n                turn", "if !matches!(control, Control::Left | Control::Right) {\n                turn"),
    "M11 the key's choice turns steps as well": (P, "if settings.returns == Return::Move {", "if settings.returns != Return::Release {"),
    "M12 a wall in view leaves you facing ahead": (P, "            Err(refusal) => {\n", "            Err(refusal) => {\n                walk.player = from;\n"),
    "M13 the turn at a wall is instant": (P, "None if look != (0., 0.) => {", "None if false => {"),
    "M14 the view jumps instead of easing back": (P, "(motion.look.0 * left, motion.look.1 * left)", "(0. * left, motion.look.1 * left)"),
    "M15 the tilt jumps back": (P, "(motion.look.0 * left, motion.look.1 * left)", "(motion.look.0 * left, 0. * left)"),
    "M16 Reload faces forward": (P, "                    look,\n                    ..Self::start(session, player)", "                    ..Self::start(session, player)"),
    "M17 focus loss and Pause face forward": (P, "        self.look.release();\n        self.held = None;", "        self.look.face_forward();\n        self.held = None;"),
    "M18 the window's edge faces forward": (P, "            walk.look.release();\n", "            walk.look.face_forward();\n"),
    "M19 a new choice keeps the old view": (P, "if (settings.mode, settings.returns) != (before.mode, before.returns) {", "if settings.mode != before.mode {"),
    "M20 the key does nothing": (C, "(Command::FaceForward, Some(walk)) => walk.look.face_forward(),", "(Command::FaceForward, Some(_)) => {}"),
    "M21 no hint while turned": (P, "Some(key) if turned =>", "Some(key) if false =>"),
    "M22 limits aren't saved": (F, "            if degrees != usual {", "            if false {"),
    "M23 any number is a limit": (F, "filter(|&d| d <= Self::STEEPEST)", "filter(|_| true)"),
    "M24 saves during a drag": ("src/workspace.rs", "let editing = ui.input(|i| i.pointer.any_down())", "let editing = false"),
    "M25 the menu closes on a click in a number": (L, "PopupCloseBehavior::CloseOnClickOutside", "PopupCloseBehavior::CloseOnClick"),
    "M26 the Shortcuts list opens short": ("src/shortcuts.rs", "                .min_scrolled_height(height)\n", ""),
    "M27 Teleport keeps the view": (P, "            paused: true,\n            view,", "            paused: true,\n            look: std::mem::take(&mut self.look),\n            view,"),
    "M28 an old file moves no key": ("src/shortcuts.rs", '    "Preview face forward",\n    "Select",', '    "Preview alternate reload",\n    "Select",'),
    # Added after R1.
    "M29 a new mode keeps the old view": (P, "if (settings.mode, settings.returns) != (before.mode, before.returns) {", "if settings.returns != before.returns {"),
    "M30 keys sent with the opening click are lost": (L, "    number_fields.push(ui.next_auto_id());\n", ""),
    "M31 a new press adds to the drag that ended with it": (L, "                self.at = Drag::default(); // The last", "                // The last"),
    "M32 a quick second press drops what is left of the look": (P, "look.0 += (motion.look.0 - f64::from(motion.turn) * FRAC_PI_2) * left;", "look.0 -= f64::from(motion.turn) * FRAC_PI_2 * left;"),
    "M33 a blocked press cuts a step short": (P, "Some(motion) => motion.also(turn, look),", "Some(motion) => { motion.also(turn, look); motion.elapsed = motion.duration; }"),
    "M34 a wall in view during a step makes the view jump": (P, "(look.0 - turned) / left", "look.0"),
    "M35 a turn sweeps the long way": (L, "yaw - (sweep / TAU).round() * TAU", "yaw + 0. * sweep"),
    "M36 Escape keeps a half-typed limit": (L, "i.key_pressed(egui::Key::Escape)) {\n        *degrees", "i.key_pressed(egui::Key::F35)) {\n        *degrees"),
    "M37 saves while typing": ("src/workspace.rs", "ui.memory(|memory| memory.has_focus(id))", "ui.memory(|memory| memory.has_focus(id) && false)"),
    "M38 a drag against a limit of 0 is kept": (L, "if limit == 0 { 0. } else { 0.5 }", "if limit == 91 { 0. } else { 0.5 }"),
    "M39 the hint stays when a limit levels the view": (L, "self.held.is_none() && self.angles(settings) != (0., 0.)", "self.held.is_none() && (self.at != Drag::default() || settings.up == 91)"),
    # Added after R2.
    "M40 a quick second press counts the turn twice": (P, "(motion.look.0 - f64::from(motion.turn) * FRAC_PI_2) * left;", "motion.look.0 * left;"),
    "M41 a look during a turn jumps when the next press comes": (P, "motion.look != (0., 0.) || look != (0., 0.)", "motion.look != (0., 0.)"),
    "M42 the click that closes the menu paints": ("src/workspace.rs", "let mut menu = look_menu;", "let mut menu = false;"),
    "M43 the click that closes the menu resumes the walk": ("src/workspace.rs", "&& !*menu // The click", "// The click"),
}
missed = False
for name, (path, old, new) in MUTATIONS.items():
    if sys.argv[1:] and name.split()[0] not in sys.argv[1:]:
        continue
    source = open(path).read()
    assert source.count(old) == 1, (name, source.count(old))
    try:
        open(path, "w").write(source.replace(old, new))
        r = subprocess.run(["cargo", "test", "--locked", "--offline", "--", "looking", "look_checks", "look_preferences",
                            "vertical_look", "older_files", "save_shortcuts"], capture_output=True, text=True)
        failed = sorted({l.strip() for l in r.stdout.splitlines() if l.startswith("    ") and "::" in l and " " not in l.strip()})
        missed |= not failed
        print(name, "->", *(failed or ["NO FAILURE" if r.returncode == 0 else "BUILD ERROR " + r.stderr[-800:]]), sep="\n    ", flush=True)
    finally:
        open(path, "w").write(source)
sys.exit(missed)  # Also when a breakage didn't build.
