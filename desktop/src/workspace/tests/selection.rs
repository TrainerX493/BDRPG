//! Selection, copy, cut, delete and paste through the real workspace and shortcuts.

use super::*;
use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Side};
use egui::{Event, Modifiers, PointerButton};

/// "Hall" has floors at x 0..3, z 0..2 with a wall on the east side of (2, 0).
/// "Yard" is empty.
fn workspace(root: &std::path::Path) -> (Harness<'static, Editor>, MapId, MapId) {
    workspace_with(root, &[])
}

/// The same, with more edits in "Hall".
fn workspace_with(
    root: &std::path::Path,
    more: &[Edit],
) -> (Harness<'static, Editor>, MapId, MapId) {
    let cells: Vec<_> = (0..2)
        .flat_map(|z| (0..3).map(move |x| Cell::new(x, z, 0)))
        .collect();
    let mut edits: Vec<_> = (1..)
        .zip(&cells)
        .map(|(id, &cell)| Edit::Paint(NodeId(id), cell))
        .collect();
    let wall = Boundary {
        id: BoundaryId(1),
        kind: BoundaryKind::Wall,
    };
    edits.push(Edit::SetBoundary(NodeId(3), Side::East, wall));
    edits.extend_from_slice(more);
    let mut project = Project::default();
    let hall = project
        .add_map("Hall".into(), Dungeon::default().edited(&edits).unwrap())
        .unwrap();
    let yard = project.add_map("Yard".into(), Dungeon::default()).unwrap();
    let dir = root.join("project");
    std::fs::create_dir(&dir).unwrap();
    project.save(&dir).unwrap();
    let session = Session::open(&dir, None).unwrap();
    let keymap = crate::shortcuts::Keymap::from_path(
        Ok(root.join("config/bdrpg/shortcuts.conf")),
        session.directory(),
    );
    let mut editor = Editor::new(session, keymap, None, None);
    editor
        .canvas
        .set_view(crate::canvas::View::new(vec2(4.0, 1.0), 40.0));
    let mut h = Harness::builder()
        .with_size(vec2(1366., 768.))
        .build_ui_state(
            |ui, editor| {
                // The same order as the native frame: shortcuts, then interruptions, then UI.
                let lost = ui.input(|i| i.events.contains(&Event::WindowFocused(false)));
                crate::shortcuts::route(ui.ctx(), editor);
                crate::settle(ui.ctx(), editor, lost);
                show(ui, editor);
                crate::dialogs::show(ui.ctx(), editor, None, false);
            },
            editor,
        );
    h.run();
    assert_eq!(h.state().session.map_id(), hall);
    (h, hall, yard)
}

fn key(h: &mut Harness<'_, Editor>, modifiers: Modifiers, key: egui::Key) {
    for pressed in [true, false] {
        h.input_mut().events.push(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        });
    }
    h.run();
}

fn button(h: &mut Harness<'_, Editor>, pos: egui::Pos2, button: PointerButton, pressed: bool) {
    h.input_mut().events.extend([
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        },
    ]);
    h.run();
}

fn click(h: &mut Harness<'_, Editor>, pos: egui::Pos2, which: PointerButton) {
    button(h, pos, which, true);
    button(h, pos, which, false);
}

fn drag(h: &mut Harness<'_, Editor>, from: egui::Pos2, to: egui::Pos2) {
    button(h, from, PointerButton::Primary, true);
    h.input_mut().events.push(Event::PointerMoved(to));
    h.run();
    button(h, to, PointerButton::Primary, false);
}

fn floors(h: &Harness<'_, Editor>) -> usize {
    h.state().session.map().dungeon().floors().len()
}

fn selected(h: &Harness<'_, Editor>) -> Option<editor_model::Contents> {
    let editor = h.state();
    let selection = editor.canvas.selecting.selection(editor.session.map_id())?;
    Some(editor.session.selected(&selection))
}

/// Selects the whole hall with the Select brush and copies it.
fn select_hall(h: &mut Harness<'_, Editor>) {
    key(h, Modifiers::COMMAND, egui::Key::M);
    assert_eq!(h.state().session.tool, Tool::Select);
    let (from, to) = (tile_center(h, 0, 0), tile_center(h, 2, 1));
    drag(h, from, to);
}

#[test]
fn a_selection_drag_never_paints_and_escape_drops_only_the_drag() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) = workspace(root.path());
    let revision = h.state().session.revision();
    select_hall(&mut h);
    let contents = selected(&h).expect("a selection");
    assert_eq!((contents.floors.len(), contents.boundaries.len()), (6, 1));
    assert_eq!(h.state().session.revision(), revision);
    assert!(!h.state().session.can_undo() && !h.state().session.unsaved());

    // A second drag cancelled with Escape keeps the first selection and edits nothing.
    let start = tile_center(&h, 5, 3);
    button(&mut h, start, PointerButton::Primary, true);
    let end = tile_center(&h, 7, 4);
    h.input_mut().events.push(Event::PointerMoved(end));
    h.run();
    assert!(h.state().canvas.selecting.marquee_active());
    key(&mut h, Modifiers::NONE, egui::Key::Escape);
    assert!(!h.state().canvas.selecting.marquee_active());
    button(&mut h, start, PointerButton::Primary, false);
    assert_eq!(selected(&h).unwrap().floors.len(), 6);
    assert_eq!(h.state().session.revision(), revision);

    // An empty drag says so and clears the selection without editing.
    let (a, b) = (tile_center(&h, 5, 3), tile_center(&h, 7, 4));
    drag(&mut h, a, b);
    assert!(selected(&h).is_none());
    assert_eq!(h.state().session.revision(), revision);
}

