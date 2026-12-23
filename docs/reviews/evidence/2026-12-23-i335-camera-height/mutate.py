"""Each change must fail a named test. Run from desktop/ in a disposable worktree: mutate.py [M12 ...]"""
import subprocess, sys
H, P, W = "src/preview/panel/camera_height.rs", "src/preview/panel.rs", "src/workspace.rs"
MUTATIONS = {
    "M1 starts Low": (H, "    Low,\n    /// Half a unit of elevation up.\n    #[default]\n    High,", "    #[default]\n    Low,\n    /// Half a unit of elevation up.\n    High,"),
    "M2 another project keeps the height": (P, "            look_preferences: std::mem::take(&mut self.look_preferences),\n", "            look_preferences: std::mem::take(&mut self.look_preferences),\n            camera_height: self.camera_height,\n"),
    "M3 the picture ignores the height": (P, "height: self.camera_height,", "height: CameraHeight::Low,"),
    "M4 no upper limit": (H, "LOWEST_METERS.min(body)..=body", "LOWEST_METERS.min(body)..=100."),
    "M5 heights read in the wrong unit": (H, "f64::from(dimensions.elevation_mm) / 100.", "f64::from(dimensions.elevation_mm) / 1000."),
    "M6 Eye shows the height above the feet": (H, "let at = number(ui, elevation(eye, dimensions));", "let at = number(ui, elevation(eye - feet, dimensions));"),
    "M7 thousandths count": (H, "(value * ticks).round() / ticks", "value"),
    "M8 the menu closes on a choice": (H, "PopupCloseBehavior::CloseOnClickOutside", "PopupCloseBehavior::CloseOnClick"),
    "M9 keys sent with the opening click are lost": (H, "            number_fields.push(ui.next_auto_id());\n", ""),
    "M10 the toolbar forgets earlier fields": (W, "                let id = spinner.next_auto_id();\n", "                editor.number_fields.clear();\n                let id = spinner.next_auto_id();\n"),
    "M12 the closing click paints": (W, "            if camera_menu {", "            if camera_menu && false {"),
    "M13 Escape keeps a half-typed height": (H, "i.key_pressed(egui::Key::Escape)", "i.key_pressed(egui::Key::F35)"),
    "M14 the Eye hint measures from the eye": (P, "let feet = self.pose.eye[1] - camera_height::eye_meters(dimensions);", "let feet = self.pose.eye[1];"),
    "M15 a preset's hint covers the next one": (H, "show_hint(&choice, RectAlign::LEFT, hint);", "show_hint(&choice, RectAlign::BOTTOM_START, hint);"),
    "M16 the title's hint covers the presets": (H, "show_hint(&title, RectAlign::LEFT, scale);", "show_hint(&title, RectAlign::BOTTOM_START, scale);"),
    "M17 the closing click is lost on tabs": (W, "                            .camera_menu(ui, &editor.session, &editor.keymap, fields);\n", "                            .camera_menu(ui, &editor.session, &editor.keymap, fields);\n                    if *camera_menu { editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr()); }\n"),
    "M18 a long hint has no room beside the menu at 1.5": (H, "        ui.set_max_width(240.);\n", ""),
    "M19 the closing click resumes a paused walk": (W, "            && !*camera_menu // The click that closes it is spent on it.\n", ""),
    "M20 the camera key keeps a typed height": (H, "        } else {\n            Self::Low\n        }", "        } else if let Self::Custom(_) = self {\n            self\n        } else {\n            Self::Low\n        }"),
    "M22 the camera key misses a typed Low": (H, "if self.is(Self::Low, dimensions) {", "if matches!(self, Self::Low) {"),
    "M21 Preview keys act while the menu is open": ("src/shortcuts.rs", "        && !egui::Popup::is_any_open(ctx)\n        && ctx.input(preview_input);", "        && ctx.input(preview_input);"),
    "M23 High is the map's eye height again": (H, "let high = (HIGH * unit_meters(dimensions)).min(eye_meters(dimensions));", "let high = eye_meters(dimensions);"),
    "M24 High raises an eye that is already lower": (H, "(HIGH * unit_meters(dimensions)).min(eye_meters(dimensions))", "(HIGH * unit_meters(dimensions))"),
    "M25 Low can end up above High": (H, "(0.375 * dimensions.cell_meters()).min(high)", "(0.375 * dimensions.cell_meters()).min(eye_meters(dimensions))"),
    "M26 the hint for High ignores the map's eye height": (H, "if (high - HIGH).abs() < 1e-9 {", "if (high - HIGH).abs() < 9. {"),
    "M11 the walk itself moves": (P, "        let mut camera = options.height.view(self.camera(now), dimensions);", "        self.pose = options.height.view(self.pose, dimensions);\n        let mut camera = self.pose;"),
}
missed = False
for name, (path, old, new) in MUTATIONS.items():
    if sys.argv[1:] and name.split()[0] not in sys.argv[1:]:
        continue
    source = open(path).read()
    assert source.count(old) == 1, name
    try:
        open(path, "w").write(source.replace(old, new))
        r = subprocess.run(["cargo", "test", "--locked", "--offline", "preview::panel"], capture_output=True, text=True)
        failed = sorted({l.strip() for l in r.stdout.splitlines() if l.startswith("    preview::")})
        missed |= not failed
        print(name, "->", *(failed or ["NO FAILURE" if r.returncode == 0 else "BUILD ERROR " + r.stderr[-800:]]), sep="\n    ", flush=True)
    finally:
        open(path, "w").write(source)
sys.exit(missed)  # Also when a breakage didn't build.
