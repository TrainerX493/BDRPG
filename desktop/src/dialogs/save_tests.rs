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
                show(ui.ctx(), editor, None, false);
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
    // Read the prompt first: a Save As question ignores its button for half a second.
    h.run_steps(3);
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
    for earlier in [
        include_bytes!("../../../fixtures/earlier-project.json").as_slice(),
        include_bytes!("../../../fixtures/project-v2.json").as_slice(),
    ] {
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
}

/// Another project, made in `folder`, and the bytes of its file.
fn other_project(folder: &Path) -> Vec<u8> {
    Session::create(folder).unwrap();
    fs::read(folder.join("project.json")).unwrap()
}

fn choose_save_as(h: &mut Harness<'_, Editor>, folder: &Path) {
    submit_folder(h.state_mut(), Purpose::SaveAs, folder.into());
    h.run();
}

const REPLACE: [&str; 2] = ["Replace project?", "Replace"];
const RECOVER: [&str; 2] = ["The project file can't be read", "Keep a copy and save"];
const NOTHING: [&str; 2] = ["Save here?", "Save"];

/// Save As is asking `question`, `again` after what it asked about changed. Nothing is saved yet:
/// the folder holds `files` and the project stays where it was, with its edits.
fn assert_asks(
    h: &Harness<'_, Editor>,
    question: [&str; 2],
    again: bool,
    folder: &Path,
    files: &[(&str, &[u8])],
) {
    let [heading, accept] = question;
    for asked in [REPLACE, RECOVER, NOTHING] {
        let showing = h.query_by_label(asked[0]).is_some();
        assert_eq!(showing, asked == question, "{:?} for {heading:?}", asked[0]);
    }
    assert!(has_button(h, accept) && has_button(h, "Cancel"));
    let note = "Nothing was saved: this folder changed in the meantime.";
    assert_eq!(h.query_by_label(note).is_some(), again, "{heading}");
    assert_untouched(h, folder, files);
}

fn assert_untouched(h: &Harness<'_, Editor>, folder: &Path, files: &[(&str, &[u8])]) {
    let mut there: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .map(|entry| entry.unwrap())
        .map(|entry| {
            let name = entry.file_name().into_string().unwrap();
            (name, fs::read(entry.path()).unwrap())
        })
        .collect();
    there.sort();
    let files: Vec<_> = files
        .iter()
        .map(|&(name, bytes)| (name.to_string(), bytes.to_vec()))
        .collect();
    assert_eq!(there, files);
    let session = &h.state().session;
    assert_ne!(session.directory(), folder);
    assert!(session.unsaved() && session.can_undo());
}

#[test]
fn replace_asks_again_when_the_project_there_was_saved_meanwhile() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let target = root.path().join("theirs");
    let first = other_project(&target);
    choose_save_as(&mut h, &target);
    assert_asks(&h, REPLACE, false, &target, &[("project.json", &first)]);

    let newer = change_outside(&target);
    click(&mut h, "Replace");
    assert_asks(&h, REPLACE, true, &target, &[("project.json", &newer)]);
    let newest = {
        let mut other = Session::open(&target, None).unwrap();
        assert!(other.rename_map(other.map_id(), "Changed twice"));
        other.save().unwrap();
        fs::read(target.join("project.json")).unwrap()
    };
    click(&mut h, "Replace");
    assert_asks(&h, REPLACE, true, &target, &[("project.json", &newest)]);
    click(&mut h, "Cancel");
    assert!(h.state().dialog.is_none());
    assert_untouched(&h, &target, &[("project.json", &newest)]);

    // Asked about what is there now, and nothing changes it.
    choose_save_as(&mut h, &target);
    assert_asks(&h, REPLACE, false, &target, &[("project.json", &newest)]);
    click(&mut h, "Replace");
    assert!(h.state().dialog.is_none());
    assert_saved(&h, &target);
    assert_eq!(fs::read_dir(&target).unwrap().count(), 1);
}

