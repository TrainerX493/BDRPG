use super::{Dialog, MapId};
use crate::Editor;
use bdrpg::metrics::MAX_DIMENSION_MM;
use bevy_egui::egui::{self, Context, Modal, TextEdit};

pub struct Draft {
    map: MapId,
    meters: String,
}

impl Draft {
    pub(super) fn new(map: MapId, mm: u32) -> Self {
        Self {
            map,
            meters: format!("{}.{:03}", mm / 1000, mm % 1000),
        }
    }
}

fn millimeters(meters: &str) -> Option<u32> {
    let (whole, fraction) = meters.trim().split_once('.').unwrap_or((meters.trim(), ""));
    if whole.is_empty()
        || fraction.len() > 3
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let mm = whole.parse::<u32>().ok()?.checked_mul(1000)?;
    let numerator = fraction.parse::<u32>().unwrap_or(0);
    mm.checked_add(numerator * 10_u32.pow(3 - fraction.len() as u32))
}

pub(super) fn show(
    ctx: &Context,
    modal: Modal,
    guard: super::Guard,
    editor: &mut Editor,
    mut draft: Draft,
) {
    if draft.map != editor.session.map_id() {
        return;
    }
    let map = editor.session.map();
    let dims = map.dungeon().dimensions();
    let response = modal.show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 64.0).clamp(240.0, 460.0));
        ui.heading("Wall height");
        ui.strong(format!("Map {} · {}", draft.map.0, map.name));
        ui.label("Changes painted and generated walls on this map and can affect clearance.");
        ui.label(format!(
            "Enter meters, from {}.{:03} to 100 m, with up to three decimal places.",
            (dims.door_height_mm + 1) / 1000,
            (dims.door_height_mm + 1) % 1000
        ));
        let label = ui.label("Wall height (m)");
        ui.add(TextEdit::singleline(&mut draft.meters))
            .labelled_by(label.id);
        let valid = millimeters(&draft.meters)
            .filter(|&mm| mm > dims.door_height_mm && mm <= MAX_DIMENSION_MM);
        if valid.is_none() {
            ui.colored_label(
                ui.visuals().error_fg_color,
                "Use a height in the range above, with no more than three decimal places.",
            );
        }
        ui.horizontal(|ui| {
            let applied = guard.clicked(&ui.add_enabled(
                valid.is_some_and(|mm| mm != dims.wall_height_mm),
                egui::Button::new("Apply"),
            ));
            let cancel = guard.button(ui, "Cancel");
            (valid.filter(|_| applied), cancel)
        })
        .inner
    });
    let (mm, cancel) = response.inner;
    if let Some(mm) = mm {
        if let Err(error) = editor.session.set_wall_height(draft.map, mm) {
            editor.message = Some(error.to_string());
            editor.dialog = Some(Dialog::WallHeight(draft));
        }
    } else if !cancel && !response.should_close() {
        editor.dialog = Some(Dialog::WallHeight(draft));
    }
}

#[test]
fn meters_are_parsed_as_exact_millimeters() {
    for (meters, mm) in [
        ("3", 3000),
        (" 2.201 ", 2201),
        ("3.5", 3500),
        ("100", 100000),
    ] {
        assert_eq!(millimeters(meters), Some(mm));
    }
    for meters in [
        "",
        ".",
        "-1",
        "+1",
        "2.2001",
        "1e1",
        "2.2.1",
        "99999999999999",
    ] {
        assert_eq!(millimeters(meters), None);
    }
}

#[test]
fn only_explicit_apply_changes_the_named_map() {
    use egui::{accesskit::Role, Key};
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    let temp = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(temp.path());
    let map = editor.session.map_id();
    let other = editor.session.add_map("Other").unwrap();
    super::ask_wall_height(&mut editor, other);
    assert!(editor.dialog.is_none());
    super::ask_wall_height(&mut editor, map);
    let Some(Dialog::WallHeight(draft)) = &mut editor.dialog else {
        panic!("expected the active map's wall height dialog");
    };
    draft.meters = "3.751".into();

    let mut h =
        Harness::builder().build_ui_state(|ui, editor| super::show(ui.ctx(), editor, None), editor);
    h.run();
    h.get_by_role(Role::TextInput).click();
    h.run();
    h.key_press(Key::Enter);
    h.run_steps(12);
    assert_eq!(
        h.state()
            .session
            .map()
            .dungeon()
            .dimensions()
            .wall_height_mm,
        3000
    );
    assert!(!h.state().session.can_undo());

    h.get_by_role_and_label(Role::Button, "Apply").click();
    h.run();
    assert_eq!(
        h.state()
            .session
            .map()
            .dungeon()
            .dimensions()
            .wall_height_mm,
        3751
    );
    assert_eq!(
        h.state().session.project().maps()[&other]
            .dungeon()
            .dimensions()
            .wall_height_mm,
        3000
    );
    assert!(h.state().session.can_undo());
    assert!(h.state().dialog.is_none());
}

