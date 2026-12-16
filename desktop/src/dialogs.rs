mod copy;
mod wall_height;

use crate::shortcuts::ShortcutDialog;
use crate::Editor;
use bdrpg::project::MapId;
use bdrpg::storage::SaveError;
use bevy::tasks::{IoTaskPool, Task};
use bevy::window::RawHandleWrapper;
use bevy_egui::egui::{self, Key, TextEdit};
use editor_model::Session;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

type FolderResult = Result<Option<PathBuf>, String>;

pub enum Dialog {
    CreateCopy(copy::NewCopy),
    CopySyncWarning {
        heading: &'static str,
        note: String,
    },
    Shortcuts(ShortcutDialog),
    ChooseFolder(Purpose),
    Picking {
        purpose: Purpose,
        task: Task<FolderResult>,
    },
    Path {
        purpose: Purpose,
        text: String,
        error: Option<String>,
        focus: bool,
    },
    Unsaved(After),
    Replace(PathBuf),
    Recover {
        directory: PathBuf,
        problem: String,
        then: Option<After>,
        save_as: bool,
    },
    Delete(MapId),
    WallHeight(wall_height::Draft),
    /// Cutting or deleting a selection would remove records beyond it.
    RemoveSelection {
        selection: editor_model::Selection,
        removal: editor_model::Removal,
        cut: bool,
    },
}

#[derive(Clone, Copy)]
pub enum Purpose {
    New,
    Open,
    SaveAs,
}

impl Purpose {
    fn title(self) -> &'static str {
        match self {
            Self::New => "New project",
            Self::Open => "Open project",
            Self::SaveAs => "Save project as",
        }
    }

    fn verb(self) -> &'static str {
        match self {
            Self::New => "Create",
            Self::Open => "Open",
            Self::SaveAs => "Save",
        }
    }
}

/// What closes the current project once its unsaved changes are settled.
pub enum After {
    Quit,
    New(PathBuf),
    Open(PathBuf),
}

fn project_directory(editor: &Editor) -> PathBuf {
    std::path::absolute(editor.session.directory())
        .unwrap_or_else(|_| editor.session.directory().into())
}

pub fn ask_folder(editor: &mut Editor, purpose: Purpose) {
    editor.session.cancel_stroke();
    if matches!(purpose, Purpose::SaveAs) && editor.session.needs_copy() {
        return copy::ask(editor, None);
    }
    editor.dialog = Some(Dialog::ChooseFolder(purpose));
}

fn start_picker(
    parent: Option<RawHandleWrapper>,
    editor: &Editor,
    purpose: Purpose,
) -> Task<FolderResult> {
    let directory = project_directory(editor);
    let start = match purpose {
        Purpose::SaveAs => directory,
        Purpose::New | Purpose::Open => directory.parent().unwrap_or(&directory).to_path_buf(),
    };
    IoTaskPool::get().spawn(crate::folder_picker::pick(
        purpose.title(),
        purpose.verb(),
        start,
        parent,
    ))
}

struct Repaint(egui::Context);

impl Wake for Repaint {
    fn wake(self: Arc<Self>) {
        self.0.request_repaint();
    }
}

pub fn poll_folder(ctx: &egui::Context, editor: &mut Editor) {
    let Some(Dialog::Picking { purpose, task }) = &mut editor.dialog else {
        return;
    };
    let waker = Waker::from(Arc::new(Repaint(ctx.clone())));
    let Poll::Ready(result) = Pin::new(task).poll(&mut Context::from_waker(&waker)) else {
        return;
    };
    let purpose = *purpose;
    editor.dialog = None;
    match result {
        Ok(Some(path)) => submit_folder(editor, purpose, path),
        Ok(None) => {}
        Err(error) => ask_path(editor, purpose, Some(error)),
    }
}

fn ask_path(editor: &mut Editor, purpose: Purpose, error: Option<String>) {
    let directory = project_directory(editor);
    let text = match purpose {
        Purpose::SaveAs => directory.display().to_string(),
        Purpose::New | Purpose::Open => directory
            .parent()
            .map_or(String::new(), |parent| format!("{}/", parent.display())),
    };
    editor.dialog = Some(Dialog::Path {
        purpose,
        text,
        error,
        focus: true,
    });
}

