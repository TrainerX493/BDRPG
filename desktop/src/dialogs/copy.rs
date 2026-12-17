//! Publish a new copy to an unused name, or save only inside the already bound copy.
use super::{expand_home, After, Dialog, Editor};
use bdrpg::{project::CopySaveError, storage::CreateError};
use bevy_egui::egui;

pub struct NewCopy {
    text: String,
    error: Option<String>,
    focus: bool,
    then: Option<After>,
    graded: bool,
}

pub(super) fn ask(editor: &mut Editor, then: Option<After>) {
    editor.dialog = Some(Dialog::CreateCopy(NewCopy {
        text: String::new(),
        error: None,
        focus: true,
        then,
        graded: editor.session.project().requires_v3(),
    }));
}

/// `then` runs only once the copy holds every edit, as the normal Save path does.
pub(super) fn save_inside(editor: &mut Editor, then: Option<After>) {
    match editor.session.save_inside_copy() {
        Ok(None) => {
            editor.message = Some(format!("Saved {}", editor.session.directory().display()));
            if let Some(then) = then.filter(|_| !editor.session.unsaved()) {
                super::perform(editor, then);
            }
        }
        Ok(Some(err)) => {
            let note = format!(
                "Saved the copy in {}. The system could not confirm it reached disk: {err}",
                editor.session.directory().display()
            );
            match then.filter(|_| !editor.session.unsaved()) {
                Some(then) => super::perform_after_unsynced(editor, then, note),
                None => warn_unsynced(editor, "Copy saved", note),
            }
        }
        Err(CopySaveError::Changed) => {
            editor.message = Some(
                "This copy changed outside BDRPG. Not saved. Use Save As to keep your edits in a new folder."
                    .into(),
            );
            editor.dialog = Some(Dialog::CopyWarning {
                heading: "Copy not saved",
                note: "This copy changed outside BDRPG. Nothing was written. Your unsaved edits \
                       are still open. Choose Save As from the File menu to save your edits \
                       in a new folder."
                    .into(),
            });
        }
        Err(CopySaveError::NotSaved(err)) if err.kind() == std::io::ErrorKind::WouldBlock => {
            editor.message = Some("This copy is busy. Your edits are still open.".into());
        }
        Err(CopySaveError::NotSaved(err)) => {
            editor.message = Some(format!(
                "Could not save this copy. Your edits are still open: {err}"
            ));
        }
    }
}

fn warn_unsynced(editor: &mut Editor, heading: &'static str, note: String) {
    editor.message = Some(note.clone());
    editor.dialog = Some(Dialog::CopyWarning { heading, note });
}

impl NewCopy {
    pub(super) fn show(mut self, ctx: &egui::Context, editor: &mut Editor, width: f32) {
        let response = egui::Modal::new("new_project_copy".into()).show(ctx, |ui| {
            ui.set_width(width);
            ui.heading("Save a new copy");
            if self.graded {
                ui.strong("Older versions cannot open this copy.");
            } else {
                ui.label("This copy uses the earlier project format.");
            }
            ui.label(if self.then.is_some() {
                "The original stays unchanged."
            } else {
                "The original stays unchanged. You’ll continue editing the new copy."
            });
            ui.add_space(8.0);
            ui.label("Enter a new folder path inside an existing folder.");
            let path = ui.add(
                egui::TextEdit::singleline(&mut self.text)
                    .desired_width(f32::INFINITY)
                    .hint_text("New folder path"),
            );
            if self.focus {
                path.request_focus();
                self.focus = false;
            }
            if path.changed() {
                self.error = None;
            }
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.horizontal(|ui| {
                let create = ui.add_enabled(
                    !self.text.trim().is_empty(),
                    egui::Button::new("Create copy"),
                );
                (create.clicked(), ui.button("Cancel").clicked())
            })
            .inner
        });
        let (create, cancel) = response.inner;
        if cancel || response.should_close() {
            return;
        }
        if create {
            let directory = expand_home(&self.text);
            match editor.session.create_copy(&directory) {
                Ok(()) => {
                    editor.message = Some(format!("Created copy in {}", directory.display()));
                    if let Some(then) = self.then {
                        super::perform(editor, then);
                    }
                    return;
                }
                Err(CreateError::NotCreated(err)) => {
                    self.error = Some(format!("Copy not created: {err}"));
                    self.focus = true;
                }
                Err(CreateError::CreatedButUnsynced(err)) => {
                    let note = format!(
                        "The copy exists in {}. The system could not confirm the folder reached disk: {err}",
                        directory.display()
                    );
                    warn_unsynced(editor, "Copy created", note);
                    return;
                }
            }
        }
        editor.dialog = Some(Dialog::CreateCopy(self));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use crate::shortcuts::Action;
    use bdrpg::project::Project;
    use bdrpg::spatial::Elevation;
    use editor_model::Session;
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;
    use std::fs;
    use std::path::Path;

    fn harness(editor: Editor, scale: f32) -> Harness<'static, Editor> {
        let mut h = Harness::builder()
            .with_size(egui::vec2(1366., 768.) / scale)
            .with_pixels_per_point(scale)
            .build_ui_state(
                |ui, editor| {
                    crate::shortcuts::route(ui.ctx(), editor);
                    crate::workspace::show(ui, editor);
                    super::super::show(ui.ctx(), editor, None);
                },
                editor,
            );
        h.run();
        h
    }