#[test]
fn explicit_wall_height_apply_survives_an_unrelated_pointer_press() {
    use egui::accesskit::{Action, ActionRequest, Role};
    use egui::{Event, Key, Modifiers, PointerButton};
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;
    use std::{cell::RefCell, rc::Rc};

    for keyboard in [true, false] {
        let temp = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(temp.path());
        let map = editor.session.map_id();
        let other = editor.session.add_map("Other").unwrap();
        super::ask_wall_height(&mut editor, map);
        let Some(Dialog::WallHeight(draft)) = editor.dialog.as_mut() else {
            panic!("expected the active map's wall-height dialog");
        };
        draft.meters = "3.751".into();
        let received = Rc::new(RefCell::new(Vec::new()));
        let frames = Rc::clone(&received);
        let mut h = Harness::builder().build_ui_state(
            move |ui, editor| {
                ui.input(|input| {
                    frames
                        .borrow_mut()
                        .push((input.events.clone(), input.pointer.any_click()));
                });
                super::show(ui.ctx(), editor, None);
            },
            editor,
        );
        h.run();
        if keyboard {
            h.get_by_role_and_label(Role::Button, "Apply").focus();
            h.run();
            assert!(h.get_by_role_and_label(Role::Button, "Apply").is_focused());
        }

        let revision = h.state().session.revision();
        let heading = h.get_by_label("Wall height").rect().center();
        let apply = h.get_by_role_and_label(Role::Button, "Apply");
        assert!(!apply.rect().contains(heading));
        let mut batch = vec![
            Event::PointerMoved(heading),
            Event::PointerButton {
                pos: heading,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ];
        if keyboard {
            for pressed in [true, false] {
                batch.push(Event::Key {
                    key: Key::Space,
                    physical_key: Some(Key::Space),
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                });
            }
        } else {
            let (target_node, target_tree) = apply.accesskit_node().locate();
            batch.push(Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                target_node,
                target_tree,
                data: None,
            }));
        }

        // Queued Harness events are separate frames. Inspect what the real app
        // closure receives to pin this test to one raw frame without a pointer click.
        received.borrow_mut().clear();
        h.input_mut().events.extend_from_slice(&batch);
        h.step();
        assert!(
            received.borrow().iter().any(|(events, pointer_click)| {
                !*pointer_click
                    && events
                        .windows(batch.len())
                        .any(|window| window == batch.as_slice())
            }),
            "pointer and Apply activation must reach one non-clicking frame: keyboard={keyboard}"
        );

        let session = &h.state().session;
        assert!(h.state().dialog.is_none(), "keyboard: {keyboard}");
        assert_eq!(session.map_id(), map);
        assert_eq!(session.revision(), revision + 1);
        assert_eq!(session.map().dungeon().dimensions().wall_height_mm, 3751);
        assert_eq!(
            session.project().maps()[&other]
                .dungeon()
                .dimensions()
                .wall_height_mm,
            3000
        );
    }
}

#[test]
fn inspector_button_opens_named_wall_height_dialog_and_applies_one_revision() {
    use egui::{accesskit::Role, Event, Key};
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    for (size, scale) in [
        (egui::vec2(1280., 720.), 1.),
        (egui::vec2(1366., 768.), 1.5),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(temp.path());
        let map = editor.session.map_id();
        let name = format!("Map {} · {}", map.0, editor.session.map().name);
        let other = editor.session.add_map("Other").unwrap();
        let mut h = Harness::builder()
            .with_size(size / scale)
            .with_pixels_per_point(scale)
            .build_ui_state(
                |ui, editor| {
                    crate::shortcuts::route(ui.ctx(), editor);
                    crate::workspace::show(ui, editor);
                    super::show(ui.ctx(), editor, None);
                },
                editor,
            );
        h.run();
        let revision = h.state().session.revision();
        assert!(h.state().dialog.is_none());
        h.get_by_role_and_label(Role::Button, "Change wall height…")
            .click();
        h.run();
        assert!(
            matches!(h.state().dialog.as_ref(), Some(Dialog::WallHeight(draft)) if draft.map == map),
            "the Inspector button must open the named map's wall-height dialog at {scale}×"
        );
        assert!(h.query_by_label(name.as_str()).is_some());

        h.get_by_role(Role::TextInput).click();
        h.run();
        assert!(h.get_by_role(Role::TextInput).is_focused());
        h.key_press(Key::End);
        for _ in 0..5 {
            h.key_press(Key::Backspace);
        }
        h.event(Event::Text("3.751".into()));
        h.run();
        let Some(Dialog::WallHeight(draft)) = h.state().dialog.as_ref() else {
            panic!("typing must leave the wall-height dialog open");
        };
        assert_eq!(draft.meters, "3.751");
        assert_eq!(h.state().session.revision(), revision);

        h.get_by_role_and_label(Role::Button, "Apply").click();
        h.run();
        assert!(h.state().dialog.is_none());
        assert_eq!(h.state().session.map_id(), map);
        assert_eq!(h.state().session.revision(), revision + 1);
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .dimensions()
                .wall_height_mm,
            3751
        );
        assert_eq!(
            h.state().session.project().maps()[&other]
                .dungeon()
                .dimensions()
                .wall_height_mm,
            3000
        );
    }
}

