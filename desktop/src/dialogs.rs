pub(crate) mod wall_height;

use crate::shortcuts::ShortcutDialog;
use crate::Editor;
use bdrpg::project::{Found, MapId};
use bdrpg::storage::{SaveError, SaveReport};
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
    /// A warning to read first. With a pending Quit, New or Open, it offers to carry on with it
    /// or stay in the editor.
    Warning {
        saved: bool,
        note: String,
        then: Option<After>,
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
    /// Save As would replace what was `found` in `directory`, and replaces nothing else.
    SaveOver {
        directory: PathBuf,
        found: Found,
        /// The folder changed since the last look, so that save wrote nothing.
        changed: bool,
        /// When the question was first drawn.
        shown: Option<f64>,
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

impl After {
    /// The question after a warning, and the buttons that carry on or stay.
    fn offer(&self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Quit => (
                "Quit now, or stay in the editor?",
                "Quit",
                "Stay in the editor",
            ),
            Self::New(_) => (
                "Create the new project now, or stay in this one?",
                "Create project",
                "Stay in this project",
            ),
            Self::Open(_) => (
                "Open the other project now, or stay in this one?",
                "Open project",
                "Stay in this project",
            ),
        }
    }
}

fn project_directory(editor: &Editor) -> PathBuf {
    std::path::absolute(editor.session.directory())
        .unwrap_or_else(|_| editor.session.directory().into())
}

pub fn ask_folder(editor: &mut Editor, purpose: Purpose) {
    editor.session.cancel_stroke();
    editor.ask(Dialog::ChooseFolder(purpose));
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
    editor.ask(Dialog::Path {
        purpose,
        text,
        error,
        focus: true,
    });
}

/// Ask about unsaved changes first, when there are any. A map name still being typed is one: the
/// window can close without its field losing the focus.
pub fn request(editor: &mut Editor, after: After) {
    crate::workspace::finish_rename(editor);
    if editor.session.unsaved() {
        editor.ask(Dialog::Unsaved(after));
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
        Err(err) => editor.ask(Dialog::Path {
            purpose,
            text: path.display().to_string(),
            error: Some(err.to_string()),
            focus: true,
        }),
    }
}

/// Save the open project where it is. `then` runs only once every edit is saved.
pub fn save_current(editor: &mut Editor, then: Option<After>) {
    editor.dialog = None;
    match editor.session.save() {
        Ok(report) => saved(editor, report, then),
        Err(SaveError::Changed) => warn_changed(editor),
        Err(err) => editor.message = Some(refusal(err, "this project", false)),
    }
}

/// Save As to `directory`: ask before replacing anything there, and ask again if that `changed`
/// before it was replaced.
fn offer_save_as(editor: &mut Editor, directory: PathBuf, changed: bool) {
    if editor.session.is_open_directory(&directory) {
        return match editor.session.save() {
            Ok(report) => saved(editor, report, None),
            Err(SaveError::Changed) => warn_changed(editor),
            Err(err) => refuse_save_as(editor, directory, err, false),
        };
    }
    match Found::look(&directory) {
        Ok(Found::Nothing) if !changed => save_as(editor, directory, Found::Nothing),
        Ok(found) => editor.ask(Dialog::SaveOver {
            directory,
            found,
            changed,
            shown: None,
        }),
        Err(err) => refuse_save_as(editor, directory, err, false),
    }
}

/// Replace exactly what was `found` in `directory`, as the user agreed.
fn save_as(editor: &mut Editor, directory: PathBuf, found: Found) {
    let copies = matches!(found, Found::Unreadable(..));
    match editor.session.save_as(&directory, found) {
        Ok(report) => saved(editor, report, None),
        Err(SaveError::Changed) => offer_save_as(editor, directory, true),
        Err(err) => refuse_save_as(editor, directory, err, copies),
    }
}

fn refuse_save_as(editor: &mut Editor, directory: PathBuf, err: SaveError, copies: bool) {
    editor.ask(Dialog::Path {
        purpose: Purpose::SaveAs,
        text: directory.display().to_string(),
        error: Some(refusal(err, "in that folder", copies)),
        focus: true,
    });
}

/// Why a save replaced nothing. One that `copies` an unreadable file first may have left the copy.
fn refusal(err: SaveError, busy: &str, copies: bool) -> String {
    match err {
        err if err.busy() => format!(
            "Another program is saving {busy}. Nothing changed, and your edits are still open"
        ),
        SaveError::BeforeReplace(err) => {
            let copy = if copies {
                ". A copy of the old file may be left in the folder"
            } else {
                ""
            };
            format!(
                "Could not save: {err}. No project was replaced, and your edits are still open{copy}"
            )
        }
        err => err.to_string(),
    }
}

fn warn_changed(editor: &mut Editor) {
    let note = "This project's folder or file changed outside BDRPG. Nothing was written. Your \
                unsaved edits are still open. Use File > Save As to save them in a new folder.";
    editor.message = Some("Not saved: the project changed outside BDRPG".into());
    editor.ask(Dialog::Warning {
        saved: false,
        note: note.into(),
        then: None,
    });
}

fn saved(editor: &mut Editor, report: SaveReport, then: Option<After>) {
    let mut note = format!("Saved {}", editor.session.directory().display());
    if let Some(name) = report.kept.as_deref().and_then(Path::file_name) {
        note += &format!(". The old file is kept as {}", name.to_string_lossy());
    }
    if let Some(err) = report.unsynced.or_else(sync_failure) {
        // "New", because a kept old file was synced before this one was written.
        note += &format!(", but the system could not confirm the new file reached the disk: {err}");
        return warn_unsynced(editor, note, then);
    }
    editor.message = Some(note);
    if let Some(then) = then {
        perform(editor, then);
    }
}

/// After any save whose disk sync is unconfirmed: the warning in a dialog, which offers the
/// pending Quit, New or Open, or the warning alone when nothing is pending.
fn warn_unsynced(editor: &mut Editor, note: String, then: Option<After>) {
    let pending_quit = std::mem::take(&mut editor.close_pending);
    editor.message = Some(note.clone());
    editor.ask(Dialog::Warning {
        saved: true,
        note,
        then: then.or(pending_quit.then_some(After::Quit)),
    });
}

#[cfg(test)]
thread_local! {
    /// Tests set this to put a failed final directory sync in place of a save that worked,
    /// as a test filesystem can't be made to fail one. The app never sets it.
    pub(crate) static FAIL_SYNC: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn sync_failure() -> Option<std::io::Error> {
    FAIL_SYNC
        .get()
        .then(|| std::io::Error::other("injected sync failure"))
}

#[cfg(not(test))]
fn sync_failure() -> Option<std::io::Error> {
    None
}

fn submit_path(editor: &mut Editor, purpose: Purpose, text: String) {
    let path = expand_home(&text);
    if path.as_os_str().is_empty() {
        editor.ask(Dialog::Path {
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
        Purpose::SaveAs => offer_save_as(editor, path, false),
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

/// How many seconds a Save As question ignores its button and clicks outside it, so that the second
/// click of a double click on the last dialog can't answer it before anyone has read it.
const UNREAD: f64 = 0.5;

/// Where and when the primary button went down.
#[derive(Clone, Copy)]
pub(crate) struct Press {
    /// The prompt on screen then.
    prompt: Option<u64>,
    pos: egui::Pos2,
    time: f64,
}

/// Tells a dialog button's own click from one that began elsewhere or on another prompt.
#[derive(Clone, Copy)]
pub(crate) struct Guard {
    /// The prompt being drawn.
    prompt: u64,
    /// A press held from an earlier frame.
    held: Option<Press>,
    /// The adapter rejected this mixed-input pass.
    adapter_interrupted: bool,
}

impl Guard {
    /// A pointer press and release must both be on this button and this prompt.
    pub(crate) fn clicked(self, response: &egui::Response) -> bool {
        !self.adapter_interrupted
            && crate::workspace::guarded_click(response, |input| {
                if !crate::workspace::primary_events_inside(&input.events, response.interact_rect) {
                    return false;
                }
                let first = input.events.iter().find_map(|event| match *event {
                    egui::Event::PointerButton {
                        button: egui::PointerButton::Primary,
                        pressed,
                        ..
                    } => Some(pressed),
                    _ => None,
                });
                // A frame that opens with the release of a press from an earlier frame
                // needs that press to have begun here. A full click on the button later in
                // the same frame is dropped too; losing a click is the safe failure.
                first != Some(false)
                    || self.held.is_some_and(|press| {
                        press.prompt == Some(self.prompt)
                            && response.interact_rect.contains(press.pos)
                    })
            })
    }

    pub(crate) fn button(self, ui: &mut egui::Ui, label: &str) -> bool {
        self.clicked(&ui.button(label))
    }

    /// The backdrop response can retain its previous pass's enabled rectangle.
    /// A real release on a rejected adapter pass must not dismiss this prompt.
    pub(crate) fn should_close<T>(self, response: &egui::ModalResponse<T>) -> bool {
        !self.adapter_interrupted && response.should_close()
    }
}

/// Remember where and when the primary press began, for its release in a later frame.
fn track_press(ctx: &egui::Context, editor: &mut Editor, drawn: Option<u64>) {
    ctx.input(|input| {
        for event in &input.events {
            match *event {
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    ..
                } => {
                    editor.prompt_press = pressed.then_some(Press {
                        prompt: drawn,
                        pos,
                        time: input.time,
                    })
                }
                egui::Event::WindowFocused(false) => editor.prompt_press = None,
                _ => {}
            }
        }
    });
}

fn buttons(ui: &mut egui::Ui, guard: Guard, accept: &str, discard: Option<&str>) -> Option<Choice> {
    let mut choice = None;
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if guard.button(ui, accept) {
            choice = Some(Choice::Accept);
        }
        if let Some(discard) = discard {
            if guard.button(ui, discard) {
                choice = Some(Choice::Discard);
            }
        }
        if guard.button(ui, "Cancel") {
            choice = Some(Choice::Cancel);
        }
    });
    choice
}

pub fn ask_wall_height(editor: &mut Editor, map: MapId) {
    if map == editor.session.map_id() {
        editor.session.cancel_stroke();
        let dims = editor.session.map().dungeon().dimensions();
        editor.ask(Dialog::WallHeight(wall_height::Draft::new(map, dims)));
    }
}

/// Escape or a click outside a dialog cancels it.
pub fn show(
    ctx: &egui::Context,
    editor: &mut Editor,
    parent: Option<&RawHandleWrapper>,
    adapter_interrupted: bool,
) {
    let drawn = editor.prompt_drawn.take();
    let held = editor.prompt_press;
    track_press(ctx, editor, drawn);
    let Some(dialog) = editor.dialog.take() else {
        return;
    };
    let prompt = editor.prompt;
    editor.prompt_drawn = Some(prompt);
    let guard = Guard {
        prompt,
        held,
        adapter_interrupted,
    };
    // A new prompt gets new widget IDs, so a press held on the last one can't click it.
    let id = egui::Id::new(("dialog", prompt));
    let modal = if adapter_interrupted {
        // An already-held release can still reach a modal widget, even
        // when raw input reports lost focus. Draw the same prompt and let
        // its field cancel any live composition, but disable its entire
        // area (including the backdrop) on this rejected adapter pass.
        egui::Modal::new(id).area(egui::Modal::default_area(id).enabled(false))
    } else {
        egui::Modal::new(id)
    };
    let width = (ctx.content_rect().width() - 64.0).clamp(240.0, 460.0);
    match dialog {
        Dialog::Warning { saved, note, then } => {
            let mut choice = None;
            let response = modal.show(ctx, |ui| {
                ui.set_width(width);
                ui.heading(if saved {
                    "Project saved"
                } else {
                    "Project not saved"
                });
                ui.label(&note);
                let Some(after) = &then else {
                    if guard.button(ui, "OK") {
                        choice = Some(Choice::Cancel);
                    }
                    return;
                };
                let (question, go, stay) = after.offer();
                ui.label(question);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if guard.button(ui, go) {
                        choice = Some(Choice::Accept);
                    }
                    if guard.button(ui, stay) {
                        choice = Some(Choice::Cancel);
                    }
                });
            });
            match (choice, then) {
                (Some(Choice::Accept), Some(then)) => {
                    perform(editor, then);
                    // The new or opened project's own message follows the warning.
                    if !editor.quit {
                        editor.message = Some(match editor.message.take() {
                            Some(message) => format!("{note}. {message}"),
                            None => note,
                        });
                    }
                }
                (None, then) if !guard.should_close(&response) => {
                    editor.dialog = Some(Dialog::Warning { saved, note, then })
                }
                // Staying, OK, Escape and a click outside all leave the editor as it is.
                _ => {}
            }
        }
        Dialog::Shortcuts(mut draft) => {
            if draft.show(
                ctx,
                modal,
                guard,
                &mut editor.keymap,
                editor.session.directory(),
            ) {
                editor.dialog = Some(Dialog::Shortcuts(draft));
            }
            // A save answers the notice from loading the file.
            if let Some(stale) = editor.keymap.saved_over.take() {
                if editor.message.as_ref() == Some(&stale) {
                    editor.message = None;
                }
            }
        }
        Dialog::ChooseFolder(purpose) => {
            let task = start_picker(parent.cloned(), editor, purpose);
            editor.ask(Dialog::Picking { purpose, task });
            ctx.request_repaint();
        }
        Dialog::Picking { purpose, task } => {
            let response = modal.show(ctx, |ui| {
                ui.heading(purpose.title());
                ui.label("Waiting for the folder picker…");
                guard.button(ui, "Type a folder path")
            });
            if response.inner {
                ask_path(editor, purpose, None);
                ctx.request_repaint();
            } else if !guard.should_close(&response) {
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
                choice = buttons(ui, guard, verb, None).or(choice);
            });
            match choice {
                Some(Choice::Accept) => submit_path(editor, purpose, text),
                None if !guard.should_close(&response) => {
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
                choice = buttons(ui, guard, "Save", Some("Discard"));
            });
            match choice {
                Some(Choice::Accept) => save_current(editor, Some(after)),
                Some(Choice::Discard) => perform(editor, after),
                None if !guard.should_close(&response) => {
                    editor.dialog = Some(Dialog::Unsaved(after))
                }
                _ => {}
            }
        }
        Dialog::SaveOver {
            directory,
            found,
            changed,
            shown,
        } => {
            let folder = directory.display();
            let (heading, text, accept) = match &found {
                Found::Nothing => (
                    "Save here?",
                    format!("{folder} holds no project now."),
                    "Save",
                ),
                Found::Project(_) => (
                    "Replace project?",
                    format!(
                        "{folder} already holds a project. Saving here replaces its maps with \
                         this project's."
                    ),
                    "Replace",
                ),
                Found::Unreadable(_, manifest) => (
                    "The project file can't be read",
                    format!(
                        "{manifest}\nSaving would replace it. Keep a copy and save first copies \
                         it to project.unreadable-N.json beside it."
                    ),
                    "Keep a copy and save",
                ),
            };
            let mut choice = None;
            let mut response = modal.show(ctx, |ui| {
                ui.set_width(width);
                ui.heading(heading);
                if changed {
                    ui.label("Nothing was saved: this folder changed in the meantime.");
                }
                for line in text.lines() {
                    ui.label(line);
                }
                choice = buttons(ui, guard, accept, None);
            });
            let now = ctx.input(|i| i.time);
            let shown = shown.unwrap_or(now);
            let unread = held.map_or(now, |press| press.time) < shown + UNREAD;
            if unread {
                // Forget a click outside, but let `should_close` still see an Escape beside it.
                let backdrop = &mut response.backdrop_response;
                backdrop.flags.remove(egui::response::Flags::CLICKED);
            }
            // A key that is held down can't answer either, whenever its press began.
            let held_key = ctx.input(|i| {
                i.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::Key {
                            key: Key::Enter | Key::Space,
                            repeat: true,
                            ..
                        }
                    )
                })
            });
            match choice {
                Some(Choice::Accept) if !unread && !held_key => save_as(editor, directory, found),
                Some(Choice::Accept) | None if !guard.should_close(&response) => {
                    editor.dialog = Some(Dialog::SaveOver {
                        directory,
                        found,
                        changed,
                        shown: Some(shown),
                    })
                }
                _ => {}
            }
        }
        Dialog::WallHeight(draft) => wall_height::show(ctx, modal, guard, editor, draft),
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
                choice = buttons(ui, guard, "Delete", None);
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
                None if !guard.should_close(&response) => editor.dialog = Some(Dialog::Delete(id)),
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
                choice = buttons(ui, guard, verb, None);
            });
            match choice {
                Some(Choice::Accept) => {
                    crate::selection::finish_removal(editor, selection, &removal, cut)
                }
                None if !guard.should_close(&response) => {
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

#[cfg(all(test, target_os = "linux"))]
mod save_tests;
#[cfg(test)]
mod tests;