/// Ask about unsaved changes first, when there are any.
pub fn request(editor: &mut Editor, after: After) {
    if editor.session.unsaved() {
        editor.dialog = Some(Dialog::Unsaved(after));
    } else {
        perform(editor, after);
    }
}

fn perform(editor: &mut Editor, after: After) {
    let (purpose, result, path) = match after {
        After::Quit => {
            editor.dialog = None;
            editor.quit = true;
            return;
        }
        After::New(path) => (Purpose::New, Session::create(&path), path),
        After::Open(path) => (Purpose::Open, Session::open(&path, None), path),
    };
    match result {
        Ok(session) => {
            editor.message = Some(match purpose {
                Purpose::New => format!("Created a project in {}", path.display()),
                _ => format!("Opened {}", path.display()),
            });
            editor.replace_session(session);
        }
        Err(err) => {
            editor.dialog = Some(Dialog::Path {
                purpose,
                text: path.display().to_string(),
                error: Some(err.to_string()),
                focus: true,
            })
        }
    }
}

pub fn save_current(editor: &mut Editor) {
    if editor.session.has_bound_copy() {
        return copy::save_inside(editor, None);
    }
    let directory = editor.session.directory().to_owned();
    save(editor, directory, false, None, false);
}

/// `save_as` reopens the Save As dialog with the error when the save changed nothing.
pub fn save(
    editor: &mut Editor,
    directory: PathBuf,
    preserve: bool,
    then: Option<After>,
    save_as: bool,
) {
    if editor.session.needs_copy() {
        return copy::ask(editor, then);
    }
    let result = if preserve {
        editor.session.save_preserving_unreadable(&directory)
    } else {
        editor.session.save_as(&directory)
    };
    editor.dialog = None;
    let (note, warning) = match result {
        Ok(kept) => {
            let mut note = format!("Saved {}", directory.display());
            if let Some(name) = kept.as_deref().and_then(Path::file_name) {
                note += &format!(". The old file is kept as {}", name.to_string_lossy());
            }
            (note, false)
        }
        Err(SaveError::AfterReplace(err)) => (
            format!("Saved, but the system could not confirm the file reached the disk: {err}"),
            true,
        ),
        Err(SaveError::Unreadable(unreadable)) => {
            editor.dialog = Some(Dialog::Recover {
                directory,
                problem: unreadable.to_string(),
                then,
                save_as,
            });
            return;
        }
        Err(SaveError::BeforeReplace(err)) => {
            let error = format!("Could not save, so nothing changed: {err}");
            if save_as {
                editor.dialog = Some(Dialog::Path {
                    purpose: Purpose::SaveAs,
                    text: directory.display().to_string(),
                    error: Some(error),
                    focus: true,
                });
            } else {
                editor.message = Some(error);
            }
            return;
        }
    };
    editor.message = Some(note.clone());
    // The session counts a replaced file as saved even when the disk sync is unconfirmed.
    let Some(then) = then.filter(|_| !editor.session.unsaved()) else {
        return;
    };
    if warning {
        perform_after_unsynced(editor, then, note);
    } else {
        perform(editor, then);
    }
}

/// Carry on after a save whose disk sync is unconfirmed, keeping the warning in view.
fn perform_after_unsynced(editor: &mut Editor, then: After, note: String) {
    editor.message = None;
    perform(editor, then);
    if editor.quit {
        eprintln!("{note}");
    } else {
        editor.message = Some(match editor.message.take() {
            Some(message) => format!("{note}. {message}"),
            None => note,
        });
    }
}

fn submit_path(editor: &mut Editor, purpose: Purpose, text: String) {
    let path = expand_home(&text);
    if path.as_os_str().is_empty() {
        editor.dialog = Some(Dialog::Path {
            purpose,
            text,
            error: Some("Type a folder path".into()),
            focus: true,
        });
        return;
    }
    submit_folder(editor, purpose, path);
}

fn submit_folder(editor: &mut Editor, purpose: Purpose, path: PathBuf) {
    match purpose {
        Purpose::New => request(editor, After::New(path)),
        Purpose::Open => request(editor, After::Open(path)),
        Purpose::SaveAs if editor.session.holds_other_project(&path) => {
            editor.dialog = Some(Dialog::Replace(path))
        }
        Purpose::SaveAs => save(editor, path, false, None, true),
    }
}