#[cfg(test)]
enum AfterUndo {
    SwitchMaps,
    CancelDrafts,
}

#[test]
fn wall_height_apply_and_keyboard_history_follow_the_open_map() {
    wall_height_history(AfterUndo::SwitchMaps);
}

#[test]
fn canceling_wall_height_preserves_pending_redo() {
    wall_height_history(AfterUndo::CancelDrafts);
}

#[cfg(test)]
fn wall_height_history(after_undo: AfterUndo) {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
    use bdrpg::project::MapId;
    use bdrpg::spatial::{Cell, Side};
    use editor_model::Session;
    use egui::{accesskit::Role, Event, Key, Modifiers};
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;
    use std::{cell::RefCell, rc::Rc};

    let target = MapId(7);
    let control = MapId(16);
    let records = |node, wall, x| {
        Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(node), Cell::new(x, 0, 0)),
                Edit::SetBoundary(
                    NodeId(node),
                    Side::North,
                    Boundary {
                        id: BoundaryId(wall),
                        kind: BoundaryKind::Wall,
                    },
                ),
                Edit::SetStart(Some(NodeId(node))),
            ])
            .unwrap()
            .records()
    };
    let target_before = records(7, 23, 0);
    let control_before = records(16, 31, 4);
    let mut target_after = target_before.clone();
    // Expected authored delta, independent of the production setter and history.
    target_after
        .spatial
        .as_mut()
        .unwrap()
        .dimensions
        .wall_height_mm = 3750;

    let temp = tempfile::tempdir().unwrap();
    let manifest = temp.path().join("project.json");
    let seed = serde_json::to_vec(&serde_json::json!({
        "format": "bendy-dungeon-project",
        "project_version": 1,
        "last_map_id": control.0,
        "maps": [
            { "id": target.0, "name": "Height Target", "cardinal_version": 2, "records": target_before },
            { "id": control.0, "name": "Height Control", "cardinal_version": 2, "records": control_before }
        ]
    }))
    .unwrap();
    std::fs::write(&manifest, &seed).unwrap();
    let editor = Editor::new(
        Session::open(temp.path(), Some(target)).unwrap(),
        crate::shortcuts::Keymap::for_capture(),
        None,
        None,
    );
    let delivered = Rc::new(RefCell::new(Vec::new()));
    let observed = Rc::clone(&delivered);
    let history_press = |event: &Event| match event {
        Event::Key {
            key: Key::Z,
            pressed: true,
            repeat: false,
            modifiers,
            ..
        } if modifiers.command => Some(modifiers.shift),
        _ => None,
    };
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280., 720.))
        .with_step_dt(1. / 60.)
        .build_ui_state(
            move |ui, editor| {
                let history = ui.input(|input| input.events.iter().find_map(history_press));
                let active = editor.session.map_id();
                if history.is_some() {
                    assert!(ui.input(|input| input.focused));
                    assert!(!ui.ctx().egui_wants_keyboard_input());
                    assert!(editor.dialog.is_none());
                }
                crate::shortcuts::route(ui.ctx(), editor);
                if let Some(redo) = history {
                    assert!(
                        ui.input(|input| input.events.iter().find_map(history_press).is_none()),
                        "the app must consume the standard history shortcut on {active:?}"
                    );
                    observed.borrow_mut().push((active, redo));
                }
                crate::workspace::show(ui, editor);
                super::show(ui.ctx(), editor, None);
            },
            editor,
        );
    let observe = |h: &Harness<'_, Editor>, phase, owner, (revision, applied, history)| {
        let editor = h.state();
        let session = &editor.session;
        assert_eq!((session.map_id(), editor.selected), owner, "{phase}");
        assert_eq!(session.revision(), revision, "{phase}");
        let maps = session.project().maps();
        assert!(maps.keys().copied().eq([target, control]), "{phase}");
        let a = &maps[&target];
        let b = &maps[&control];
        assert_eq!(a.name, "Height Target", "{phase}");
        assert_eq!(b.name, "Height Control", "{phase}");
        assert_eq!(
            &a.dungeon().records(),
            if applied {
                &target_after
            } else {
                &target_before
            },
            "{phase}: target authored records"
        );
        assert_eq!(b.dungeon().records(), control_before, "{phase}: control");
        assert_eq!(session.unsaved(), applied, "{phase}");
        assert_eq!(a.dungeon().start_facing(), Some(Side::North), "{phase}");
        assert_eq!(b.dungeon().start_facing(), Some(Side::North), "{phase}");
        assert_eq!((a.can_undo(), a.can_redo()), history, "{phase}");
        assert_eq!((b.can_undo(), b.can_redo()), (false, false), "{phase}");
    };
    let draft = |h: &Harness<'_, Editor>, expected: &str| {
        assert!(matches!(
            &h.state().dialog,
            Some(Dialog::WallHeight(draft))
                if draft.map == target && draft.meters == expected
        ));
    };
    let fresh = (0, false, (false, false));
    let applied = (1, true, (true, false));
    let undone = (0, false, (false, true));
    let change = "Change wall height…";
    let enter_height = |h: &mut Harness<'_, Editor>, meters: &str| {
        assert!(!h.get_by_label(change).accesskit_node().is_disabled());
        h.get_by_role_and_label(Role::Button, change).click();
        h.run();
        draft(h, "3.000");
        h.get_by_role(Role::TextInput).click();
        h.run();
        assert!(h.get_by_role(Role::TextInput).is_focused());
        h.key_press(Key::End);
        for _ in 0..5 {
            h.key_press(Key::Backspace);
        }
        h.event(Event::Text(meters.into()));
        h.run();
        draft(h, meters);
        assert!(!h.get_by_label("Apply").accesskit_node().is_disabled());
    };
    h.run();
    observe(&h, "loaded", (target, target), fresh);
    enter_height(&mut h, "3.750");
    observe(&h, "draft only", (target, target), fresh);

    h.get_by_role_and_label(Role::Button, "Apply").click();
    h.run();
    assert!(h.state().dialog.is_none());
    observe(&h, "Apply", (target, target), applied);
    // Click a passive Inspector label before sending global, rather than text, Undo.
    h.get_by_label("Wall height: 3.750 m").click();
    h.run();
    let command = Modifiers::COMMAND | Modifiers::CTRL;
    let redo = command | Modifiers::SHIFT;
    h.key_press_modifiers(command, Key::Z);
    h.run();
    observe(&h, "Undo", (target, target), undone);

    let expected: &[_] = match after_undo {
        AfterUndo::SwitchMaps => {
            let row = h.get_by_role_and_label(Role::Button, "16  Height Control");
            row.click();
            row.click();
            h.run();
            observe(&h, "opened control", (control, control), undone);
            h.get_by_role_and_label(Role::Button, "7  Height Target")
                .click();
            h.run();
            observe(&h, "inspected only", (control, target), undone);
            assert!(h.get_by_label(change).accesskit_node().is_disabled());
            h.get_by_label("Wall height: 3.000 m").click();
            h.run();
            h.key_press_modifiers(redo, Key::Z);
            h.run();
            assert_eq!(
                delivered.borrow().as_slice(),
                &[(target, false), (control, true)]
            );
            observe(&h, "Redo on control", (control, target), undone);

            h.get_by_role_and_label(Role::Button, "7 · Height Target")
                .click();
            h.run();
            observe(&h, "returned to target", (target, target), undone);
            &[(target, false), (control, true), (target, true)]
        }
        AfterUndo::CancelDrafts => {
            let mut cancel = |phase, dismiss: fn(&Harness<'_, Editor>)| {
                enter_height(&mut h, "4.250");
                observe(&h, "draft with Redo pending", (target, target), undone);
                dismiss(&h);
                h.run();
                assert!(h.state().dialog.is_none(), "{phase}");
                observe(&h, phase, (target, target), undone);
            };
            cancel("Cancel", |h| {
                h.get_by_role_and_label(Role::Button, "Cancel").click()
            });
            cancel("Escape", |h| h.key_press(Key::Escape));
            cancel("outside click", |h| {
                h.get_by_label("Wall height: 3.000 m").click()
            });
            &[(target, false), (target, true)]
        }
    };
    h.key_press_modifiers(redo, Key::Z);
    h.run();
    observe(&h, "Redo on target", (target, target), applied);
    assert_eq!(delivered.borrow().as_slice(), expected);

    h.get_by_role_and_label(Role::Button, change).click();
    h.run();
    draft(&h, "3.750");
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
    observe(&h, "reopened dialog", (target, target), applied);
    if let AfterUndo::CancelDrafts = after_undo {
        h.get_by_role_and_label(Role::Button, "Cancel").click();
        h.run();
        assert!(h.state().dialog.is_none());
        observe(&h, "Cancel with Undo pending", (target, target), applied);
    }
    assert_eq!(std::fs::read(manifest).unwrap(), seed);
}
