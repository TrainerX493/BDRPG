//! A save whose disk sync is unconfirmed warns in a dialog, which offers the pending Quit,
//! New or Open (#225). Normal Save, Save inside a bound copy and Create copy all follow it.

use super::*;
use bdrpg::project::Project;
use bdrpg::spatial::Elevation;
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use std::fs;

struct FailSync;

impl FailSync {
    fn on() -> Self {
        FAIL_SYNC.set(true);
        Self
    }
}

impl Drop for FailSync {
    fn drop(&mut self) {
        FAIL_SYNC.set(false);
    }
}

fn harness(editor: Editor) -> Harness<'static, Editor> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1366., 768.))
        .build_ui_state(
            |ui, editor| {
                crate::shortcuts::route(ui.ctx(), editor);
                crate::workspace::show(ui, editor);
                show(ui.ctx(), editor, None);
            },
            editor,
        );
    h.run();
    h
}

/// An unsaved edit at `x`: a whole level, or a graded height that needs a new copy to save.
fn paint(session: &mut Session, x: u8, graded: bool) {
    session.elevation = Elevation::from_tenths(if graded { 6 } else { 10 }).unwrap();
    session.begin_stroke((f32::from(x) + 0.5, 0.5));
    assert!(session.finish_stroke().unwrap());
}

fn editor(root: &Path) -> Editor {
    let mut editor = crate::shortcuts::tests::editor(root);
    paint(&mut editor.session, 0, false);
    editor
}

fn has_button(h: &Harness<'_, Editor>, label: &str) -> bool {
    h.query_by_role_and_label(Role::Button, label).is_some()
}

/// The warning is showing, with the buttons for `then` or OK alone.
fn assert_warning(h: &Harness<'_, Editor>, heading: &str, buttons: &[&str]) {
    assert!(
        matches!(h.state().dialog, Some(Dialog::Warning { .. })),
        "the warning must stay open until answered"
    );
    assert!(h.query_by_label(heading).is_some(), "heading {heading}");
    assert!(h
        .query_all_by_label_contains("could not confirm")
        .next()
        .is_some());
    for label in [
        "OK",
        "Quit",
        "Stay in the editor",
        "Open project",
        "Create project",
    ] {
        assert_eq!(
            has_button(h, label),
            buttons.contains(&label),
            "button {label}"
        );
    }
    assert!(h
        .state()
        .message
        .as_deref()
        .is_some_and(|message| message.contains("could not confirm")));
    assert!(!h.state().quit);
}

fn click(h: &mut Harness<'_, Editor>, label: &str) {
    h.get_by_role_and_label(Role::Button, label).click();
    h.run();
}

/// The unsaved-changes prompt's Save, for a pending action.
fn save_before(h: &mut Harness<'_, Editor>, after: After) {
    request(h.state_mut(), after);
    h.run();
    assert!(h.query_by_label("Save changes?").is_some());
    click(h, "Save");
}

#[test]
fn save_without_a_pending_action_shows_the_warning_alone() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let _fail = FailSync::on();
    save_current(h.state_mut());
    h.run();
    assert_warning(&h, "Project saved", &["OK"]);
    assert!(!h.state().session.unsaved(), "the file was replaced");
    click(&mut h, "OK");
    assert!(h.state().dialog.is_none());
    assert!(!h.state().quit);
}

#[test]
fn save_before_quitting_asks_whether_to_quit() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let _fail = FailSync::on();
    save_before(&mut h, After::Quit);
    assert_warning(&h, "Project saved", &["Quit", "Stay in the editor"]);
    let disk = Project::open(h.state().session.directory()).unwrap();
    let id = h.state().session.map_id();
    assert_eq!(
        disk.maps()[&id].dungeon(),
        h.state().session.map().dungeon()
    );

    click(&mut h, "Stay in the editor");
    assert!(h.state().dialog.is_none());
    assert!(!h.state().quit, "staying must not quit");

    paint(&mut h.state_mut().session, 1, false);
    save_before(&mut h, After::Quit);
    assert_warning(&h, "Project saved", &["Quit", "Stay in the editor"]);
    click(&mut h, "Quit");
    assert!(h.state().quit, "Quit carries on with the pending quit");
}

