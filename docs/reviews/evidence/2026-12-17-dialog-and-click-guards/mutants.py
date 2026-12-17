import subprocess, sys, os
import pathlib
root=str(pathlib.Path(__file__).resolve().parents[4] / 'desktop')
M=[
 ("M1 dialog buttons accept any click", 'src/dialogs.rs',
  "        crate::workspace::clicked(response)\n            && response.ctx.input(", "        response.clicked() || false && response.ctx.input(", "dialogs::tests"),
 ("M2 dialog guard ignores where a held press began", 'src/dialogs.rs',
  "prompt == Some(self.prompt) && response.interact_rect.contains(pos)", "{ let _ = (prompt, pos); true }", "dialogs::tests"),
 ("M3 every prompt shares one modal id", 'src/dialogs.rs',
  'egui::Modal::new(egui::Id::new(("dialog", prompt)))', 'egui::Modal::new(egui::Id::new("dialog"))', "dialogs::tests"),
 ("M2+M3 shared id and no held-press check", 'src/dialogs.rs',
  None, None, "dialogs::tests"),
 ("M4 adding a map drops the draft name", 'src/workspace.rs',
  "    finish_rename(editor);\n    match editor.session.add_map", "    match editor.session.add_map", "workspace::tests::guards"),
 ("M5 + accepts any click", 'src/workspace.rs',
  "            if inventory::clicked(&add) {", "            if add.clicked() {", "workspace::tests::guards"),
 ("M6 Brushes accept any click", 'src/workspace.rs',
  "                    inventory::clicked_last(&brush)\n", "                    brush.clicked()\n", "workspace::tests::guards"),
 ("M8 the map menu's Add map accepts any click (R1 L1)", 'src/workspace.rs',
  '            if inventory::clicked(&ui.button("Add map")) {', '            if ui.button("Add map").clicked() {', "never_acts_on_the_map_menu"),
 ("M9 the map menu's Rename accepts any click (R1 L1)", 'src/workspace.rs',
  '            if inventory::clicked(&ui.button("Rename")) {', '            if ui.button("Rename").clicked() {', "never_acts_on_the_map_menu"),
 ("M10 the map menu's Delete accepts any click (R1 L1)", 'src/workspace.rs',
  '            if inventory::clicked(&delete) {', '            if delete.clicked() {', "never_acts_on_the_map_menu"),
 ("M11 Shortcuts Cancel accepts any click (R1 L2)", 'src/shortcuts.rs',
  '                guard.button(ui, "Cancel")\n', '                ui.button("Cancel").clicked()\n', "never_presses_a_shortcuts_button"),
 ("M12 Shortcuts binding buttons accept any click (R1 L2)", 'src/shortcuts.rs',
  '                            if guard.clicked(&ui.add(button)) {', '                            if ui.add(button).clicked() {', "never_presses_a_shortcuts_button"),
 ("M7 menu items accept any click", 'src/workspace.rs',
  "    if inventory::clicked(&ui.add_enabled(enabled, Button::new(label).right_text(hint))) {", "    if ui.add_enabled(enabled, Button::new(label).right_text(hint)).clicked() {", "never_cuts_or_deletes"),
]
env=dict(os.environ, CARGO_BUILD_JOBS='3', CARGO_TARGET_DIR=os.path.expanduser('~/.cache/bdrpg/target-desktop'))
for name,f,a,b,filt in M:
    path=os.path.join(root,f); orig=open(path).read()
    if a is None:
        s=orig.replace(M[1][2],M[1][3]).replace(M[2][2],M[2][3])
    else:
        assert orig.count(a)==1,(name,a); s=orig.replace(a,b)
    open(path,'w').write(s)
    try:
        r=subprocess.run(['cargo','test','--locked',filt],cwd=root,env=env,capture_output=True,text=True)
        out=r.stdout+r.stderr
        lines=[l for l in out.splitlines() if l.startswith('test ') and (' ok' in l or 'FAILED' in l)]
        print(f"== {name} (exit {r.returncode})")
        for l in lines: print("  ",l)
        if r.returncode!=0 and not lines: print(out[-2000:])
    finally:
        open(path,'w').write(orig)
