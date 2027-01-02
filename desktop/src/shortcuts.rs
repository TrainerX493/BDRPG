use crate::dialogs::{self, After, Purpose};
use crate::input::HeldKeys;
use crate::preview::{Command, Control};
use crate::settings;
use crate::{workspace::BRUSHES, Editor};
use bevy_egui::egui::{self, Event, Key, KeyboardShortcut, ModifierNames, Modifiers};
use editor_model::Tool;
use std::fs;
use std::io::{self, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    New,
    Open,
    Save,
    SaveAs,
    Quit,
    Undo,
    Redo,
    AlternateRedo,
    Brush(Tool),
    Palette,
    Copy,
    Cut,
    Paste,
    Delete,
    Rotate,
    Mirror,
    ClearSelection,
    Preview(Control),
    AlternateMove(Control),
    Playback(Command),
}

impl Action {
    fn may_be_blank(self) -> bool {
        matches!(
            self,
            Self::Playback(_)
                | Self::AlternateMove(_)
                | Self::Preview(
                    Control::StrafeLeft
                        | Control::StrafeRight
                        | Control::RunBack
                        | Control::RunLeft
                        | Control::RunRight
                )
        )
    }

    fn in_preview(self) -> bool {
        self.movement().is_some() || matches!(self, Self::Playback(_))
    }

    fn movement(self) -> Option<Control> {
        match self {
            Self::Preview(control) | Self::AlternateMove(control) => Some(control),
            _ => None,
        }
    }

    /// Whether two actions can have the same key because it is clear which one a press means.
    fn may_share_key(self, other: Self) -> bool {
        match (self, other) {
            (Self::Playback(a), Self::Playback(b)) => a.may_share_key(b),
            // The owner chose R for Reload (#327), and R already turned a copy. `on_key` decides.
            (Self::Rotate, Self::Playback(c)) | (Self::Playback(c), Self::Rotate) => c.reloads(),
            _ => false,
        }
    }

