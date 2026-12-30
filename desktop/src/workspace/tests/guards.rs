//! The map list's + and the Brushes act only on their own click, and adding or renaming
//! a map, or closing the window, keeps the name being typed.

use super::*;
use crate::dialogs::{request, After};
use bdrpg::project::Project;
use egui::{Event, Modifiers, PointerButton};

fn workspace(root: &std::path::Path) -> Harness<'static, Editor> {
    let mut h = Harness::builder()
        .with_size(vec2(1366., 768.))
        .with_step_dt(1. / 60.)
        .build_ui_state(
            |ui, editor| {
                let lost = ui.input(|i| i.events.contains(&Event::WindowFocused(false)));
                crate::shortcuts::route(ui.ctx(), editor);
                crate::settle(ui.ctx(), editor, lost);
                show(ui, editor);
                crate::dialogs::show(ui.ctx(), editor, None, false);
            },
            crate::shortcuts::tests::editor(root),
        );
    h.run();
    h
}

fn primary(pos: egui::Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

pub(super) fn click(h: &mut Harness<'_, Editor>, pos: egui::Pos2) {
    h.input_mut().events.extend([
        Event::PointerMoved(pos),
        primary(pos, true),
        primary(pos, false),
    ]);
    h.run();
}

/// One slow frame: a click at `at`, then the pointer moves to `then` before the frame is drawn.
pub(super) fn click_then_move(h: &mut Harness<'_, Editor>, at: egui::Pos2, then: egui::Pos2) {
    h.input_mut().events.extend([
        Event::PointerMoved(at),
        primary(at, true),
        primary(at, false),
        Event::PointerMoved(then),
    ]);
    h.run();
}

/// A point on the Brushes header, which does nothing when clicked.
pub(super) fn header(h: &Harness<'_, Editor>) -> egui::Pos2 {
    h.get_by_label("Brushes").rect().center()
}

fn plus(h: &Harness<'_, Editor>) -> egui::Pos2 {
    h.get_by_role_and_label(Role::Button, "+").rect().center()
}

fn names(h: &Harness<'_, Editor>) -> Vec<String> {
    let maps = h.state().session.project().maps();
    maps.values().map(|map| map.name.clone()).collect()
}

#[test]
fn a_click_elsewhere_in_a_slow_frame_never_adds_a_map() {
    let root = tempfile::tempdir().unwrap();
    let mut h = workspace(root.path());
    let before = names(&h);
    let (at, plus) = (header(&h), plus(&h));
    click_then_move(&mut h, at, plus);
    assert_eq!(names(&h), before);
    assert!(h.state().renaming.is_none());

    click(&mut h, plus);
    assert_eq!(names(&h).len(), before.len() + 1);
    assert!(h.state().renaming.is_some());
}

#[test]
fn a_click_elsewhere_in_a_slow_frame_never_picks_a_brush() {
    let root = tempfile::tempdir().unwrap();
    let mut h = workspace(root.path());
    let tool = h.state().session.tool;
    assert_ne!(tool, Tool::Wall);
    let wall = brush(&h, "Wall").rect().center();
    let at = header(&h);
    click_then_move(&mut h, at, wall);
    assert_eq!(h.state().session.tool, tool);

    click(&mut h, wall);
    assert_eq!(h.state().session.tool, Tool::Wall);
}

fn type_name(h: &mut Harness<'_, Editor>, name: &str) {
    // The new name field starts focused with its text selected.
    h.event(Event::Text(name.into()));
    h.run();
}

#[test]
fn adding_a_map_while_naming_one_keeps_the_typed_name() {
    let root = tempfile::tempdir().unwrap();
    let mut h = workspace(root.path());
    let first = h.state().session.map_id();
    let plus = plus(&h);
    click(&mut h, plus);
    let named = h.state().renaming.as_ref().unwrap().id;
    type_name(&mut h, "Crypt");

    // + is drawn before the list, so it runs before the name field sees it lose focus.
    click(&mut h, plus);
    let maps = h.state().session.project().maps();
    assert_eq!(maps[&named].name, "Crypt");
    let added = h.state().renaming.as_ref().unwrap().id;
    assert!(added != named && added != first);
    assert_eq!(maps[&added].name, "New map");

    // The second name is kept too when the rename finishes normally.
    type_name(&mut h, "Garden");
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.state().renaming.is_none());
    assert_eq!(h.state().session.project().maps()[&added].name, "Garden");
}