/// The first gap of #163: the damaged file became a project before the press, which then replaced
/// it without a copy and without asking.
#[test]
fn keep_a_copy_asks_again_when_the_damaged_file_became_a_project() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let target = root.path().join("theirs");
    let whole = other_project(&target);
    let file = target.join("project.json");
    fs::write(&file, &whole[..50]).unwrap();
    choose_save_as(&mut h, &target);
    assert_asks(
        &h,
        RECOVER,
        false,
        &target,
        &[("project.json", &whole[..50])],
    );
    assert!(h
        .query_by_label_contains("project.json: the file is truncated")
        .is_some());

    fs::write(&file, &whole).unwrap();
    click(&mut h, "Keep a copy and save");
    assert_asks(&h, REPLACE, true, &target, &[("project.json", &whole)]);
    click(&mut h, "Replace");
    assert!(h.state().dialog.is_none());
    assert_saved(&h, &target);
    assert_eq!(fs::read_dir(&target).unwrap().count(), 1, "no copy of it");
}

#[test]
fn a_damaged_file_that_changed_is_asked_about_and_kept_as_it_is_now() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let target = root.path().join("theirs");
    let whole = other_project(&target);
    let file = target.join("project.json");
    choose_save_as(&mut h, &target);
    assert_asks(&h, REPLACE, false, &target, &[("project.json", &whole)]);
    for damaged in [&whole[..80], &whole[..50]] {
        fs::write(&file, damaged).unwrap();
        let accept = if h.query_by_label(REPLACE[0]).is_some() {
            REPLACE[1]
        } else {
            RECOVER[1]
        };
        click(&mut h, accept);
        assert_asks(&h, RECOVER, true, &target, &[("project.json", damaged)]);
    }
    click(&mut h, RECOVER[1]);
    assert!(h.state().dialog.is_none());
    assert_eq!(
        fs::read(target.join("project.unreadable-1.json")).unwrap(),
        &whole[..50]
    );
    assert_saved(&h, &target);
}

#[test]
fn a_question_about_a_file_that_is_gone_asks_before_saving_there() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let target = root.path().join("theirs");
    for (damaged, whole_folder) in [(false, false), (true, false), (false, true)] {
        fs::create_dir_all(&target).unwrap();
        let _ = fs::remove_file(target.join("project.json"));
        let whole = other_project(&target);
        let (question, bytes) = match damaged {
            true => (RECOVER, &whole[..50]),
            false => (REPLACE, &whole[..]),
        };
        fs::write(target.join("project.json"), bytes).unwrap();
        choose_save_as(&mut h, &target);
        assert_asks(&h, question, false, &target, &[("project.json", bytes)]);
        if whole_folder {
            fs::remove_dir_all(&target).unwrap();
        } else {
            fs::remove_file(target.join("project.json")).unwrap();
        }
        click(&mut h, question[1]);
        assert_asks(&h, NOTHING, true, &target, &[]);
        assert_eq!(target.exists(), !whole_folder, "asking makes no folder");
    }
    click(&mut h, "Save");
    assert!(h.state().dialog.is_none());
    assert_saved(&h, &target);
}

/// Save As found nothing in the folder and asked nothing, and then something was there.
#[test]
fn save_as_asks_about_a_project_that_appeared_before_it_saved() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let target = root.path().join("theirs");
    let whole = other_project(&target);
    save_as(h.state_mut(), target.clone(), Found::Nothing);
    h.run();
    assert_asks(&h, REPLACE, true, &target, &[("project.json", &whole)]);
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.state().dialog.is_none());
    assert_untouched(&h, &target, &[("project.json", &whole)]);

    fs::write(target.join("project.json"), &whole[..50]).unwrap();
    save_as(h.state_mut(), target.clone(), Found::Nothing);
    h.run();
    assert_asks(
        &h,
        RECOVER,
        true,
        &target,
        &[("project.json", &whole[..50])],
    );
}

#[test]
fn a_question_whose_folder_can_no_longer_be_saved_in_says_why() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    for (case, reason, earlier) in [
        (
            "earlier v1",
            "choose another folder",
            Some(include_bytes!("../../../fixtures/earlier-project.json").as_slice()),
        ),
        (
            "earlier v2",
            "choose another folder",
            Some(include_bytes!("../../../fixtures/project-v2.json").as_slice()),
        ),
        ("busy", "Another program is saving in that folder", None),
    ] {
        let target = root.path().join(case);
        let mut bytes = other_project(&target);
        choose_save_as(&mut h, &target);
        assert_asks(&h, REPLACE, false, &target, &[("project.json", &bytes)]);
        let folder = fs::File::open(&target).unwrap();
        if let Some(earlier) = earlier {
            bytes = earlier.to_vec();
            fs::write(target.join("project.json"), &bytes).unwrap();
        } else {
            folder.try_lock().unwrap();
        }
        click(&mut h, "Replace");
        assert!(h.query_by_label("Save project as").is_some(), "{case}");
        assert!(h.query_by_label_contains(reason).is_some(), "{case}");
        assert_untouched(&h, &target, &[("project.json", &bytes)]);
        click(&mut h, "Cancel");
    }
}

