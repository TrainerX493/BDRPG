// Insert in workspace::tests immediately before the open_row_menu doc comment on a disposable copy.
// cargo test --manifest-path desktop/Cargo.toml --locked --offline -- i49_r1_name_history --test-threads=1 --nocapture
#[test]
fn i49_r1_name_history() {
    use crate::dialogs::{request, After};
    let mut wrong = Vec::new();
    for cross in [true, false] {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = tab_workspace(root.path(), scale);
            let rename = |h: &mut Harness<'static, Editor>, text: &str| {
                open_row_menu(h, 3);
                h.get_by_role_and_label(Role::Button, "Rename").click();
                h.run();
                h.get_by_role(Role::TextInput).type_text(text);
                h.run();
            };

            rename(&mut h, "First project");
            h.input_mut().time = Some(h.ctx.input(|i| i.time) + 3.);
            h.step();
            h.key_press(Key::Escape);
            h.run();
            assert_eq!(h.state().session.project().maps()[&MapId(3)].name, "Walk");
            assert!(!h.state().session.unsaved());
            if cross {
                let second = root.path().join("second");
                let mut fresh = Session::create(&second).unwrap();
                fresh.add_map("Harbor").unwrap();
                assert_eq!(fresh.add_map("Gate").unwrap(), MapId(3));
                assert!(fresh.delete_map(MapId(2)));
                fresh.save().unwrap();
                drop(fresh);
                request(h.state_mut(), After::Open(second.clone()));
                assert_eq!(h.state().session.directory(), second);
            }
            h.run_steps(90);
            let file = h.state().session.directory().join("project.json");
            let saved = std::fs::read(&file).unwrap();
            let expected = if cross { "Gate" } else { "Walk" };
            assert_eq!(h.state().session.project().maps()[&MapId(3)].name, expected);
            rename(&mut h, "Arch");
            h.key_press_modifiers(egui::Modifiers::CTRL | egui::Modifiers::COMMAND, Key::Z);
            h.run();
            let draft = h.get_by_role(Role::TextInput).value().unwrap();
            let row = h.get_by_label("1  Map 1").rect().center();
            queue_map_list_click(&mut h, row);
            h.run();
            let e = h.state();
            assert!(e.renaming.is_none());
            assert_eq!(e.session.map_id(), MapId(1));
            let name = &e.session.project().maps()[&MapId(3)].name;
            println!("cross={cross} scale={scale} original={expected:?} undo={draft:?} committed={name:?} dirty={}",e.session.unsaved());
            assert_eq!(std::fs::read(&file).unwrap(), saved);
            if cross && (draft != expected || name != expected || e.session.unsaved()) {
                wrong.push(scale);
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "foreign undo after project switch at {wrong:?}"
    );
}