/// Right-click a Map List row to open its context menu.
fn open_row_menu(h: &mut Harness<'_, Editor>, label: &str) {
    let row = h.get_by_role_and_label(Role::Button, label).rect().center();
    let secondary = |pressed| Event::PointerButton {
        pos: row,
        button: PointerButton::Secondary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    h.input_mut()
        .events
        .extend([Event::PointerMoved(row), secondary(true), secondary(false)]);
    h.run();
}

#[test]
fn renaming_another_map_from_its_menu_keeps_the_typed_name() {
    let root = tempfile::tempdir().unwrap();
    let mut h = workspace(root.path());
    let first = h.state().session.map_id();
    let first_label = format!(
        "{}  {}",
        first.0,
        h.state().session.project().maps()[&first].name
    );
    let plus = plus(&h);
    click(&mut h, plus);
    let named = h.state().renaming.as_ref().unwrap().id;
    type_name(&mut h, "Crypt");

    // Rename the first map from its context menu while the new one is being named.
    open_row_menu(&mut h, &first_label);
    let rename = h
        .get_by_role_and_label(Role::Button, "Rename")
        .rect()
        .center();
    click(&mut h, rename);
    assert_eq!(h.state().session.project().maps()[&named].name, "Crypt");
    assert_eq!(h.state().renaming.as_ref().map(|r| r.id), Some(first));
}

#[test]
fn a_click_elsewhere_in_a_slow_frame_never_acts_on_the_map_menu() {
    let root = tempfile::tempdir().unwrap();
    let mut h = workspace(root.path());
    let first = h.state().session.map_id();
    let first_label = format!(
        "{}  {}",
        first.0,
        h.state().session.project().maps()[&first].name
    );
    // A second map, so Delete is enabled.
    h.state_mut().session.add_map("Crypt").unwrap();
    h.run();
    for item in ["Add map", "Rename", "Delete\u{2026}"] {
        open_row_menu(&mut h, &first_label);
        let open = h
            .get_by_role_and_label(Role::Button, "Open")
            .rect()
            .center();
        let target = h.get_by_role_and_label(Role::Button, item).rect().center();
        // "Open" is disabled for the open map, so a click on it does nothing.
        click_then_move(&mut h, open, target);
        assert_eq!(names(&h).len(), 2, "{item}: a map was added");
        assert!(h.state().renaming.is_none(), "{item}: renaming started");
        assert!(h.state().dialog.is_none(), "{item}: a prompt opened");
        h.key_press(egui::Key::Escape);
        h.run();
    }
    open_row_menu(&mut h, &first_label);
    let add = h
        .get_by_role_and_label(Role::Button, "Add map")
        .rect()
        .center();
    click(&mut h, add);
    assert_eq!(names(&h).len(), 3);
}

// Exercise the same command dispatch used by the row widgets. None denotes the
// header +, whose deliberate name-finishing behaviour is covered above.
const MAP_LIST_COMMANDS: [(&str, Option<MapMenuAction>); 7] = [
    ("Open", Some(MapMenuAction::Open(MapId(2)))),
    (
        "Compare with this map",
        Some(MapMenuAction::Compare(MapId(2))),
    ),
    (
        "Stop comparing",
        Some(MapMenuAction::StopComparing(MapId(2))),
    ),
    ("Rename", Some(MapMenuAction::Rename(MapId(2)))),
    ("Delete…", Some(MapMenuAction::Delete(MapId(2)))),
    ("Add map", Some(MapMenuAction::Add)),
    ("+", None),
];

fn map_menu_editor(root: &std::path::Path, action: Option<MapMenuAction>) -> Editor {
    let mut editor = crate::shortcuts::tests::editor(root);
    assert_eq!(editor.session.add_map("Court").unwrap(), MapId(2));
    // Leave the first map saved, with a redo revision and a new, unfinished stroke.
    editor.session.begin_stroke((0.5, 0.5));
    assert!(editor.session.finish_stroke().unwrap());
    assert!(editor.session.undo());
    editor.session.save().unwrap();
    if matches!(action, Some(MapMenuAction::StopComparing(_))) {
        super::super::compare::choose(&mut editor, MapId(2));
    }
    editor.session.begin_stroke((4.5, 4.5));
    editor.session.extend_stroke((5.5, 4.5));
    assert_eq!(editor.session.stroke().unwrap().cells(), [(4, 4), (5, 4)]);
    editor
}

fn run_map_list_command(ctx: &egui::Context, editor: &mut Editor, action: Option<MapMenuAction>) {
    if let Some(action) = action {
        action.apply(ctx, editor);
    } else {
        add_map_from_header(ctx, editor);
    }
}

fn reference(editor: &Editor) -> Option<MapId> {
    super::super::compare::reference(editor)
}

#[track_caller]
fn no_paint_landed(editor: &Editor) {
    let first = &editor.session.project().maps()[&MapId(1)];
    assert!(first.dungeon().floors().is_empty());
    assert_eq!(editor.session.map_revision(MapId(1)), 0);
    assert!(!first.can_undo());
    assert!(first.can_redo());
}

#[track_caller]
fn accepted_map_list_command(editor: &Editor, action: Option<MapMenuAction>) {
    assert!(editor.session.stroke().is_none(), "{action:?}");
    no_paint_landed(editor);
    let maps = editor.session.project().maps();
    assert_eq!(maps[&MapId(1)].name, "Map 1");
    assert_eq!(maps[&MapId(2)].name, "Court");
    let added = matches!(action, None | Some(MapMenuAction::Add));
    assert_eq!(maps.len(), if added { 3 } else { 2 });
    assert_eq!(editor.session.unsaved(), added);
    assert_eq!(
        editor.session.map_id(),
        match action {
            Some(MapMenuAction::Open(id)) => id,
            Some(MapMenuAction::Add) | None => MapId(3),
            _ => MapId(1),
        }
    );
    assert_eq!(
        reference(editor),
        match action {
            Some(MapMenuAction::Compare(id)) => Some(id),
            _ => None,
        }
    );
    assert_eq!(
        editor.renaming.as_ref().map(|rename| rename.id),
        match action {
            Some(MapMenuAction::Rename(id)) => Some(id),
            Some(MapMenuAction::Add) | None => Some(MapId(3)),
            _ => None,
        }
    );
    if let Some(MapMenuAction::Delete(id)) = action {
        assert!(matches!(editor.dialog, Some(Dialog::Delete(target)) if target == id));
    } else {
        assert!(editor.dialog.is_none());
    }
}

#[test]
fn map_list_commands_cancel_stroke_and_block_the_pass() {
    for (_, action) in MAP_LIST_COMMANDS {
        let root = tempfile::tempdir().unwrap();
        let mut editor = map_menu_editor(root.path(), action);
        let ctx = egui::Context::default();
        run_map_list_command(&ctx, &mut editor, action);
        accepted_map_list_command(&editor, action);
        assert_eq!(
            editor.canvas.blocked_map_press_pass,
            Some(ctx.cumulative_pass_nr()),
            "{action:?}"
        );
        // A later release cannot commit the discarded stroke.
        assert!(!editor.session.finish_stroke().unwrap());
        no_paint_landed(&editor);
    }
}

#[test]
fn map_list_commands_respect_other_input_owners_without_touching_the_stroke() {
    for owner in [
        "focus",
        "dialog",
        "rename",
        "palette",
        "blocked pass",
        "outliner",
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut editor = map_menu_editor(root.path(), None);
        let ctx = egui::Context::default();
        match owner {
            "focus" => editor.was_focused = false,
            "dialog" => editor.ask(Dialog::Delete(MapId(1))),
            "rename" => {
                editor.renaming = Some(Rename {
                    id: MapId(1),
                    text: "Unfinished name".into(),
                    started: true,
                });
            }
            "palette" => editor.canvas.request_palette(),
            "blocked pass" => {
                editor.canvas.blocked_map_press_pass = Some(ctx.cumulative_pass_nr());
            }
            "outliner" => editor.inventory = Some(Inventory::default()),
            _ => unreachable!(),
        }
        let prior_prompt = editor.prompt;
        let prior_pass = editor.canvas.blocked_map_press_pass;
        for (_, action) in MAP_LIST_COMMANDS {
            // The header + explicitly finishes a typed name; the row menu must not.
            if action.is_none() && owner == "rename" {
                continue;
            }
            // Each command would be available but for the owning input above.
            if matches!(action, Some(MapMenuAction::StopComparing(_))) {
                super::super::compare::choose(&mut editor, MapId(2));
            } else {
                super::super::compare::stop(&mut editor);
            }
            let prior_reference = reference(&editor);
            run_map_list_command(&ctx, &mut editor, action);

            assert_eq!(editor.session.map_id(), MapId(1), "{owner}: {action:?}");
            assert_eq!(editor.selected, MapId(1));
            assert_eq!(editor.session.project().maps().len(), 2);
            assert_eq!(editor.session.project().maps()[&MapId(1)].name, "Map 1");
            assert_eq!(editor.session.project().maps()[&MapId(2)].name, "Court");
            assert!(!editor.session.unsaved());
            assert_eq!(reference(&editor), prior_reference);
            assert_eq!(editor.prompt, prior_prompt);
            assert_eq!(
                editor
                    .renaming
                    .as_ref()
                    .map(|r| (r.id, r.text.as_str(), r.started)),
                (owner == "rename").then_some((MapId(1), "Unfinished name", true))
            );
            if owner == "dialog" {
                assert!(matches!(editor.dialog, Some(Dialog::Delete(MapId(1)))));
            } else {
                assert!(editor.dialog.is_none());
            }
            assert_eq!(editor.was_focused, owner != "focus");
            assert_eq!(editor.inventory.is_some(), owner == "outliner");
            assert_eq!(editor.canvas.palette_open(), owner == "palette");
            assert_eq!(editor.canvas.blocked_map_press_pass, prior_pass);
            assert_eq!(
                editor
                    .session
                    .stroke()
                    .expect("refusal kept the stroke")
                    .cells(),
                [(4, 4), (5, 4)],
                "{owner}: {action:?}"
            );
            no_paint_landed(&editor);
        }
    }
}

#[test]
fn unavailable_map_menu_commands_do_not_claim_input() {
    for action in [
        MapMenuAction::Open(MapId(1)),
        MapMenuAction::Open(MapId(99)),
        MapMenuAction::Compare(MapId(1)),
        MapMenuAction::Compare(MapId(99)),
        MapMenuAction::StopComparing(MapId(99)),
        MapMenuAction::Rename(MapId(99)),
        MapMenuAction::Delete(MapId(99)),
        MapMenuAction::Delete(MapId(1)),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut editor = map_menu_editor(root.path(), None);
        if matches!(action, MapMenuAction::Delete(MapId(1))) {
            // The last map cannot be deleted.
            assert!(editor.session.delete_map(MapId(2)));
            editor.session.save().unwrap();
        }
        action.apply(&egui::Context::default(), &mut editor);
        assert_eq!(editor.session.map_id(), MapId(1));
        assert!(editor.renaming.is_none() && editor.dialog.is_none());
        assert!(reference(&editor).is_none());
        assert!(editor.canvas.blocked_map_press_pass.is_none(), "{action:?}");
        assert!(editor.session.stroke().is_some(), "{action:?}");
        assert!(!editor.session.unsaved());
        no_paint_landed(&editor);
    }
}

#[test]
fn map_list_widgets_use_guarded_commands() {
    for (label, action) in MAP_LIST_COMMANDS {
        for allowed in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut h = Harness::builder()
                .with_size(vec2(420., 360.))
                .build_ui_state(
                    |ui, editor| {
                        let mut collapse = false;
                        project_panel(ui, editor, &mut collapse);
                    },
                    map_menu_editor(root.path(), action),
                );
            // Draw the actual Project panel and menu while keeping the stroke
            // observable, without unrelated canvas release or focus-loss handlers.
            h.run();
            if action.is_some() {
                open_row_menu(&mut h, "2  Court");
            }
            let before = reference(h.state());
            h.state_mut().was_focused = allowed;
            let at = h.get_by_role_and_label(Role::Button, label).rect().center();
            click(&mut h, at);
            if allowed {
                accepted_map_list_command(h.state(), action);
            } else {
                let editor = h.state();
                assert_eq!(editor.session.map_id(), MapId(1), "{label}");
                assert_eq!(names(&h).len(), 2, "{label}");
                assert_eq!(reference(editor), before, "{label}");
                assert!(
                    editor.dialog.is_none() && editor.renaming.is_none(),
                    "{label}"
                );
                assert!(editor.session.stroke().is_some(), "{label}");
                assert!(editor.canvas.blocked_map_press_pass.is_none(), "{label}");
                assert!(!editor.session.unsaved(), "{label}");
                no_paint_landed(editor);
            }
        }
    }
}

