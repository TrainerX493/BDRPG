import subprocess, sys, shutil, os
os.chdir(os.path.expanduser('~/.cache/bdrpg/worktrees/i131/desktop'))
files={'src/shortcuts.rs':open('src/shortcuts.rs').read(),'src/dialogs.rs':open('src/dialogs.rs').read()}
muts={
 'M1 brushes back to plain letters':('''        Modifiers::COMMAND | Modifiers::SHIFT
    } else {
        Modifiers::COMMAND
    }''','''        Modifiers::NONE
    } else {
        Modifiers::NONE
    }'''),
 'M2 no migration':('''                bindings[index].shortcut = default.shortcut;
                changes.to_ctrl = true;''','''                let _ = changes.to_ctrl;'''),
 'M3 clash not reported':('''            Some(other) => changes.kept.push(''','''            Some(other) => drop('''),
 'M4 unnamed brush does not step aside':('''        if !(NEWER.contains(&name) || matches!(action, Action::Brush(_)))''','''        if !NEWER.contains(&name)'''),
 'M6 format marker ignored':('''    read_as(path, project, marked(path))''','''    read_as(path, project, false)'''),
 'M7 Save not offered after a load change':('''        let load_changed = notice.is_some();''','''        let load_changed = false;'''),
 'M8 brush step-aside not Ctrl first':('''            candidates.sort_by_key(|mods| !mods.command);''','''            let _ = &mut candidates;'''),
 'M9 dialog ignores the load change':('''&& (self.bindings != keymap.bindings || keymap.load_changed);''','''&& (self.bindings != keymap.bindings);'''),
 'M11 a save leaves the load notice on the status line':('''                    editor.message = None;''','''                    let _ = &editor.message;'''),
 'M10 a failed marker write drops the saved keys':('''        self.bindings.copy_from_slice(bindings);
        self.load_changed = false;''','''        let _ = bindings;
        self.load_changed = false;'''),
 'M5 text field passes keys to shortcuts':('''    if !input_allowed || elevation_click || ctx.egui_wants_keyboard_input() {''','''    if !input_allowed || elevation_click || (ctx.egui_wants_keyboard_input() && false) {'''),
}
tests=['brushes_default_to_ctrl','saved_plain_brush_letters','fields_pending_rename_and_modals_keep_their_keys']
for name,(a,b) in muts.items():
    p=next(f for f,t in files.items() if t.count(a)==1)
    orig=files[p]
    open(p,'w').write(orig.replace(a,b))
    try:
        r=subprocess.run(['cargo','test','--locked','--offline','-q','--','shortcuts::tests::','dialogs::'],capture_output=True,text=True,env={**os.environ,'CARGO_BUILD_JOBS':'4','CARGO_NET_OFFLINE':'true'})
        out=r.stdout+r.stderr
        failed=sorted({l.strip() for l in out.splitlines() if (l.startswith('    shortcuts::tests::') or l.startswith('    dialogs::'))})
        if not failed and r.returncode!=0: failed=['(build error)\n'+out[-1500:]]
        print(name,'->',failed or 'NO FAILURE')
    finally:
        open(p,'w').write(orig)
