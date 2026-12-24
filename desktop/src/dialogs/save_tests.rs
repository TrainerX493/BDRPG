//! Saving a project from the editor: where it goes, what refuses it, and the warning after a save
//! whose disk sync is unconfirmed, which offers the pending Quit, New or Open (#225).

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

/// An unsaved edit at `x`, on a height between whole levels.
fn paint(session: &mut Session, x: u8) {
    session.elevation = Elevation::from_tenths(6).unwrap();
    session.begin_stroke((f32::from(x) + 0.5, 0.5));
    assert!(session.finish_stroke().unwrap());
}

fn editor(root: &Path) -> Editor {
    let mut editor = crate::shortcuts::tests::editor(root);
    paint(&mut editor.session, 0);
    editor
}

fn has_button(h: &Harness<'_, Editor>, label: &str) -> bool {
    h.query_by_role_and_label(Role::Button, label).is_some()
}

/// The warning is showing, with the buttons for `then` or OK alone.
fn assert_warning(h: &Harness<'_, Editor>, buttons: &[&str]) {
    assert!(
        matches!(h.state().dialog, Some(Dialog::Warning { .. })),
        "the warning must stay open until answered"
    );
    assert!(h.query_by_label("Project saved").is_some());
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
    save_current(h.state_mut(), None);
    h.run();
    assert_warning(&h, &["OK"]);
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
    assert_warning(&h, &["Quit", "Stay in the editor"]);
    let disk = Project::open(h.state().session.directory()).unwrap();
    let id = h.state().session.map_id();
    assert_eq!(
        disk.maps()[&id].dungeon(),
        h.state().session.map().dungeon()
    );

    click(&mut h, "Stay in the editor");
    assert!(h.state().dialog.is_none());
    assert!(!h.state().quit, "staying must not quit");

    paint(&mut h.state_mut().session, 1);
    save_before(&mut h, After::Quit);
    assert_warning(&h, &["Quit", "Stay in the editor"]);
    click(&mut h, "Quit");
    assert!(h.state().quit, "Quit carries on with the pending quit");
}

#[test]
fn escape_or_a_click_outside_the_warning_stays_in_the_editor() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let _fail = FailSync::on();
    save_before(&mut h, After::Quit);
    assert_warning(&h, &["Quit", "Stay in the editor"]);
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.state().dialog.is_none());
    assert!(!h.state().quit);

    paint(&mut h.state_mut().session, 1);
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
    assert_warning(&h, &["Open project", "Stay in this project"]);
    assert!(has_button(&h, "Stay in this project"));
    click(&mut h, "Stay in this project");
    assert!(h.state().dialog.is_none());
    assert_eq!(
        h.state().session.directory(),
        first,
        "staying keeps the project open"
    );

    paint(&mut h.state_mut().session, 1);
    save_before(&mut h, After::Open(other.clone()));
    click(&mut h, "Open project");
    assert_eq!(h.state().session.directory(), other);
    let message = h.state().message.as_deref().unwrap();
    assert!(
        message.starts_with("Saved ")
            && message.contains("could not confirm")
            && message.contains("Opened"),
        "the warning stays in the status bar: {message}"
    );

    paint(&mut h.state_mut().session, 1);
    let opened = h.state().session.directory().to_path_buf();
    save_before(&mut h, After::New(fresh.clone()));
    assert_warning(&h, &["Create project"]);
    assert!(h
        .query_by_label("Create the new project now, or stay in this one?")
        .is_some());
    click(&mut h, "Stay in this project");
    assert!(h.state().dialog.is_none());
    assert_eq!(h.state().session.directory(), opened);
    assert!(!fresh.exists(), "staying creates nothing");

    paint(&mut h.state_mut().session, 2);
    save_before(&mut h, After::New(fresh.clone()));
    click(&mut h, "Create project");
    assert_eq!(h.state().session.directory(), fresh);
    assert!(fresh.join("project.json").is_file());
}

#[test]
fn a_synced_save_still_carries_on_without_a_warning() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    save_current(h.state_mut(), None);
    h.run();
    assert!(h.state().dialog.is_none());
    paint(&mut h.state_mut().session, 1);
    save_before(&mut h, After::Quit);
    assert!(h.state().dialog.is_none());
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
    assert_warning(&h, &["OK"]);
    assert_eq!(h.state().session.directory(), target);
    assert!(target.join("project.json").is_file());
    click(&mut h, "OK");
    assert!(h.state().dialog.is_none());
}

