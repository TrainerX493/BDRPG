//! The map list's + and the Brushes act only on their own click, and adding or renaming
//! a map keeps the name being typed.

use super::*;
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
                crate::dialogs::show(ui.ctx(), editor, None);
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