#[test]
fn copying_and_cutting_say_which_portals_came_along() {
    let root = tempfile::tempdir().unwrap();
    let portal = |id, from, to| {
        Edit::AddTransition(Transition {
            id: TransitionId(id),
            from: NodeId(from),
            to: NodeId(to),
            kind: TransitionKind::Portal,
        })
    };
    // One portal inside the hall, and one out to a floor beyond it.
    let more = [
        Edit::Paint(NodeId(7), Cell::new(7, 0, 0)),
        portal(1, 6, 1),
        portal(2, 1, 7),
    ];
    let (mut h, _, _) = workspace_with(root.path(), &more);
    select_hall(&mut h);
    key(&mut h, Modifiers::COMMAND, egui::Key::C);
    assert_eq!(
        h.state().message.as_deref(),
        Some("Copied 6 floors and 1 side, plus 1 portal. Left out 1 portal")
    );
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    let spot = tile_center(&h, 4, 4);
    click(&mut h, spot, PointerButton::Primary);
    assert_eq!(floors(&h), 13);
    assert_eq!(h.state().session.map().dungeon().transitions().len(), 3);
    key(&mut h, Modifiers::NONE, egui::Key::Escape);

    // Cutting asks first about the portal it would lose, not the one that comes along.
    select_hall(&mut h);
    key(&mut h, Modifiers::COMMAND, egui::Key::X);
    assert!(h
        .query_by_label("Cutting the selection also removes 1 portal. Undo brings it all back.")
        .is_some());
    // The Inspector has its own Cut button, so press the one under the dialog's heading.
    let heading = h
        .get_by_label("Cut more than the selection?")
        .rect()
        .center();
    let accept = h
        .get_all_by_role_and_label(Role::Button, "Cut")
        .min_by_key(|b| (b.rect().center() - heading).length() as i64)
        .unwrap()
        .rect()
        .center();
    click(&mut h, accept, PointerButton::Primary);
    assert_eq!(
        h.state().message.as_deref(),
        Some("Cut 6 floors and 1 side, plus 1 portal. The copy left out 1 portal")
    );
    assert_eq!(h.state().session.map().dungeon().transitions().len(), 1);
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    let spot = tile_center(&h, 2, 1);
    click(&mut h, spot, PointerButton::Primary);
    assert_eq!(floors(&h), 13);
    assert_eq!(h.state().session.map().dungeon().transitions().len(), 2);
}

#[test]
fn cutting_a_room_with_its_own_portal_needs_no_question_but_deleting_it_does() {
    let root = tempfile::tempdir().unwrap();
    let inside = Edit::AddTransition(Transition {
        id: TransitionId(1),
        from: NodeId(6),
        to: NodeId(1),
        kind: TransitionKind::Portal,
    });
    let (mut h, _, _) = workspace_with(root.path(), &[inside]);
    select_hall(&mut h);
    key(&mut h, Modifiers::NONE, egui::Key::Delete);
    assert!(h
        .query_by_label("Deleting the selection also removes 1 portal. Undo brings it all back.")
        .is_some());
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run();
    assert_eq!(floors(&h), 6);

    key(&mut h, Modifiers::COMMAND, egui::Key::X);
    assert!(h.state().dialog.is_none());
    assert_eq!(
        h.state().message.as_deref(),
        Some("Cut 6 floors and 1 side, plus 1 portal")
    );
    assert_eq!(floors(&h), 0);
    assert!(h.state().session.map().dungeon().transitions().is_empty());
}

#[test]
fn right_click_turns_the_copy_only_while_pasting_and_each_click_is_one_step() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) = workspace(root.path());
    select_hall(&mut h);
    key(&mut h, Modifiers::COMMAND, egui::Key::C);
    assert!(h.state().session.clipboard().is_some());
    let revision = h.state().session.revision();
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    assert!(h.state().canvas.selecting.pasting());

    let spot = tile_center(&h, 6, 0);
    click(&mut h, spot, PointerButton::Secondary);
    assert_eq!(h.state().session.orientation().turns, 1);
    assert!(!h.state().canvas.palette_open());
    assert_eq!(h.state().session.revision(), revision);
    key(&mut h, Modifiers::NONE, egui::Key::H);
    assert!(h.state().session.orientation().mirrored);
    assert_eq!(h.state().session.revision(), revision);
    // While pasting, the readout beside the copy shows it, not the status line.
    assert!(!h
        .state()
        .message
        .as_deref()
        .is_some_and(|m| m.starts_with("Mirrored")));

    click(&mut h, spot, PointerButton::Primary);
    assert_eq!(h.state().session.revision(), revision + 1);
    assert_eq!(floors(&h), 12);
    assert!(h.state().canvas.selecting.pasting(), "pasting stays on");

    // The same spot is taken now, so the second click is refused and changes nothing.
    click(&mut h, spot, PointerButton::Primary);
    assert_eq!(h.state().session.revision(), revision + 1);
    assert!(h
        .state()
        .message
        .as_deref()
        .is_some_and(|m| m.starts_with("Can't paste there")));

    let other = tile_center(&h, 10, 0);
    click(&mut h, other, PointerButton::Primary);
    assert_eq!(h.state().session.revision(), revision + 2);
    assert_eq!(floors(&h), 18);
    key(&mut h, Modifiers::COMMAND, egui::Key::Z);
    assert_eq!(floors(&h), 12, "one undo takes back one paste");

    key(&mut h, Modifiers::NONE, egui::Key::Escape);
    assert!(!h.state().canvas.selecting.pasting());
    let orientation = h.state().session.orientation();
    click(&mut h, spot, PointerButton::Secondary);
    assert!(
        h.state().canvas.palette_open(),
        "right-click opens the palette again"
    );
    assert_eq!(h.state().session.orientation(), orientation);
    // Outside paste mode, R still turns the copy, and says so, since nothing else shows it.
    key(&mut h, Modifiers::NONE, egui::Key::Escape);
    assert!(!h.state().canvas.palette_open());
    key(&mut h, Modifiers::NONE, egui::Key::R);
    let now = h.state().session.orientation();
    assert_eq!(now.turns, (orientation.turns + 1) % 4);
    assert_eq!(
        h.state().message.as_deref(),
        Some(
            format!(
                "Turned the copy. The next paste lands at {}° mirrored",
                now.degrees()
            )
            .as_str()
        )
    );
}