#[test]
fn save_as_over_a_damaged_project_keeps_the_old_file_and_warns() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let target = root.path().join("damaged");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("project.json"), b"not a project").unwrap();
    submit_folder(h.state_mut(), Purpose::SaveAs, target.clone());
    h.run();
    assert!(h.query_by_label("The project file can't be read").is_some());
    let _fail = FailSync::on();
    click(&mut h, "Keep a copy and save");
    assert_warning(&h, &["OK"]);
    let warning = format!(
        "Saved {}. The old file is kept as project.unreadable-1.json, but the system could not \
         confirm the new file reached the disk: injected sync failure",
        target.display()
    );
    let Some(Dialog::Warning { note, .. }) = &h.state().dialog else {
        unreachable!("assert_warning saw it")
    };
    assert_eq!(note, &warning);
    assert_eq!(h.state().message.as_ref(), Some(&warning));
    assert_eq!(
        fs::read(target.join("project.unreadable-1.json")).unwrap(),
        b"not a project"
    );
    assert_saved(&h, &target);
}

#[test]
fn a_synced_save_over_a_damaged_project_names_the_kept_file_in_the_status_bar() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let target = root.path().join("damaged");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("project.json"), b"not a project").unwrap();
    // The first free name, not a file that was already there.
    fs::write(target.join("project.unreadable-1.json"), b"older").unwrap();
    submit_folder(h.state_mut(), Purpose::SaveAs, target.clone());
    h.run();
    click(&mut h, "Keep a copy and save");
    assert!(h.state().dialog.is_none());
    assert_eq!(
        h.state().message.as_deref(),
        Some(&*format!(
            "Saved {}. The old file is kept as project.unreadable-2.json",
            target.display()
        ))
    );
    assert_saved(&h, &target);
}

/// The save's own report raises the warning, not only the failure that the other tests inject.
#[test]
fn an_unconfirmed_sync_that_the_save_reports_shows_the_warning() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let report = SaveReport {
        kept: None,
        unsynced: Some(std::io::Error::other("reported sync failure")),
    };
    saved(h.state_mut(), report, Some(After::Quit));
    h.run();
    assert_warning(&h, &["Quit", "Stay in the editor"]);
    let message = h.state().message.as_deref().unwrap();
    assert!(message.ends_with("the new file reached the disk: reported sync failure"));
}

/// The open project is `folder`, and its file holds every edit.
fn assert_saved(h: &Harness<'_, Editor>, folder: &Path) {
    let session = &h.state().session;
    assert_eq!(session.directory(), folder);
    assert!(!session.unsaved());
    let disk = Project::open(folder).unwrap();
    assert_eq!(
        disk.maps()[&session.map_id()].dungeon(),
        session.map().dungeon()
    );
}

fn press_save(h: &mut Harness<'_, Editor>, from_menu: bool) {
    if from_menu {
        h.get_by_label("File").click();
        h.run();
        let label = format!(
            "Save {}",
            h.state().keymap.hint(crate::shortcuts::Action::Save)
        );
        h.get_by_label(&label).click();
    } else {
        h.key_press_modifiers(egui::Modifiers::CTRL | egui::Modifiers::COMMAND, Key::S);
    }
    h.run();
}

/// Rename the open map from another editor and save it there.
fn change_outside(folder: &Path) -> Vec<u8> {
    let mut other = Session::open(folder, None).unwrap();
    assert!(other.rename_map(other.map_id(), "Changed on disk"));
    other.save().unwrap();
    fs::read(folder.join("project.json")).unwrap()
}

#[test]
fn save_writes_every_height_in_place_and_keeps_history_and_selection() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let folder = h.state().session.directory().to_path_buf();
    h.get_by_label("Outliner").click();
    h.run();
    h.get_by_label("Tile Space #1   (0, 0)").click();
    h.run();
    let selection = h.state().canvas.inspection.current(&h.state().session);
    assert!(selection.is_some());
    for (x, from_menu) in [(1, true), (2, false)] {
        paint(&mut h.state_mut().session, x);
        let revision = h.state().session.revision();
        press_save(&mut h, from_menu);
        assert!(h.state().dialog.is_none(), "Save asks for nothing");
        assert_saved(&h, &folder);
        assert_eq!(h.state().session.revision(), revision);
        assert!(h.state().session.can_undo());
        assert_eq!(
            h.state().canvas.inspection.current(&h.state().session),
            selection
        );
    }
}