/// The open project's own folder and an empty one, where Save As asks nothing first.
#[test]
fn save_as_to_a_busy_folder_says_so_and_can_be_tried_again() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let own = h.state().session.directory().to_path_buf();
    let before = fs::read(own.join("project.json")).unwrap();
    let empty = root.path().join("empty");
    fs::create_dir(&empty).unwrap();
    for folder in [own.clone(), empty] {
        paint(&mut h.state_mut().session, 1 + u8::from(folder != own));
        let held = fs::File::open(&folder).unwrap();
        held.try_lock().unwrap();
        choose_save_as(&mut h, &folder);
        assert!(h.query_by_label("Save project as").is_some());
        assert!(h
            .query_by_label_contains("Another program is saving in that folder.")
            .is_some());
        assert!(h.state().session.unsaved());
        assert_eq!(h.state().session.directory(), own);
        if folder == own {
            assert_eq!(fs::read(own.join("project.json")).unwrap(), before);
        } else {
            assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
        }
        drop(held);
        click(&mut h, "Save");
        assert!(h.state().dialog.is_none());
        assert_saved(&h, &folder);
    }
}

/// A copy of an unreadable file can stay behind, so such a refusal doesn't say that nothing changed.
#[test]
fn a_refused_save_as_says_that_a_copy_may_be_left() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let own = h.state().session.directory().to_path_buf();
    choose_save_as(&mut h, &root.path().join("missing/new"));
    assert!(h.query_by_label("Save project as").is_some());
    h.get_by_label(
        "Could not save: No such file or directory (os error 2). No project was replaced, and your \
         edits are still open",
    );
    click(&mut h, "Cancel");

    let target = root.path().join("damaged");
    // A folder has the copy's name, so there can be no copy.
    fs::create_dir_all(target.join("project.unreadable-1.json")).unwrap();
    fs::write(target.join("project.json"), b"not a project").unwrap();
    choose_save_as(&mut h, &target);
    click(&mut h, "Keep a copy and save");
    assert!(h.query_by_label("Save project as").is_some());
    h.get_by_label(
        "Could not save: select a regular project file as the save destination. No project was \
         replaced, and your edits are still open. A copy of the old file may be left in the folder",
    );
    assert_eq!(
        fs::read(target.join("project.json")).unwrap(),
        b"not a project"
    );
    assert_eq!(h.state().session.directory(), own);
    assert!(h.state().session.unsaved());
}

/// The typed folder question, at 60 frames a second.
fn folder_question(root: &Path, target: &Path) -> Harness<'static, Editor> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1366., 768.))
        .with_step_dt(1. / 60.)
        .build_ui_state(
            |ui, editor| show(ui.ctx(), editor, None, false),
            editor(root),
        );
    ask_folder_path(&mut h, target);
    h
}

fn ask_folder_path(h: &mut Harness<'_, Editor>, target: &Path) {
    h.state_mut().ask(Dialog::Path {
        purpose: Purpose::SaveAs,
        text: target.display().to_string(),
        error: None,
        focus: true,
    });
    h.run();
}

fn button_rect(h: &Harness<'_, Editor>, label: &str) -> egui::Rect {
    h.get_by_role_and_label(Role::Button, label).rect()
}