#[test]
fn focus_loss_a_dialog_a_brush_or_a_map_switch_cannot_place_a_held_paste() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, yard) = workspace(root.path());
    select_hall(&mut h);
    key(&mut h, Modifiers::COMMAND, egui::Key::C);
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    let revision = h.state().session.revision();
    let spot = tile_center(&h, 6, 0);

    button(&mut h, spot, PointerButton::Primary, true);
    assert!(h.state().canvas.selecting.paste_pressed());
    h.input_mut().events.push(Event::WindowFocused(false));
    h.run();
    h.input_mut().events.push(Event::WindowFocused(true));
    h.run();
    button(&mut h, spot, PointerButton::Primary, false);
    assert_eq!(h.state().session.revision(), revision, "focus loss");

    button(&mut h, spot, PointerButton::Primary, true);
    let keys = h.state().keymap.edit();
    h.state_mut().dialog = Some(Dialog::Shortcuts(keys));
    h.run();
    h.state_mut().dialog = None;
    // Let the dialog's layer go first, so the release really lands on the map.
    h.run();
    button(&mut h, spot, PointerButton::Primary, false);
    assert_eq!(h.state().session.revision(), revision, "dialog");

    button(&mut h, spot, PointerButton::Primary, true);
    key(&mut h, Modifiers::COMMAND, egui::Key::W);
    assert!(!h.state().canvas.selecting.pasting());
    button(&mut h, spot, PointerButton::Primary, false);
    assert_eq!(h.state().session.revision(), revision, "brush change");
    assert_eq!(h.state().session.tool, Tool::Wall);

    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    button(&mut h, spot, PointerButton::Primary, true);
    h.state_mut().open_from_list(yard);
    h.run();
    assert_eq!(h.state().session.map_id(), yard);
    button(&mut h, spot, PointerButton::Primary, false);
    assert_eq!(floors(&h), 0, "map switch");

    // The copy and paste mode carry over, so a fresh click pastes into the other map.
    assert!(h.state().canvas.selecting.pasting());
    click(&mut h, spot, PointerButton::Primary);
    assert_eq!(floors(&h), 6);
    assert_eq!(
        h.state().session.map().dungeon().boundaries().len(),
        1,
        "the wall came along"
    );
}

#[test]
fn text_fields_keep_copy_and_paste_and_a_dismissed_palette_selects_nothing() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) = workspace(root.path());
    select_hall(&mut h);
    begin_elevation_input(&mut h, "1");
    h.run();
    key(&mut h, Modifiers::COMMAND, egui::Key::C);
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    key(&mut h, Modifiers::NONE, egui::Key::Delete);
    assert!(h.state().session.clipboard().is_none());
    assert!(!h.state().canvas.selecting.pasting());
    assert_eq!(floors(&h), 6);
    key(&mut h, Modifiers::NONE, egui::Key::Escape);

    // Dismissing the palette with a click on the map neither starts nor replaces a selection.
    let before = h
        .state()
        .canvas
        .selecting
        .selection(h.state().session.map_id());
    key(&mut h, Modifiers::NONE, egui::Key::P);
    assert!(h.state().canvas.palette_open());
    let away = tile_center(&h, 9, 4);
    click(&mut h, away, PointerButton::Primary);
    assert!(!h.state().canvas.palette_open());
    assert!(!h.state().canvas.selecting.marquee_active());
    assert_eq!(
        h.state()
            .canvas
            .selecting
            .selection(h.state().session.map_id()),
        before
    );
}

#[test]
fn deleting_floors_without_their_wall_asks_first_and_cancel_changes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) = workspace(root.path());
    h.state_mut().canvas.selecting.filter.boundaries = false;
    select_hall(&mut h);
    assert_eq!(selected(&h).unwrap().boundaries.len(), 0);
    let revision = h.state().session.revision();

    key(&mut h, Modifiers::NONE, egui::Key::Delete);
    assert!(matches!(
        h.state().dialog,
        Some(Dialog::RemoveSelection { cut: false, .. })
    ));
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run();
    assert!(h.state().dialog.is_none());
    assert_eq!(h.state().session.revision(), revision);
    assert_eq!(floors(&h), 6);

    key(&mut h, Modifiers::NONE, egui::Key::Delete);
    // The Inspector has its own Delete button, so press the one under the dialog's heading.
    let heading = h
        .get_by_label("Delete more than the selection?")
        .rect()
        .center();
    let accept = h
        .get_all_by_role_and_label(Role::Button, "Delete")
        .min_by_key(|b| (b.rect().center() - heading).length() as i64)
        .unwrap()
        .rect()
        .center();
    click(&mut h, accept, PointerButton::Primary);
    assert_eq!(floors(&h), 0);
    assert!(h.state().session.map().dungeon().boundaries().is_empty());
    assert_eq!(h.state().session.revision(), revision + 1);
    key(&mut h, Modifiers::COMMAND, egui::Key::Z);
    assert_eq!(floors(&h), 6);
    assert_eq!(h.state().session.map().dungeon().boundaries().len(), 1);
}

#[test]
fn no_escape_and_a_click_outside_a_removal_question_keep_every_map_and_redo() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, hall, yard) = workspace(root.path());
    // Each map with something for Undo, and something for Redo.
    for (map, at) in [(yard, 0), (hall, 6)] {
        let session = &mut h.state_mut().session;
        assert!(session.open_map(map));
        session.tool = Tool::Floor;
        for x in at..at + 3 {
            session.begin_stroke((x as f32 + 0.5, 0.5));
            assert!(session.finish_stroke().unwrap());
        }
        assert!(session.undo());
    }
    h.state_mut().canvas.selecting.filter.boundaries = false;
    select_hall(&mut h);
    let maps = |h: &Harness<'_, Editor>| {
        let maps = h.state().session.project().maps();
        let maps = maps.iter().map(|(&id, map)| {
            let history = (map.can_undo(), map.can_redo());
            (id, map.dungeon().clone(), history)
        });
        maps.collect::<Vec<_>>()
    };
    let (before, revision) = (maps(&h), h.state().session.revision());
    assert!(before.iter().all(|map| map.2 == (true, true)));

    // The question comes with Delete and with Cut.
    for (asks, modifiers, pressed) in [
        ("Delete", Modifiers::NONE, egui::Key::Delete),
        ("Cut", Modifiers::COMMAND, egui::Key::X),
    ] {
        for answer in ["No", "Escape", "a click outside"] {
            key(&mut h, modifiers, pressed);
            assert!(matches!(
                h.state().dialog,
                Some(Dialog::RemoveSelection { .. })
            ));
            assert!(h
                .query_by_label(&format!("{asks} more than the selection?"))
                .is_some());
            match answer {
                "No" => {
                    h.get_by_role_and_label(Role::Button, "Cancel").click();
                    h.run();
                }
                "Escape" => key(&mut h, Modifiers::NONE, egui::Key::Escape),
                _ => {
                    // On an empty tile below the question. There a click on the map would clear
                    // the selection.
                    let at = tile_center(&h, 9, 7);
                    click(&mut h, at, PointerButton::Primary);
                }
            }
            assert!(h.state().dialog.is_none(), "{asks}, {answer}");
            assert!(maps(&h) == before, "{asks}, {answer}");
            assert_eq!(h.state().session.revision(), revision);
            assert!(h.state().session.clipboard().is_none());
            assert!(selected(&h).is_some_and(|contents| !contents.is_empty()));
        }
    }
    // What Redo had is really there.
    key(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, egui::Key::Z);
    assert_eq!(floors(&h), 9);
    assert!(!h.state().session.can_redo());
}