#[test]
fn a_save_over_a_project_changed_outside_warns_and_writes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let folder = h.state().session.directory().to_path_buf();
    let file = folder.join("project.json");
    let changed = change_outside(&folder);
    let pending = h.state().session.map().dungeon().clone();
    let revision = h.state().session.revision();
    let next = root.path().join("next");
    for case in ["menu", "key", "Save As here", "before New"] {
        match case {
            "menu" | "key" => press_save(&mut h, case == "menu"),
            "Save As here" => submit_folder(h.state_mut(), Purpose::SaveAs, folder.clone()),
            _ => save_before(&mut h, After::New(next.clone())),
        }
        h.run();
        assert!(h.query_by_label("Project not saved").is_some(), "{case}");
        assert!(h
            .query_by_label_contains("Use File > Save As to save them in a new folder.")
            .is_some());
        click(&mut h, "OK");
        assert!(h.state().dialog.is_none(), "{case}");
        let session = &h.state().session;
        assert_eq!(session.directory(), folder, "{case}");
        assert!(session.unsaved() && session.can_undo(), "{case}");
        assert_eq!(session.revision(), revision, "{case}");
        assert_eq!(session.map().dungeon(), &pending, "{case}");
        assert_eq!(fs::read(&file).unwrap(), changed, "{case}");
        assert!(!next.exists(), "{case}: the pending New must not run");
    }

    // The way out the warning names.
    let elsewhere = root.path().join("elsewhere");
    submit_folder(h.state_mut(), Purpose::SaveAs, elsewhere.clone());
    h.run();
    assert!(h.state().dialog.is_none());
    assert_saved(&h, &elsewhere);
    assert_eq!(fs::read(&file).unwrap(), changed);
}

#[test]
fn a_busy_project_keeps_the_edits_and_does_not_quit() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let folder = h.state().session.directory().to_path_buf();
    let before = fs::read(folder.join("project.json")).unwrap();
    let held = fs::File::open(&folder).unwrap();
    held.try_lock().unwrap();
    save_before(&mut h, After::Quit);
    assert!(h.state().dialog.is_none());
    assert!(!h.state().quit);
    assert!(h.state().session.unsaved());
    let message = h.state().message.as_deref().unwrap();
    assert!(
        message.contains("Another program is saving this project"),
        "{message}"
    );
    assert_eq!(fs::read(folder.join("project.json")).unwrap(), before);

    drop(held);
    save_before(&mut h, After::Quit);
    assert!(h.state().quit, "a clean save carries on to the quit");
    assert_saved(&h, &folder);
}

#[test]
fn a_project_from_an_earlier_version_is_neither_opened_nor_replaced() {
    let earlier = include_bytes!("../../../fixtures/earlier-project.json");
    let root = tempfile::tempdir().unwrap();
    let old = root.path().join("old");
    fs::create_dir(&old).unwrap();
    fs::write(old.join("project.json"), earlier).unwrap();
    let mut h = harness(editor(root.path()));
    let folder = h.state().session.directory().to_path_buf();
    perform(h.state_mut(), After::Open(old.clone()));
    h.run();
    assert!(h.query_by_label("Open project").is_some());
    assert!(h
        .query_by_label_contains("an earlier version of BDRPG saved this project")
        .is_some());
    click(&mut h, "Cancel");
    submit_folder(h.state_mut(), Purpose::SaveAs, old.clone());
    h.run();
    assert!(h.query_by_label("Save project as").is_some());
    assert!(h.query_by_label_contains("choose another folder").is_some());
    click(&mut h, "Cancel");
    assert_eq!(h.state().session.directory(), folder);
    assert!(h.state().session.unsaved());
    assert_eq!(fs::read(old.join("project.json")).unwrap(), earlier);
    assert_eq!(fs::read_dir(&old).unwrap().count(), 1);
}