    fn paint(session: &mut Session, x: u8, ticks: i32) {
        session.elevation = Elevation::from_tenths(ticks).unwrap();
        session.begin_stroke((f32::from(x) + 0.5, 0.5));
        assert!(session.finish_stroke().unwrap());
    }

    fn create_graded_copy(h: &mut Harness<'_, Editor>, path: &Path) {
        Action::Save.run(h.state_mut());
        h.run();
        assert!(h
            .query_by_label("Older versions cannot open this copy.")
            .is_some());
        h.get_by_role(Role::TextInput)
            .type_text(path.to_str().unwrap());
        h.run();
        h.get_by_label("Create copy").click();
        h.run();
        assert!(h.state().dialog.is_none());
        assert_eq!(h.state().session.directory(), path);
        assert!(!h.state().session.unsaved());
    }

    fn save_copy(h: &mut Harness<'_, Editor>) {
        h.key_press_modifiers(
            egui::Modifiers::CTRL | egui::Modifiers::COMMAND,
            egui::Key::S,
        );
        h.run();
    }

    fn save_from_menu(h: &mut Harness<'_, Editor>) {
        h.get_by_label("File").click();
        h.run();
        let label = format!("Save {}", h.state().keymap.hint(Action::Save));
        h.get_by_label(&label).click();
        h.run();
    }

    fn bind_graded_copy(editor: &mut Editor, folder: &Path) {
        let (_, warning) = editor.session.project().create_graded_copy(folder).unwrap();
        assert!(warning.is_none());
        editor.replace_session(Session::open(folder, None).unwrap());
        assert!(editor.session.has_bound_copy());
    }

    fn dismiss_changed_copy_warning(h: &mut Harness<'_, Editor>) {
        h.run();
        assert!(h.query_by_label("Copy not saved").is_some());
        assert!(h
            .query_by_label(
                "This copy changed outside BDRPG. Nothing was written. Your unsaved edits \
                 are still open. Choose Save As from the File menu to save your edits \
                 in a new folder."
            )
            .is_some());
        h.get_by_label("OK").click();
        h.run();
        assert!(h.state().dialog.is_none());
    }

    fn assert_saved_copy(h: &Harness<'_, Editor>, folder: &Path) {
        assert!(
            h.state().dialog.is_none(),
            "normal Save must not ask for a new folder"
        );
        let session = &h.state().session;
        assert_eq!(session.directory(), folder);
        assert!(
            !session.unsaved(),
            "normal Save must update the saved snapshot"
        );
        let (disk, v3, binding) = Project::open_with_copy(folder).unwrap();
        assert!(
            v3 && binding.is_some(),
            "the saved copy must stay recognized"
        );
        assert_eq!(
            disk.maps()[&session.map_id()].dungeon(),
            session.map().dungeon()
        );
    }

