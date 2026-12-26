include!("../../desktop/src/main.rs");
#[test]
fn close_while_warning() {
    use egui_kittest::{Harness,kittest::Queryable};
    let tmp = tempfile::tempdir().unwrap();
    let mut editor = shortcuts::tests::editor(tmp.path());
    editor.session.add_map("test").unwrap();
    dialogs::FAIL_SYNC.set(true);
    dialogs::save_current(&mut editor, Some(After::Quit));
    dialogs::FAIL_SYNC.set(false);
    assert!(matches!(editor.dialog,Some(Dialog::Warning {then:Some(After::Quit),..})));
    let mut app = App::new();
    app.insert_resource(editor).add_message::<WindowCloseRequested>().add_message::<RequestRedraw>().add_systems(Update,guard_close);
    for _ in 0..3 {
        for _ in 0..2 { app.world_mut().write_message(WindowCloseRequested {window:Entity::PLACEHOLDER}); }
        app.update();
    }
    let editor = app.world_mut().remove_resource::<Editor>().unwrap();
    assert!(!editor.quit);
    let mut h = Harness::builder().build_ui_state(|ui,editor|dialogs::show(ui.ctx(),editor,None),editor);
    h.run();
    h.get_by_role_and_label(egui::accesskit::Role::Button,"Stay in the editor").click();
    h.run();
    assert!(h.state().dialog.is_none());
    let spare = tempfile::tempdir().unwrap();
    app.insert_resource(std::mem::replace(h.state_mut(),shortcuts::tests::editor(spare.path())));
    app.update();
    app.update();
    let e=app.world().resource::<Editor>();
    assert!(!e.quit && e.dialog.is_none());
}