#[test]
fn deleting_a_wall_that_a_kept_floor_shares_asks_first() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) = workspace(root.path());
    // A floor east of the walled tile shares its wall.
    {
        let s = &mut h.state_mut().session;
        s.tool = Tool::Floor;
        s.begin_stroke((3.5, 0.5));
        assert!(s.finish_stroke().unwrap());
    }
    h.run();
    let revision = h.state().session.revision();
    key(&mut h, Modifiers::COMMAND, egui::Key::M);
    let (from, to) = (tile_center(&h, 2, 0), tile_center(&h, 2, 1));
    drag(&mut h, from, to);
    let contents = selected(&h).unwrap();
    assert_eq!((contents.floors.len(), contents.boundaries.len()), (2, 1));

    key(&mut h, Modifiers::NONE, egui::Key::Delete);
    assert!(matches!(
        h.state().dialog,
        Some(Dialog::RemoveSelection { cut: false, .. })
    ));
    assert!(h
        .query_by_label(
            "Deleting the selection removes 1 wall, door or opening of a floor you keep. \
             Undo brings it all back."
        )
        .is_some());
    // The side is the selection itself, so nothing is "also" removed.
    assert!(h
        .query_by_label("Delete part of a floor you keep?")
        .is_some());
    assert!(h.query_by_label_contains("also").is_none());
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run();
    assert_eq!(h.state().session.revision(), revision);
    assert_eq!(h.state().session.map().dungeon().boundaries().len(), 1);
}

#[test]
fn a_paste_that_adds_nothing_says_so_and_changes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) = workspace(root.path());
    h.state_mut().canvas.selecting.filter.floors = false;
    select_hall(&mut h);
    key(&mut h, Modifiers::COMMAND, egui::Key::C);
    let copy = h.state().session.clipboard().unwrap().clone();
    assert_eq!((copy.floors().len(), copy.boundaries().len()), (0, 1));
    let revision = h.state().session.revision();
    // The wall's own spot: the east side of (2, 0).
    let editor = h.state_mut();
    let message = crate::selection::place(
        &mut editor.session,
        &mut editor.canvas.selecting,
        (3.0, 0.5),
    );
    assert_eq!(
        message.as_deref(),
        Some("Nothing to add there: everything in the copy is already in place")
    );
    assert_eq!(h.state().session.revision(), revision);
    assert_eq!(h.state().session.map().dungeon().boundaries().len(), 1);
}

#[test]
fn a_right_click_while_a_paste_is_held_does_not_turn_it() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) = workspace(root.path());
    select_hall(&mut h);
    key(&mut h, Modifiers::COMMAND, egui::Key::C);
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    let revision = h.state().session.revision();
    let before = h.state().session.orientation();
    let spot = tile_center(&h, 6, 0);
    button(&mut h, spot, PointerButton::Primary, true);
    click(&mut h, spot, PointerButton::Secondary);
    // The held placement is the one shown at the press.
    assert_eq!(h.state().session.orientation(), before);
    button(&mut h, spot, PointerButton::Primary, false);
    assert_eq!(h.state().session.revision(), revision + 1);
    assert_eq!(floors(&h), 12);
    assert_eq!(h.state().session.orientation(), before);
}

#[test]
fn deleting_a_kept_floors_wall_on_the_selections_edge_asks_first() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) = workspace(root.path());
    let revision = h.state().session.revision();
    // (3, 0) is empty; its west side is the wall of the hall's floor at (2, 0).
    key(&mut h, Modifiers::COMMAND, egui::Key::M);
    let at = tile_center(&h, 3, 0);
    drag(&mut h, at, at);
    assert_eq!(
        selected(&h).map(|c| (c.floors.len(), c.boundaries.len())),
        Some((0, 1))
    );
    key(&mut h, Modifiers::NONE, egui::Key::Delete);
    assert!(matches!(
        h.state().dialog,
        Some(Dialog::RemoveSelection { cut: false, .. })
    ));
    assert!(h
        .query_by_label(
            "Deleting the selection removes 1 wall, door or opening of a floor you keep. \
             Undo brings it all back."
        )
        .is_some());
    // The side is the selection itself, so nothing is "also" removed.
    assert!(h
        .query_by_label("Delete part of a floor you keep?")
        .is_some());
    assert!(h.query_by_label_contains("also").is_none());
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run();
    assert_eq!(h.state().session.revision(), revision);
    assert_eq!(h.state().session.map().dungeon().boundaries().len(), 1);
}

#[test]
fn paste_again_stops_placing_and_right_click_opens_the_palette_again() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) = workspace(root.path());
    select_hall(&mut h);
    key(&mut h, Modifiers::COMMAND, egui::Key::C);
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    assert!(h.state().canvas.selecting.pasting());
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    assert!(!h.state().canvas.selecting.pasting());
    assert_eq!(h.state().message.as_deref(), Some("Stopped pasting"));
    // The copy stays on the clipboard, a right-click opens the palette without turning it,
    // and a click on the map places nothing.
    let revision = h.state().session.revision();
    let before = h.state().session.orientation();
    let spot = tile_center(&h, 6, 0);
    click(&mut h, spot, PointerButton::Secondary);
    assert!(h.state().canvas.palette_open());
    assert_eq!(h.state().session.orientation(), before);
    assert!(h.state().session.clipboard().is_some());
    key(&mut h, Modifiers::NONE, egui::Key::Escape);
    click(&mut h, spot, PointerButton::Primary);
    assert_eq!(h.state().session.revision(), revision);
    // A third Ctrl+V places again.
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    assert!(h.state().canvas.selecting.pasting());
}