#[test]
fn escape_or_a_click_outside_the_warning_stays_in_the_editor() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let _fail = FailSync::on();
    save_before(&mut h, After::Quit);
    assert_warning(&h, "Project saved", &["Quit", "Stay in the editor"]);
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.state().dialog.is_none());
    assert!(!h.state().quit);

    paint(&mut h.state_mut().session, 1, false);
    save_before(&mut h, After::Quit);
    let outside = egui::pos2(4., 760.);
    h.input_mut().events.extend([
        egui::Event::PointerMoved(outside),
        egui::Event::PointerButton {
            pos: outside,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: outside,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]);
    h.run();
    assert!(h.state().dialog.is_none());
    assert!(!h.state().quit);
}

#[test]
fn save_before_opening_or_creating_offers_to_carry_on_or_stay() {
    let root = tempfile::tempdir().unwrap();
    let other = root.path().join("other");
    Session::create(&other).unwrap();
    let fresh = root.path().join("fresh");
    let mut h = harness(editor(root.path()));
    let first = h.state().session.directory().to_path_buf();
    let _fail = FailSync::on();

    save_before(&mut h, After::Open(other.clone()));
    assert_warning(
        &h,
        "Project saved",
        &["Open project", "Stay in this project"],
    );
    assert!(has_button(&h, "Stay in this project"));
    click(&mut h, "Stay in this project");
    assert!(h.state().dialog.is_none());
    assert_eq!(
        h.state().session.directory(),
        first,
        "staying keeps the project open"
    );

    paint(&mut h.state_mut().session, 1, false);
    save_before(&mut h, After::Open(other.clone()));
    click(&mut h, "Open project");
    assert_eq!(h.state().session.directory(), other);
    let message = h.state().message.as_deref().unwrap();
    assert!(
        message.starts_with("Saved, but the system could not confirm")
            && message.contains("Opened"),
        "the warning stays in the status bar: {message}"
    );

    paint(&mut h.state_mut().session, 1, false);
    let opened = h.state().session.directory().to_path_buf();
    save_before(&mut h, After::New(fresh.clone()));
    assert_warning(&h, "Project saved", &["Create project"]);
    assert!(h
        .query_by_label("Create the new project now, or stay in this one?")
        .is_some());
    click(&mut h, "Stay in this project");
    assert!(h.state().dialog.is_none());
    assert_eq!(h.state().session.directory(), opened);
    assert!(!fresh.exists(), "staying creates nothing");

    paint(&mut h.state_mut().session, 2, false);
    save_before(&mut h, After::New(fresh.clone()));
    click(&mut h, "Create project");
    assert_eq!(h.state().session.directory(), fresh);
    assert!(fresh.join("project.json").is_file());
}

#[test]
fn a_synced_save_still_carries_on_without_a_warning() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    save_current(h.state_mut());
    h.run();
    assert!(h.state().dialog.is_none());
    paint(&mut h.state_mut().session, 1, false);
    save_before(&mut h, After::Quit);
    assert!(h.state().dialog.is_none());
    assert!(h.state().quit);
}

/// Save asks for a new copy of a project with heights between tenths.
fn create_copy(h: &mut Harness<'_, Editor>, folder: &Path) {
    h.run();
    assert!(h.query_by_label("Save a new copy").is_some());
    h.get_by_role(Role::TextInput)
        .type_text(folder.to_str().unwrap());
    h.run();
    click(h, "Create copy");
}

#[test]
fn create_copy_without_a_pending_action_shows_the_warning_alone() {
    let root = tempfile::tempdir().unwrap();
    let mut editor = editor(root.path());
    paint(&mut editor.session, 1, true);
    let mut h = harness(editor);
    let folder = root.path().join("copy");
    let _fail = FailSync::on();
    save_current(h.state_mut());
    create_copy(&mut h, &folder);
    assert_warning(&h, "Copy created", &["OK"]);
    assert_eq!(h.state().session.directory(), folder);
    click(&mut h, "OK");
    assert!(h.state().dialog.is_none());
    assert!(!h.state().quit);
}

