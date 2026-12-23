"""Each change must fail a named test. Run from desktop/ in a disposable worktree."""
import subprocess
H, P, W = "src/preview/panel/camera_height.rs", "src/preview/panel.rs", "src/workspace.rs"
MUTATIONS = {
    "M1 starts High": (H, "    #[default]\n    Low,", "    Low,\n    #[default]"),
    "M2 another project keeps the height": (P, "            look_preferences: std::mem::take(&mut self.look_preferences),\n", "            look_preferences: std::mem::take(&mut self.look_preferences),\n            camera_height: self.camera_height,\n"),
    "M3 the picture ignores the height": (P, "height: self.camera_height,", "height: CameraHeight::Low,"),
    "M4 no upper limit": (H, "LOWEST_METERS.min(body)..=body", "LOWEST_METERS.min(body)..=100."),
    "M5 heights read in the wrong unit": (H, "f64::from(dimensions.elevation_mm) / 100.", "f64::from(dimensions.elevation_mm) / 1000."),
    "M6 Eye shows the height above the feet": (H, "let at = number(ui, elevation(eye, dimensions));", "let at = number(ui, elevation(eye - feet, dimensions));"),
    "M7 thousandths count": (H, "(value * ticks).round() / ticks", "value"),
    "M8 the menu closes on a choice": (H, "PopupCloseBehavior::CloseOnClickOutside", "PopupCloseBehavior::CloseOnClick"),
    "M9 keys sent with the opening click are lost": (H, "            number_fields.push(ui.next_auto_id());\n", ""),
    "M10 the toolbar forgets earlier fields": (W, "                let id = spinner.next_auto_id();\n", "                editor.number_fields.clear();\n                let id = spinner.next_auto_id();\n"),
    "M12 the closing click paints": (W, "if editor.play.camera_menu(ui, &editor.session, fields) {", "if editor.play.camera_menu(ui, &editor.session, fields) && false {"),
    "M13 Escape keeps a half-typed height": (H, "i.key_pressed(egui::Key::Escape)", "i.key_pressed(egui::Key::F35)"),
    "M14 the Eye hint measures from the eye": (P, "let feet = self.pose.eye[1] - CameraHeight::High.meters(dimensions);", "let feet = self.pose.eye[1];"),
    "M15 a preset's hint covers the next one": (H, "show_hint(&choice, RectAlign::LEFT, hint);", "show_hint(&choice, RectAlign::BOTTOM_START, hint);"),
    "M11 the walk itself moves": (P, "        let mut camera = options.height.view(self.camera(now), dimensions);", "        self.pose = options.height.view(self.pose, dimensions);\n        let mut camera = self.pose;"),
}
for name, (path, old, new) in MUTATIONS.items():
    source = open(path).read()
    assert source.count(old) == 1, name
    try:
        open(path, "w").write(source.replace(old, new))
        r = subprocess.run(["cargo", "test", "--locked", "--offline", "preview::panel"], capture_output=True, text=True)
        failed = sorted({l.strip() for l in r.stdout.splitlines() if l.startswith("    preview::")})
        print(name, "->", *(failed or ["NO FAILURE" if r.returncode == 0 else "BUILD ERROR " + r.stderr[-800:]]), sep="\n    ", flush=True)
    finally:
        open(path, "w").write(source)