/// Starts renaming the first map. Its field has the focus and its name is selected.
fn start_renaming(h: &mut Harness<'_, Editor>) {
    let first = h.state().session.map_id();
    open_row_menu(h, &format!("{}  {}", first.0, names(h)[0]));
    let rename = h.get_by_role_and_label(Role::Button, "Rename").rect();
    click(h, rename.center());
}

/// Renames the first map to `name`, up to the point where the field still has the focus.
fn start_naming(h: &mut Harness<'_, Editor>, name: &str) {
    start_renaming(h);
    type_name(h, name);
    assert_eq!(h.state().renaming.as_ref().unwrap().text, name);
    assert!(!h.state().session.unsaved());
}

/// One update of the system that guards the window's close button, with a new close or without.
/// Returns whether it asked for another frame.
fn guard(h: &mut Harness<'_, Editor>, close: bool) -> bool {
    use bevy::{ecs::message::Messages, window::RequestRedraw};
    let elsewhere = tempfile::tempdir().unwrap();
    let stand_in = crate::shortcuts::tests::editor(elsewhere.path());
    let mut app = crate::close_tests::app(std::mem::replace(h.state_mut(), stand_in));
    if close {
        crate::close_tests::close(&mut app);
    } else {
        app.update();
    }
    *h.state_mut() = app.world_mut().remove_resource::<Editor>().unwrap();
    !app.world().resource::<Messages<RequestRedraw>>().is_empty()
}