#[test]
fn number_fields_keep_delete_and_cut_from_the_first_click() {
    for field in 0..3 {
        for (modifiers, shortcut) in [
            (Modifiers::NONE, egui::Key::Delete),
            (Modifiers::CTRL | Modifiers::COMMAND, egui::Key::X),
        ] {
            for timing in [
                "press",
                "click",
                "release",
                "held",
                "held Esc",
                "held Esc split",
                "drag release",
                "focused",
            ] {
                let root = tempfile::tempdir().unwrap();
                let (mut h, _, _) = workspace(root.path());
                select_hall(&mut h);
                h.get_by_label("Range").click();
                h.run();
                let before = h.state().session.map().dungeon().clone();
                let pos = h
                    .get_all_by_role(Role::SpinButton)
                    .nth(field)
                    .unwrap()
                    .rect()
                    .center();
                let held = timing.starts_with("held");
                elevation_button(&mut h, pos, true);
                match timing {
                    "release" => h.step(),
                    "drag release" => {
                        h.run();
                    }
                    _ if held => h.step(),
                    _ => {}
                }
                if timing != "press" && !held {
                    elevation_button(&mut h, pos, false);
                }
                if timing == "focused" {
                    h.run();
                    assert!(h.ctx.egui_wants_keyboard_input());
                }
                if held {
                    if timing != "held" {
                        queue_key(&mut h, egui::Key::Escape);
                    }
                    if timing == "held Esc split" {
                        h.step();
                    }
                    queue_key(&mut h, shortcut);
                    h.step();
                    assert!(h.ctx.input(
                        |i| i.pointer.primary_down() && i.pointer.could_any_button_be_click()
                    ));
                    elevation_button(&mut h, pos, false);
                    h.run();
                } else {
                    key(&mut h, modifiers, shortcut);
                }
                let session = &h.state().session;
                assert_eq!(
                    session.map().dungeon(),
                    &before,
                    "field {field}, {shortcut:?}, {timing}"
                );
                assert_eq!(session.revision(), 0);
                assert!(!session.can_undo() && !session.can_redo());
                assert!(session.clipboard().is_none());
                assert!(h.state().dialog.is_none());
            }
        }
    }
}

/// Queues a key as the native adapter sends it, with Ctrl+X's Cut event.
fn queue_key(h: &mut Harness<'_, Editor>, key: egui::Key) {
    // Cut and the brushes use Ctrl (#131); Delete, Escape and Minus don't.
    let modifiers = if matches!(key, egui::Key::X | egui::Key::W) {
        Modifiers::CTRL | Modifiers::COMMAND
    } else {
        Modifiers::NONE
    };
    for pressed in [true, false] {
        h.input_mut().events.push(Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        });
        if pressed && key == egui::Key::X {
            h.input_mut().events.push(Event::Cut);
        }
    }
}

/// Shows and finds Elevation (0), the lowest (1) or highest (2) Range endpoint, or Find (3).
fn field_center(h: &mut Harness<'_, Editor>, field: usize) -> egui::Pos2 {
    if field == 3 {
        h.get_by_label("Outliner").click();
        h.run();
        return h.get_by_role(Role::TextInput).rect().center();
    }
    h.get_by_label("Range").click();
    h.run();
    h.get_all_by_role(Role::SpinButton)
        .nth(field)
        .unwrap()
        .rect()
        .center()
}

#[test]
fn keys_before_escape_stay_in_a_field_and_keys_after_it_reach_the_map() {
    for scale in [1., 1.5] {
        for field in 0..4 {
            for shortcut in [egui::Key::Delete, egui::Key::X] {
                for order in [
                    "batched",
                    "split",
                    "opening click",
                    "escape first",
                    "escape, then press",
                ] {
                    let root = tempfile::tempdir().unwrap();
                    let (mut h, _, _) = workspace(root.path());
                    h.set_size(vec2(1366., 768.) / scale);
                    h.run();
                    select_hall(&mut h);
                    let pos = field_center(&mut h, field);
                    h.hover_at(pos);
                    h.run();
                    elevation_button(&mut h, pos, true);
                    if order != "opening click" {
                        h.step();
                        elevation_button(&mut h, pos, false);
                        h.run();
                        let text = if field == 3 { "2" } else { "0.12" };
                        h.input_mut().events.push(Event::Text(text.into()));
                        key(&mut h, Modifiers::COMMAND | Modifiers::CTRL, egui::Key::A);
                        assert!(h.ctx.egui_wants_keyboard_input());
                    } else {
                        elevation_button(&mut h, pos, false);
                    }
                    let escape_first = order.starts_with("escape");
                    if escape_first {
                        queue_key(&mut h, egui::Key::Escape);
                    }
                    queue_key(&mut h, shortcut);
                    if order == "split" {
                        h.run();
                    }
                    if order == "escape, then press" {
                        elevation_button(&mut h, pos, true);
                    }
                    if !escape_first {
                        queue_key(&mut h, egui::Key::Escape);
                    }
                    h.run();
                    let case = format!("{scale}× field {field} {shortcut:?} {order}");
                    let s = &h.state().session;
                    if escape_first {
                        assert_eq!(floors(&h), 0, "{case}");
                        assert_eq!(s.revision(), 1, "{case}");
                        assert_eq!(s.clipboard().is_some(), shortcut == egui::Key::X, "{case}");
                    } else {
                        assert_eq!(floors(&h), 6, "{case}");
                        assert_eq!(s.revision(), 0, "{case}");
                        assert!(!s.can_undo() && s.clipboard().is_none(), "{case}");
                    }
                }
            }
        }
    }
}

#[test]
fn number_fields_keep_a_key_or_paste_sent_with_their_opening_click() {
    // The brush runs with both whole tenths and hundredths; the range still takes hundredths.
    for (field, fine) in [(0, false), (0, true), (1, true), (2, true)] {
        for wait in [false, true] {
            for paste in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let (mut h, _, _) = workspace(root.path());
                select_hall(&mut h);
                key(&mut h, Modifiers::COMMAND, egui::Key::C);
                let at = field_center(&mut h, field);
                h.hover_at(at);
                h.run();
                elevation_button(&mut h, at, true);
                h.step();
                elevation_button(&mut h, at, false);
                if wait {
                    h.run();
                    assert!(h.ctx.egui_wants_keyboard_input());
                }
                let first = if paste {
                    egui::Key::V
                } else {
                    egui::Key::Minus
                };
                let modifiers = if paste {
                    Modifiers::CTRL | Modifiers::COMMAND
                } else {
                    Modifiers::NONE
                };
                h.input_mut().events.push(if paste {
                    Event::Paste(if fine { "0.57" } else { "0.5" }.into())
                } else {
                    Event::Text("-".into())
                });
                for pressed in [true, false] {
                    h.input_mut().events.push(Event::Key {
                        key: first,
                        physical_key: Some(first),
                        pressed,
                        repeat: false,
                        modifiers,
                    });
                }
                h.step();
                if !paste {
                    let text = if fine { "0.12" } else { "0.1" };
                    h.input_mut().events.push(Event::Text(text.into()));
                }
                h.run();
                key(&mut h, Modifiers::NONE, egui::Key::Enter);
                let editor = h.state();
                let (lo, hi) = editor.canvas.selecting.range.unwrap();
                let value = [editor.session.elevation, lo, hi][field].tenths();
                let case = format!("field {field}, fine {fine}, wait {wait}, paste {paste}");
                let expected = match (paste, fine) {
                    (true, true) => 57,
                    (true, false) => 50,
                    (false, true) => -12,
                    (false, false) => -10,
                };
                assert_eq!(value, expected, "{case}");
                assert!(!editor.canvas.selecting.pasting(), "{case}");
            }
        }
    }
}

