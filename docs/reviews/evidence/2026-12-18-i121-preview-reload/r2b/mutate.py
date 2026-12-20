import sys
which = sys.argv[1]
W = 'workspace.rs'; C = 'canvas.rs'
def sub(path, old, new):
    s = open(path).read()
    assert s.count(old) == 1, (path, old)
    open(path, 'w').write(s.replace(old, new))
if which == 'N1':  # refusal never drawn in the status bar
    sub(W, "        if let Some(refusal) = refusal {\n            ui.separator();", "        if let Some(refusal) = refusal.filter(|_| false) {\n            ui.separator();")
elif which == 'N2':  # refusal only while paused
    sub(W, "let refusal = editor.play.refusal(session).map(|reason| {", "let refusal = editor.play.refusal(session).filter(|_| !editor.play.running(session)).map(|reason| {")
elif which == 'N3':  # column default reverted to 230
    sub(W, "230.0 + PREVIEW_CELLS * ((remaining - 230.0) / (OPEN_CELLS + PREVIEW_CELLS)).max(0.0)", "230.0 + 0.0 * PREVIEW_CELLS * OPEN_CELLS * remaining")
elif which == 'N4':  # OPEN_CELLS back to 32
    sub(C, "pub(crate) const OPEN_CELLS: f32 = 27.0;", "pub(crate) const OPEN_CELLS: f32 = 32.0;")
elif which == 'N5':  # hover advice removed
    sub(W, "ui.label(refusal).on_hover_text(crate::preview::RECOVERY);", "ui.label(refusal);")
elif which == 'N6':  # refusal at the far end, after the warning and message
    sub(W, "        if let Some(refusal) = refusal {\n            ui.separator();\n            ui.label(refusal).on_hover_text(crate::preview::RECOVERY);\n        }\n        for field in [warning, message].into_iter().flatten() {\n            ui.separator();\n            ui.label(field);\n        }",
           "        for field in [warning, message].into_iter().flatten() {\n            ui.separator();\n            ui.label(field);\n        }\n        if let Some(refusal) = refusal {\n            ui.separator();\n            ui.label(refusal).on_hover_text(crate::preview::RECOVERY);\n        }")
elif which == 'N7':  # refusal not reserved in the width budget (can be pushed off by long names)
    sub(W, "            - refusal.as_ref().map_or(0.0, |r| r.size().x)\n", "")
elif which == 'N8':  # refusal drawn in the plain text colour
    sub(W, "let text = egui::RichText::new(reason).color(ui.visuals().warn_fg_color);", "let text = egui::RichText::new(reason);")