/// The window's close button in the same frame as `input`. The app's guard runs before the editor
/// reads that frame's input, and once more in the next frame.
fn close_after(h: &mut Harness<'_, Editor>, input: &[Event]) {
    guard(h, true);
    h.input_mut().events.extend_from_slice(input);
    h.step();
    guard(h, false);
}

fn close(h: &mut Harness<'_, Editor>) {
    close_after(h, &[]);
}

fn asks_about<'a>(h: &'a Harness<'_, Editor>) -> Option<&'a After> {
    match &h.state().dialog {
        Some(Dialog::Unsaved(after)) => Some(after),
        _ => None,
    }
}

#[test]
fn closing_the_window_while_naming_a_map_asks_about_the_typed_name() {
    for answer in ["Save", "Discard", "Cancel"] {
        let root = tempfile::tempdir().unwrap();
        let mut h = workspace(root.path());
        start_naming(&mut h, "Garden");
        close(&mut h);
        assert!(!h.state().quit, "{answer}: quit without a question");
        assert!(matches!(asks_about(&h), Some(After::Quit)), "{answer}");
        h.run();
        let button = h.get_by_role_and_label(Role::Button, answer).rect();
        click(&mut h, button.center());

        let editor = h.state();
        assert!(editor.dialog.is_none() && editor.renaming.is_none());
        assert_eq!(names(&h), ["Garden"], "{answer}");
        assert_eq!(editor.quit, answer != "Cancel");
        assert_eq!(editor.session.unsaved(), answer != "Save");
        let file = Project::open(editor.session.directory()).unwrap();
        let saved: Vec<_> = file.maps().values().map(|map| map.name.clone()).collect();
        let kept = if answer == "Save" { "Garden" } else { "Map 1" };
        assert_eq!(saved, [kept], "{answer}");
    }
}