#[test]
fn number_fields_type_keys_sent_while_held_and_a_drag_drops_them() {
    // The brush runs with both whole tenths and hundredths; the range still takes hundredths.
    for (field, fine) in [(0, false), (0, true), (1, true), (2, true)] {
        for shortcut in [egui::Key::Delete, egui::Key::X] {
            for timing in [
                "batched",
                "release later",
                "typed later",
                "held",
                "long hold",
            ] {
                for drag in [false, true] {
                    let root = tempfile::tempdir().unwrap();
                    let (mut h, _, _) = workspace(root.path());
                    select_hall(&mut h);
                    let at = field_center(&mut h, field);
                    h.hover_at(at);
                    h.run();
                    let before = h.state().session.map().dungeon().clone();
                    let value = |h: &Harness<'_, Editor>| {
                        let editor = h.state();
                        let (lo, hi) = editor.canvas.selecting.range.unwrap();
                        [editor.session.elevation, lo, hi][field].tenths()
                    };
                    let start = value(&h);
                    let far = at + vec2(40., 0.);
                    elevation_button(&mut h, at, true);
                    if drag && timing == "held" {
                        h.input_mut().events.push(Event::PointerMoved(far));
                    }
                    if matches!(timing, "typed later" | "held") {
                        h.step();
                    }
                    if timing == "long hold" {
                        // Past egui's 0.8 s click limit.
                        h.run_steps(4);
                    }
                    h.input_mut().events.push(Event::Text("-".into()));
                    queue_key(&mut h, egui::Key::Minus);
                    queue_key(&mut h, shortcut);
                    let text = if fine { "0.12" } else { "0.1" };
                    h.input_mut().events.push(Event::Text(text.into()));
                    if matches!(timing, "release later" | "held" | "long hold") {
                        h.step();
                    }
                    elevation_button(&mut h, if drag { far } else { at }, false);
                    h.run();
                    let case =
                        format!("field {field}, fine {fine}, {shortcut:?}, {timing}, drag {drag}");
                    let s = &h.state().session;
                    assert_eq!(s.map().dungeon(), &before, "{case}");
                    assert!(!s.can_undo() && s.clipboard().is_none(), "{case}");
                    let typed = !drag && timing != "long hold";
                    assert_eq!(h.ctx.egui_wants_keyboard_input(), typed, "{case}");
                    if typed {
                        key(&mut h, Modifiers::NONE, egui::Key::Enter);
                        assert_eq!(value(&h), if fine { -12 } else { -10 }, "{case}");
                    } else if !drag {
                        assert_eq!(value(&h), start, "{case}");
                    }
                }
            }
        }
    }
}

fn clear_focus(h: &mut Harness<'_, Editor>) {
    if let Some(id) = h.ctx.memory(|m| m.focused()) {
        h.ctx.memory_mut(|m| m.surrender_focus(id));
        h.run();
    }
    assert!(!h.ctx.egui_wants_keyboard_input());
}

#[test]
fn tab_or_a_focus_request_keeps_the_rest_of_its_update_from_the_map() {
    use egui::accesskit::{Action, ActionRequest, TreeId};

    for scale in [1., 1.5] {
        for focus in ["Tab", "Shift+Tab", "field 0", "field 1", "field 2"] {
            for shortcut in [egui::Key::Delete, egui::Key::X] {
                for batched in [true, false] {
                    let root = tempfile::tempdir().unwrap();
                    let (mut h, _, _) = workspace(root.path());
                    h.set_size(vec2(1366., 768.) / scale);
                    h.run();
                    select_hall(&mut h);
                    h.get_by_label("Range").click();
                    h.run();
                    clear_focus(&mut h);
                    let before = h.state().session.map().dungeon().clone();
                    if let Some(field) = focus.strip_prefix("field ") {
                        let id = h.state().number_fields[field.parse::<usize>().unwrap()];
                        h.input_mut()
                            .events
                            .push(Event::AccessKitActionRequest(ActionRequest {
                                action: Action::Focus,
                                target_node: id.accesskit_id(),
                                target_tree: TreeId::ROOT,
                                data: None,
                            }));
                    } else {
                        let modifiers = if focus == "Tab" {
                            Modifiers::NONE
                        } else {
                            Modifiers::SHIFT
                        };
                        for pressed in [true, false] {
                            h.input_mut().events.push(Event::Key {
                                key: egui::Key::Tab,
                                physical_key: Some(egui::Key::Tab),
                                pressed,
                                repeat: false,
                                modifiers,
                            });
                        }
                    }
                    if !batched {
                        h.run();
                    }
                    queue_key(&mut h, shortcut);
                    h.run();
                    let case = format!("{scale}× {focus} {shortcut:?}, batched {batched}");
                    let s = &h.state().session;
                    assert_eq!(s.map().dungeon(), &before, "{case}");
                    assert_eq!(s.revision(), 0, "{case}");
                    assert!(!s.can_undo() && s.clipboard().is_none(), "{case}");
                }
            }
        }
    }
}

