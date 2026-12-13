#[test]
fn r1_config_roundtrip_and_rejections() {
    use std::os::unix::fs::symlink;
    let root=tempfile::tempdir().unwrap();
    let mut ed=editor(root.path());
    let project=ed.session.directory();
    let bytes=fs::read(project.join("project.json")).unwrap();
    let path=ed.keymap.path.clone().unwrap();
    let dir=path.parent().unwrap();
    let mut tested=0;
    for m in 0..8 {
        let mods=Modifiers {alt:m&1!=0, command:m&2!=0, shift:m&4!=0,..Default::default()};
        for &k in Key::ALL {
            let shortcut=KeyboardShortcut::new(mods,k);
            if validate(&ed.keymap.bindings,Action::Palette,shortcut).is_err(){continue}
            assert_eq!(parse_shortcut(&shortcut.format(&ModifierNames::NAMES,false)), Some(shortcut));
            tested+=1;
        }
    }
    println!("R1 roundtrip {} available palette chords",tested);
    for bad in ["Alt+P+Q","Shift+Shift+J","Ctrl+Ctrl+J","Alt+Alt+J","Alt++J","Meta+J",""]{
        assert!(parse_shortcut(bad).is_none(),"{bad}");
    }
    let mut draft=ed.keymap.edit();
    let idx = draft.bindings.iter().position(|b|b.action==Action::Palette).unwrap();
    draft.bindings[idx].shortcut = parse_shortcut("Ctrl+Alt+Shift+F12").unwrap();
    ed.keymap.save(&draft.bindings,project).unwrap();
    let other=Session::create(&root.path().join("other")).unwrap();
    let saved=fs::read(&path).unwrap();
    let mut reload=Keymap::from_path(Ok(path.clone()),other.directory());
    assert_eq!(reload.hint(Action::Palette),"Ctrl+Alt+Shift+F12");
    assert!(reload.save(&defaults(),dir).is_err());
    assert_eq!(fs::read(&path).unwrap(),saved);
    fs::write(&path,"Floor=J\n").unwrap();
    assert!(reload.save(&defaults(),project).is_err());
    assert_eq!(fs::read(&path).unwrap(),b"Floor=J\n");
    for bad in ["Wall=E","Floor=J\nFloor=H","Wall=Ctrl+0","Not an action=J","Wall=Escape"] {
        fs::write(&path,bad).unwrap();
        let mut m=Keymap::from_path(Ok(path.clone()),project);
        assert!(m.path.is_err(),"{bad}");
        assert!(m.save(&defaults(),project).is_err());
        assert_eq!(fs::read(&path).unwrap(),bad.as_bytes());
    }
    fs::remove_file(&path).unwrap(); symlink(project.join("project.json"),&path).unwrap();
    assert!(reload.save(&defaults(),project).is_err());
    assert!(fs::symlink_metadata(&path).unwrap().is_symlink());
    let linked=root.path().join("linked"); symlink(project,&linked).unwrap();
    let mut linkedmap=Keymap::from_path(Ok(linked.join("bdrpg/shortcuts.conf")),project);
    assert!(linkedmap.save(&defaults(),project).is_err());
    assert_eq!(fs::read_dir(project).unwrap().count(),1);
    assert_eq!(fs::read(project.join("project.json")).unwrap(),bytes);
}
#[test]
fn r1_negative_ctrl0_conflict() {
    let mut draft=ShortcutDialog { bindings:defaults(),recording:Some(0),error:None };
    let ctx=egui::Context::default();
    for (m,key,owner) in [(Modifiers::COMMAND, Key::Num0,"zoom"),(Modifiers::NONE, Key::P,"Palette"),(Modifiers::NONE, Key::C,"Clear")] {
        ctx.run_ui(input(m,key), |ui| draft.capture(ui.ctx())).drop_without_applying_deltas();
        assert!(draft.error.as_ref().unwrap().contains(owner));
        assert_eq!(draft.recording,Some(0));
        assert!(draft.bindings==defaults());
    }
    ctx.run_ui(input(Modifiers::NONE,Key::Escape), |ui|draft.capture(ui.ctx())).drop_without_applying_deltas();
    assert_eq!(draft.recording,None); assert!(draft.error.is_none());
}