/// Press at `pos`, and release `hold` frames later.
fn click_at(h: &mut Harness<'_, Editor>, pos: egui::Pos2, hold: usize) {
    for (pressed, frames) in [(true, hold), (false, 1)] {
        h.input_mut().events.extend([
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        h.run_steps(frames);
    }
}

/// Clicks in quick succession answer one dialog, not also the question that takes its place.
/// 0.4 s is how slow a double click may be on many desktops.
#[test]
fn a_double_click_answers_only_one_question() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("theirs");
    let first = other_project(&target);
    let mut h = folder_question(root.path(), &target);
    // Press after `wait` frames, and release `hold` frames later.
    let press = |h: &mut Harness<'_, Editor>, label, pos, wait, hold| {
        h.run_steps(wait);
        assert!(button_rect(h, label).contains(pos), "{label}");
        click_at(h, pos, hold);
    };
    // The next question is laid out before it shows, which takes two frames.
    for (wait, hold) in [(2, 1), (12, 1), (24, 1), (24, 12)] {
        let pos = button_rect(&h, "Save").center();
        press(&mut h, "Save", pos, 0, 1);
        press(&mut h, "Replace", pos, wait, hold);
        h.run_steps(2);
        assert_asks(&h, REPLACE, false, &target, &[("project.json", &first)]);
        ask_folder_path(&mut h, &target);
    }

    let pos = button_rect(&h, "Save").center();
    press(&mut h, "Save", pos, 0, 1);
    h.run_steps(60);
    let newer = change_outside(&target);
    // The question asked again has one more line, which moves its button down by half of that.
    let pos = button_rect(&h, "Replace").center_bottom() - egui::vec2(0., 3.);
    for wait in [0, 2, 20] {
        press(&mut h, "Replace", pos, wait, 1);
        h.run_steps(2);
        assert_asks(&h, REPLACE, true, &target, &[("project.json", &newer)]);
    }
    // The last press came 28 frames after the question appeared. At 32 the button works.
    press(&mut h, "Replace", pos, 0, 1);
    assert!(h.state().dialog.is_none());
    assert_saved(&h, &target);
}

/// An error makes the folder dialog taller than the question that takes its place. The second click
/// of a double click on its button then lands outside the question.
#[test]
fn a_double_click_does_not_close_the_question_that_it_brings_up() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("theirs");
    let bytes = other_project(&target);
    let files: [(&str, &[u8]); 1] = [("project.json", &bytes)];
    let mut h = folder_question(root.path(), &target);
    // Click Save, and return where that was.
    let save = |h: &mut Harness<'_, Editor>| {
        let busy = SaveError::BeforeReplace(std::io::ErrorKind::WouldBlock.into());
        refuse_save_as(h.state_mut(), target.clone(), busy, false);
        h.run();
        let pos = button_rect(h, "Save").center();
        click_at(h, pos, 1);
        pos
    };
    for (wait, hold) in [(2, 1), (24, 1), (24, 12)] {
        let pos = save(&mut h);
        h.run_steps(wait);
        assert!(button_rect(&h, "Replace").bottom() < pos.y);
        click_at(&mut h, pos, hold);
        h.run_steps(2);
        assert_asks(&h, REPLACE, false, &target, &files);
    }
    // Once there was time to read it, the same click closes it.
    let pos = save(&mut h);
    h.run_steps(32);
    click_at(&mut h, pos, 1);
    assert!(h.state().dialog.is_none());
    assert_untouched(&h, &target, &files);

    // Escape and Cancel need no wait.
    save(&mut h);
    h.run_steps(2);
    assert_asks(&h, REPLACE, false, &target, &files);
    h.key_press(Key::Escape);
    h.run_steps(1);
    assert!(h.state().dialog.is_none());
    // Not even in the frame of a click outside that is still too early.
    let pos = save(&mut h);
    h.run_steps(2);
    assert_asks(&h, REPLACE, false, &target, &files);
    h.key_down(Key::Escape);
    click_at(&mut h, pos, 0);
    assert!(h.state().dialog.is_none());
    save(&mut h);
    h.run_steps(2);
    let cancel = button_rect(&h, "Cancel").center();
    click_at(&mut h, cancel, 1);
    assert!(h.state().dialog.is_none());
    assert_untouched(&h, &target, &files);
}

#[test]
fn a_held_or_early_key_does_not_answer_a_save_as_question() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("theirs");
    let bytes = other_project(&target);
    let mut h = folder_question(root.path(), &target);
    // The keyboard repeats Enter for as long as it is held, even once Tab has chosen the button and
    // the question would take a new press.
    for press in 0..60 {
        if press == 20 {
            h.key_press(Key::Tab);
        }
        h.input_mut().events.push(egui::Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
    }
    assert_asks(&h, REPLACE, false, &target, &[("project.json", &bytes)]);
    let button = h.get_by_role_and_label(Role::Button, "Replace");
    assert!(button.is_focused());

    ask_folder_path(&mut h, &target);
    for key in [Key::Enter, Key::Tab, Key::Enter] {
        h.key_press(key);
        h.run_steps(2);
    }
    assert_asks(&h, REPLACE, false, &target, &[("project.json", &bytes)]);
    h.run_steps(24);
    h.key_press(Key::Enter);
    h.run_steps(2);
    assert!(h.state().dialog.is_none());
    assert_saved(&h, &target);
}