    pub fn run(self, editor: &mut Editor) {
        if !self.in_preview() {
            editor.canvas.close_palette();
        }
        match self {
            Self::New => dialogs::ask_folder(editor, Purpose::New),
            Self::Open => dialogs::ask_folder(editor, Purpose::Open),
            Self::Save => dialogs::save_current(editor, None),
            Self::SaveAs => dialogs::ask_folder(editor, Purpose::SaveAs),
            Self::Quit => dialogs::request(editor, After::Quit),
            Self::Undo => {
                editor.session.undo();
                editor.canvas.inspection.refresh(&editor.session);
            }
            Self::Redo | Self::AlternateRedo => {
                editor.session.redo();
                editor.canvas.inspection.refresh(&editor.session);
            }
            Self::Brush(tool) => {
                editor
                    .canvas
                    .change_mode(&mut editor.session, crate::canvas::MapMode::Pencil);
                editor.session.tool = tool;
            }
            Self::Palette => editor.canvas.request_palette(),
            Self::Copy => crate::selection::copy(editor),
            Self::Cut => crate::selection::remove(editor, true),
            Self::Paste => crate::selection::paste(editor),
            Self::Delete => crate::selection::remove(editor, false),
            Self::Rotate => crate::selection::rotate(editor),
            Self::Mirror => crate::selection::mirror(editor),
            Self::ClearSelection => crate::selection::clear(editor),
            Self::Preview(control) | Self::AlternateMove(control) => {
                editor.play.command(&editor.session, control)
            }
            Self::Playback(command) => {
                let selection = editor.inspected();
                if let Some(message) = editor.play.run(&editor.session, selection, command) {
                    editor.message = Some(message);
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Binding {
    action: Action,
    name: &'static str,
    /// Only a Preview control can go without a key.
    shortcut: Option<KeyboardShortcut>,
}

const RUN: &str = "Preview run";

/// Actions added after shortcut files were first saved. A file from before then may have given
/// their default keys to something else, so they step aside instead of rejecting the file.
const NEWER: [&str; 9] = [
    RUN,
    "Select",
    "Copy",
    "Cut",
    "Paste",
    "Delete Select area",
    "Turn copy right",
    "Mirror copy",
    "Clear Select area",
];

fn defaults() -> Vec<Binding> {
    use Action::*;
    let command = Modifiers::COMMAND;
    let shifted = command | Modifiers::SHIFT;
    let bind = |action, name, modifiers, key| Binding {
        action,
        name,
        shortcut: Some(KeyboardShortcut::new(modifiers, key)),
    };
    let mut bindings = vec![
        bind(New, "New project", command, Key::N),
        bind(Open, "Open", command, Key::O),
        bind(Save, "Save", command, Key::S),
        bind(SaveAs, "Save As", shifted, Key::S),
        bind(Quit, "Quit", command, Key::Q),
        bind(Undo, "Undo", command, Key::Z),
        bind(Redo, "Redo", shifted, Key::Z),
        bind(AlternateRedo, "Alternate redo", command, Key::Y),
    ];
    for (tool, key, name, _) in BRUSHES {
        bindings.push(bind(Brush(tool), name, brush_modifiers(key), key));
    }
    bindings.push(bind(Palette, "Quick Tool Palette", Modifiers::NONE, Key::P));
    bindings.extend([
        bind(Copy, "Copy", command, Key::C),
        bind(Cut, "Cut", command, Key::X),
        bind(Paste, "Paste", command, Key::V),
        bind(Delete, "Delete Select area", Modifiers::NONE, Key::Delete),
        bind(Rotate, "Turn copy right", Modifiers::NONE, Key::R),
        bind(Mirror, "Mirror copy", Modifiers::NONE, Key::H),
        bind(ClearSelection, "Clear Select area", command, Key::D),
    ]);
    use Control::*;
    for (action, key, name) in [
        (Preview(Forward), Key::ArrowUp, "Preview forward"),
        (AlternateMove(Forward), Key::W, "Preview alternate forward"),
        (Preview(Back), Key::ArrowDown, "Preview back"),
        (AlternateMove(Back), Key::S, "Preview alternate back"),
        (Preview(StrafeLeft), Key::Q, "Preview strafe left"),
        (Preview(StrafeRight), Key::E, "Preview strafe right"),
        (Preview(Left), Key::ArrowLeft, "Preview turn left"),
        (AlternateMove(Left), Key::A, "Preview alternate turn left"),
        (Preview(Right), Key::ArrowRight, "Preview turn right"),
        (AlternateMove(Right), Key::D, "Preview alternate turn right"),
        (Preview(Run), Key::ArrowUp, RUN),
        (AlternateMove(Run), Key::W, "Preview alternate run forward"),
        (Preview(RunBack), Key::ArrowDown, "Preview run back"),
        (AlternateMove(RunBack), Key::S, "Preview alternate run back"),
        (Preview(RunLeft), Key::Q, "Preview run left"),
        (Preview(RunRight), Key::E, "Preview run right"),
    ] {
        let control = action.movement().unwrap();
        let modifiers = if control.walking() == control {
            Modifiers::NONE
        } else {
            Modifiers::SHIFT
        };
        bindings.push(bind(action, name, modifiers, key));
    }
    for (command, key, name) in [
        (
            Command::Play,
            Some((Modifiers::NONE, Key::Space)),
            "Preview play",
        ),
        (
            Command::Pause,
            Some((Modifiers::NONE, Key::Space)),
            "Preview pause",
        ),
        (
            Command::Resume,
            Some((Modifiers::NONE, Key::Space)),
            "Preview resume",
        ),
        (
            Command::PlayHere,
            Some((Modifiers::SHIFT, Key::Space)),
            "Preview play here",
        ),
        (
            Command::Reload,
            Some((Modifiers::NONE, Key::R)),
            "Preview reload",
        ),
        (
            Command::AlternateReload,
            Some((Modifiers::NONE, Key::Slash)),
            "Preview alternate reload",
        ),
        (Command::Stop, None, "Preview stop"),
        (Command::Teleport, None, "Preview teleport"),
        (Command::LowerCamera, None, "Preview lower camera"),
        (Command::FreeLook, None, "Preview next free-look"),
        (
            Command::FaceForward,
            Some((Modifiers::NONE, Key::V)),
            "Preview face forward",
        ),
        (Command::Speed, None, "Preview next speed"),
    ] {
        bindings.push(Binding {
            action: Playback(command),
            name,
            shortcut: key.map(|(modifiers, key)| KeyboardShortcut::new(modifiers, key)),
        });
    }
    bindings
}

/// Brushes use Ctrl plus their letter (#131). Clear and Door add Shift, so Copy and
/// Clear Select area keep Ctrl+C and Ctrl+D (owner, 2026-12-21). Opening was retired (#128).
fn brush_modifiers(key: Key) -> Modifiers {
    if matches!(key, Key::C | Key::D) {
        Modifiers::COMMAND | Modifiers::SHIFT
    } else {
        Modifiers::COMMAND
    }
}

fn display(shortcut: KeyboardShortcut) -> String {
    let text = shortcut.format(&ModifierNames::NAMES, cfg!(target_os = "macos"));
    match text.strip_suffix("Slash") {
        Some(modifiers) => format!("{modifiers}/"),
        None => text,
    }
}

fn press(event: &Event) -> Option<KeyboardShortcut> {
    let Event::Key {
        key,
        pressed: true,
        repeat: false,
        modifiers,
        ..
    } = *event
    else {
        return None;
    };
    shortcut(key, modifiers)
}

fn shortcut(key: Key, modifiers: Modifiers) -> Option<KeyboardShortcut> {
    if cfg!(target_os = "macos") && modifiers.ctrl && !modifiers.command {
        return None;
    }
    let modifiers = Modifiers {
        command: modifiers.command || modifiers.ctrl,
        shift: modifiers.shift,
        alt: modifiers.alt,
        ..Modifiers::NONE
    };
    Some(KeyboardShortcut::new(modifiers, key))
}

// Pointer and keyboard events arrive in separate batches, before widgets claim focus.
fn preview_input(input: &egui::InputState) -> bool {
    input.focused
        && !input.pointer.any_down()
        && !input.events.iter().any(|event| {
            matches!(
                event,
                Event::PointerButton { .. }
                    | Event::WindowFocused(false)
                    | Event::AccessKitActionRequest(_)
                    | Event::Ime(_)
                    | Event::Key {
                        key: Key::Escape | Key::Tab | Key::Enter,
                        pressed: true,
                        ..
                    }
            )
        })
}

pub(crate) fn normalize_text_keys(events: &mut Vec<Event>) {
    // keyboard_events sends AltGr text immediately before its key. TextEdit
    // would also treat Ctrl+Alt+A as Select All, Ctrl+Alt+U as Delete, etc.
    let mut typed = false;
    events.retain(|event| {
        let paired = typed
            && matches!(
                event,
                Event::Key { key, pressed: true, modifiers, .. }
                    if modifiers.ctrl && modifiers.alt && (Key::A..=Key::Z).contains(key)
            );
        typed = matches!(event, Event::Text(text) if !text.is_empty());
        !paired
    });
}

#[cfg(test)]
pub fn route(ctx: &egui::Context, editor: &mut Editor) {
    route_native(ctx, editor, None);
}

pub(crate) struct OpeningKeys {
    field: egui::Id,
    pass: u64,
    keys: Vec<Event>,
}

fn primary_buttons(ctx: &egui::Context) -> Vec<(usize, bool, egui::Pos2)> {
    ctx.input(|i| {
        i.events
            .iter()
            .enumerate()
            .filter_map(|(at, event)| match *event {
                Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    ..
                } => Some((at, pressed, pos)),
                _ => None,
            })
            .collect()
    })
}

fn on_top_at(ctx: &egui::Context, widget: &egui::Response, pos: egui::Pos2) -> bool {
    widget.interact_rect.contains(pos) && ctx.layer_id_at(pos) == Some(widget.layer_id)
}

// Egui hit-tests a batch where it ends, so it misses a press on the field that
// shares an update with a drag away. A press where the field is on top counts,
// and the field stays pressed until the release. Focus loss ends it too: egui
// keeps the press, but its release may reach another window.
fn pressed_number(ctx: &egui::Context, editor: &Editor) -> Option<egui::Response> {
    use egui::PointerButton::Primary;

    let press = ctx.input(|i| i.pointer.press_start_time());
    if press.is_some() && press == editor.lost_press {
        return None;
    }
    let buttons = primary_buttons(ctx);
    let pressing =
        ctx.input(|i| i.pointer.primary_down()) || buttons.iter().any(|&(_, down, _)| !down);
    let held = editor.pressed_keys.as_ref().map(|(id, _)| *id);
    editor.number_fields.iter().find_map(|&id| {
        let field = ctx.read_response(id)?;
        (field.enabled()
            && (field.clicked_by(Primary)
                || field.is_pointer_button_down_on()
                || field.drag_stopped_by(Primary)
                || pressing && held == Some(id)
                || buttons
                    .iter()
                    .any(|&(_, down, pos)| down && on_top_at(ctx, &field, pos))))
        .then_some(field)
    })
}

type Owned = (egui::Rect, Range<usize>);

/// A field owns an update's keys from its start if it was focused or still pressed
/// then, or else from its own press or click, until Escape or a click elsewhere ends
/// its focus, or a number field's press moves too far for a click and is released.
/// Escape can't end a number field's ownership while its button is down. Tab or a
/// focus request gives the rest to the widget egui focuses next. Returns the field
/// owning the start, a pressed one with the events it owns, and the events during
/// which a number field's button is down.
// Egui clears focus on Escape before shortcuts run, and DragValue takes focus
// only when drawn after its click. Egui hit-tests a batch where it ends, so a
// number field owns from the first click event; Find, from its own press.
fn field_ownership(
    ctx: &egui::Context,
    editor: &Editor,
    number: Option<&egui::Response>,
    could_click: bool,
) -> (Option<egui::Rect>, Option<Owned>, Range<usize>) {
    let focused = editor
        .number_fields
        .iter()
        .copied()
        .chain([crate::workspace::find_id()])
        .find(|&id| ctx.memory(|mem| mem.had_focus_last_frame(id)))
        .map(|id| {
            ctx.read_response(id)
                .map_or(egui::Rect::NOTHING, |r| r.interact_rect)
        });
    let buttons = primary_buttons(ctx);
    let starts_with_press = buttons.first().is_some_and(|&(_, down, _)| down);
    let release = buttons
        .iter()
        .find(|&&(_, down, _)| !down)
        .map_or(usize::MAX, |&(at, ..)| at);
    let pressed = number
        .map(|field| {
            let drag_end = if could_click { usize::MAX } else { release };
            (field.interact_rect, 0..drag_end)
        })
        .or_else(|| {
            let find = ctx.read_response(crate::workspace::find_id())?;
            if !editor.find_shown(ctx) || !find.enabled() {
                return None;
            }
            let &(at, ..) = buttons
                .iter()
                .find(|&&(_, down, pos)| down && on_top_at(ctx, &find, pos))?;
            Some((find.interact_rect, at..usize::MAX))
        });
    let held = number
        .filter(|_| !starts_with_press)
        .map(|field| field.interact_rect);
    let press = if starts_with_press { buttons[0].0 } else { 0 };
    let down = number.map_or(0..0, |_| press..release);
    (focused.or(held), pressed, down)
}

// DragValue takes focus only from its click. Keys typed while its button is down
// follow the release into the opening-click hand-over, in order. A drag, Escape,
// Tab or focus loss drops them.
fn hold_pressed_keys(ctx: &egui::Context, editor: &mut Editor, field: Option<&egui::Response>) {
    use crate::workspace::{escape_press, keyboard_edit, single_primary_gesture, tab_press};

    let held = editor.pressed_keys.take();
    let Some(field) = field else {
        return;
    };
    let clicked = field.clicked_by(egui::PointerButton::Primary);
    let mut keys = held
        .filter(|(id, _)| *id == field.id)
        .map_or_else(Vec::new, |(_, keys)| keys);
    ctx.input_mut(|input| {
        let Some(gesture) = single_primary_gesture(&input.events) else {
            return;
        };
        let start = gesture.press.map_or(0, |at| at + 1);
        let mut release = gesture.release.unwrap_or(input.events.len());
        if input.events[start..release]
            .iter()
            .any(|e| escape_press(e) || tab_press(e))
        {
            keys.clear();
        } else {
            let before = input.events.len();
            keys.extend(
                input
                    .events
                    .extract_if(start..release, |e| keyboard_edit(e)),
            );
            release -= before - input.events.len();
        }
        if gesture.release.is_none() {
            editor.pressed_keys = Some((field.id, keys));
        } else if clicked {
            input.events.splice(release + 1..release + 1, keys);
        }
    });
}

// A clicked DragValue edits its text only from the next pass. Give it the keys
// sent after the click then, unless Escape or Tab moved the focus first.
fn claim_opening_keys(ctx: &egui::Context, editor: &mut Editor) {
    use crate::workspace::{click_text_start, escape_press, keyboard_edit, tab_press};

    for &field in &editor.number_fields {
        let Some(start) = ctx.read_response(field).and_then(|r| click_text_start(&r)) else {
            continue;
        };
        let keys = ctx.input_mut(|input| {
            (!input.events[start..]
                .iter()
                .any(|e| escape_press(e) || tab_press(e)))
            .then(|| {
                input
                    .events
                    .extract_if(start.., |e| keyboard_edit(e))
                    .collect()
            })
        });
        if let Some(keys) = keys {
            editor.opening_keys = Some(OpeningKeys {
                field,
                pass: ctx.cumulative_pass_nr(),
                keys,
            });
            ctx.request_repaint();
        }
        return;
    }
}

fn deliver_opening_keys(ctx: &egui::Context, editor: &mut Editor) {
    let Some(OpeningKeys {
        field,
        pass,
        mut keys,
    }) = editor.opening_keys.take()
    else {
        return;
    };
    if pass.checked_add(1) == Some(ctx.cumulative_pass_nr())
        && ctx.memory(|mem| mem.has_focus(field))
    {
        ctx.input_mut(|input| {
            keys.append(&mut input.events);
            input.events = keys;
        });
    }
}

/// What a press means now. `ready` says whether the Preview controls can take one.
fn on_key(editor: &Editor, key: KeyboardShortcut, ready: bool) -> Option<Action> {
    let selection = editor.inspected();
    let available = |action: &Action| {
        matches!(*action, Action::Playback(command)
            if editor.play.available(&editor.session, selection, command))
    };
    let on = |key| {
        let bindings = editor.keymap.bindings.iter();
        bindings
            .filter(move |b| b.shortcut == Some(key))
            .map(|b| b.action)
    };
    let is_control = |action: &Action| matches!(action, Action::Playback(_));
    if let Some(other) = on(key).find(|action| !is_control(action)) {
        // R turns the copy being placed. Otherwise it belongs to Reload while that is on
        // offer, even if Reload has to wait.
        let offered =
            editor.right_open && editor.tour.is_none() && !editor.canvas.selecting.pasting();
        return match on(key).find(available).filter(|_| offered) {
            Some(control) => ready.then_some(control),
            None => Some(other),
        };
    }
    if !ready {
        return None;
    }
    // A combination the user gave to a control never runs another one, except that Play and
    // Play here, which are never on screen during a walk, still let Shift+Space pause it.
    let starts =
        on(key).all(|action| matches!(action, Action::Playback(Command::Play | Command::PlayHere)));
    let stands_in = |action: &Action| {
        on(key).next().is_none() || starts && *action == Action::Playback(Command::Pause)
    };
    on(key)
        .find(available)
        .or_else(|| {
            let plain = without_shift(editor, key)?;
            on(plain).find(|action| available(action) && stands_in(action))
        })
        .or_else(|| on(key).find(is_control))
}

/// Running holds Shift, which turns Space into Shift+Space, / into ? and 1 into !. Some keyboards also
/// need Shift to type /. A Preview control then takes the press as if Shift were up, unless
/// the press has a meaning of its own.
fn without_shift(editor: &Editor, key: KeyboardShortcut) -> Option<KeyboardShortcut> {
    let running = editor.play.running(&editor.session);
    if !key.modifiers.shift || !(running || key.logical_key == Key::Slash) {
        return None;
    }
    let logical_key = match key.logical_key {
        Key::Questionmark => Key::Slash,
        Key::Exclamationmark => Key::Num1,
        other => other,
    };
    let modifiers = Modifiers {
        shift: false,
        ..key.modifiers
    };
    Some(KeyboardShortcut::new(modifiers, logical_key))
}

pub fn route_native(ctx: &egui::Context, editor: &mut Editor, keys: Option<&HeldKeys>) {
    let mixed = crate::numeric_draft::mixed_opening_proof(ctx, editor);
    let wall_owner = matches!(editor.dialog, Some(dialogs::Dialog::WallHeight(_)))
        .then(|| crate::numeric_draft::FieldOwner::Wall(editor.session.map_id(), editor.prompt));
    crate::numeric_draft::discard_replaced_wall_prompt(ctx, wall_owner);
    deliver_opening_keys(ctx, editor);
    editor.focus_pressed_find(ctx);
    let input_allowed = editor.was_focused && editor.dialog.is_none() && editor.renaming.is_none();
    // A focused widget keeps its keys, and reading its response could surrender it.
    let number = (input_allowed && !ctx.egui_wants_keyboard_input())
        .then(|| pressed_number(ctx, editor))
        .flatten();
    if !editor.was_focused || ctx.input(|i| i.events.contains(&Event::WindowFocused(false))) {
        editor.lost_press = ctx.input(|i| i.pointer.press_start_time());
    }
    hold_pressed_keys(ctx, editor, number.as_ref());
    if editor.was_focused && matches!(editor.dialog, Some(dialogs::Dialog::WallHeight(_))) {
        let owner = crate::numeric_draft::FieldOwner::Wall(editor.session.map_id(), editor.prompt);
        crate::numeric_draft::claim_click_text_with_mixed(ctx, owner, mixed.as_ref());
    }
    let can_open_elevation = input_allowed
        && !editor.canvas.palette_owns_input()
        && editor.session.stroke().is_none()
        && !egui::Popup::is_any_open(ctx);
    let elevation_click = can_open_elevation
        && crate::workspace::claim_elevation_click_text(
            ctx,
            editor.session.map_id(),
            mixed.as_ref(),
        );
    let pass = ctx.cumulative_pass_nr();
    // Actual current/previous text and numeric focus keeps its input. An
    // ordinary focused button alone is not an input owner. Once admitted,
    // a right gesture keeps ownership of map clicks and keys across passes.
    let field_focus = ctx.text_edit_focused()
        || editor
            .number_fields
            .iter()
            .copied()
            .chain([crate::workspace::find_id()])
            .any(|id| ctx.memory(|mem| mem.has_focus(id) || mem.had_focus_last_frame(id)));
    let external = egui::Popup::is_any_open(ctx)
        || ctx.input(|i| {
            !i.focused
                || i.events.iter().any(|e| {
                    matches!(
                        e,
                        Event::WindowFocused(false) | Event::AccessKitActionRequest(_)
                    )
                })
        });
    let keyboard_focus = ctx.egui_wants_keyboard_input();
    let secondary_candidate = editor.canvas.secondary_map_press(ctx);
    let new_right = secondary_candidate.is_some_and(|index| {
        ctx.input(|input| {
            !input.events[..index].iter().any(|e| {
                // A preceding Tab already owns focus traversal. A focused
                // control also keeps its earlier deliberate keyboard action.
                crate::workspace::tab_press(e)
                    || keyboard_focus
                        && (crate::workspace::keyboard_edit(e) || matches!(e, Event::Ime(_)))
            })
        })
    });
    let right_owns = input_allowed
        && !external
        && !elevation_click
        && !field_focus
        && number.is_none()
        && !editor.canvas.right_has_other_control_press(ctx)
        && (editor.canvas.right_active() || new_right);
    if right_owns {
        editor.canvas.claim_right_pass(pass);
        // Egui already derived directional focus movement from the raw
        // input. Removing Tab/arrow events alone would still move focus and
        // its suffix could activate a newly focused numeric/control widget.
        ctx.memory_mut(|mem| mem.move_focus(egui::FocusDirection::None));
        let escape = ctx.input(|i| i.events.iter().any(crate::workspace::escape_press));
        ctx.input_mut(|i| {
            i.events.retain(|e| {
                !matches!(
                    e,
                    Event::Key { pressed: true, .. }
                        | Event::Text(_)
                        | Event::Ime(_)
                        | Event::Copy
                        | Event::Cut
                        | Event::Paste(_)
                )
            });
        });
        if escape {
            editor.canvas.blocked_map_press_pass = Some(pass);
            editor.canvas.cancel_right();
            editor.session.cancel_stroke();
            editor.canvas.selecting.escape();
            editor.canvas.interrupt_primary();
        }
        editor.play.hold(&editor.session, None);
        return;
    }
    // A recognized but refused fresh secondary must not gain ownership
    // later in layout after the real earlier key/field changes focus. A
    // left-first paste never produces a secondary candidate here.
    if secondary_candidate.is_some() {
        editor.canvas.block_right_input(pass);
    }
    if !input_allowed || elevation_click || keyboard_focus {
        editor.canvas.block_right_input(pass);
        editor.play.hold(&editor.session, None);
        if ctx.text_edit_focused() && !matches!(editor.dialog, Some(dialogs::Dialog::Shortcuts(_)))
        {
            ctx.input_mut(|input| normalize_text_keys(&mut input.events));
        }
        return;
    }
    let could_click = ctx.input(|i| i.pointer.could_any_button_be_click());
    let (mut owner, pressed, down) = field_ownership(ctx, editor, number.as_ref(), could_click);
    if pressed.is_some() {
        claim_opening_keys(ctx, editor);
    }
    let mut actions = Vec::new();
    if owner.is_some()
        || pressed.is_some()
        || !down.is_empty()
        || external
        || editor.canvas.right_active()
    {
        editor.canvas.block_right_input(pass);
    }
    let was_drawing = editor.session.stroke().is_some()
        || editor.canvas.selecting.marquee_active()
        || editor.canvas.selecting.paste_pressed()
        || editor.canvas.move_active();
    let was_open = editor.canvas.palette_open();
    // The Preview controls are in view and nothing else has the input.
    let dock = editor.right_open
        && editor.tour.is_none()
        && !was_drawing
        && !was_open
        && editor.canvas.blocked_map_press_pass != Some(pass)
        && !egui::Popup::is_any_open(ctx)
        && ctx.input(preview_input);
    let preview = dock && editor.play.running(&editor.session);
    let mut held = keys
        .filter(|_| preview)
        .and_then(|keys| editor.keymap.held(keys));
    let mut index = 0;
    ctx.input_mut(|input| {
        input.events.retain(|event| {
            let at = index;
            index += 1;
            // Escape or a click elsewhere ends a field's focus.
            if let Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: down,
                ..
            } = *event
            {
                if let Some((field, owns)) = pressed.as_ref().filter(|(_, owns)| at >= owns.start) {
                    owner = owns.contains(&at).then_some(*field);
                } else if !down && could_click && owner.is_some_and(|field| !field.contains(pos)) {
                    owner = None;
                }
            }
            if crate::workspace::escape_press(event) && !down.contains(&at) {
                owner = None;
            }
            // Egui moves focus for these only while drawing, after shortcuts run.
            if crate::workspace::tab_press(event)
                || matches!(event, Event::AccessKitActionRequest(request)
                    if request.action == egui::accesskit::Action::Focus)
            {
                owner = owner.or(Some(egui::Rect::NOTHING));
            }
            if press(event).is_some_and(|key| key.logical_key == Key::Escape) {
                editor.canvas.blocked_map_press_pass = Some(pass);
                editor.canvas.cancel_right();
                editor.session.cancel_stroke();
                editor.canvas.selecting.escape();
                editor.canvas.interrupt_primary();
                return true;
            }
            if owner.is_some() {
                return true;
            }
            let Some(key) = press(event) else { return true };
            match on_key(editor, key, dock) {
                Some(action) if preview || action.movement().is_none() => {
                    actions.push((key, action));
                    false
                }
                _ => true,
            }
        });
    });
    // A shortcut opening a dialog or changing the map takes priority over movement.
    if actions.iter().any(|(_, a)| !a.in_preview()) {
        held = None;
        actions.retain(|(_, a)| a.movement().is_none());
    }
    for (key, action) in actions {
        // An earlier key in this batch may have changed which control is on screen, started
        // placing a copy or opened the palette.
        let shares = matches!(action, Action::Playback(_) | Action::Rotate);
        let action = if shares {
            match on_key(editor, key, dock && !editor.canvas.palette_open()) {
                Some(action) => action,
                None => continue,
            }
        } else {
            action
        };
        let history = matches!(action, Action::Undo | Action::Redo | Action::AlternateRedo);
        // A press batched with a selection command belongs to the state before it.
        let selecting = matches!(
            action,
            Action::Copy
                | Action::Cut
                | Action::Paste
                | Action::Delete
                | Action::Rotate
                | Action::Mirror
                | Action::ClearSelection
        );
        if history
            || selecting
            || matches!(action, Action::Brush(_))
            || editor.canvas.palette_open()
        {
            editor.canvas.blocked_map_press_pass = Some(pass);
        }
        let dismissing =
            editor.canvas.palette_open() && (was_open || crate::palette::clicks_only(ctx));
        if history
            && (was_drawing
                || (!dismissing && editor.session.editable() && editor.canvas.has_map_press(ctx)))
        {
            editor.canvas.close_palette();
            editor.session.cancel_stroke();
            editor.canvas.interrupt_primary();
            continue;
        }
        action.run(editor);
        if editor.dialog.is_some() || editor.quit {
            break;
        }
    }
    editor.play.hold(&editor.session, held);
}

fn validate(
    bindings: &[Binding],
    action: Action,
    shortcut: KeyboardShortcut,
) -> Result<(), String> {
    let key = shortcut.logical_key;
    if !(Key::Num0..=Key::Num9).contains(&key)
        && !(Key::A..=Key::Z).contains(&key)
        && !(Key::F1..=Key::F20).contains(&key)
        && !matches!(key, Key::Space | Key::Slash | Key::Delete)
    {
        if action.movement().is_none() {
            return Err("Use a letter, number, function key, Space, / or Delete.".into());
        }
        if !matches!(
            key,
            Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight
        ) {
            return Err("Use an arrow, letter, number, function key, Space or /.".into());
        }
    }
    if shortcut.modifiers.command && key == Key::Num0 {
        return Err("The editor uses that shortcut to reset the zoom.".into());
    }
    if let Some(other) = bindings.iter().find(|b| {
        b.action != action && b.shortcut == Some(shortcut) && !action.may_share_key(b.action)
    }) {
        return Err(format!(
            "{} already uses {}. Choose another shortcut.",
            other.name,
            display(shortcut)
        ));
    }
    Ok(())
}

fn parse_shortcut(value: &str) -> Option<KeyboardShortcut> {
    let mut modifiers = Modifiers::NONE;
    let mut parts = value.split('+');
    let key = Key::from_name(parts.next_back()?)?;
    for part in parts {
        let modifier = match part {
            "Ctrl" => Modifiers::COMMAND,
            "Alt" => Modifiers::ALT,
            "Shift" => Modifiers::SHIFT,
            _ => return None,
        };
        if modifiers.contains(modifier) {
            return None;
        }
        modifiers |= modifier;
    }
    Some(KeyboardShortcut::new(modifiers, key))
}

/// What loading an older file changed, for the status line.
#[derive(Debug, Default, PartialEq, Eq)]
struct Changes {
    /// Brushes moved from their old plain letter to their Ctrl default (#131).
    to_ctrl: bool,
    /// Brushes left on their old letter because another action holds their Ctrl default.
    kept: Vec<String>,
    /// Newer actions moved off a key the file already uses.
    moved: Vec<String>,
    /// Newer Preview controls left without a key, because the file uses every free one.
    left_blank: Vec<&'static str>,
    /// Brushes the file doesn't name, moved off a key it gives to another action.
    brushes_moved: Vec<String>,
}

impl Changes {
    /// Short enough for the status line at 1366 px in the usual cases.
    fn notice(&self) -> Option<String> {
        let mut parts = Vec::new();
        if self.to_ctrl {
            let ctrl = if cfg!(target_os = "macos") {
                "Cmd"
            } else {
                "Ctrl"
            };
            parts.push(format!("Brush shortcuts now use {ctrl}"));
        }
        parts.extend(self.kept.iter().cloned());
        if !self.brushes_moved.is_empty() {
            parts.push(format!("Brushes moved: {}", self.brushes_moved.join(", ")));
        }
        if !self.moved.is_empty() {
            parts.push(format!("New shortcuts moved: {}", self.moved.join(", ")));
        }
        if !self.left_blank.is_empty() {
            let names = self.left_blank.join(", ");
            parts.push(format!("New shortcuts without a free key: {names}"));
        }
        (!parts.is_empty()).then(|| format!("{} (Edit > Shortcuts)", parts.join("; ")))
    }
}

/// Beside the shortcuts file, written by each save from #131 on: the file already uses Ctrl brush
/// keys, so a brush on a plain letter there was chosen and stays. Older builds don't read it, and
/// a marker line in the file itself would make them reject the file.
fn format_marker(path: &Path) -> PathBuf {
    path.with_file_name("shortcuts.format")
}

const FORMAT: &str = "ctrl-brushes\n";

fn marked(path: &Path) -> bool {
    fs::symlink_metadata(format_marker(path)).is_ok_and(|m| m.is_file())
}

/// The bindings, and what changed from the file.
fn read(path: &Path, project: &Path) -> Result<(Vec<Binding>, Changes), String> {
    read_as(path, project, marked(path))
}

/// Like `read`, told whether this build's format is already on disk.
fn read_as(
    path: &Path,
    project: &Path,
    saved_with_ctrl_brushes: bool,
) -> Result<(Vec<Binding>, Changes), String> {
    settings::check_directory(path.parent().unwrap(), project).map_err(|e| e.to_string())?;
    let mut bindings = defaults();
    match fs::symlink_metadata(path) {
        Ok(metadata) if !metadata.is_file() => return Err("Expected a regular file".into()),
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((bindings, Changes::default())),
        Err(e) => return Err(e.to_string()),
    }
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut seen = Vec::new();
    for line in text.lines() {
        let (name, value) = line.split_once('=').ok_or("Invalid shortcut entry")?;
        // Older shortcut files can name both brushes. Keep the saved Clear binding.
        if name == "Opening" {
            continue;
        }
        // Names used by test builds of #46 before the Select area rename.
        let name = match name {
            "Delete selection" => "Delete Select area",
            "Clear selection" => "Clear Select area",
            other => other,
        };
        let binding = bindings
            .iter_mut()
            .find(|b| b.name == name)
            .ok_or_else(|| format!("Unknown action {name}"))?;
        if seen.contains(&name) {
            return Err(format!("Duplicate entry for {name}"));
        }
        seen.push(name);
        binding.shortcut = match parse_shortcut(value) {
            None if value.is_empty() && binding.action.may_be_blank() => None,
            None => return Err(format!("Invalid shortcut for {name}")),
            shortcut => shortcut,
        };
    }
    let mut changes = Changes::default();
    // Files saved before #131 give each brush its plain letter. A brush still on that letter
    // moves to its Ctrl default, unless another action holds it: then it keeps the letter and
    // the status line says so at each start until shortcuts are saved.
    for (index, default) in defaults().into_iter().enumerate() {
        if saved_with_ctrl_brushes {
            break;
        }
        let Some(preset) = default.shortcut else {
            continue;
        };
        let Binding {
            action,
            name,
            shortcut,
        } = bindings[index];
        let old = KeyboardShortcut::new(Modifiers::NONE, preset.logical_key);
        if !matches!(action, Action::Brush(_)) || !seen.contains(&name) || shortcut != Some(old) {
            continue;
        }
        match bindings
            .iter()
            .find(|b| b.action != action && b.shortcut == default.shortcut)
        {
            None => {
                bindings[index].shortcut = default.shortcut;
                changes.to_ctrl = true;
            }
            Some(other) => changes.kept.push(format!(
                "{name} kept {}: {} uses {}",
                display(old),
                other.name,
                display(preset)
            )),
        }
    }
    // A newer action or a brush the file doesn't name keeps its default key, unless the file gave
    // that key to something else: then it moves to the same key with Shift added (Ctrl+C
    // becomes Ctrl+Shift+C), or else the first free modifier.
    for index in 0..bindings.len() {
        let Binding {
            action,
            name,
            shortcut,
        } = bindings[index];
        let Some(shortcut) = shortcut else { continue };
        if !(NEWER.contains(&name) || action.may_be_blank() || matches!(action, Action::Brush(_)))
            || seen.contains(&name)
            || validate(&bindings, action, shortcut).is_ok()
        {
            continue;
        }
        let brush = matches!(action, Action::Brush(_));
        let mut candidates = [
            shortcut.modifiers | Modifiers::SHIFT,
            Modifiers::SHIFT,
            Modifiers::COMMAND,
            Modifiers::ALT,
            Modifiers::COMMAND | Modifiers::SHIFT,
            Modifiers::ALT | Modifiers::SHIFT,
            Modifiers::COMMAND | Modifiers::ALT,
            Modifiers::COMMAND | Modifiers::ALT | Modifiers::SHIFT,
            Modifiers::NONE,
        ];
        // A brush stays on a Ctrl key while one is free (#131).
        if brush {
            candidates.sort_by_key(|mods| !mods.command);
        }
        let free = candidates
            .into_iter()
            .map(|mods| KeyboardShortcut::new(mods, shortcut.logical_key))
            .find(|&key| validate(&bindings, action, key).is_ok());
        bindings[index].shortcut = free;
        let Some(free) = free else {
            if action.may_be_blank() {
                changes.left_blank.push(name);
                continue;
            }
            return Err(format!("No free {} shortcut for {name}", display(shortcut)));
        };
        // The newer Preview run binding moved quietly before; keep it that way.
        if brush {
            changes
                .brushes_moved
                .push(format!("{name} {}", display(free)));
        } else if name != RUN {
            changes.moved.push(format!("{name} {}", display(free)));
        }
    }
    for binding in &bindings {
        if let Some(shortcut) = binding.shortcut {
            validate(&bindings, binding.action, shortcut)?;
        }
    }
    Ok((bindings, changes))
}

pub struct Keymap {
    bindings: Vec<Binding>,
    path: Result<PathBuf, String>,
    /// Said in the status line at start until shortcuts are saved: brushes moved to Ctrl or kept
    /// on their old letter, and actions moved off a key the file already uses.
    pub notice: Option<String>,
    /// Loading changed the file's bindings or found a clash, and nothing has saved them yet, so
    /// Save shortcuts is offered even with no edit.
    load_changed: bool,
    /// The notice from loading, until a save makes it stale.
    load_notice: Option<String>,
    /// The notice a save just made stale, for the status line to drop.
    pub(crate) saved_over: Option<String>,
    /// The file was saved in this format but its marker couldn't be written yet.
    marker_pending: bool,
}

impl Keymap {
    pub fn for_capture() -> Self {
        Self {
            bindings: defaults(),
            path: Err("Capture uses default shortcuts".into()),
            notice: None,
            load_changed: false,
            load_notice: None,
            saved_over: None,
            marker_pending: false,
        }
    }

    pub fn load(project: &Path) -> Self {
        Self::from_path(settings::path("shortcuts.conf"), project)
    }

    pub(crate) fn from_path(path: Result<PathBuf, String>, project: &Path) -> Self {
        let mut bindings = defaults();
        let mut notice = None;
        let path = path.and_then(|path| {
            let changes;
            (bindings, changes) =
                read(&path, project).map_err(|e| format!("{} — {e}", path.display()))?;
            notice = changes.notice();
            Ok(path)
        });
        let load_changed = notice.is_some();
        if let Err(e) = &path {
            eprintln!("Using default shortcuts. {e}");
        }
        Self {
            bindings,
            path,
            load_notice: notice.clone(),
            notice,
            load_changed,
            saved_over: None,
            marker_pending: false,
        }
    }

    fn binding(&self, action: Action) -> Option<KeyboardShortcut> {
        self.bindings
            .iter()
            .find(|b| b.action == action)
            .expect("action has a binding")
            .shortcut
    }

    /// The action's key, or an empty string for a Preview control without one.
    pub fn hint(&self, action: Action) -> String {
        self.binding(action).map(display).unwrap_or_default()
    }

    /// The keys that run a Preview control, if it has any.
    pub(crate) fn control_hint(&self, command: Command) -> Option<String> {
        let mut keys = vec![command];
        if command == Command::Reload {
            keys.push(Command::AlternateReload);
        }
        let keys = keys.into_iter().map(|c| self.hint(Action::Playback(c)));
        let keys: Vec<_> = keys.filter(|hint| !hint.is_empty()).collect();
        (!keys.is_empty()).then(|| keys.join(" or "))
    }

    fn movement_keys(&self, control: Control) -> impl Iterator<Item = String> + '_ {
        self.bindings
            .iter()
            .rev()
            .filter(move |b| b.action.movement() == Some(control))
            .filter_map(|b| b.shortcut.map(display))
    }

    fn all_keys(&self, control: Control) -> String {
        let keys = self.movement_keys(control).collect::<Vec<_>>().join(" or ");
        if keys.is_empty() {
            "Not set".into()
        } else {
            keys
        }
    }

    pub(crate) fn movement_hint(&self) -> String {
        use Control::*;
        let key = |c| self.movement_keys(c).next().unwrap_or_else(|| "–".into());
        let pair = |a, b| format!("{}/{}", key(a), key(b));
        format!(
            "{} move · {} strafe · {} turn",
            pair(Forward, Back),
            pair(StrafeLeft, StrafeRight),
            pair(Left, Right)
        )
    }

    pub(crate) fn movement_help(&self) -> String {
        use Control::*;
        format!(
            "Forward  {}\nBack  {}\nStrafe left  {}\nStrafe right  {}\nTurn left  {}\nTurn right  {}",
            self.all_keys(Forward),
            self.all_keys(Back),
            self.all_keys(StrafeLeft),
            self.all_keys(StrafeRight),
            self.all_keys(Left),
            self.all_keys(Right),
        )
    }

    pub(crate) fn run_hint(&self) -> (String, String) {
        use Control::*;
        let details = format!(
            "Forward  {}\nBack  {}\nStrafe left  {}\nStrafe right  {}",
            self.all_keys(Run),
            self.all_keys(RunBack),
            self.all_keys(RunLeft),
            self.all_keys(RunRight)
        );
        let shifted = self.bindings.iter().all(|b| {
            let Some(run) = b.action.movement().filter(|c| c.walking() != *c) else {
                return true;
            };
            let walk = match b.action {
                Action::AlternateMove(_) => Action::AlternateMove(run.walking()),
                _ => Action::Preview(run.walking()),
            };
            let expected = self
                .binding(walk)
                .map(|k| KeyboardShortcut::new(k.modifiers | Modifiers::SHIFT, k.logical_key));
            b.shortcut == expected
        });
        let hint = if shifted {
            "Hold Shift to run".into()
        } else {
            format!("Run: {}", self.all_keys(Run))
        };
        (hint, details)
    }

    // Every chord seen during the hold must move in the same direction.
    fn held(&self, keys: &HeldKeys) -> Option<Control> {
        self.bindings.iter().find_map(|b| {
            let control = b.action.movement()?;
            let key = b.shortcut?.logical_key;
            let seen = keys.held_through(key)?;
            seen.iter().try_fold(control, |_, &modifiers| {
                let pressed = shortcut(key, modifiers)?;
                self.bindings
                    .iter()
                    .find(|b| b.shortcut == Some(pressed))?
                    .action
                    .movement()
                    .filter(|to| to.walking() == control.walking())
            })
        })
    }

    pub fn edit(&self) -> ShortcutDialog {
        ShortcutDialog {
            bindings: self.bindings.clone(),
            recording: None,
            error: None,
        }
    }

    fn save(&mut self, bindings: &[Binding], project: &Path) -> Result<(), String> {
        let path = self.path.as_ref().map_err(Clone::clone)?;
        let ours = self.marker_pending || marked(path);
        if read_as(path, project, ours)?.0 != self.bindings {
            return Err("Shortcuts changed on disk. Restart the editor before saving.".into());
        }
        let write = || -> io::Result<()> {
            let directory = path.parent().unwrap();
            fs::create_dir_all(directory)?;
            settings::check_directory(directory, project)?;
            let mut file = tempfile::NamedTempFile::new_in(directory)?;
            for binding in bindings {
                let key = binding
                    .shortcut
                    .map(|s| s.format(&ModifierNames::NAMES, false));
                writeln!(file, "{}={}", binding.name, key.unwrap_or_default())?;
            }
            file.as_file().sync_all()?;
            file.persist(path)?;
            Ok(())
        };
        write().map_err(|e| format!("Could not save {} — {e}", path.display()))?;
        self.bindings.copy_from_slice(bindings);
        self.load_changed = false;
        self.saved_over = self.load_notice.take();
        // After the file, so a marker never stands beside an older file. If it fails, Save stays
        // offered, and until it succeeds this session reads the file as this build wrote it.
        let marker = format_marker(path);
        let mark = || -> io::Result<()> {
            if !marked(path) {
                let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
                file.write_all(FORMAT.as_bytes())?;
                file.as_file().sync_all()?;
                file.persist(&marker)?;
            }
            Ok(())
        };
        self.marker_pending = false;
        mark().map_err(|e| {
            self.marker_pending = true;
            self.load_changed = true;
            format!(
                "Saved shortcuts, but could not write {} — {e}. Save again to keep plain-letter \
                 brush keys after a restart.",
                marker.display()
            )
        })
    }
}

#[cfg(test)]
impl Keymap {
    /// Why the shortcut file was refused and the defaults are in use.
    pub(crate) fn edit_error(&self) -> Option<&str> {
        self.path.as_ref().err().map(String::as_str)
    }

    /// Moves brushes still on their Ctrl default back to their plain letter, as before #131. Typing
    /// tests use it: a plain letter is the riskiest brush key a user can still choose.
    pub(crate) fn plain_brush_letters(&mut self) {
        for (binding, default) in self.bindings.iter_mut().zip(defaults()) {
            if matches!(binding.action, Action::Brush(_)) && binding.shortcut == default.shortcut {
                binding.shortcut = default
                    .shortcut
                    .map(|key| KeyboardShortcut::new(Modifiers::NONE, key.logical_key));
            }
        }
    }
}

/// While recording, leaves a Preview control without a key.
const CLEAR: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Backspace);

pub struct ShortcutDialog {
    bindings: Vec<Binding>,
    recording: Option<usize>,
    error: Option<String>,
}

/// "Preview turn left" under the Preview heading is "Turn left".
fn in_preview_column(binding: &Binding) -> String {
    if binding.name == RUN {
        return "Run forward".into();
    }
    let name = binding.name.strip_prefix("Preview ");
    let mut letters = name.unwrap_or(binding.name).chars();
    let first = letters.next().map(|c| c.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

impl ShortcutDialog {
    fn capture(&mut self, ctx: &egui::Context) {
        let Some(index) = self.recording else { return };
        let Some(key) = ctx.input_mut(|input| {
            if !input.focused {
                return None;
            }
            let index = input
                .events
                .iter()
                .position(|event| press(event).is_some())?;
            press(&input.events.remove(index))
        }) else {
            return;
        };
        self.error = None;
        let action = self.bindings[index].action;
        if key == CLEAR && action.may_be_blank() {
            self.bindings[index].shortcut = None;
        } else if key.logical_key != Key::Escape {
            if let Err(reason) = validate(&self.bindings, action, key) {
                self.error = Some(reason);
                return;
            }
            self.bindings[index].shortcut = Some(key);
        }
        self.recording = None;
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        modal: egui::Modal,
        guard: crate::dialogs::Guard,
        keymap: &mut Keymap,
        project: &Path,
    ) -> bool {
        self.capture(ctx);
        let response = modal.show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 64.0).clamp(300.0, 760.0));
            ui.heading("Shortcuts");
            if let Err(reason) = &keymap.path {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    format!("Using defaults. {reason}"),
                );
                ui.label("Fix the config and restart to edit shortcuts.");
                return guard.button(ui, "Close");
            }
            ui.label(
                "Choose an action, then press its new shortcut. Esc cancels recording. \
                 Backspace leaves a Preview control without one.",
            );
            // The default bar hides until hovered, and at 1280×720 with scale 1.5 the list can end
            // exactly between two rows.
            ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
            let height = (ctx.content_rect().height() - 140.0).max(100.0);
            egui::ScrollArea::vertical()
                .max_height(height)
                // Open at full height. Otherwise a list this long grows a little each frame, and
                // the buttons under it move away from the pointer.
                .min_scrolled_height(height)
                .show(ui, |ui| {
                    ui.columns(3, |columns| {
                        columns[0].strong("Project and editing");
                        columns[1].strong("Tools");
                        columns[2].strong("Preview");
                        for (index, binding) in self.bindings.iter().enumerate() {
                            let (column, name) = match binding.action {
                                Action::Brush(_) | Action::Palette => (1, binding.name.to_owned()),
                                action if action.in_preview() => (2, in_preview_column(binding)),
                                _ => (0, binding.name.to_owned()),
                            };
                            let ui = &mut columns[column];
                            let recording = self.recording == Some(index);
                            let hint = if recording {
                                "Press a key…".to_owned()
                            } else {
                                binding.shortcut.map_or("Not set".to_owned(), display)
                            };
                            let button = egui::Button::new(name)
                                .selected(recording)
                                .right_text(hint)
                                .min_size(egui::vec2(ui.available_width(), 24.0));
                            if guard.clicked(&ui.add(button)) {
                                self.recording = Some(index);
                                self.error = None;
                            }
                        }
                    });
                });
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.separator();
            ui.horizontal(|ui| {
                let ready = self.recording.is_none()
                    && (self.bindings != keymap.bindings || keymap.load_changed);
                if guard.clicked(&ui.add_enabled(ready, egui::Button::new("Save shortcuts"))) {
                    match keymap.save(&self.bindings, project) {
                        Ok(()) => return true,
                        Err(e) => self.error = Some(e),
                    }
                }
                if guard.button(ui, "Restore defaults") {
                    self.bindings = defaults();
                    self.recording = None;
                    self.error = None;
                }
                guard.button(ui, "Cancel")
            })
            .inner
        });
        !response.inner && !guard.should_close(&response)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{dialogs::Dialog, Rename};
    use editor_model::Session;

    pub(crate) fn editor(root: &Path) -> Editor {
        let session = Session::create(&root.join("project")).unwrap();
        let map = Keymap::from_path(
            Ok(root.join("config/bdrpg/shortcuts.conf")),
            session.directory(),
        );
        Editor::new(session, map, None, None)
    }

    fn input(modifiers: Modifiers, key: Key) -> egui::RawInput {
        let mut input = egui::RawInput::default();
        for pressed in [true, false] {
            input.events.push(Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            });
        }
        input
    }

    fn send(editor: &mut Editor, modifiers: Modifiers, key: Key) {
        egui::Context::default()
            .run_ui(input(modifiers, key), |ui| route(ui.ctx(), editor))
            .drop_without_applying_deltas();
    }

    #[test]
    fn old_shortcuts_gain_preview_arrows_without_stealing_existing_keys() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        let path = root.path().join("shortcuts.conf");
        fs::write(&path, "Wall=J\n").unwrap();
        let mut map = Keymap::from_path(Ok(path.clone()), &project);
        for (control, key, hint) in [
            (Control::Forward, Key::ArrowUp, "Up"),
            (Control::Back, Key::ArrowDown, "Down"),
            (Control::Left, Key::ArrowLeft, "Left"),
            (Control::Right, Key::ArrowRight, "Right"),
        ] {
            let action = Action::Preview(control);
            assert_eq!(map.hint(action), hint);
            let binding = map.bindings.iter().find(|b| b.action == action).unwrap();
            assert_eq!(
                binding.shortcut,
                Some(KeyboardShortcut::new(Modifiers::NONE, key))
            );
        }
        let mut draft = map.edit();
        let forward = Action::Preview(Control::Forward);
        draft.recording = draft.bindings.iter().position(|b| b.action == forward);
        let ctx = egui::Context::default();
        for (key, conflict) in [(Key::J, "Wall"), (Key::ArrowLeft, "Preview turn left")] {
            ctx.run_ui(input(Modifiers::NONE, key), |ui| draft.capture(ui.ctx()))
                .drop_without_applying_deltas();
            assert!(draft.error.as_deref().unwrap().contains(conflict));
        }
        ctx.run_ui(input(Modifiers::SHIFT, Key::J), |ui| {
            draft.capture(ui.ctx())
        })
        .drop_without_applying_deltas();
        map.save(&draft.bindings, &project).unwrap();
        let reopened = Keymap::from_path(Ok(path), &project);
        assert_eq!(reopened.hint(forward), "Shift+J");
        assert_eq!(reopened.hint(Action::Brush(Tool::Wall)), "J");
        let up = KeyboardShortcut::new(Modifiers::NONE, Key::ArrowUp);
        assert!(validate(&reopened.bindings, forward, up).is_ok());
        assert!(validate(&reopened.bindings, Action::Palette, up).is_err());
        let delete = KeyboardShortcut::new(Modifiers::NONE, Key::Delete);
        assert!(validate(&reopened.bindings, forward, delete).is_err());
    }

    #[test]
    fn an_older_file_keeps_its_keys_and_new_actions_move_aside_with_a_notice() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        let path = root.path().join("shortcuts.conf");
        // Written before Select, Mirror and Delete Select area had keys.
        let previous = "Wall=M\nDoor=H\nErase=Delete\n";
        fs::write(&path, previous).unwrap();
        let keys = Keymap::from_path(Ok(path.clone()), &project);
        assert!(keys.path.is_ok());
        assert_eq!(keys.hint(Action::Brush(Tool::Wall)), "M");
        assert_eq!(keys.hint(Action::Brush(Tool::Door)), "H");
        assert_eq!(keys.hint(Action::Brush(Tool::Erase)), "Delete");
        // Select's Ctrl+M is free, so it keeps its default.
        assert_eq!(keys.hint(Action::Brush(Tool::Select)), "Ctrl+M");
        assert_eq!(keys.hint(Action::Mirror), "Shift+H");
        assert_eq!(keys.hint(Action::Delete), "Shift+Delete");
        // Untouched defaults stay where they were.
        assert_eq!(keys.hint(Action::Rotate), "R");
        assert_eq!(
            keys.notice.as_deref(),
            Some(
                "New shortcuts moved: Delete Select area Shift+Delete, Mirror copy Shift+H \
                 (Edit > Shortcuts)"
            )
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), previous);
        for name in NEWER {
            assert!(defaults().iter().any(|b| b.name == name), "{name}");
        }
        // The editor says so once, in the status line.
        let session = Session::create(&root.path().join("work")).unwrap();
        let editor = Editor::new(session, keys, None, None);
        assert!(editor
            .message
            .as_deref()
            .unwrap()
            .contains("Mirror copy Shift+H"));
        assert!(editor.keymap.notice.is_none());
        // Files saved by test builds before the Select area rename still load.
        fs::write(
            &path,
            "Delete selection=Shift+K\nClear selection=Ctrl+Shift+D\n",
        )
        .unwrap();
        let renamed = Keymap::from_path(Ok(path.clone()), &project);
        assert!(renamed.path.is_ok());
        assert_eq!(renamed.hint(Action::Delete), "Shift+K");
        assert_eq!(
            renamed.binding(Action::ClearSelection),
            parse_shortcut("Ctrl+Shift+D")
        );
        // A Ctrl shortcut keeps its Ctrl and gains Shift.
        fs::write(&path, "Floor=Ctrl+X\n").unwrap();
        let cut = Keymap::from_path(Ok(path.clone()), &project);
        assert_eq!(cut.binding(Action::Cut), parse_shortcut("Ctrl+Shift+X"));
        // A file whose keys clash with nothing new moves nothing and says nothing.
        fs::write(&path, "Wall=J\n").unwrap();
        assert!(Keymap::from_path(Ok(path), &project).notice.is_none());
    }

    #[test]
    fn older_files_keep_keys_that_preview_controls_now_use_by_default() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        let path = root.path().join("shortcuts.conf");
        fs::write(
            &path,
            "Quick Tool Palette=Space\nWall=R\nTurn copy right=T\n",
        )
        .unwrap();
        let keys = Keymap::from_path(Ok(path.clone()), &project);
        assert_eq!(keys.edit_error(), None);
        assert_eq!(keys.hint(Action::Palette), "Space");
        assert_eq!(keys.hint(Action::Brush(Tool::Wall)), "R");
        let hint = |command| keys.hint(Action::Playback(command));
        // The three stay on one key, and Play here keeps its own.
        for command in [Command::Play, Command::Pause, Command::Resume] {
            assert_eq!(hint(command), "Ctrl+Space", "{command:?}");
        }
        assert_eq!(hint(Command::PlayHere), "Shift+Space");
        assert_eq!(hint(Command::Reload), "Shift+R");
        assert_eq!(hint(Command::AlternateReload), "/");
        assert_eq!(
            keys.notice.as_deref(),
            Some(
                "New shortcuts moved: Preview play Ctrl+Space, Preview pause Ctrl+Space, \
                 Preview resume Ctrl+Space, Preview reload Shift+R (Edit > Shortcuts)"
            )
        );
        // V faces Preview forward since #133.
        fs::write(&path, "Wall=V\n").unwrap();
        let v = Keymap::from_path(Ok(path.clone()), &project);
        assert_eq!(v.edit_error(), None);
        assert_eq!(v.hint(Action::Brush(Tool::Wall)), "V");
        assert_eq!(v.hint(Action::Playback(Command::FaceForward)), "Shift+V");
        // This file already uses W for Wall, but leaves the playback controls free.
        let before: String = before_ctrl_brushes()
            .lines()
            .filter(|line| {
                defaults().iter().any(|b| {
                    !matches!(b.action, Action::Playback(_))
                        && line.starts_with(&format!("{}=", b.name))
                })
            })
            .map(|line| format!("{line}\n"))
            .collect();
        assert!(before.contains("Turn copy right=R\n") && !before.contains("Preview play"));
        fs::write(&path, before).unwrap();
        fs::write(format_marker(&path), FORMAT).unwrap();
        let keys = Keymap::from_path(Ok(path), &project);
        assert_eq!(keys.edit_error(), None);
        assert_eq!(keys.hint(Action::Brush(Tool::Wall)), "W");
        assert_ne!(keys.hint(Action::AlternateMove(Control::Forward)), "W");
        assert_eq!(
            keys.control_hint(Command::Reload).as_deref(),
            Some("R or /")
        );
    }

    #[test]
    fn a_preview_control_with_no_free_key_is_left_blank_instead_of_refusing_the_file() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        let path = root.path().join("shortcuts.conf");
        let names = [
            "New project",
            "Open",
            "Save",
            "Save As",
            "Quit",
            "Undo",
            "Redo",
            "Copy",
        ];
        let mods = [
            "",
            "Shift+",
            "Ctrl+",
            "Alt+",
            "Ctrl+Shift+",
            "Alt+Shift+",
            "Ctrl+Alt+",
            "Ctrl+Alt+Shift+",
        ];
        let file: String = names
            .iter()
            .zip(mods)
            .map(|(name, mods)| format!("{name}={mods}Space\n"))
            .collect();
        fs::write(&path, file).unwrap();
        let keys = Keymap::from_path(Ok(path), &project);
        assert_eq!(keys.edit_error(), None);
        assert_eq!(keys.hint(Action::New), "Space");
        for command in [
            Command::Play,
            Command::Pause,
            Command::Resume,
            Command::PlayHere,
        ] {
            assert_eq!(keys.control_hint(command), None, "{command:?}");
        }
        assert!(keys.notice.unwrap().contains(
            "New shortcuts without a free key: Preview play, Preview pause, Preview resume, \
             Preview play here"
        ));
    }

    #[test]
    fn preview_controls_start_with_the_owners_keys_and_leave_movement_its_own() {
        let keys = Keymap::for_capture();
        for (command, hint) in [
            (Command::Play, "Space"),
            (Command::Pause, "Space"),
            (Command::Resume, "Space"),
            (Command::PlayHere, "Shift+Space"),
            (Command::Reload, "R"),
            (Command::AlternateReload, "/"),
            (Command::Stop, ""),
            (Command::Teleport, ""),
            (Command::LowerCamera, ""),
            (Command::FreeLook, ""),
            (Command::FaceForward, "V"),
            (Command::Speed, ""),
        ] {
            assert_eq!(keys.hint(Action::Playback(command)), hint, "{command:?}");
        }
        for (control, hint) in [
            (Control::Forward, "Up"),
            (Control::Back, "Down"),
            (Control::Left, "Left"),
            (Control::Right, "Right"),
        ] {
            assert_eq!(keys.hint(Action::Preview(control)), hint);
        }
        // Only movement can take an arrow, so an arrow never runs a control.
        let up = KeyboardShortcut::new(Modifiers::ALT, Key::ArrowUp);
        assert!(validate(&keys.bindings, Action::Playback(Command::Play), up).is_err());
    }

    #[test]
    fn brushes_default_to_ctrl_and_two_add_shift_beside_open_copy_and_clear() {
        let keys = Keymap::for_capture();
        for (tool, hint) in [
            (Tool::Floor, "Ctrl+F"),
            (Tool::Erase, "Ctrl+E"),
            (Tool::Wall, "Ctrl+W"),
            (Tool::Door, "Ctrl+Shift+D"),
            (Tool::Opening, "Ctrl+Shift+C"),
            (Tool::Fill, "Ctrl+B"),
            (Tool::Select, "Ctrl+M"),
        ] {
            assert_eq!(keys.hint(Action::Brush(tool)), hint, "{tool:?}");
        }
        for (action, hint) in [
            (Action::Open, "Ctrl+O"),
            (Action::Copy, "Ctrl+C"),
            (Action::ClearSelection, "Ctrl+D"),
            (Action::Palette, "P"),
            (Action::Rotate, "R"),
            (Action::Mirror, "H"),
        ] {
            assert_eq!(keys.hint(action), hint);
        }
        for binding in &keys.bindings {
            if let Some(shortcut) = binding.shortcut {
                validate(&keys.bindings, binding.action, shortcut).unwrap();
            }
        }
        assert!(!keys.bindings.iter().any(|b| b.name == "Opening"));
        assert!(!keys
            .bindings
            .iter()
            .any(|b| b.action == Action::Brush(Tool::Clear)));
        // A plain letter no longer picks a brush; Ctrl and the letter does.
        let root = tempfile::tempdir().unwrap();
        let mut editor = editor(root.path());
        send(&mut editor, Modifiers::NONE, Key::W);
        assert_eq!(editor.session.tool, Tool::Floor);
        send(&mut editor, Modifiers::COMMAND | Modifiers::CTRL, Key::W);
        assert_eq!(editor.session.tool, Tool::Wall);
        send(&mut editor, Modifiers::COMMAND | Modifiers::CTRL, Key::D);
        assert_eq!(editor.session.tool, Tool::Wall);
        let shifted = Modifiers::COMMAND | Modifiers::CTRL | Modifiers::SHIFT;
        send(&mut editor, shifted, Key::D);
        assert_eq!(editor.session.tool, Tool::Door);
        send(&mut editor, shifted, Key::O);
        assert_eq!(editor.session.tool, Tool::Door);
        send(&mut editor, Modifiers::NONE, Key::C);
        assert_eq!(editor.session.tool, Tool::Door);
        send(&mut editor, shifted, Key::C);
        assert_eq!(editor.session.tool, Tool::Opening);
    }

    /// A file saved before #131: every action, with the brushes on their plain letters.
    fn before_ctrl_brushes() -> String {
        let mut file: String = defaults()
            .iter()
            .filter(|b| !(b.action.movement().is_some() && b.action.may_be_blank()))
            .filter_map(|b| {
                let shortcut = b.shortcut?;
                let key = match b.action {
                    Action::Brush(_) => {
                        KeyboardShortcut::new(Modifiers::NONE, shortcut.logical_key)
                    }
                    _ => shortcut,
                };
                Some(format!(
                    "{}={}\n",
                    b.name,
                    key.format(&ModifierNames::NAMES, false)
                ))
            })
            .collect();
        // The old file had both brushes, before either retirement or Ctrl migration.
        file.push_str("Opening=O\n");
        file
    }

    #[test]
    fn saved_plain_brush_letters_move_to_ctrl_unless_taken_and_a_clash_is_reported() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        let path = root.path().join("shortcuts.conf");
        let previous = before_ctrl_brushes();
        assert!(previous.contains("Floor=F\n") && previous.contains("Clear=C\n"));
        fs::write(&path, &previous).unwrap();
        let mut keys = Keymap::from_path(Ok(path.clone()), &project);
        assert!(keys.path.is_ok());
        assert!(keys.bindings == defaults());
        assert_eq!(
            keys.notice.as_deref(),
            Some("Brush shortcuts now use Ctrl (Edit > Shortcuts)")
        );
        // The file is untouched until shortcuts are saved, and Save shortcuts is offered even
        // with no edit (R1-2).
        assert_eq!(fs::read_to_string(&path).unwrap(), previous);
        assert!(keys.load_changed);
        keys.save(&defaults(), &project).unwrap();
        assert!(!keys.load_changed);
        let marker = format_marker(&path);
        assert_eq!(fs::read_to_string(&marker).unwrap(), FORMAT);
        let reopened = Keymap::from_path(Ok(path.clone()), &project);
        assert!(reopened.notice.is_none() && !reopened.load_changed);

        // Once saved in the new format, a plain letter the user picks stays across restarts,
        // and a second save in the same session isn't refused as changed on disk (R1-1).
        let mut chosen = defaults();
        let floor = chosen
            .iter()
            .position(|b| b.action == Action::Brush(Tool::Floor))
            .unwrap();
        chosen[floor].shortcut = Some(KeyboardShortcut::new(Modifiers::NONE, Key::F));
        keys.save(&chosen, &project).unwrap();
        let restarted = Keymap::from_path(Ok(path.clone()), &project);
        assert_eq!(restarted.hint(Action::Brush(Tool::Floor)), "F");
        assert!(restarted.notice.is_none());
        keys.save(&defaults(), &project).unwrap();
        fs::remove_file(&marker).unwrap();

        // A brush the user moved keeps its key; one still on its letter moves.
        let custom = previous.replace("Wall=W\n", "Wall=J\n");
        fs::write(&path, &custom).unwrap();
        let keys = Keymap::from_path(Ok(path.clone()), &project);
        assert_eq!(keys.hint(Action::Brush(Tool::Wall)), "J");
        assert_eq!(keys.hint(Action::Brush(Tool::Floor)), "Ctrl+F");

        // When another action holds the Ctrl key, the brush keeps its letter and both keep working.
        let taken = previous.replace("Quick Tool Palette=P\n", "Quick Tool Palette=Ctrl+F\n");
        fs::write(&path, &taken).unwrap();
        let keys = Keymap::from_path(Ok(path.clone()), &project);
        assert!(keys.path.is_ok());
        assert_eq!(keys.hint(Action::Brush(Tool::Floor)), "F");
        assert_eq!(keys.hint(Action::Palette), "Ctrl+F");
        assert_eq!(keys.hint(Action::Brush(Tool::Erase)), "Ctrl+E");
        assert_eq!(
            keys.notice.as_deref(),
            Some(
                "Brush shortcuts now use Ctrl; Floor kept F: Quick Tool Palette uses Ctrl+F \
                 (Edit > Shortcuts)"
            )
        );
        let session = Session::create(&root.path().join("work")).unwrap();
        let mut editor = Editor::new(session, keys, None, None);
        editor.message = None;
        send(&mut editor, Modifiers::COMMAND | Modifiers::CTRL, Key::E);
        assert_eq!(editor.session.tool, Tool::Erase);
        send(&mut editor, Modifiers::NONE, Key::F);
        assert_eq!(editor.session.tool, Tool::Floor);
        send(&mut editor, Modifiers::COMMAND | Modifiers::CTRL, Key::F);
        assert!(editor.canvas.palette_open());

        // A brush the file doesn't name steps aside like a newer action.
        fs::write(&path, "Open=Ctrl+W\n").unwrap();
        let keys = Keymap::from_path(Ok(path.clone()), &project);
        assert_eq!(keys.hint(Action::Open), "Ctrl+W");
        assert_eq!(keys.hint(Action::Brush(Tool::Wall)), "Ctrl+Shift+W");
        assert_eq!(
            keys.notice.as_deref(),
            Some("Brushes moved: Wall Ctrl+Shift+W (Edit > Shortcuts)")
        );
        // A brush that steps aside stays on Ctrl while a Ctrl key is free (R1-3).
        fs::write(
            &path,
            "Open=Ctrl+Shift+C\nSave=Ctrl+C\nCopy=Ctrl+Alt+Shift+C\n",
        )
        .unwrap();
        let keys = Keymap::from_path(Ok(path.clone()), &project);
        assert!(keys.path.is_ok());
        assert_eq!(keys.hint(Action::Brush(Tool::Opening)), "Ctrl+Alt+C");
        // The marker, not the letters, says a file is already in the new format.
        fs::write(&path, &previous).unwrap();
        fs::write(format_marker(&path), FORMAT).unwrap();
        let keys = Keymap::from_path(Ok(path), &project);
        assert_eq!(keys.hint(Action::Brush(Tool::Wall)), "W");
        assert!(keys
            .notice
            .as_deref()
            .unwrap()
            .contains("Preview alternate forward"));
    }

    #[test]
    fn a_failed_marker_write_keeps_the_saved_keys_and_can_be_retried() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        let path = root.path().join("shortcuts.conf");
        fs::write(&path, before_ctrl_brushes()).unwrap();
        let mut keys = Keymap::from_path(Ok(path.clone()), &project);
        let marker = format_marker(&path);
        fs::create_dir_all(marker.join("blocked")).unwrap();
        let mut chosen = defaults();
        let floor = chosen
            .iter()
            .position(|b| b.action == Action::Brush(Tool::Floor))
            .unwrap();
        chosen[floor].shortcut = Some(KeyboardShortcut::new(Modifiers::NONE, Key::F));
        let error = keys.save(&chosen, &project).unwrap_err();
        assert!(error.contains("shortcuts.format"), "{error}");
        // The file holds the new keys, and so does the session; Save stays offered.
        assert!(fs::read_to_string(&path).unwrap().contains("Floor=F\n"));
        assert_eq!(keys.hint(Action::Brush(Tool::Floor)), "F");
        assert!(keys.load_changed);
        fs::remove_dir_all(&marker).unwrap();
        keys.save(&chosen, &project).unwrap();
        assert!(!keys.load_changed && marked(&path));
        let restarted = Keymap::from_path(Ok(path), &project);
        assert_eq!(restarted.hint(Action::Brush(Tool::Floor)), "F");
        assert!(restarted.notice.is_none());
    }

    #[test]
    fn select_uses_ctrl_alt_when_six_older_bindings_use_m() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        let path = root.path().join("shortcuts.conf");
        let previous = "Wall=M\nDoor=Shift+M\nErase=Ctrl+M\nFloor=Alt+M\n\
                        Fill=Ctrl+Shift+M\nClear=Alt+Shift+M\n";
        fs::write(&path, previous).unwrap();
        let keys = Keymap::from_path(Ok(path), &project);
        for (tool, binding) in [
            (Tool::Wall, "M"),
            (Tool::Door, "Shift+M"),
            (Tool::Erase, "Ctrl+M"),
            (Tool::Floor, "Alt+M"),
            (Tool::Fill, "Ctrl+Shift+M"),
            (Tool::Opening, "Alt+Shift+M"),
            (Tool::Select, "Ctrl+Alt+M"),
        ] {
            assert_eq!(keys.binding(Action::Brush(tool)), parse_shortcut(binding));
        }
    }

    #[test]
    fn retired_opening_shortcut_does_not_replace_clear_or_reset_other_bindings() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        let path = root.path().join("shortcuts.conf");
        fs::write(&path, "Opening=J\n").unwrap();
        let clear = Action::Brush(Tool::Opening);
        let keys = Keymap::from_path(Ok(path.clone()), &project);
        assert!(keys.path.is_ok());
        assert_eq!(keys.hint(clear), "Ctrl+Shift+C");
        assert_eq!(fs::read_to_string(&path).unwrap(), "Opening=J\n");
        assert!(!format_marker(&path).exists());

        let previous = "Clear=Alt+C\nOpening=J\nWall=K\n";
        fs::write(&path, previous).unwrap();
        let mut keys = Keymap::from_path(Ok(path.clone()), &project);
        assert!(keys.path.is_ok());
        assert_eq!(keys.binding(clear), parse_shortcut("Alt+C"));
        assert_eq!(keys.hint(Action::Brush(Tool::Wall)), "K");
        assert!(!keys.bindings.iter().any(|b| b.name == "Opening"));
        assert_eq!(fs::read_to_string(&path).unwrap(), previous);

        let bindings = keys.bindings.clone();
        keys.save(&bindings, &project).unwrap();
        let saved = fs::read_to_string(&path).unwrap();
        assert!(saved.lines().any(|line| line == "Clear=Alt+C"));
        assert!(saved.lines().any(|line| line == "Wall=K"));
        assert!(!saved.lines().any(|line| line.starts_with("Opening=")));
        let marker = format_marker(&path);
        assert_eq!(fs::read_to_string(&marker).unwrap(), FORMAT);

        // A file saved after #131 can deliberately keep Clear on its own plain letter.
        // Even if the retired action uses the new default, it takes no key or action.
        let marked_file = "Clear=C\nOpening=Ctrl+Shift+C\nWall=K\n";
        fs::write(&path, marked_file).unwrap();
        let mut marked_keys = Keymap::from_path(Ok(path.clone()), &project);
        assert!(marked_keys.path.is_ok());
        assert_eq!(marked_keys.hint(clear), "C");
        assert_eq!(marked_keys.hint(Action::Brush(Tool::Wall)), "K");
        assert!(marked_keys.notice.is_none());
        assert!(!marked_keys.load_changed);
        assert_eq!(fs::read_to_string(&path).unwrap(), marked_file);
        assert_eq!(fs::read_to_string(&marker).unwrap(), FORMAT);
        let bindings = marked_keys.bindings.clone();
        marked_keys.save(&bindings, &project).unwrap();
        let saved = fs::read_to_string(&path).unwrap();
        assert!(saved.lines().any(|line| line == "Clear=C"));
        assert!(!saved.lines().any(|line| line.starts_with("Opening=")));
        let reopened = Keymap::from_path(Ok(path), &project);
        assert_eq!(reopened.hint(clear), "C");
        assert!(reopened.notice.is_none());
    }

    #[test]
    fn old_preview_bindings_keep_their_keys_when_shift_up_is_taken() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        let path = root.path().join("shortcuts.conf");
        let previous = "Wall=J\nPreview forward=Shift+Up\nPreview back=Ctrl+Up\n\
                        Preview turn left=Alt+Up\nPreview turn right=Ctrl+Shift+Up\n";
        fs::write(&path, previous).unwrap();
        let mut keys = Keymap::from_path(Ok(path.clone()), &project);
        assert_eq!(keys.hint(Action::Brush(Tool::Wall)), "J");
        let run = Action::Preview(Control::Run);
        assert_eq!(keys.binding(run), parse_shortcut("Alt+Shift+Up"));
        assert_eq!(fs::read_to_string(&path).unwrap(), previous);
        let mut draft = keys.edit();
        let index = draft.bindings.iter().position(|b| b.action == run).unwrap();
        draft.recording = Some(index);
        let ctx = egui::Context::default();
        ctx.run_ui(input(Modifiers::SHIFT, Key::ArrowUp), |ui| {
            draft.capture(ui.ctx())
        })
        .drop_without_applying_deltas();
        assert!(draft.error.as_deref().unwrap().contains("Preview forward"));
        ctx.run_ui(input(Modifiers::NONE, Key::K), |ui| draft.capture(ui.ctx()))
            .drop_without_applying_deltas();
        keys.save(&draft.bindings, &project).unwrap();
        let saved = fs::read_to_string(&path).unwrap();
        for entry in previous.lines() {
            assert!(saved.lines().any(|line| line == entry), "{entry}");
        }
        assert_eq!(Keymap::from_path(Ok(path.clone()), &project).hint(run), "K");

        for invalid in ["Open=Alt+Shift+Up", "Preview run=Shift+Up"] {
            fs::write(&path, format!("{previous}{invalid}\n")).unwrap();
            assert!(read(&path, &project).is_err());
        }
    }

    #[test]
    fn inactive_preview_leaves_arrow_keys_for_widgets() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = editor(root.path());
        egui::Context::default()
            .run_ui(input(Modifiers::NONE, Key::ArrowUp), |ui| {
                route(ui.ctx(), &mut editor);
                assert!(ui.input(|i| i.key_pressed(Key::ArrowUp)));
            })
            .drop_without_applying_deltas();
    }

    #[test]
    fn capture_rejects_conflicts_and_the_rebound_brush_survives_restart() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = editor(root.path());
        let mut draft = editor.keymap.edit();
        let wall = draft
            .bindings
            .iter()
            .position(|b| b.action == Action::Brush(Tool::Wall))
            .unwrap();
        draft.recording = Some(wall);
        let ctx = egui::Context::default();
        let command = Modifiers::COMMAND | Modifiers::CTRL;
        ctx.run_ui(input(command, Key::Y), |ui| draft.capture(ui.ctx()))
            .drop_without_applying_deltas();
        assert!(draft.error.as_deref().unwrap().contains("Alternate redo"));
        assert_eq!(draft.bindings[wall].shortcut.unwrap().logical_key, Key::W);
        let shifted = command | Modifiers::SHIFT;
        ctx.run_ui(input(shifted, Key::Y), |ui| draft.capture(ui.ctx()))
            .drop_without_applying_deltas();
        assert!(draft.recording.is_none());
        let project = editor.session.directory();
        let original = fs::read(project.join("project.json")).unwrap();
        editor.keymap.save(&draft.bindings, project).unwrap();
        assert_eq!(fs::read(project.join("project.json")).unwrap(), original);
        let path = root.path().join("config/bdrpg/shortcuts.conf");
        let map = Keymap::from_path(Ok(path), project);
        let mut restarted = Editor::new(Session::open(project, None).unwrap(), map, None, None);
        send(&mut restarted, Modifiers::NONE, Key::W);
        assert_eq!(restarted.session.tool, Tool::Floor);
        send(&mut restarted, shifted, Key::Y);
        assert_eq!(restarted.session.tool, Tool::Wall);
    }

    #[test]
    fn brush_shortcuts_need_a_fresh_map_press() {
        use crate::canvas::View;
        use egui::{pos2, vec2, PointerButton, Rect};

        let root = tempfile::tempdir().unwrap();
        let mut editor = editor(root.path());
        editor.session.begin_stroke((-0.5, 0.5));
        editor.session.extend_stroke((1.5, 0.5));
        assert!(editor.session.finish_stroke().unwrap());
        editor.session.save().unwrap();
        editor.canvas.set_view(View::new(vec2(0.5, 0.5), 20.));

        let ctx = egui::Context::default();
        let frame = |editor: &mut Editor, buttons: &[bool], key: Option<Key>| {
            let mut raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(400., 300.))),
                ..Default::default()
            };
            raw.events
                .extend(buttons.iter().map(|&pressed| Event::PointerButton {
                    pos: pos2(200., 150.),
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }));
            if let Some(key) = key {
                let ctrl = Modifiers::CTRL | Modifiers::COMMAND;
                raw.events.extend(input(ctrl, key).events);
            }
            ctx.run_ui(raw, |ui| {
                route(ui.ctx(), editor);
                editor.canvas.show(
                    ui,
                    &mut editor.session,
                    &mut editor.message,
                    &editor.keymap,
                    editor.inventory.is_some(),
                    None,
                );
            })
            .drop_without_applying_deltas();
        };
        let unchanged = |editor: &Editor, tool| {
            assert_eq!(editor.session.tool, tool);
            assert!(editor.session.stroke().is_none());
            assert_eq!(editor.session.revision(), 1);
            assert!(!editor.session.unsaved());
            assert_eq!(editor.session.map().dungeon().floors().len(), 3);
        };
        frame(&mut editor, &[], None);
        frame(&mut editor, &[true, false], Some(Key::E));
        unchanged(&editor, Tool::Erase);
        frame(&mut editor, &[true, false, true, false], Some(Key::B));
        unchanged(&editor, Tool::Fill);

        let config = root.path().join("rebound.conf");
        fs::write(&config, "Erase=Ctrl+J\n").unwrap();
        editor.keymap = Keymap::from_path(Ok(config), editor.session.directory());
        frame(&mut editor, &[true], Some(Key::J));
        unchanged(&editor, Tool::Erase);
        frame(&mut editor, &[], None);
        frame(&mut editor, &[false], None);
        unchanged(&editor, Tool::Erase);

        frame(&mut editor, &[true], None);
        assert!(editor.session.stroke().is_some());
        frame(&mut editor, &[false], Some(Key::B));
        unchanged(&editor, Tool::Fill);
        frame(&mut editor, &[true, false], None);
        assert_eq!(editor.session.revision(), 2);
        assert!(editor.session.map().dungeon().floors().is_empty());
    }

    fn workspace_batch(
        ctx: &egui::Context,
        editor: &mut Editor,
        events: Vec<Event>,
    ) -> egui::FullOutput {
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1366., 768.),
            )),
            events,
            ..Default::default()
        };
        ctx.run_ui(raw, |ui| {
            route(ui.ctx(), editor);
            crate::workspace::show(ui, editor);
        })
    }

    fn primary(pos: egui::Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn cancelling_a_batched_stroke_preserves_both_history_branches() {
        use egui::pos2;
        let dir = tempfile::tempdir().unwrap();
        let mut e = editor(dir.path());
        for x in [0.5, 1200.5] {
            e.session.begin_stroke((x, 0.5));
            assert!(e.session.finish_stroke().unwrap());
        }
        assert!(e.session.undo());
        e.session.save().unwrap();
        let saved = e.session.map().dungeon().clone();
        let unchanged = |e: &Editor| {
            assert_eq!(e.session.revision(), 1);
            assert_eq!(e.session.map().dungeon(), &saved);
            assert!(!e.session.unsaved() && e.session.can_undo() && e.session.can_redo());
            assert!(e.session.stroke().is_none());
        };
        let ctx = egui::Context::default();
        let frame = |e: &mut Editor, events| {
            workspace_batch(&ctx, e, events).drop_without_applying_deltas()
        };
        let start = pos2(765., 360.);
        let end = pos2(835., 360.);
        let drag = || {
            vec![
                Event::PointerMoved(start),
                primary(start, true),
                Event::PointerMoved(end),
            ]
        };
        let command = Modifiers::COMMAND;
        let undo = || input(command, Key::Z).events;
        let esc = || input(Modifiers::NONE, Key::Escape).events;
        frame(&mut e, vec![]);
        for keys in [
            undo(),
            [input(Modifiers::NONE, Key::P).events, undo()].concat(),
            esc(),
            input(command, Key::Y).events,
            input(command | Modifiers::SHIFT, Key::Z).events,
        ] {
            frame(&mut e, [drag(), keys, vec![primary(end, false)]].concat());
            unchanged(&e);
        }
        frame(
            &mut e,
            [
                drag(),
                input(Modifiers::NONE, Key::P).events,
                undo(),
                vec![primary(end, false), primary(end, true), primary(end, false)],
            ]
            .concat(),
        );
        unchanged(&e);
        frame(&mut e, drag());
        assert!(e.session.stroke().is_some());
        frame(&mut e, [esc(), undo(), vec![primary(end, false)]].concat());
        unchanged(&e);

        let path = dir.path().join("rebound.conf");
        fs::write(&path, "Undo=J\n").unwrap();
        e.keymap = Keymap::from_path(Ok(path), e.session.directory());
        let rebound = || input(Modifiers::NONE, Key::J).events;
        frame(&mut e, [drag(), rebound()].concat());
        unchanged(&e);
        frame(&mut e, vec![]);
        frame(&mut e, vec![primary(end, false)]);
        unchanged(&e);

        // The Project panel and a zoomed-out overview cannot start a stroke.
        let panel = pos2(30., 200.);
        frame(
            &mut e,
            [
                vec![primary(panel, true), primary(panel, false)],
                input(command, Key::Y).events,
            ]
            .concat(),
        );
        assert_eq!(e.session.revision(), 2);
        e.canvas.frame_map();
        frame(&mut e, vec![]);
        frame(
            &mut e,
            [drag(), rebound(), vec![primary(end, false)]].concat(),
        );
        unchanged(&e);
        frame(&mut e, rebound());
        assert_eq!(e.session.revision(), 0);
    }

    #[test]
    fn a_brush_button_cannot_retarget_an_earlier_map_click() {
        use egui::{pos2, vec2};
        let root = tempfile::tempdir().unwrap();
        let mut e = editor(root.path());
        e.session.begin_stroke((0.5, 0.5));
        assert!(e.session.finish_stroke().unwrap());
        e.canvas
            .set_view(crate::canvas::View::new(vec2(0.5, 0.5), 160.));
        let ctx = egui::Context::default();
        workspace_batch(&ctx, &mut e, vec![]).drop_without_applying_deltas();
        let output = workspace_batch(&ctx, &mut e, vec![]);
        let erase = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.rows[0].text() == "Erase" => {
                    Some(t.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap();
        output.drop_without_applying_deltas();
        let click = |pos| {
            vec![
                Event::PointerMoved(pos),
                primary(pos, true),
                primary(pos, false),
            ]
        };
        let floor = pos2(673., 400.);
        workspace_batch(&ctx, &mut e, [click(floor), click(erase)].concat())
            .drop_without_applying_deltas();
        assert_eq!(e.session.tool, Tool::Erase);
        assert_eq!(e.session.revision(), 1);
        workspace_batch(&ctx, &mut e, click(floor)).drop_without_applying_deltas();
        assert!(e.session.map().dungeon().floors().is_empty());
    }

    #[test]
    fn losing_and_regaining_focus_in_one_batch_cancels_map_gestures() {
        use bevy::input::{
            mouse::{MouseButton, MouseButtonInput},
            ButtonState,
        };
        use bevy::prelude::{
            App, Camera, IntoScheduleConfigs, PreUpdate, Real, Time, Vec2, Window,
        };
        use bevy::window::{CursorMoved, PrimaryWindow, WindowEvent, WindowFocused};
        use bevy_egui::input::{
            write_egui_input_system, write_pointer_moved_and_button_messages_system,
            EguiFileDragAndDropMessage, EguiInputEvent, ModifierKeysState, WindowToEguiContextMap,
        };
        use bevy_egui::{
            run_egui_context_pass_loop_system, EguiFullOutput, EguiGlobalSettings, EguiInput,
            EguiInputSet, EguiPrimaryContextPass, EguiUserTextures, PrimaryEguiContext,
        };

        let root = tempfile::tempdir().unwrap();
        let mut app = App::new();
        app.add_message::<WindowEvent>()
            .add_message::<EguiInputEvent>()
            .add_message::<EguiFileDragAndDropMessage>()
            .init_resource::<EguiGlobalSettings>()
            .init_resource::<EguiUserTextures>()
            .init_resource::<ModifierKeysState>()
            .init_resource::<WindowToEguiContextMap>()
            .init_resource::<Time<Real>>()
            .insert_resource(editor(root.path()))
            .add_plugins(crate::input::plugin)
            .add_systems(
                PreUpdate,
                (
                    write_pointer_moved_and_button_messages_system,
                    write_egui_input_system.after(EguiInputSet::FocusContext),
                ),
            )
            .add_systems(EguiPrimaryContextPass, crate::ui);
        let world = app.world_mut();
        let window = world.spawn((PrimaryWindow, Window::default())).id();
        let camera = world.spawn((PrimaryEguiContext, Camera::default())).id();
        let mut map = world.resource_mut::<WindowToEguiContextMap>();
        map.window_to_contexts
            .entry(window)
            .or_default()
            .insert(camera);
        map.context_to_window.insert(camera, window);

        let frame = |app: &mut App, events: &[WindowEvent]| {
            for event in events {
                if let WindowEvent::WindowFocused(focus) = event {
                    app.world_mut().get_mut::<Window>(window).unwrap().focused = focus.focused;
                }
                app.world_mut().write_message(event.clone());
            }
            app.update();
            let world = app.world_mut();
            world.get_mut::<EguiInput>(camera).unwrap().screen_rect = Some(
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 720.)),
            );
            run_egui_context_pass_loop_system(world).unwrap();
            world
                .get_mut::<EguiFullOutput>(camera)
                .unwrap()
                .0
                .take()
                .unwrap()
                .drop_without_applying_deltas();
        };
        let focus = |focused| WindowEvent::WindowFocused(WindowFocused { window, focused });
        let moved = |x| {
            WindowEvent::CursorMoved(CursorMoved {
                window,
                position: Vec2::new(x, 360.),
                delta: None,
            })
        };
        let button = |state| {
            WindowEvent::MouseButtonInput(MouseButtonInput {
                window,
                button: MouseButton::Left,
                state,
            })
        };
        let down = || button(ButtonState::Pressed);
        let up = || button(ButtonState::Released);
        frame(&mut app, &[focus(true)]);
        frame(&mut app, &[moved(640.), down(), up()]);
        let mut e = app.world_mut().resource_mut::<Editor>();
        e.session.save().unwrap();
        e.session.tool = Tool::Erase;
        let path = e.session.directory().join("project.json");
        let saved = fs::read(&path).unwrap();
        let unchanged = |app: &App| {
            let s = &app.world().resource::<Editor>().session;
            assert!(s.stroke().is_none());
            assert_eq!(s.revision(), 1);
            assert_eq!(s.map().dungeon().floors().len(), 1);
            assert!(s.can_undo() && !s.can_redo() && !s.unsaved());
            assert_eq!(fs::read(&path).unwrap(), saved);
        };
        unchanged(&app);
        frame(&mut app, &[down()]);
        assert!(app.world().resource::<Editor>().session.stroke().is_some());
        frame(&mut app, &[focus(false), focus(true), up()]);
        unchanged(&app);
        frame(&mut app, &[down(), focus(false), focus(true), up()]);
        unchanged(&app);
        frame(&mut app, &[down(), focus(false), focus(true)]);
        unchanged(&app);
        frame(&mut app, &[up()]);
        unchanged(&app);

        frame(&mut app, &[down()]);
        app.world_mut()
            .get_mut::<EguiInput>(camera)
            .unwrap()
            .events
            .extend(input(Modifiers::COMMAND, Key::Z).events);
        frame(&mut app, &[focus(false), focus(true), up()]);
        unchanged(&app);
        frame(&mut app, &[down()]);
        frame(&mut app, &[focus(false)]);
        unchanged(&app);
        frame(&mut app, &[focus(true), up()]);
        unchanged(&app);

        let right = |state| {
            WindowEvent::MouseButtonInput(MouseButtonInput {
                button: MouseButton::Right,
                state,
                window,
            })
        };
        frame(&mut app, &[right(ButtonState::Pressed)]);
        frame(&mut app, &[focus(false), focus(true)]);
        frame(&mut app, &[right(ButtonState::Released)]);
        assert!(!app.world().resource::<Editor>().canvas.palette_open());
        assert!(app.world().resource::<Editor>().inspected().is_none());
        frame(&mut app, &[right(ButtonState::Pressed)]);
        frame(&mut app, &[focus(false), focus(true)]);
        frame(
            &mut app,
            &[right(ButtonState::Released), right(ButtonState::Pressed)],
        );
        assert!(!app.world().resource::<Editor>().canvas.palette_open());
        assert!(app.world().resource::<Editor>().inspected().is_none());
        frame(&mut app, &[right(ButtonState::Released)]);
        let editor = app.world().resource::<Editor>();
        assert!(!editor.canvas.palette_open());
        assert!(editor.inspected().is_some());
        assert!(!editor.canvas.inspection.picking());
        assert_eq!(editor.session.tool, Tool::Erase);
        frame(&mut app, &[focus(false), focus(true)]);
        unchanged(&app);

        frame(&mut app, &[moved(640.), down()]);
        frame(&mut app, &[up()]);
        let s = &app.world().resource::<Editor>().session;
        assert_eq!(s.revision(), 2);
        assert!(s.map().dungeon().floors().is_empty());
        assert!(s.can_undo() && s.unsaved());
    }

    #[test]
    fn a_shortcut_dismissing_the_palette_cannot_paint_through_it() {
        use crate::canvas::View;
        use egui::{pos2, vec2, PointerButton, Rect};

        let root = tempfile::tempdir().unwrap();
        let mut editor = editor(root.path());
        editor.session.begin_stroke((0.5, 0.5));
        editor.session.extend_stroke((1.5, 0.5));
        assert!(editor.session.finish_stroke().unwrap());
        let pair = editor.session.map().dungeon().clone();
        editor.session.tool = Tool::Erase;
        editor.session.begin_stroke((1.5, 0.5));
        assert!(editor.session.finish_stroke().unwrap());
        let single = editor.session.map().dungeon().clone();
        // Auto Wall on erase authors the newly exposed wall. Undo restores
        // the original pair's geometry/IDs, never the older allocation mark.
        let mut pair_after_undo = pair.records();
        assert_eq!(pair_after_undo.allocations.boundaries, Some(6));
        assert_eq!(single.records().allocations.boundaries, Some(7));
        pair_after_undo.allocations.boundaries = Some(7);
        let pair_after_undo = bdrpg::dungeon::Dungeon::from_records(&pair_after_undo).unwrap();
        editor.canvas.set_view(View::new(vec2(0.5, 0.5), 20.));

        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(pos2(0., 0.), vec2(640., 400.));
        let frame = |editor: &mut Editor, events| {
            let raw = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            ctx.run_ui(raw, |ui| {
                route(ui.ctx(), editor);
                editor.canvas.show(
                    ui,
                    &mut editor.session,
                    &mut editor.message,
                    &editor.keymap,
                    editor.inventory.is_some(),
                    None,
                );
            })
            .drop_without_applying_deltas();
        };
        let palette = || input(Modifiers::NONE, Key::P).events;
        let open = |editor: &mut Editor| {
            let anchor = pos2(120., 200.);
            frame(editor, vec![Event::PointerMoved(anchor)]);
            frame(editor, palette());
            let rect = ctx.memory(|m| m.area_rect("quick_tools")).unwrap();
            assert!(rect.contains(anchor) && !rect.contains(screen.center()));
        };
        let click = [true, false].map(|pressed| Event::PointerButton {
            pos: screen.center(),
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        let ctrl = |key| input(Modifiers::CTRL | Modifiers::COMMAND, key).events;

        open(&mut editor);
        frame(&mut editor, [click.to_vec(), ctrl(Key::S)].concat());
        assert_eq!(editor.session.revision(), 2);
        assert!(!editor.session.unsaved());
        let disk = Session::open(editor.session.directory(), None).unwrap();
        assert_eq!(disk.map().dungeon(), &single);

        open(&mut editor);
        frame(&mut editor, [ctrl(Key::Z), click.to_vec()].concat());
        assert_eq!(editor.session.map().dungeon(), &pair_after_undo);
        assert!(editor.session.unsaved() && editor.session.can_redo());

        frame(
            &mut editor,
            [click.to_vec(), palette(), ctrl(Key::Y)].concat(),
        );
        assert_eq!(editor.session.map().dungeon(), &single);
        assert!(!editor.session.unsaved());

        for key in [Key::S, Key::Z] {
            frame(&mut editor, vec![click[0].clone()]);
            assert!(editor.session.stroke().is_some());
            frame(
                &mut editor,
                [vec![click[1].clone()], palette(), ctrl(key)].concat(),
            );
            assert!(editor.session.stroke().is_none());
            assert_eq!(editor.session.map().dungeon(), &single);
            assert!(!editor.session.unsaved() && !editor.session.can_redo());
        }

        frame(&mut editor, click.to_vec());
        assert_eq!(editor.session.revision(), 3);
        assert!(editor.session.map().dungeon().floors().is_empty());
    }

    fn open_palette(ctx: &egui::Context, e: &mut Editor) -> egui::Rect {
        for events in [
            vec![Event::PointerMoved(egui::pos2(670., 390.))],
            input(Modifiers::NONE, Key::P).events,
            vec![],
        ] {
            workspace_batch(ctx, e, events).drop_without_applying_deltas();
        }
        assert!(e.canvas.palette_open());
        ctx.memory(|m| m.area_rect("quick_tools")).unwrap()
    }

    #[test]
    fn a_palette_drag_or_hold_cannot_steal_a_later_click() {
        for drag in [true, false] {
            let root = tempfile::tempdir().unwrap();
            let mut e = editor(root.path());
            e.session.tool = Tool::Wall;
            let ctx = egui::Context::default();
            let ring = open_palette(&ctx, &mut e);
            let erase = crate::palette::brush_point(ring, Tool::Erase);
            let floor = crate::palette::brush_point(ring, Tool::Floor);
            let mut press = vec![primary(erase, true)];
            if drag {
                press.push(Event::PointerMoved(floor));
            } else {
                ctx.options_mut(|o| o.input_options.max_click_duration = 0.);
            }
            workspace_batch(&ctx, &mut e, press).drop_without_applying_deltas();
            let release_then_click = vec![
                Event::PointerMoved(erase),
                primary(erase, false),
                Event::PointerMoved(floor),
                primary(floor, true),
                primary(floor, false),
            ];
            workspace_batch(&ctx, &mut e, release_then_click).drop_without_applying_deltas();
            assert_eq!(e.session.tool, Tool::Floor);
        }
    }

    #[test]
    fn palette_dismissals_cannot_pick_another_tool_or_edit_the_map() {
        use egui::vec2;
        let root = tempfile::tempdir().unwrap();
        let mut e = editor(root.path());
        e.session.tool = Tool::Wall;
        let ctx = egui::Context::default();
        let frame = |e: &mut Editor, events| {
            workspace_batch(&ctx, e, events).drop_without_applying_deltas()
        };
        let rect = open_palette(&ctx, &mut e);
        let erase = crate::palette::brush_point(rect, Tool::Erase);
        let floor = crate::palette::brush_point(rect, Tool::Floor);
        frame(&mut e, vec![primary(erase, true)]);
        let esc = input(Modifiers::NONE, Key::Escape).events;
        let output = workspace_batch(&ctx, &mut e, [esc, vec![primary(erase, false)]].concat());
        assert!(!e.canvas.palette_open() && e.session.tool == Tool::Wall);

        let outside = rect.center_top() - vec2(0., 2.);
        let exterior = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(text) if text.galley.text() == "Auto Wall" => {
                    Some(text.visual_bounding_rect().center())
                }
                _ => None,
            })
            .expect("rendered Auto Wall");
        output.drop_without_applying_deltas();
        let walls = e.session.map().dungeon().exterior_walls();
        let click = |p, trail| {
            vec![
                primary(p, true),
                primary(p, false),
                Event::PointerMoved(trail),
            ]
        };
        for (p, trail) in [(outside, erase), (outside, exterior), (exterior, exterior)] {
            open_palette(&ctx, &mut e);
            frame(&mut e, click(p, trail));
            assert!(!e.canvas.palette_open() && e.session.tool == Tool::Wall);
            assert_eq!(e.session.revision(), 0);
            assert_eq!(e.session.map().dungeon().exterior_walls(), walls);
        }
        frame(&mut e, click(exterior, exterior));
        assert_eq!(e.session.revision(), 1);
        assert_ne!(e.session.map().dungeon().exterior_walls(), walls);

        open_palette(&ctx, &mut e);
        frame(&mut e, click(floor, erase));
        assert!(!e.canvas.palette_open() && e.session.tool == Tool::Floor);
    }

    #[test]
    fn history_save_and_folder_shortcuts_use_exact_modifiers() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = editor(root.path());
        let command = Modifiers::COMMAND;
        let shifted = command | Modifiers::SHIFT;
        editor.session.begin_stroke((0.5, 0.5));
        assert!(editor.session.finish_stroke().unwrap());
        for (modifiers, key) in [(shifted, Key::Z), (command, Key::Y)] {
            send(&mut editor, command, Key::Z);
            assert_eq!(editor.session.revision(), 0);
            send(&mut editor, modifiers, key);
            assert!(editor.session.can_undo());
        }
        send(&mut editor, shifted, Key::S);
        assert!(matches!(
            editor.dialog,
            Some(Dialog::ChooseFolder(Purpose::SaveAs))
        ));
        assert!(editor.session.unsaved());
        editor.dialog = None;
        send(&mut editor, command, Key::S);
        assert!(!editor.session.unsaved());
        send(&mut editor, command, Key::O);
        assert!(matches!(
            editor.dialog,
            Some(Dialog::ChooseFolder(Purpose::Open))
        ));
    }

    #[test]
    fn fields_pending_rename_and_modals_keep_their_keys() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = editor(root.path());
        let ctx = egui::Context::default();
        let mut text = String::new();
        ctx.run_ui(Default::default(), |ui| {
            ui.text_edit_singleline(&mut text).request_focus();
        })
        .drop_without_applying_deltas();
        let mut typing = input(Modifiers::NONE, Key::D);
        typing.events.push(Event::Text("d".into()));
        ctx.run_ui(typing, |ui| {
            route(ui.ctx(), &mut editor);
            ui.text_edit_singleline(&mut text);
        })
        .drop_without_applying_deltas();
        assert_eq!(text, "d");
        // Brush shortcuts (#131) stay with the field too.
        for (modifiers, key) in [
            (Modifiers::COMMAND, Key::B),
            (Modifiers::COMMAND, Key::M),
            (Modifiers::COMMAND | Modifiers::SHIFT, Key::D),
        ] {
            ctx.run_ui(input(modifiers | Modifiers::CTRL, key), |ui| {
                route(ui.ctx(), &mut editor);
                ui.text_edit_singleline(&mut text);
            })
            .drop_without_applying_deltas();
            assert_eq!((editor.session.tool, text.as_str()), (Tool::Floor, "d"));
        }
        for (key, symbol) in [(Key::A, "ą"), (Key::U, "ü"), (Key::W, "ŵ"), (Key::H, "ħ")] {
            let mut altgr = input(Modifiers::CTRL | Modifiers::COMMAND | Modifiers::ALT, key);
            altgr.events.insert(0, Event::Text(symbol.into()));
            altgr.events.push(Event::Text("e".into()));
            let expected = format!("{text}{symbol}e");
            ctx.run_ui(altgr, |ui| {
                route(ui.ctx(), &mut editor);
                ui.text_edit_singleline(&mut text);
            })
            .drop_without_applying_deltas();
            assert_eq!(text, expected);
        }
        assert_eq!(editor.session.tool, Tool::Floor);
        editor.renaming = Some(Rename {
            id: editor.selected,
            text,
            started: false,
        });
        send(&mut editor, Modifiers::COMMAND | Modifiers::SHIFT, Key::D);
        assert_eq!(editor.session.tool, Tool::Floor);
        editor.renaming = None;
        editor.ask(Dialog::Shortcuts(editor.keymap.edit()));
        send(&mut editor, Modifiers::COMMAND, Key::Q);
        assert!(!editor.quit);
        send(&mut editor, Modifiers::COMMAND | Modifiers::SHIFT, Key::D);
        assert_eq!(editor.session.tool, Tool::Floor);
        editor.dialog = None;
        editor.session.begin_stroke((0.5, 0.5));
        send(&mut editor, Modifiers::COMMAND | Modifiers::SHIFT, Key::D);
        assert_eq!(editor.session.tool, Tool::Door);
        assert!(editor.session.stroke().is_none());
    }

    #[test]
    fn rejects_project_paths_and_preserves_invalid_preferences() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        let mut inside = Keymap::from_path(Ok(project.join("bdrpg/shortcuts.conf")), &project);
        assert!(inside.save(&defaults(), &project).is_err());
        assert!(!project.join("bdrpg").exists());
        let sentinel = project.join("bdrpg/shortcuts.conf");
        fs::create_dir(project.join("bdrpg")).unwrap();
        fs::write(&sentinel, "untouched").unwrap();
        let traversal = root.path().join("missing/../project/bdrpg/shortcuts.conf");
        let mut indirect = Keymap::from_path(Ok(traversal), &project);
        assert!(indirect.save(&defaults(), &project).is_err());
        assert_eq!(fs::read(&sentinel).unwrap(), b"untouched");
        assert!(!root.path().join("missing").exists());
        let path = root.path().join("shortcuts.conf");
        let invalid = "Wall=J\nErase=J\n";
        fs::write(&path, invalid).unwrap();
        let mut map = Keymap::from_path(Ok(path.clone()), &project);
        assert_eq!(map.hint(Action::Brush(Tool::Wall)), "Ctrl+W");
        assert!(map.save(&defaults(), &project).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), invalid);
    }

    #[test]
    fn a_map_click_cannot_use_a_stale_brush_after_a_panel_press() {
        use egui::{pos2, vec2};
        let root = tempfile::tempdir().unwrap();
        let mut e = editor(root.path());
        e.session.begin_stroke((0.5, 0.5));
        assert!(e.session.finish_stroke().unwrap());
        e.session.save().unwrap();
        let saved = e.session.map().dungeon().clone();
        e.session.tool = Tool::Erase;
        e.canvas
            .set_view(crate::canvas::View::new(vec2(0.5, 0.5), 160.));
        let ctx = egui::Context::default();
        let frame = |e: &mut Editor, events| {
            workspace_batch(&ctx, e, events).drop_without_applying_deltas()
        };
        frame(&mut e, vec![]);
        let output = workspace_batch(&ctx, &mut e, vec![]);
        let floor = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.rows[0].text() == "Floor" => {
                    Some(t.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap();
        output.drop_without_applying_deltas();
        let click = |p| vec![Event::PointerMoved(p), primary(p, true), primary(p, false)];
        let cell = pos2(673., 400.);
        frame(&mut e, [click(floor), click(cell)].concat());
        assert_eq!(e.session.revision(), 1);
        assert_eq!(e.session.map().dungeon(), &saved);
        assert!(!e.session.unsaved() && e.session.stroke().is_none());

        // A panel click can begin in the previous update and still lose its release.
        e.session.tool = Tool::Erase;
        frame(
            &mut e,
            vec![Event::PointerMoved(floor), primary(floor, true)],
        );
        frame(&mut e, [vec![primary(floor, false)], click(cell)].concat());
        assert_eq!(e.session.revision(), 1);
        assert_eq!(e.session.map().dungeon(), &saved);
        assert!(!e.session.unsaved() && e.session.stroke().is_none());

        // Moving over a panel is not a press. A later panel press cannot swallow a release.
        e.session.tool = Tool::Erase;
        frame(
            &mut e,
            vec![
                Event::PointerMoved(floor),
                Event::PointerMoved(cell),
                primary(cell, true),
            ],
        );
        assert!(e.session.stroke().is_some());
        frame(
            &mut e,
            [vec![primary(cell, false)], click(pos2(30., 660.))].concat(),
        );
        assert!(e.session.map().dungeon().floors().is_empty());

        frame(&mut e, click(floor));
        assert_eq!(e.session.tool, Tool::Floor);
        frame(&mut e, [click(cell), click(pos2(833., 400.))].concat());
        assert_eq!(e.session.map().dungeon().floors().len(), 2);
    }

    #[test]
    fn a_menu_cannot_act_behind_the_palette() {
        use egui::{pos2, Popup};
        let root = tempfile::tempdir().unwrap();
        let mut e = editor(root.path());
        e.session.begin_stroke((0.5, 0.5));
        assert!(e.session.finish_stroke().unwrap());
        let ctx = egui::Context::default();
        let frame = |e: &mut Editor, events| {
            workspace_batch(&ctx, e, events).drop_without_applying_deltas()
        };
        let click = |pos| {
            vec![
                Event::PointerMoved(pos),
                primary(pos, true),
                primary(pos, false),
            ]
        };
        let palette = || input(Modifiers::NONE, Key::P).events;
        let edit = pos2(54., 11.);
        let undo = pos2(75., 38.);
        frame(&mut e, vec![]);
        frame(&mut e, click(edit));
        frame(&mut e, vec![]);
        assert!(Popup::is_any_open(&ctx));
        frame(&mut e, [click(undo), palette()].concat());
        assert!(e.canvas.palette_open() && !Popup::is_any_open(&ctx));
        frame(
            &mut e,
            [click(pos2(429., 100.)), vec![Event::PointerMoved(undo)]].concat(),
        );
        assert!(!e.canvas.palette_open() && e.session.revision() == 1);

        frame(&mut e, [click(edit), palette()].concat());
        assert!(e.canvas.palette_open() && !Popup::is_any_open(&ctx));
        frame(&mut e, vec![Event::PointerMoved(undo), primary(undo, true)]);
        frame(&mut e, vec![primary(undo, false)]);
        assert!(!e.canvas.palette_open() && e.session.revision() == 1);

        frame(&mut e, click(edit));
        frame(&mut e, vec![]);
        frame(&mut e, click(undo));
        assert_eq!(e.session.revision(), 0);
    }
}