#[test]
fn find_owns_the_keys_from_a_press_that_follows_another_click() {
    for order in [
        "click first",
        "release first",
        "release over Find",
        "key between",
    ] {
        for shortcut in [egui::Key::Delete, egui::Key::X] {
            let root = tempfile::tempdir().unwrap();
            let (mut h, _, _) = workspace(root.path());
            select_hall(&mut h);
            let find = field_center(&mut h, 3);
            let elsewhere = h.get_by_label("Zoom").rect().center();
            clear_focus(&mut h);
            h.hover_at(elsewhere);
            h.run();
            let before = h.state().session.map().dungeon().clone();
            elevation_button(&mut h, elsewhere, true);
            if matches!(order, "release first" | "release over Find") {
                h.step();
            }
            let release = if order == "release over Find" {
                find
            } else {
                elsewhere
            };
            elevation_button(&mut h, release, false);
            if order == "key between" {
                queue_key(&mut h, egui::Key::W);
            }
            elevation_button(&mut h, find, true);
            elevation_button(&mut h, find, false);
            queue_key(&mut h, shortcut);
            h.input_mut().events.push(Event::Text("2".into()));
            h.run();
            let case = format!("{order}, {shortcut:?}");
            let s = &h.state().session;
            assert_eq!(s.map().dungeon(), &before, "{case}");
            assert!(!s.can_undo() && s.clipboard().is_none(), "{case}");
            assert!(
                h.ctx.memory(|m| m.has_focus(crate::workspace::find_id())),
                "{case}"
            );
            if order == "key between" {
                // A key before Find's press reaches the map, as it would alone.
                assert_eq!(s.tool, Tool::Wall, "{case}");
            } else {
                let find = h.get_by_role(Role::TextInput);
                assert_eq!(
                    find.accesskit_node().value().as_deref(),
                    Some("2"),
                    "{case}"
                );
            }
        }
    }
}

#[test]
fn a_press_on_a_menu_over_a_field_leaves_the_key_to_the_map() {
    // At 1.5×, menus cover some fields; which ones depends on the toolbar.
    let mut covered = [false; 4];
    for left_open in [false, true] {
        for field in if left_open { 0..4 } else { 0..3 } {
            for menu in ["Edit", "View"] {
                let root = tempfile::tempdir().unwrap();
                let (mut h, _, _) = workspace(root.path());
                h.set_size(vec2(1366., 768.) / 1.5);
                h.run();
                select_hall(&mut h);
                h.state_mut().left_open = left_open;
                h.run();
                let at = field_center(&mut h, field);
                clear_focus(&mut h);
                h.get_by_label(menu).click();
                h.run();
                if h.ctx.layer_id_at(at) == Some(egui::LayerId::background()) {
                    continue;
                }
                covered[field] = true;
                elevation_button(&mut h, at, true);
                queue_key(&mut h, egui::Key::W);
                elevation_button(&mut h, at, false);
                h.run();
                let case = format!("{menu} over field {field}, left panel {left_open}");
                assert_eq!(h.state().session.tool, Tool::Wall, "{case}");
            }
        }
    }
    assert!(covered[..3].contains(&true) && covered[3], "{covered:?}");
}

#[test]
fn focus_loss_ends_a_number_fields_hold_whose_release_never_arrives() {
    for field in 0..3 {
        for shortcut in [egui::Key::Delete, egui::Key::X] {
            for unfocused_update in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let (mut h, _, _) = workspace(root.path());
                select_hall(&mut h);
                let at = field_center(&mut h, field);
                h.hover_at(at);
                h.run();
                elevation_button(&mut h, at, true);
                h.step();
                // Another window gets the release.
                h.input_mut().events.push(Event::WindowFocused(false));
                if unfocused_update {
                    h.state_mut().was_focused = false;
                    h.input_mut().focused = false;
                    h.step();
                    h.state_mut().was_focused = true;
                    h.input_mut().focused = true;
                }
                h.step();
                queue_key(&mut h, shortcut);
                h.run();
                let case =
                    format!("field {field}, {shortcut:?}, unfocused update {unfocused_update}");
                assert!(h.ctx.input(|i| i.pointer.primary_down()), "{case}");
                let s = &h.state().session;
                assert_eq!(floors(&h), 0, "{case}");
                assert_eq!(s.revision(), 1, "{case}");
                assert_eq!(s.clipboard().is_some(), shortcut == egui::Key::X, "{case}");
            }
        }
    }
}

fn pasting_hall(root: &std::path::Path) -> Harness<'static, Editor> {
    let (mut h, _, _) = workspace(root);
    select_hall(&mut h);
    key(&mut h, Modifiers::COMMAND, egui::Key::C);
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    assert!(h.state().canvas.selecting.pasting());
    h
}

#[test]
fn paste_previews_the_draft_elevation_before_the_first_click() {
    let root = tempfile::tempdir().unwrap();
    let mut h = pasting_hall(root.path());
    let spot = tile_center(&h, 1, 0);
    let caption = |h: &mut Harness<'_, Editor>| {
        h.hover_at(spot);
        h.run();
        h.output()
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text().contains("°") => {
                    Some(t.galley.text().to_owned())
                }
                _ => None,
            })
            .expect("paste readout")
    };
    let clash = caption(&mut h);
    assert!(clash.starts_with("0° · elevation 0 · can't paste"));
    begin_elevation_input(&mut h, "1");
    assert_eq!(caption(&mut h), "0° · elevation 1");
    assert_eq!(h.state().session.elevation, Elevation::from_level(0));
    key(&mut h, Modifiers::COMMAND, egui::Key::A);
    h.input_mut().events.push(Event::Text("0".into()));
    assert_eq!(caption(&mut h), clash);
    key(&mut h, Modifiers::COMMAND, egui::Key::A);
    h.input_mut().events.push(Event::Text("1".into()));
    assert_eq!(caption(&mut h), "0° · elevation 1");
    key(&mut h, Modifiers::NONE, egui::Key::Escape);
    assert_eq!(h.state().session.elevation, Elevation::from_level(0));
    assert_eq!(h.state().session.revision(), 0);
    assert!(!h.state().canvas.selecting.pasting());

    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    begin_elevation_input(&mut h, "1");
    assert_eq!(caption(&mut h), "0° · elevation 1");
    click(&mut h, spot, PointerButton::Primary);
    assert_eq!(h.state().session.elevation, Elevation::from_level(10));
    assert_eq!(floors(&h), 12);
    assert_eq!(h.state().session.revision(), 1);
    assert_eq!(
        caption(&mut h),
        "0° · elevation 1 · can't paste: a floor is already at 0, 0 elevation 1"
    );
}