fn expand_home(text: &str) -> PathBuf {
    let text = text.trim();
    match (text.strip_prefix('~'), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) if rest.is_empty() || rest.starts_with('/') => {
            PathBuf::from(home).join(rest.trim_start_matches('/'))
        }
        _ => PathBuf::from(text),
    }
}

fn folder_name(path: &Path) -> String {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.into());
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into(),
    )
}

#[derive(Clone, Copy, PartialEq)]
enum Choice {
    Accept,
    Discard,
    Cancel,
}

fn buttons(ui: &mut egui::Ui, accept: &str, discard: Option<&str>) -> Option<Choice> {
    let mut choice = None;
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui.button(accept).clicked() {
            choice = Some(Choice::Accept);
        }
        if let Some(discard) = discard {
            if ui.button(discard).clicked() {
                choice = Some(Choice::Discard);
            }
        }
        if ui.button("Cancel").clicked() {
            choice = Some(Choice::Cancel);
        }
    });
    choice
}

pub fn ask_wall_height(editor: &mut Editor, map: MapId) {
    if map == editor.session.map_id() {
        editor.session.cancel_stroke();
        let mm = editor.session.map().dungeon().dimensions().wall_height_mm;
        editor.dialog = Some(Dialog::WallHeight(wall_height::Draft::new(map, mm)));
    }
}