#[test]
fn closing_the_window_with_no_new_name_typed_quits_at_once() {
    for (typed, escape) in [("  ", false), ("Map 1", false), ("Garden", true)] {
        let root = tempfile::tempdir().unwrap();
        let mut h = workspace(root.path());
        start_naming(&mut h, typed);
        if escape {
            h.key_press(egui::Key::Escape);
            h.run();
        }
        close(&mut h);
        assert!(h.state().quit && h.state().dialog.is_none(), "{typed:?}");
        assert_eq!(names(&h), ["Map 1"]);
        let refused =
            h.state().message.as_deref() == Some("A map needs a name, so it kept its old one");
        assert_eq!(refused, typed == "  ", "{typed:?}");
    }
}

/// A paste brings a whole name in one event, and a last letter often shares a frame with the close.
#[test]
fn closing_the_window_in_the_same_frame_as_the_last_keys_keeps_them() {
    let text = |text: &str| Event::Text(text.into());
    let escape = Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    for (typed, last, name) in [
        ("", vec![text("Garden")], "Garden"),
        ("", vec![Event::Paste("Garden".into())], "Garden"),
        ("Gard", vec![text("e"), text("n")], "Garden"),
        ("Gard", vec![text("e"), escape], "Map 1"),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut h = workspace(root.path());
        if typed.is_empty() {
            start_renaming(&mut h);
        } else {
            start_naming(&mut h, typed);
        }
        close_after(&mut h, &last);
        assert_eq!(names(&h), [name], "{typed:?} {last:?}");
        let asks = matches!(asks_about(&h), Some(After::Quit));
        assert_eq!(asks, name == "Garden", "{typed:?} {last:?}");
        assert_eq!(h.state().quit, !asks, "{typed:?} {last:?}");
    }
}