    #[test]
    fn marked_graded_copy_uses_normal_save_repeatedly_and_after_reopen() {
        for scale in [1.0, 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut editor = crate::shortcuts::tests::editor(root.path());
            let original = editor.session.directory().join("project.json");
            let bytes = fs::read(&original).unwrap();
            paint(&mut editor.session, 0, 6);
            let folder = root.path().join("grade");
            let mut h = harness(editor, scale);
            create_graded_copy(&mut h, &folder);

            h.get_by_label("Outliner").click();
            h.run();
            h.get_by_label("Tile Space #1   (0, 0)").click();
            h.run();
            let selection = h.state().canvas.inspection.current(&h.state().session);
            assert!(selection.is_some());
            for (x, ticks) in [(1, 12), (2, -6)] {
                paint(&mut h.state_mut().session, x, ticks);
                let revision = h.state().session.revision();
                if x == 1 {
                    save_from_menu(&mut h);
                } else {
                    save_copy(&mut h);
                }
                assert_saved_copy(&h, &folder);
                assert_eq!(h.state().session.revision(), revision);
                assert!(h.state().session.can_undo());
                assert_eq!(
                    h.state().canvas.inspection.current(&h.state().session),
                    selection
                );
                assert_eq!(fs::read(&original).unwrap(), bytes);
            }

            // Save remains inside this marked folder after the grades disappear.
            for _ in 0..3 {
                assert!(h.state_mut().session.undo());
            }
            assert!(!h.state().session.project().requires_v3());
            assert!(h.state().session.unsaved());
            save_copy(&mut h);
            assert_saved_copy(&h, &folder);
            assert!(h.state().session.can_redo());

            let reopened = Session::open(&folder, None).unwrap();
            assert!(!reopened.project().requires_v3());
            h.state_mut().replace_session(reopened);
            paint(&mut h.state_mut().session, 0, 0);
            save_copy(&mut h);
            assert_saved_copy(&h, &folder);
            assert_eq!(fs::read(&original).unwrap(), bytes);
        }
    }

    #[test]
    fn file_save_warns_and_keeps_edits_when_bound_copy_changed_outside() {
        for scale in [1.0, 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut editor = crate::shortcuts::tests::editor(root.path());
            let original = editor.session.directory().join("project.json");
            let bytes = fs::read(&original).unwrap();
            paint(&mut editor.session, 0, 6);
            let folder = root.path().join("grade");
            // The peer opens the same explicitly created fixture before this session edits it.
            bind_graded_copy(&mut editor, &folder);
            let (mut other, _, mut binding) = Project::open_with_copy(&folder).unwrap();
            let active = editor.session.map_id();
            assert!(other.rename_map(active, "Changed on disk".into()));

            let mut h = harness(editor, scale);
            paint(&mut h.state_mut().session, 1, 12);
            let pending = h.state().session.map().dungeon().clone();
            let revision = h.state().session.revision();
            assert!(other
                .save_inside_copy(binding.as_mut().unwrap())
                .unwrap()
                .is_none());
            let file = folder.join("project.json");
            let changed = fs::read(&file).unwrap();

            for from_menu in [true, false] {
                if from_menu {
                    save_from_menu(&mut h);
                } else {
                    save_copy(&mut h);
                }
                assert_eq!(fs::read(&file).unwrap(), changed);
                dismiss_changed_copy_warning(&mut h);
                assert_eq!(h.state().session.directory(), folder);
                assert!(h.state().session.unsaved() && h.state().session.can_undo());
                assert_eq!(h.state().session.revision(), revision);
                assert_eq!(h.state().session.map().dungeon(), &pending);
                assert_eq!(fs::read(&file).unwrap(), changed);
                assert_eq!(fs::read(&original).unwrap(), bytes);
            }

            // No automatic reload. A deliberate fresh open knows about the newer map name.
            let fresh = Session::open(&folder, None).unwrap();
            assert_eq!(fresh.map().name, "Changed on disk");
            assert_ne!(fresh.map().dungeon(), &pending);
            h.state_mut().replace_session(fresh);
            paint(&mut h.state_mut().session, 2, -6);
            save_copy(&mut h);
            assert_saved_copy(&h, &folder);
            assert_eq!(fs::read(&original).unwrap(), bytes);
        }
    }

    #[test]
    fn unsaved_prompt_saves_a_marked_graded_copy_in_place_before_quitting() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        paint(&mut editor.session, 0, 6);
        let folder = root.path().join("grade");
        let mut h = harness(editor, 1.0);
        create_graded_copy(&mut h, &folder);
        paint(&mut h.state_mut().session, 1, -6);
        let pending = h.state().session.map().dungeon().clone();
        let active = h.state().session.map_id();
        let file = folder.join("project.json");
        let before = fs::read(&file).unwrap();

        // A busy copy keeps the edits and does not quit.
        let held = fs::File::open(&folder).unwrap();
        held.try_lock().unwrap();
        super::super::request(h.state_mut(), After::Quit);
        h.run();
        h.get_by_label("Save").click();
        h.run();
        assert!(
            h.state().dialog.is_none(),
            "no new-copy prompt for a bound copy"
        );
        assert!(!h.state().quit);
        assert!(h.state().session.unsaved());
        assert!(h
            .state()
            .message
            .as_deref()
            .unwrap()
            .contains("copy is busy"));
        assert_eq!(fs::read(&file).unwrap(), before);