#[test]
fn create_copy_before_quitting_asks_whether_to_quit() {
    for quit in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut editor = editor(root.path());
        paint(&mut editor.session, 1, true);
        let mut h = harness(editor);
        let folder = root.path().join("copy");
        let _fail = FailSync::on();
        save_before(&mut h, After::Quit);
        create_copy(&mut h, &folder);
        assert_warning(&h, "Copy created", &["Quit", "Stay in the editor"]);
        assert!(Project::open_with_copy(&folder).unwrap().2.is_some());
        click(&mut h, if quit { "Quit" } else { "Stay in the editor" });
        assert!(h.state().dialog.is_none());
        assert_eq!(h.state().quit, quit);
        assert_eq!(h.state().session.directory(), folder);
    }
}

#[test]
fn save_inside_a_bound_copy_warns_with_and_without_a_pending_action() {
    let root = tempfile::tempdir().unwrap();
    let mut editor = editor(root.path());
    paint(&mut editor.session, 1, true);
    let mut h = harness(editor);
    let folder = root.path().join("copy");
    save_current(h.state_mut());
    create_copy(&mut h, &folder);
    assert!(h.state().dialog.is_none());
    assert!(h.state().session.has_bound_copy());
    let _fail = FailSync::on();

    paint(&mut h.state_mut().session, 2, true);
    save_current(h.state_mut());
    h.run();
    assert_warning(&h, "Copy saved", &["OK"]);
    assert!(!h.state().session.unsaved());
    click(&mut h, "OK");
    assert!(h.state().dialog.is_none());

    paint(&mut h.state_mut().session, 3, true);
    save_before(&mut h, After::Quit);
    assert_warning(&h, "Copy saved", &["Quit", "Stay in the editor"]);
    let (disk, _, binding) = Project::open_with_copy(&folder).unwrap();
    assert!(binding.is_some());
    let id = h.state().session.map_id();
    assert_eq!(
        disk.maps()[&id].dungeon(),
        h.state().session.map().dungeon()
    );
    click(&mut h, "Stay in the editor");
    assert!(!h.state().quit);

    paint(&mut h.state_mut().session, 4, true);
    save_before(&mut h, After::Quit);
    click(&mut h, "Quit");
    assert!(h.state().quit);
}

#[test]
fn save_as_without_a_pending_action_shows_the_warning_alone() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("elsewhere");
    let mut h = harness(editor(root.path()));
    let _fail = FailSync::on();
    submit_folder(h.state_mut(), Purpose::SaveAs, target.clone());
    h.run();
    assert_warning(&h, "Project saved", &["OK"]);
    assert_eq!(h.state().session.directory(), target);
    assert!(target.join("project.json").is_file());
    click(&mut h, "OK");
    assert!(h.state().dialog.is_none());
}

#[test]
fn keep_a_copy_and_save_before_quitting_asks_whether_to_quit() {
    for quit in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut h = harness(editor(root.path()));
        let directory = h.state().session.directory().to_path_buf();
        fs::write(directory.join("project.json"), b"not a project").unwrap();
        let _fail = FailSync::on();
        save_before(&mut h, After::Quit);
        assert!(h.query_by_label("The project file can't be read").is_some());
        click(&mut h, "Keep a copy and save");
        assert_warning(&h, "Project saved", &["Quit", "Stay in the editor"]);
        assert_eq!(
            fs::read(directory.join("project.unreadable-1.json")).unwrap(),
            b"not a project"
        );
        assert!(Project::open(&directory).is_ok());
        click(&mut h, if quit { "Quit" } else { "Stay in the editor" });
        assert!(h.state().dialog.is_none());
        assert_eq!(h.state().quit, quit);
    }
}
