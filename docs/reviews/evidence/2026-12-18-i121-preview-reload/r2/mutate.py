import sys
which = sys.argv[1]
P = 'preview/panel.rs'; W = 'workspace.rs'
def sub(path, old, new):
    s = open(path).read()
    assert s.count(old) == 1, (path, old)
    open(path, 'w').write(s.replace(old, new))
if which == 'M1':  # refusal drawn back in reload_row, not at the bottom
    sub(P, "            refusal.as_deref(),\n        );", "            None,\n        );")
    sub(P, "        .inner;\n    button\n}", "        .inner;\n    if let Some(reason) = refusal {\n        let warning = egui::RichText::new(reason).color(ui.visuals().warn_fg_color);\n        ui.add(Label::new(warning).wrap()).on_hover_text(RECOVERY);\n    }\n    button\n}")
elif which == 'M2':  # dock default reverted
    sub(W, ".default_size(half.clamp(150.0_f32.min(max), max))", ".default_size((ui.available_width() * 9. / 16. + 98.).min(max + 0. * half))")
elif which == 'M3':  # hover removed
    sub(P, "ui.add(Label::new(warning).wrap()).on_hover_text(RECOVERY);", "ui.add(Label::new(warning).wrap());")
elif which == 'M4':  # refusal only while paused
    sub(P, "if let Some(reason) = refusal {", "if let Some(reason) = refusal.filter(|_| self.paused) {")
elif which == 'M5':  # refusal line not drawn at all, hover advice gone
    sub(P, "if let Some(reason) = refusal {", "if let Some(reason) = refusal.filter(|_| false) {")
