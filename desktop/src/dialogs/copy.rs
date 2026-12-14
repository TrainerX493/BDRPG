//! Graded projects publish once to an unused name, never to a chosen existing folder.
use super::{expand_home, After, Dialog, Editor};
use bdrpg::storage::CreateError;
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
                    editor.message = Some(note.clone());
                    editor.dialog = Some(Dialog::CopySyncWarning(note));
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
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;
    use std::fs;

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
            h.get_by_role(Role::TextInput)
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
            h.get_by_role(Role::TextInput)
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