#[test]
fn new_project_is_refused_in_a_busy_or_taken_folder() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(editor(root.path()));
    let folder = h.state().session.directory().to_path_buf();
    let taken = root.path().join("taken");
    let bytes = other_project(&taken);
    let empty = root.path().join("empty");
    fs::create_dir(&empty).unwrap();
    let held = fs::File::open(&empty).unwrap();
    held.try_lock().unwrap();
    for (target, reason) in [
        (&taken, "taken: the folder already holds a project"),
        (&empty, "empty: another program is saving in this folder"),
    ] {
        perform(h.state_mut(), After::New(target.clone()));
        h.run();
        assert!(h.query_by_label("New project").is_some());
        assert!(h.query_by_label_contains(reason).is_some(), "{reason}");
        assert_eq!(h.state().session.directory(), folder);
        click(&mut h, "Cancel");
    }
    assert_untouched(&h, &taken, &[("project.json", &bytes)]);
    assert_untouched(&h, &empty, &[]);
}

#[test]
fn deferred_close_offers_a_choice_when_save_as_sync_is_unconfirmed() {
    use crate::close_tests::{app, close};
    let _fail = FailSync::on();
    for answer in [
        "Stay in the editor",
        "Escape",
        "Outside",
        "Quit",
        "Close after save",
    ] {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("copy");
        let mut h = harness(editor(root.path()));
        ask_folder_path(&mut h, &target);
        let mut app = app(h.into_state());
        if answer != "Close after save" {
            close(&mut app);
        }
        let mut h = harness(app.world_mut().remove_resource::<Editor>().unwrap());
        click(&mut h, "Save");
        if answer == "Close after save" {
            assert_warning(&h, &["OK"]);
        } else {
            assert_warning(&h, &["Quit", "Stay in the editor"]);
        }
        app.insert_resource(h.into_state());
        close(&mut app);
        close(&mut app);
        let mut h = harness(app.world_mut().remove_resource::<Editor>().unwrap());
        assert_warning(&h, &["Quit", "Stay in the editor"]);
        match answer {
            "Escape" | "Close after save" => {
                h.key_press(egui::Key::Escape);
                h.run();
            }
            "Outside" => click_at(&mut h, egui::pos2(4., 760.), 1),
            button => click(&mut h, button),
        }
        app.insert_resource(h.into_state());
        app.update();
        let e = app.world().resource::<Editor>();
        assert!(e.dialog.is_none());
        assert_eq!(e.quit, answer == "Quit");
        assert_eq!(e.session.directory(), target);
        assert_eq!(
            Project::open(&target).unwrap().maps()[&e.session.map_id()].dungeon(),
            e.session.map().dungeon()
        );
    }
}

#[test]
fn close_cannot_override_the_choice_to_switch_projects_or_stay() {
    use crate::close_tests::{app, close};
    let _fail = FailSync::on();
    for create in [false, true] {
        for close_before_save in [false, true] {
            for stay in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let target = root.path().join("target");
                let (after, proceed) = if create {
                    (After::New(target.clone()), "Create project")
                } else {
                    Session::create(&target).unwrap();
                    (After::Open(target.clone()), "Open project")
                };
                let mut editor = editor(root.path());
                let original = editor.session.directory().to_path_buf();
                request(&mut editor, after);
                let mut app = app(editor);
                if close_before_save {
                    close(&mut app);
                }
                let mut h = harness(app.world_mut().remove_resource::<Editor>().unwrap());
                click(&mut h, "Save");
                if !close_before_save {
                    app.insert_resource(h.into_state());
                    close(&mut app);
                    h = harness(app.world_mut().remove_resource::<Editor>().unwrap());
                }
                let choice = if stay {
                    "Stay in this project"
                } else {
                    proceed
                };
                click(&mut h, choice);
                app.insert_resource(h.into_state());
                app.update();
                let editor = app.world().resource::<Editor>();
                assert!(editor.dialog.is_none() && !editor.quit);
                assert_eq!(
                    editor.session.directory(),
                    if stay { original } else { target }
                );
            }
        }
    }
}