        drop(held);
        super::super::request(h.state_mut(), After::Quit);
        h.run();
        h.get_by_label("Save").click();
        h.run();
        assert!(
            h.state().dialog.is_none(),
            "no new-copy prompt for a bound copy"
        );
        assert!(h.state().quit, "a clean save carries on to the quit");
        assert!(!h.state().session.unsaved());
        let (disk, v3, binding) = Project::open_with_copy(&folder).unwrap();
        assert!(v3 && binding.is_some());
        assert_eq!(disk.maps()[&active].dungeon(), &pending);
    }

    #[test]
    fn unsaved_prompt_warns_without_running_pending_new_when_bound_copy_changed() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        paint(&mut editor.session, 0, 6);
        let folder = root.path().join("grade");
        bind_graded_copy(&mut editor, &folder);
        let mut h = harness(editor, 1.0);
        paint(&mut h.state_mut().session, 1, -6);
        let pending = h.state().session.map().dungeon().clone();

        // Another session saves the same copy first.
        let (mut other, _, mut binding) = Project::open_with_copy(&folder).unwrap();
        let active = h.state().session.map_id();
        assert!(other.rename_map(active, "Changed on disk".into()));
        assert!(other
            .save_inside_copy(binding.as_mut().unwrap())
            .unwrap()
            .is_none());
        let file = folder.join("project.json");
        let changed = fs::read(&file).unwrap();

        let next = root.path().join("next");
        super::super::request(h.state_mut(), After::New(next.clone()));
        h.run();
        h.get_by_label("Save").click();
        h.run();
        assert!(!next.exists());
        assert_eq!(fs::read(&file).unwrap(), changed);
        dismiss_changed_copy_warning(&mut h);
        assert_eq!(
            h.state().session.directory(),
            folder,
            "the pending New must not run after dismissal either"
        );
        assert!(!next.exists());
        assert!(h.state().session.unsaved());
        assert_eq!(h.state().session.map().dungeon(), &pending);
        assert_eq!(fs::read(&file).unwrap(), changed);
    }

    #[test]
    fn unsaved_prompt_saves_a_marked_graded_copy_in_place_before_opening_another() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        let other = editor.session.directory().to_path_buf();
        paint(&mut editor.session, 0, 6);
        let folder = root.path().join("grade");
        let mut h = harness(editor, 1.0);
        create_graded_copy(&mut h, &folder);
        paint(&mut h.state_mut().session, 1, -6);
        let pending = h.state().session.map().dungeon().clone();
        let active = h.state().session.map_id();

        super::super::request(h.state_mut(), After::Open(other.clone()));
        h.run();
        h.get_by_label("Save").click();
        h.run();
        assert!(
            h.state().dialog.is_none(),
            "no new-copy prompt for a bound copy"
        );
        assert_eq!(
            h.state().session.directory(),
            other,
            "the pending Open runs"
        );
        let (disk, v3, binding) = Project::open_with_copy(&folder).unwrap();
        assert!(v3 && binding.is_some());
        assert_eq!(disk.maps()[&active].dungeon(), &pending);
    }

    #[test]
    fn marked_graded_copy_keeps_pending_edits_while_the_copy_is_busy() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        paint(&mut editor.session, 0, 6);
        let folder = root.path().join("grade");
        let mut h = harness(editor, 1.0);
        create_graded_copy(&mut h, &folder);
        paint(&mut h.state_mut().session, 1, -6);
        let pending = h.state().session.map().dungeon().clone();
        let revision = h.state().session.revision();
        let file = folder.join("project.json");
        let before = fs::read(&file).unwrap();

        let held = fs::File::open(&folder).unwrap();
        held.try_lock().unwrap();
        save_copy(&mut h);
        assert!(h.state().dialog.is_none());
        assert!(h
            .state()
            .message
            .as_deref()
            .unwrap()
            .contains("copy is busy"));
        assert!(h.state().session.unsaved() && h.state().session.can_undo());
        assert_eq!(h.state().session.revision(), revision);
        assert_eq!(h.state().session.map().dungeon(), &pending);
        assert_eq!(fs::read(&file).unwrap(), before);

        drop(held);
        save_copy(&mut h);
        assert_saved_copy(&h, &folder);
    }

    #[test]
    fn unmarked_graded_source_keeps_save_and_save_as_create_only() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        paint(&mut editor.session, 0, 6);
        editor.session.add_map("Whole map").unwrap();
        let unmarked = root.path().join("unmarked");
        editor.session.project().create_new(&unmarked).unwrap();
        let file = unmarked.join("project.json");
        let bytes = fs::read(&file).unwrap();
        let (_, v3, binding) = Project::open_with_copy(&unmarked).unwrap();
        assert!(v3 && binding.is_none());
        editor.replace_session(Session::open(&unmarked, None).unwrap());
        paint(&mut editor.session, 1, 12);
        let mut h = harness(editor, 1.0);
        for action in [Action::Save, Action::SaveAs] {
            action.run(h.state_mut());
            h.run();
            assert!(h.query_by_label("Save a new copy").is_some());
            h.get_by_role(Role::TextInput)
                .type_text(unmarked.to_str().unwrap());
            h.run();
            h.get_by_label("Create copy").click();
            h.run();
            assert!(h.query_by_label("Save a new copy").is_some());
            assert!(h.state().session.unsaved());
            assert_eq!(fs::read(&file).unwrap(), bytes);
            h.get_by_label("Cancel").click();
            h.run();
        }
    }

    #[test]
    fn graded_copy_requires_an_explicit_click_and_preserves_the_source_and_selection() {
        const WARNING: &str = "Older versions cannot open this copy.";
        for scale in [1.0, 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut editor = crate::shortcuts::tests::editor(root.path());
            let original = editor.session.directory().to_owned();
            let bytes = fs::read(original.join("project.json")).unwrap();
            editor.session.elevation = "0.6".parse().unwrap();
            editor.session.begin_stroke((0.5, 0.5));
            assert!(editor.session.finish_stroke().unwrap());
            let mut h = harness(editor, scale);
            h.get_by_label("Outliner").click();
            h.run();
            h.get_by_label("Tile Space #1   (0, 0)").click();
            h.run();
            let selection = |editor: &Editor| editor.canvas.inspection.current(&editor.session);
            let selected = selection(h.state());
            assert!(selected.is_some());
            Action::SaveAs.run(h.state_mut());
            h.run();
            assert!(h.query_by_label(WARNING).is_some());
            let missing = root.path().join("missing/grade");
            h.get_by(|node| node.role() == Role::TextInput && node.is_focused())
                .type_text(missing.to_str().unwrap());
            h.run();
            h.get_by_label("Create copy").click();
            h.run();
            let Some(Dialog::CreateCopy(draft)) = &h.state().dialog else {
                panic!("a failed publication should keep the new-copy form open");
            };
            assert_eq!(draft.text, missing.to_str().unwrap());
            assert!(draft
                .error
                .as_deref()
                .unwrap()
                .starts_with("Copy not created:"));
            assert!(!missing.exists());
            h.get_by_label("Cancel").click();
            h.run();
            assert!(h.state().dialog.is_none());
            assert_eq!(h.state().session.directory(), original);
            assert!(h.state().session.unsaved());
            assert_eq!(selection(h.state()), selected);

            Action::Save.run(h.state_mut());
            h.run();
            assert!(h.query_by_label(WARNING).is_some());
            let folder = root.path().join("grade");
            h.get_by(|node| node.role() == Role::TextInput && node.is_focused())
                .type_text(folder.to_str().unwrap());
            h.run();
            h.key_press(egui::Key::Enter);
            h.run();
            assert!(!folder.exists());
            h.get_by_label("Create copy").click();
            h.run();
            assert!(h.state().dialog.is_none());
            assert_eq!(h.state().session.directory(), folder);
            assert!(!h.state().session.unsaved());
            assert_eq!(selection(h.state()), selected);
            assert_eq!(fs::read(original.join("project.json")).unwrap(), bytes);
            let reopened = editor_model::Session::open(&folder, None).unwrap();
            assert_eq!(reopened.map().dungeon(), h.state().session.map().dungeon());

            Action::Undo.run(h.state_mut());
            assert!(!h.state().session.project().requires_v3());
            assert!(h.state().session.needs_copy());
            Action::SaveAs.run(h.state_mut());
            h.run();
            assert!(h.query_by_label(WARNING).is_none());
            assert!(h
                .query_by_label("This copy uses the earlier project format.")
                .is_some());
            h.get_by_label("Cancel").click();
            h.run();
            assert!(h.state().session.unsaved());
            assert!(h.state().session.can_redo());
        }
    }
}