/// Escape or a click outside a dialog cancels it.
pub fn show(ctx: &egui::Context, editor: &mut Editor, parent: Option<&RawHandleWrapper>) {
    let Some(dialog) = editor.dialog.take() else {
        return;
    };
    let modal = egui::Modal::new(egui::Id::new("dialog"));
    let width = (ctx.content_rect().width() - 64.0).clamp(240.0, 460.0);
    match dialog {
        Dialog::CreateCopy(copy) => copy.show(ctx, editor, width),
        Dialog::CopySyncWarning { heading, note } => {
            let response = egui::Modal::new("copy_sync".into()).show(ctx, |ui| {
                ui.set_width(width);
                ui.heading(heading);
                ui.label(&note);
                ui.button("OK").clicked()
            });
            if !response.inner && !response.should_close() {
                editor.dialog = Some(Dialog::CopySyncWarning { heading, note });
            }
        }
        Dialog::Shortcuts(mut draft) => {
            if draft.show(ctx, modal, &mut editor.keymap, editor.session.directory()) {
                editor.dialog = Some(Dialog::Shortcuts(draft));
            }
        }
        Dialog::ChooseFolder(purpose) => {
            let task = start_picker(parent.cloned(), editor, purpose);
            editor.dialog = Some(Dialog::Picking { purpose, task });
            ctx.request_repaint();
        }
        Dialog::Picking { purpose, task } => {
            let response = modal.show(ctx, |ui| {
                ui.heading(purpose.title());
                ui.label("Waiting for the folder picker…");
                ui.button("Type a folder path").clicked()
            });
            if response.inner {
                ask_path(editor, purpose, None);
                ctx.request_repaint();
            } else if !response.should_close() {
                editor.dialog = Some(Dialog::Picking { purpose, task });
            }
        }
        Dialog::Path {
            purpose,
            mut text,
            error,
            focus,
        } => {
            let verb = purpose.verb();
            let mut choice = None;
            let response = modal.show(ctx, |ui| {
                ui.set_width(width);
                ui.heading(purpose.title());
                ui.label("Type the project's folder. ~ means your home folder.");
                let field = ui.add(TextEdit::singleline(&mut text).desired_width(f32::INFINITY));
                if focus {
                    field.request_focus();
                }
                if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    choice = Some(Choice::Accept);
                }
                if let Some(error) = &error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
                choice = buttons(ui, verb, None).or(choice);
            });
            match choice {
                Some(Choice::Accept) => submit_path(editor, purpose, text),
                None if !response.should_close() => {
                    editor.dialog = Some(Dialog::Path {
                        purpose,
                        text,
                        error,
                        focus: false,
                    })
                }
                _ => {}
            }
        }
        Dialog::Unsaved(after) => {
            let doing = match after {
                After::Quit => "quitting",
                After::New(_) => "creating a new project",
                After::Open(_) => "opening another project",
            };
            let project = folder_name(editor.session.directory());
            let mut choice = None;
            let response = modal.show(ctx, |ui| {
                ui.set_width(width);
                ui.heading("Save changes?");
                ui.label(format!(
                    "{project} has unsaved changes. Save them before {doing}?"
                ));
                choice = buttons(ui, "Save", Some("Discard"));
            });
            match choice {
                // A bound copy saves in place, as normal Save does, instead of asking for a new one.
                Some(Choice::Accept) if editor.session.has_bound_copy() => {
                    copy::save_inside(editor, Some(after));
                }
                Some(Choice::Accept) => {
                    let directory = editor.session.directory().to_path_buf();
                    save(editor, directory, false, Some(after), false);
                }
                Some(Choice::Discard) => perform(editor, after),
                None if !response.should_close() => editor.dialog = Some(Dialog::Unsaved(after)),
                _ => {}
            }
        }
        Dialog::Replace(directory) => {
            let mut choice = None;
            let response = modal.show(ctx, |ui| {
                ui.set_width(width);
                ui.heading("Replace project?");
                ui.label(format!(
                    "{} already holds a project. Saving here replaces its maps with this \
                     project's.",
                    directory.display()
                ));
                choice = buttons(ui, "Replace", None);
            });
            match choice {
                Some(Choice::Accept) => save(editor, directory, false, None, true),
                None if !response.should_close() => {
                    editor.dialog = Some(Dialog::Replace(directory))
                }
                _ => {}
            }
        }
        Dialog::Recover {
            directory,
            problem,
            then,
            save_as,
        } => {
            let mut choice = None;
            let response = modal.show(ctx, |ui| {
                ui.set_width(width);
                ui.heading("The project file can't be read");
                ui.label(&problem);
                ui.label(
                    "Saving would replace it. Keep a copy and save first copies it to \
                     project.unreadable-N.json beside it.",
                );
                choice = buttons(ui, "Keep a copy and save", None);
            });
            match choice {
                Some(Choice::Accept) => save(editor, directory, true, then, save_as),
                None if !response.should_close() => {
                    editor.dialog = Some(Dialog::Recover {
                        directory,
                        problem,
                        then,
                        save_as,
                    })
                }
                _ => {}
            }
        }
        Dialog::WallHeight(draft) => wall_height::show(ctx, modal, editor, draft),
        Dialog::Delete(id) => {
            let name = editor
                .session
                .project()
                .maps()
                .get(&id)
                .map_or(String::new(), |map| map.name.clone());
            let mut choice = None;
            let response = modal.show(ctx, |ui| {
                ui.set_width(width);
                ui.heading("Delete map?");
                ui.label(format!(
                    "Delete map {} \u{201c}{name}\u{201d}? It leaves the project file when you \
                     save, and you can't undo it.",
                    id.0
                ));
                choice = buttons(ui, "Delete", None);
            });
            match choice {
                Some(Choice::Accept) => {
                    if editor.session.delete_map(id) {
                        editor.message =
                            Some(format!("Deleted map {} \u{201c}{name}\u{201d}", id.0));
                        if editor.selected == id {
                            editor.selected = editor.session.map_id();
                        }
                    }
                }
                None if !response.should_close() => editor.dialog = Some(Dialog::Delete(id)),
                _ => {}
            }
        }
        Dialog::RemoveSelection {
            selection,
            removal,
            cut,
        } => {
            let verb = if cut { "Cut" } else { "Delete" };
            let mut choice = None;
            let (heading, body) = crate::selection::removal_question(&removal, cut);
            let response = modal.show(ctx, |ui| {
                ui.set_width(width);
                ui.heading(heading);
                ui.label(body);
                choice = buttons(ui, verb, None);
            });
            match choice {
                Some(Choice::Accept) => {
                    crate::selection::finish_removal(editor, selection, &removal, cut)
                }
                None if !response.should_close() => {
                    editor.dialog = Some(Dialog::RemoveSelection {
                        selection,
                        removal,
                        cut,
                    })
                }
                _ => editor.message = Some(format!("{verb} cancelled. Nothing changed")),
            }
        }
    }
}