/// With the panel hidden, the name field is never drawn, so nothing else would end the wait.
#[test]
fn closing_the_window_waits_one_frame_for_the_name_and_asks_once() {
    let root = tempfile::tempdir().unwrap();
    let mut h = workspace(root.path());
    start_naming(&mut h, "Garden");
    h.state_mut().left_open = false;
    assert!(guard(&mut h, true), "the next frame comes without input");
    assert!(!h.state().quit && h.state().dialog.is_none());
    h.step();
    assert!(h.state().renaming.is_some());

    // A second close doesn't start the wait again, and doesn't ask again after Cancel.
    guard(&mut h, true);
    assert!(matches!(asks_about(&h), Some(After::Quit)));
    assert_eq!(names(&h), ["Garden"]);
    h.state_mut().dialog = None;
    guard(&mut h, false);
    assert!(!h.state().quit && h.state().dialog.is_none());
}

/// Every Quit, New and Open goes through the same request, so none of them drops the name.
#[test]
fn opening_another_project_while_naming_a_map_asks_about_the_typed_name() {
    for after in [After::New as fn(_) -> _, After::Open] {
        let root = tempfile::tempdir().unwrap();
        let mut h = workspace(root.path());
        let here = h.state().session.directory().to_path_buf();
        start_naming(&mut h, "Garden");
        let after = after(root.path().join("other"));
        let kind = std::mem::discriminant(&after);
        request(h.state_mut(), after);
        assert_eq!(asks_about(&h).map(std::mem::discriminant), Some(kind));
        assert_eq!(h.state().session.directory(), here);
        assert_eq!(names(&h), ["Garden"]);
    }
}