#[test]
fn the_palette_and_inspection_stop_placing_but_keep_the_copy() {
    for target in ["Palette", "Outliner", "Inspect"] {
        let root = tempfile::tempdir().unwrap();
        let mut h = pasting_hall(root.path());
        let spot = tile_center(&h, 6, 0);
        let copy = h.state().session.clipboard().unwrap().clone();
        let orientation = h.state().session.orientation();

        if target == "Palette" {
            button(&mut h, spot, PointerButton::Primary, true);
            assert!(h.state().canvas.selecting.paste_pressed());
            key(&mut h, Modifiers::NONE, egui::Key::P);
            assert!(h.state().canvas.palette_open());
            button(&mut h, spot, PointerButton::Primary, false);
            let away = tile_center(&h, 10, 4);
            click(&mut h, away, PointerButton::Primary);
            assert!(!h.state().canvas.palette_open());
        } else {
            h.get_by_label(target).click();
            h.run();
            assert!(h.state().canvas.inspection.picking);
        }
        click(&mut h, spot, PointerButton::Primary);
        assert_eq!(h.state().session.revision(), 0, "{target}");
        assert!(!h.state().canvas.selecting.pasting(), "{target}");
        click(&mut h, spot, PointerButton::Secondary);
        assert!(h.state().canvas.palette_open());
        assert_eq!(h.state().session.orientation(), orientation);
        assert_eq!(h.state().session.clipboard(), Some(&copy));
        key(&mut h, Modifiers::NONE, egui::Key::Escape);
        key(&mut h, Modifiers::COMMAND, egui::Key::V);
        assert!(h.state().canvas.selecting.pasting());
        assert!(!h.state().canvas.inspection.picking);
        click(&mut h, spot, PointerButton::Primary);
        assert_eq!(floors(&h), 12);
    }
}

#[test]
fn undo_and_redo_cancel_a_marquee_or_held_paste_without_moving_history() {
    for paste in [true, false] {
        for (modifiers, shortcut) in [
            (Modifiers::COMMAND, egui::Key::Z),
            (Modifiers::COMMAND | Modifiers::SHIFT, egui::Key::Z),
            (Modifiers::COMMAND, egui::Key::Y),
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut h = pasting_hall(root.path());
            let first = tile_center(&h, 6, 0);
            let second = tile_center(&h, 10, 0);
            click(&mut h, first, PointerButton::Primary);
            click(&mut h, second, PointerButton::Primary);
            key(&mut h, Modifiers::COMMAND, egui::Key::Z);
            assert_eq!(floors(&h), 12);
            let before = h.state().session.map().dungeon().clone();
            if !paste {
                key(&mut h, Modifiers::NONE, egui::Key::Escape);
            }
            button(&mut h, second, PointerButton::Primary, true);
            let end = tile_center(&h, 10, 1);
            h.hover_at(end);
            h.run();
            assert_eq!(h.state().canvas.selecting.paste_pressed(), paste);
            assert_eq!(h.state().canvas.selecting.marquee_active(), !paste);
            key(&mut h, modifiers, shortcut);
            assert!(!h.state().canvas.selecting.paste_pressed());
            assert!(!h.state().canvas.selecting.marquee_active());
            button(&mut h, end, PointerButton::Primary, false);
            let session = &h.state().session;
            assert_eq!(session.revision(), 1);
            assert_eq!(session.map().dungeon(), &before);
            assert!(session.can_undo() && session.can_redo());
            assert_eq!(selected(&h).unwrap().floors.len(), 6);
        }
    }
}

#[test]
fn selection_and_clash_readouts_fit_the_narrow_map_view() {
    let root = tempfile::tempdir().unwrap();
    let mut h = pasting_hall(root.path());
    h.set_size(vec2(1280., 720.) / 1.5);
    key(&mut h, Modifiers::NONE, egui::Key::R);
    key(&mut h, Modifiers::NONE, egui::Key::H);
    let spot = tile_center(&h, 1, 0);
    h.hover_at(spot);
    h.run();

    let (frame, _) = h.state().canvas.drawn.unwrap();
    for label in [
        "3 × 2 · 6 floors · 1 side",
        "mirrored · elevation 0 · can't paste",
    ] {
        let (text, clip) = h
            .output()
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t)
                    if t.galley.text().contains(label)
                        && frame.intersects(t.visual_bounding_rect()) =>
                {
                    Some((t, s.clip_rect))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing {label}"));
        assert!(!text.galley.elided);
        assert!(
            frame
                .intersect(clip)
                .contains_rect(text.visual_bounding_rect()),
            "{label}"
        );
    }
}

#[test]
fn range_endpoints_use_the_same_hundredths_as_elevation() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) = workspace(root.path());
    select_hall(&mut h);
    h.get_by_label("Range").click();
    h.run();
    for (field, text) in [(1, "-0.12"), (2, "0.07")] {
        h.get_all_by_role(Role::SpinButton)
            .nth(field)
            .unwrap()
            .click();
        h.run();
        h.input_mut().events.push(Event::Text(text.into()));
        key(&mut h, Modifiers::NONE, egui::Key::Enter);
    }
    let (lo, hi) = h.state().canvas.selecting.range.unwrap();
    assert_eq!((lo.tenths(), hi.tenths()), (-12, 7));
}

#[test]
fn a_click_elsewhere_in_a_slow_frame_never_cuts_or_deletes_from_the_edit_menu() {
    for (item, action) in [
        ("Cut", crate::shortcuts::Action::Cut),
        ("Delete Select area", crate::shortcuts::Action::Delete),
    ] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, _, _) = workspace(root.path());
        select_hall(&mut h);
        let revision = h.state().session.revision();
        let edit = h.get_by_label("Edit").rect().center();
        click(&mut h, edit, PointerButton::Primary);
        let label = format!("{item} {}", h.state().keymap.hint(action));
        let target = h
            .get_by_role_and_label(Role::Button, &label)
            .rect()
            .center();
        let at = super::guards::header(&h);
        super::guards::click_then_move(&mut h, at, target);
        assert_eq!(floors(&h), 6, "{item}");
        assert_eq!(h.state().session.revision(), revision, "{item}");
        assert!(h.state().session.clipboard().is_none(), "{item}");
        assert!(h.state().dialog.is_none(), "{item}");
        assert!(selected(&h).is_some(), "{item}");

        // A click on the item still acts.
        click(&mut h, edit, PointerButton::Primary);
        let target = h
            .get_by_role_and_label(Role::Button, &label)
            .rect()
            .center();
        click(&mut h, target, PointerButton::Primary);
        assert_eq!(floors(&h), 0, "{item}");
        assert_eq!(h.state().session.clipboard().is_some(), item == "Cut");
    }
}
