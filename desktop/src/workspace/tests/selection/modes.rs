//! #136, actual workspace + shortcut/settle + ordered input, not a mode setter.
use super::*;
use crate::canvas::{MapMode, View};
use crate::inspect::Target;
use egui::{pos2, MouseWheelUnit, Pos2, TouchPhase, Vec2};

fn mode<'t>(h: &'t Harness<'_, Editor>, label: &'t str) -> egui_kittest::Node<'t> {
    h.get_by_role_and_label(Role::Button, label)
}

fn choose(h: &mut Harness<'_, Editor>, label: &str, expected: MapMode) {
    mode(h, label).click();
    h.run();
    assert_eq!(h.state().canvas.mode(), expected, "{label}");
    for (other, value) in [
        ("Pencil", MapMode::Pencil),
        ("Pointer", MapMode::Pointer),
        ("Move", MapMode::Move),
    ] {
        assert_eq!(
            mode(h, other).accesskit_node().toggled(),
            Some(if value == expected {
                Toggled::True
            } else {
                Toggled::False
            }),
            "{other} while {label}"
        );
    }
}

fn close(actual: Vec2, expected: Vec2) {
    assert!(
        (actual - expected).length() < 0.002,
        "{actual:?}, expected {expected:?}"
    );
}

fn camera(h: &Harness<'_, Editor>) -> View {
    h.state().canvas.drawn.unwrap().1
}

fn press(pos: Pos2, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn batch(h: &mut Harness<'_, Editor>, events: impl IntoIterator<Item = Event>) {
    h.input_mut().events.extend(events);
    h.step();
}

fn key_events(key: egui::Key) -> [Event; 2] {
    [true, false].map(|pressed| Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    })
}

fn wheel(delta: Vec2, modifiers: Modifiers) -> Event {
    Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta,
        modifiers,
        phase: TouchPhase::Move,
    }
}

/// Give the cancellation cases both an Undo and a Redo branch and an actual
/// selected rectangle and copy. Subsequent assertions compare the whole map.
fn prepared(root: &std::path::Path, scale: f32) -> Harness<'static, Editor> {
    let (mut h, _, _) = workspace_scaled(root, &[], vec2(1366., 768.), scale);
    let s = &mut h.state_mut().session;
    for x in [8., 9.] {
        s.begin_stroke((x + 0.5, 2.5));
        assert!(s.finish_stroke().unwrap());
    }
    assert!(s.undo());
    h.run();
    select_hall(&mut h);
    key(&mut h, Modifiers::COMMAND, egui::Key::C);
    assert!(h.state().session.can_undo() && h.state().session.can_redo());
    assert!(h.state().session.clipboard().is_some());
    h
}

#[test]
fn explicit_modes_keep_retained_brush_and_use_native_target_cycle() {
    for (size, scale) in [(vec2(1280., 720.), 1.), (vec2(1366., 768.), 1.5)] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, map, _) = workspace_scaled(
            root.path(),
            &[
                Edit::Paint(
                    NodeId(7),
                    Cell {
                        x: 0,
                        z: 0,
                        level: Elevation::from_tenths(51).unwrap(),
                    },
                ),
                Edit::SetStart(Some(NodeId(1))),
                Edit::AddTransition(Transition {
                    id: TransitionId(1),
                    from: NodeId(1),
                    to: NodeId(2),
                    kind: TransitionKind::Portal,
                }),
            ],
            size,
            scale,
        );
        select_hall(&mut h);
        key(&mut h, Modifiers::COMMAND, egui::Key::C);
        brush(&h, "Wall").click();
        h.run();
        assert_eq!(h.state().session.tool, Tool::Wall);
        assert_eq!(h.state().canvas.mode(), MapMode::Pencil);
        let before = h.state().session.map().dungeon().clone();
        let height = h.state().session.elevation;
        let chosen = h.state().canvas.selecting.selection(map).unwrap();
        let copy = h.state().session.clipboard().unwrap().clone();
        let top = h.state().canvas.drawn.unwrap().0.top();
        choose(&mut h, "Pointer", MapMode::Pointer);
        assert!(h.state().inventory.is_some());
        assert_eq!(h.state().canvas.drawn.unwrap().0.top(), top);
        for expected in [
            Target::Tile(NodeId(1)),
            Target::Start(NodeId(1)),
            Target::Link(TransitionId(1)),
            Target::Tile(NodeId(7)),
            Target::Tile(NodeId(1)),
        ] {
            let at = tile_center(&h, 0, 0);
            click(&mut h, at, PointerButton::Primary);
            assert_eq!(
                h.state().inspected(),
                Some(expected),
                "{scale}× {expected:?}"
            );
        }
        let edge = Cell::new(2, 0, 0).edge(Side::East);
        let (frame, view) = h.state().canvas.drawn.unwrap();
        click(
            &mut h,
            view.to_screen(frame, pos2(2.99, 0.5)),
            PointerButton::Primary,
        );
        assert_eq!(
            h.state().inspected(),
            Some(Target::Boundary(edge, BoundaryId(1)))
        );
        choose(&mut h, "Move", MapMode::Move);
        assert_eq!(h.state().canvas.drawn.unwrap().0.top(), top);
        let empty = tile_center(&h, 6, 0);
        click(&mut h, empty, PointerButton::Primary);
        assert_eq!(
            h.state().inspected(),
            Some(Target::Boundary(edge, BoundaryId(1)))
        );
        let at = tile_center(&h, 1, 0);
        short_right_at(&mut h, at);
        assert_eq!(h.state().inspected(), Some(Target::Tile(NodeId(2))));
        assert_eq!(h.state().canvas.mode(), MapMode::Move);
        choose(&mut h, "Pointer", MapMode::Pointer);
        let empty = tile_center(&h, 6, 0);
        click(&mut h, empty, PointerButton::Primary);
        assert_eq!(h.state().inspected(), None);
        choose(&mut h, "Pencil", MapMode::Pencil);
        assert_eq!(h.state().session.tool, Tool::Wall);
        assert_eq!(h.state().session.elevation, height);
        assert_eq!(h.state().session.map().dungeon(), &before);
        assert_eq!(h.state().session.revision(), 0);
        assert!(!h.state().session.can_undo() && !h.state().session.can_redo());
        assert_eq!(h.state().canvas.selecting.selection(map), Some(chosen));
        assert_eq!(h.state().session.clipboard(), Some(&copy));

        // The retained Select tool is still Pencil's rectangle, not Pointer.
        key(&mut h, Modifiers::COMMAND, egui::Key::M);
        assert_eq!(h.state().canvas.mode(), MapMode::Pencil);
        let at = tile_center(&h, 1, 1);
        drag(&mut h, at, at);
        assert_eq!(selected(&h).unwrap().floors.len(), 1);
        assert_eq!(h.state().session.map().dungeon(), &before);
        key(&mut h, Modifiers::COMMAND, egui::Key::F);
        let at = tile_center(&h, 6, 0);
        click(&mut h, at, PointerButton::Primary);
        assert!(h
            .state()
            .session
            .map()
            .dungeon()
            .at(Cell::new(6, 0, 0))
            .is_some());
        assert_eq!(h.state().session.revision(), 1);
    }
}

#[test]
fn move_owns_ordered_primary_delta_and_never_applies_middle_twice() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, _, _) = workspace_scaled(root.path(), &[], vec2(1366., 768.), scale);
        let model = h.state().session.map().dungeon().clone();
        choose(&mut h, "Move", MapMode::Move);
        for split in [false, true] {
            let (frame, before) = h.state().canvas.drawn.unwrap();
            let at = frame.center();
            let midway = at + vec2(22., -15.);
            let end = at + vec2(43., 12.);
            h.hover_at(at);
            h.run();
            if split {
                batch(&mut h, [primary_event(at, true)]);
                assert!(h.state().canvas.move_active());
                batch(&mut h, [Event::PointerMoved(midway)]);
                close(
                    camera(&h).center,
                    before.center - (midway - at) / before.zoom,
                );
                batch(&mut h, [primary_event(end, false)]);
            } else {
                batch(
                    &mut h,
                    [
                        primary_event(at, true),
                        Event::PointerMoved(midway),
                        primary_event(end, false),
                    ],
                );
            }
            h.run();
            close(camera(&h).center, before.center - (end - at) / before.zoom);
            assert_eq!(camera(&h).zoom, before.zoom);
            assert!(!h.state().canvas.move_active());
            assert_eq!(h.state().canvas.drawn.unwrap().0, frame);
        }

        let (frame, before) = h.state().canvas.drawn.unwrap();
        let at = frame.center();
        let outside = frame.center_bottom() + vec2(0., 4.);
        assert!(!frame.contains(outside));
        h.hover_at(outside);
        h.run();
        batch(
            &mut h,
            [primary_event(outside, true), Event::PointerMoved(at)],
        );
        assert!(!h.state().canvas.move_active());
        batch(&mut h, [primary_event(at, false)]);
        h.run();
        close(camera(&h).center, before.center);

        // A held Move owns the camera once even if a middle button comes down.
        h.hover_at(at);
        h.run();
        batch(&mut h, [primary_event(at, true)]);
        let middle = at + vec2(17., 9.);
        let end = at + vec2(37., -11.);
        batch(
            &mut h,
            [
                press(at, PointerButton::Middle, true),
                Event::PointerMoved(middle),
            ],
        );
        close(
            camera(&h).center,
            before.center - (middle - at) / before.zoom,
        );
        batch(
            &mut h,
            [
                Event::PointerMoved(end),
                press(end, PointerButton::Middle, false),
                primary_event(end, false),
            ],
        );
        h.run();
        close(camera(&h).center, before.center - (end - at) / before.zoom);

        // A fresh global middle drag and both ordinary and Ctrl scroll work in
        // Move as in Pencil/Pointer; the primary-only mode does not own them.
        for label in ["Move", "Pointer", "Pencil"] {
            let expected = match label {
                "Move" => MapMode::Move,
                "Pointer" => MapMode::Pointer,
                _ => MapMode::Pencil,
            };
            choose(&mut h, label, expected);
            let (frame, initial) = h.state().canvas.drawn.unwrap();
            let at = frame.center();
            let end = at + vec2(-24., 18.);
            h.hover_at(at);
            h.run();
            button(&mut h, at, PointerButton::Middle, true);
            batch(&mut h, [Event::PointerMoved(end)]);
            button(&mut h, end, PointerButton::Middle, false);
            h.run();
            close(
                camera(&h).center,
                initial.center - (end - at) / initial.zoom,
            );
            let before = camera(&h);
            let pan = vec2(8., -12.);
            batch(&mut h, [wheel(pan, Modifiers::NONE)]);
            h.run();
            close(camera(&h).center, before.center - pan / before.zoom);
            let before = camera(&h);
            let anchor = before.to_world(frame, end);
            batch(
                &mut h,
                [wheel(vec2(0., 22.), Modifiers::COMMAND | Modifiers::CTRL)],
            );
            h.run();
            assert!(camera(&h).zoom > before.zoom);
            assert!(camera(&h).to_world(frame, end).distance(anchor) < 0.002);
        }
        assert_eq!(h.state().session.map().dungeon(), &model);
        assert_eq!(h.state().session.revision(), 0);
    }
}

#[test]
fn move_press_cannot_resize_divider_but_a_real_divider_drag_can() {
    use egui::containers::panel::PanelState;
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, _, _) = workspace_scaled(root.path(), &[], vec2(1366., 768.), scale);
        choose(&mut h, "Move", MapMode::Move);
        let model = h.state().session.map().dungeon().clone();
        let id = egui::Id::new("right");
        let handle = id.with("__resize");
        let width = PanelState::load(&h.ctx, id).unwrap().size();
        assert!(width.x > 200.);
        let (frame, before) = h.state().canvas.drawn.unwrap();
        let start = frame.center();
        let rect = h.ctx.read_response(handle).unwrap().interact_rect;
        let at = pos2(rect.center().x + 2., start.y - 40.);
        assert!(rect.contains(at) && !frame.contains(at));
        h.hover_at(start);
        h.run();
        batch(
            &mut h,
            [primary_event(start, true), Event::PointerMoved(at)],
        );
        assert!(h.state().canvas.move_active());
        assert_ne!(h.ctx.dragged_id(), Some(handle));
        assert_ne!(h.ctx.drag_stopped_id(), Some(handle));
        assert_eq!(PanelState::load(&h.ctx, id).unwrap().size(), width);
        let end = at + vec2(23., 0.);
        batch(&mut h, [Event::PointerMoved(end)]);
        batch(&mut h, [primary_event(end, false)]);
        h.run();
        assert_eq!(PanelState::load(&h.ctx, id).unwrap().size(), width);
        assert_eq!(h.state().canvas.drawn.unwrap().0, frame);
        close(
            camera(&h).center,
            before.center - (end - start) / before.zoom,
        );
        let before = camera(&h);
        h.hover_at(at);
        h.run();
        assert!(h.ctx.read_response(handle).unwrap().hovered());
        batch(&mut h, [primary_event(at, true)]);
        batch(&mut h, [Event::PointerMoved(end)]);
        assert_eq!(h.ctx.dragged_id(), Some(handle));
        batch(&mut h, [primary_event(end, false)]);
        h.run();
        assert!(PanelState::load(&h.ctx, id).unwrap().size().x < width.x - 10.);
        close(camera(&h).center, before.center);
        assert_eq!(h.state().session.map().dungeon(), &model);
    }
}

#[test]
fn move_release_repress_uses_latest_map_owner_even_when_shortcut_cancels() {
    use egui::containers::panel::PanelState;
    for scale in [1., 1.5] {
        for shortcut in ["none", "before", "after"] {
            let root = tempfile::tempdir().unwrap();
            let (mut h, _, _) = workspace_scaled(root.path(), &[], vec2(1366., 768.), scale);
            choose(&mut h, "Move", MapMode::Move);
            clear_focus(&mut h);
            let model = h.state().session.map().dungeon().clone();
            let id = egui::Id::new("right");
            let handle = id.with("__resize");
            let canvas = egui::Id::new("map_canvas");
            let width = PanelState::load(&h.ctx, id).unwrap().size();
            assert!(width.x > 200.);
            let (frame, _) = h.state().canvas.drawn.unwrap();
            let first = frame.center();
            let first_end = first + vec2(-18., 8.);
            let rect = h.ctx.read_response(handle).unwrap().interact_rect;
            let divider = pos2(rect.center().x + 2., first.y - 40.);
            let far = divider + vec2(23., 0.);
            assert!(rect.contains(divider) && !frame.contains(divider));
            let second = first - vec2(24., 12.);
            assert!(frame.contains(second));
            h.hover_at(first);
            h.run();
            batch(&mut h, [primary_event(first, true)]);
            batch(&mut h, [Event::PointerMoved(first_end)]);
            assert!(h.state().canvas.move_active());
            assert_eq!(h.ctx.dragged_id(), Some(canvas));
            let before = camera(&h);
            let brush_key = [true, false].map(|pressed| Event::Key {
                key: egui::Key::M,
                physical_key: Some(egui::Key::M),
                pressed,
                repeat: false,
                modifiers: Modifiers::COMMAND,
            });
            let mut events = Vec::new();
            if shortcut == "before" {
                events.extend(brush_key.clone());
            }
            events.extend([
                primary_event(first_end, false),
                Event::PointerMoved(second),
                primary_event(second, true),
                Event::PointerMoved(divider),
            ]);
            if shortcut == "after" {
                events.extend(brush_key.clone());
            }
            let case = format!("{scale}× {shortcut}");
            batch(&mut h, events);
            if shortcut == "none" {
                assert_eq!(h.state().canvas.mode(), MapMode::Move, "{case}");
                assert!(h.state().canvas.move_active(), "{case}");
                assert_eq!(h.ctx.dragged_id(), Some(canvas), "{case}");
                close(
                    camera(&h).center,
                    before.center - (divider - second) / before.zoom,
                );
            } else {
                assert_eq!(h.state().canvas.mode(), MapMode::Pencil, "{case}");
                assert_eq!(h.state().session.tool, Tool::Select, "{case}");
                assert!(!h.state().canvas.move_active(), "{case}");
                assert!(h.ctx.dragged_id().is_none(), "{case}");
                close(camera(&h).center, before.center);
            }
            assert_ne!(h.ctx.dragged_id(), Some(handle), "{case}");
            assert_ne!(h.ctx.drag_stopped_id(), Some(handle), "{case}");
            assert_eq!(
                PanelState::load(&h.ctx, id).unwrap().size(),
                width,
                "{case}"
            );
            // A prospective false divider target can acquire/drift on the
            // next held-motion pass even if the initial pass looked harmless.
            batch(&mut h, [Event::PointerMoved(far)]);
            assert_ne!(h.ctx.dragged_id(), Some(handle), "{case}");
            assert_ne!(h.ctx.drag_stopped_id(), Some(handle), "{case}");
            assert_eq!(
                PanelState::load(&h.ctx, id).unwrap().size(),
                width,
                "{case}"
            );
            batch(&mut h, [primary_event(far, false)]);
            h.run();
            assert_eq!(
                PanelState::load(&h.ctx, id).unwrap().size(),
                width,
                "{case}"
            );
            assert_eq!(h.state().canvas.drawn.unwrap().0, frame, "{case}");
            close(
                camera(&h).center,
                if shortcut == "none" {
                    before.center - (far - second) / before.zoom
                } else {
                    before.center
                },
            );
            assert_eq!(h.state().session.map().dungeon(), &model, "{case}");
            assert_eq!(h.state().session.revision(), 0, "{case}");
            assert!(!h.state().canvas.selecting.marquee_active(), "{case}");
            assert!(
                h.state()
                    .canvas
                    .selecting
                    .selection(h.state().session.map_id())
                    .is_none(),
                "{case}"
            );

            // Inverse: after a real Move release the latest actual press is
            // on the divider, not the map. Preserve its true drag and resize.
            choose(&mut h, "Move", MapMode::Move);
            h.hover_at(first);
            h.run();
            batch(&mut h, [primary_event(first, true)]);
            assert!(h.state().canvas.move_active());
            let before = camera(&h);
            let mut events = Vec::new();
            if shortcut == "before" {
                events.extend(brush_key.clone());
            }
            events.extend([
                primary_event(first, false),
                Event::PointerMoved(divider),
                primary_event(divider, true),
            ]);
            if shortcut == "after" {
                events.extend(brush_key);
            }
            batch(&mut h, events);
            if shortcut != "none" {
                assert_eq!(h.state().canvas.mode(), MapMode::Pencil);
            }
            batch(&mut h, [Event::PointerMoved(far)]);
            assert_eq!(h.ctx.dragged_id(), Some(handle), "{case} actual divider");
            batch(&mut h, [primary_event(far, false)]);
            h.run();
            assert!(
                PanelState::load(&h.ctx, id).unwrap().size().x < width.x - 10.,
                "{case}"
            );
            close(camera(&h).center, before.center);
            assert_eq!(h.state().session.map().dungeon(), &model, "{case}");
            assert_eq!(h.state().session.revision(), 0, "{case}");
        }
    }
}

#[test]
fn move_competing_primary_press_cannot_suppress_an_established_middle_delta() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, _, _) = workspace_scaled(root.path(), &[], vec2(1366., 768.), scale);
        choose(&mut h, "Move", MapMode::Move);
        let model = h.state().session.map().dungeon().clone();
        let (frame, before) = h.state().canvas.drawn.unwrap();
        let start = frame.center();
        let first = start + vec2(26., 12.);
        let second = start + vec2(42., -9.);
        h.hover_at(start);
        h.run();
        batch(&mut h, [press(start, PointerButton::Middle, true)]);
        batch(&mut h, [Event::PointerMoved(first)]);
        assert_eq!(h.ctx.dragged_id(), Some(egui::Id::new("map_canvas")));
        close(
            camera(&h).center,
            before.center - (first - start) / before.zoom,
        );
        // A genuine established middle drag owns this pass. A new competing
        // left press must neither start Move nor swallow the middle delta.
        batch(
            &mut h,
            [primary_event(first, true), Event::PointerMoved(second)],
        );
        assert!(!h.state().canvas.move_active());
        close(
            camera(&h).center,
            before.center - (second - start) / before.zoom,
        );
        // egui's existing shared drag owner clears on any release; don't
        // assert continuation through that inherited release behavior.
        batch(
            &mut h,
            [
                primary_event(second, false),
                press(second, PointerButton::Middle, false),
            ],
        );
        h.run();
        assert!(!h.state().canvas.move_active());
        close(
            camera(&h).center,
            before.center - (second - start) / before.zoom,
        );
        let view = camera(&h);
        let at = frame.center();
        let end = at - vec2(19., 14.);
        drag(&mut h, at, end);
        close(camera(&h).center, view.center - (end - at) / view.zoom);
        let view = camera(&h);
        h.hover_at(at);
        h.run();
        batch(&mut h, [press(at, PointerButton::Middle, true)]);
        batch(&mut h, [Event::PointerMoved(end)]);
        batch(&mut h, [press(end, PointerButton::Middle, false)]);
        h.run();
        close(camera(&h).center, view.center - (end - at) / view.zoom);
        assert_eq!(h.state().session.map().dungeon(), &model);
        assert_eq!(h.state().session.revision(), 0);
    }
}

#[test]
fn cancelling_accepted_primary_stops_its_shared_middle_chord_until_fresh_input() {
    for scale in [1., 1.5] {
        for released_first in [PointerButton::Primary, PointerButton::Middle] {
            for key_first in [true, false] {
                let root = tempfile::tempdir().unwrap();
                let mut h = prepared(root.path(), scale);
                choose(&mut h, "Move", MapMode::Move);
                clear_focus(&mut h);
                let s = &h.state().session;
                let model = s.map().dungeon().clone();
                let revision = s.revision();
                let undo_depth = s.map().retained_undo_depth();
                let dirty = s.unsaved();
                let copy = s.clipboard().unwrap().clone();
                let selection = h.state().canvas.selecting.selection(s.map_id());
                let orientation = s.orientation();
                let height = s.elevation;
                let (frame, initial) = h.state().canvas.drawn.unwrap();
                let start = frame.center();
                let first = start - vec2(18., 9.);
                let both = start + vec2(12., 16.);
                let transition = start + vec2(26., 7.);
                let held = start - vec2(14., 18.);
                let case = format!("{scale}× {released_first:?} key_first={key_first}");
                h.hover_at(start);
                h.run();
                batch(&mut h, [primary_event(start, true)]);
                batch(&mut h, [Event::PointerMoved(first)]);
                assert!(h.state().canvas.move_active(), "{case}");
                assert_eq!(
                    h.ctx.dragged_id(),
                    Some(egui::Id::new("map_canvas")),
                    "{case}"
                );
                batch(
                    &mut h,
                    [
                        press(first, PointerButton::Middle, true),
                        Event::PointerMoved(both),
                    ],
                );
                assert!(h.state().canvas.move_active(), "{case}");
                close(
                    camera(&h).center,
                    initial.center - (both - start) / initial.zoom,
                );
                let before = camera(&h);
                let brush_key = [true, false].map(|pressed| Event::Key {
                    key: egui::Key::F,
                    physical_key: Some(egui::Key::F),
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::COMMAND,
                });
                let mut events = brush_key.to_vec();
                if key_first {
                    events.push(Event::PointerMoved(transition));
                } else {
                    events.insert(0, Event::PointerMoved(transition));
                }
                batch(&mut h, events);
                assert_eq!(h.state().canvas.mode(), MapMode::Pencil, "{case}");
                assert_eq!(h.state().session.tool, Tool::Floor, "{case}");
                assert!(!h.state().canvas.move_active(), "{case}");
                assert!(h.ctx.dragged_id().is_none(), "{case}");
                close(camera(&h).center, before.center);
                // The old primary and its competing middle are both still
                // physically held: the next pointer movement is inert too.
                batch(&mut h, [Event::PointerMoved(held)]);
                assert!(h.ctx.dragged_id().is_none(), "{case}");
                close(camera(&h).center, before.center);
                let released_last = if released_first == PointerButton::Primary {
                    PointerButton::Middle
                } else {
                    PointerButton::Primary
                };
                batch(
                    &mut h,
                    [
                        press(held, released_first, false),
                        Event::PointerMoved(held + vec2(8., -11.)),
                    ],
                );
                close(camera(&h).center, before.center);
                let final_at = held + vec2(-9., 14.);
                batch(&mut h, [Event::PointerMoved(final_at)]);
                batch(&mut h, [press(final_at, released_last, false)]);
                h.run();
                close(camera(&h).center, before.center);
                let s = &h.state().session;
                assert_eq!(s.map().dungeon(), &model, "{case}");
                assert_eq!(
                    (s.revision(), s.map().retained_undo_depth(), s.unsaved()),
                    (revision, undo_depth, dirty),
                    "{case}"
                );
                assert!(s.can_undo() && s.can_redo(), "{case}");
                assert_eq!(s.clipboard(), Some(&copy), "{case}");
                assert_eq!(s.orientation(), orientation, "{case}");
                assert_eq!(s.elevation, height, "{case}");
                assert_eq!(
                    h.state().canvas.selecting.selection(s.map_id()),
                    selection,
                    "{case}"
                );
                assert!(s.stroke().is_none(), "{case}");
                let at = frame.center();
                let end = at + vec2(23., -12.);
                h.hover_at(at);
                h.run();
                batch(&mut h, [press(at, PointerButton::Middle, true)]);
                batch(&mut h, [Event::PointerMoved(end)]);
                batch(&mut h, [press(end, PointerButton::Middle, false)]);
                h.run();
                close(camera(&h).center, before.center - (end - at) / before.zoom);
                choose(&mut h, "Move", MapMode::Move);
                let before = camera(&h);
                drag(&mut h, at, end);
                close(camera(&h).center, before.center - (end - at) / before.zoom);
                assert_eq!(h.state().session.map().dungeon(), &model, "{case}");
                assert_eq!(h.state().session.revision(), revision, "{case}");
            }
        }
    }
}

#[test]
fn changing_mode_does_not_revoke_middle_first_or_fresh_middle_after_primary_release() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, _, _) = workspace_scaled(root.path(), &[], vec2(1366., 768.), scale);
        choose(&mut h, "Move", MapMode::Move);
        clear_focus(&mut h);
        let model = h.state().session.map().dungeon().clone();
        let (frame, initial) = h.state().canvas.drawn.unwrap();
        let start = frame.center();
        let first = start + vec2(18., -10.);
        let second = start + vec2(33., 12.);
        let end = start - vec2(10., 14.);
        let brush_key = [true, false].map(|pressed| Event::Key {
            key: egui::Key::F,
            physical_key: Some(egui::Key::F),
            pressed,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        });
        h.hover_at(start);
        h.run();
        batch(&mut h, [press(start, PointerButton::Middle, true)]);
        batch(&mut h, [Event::PointerMoved(first)]);
        assert_eq!(h.ctx.dragged_id(), Some(egui::Id::new("map_canvas")));
        batch(
            &mut h,
            [primary_event(first, true), Event::PointerMoved(second)],
        );
        assert!(!h.state().canvas.move_active());
        close(
            camera(&h).center,
            initial.center - (second - start) / initial.zoom,
        );
        let mut events = brush_key.to_vec();
        events.push(Event::PointerMoved(end));
        batch(&mut h, events);
        assert_eq!(h.state().canvas.mode(), MapMode::Pencil);
        assert_eq!(h.ctx.dragged_id(), Some(egui::Id::new("map_canvas")));
        close(
            camera(&h).center,
            initial.center - (end - start) / initial.zoom,
        );
        batch(
            &mut h,
            [
                primary_event(end, false),
                press(end, PointerButton::Middle, false),
            ],
        );
        h.run();

        choose(&mut h, "Move", MapMode::Move);
        clear_focus(&mut h);
        h.hover_at(start);
        h.run();
        batch(&mut h, [primary_event(start, true)]);
        batch(&mut h, [Event::PointerMoved(first)]);
        assert!(h.state().canvas.move_active());
        let mut events = brush_key.to_vec();
        events.extend([
            primary_event(first, false),
            press(first, PointerButton::Middle, true),
        ]);
        batch(&mut h, events);
        assert_eq!(h.state().canvas.mode(), MapMode::Pencil);
        assert!(!h.state().canvas.move_active());
        // The release and actual fresh middle press may be coalesced by
        // egui. The following held motion must retain the fresh owner.
        let before = camera(&h);
        batch(&mut h, [Event::PointerMoved(second)]);
        assert_eq!(h.ctx.dragged_id(), Some(egui::Id::new("map_canvas")));
        close(
            camera(&h).center,
            before.center - (second - first) / before.zoom,
        );
        batch(&mut h, [press(second, PointerButton::Middle, false)]);
        h.run();
        assert_eq!(h.state().session.map().dungeon(), &model);
        assert_eq!(h.state().session.revision(), 0);
    }
}

#[test]
fn pointer_cancellation_preserves_the_original_independent_middle_drag() {
    for scale in [1., 1.5] {
        for first_release in [PointerButton::Primary, PointerButton::Middle] {
            let root = tempfile::tempdir().unwrap();
            let mut h = prepared(root.path(), scale);
            choose(&mut h, "Pointer", MapMode::Pointer);
            let tile = tile_center(&h, 0, 0);
            short_right_at(&mut h, tile);
            assert_eq!(h.state().inspected(), Some(Target::Tile(NodeId(1))));
            clear_focus(&mut h);
            let s = &h.state().session;
            let model = s.map().dungeon().clone();
            let revision = s.revision();
            let depth = s.map().retained_undo_depth();
            let copy = s.clipboard().unwrap().clone();
            let selected = h.state().canvas.selecting.selection(s.map_id());
            let (frame, before) = h.state().canvas.drawn.unwrap();
            let at = frame.center();
            let middle = at + vec2(24., -10.);
            let competitor = at + vec2(42., 13.);
            let transition = at + vec2(16., 28.);
            let continuation = at - vec2(13., 16.);
            h.hover_at(at);
            h.run();
            batch(&mut h, [press(at, PointerButton::Middle, true)]);
            batch(&mut h, [Event::PointerMoved(middle)]);
            assert_eq!(h.ctx.dragged_id(), Some(egui::Id::new("map_canvas")));
            close(
                camera(&h).center,
                before.center - (middle - at) / before.zoom,
            );
            let middle_view = camera(&h);
            // Unlike Move, Pointer still accepts the primary for the existing
            // Inspect click rules and temporarily reserves the camera.
            batch(
                &mut h,
                [primary_event(middle, true), Event::PointerMoved(competitor)],
            );
            assert!(h.state().canvas.non_pencil_primary_active());
            close(camera(&h).center, middle_view.center);
            assert_eq!(h.state().inspected(), Some(Target::Tile(NodeId(1))));
            let mut events = [true, false]
                .map(|pressed| Event::Key {
                    key: egui::Key::F,
                    physical_key: Some(egui::Key::F),
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::COMMAND,
                })
                .to_vec();
            events.push(Event::PointerMoved(transition));
            batch(&mut h, events);
            assert_eq!(h.state().canvas.mode(), MapMode::Pencil);
            assert!(!h.state().canvas.non_pencil_primary_active());
            assert_eq!(h.ctx.dragged_id(), Some(egui::Id::new("map_canvas")));
            close(
                camera(&h).center,
                middle_view.center - (transition - competitor) / middle_view.zoom,
            );
            batch(&mut h, [Event::PointerMoved(continuation)]);
            close(
                camera(&h).center,
                middle_view.center - (continuation - competitor) / middle_view.zoom,
            );
            // The genuine independent drag survives mode exit; egui's
            // normal any-button release behavior remains untouched.
            let last_release = if first_release == PointerButton::Primary {
                PointerButton::Middle
            } else {
                PointerButton::Primary
            };
            batch(&mut h, [press(continuation, first_release, false)]);
            batch(&mut h, [press(continuation, last_release, false)]);
            h.run();
            assert_eq!(h.state().session.map().dungeon(), &model);
            assert_eq!(h.state().session.revision(), revision);
            assert_eq!(h.state().session.map().retained_undo_depth(), depth);
            assert!(h.state().session.can_undo() && h.state().session.can_redo());
            assert_eq!(h.state().session.clipboard(), Some(&copy));
            assert_eq!(
                h.state()
                    .canvas
                    .selecting
                    .selection(h.state().session.map_id()),
                selected
            );
            assert_eq!(h.state().inspected(), Some(Target::Tile(NodeId(1))));
            let view = camera(&h);
            let end = at + vec2(-21., 16.);
            h.hover_at(at);
            h.run();
            batch(&mut h, [press(at, PointerButton::Middle, true)]);
            batch(&mut h, [Event::PointerMoved(end)]);
            batch(&mut h, [press(end, PointerButton::Middle, false)]);
            h.run();
            close(camera(&h).center, view.center - (end - at) / view.zoom);
        }
    }
}

#[test]
fn stale_middle_cannot_turn_a_latest_map_repress_into_a_divider_drag() {
    use egui::containers::panel::PanelState;
    for (scale, shortcut, split, middle_release) in [
        (1., false, false, "held"),
        (1.5, false, false, "held"),
        (1., true, false, "held"),
        (1.5, true, false, "held"),
        // The residue after a genuine old release must also survive a
        // separate native pass before the replacement map press.
        (1., false, true, "held"),
        // The old competing middle may release in the same pass. That
        // permits protective correction, not a logical fresh Move.
        (1., false, false, "primary first"),
        (1.5, false, false, "middle first"),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut h = prepared(root.path(), scale);
        choose(&mut h, "Move", MapMode::Move);
        clear_focus(&mut h);
        let s = &h.state().session;
        let model = s.map().dungeon().clone();
        let revision = s.revision();
        let depth = s.map().retained_undo_depth();
        let chosen = h.state().canvas.selecting.selection(s.map_id());
        let copy = s.clipboard().unwrap().clone();
        let id = egui::Id::new("right");
        let handle = id.with("__resize");
        let width = PanelState::load(&h.ctx, id).unwrap().size();
        assert!(width.x > 200.);
        let frame = h.state().canvas.drawn.unwrap().0;
        let at = frame.center();
        let first = at + vec2(-17., 15.);
        let release = first + vec2(6., 7.);
        let second = at - vec2(24., 10.);
        let handle_rect = h.ctx.read_response(handle).unwrap().interact_rect;
        let divider = pos2(handle_rect.center().x + 2., at.y - 40.);
        assert!(handle_rect.contains(divider) && !frame.contains(divider));
        let far = divider + vec2(23., 0.);
        let case = format!("{scale}× shortcut={shortcut} split={split} {middle_release}");
        h.hover_at(at);
        h.run();
        batch(&mut h, [primary_event(at, true)]);
        batch(
            &mut h,
            [
                press(at, PointerButton::Middle, true),
                Event::PointerMoved(first),
            ],
        );
        assert!(h.state().canvas.move_active(), "{case}");
        let before = camera(&h);
        let shortcut_events = [true, false].map(|pressed| Event::Key {
            key: egui::Key::M,
            physical_key: Some(egui::Key::M),
            pressed,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        });
        let mut events = Vec::new();
        if shortcut {
            events.extend(shortcut_events.clone());
        }
        events.push(Event::PointerMoved(release));
        if middle_release == "middle first" {
            events.push(press(release, PointerButton::Middle, false));
        }
        events.push(primary_event(release, false));
        if middle_release == "primary first" {
            events.push(press(release, PointerButton::Middle, false));
        }
        if split {
            batch(&mut h, std::mem::take(&mut events));
            assert!(!h.state().canvas.move_active(), "{case}");
        }
        events.extend([
            Event::PointerMoved(second),
            primary_event(second, true),
            Event::PointerMoved(divider),
        ]);
        batch(&mut h, events);
        assert!(!h.state().canvas.move_active(), "{case}");
        assert!(
            h.ctx.dragged_id().is_none(),
            "{case} refused latest press must not claim map or divider"
        );
        assert_ne!(h.ctx.drag_stopped_id(), Some(handle), "{case}");
        assert_eq!(
            PanelState::load(&h.ctx, id).unwrap().size(),
            width,
            "{case}"
        );
        let expected = if shortcut {
            assert_eq!(h.state().canvas.mode(), MapMode::Pencil, "{case}");
            assert_eq!(h.state().session.tool, Tool::Select, "{case}");
            before.center
        } else {
            assert_eq!(h.state().canvas.mode(), MapMode::Move, "{case}");
            // The old primary's real release displacement still belongs
            // to its completed drag, even though the new capture is denied.
            before.center - (release - first) / before.zoom
        };
        close(camera(&h).center, expected);
        batch(&mut h, [Event::PointerMoved(far)]);
        assert!(h.ctx.dragged_id().is_none(), "{case} next held motion");
        assert_ne!(h.ctx.drag_stopped_id(), Some(handle), "{case}");
        assert_eq!(
            PanelState::load(&h.ctx, id).unwrap().size(),
            width,
            "{case}"
        );
        close(camera(&h).center, expected);
        if middle_release != "held" {
            // The fresh primary was denied even though both earlier buttons
            // resolved. A genuine new foreign middle press while that denied
            // left remains held must not inherit a false map capture.
            h.hover_at(divider);
            h.run();
            // egui suppresses hover while another button is down; use
            // the real handle rectangle and an actual drag-ID witness.
            let handle_response = h.ctx.read_response(handle).unwrap();
            assert!(handle_response.interact_rect.contains(divider), "{case}");
            assert_eq!(
                h.ctx.layer_id_at(divider),
                Some(handle_response.layer_id),
                "{case}"
            );
            batch(&mut h, [press(divider, PointerButton::Middle, true)]);
            batch(&mut h, [Event::PointerMoved(far)]);
            assert_eq!(
                h.ctx.dragged_id(),
                Some(handle),
                "{case} actual foreign middle"
            );
            batch(&mut h, [press(far, PointerButton::Middle, false)]);
            batch(&mut h, [primary_event(far, false)]);
            h.run();
            assert!(
                PanelState::load(&h.ctx, id).unwrap().size().x < width.x - 10.,
                "{case}"
            );
            close(camera(&h).center, expected);
            assert_eq!(h.state().session.map().dungeon(), &model, "{case}");
            assert_eq!(h.state().session.revision(), revision, "{case}");
            assert_eq!(
                h.state().session.map().retained_undo_depth(),
                depth,
                "{case}"
            );
            assert!(h.state().session.can_undo() && h.state().session.can_redo());
            assert_eq!(
                h.state()
                    .canvas
                    .selecting
                    .selection(h.state().session.map_id()),
                chosen
            );
            assert_eq!(h.state().session.clipboard(), Some(&copy));
            let (new_frame, before) = h.state().canvas.drawn.unwrap();
            let start = new_frame.center();
            let end = start + vec2(18., 11.);
            drag(&mut h, start, end);
            close(
                camera(&h).center,
                before.center - (end - start) / before.zoom,
            );
            assert_eq!(h.state().session.map().dungeon(), &model, "{case}");
            assert_eq!(h.state().session.revision(), revision, "{case}");
            continue;
        }
        batch(&mut h, [primary_event(far, false)]);
        batch(&mut h, [press(far, PointerButton::Middle, false)]);
        h.run();
        close(camera(&h).center, expected);
        assert_eq!(
            PanelState::load(&h.ctx, id).unwrap().size(),
            width,
            "{case}"
        );
        assert_eq!(h.state().session.map().dungeon(), &model, "{case}");
        assert_eq!(h.state().session.revision(), revision, "{case}");
        assert_eq!(
            h.state().session.map().retained_undo_depth(),
            depth,
            "{case}"
        );
        assert_eq!(
            h.state()
                .canvas
                .selecting
                .selection(h.state().session.map_id()),
            chosen
        );
        assert_eq!(h.state().session.clipboard(), Some(&copy));
        assert!(h.state().session.can_undo() && h.state().session.can_redo());

        // The same chord, but the replacement really begins on a divider.
        // It must not be mistaken for a denied map press or lose its resize.
        choose(&mut h, "Move", MapMode::Move);
        clear_focus(&mut h);
        h.hover_at(at);
        h.run();
        batch(&mut h, [primary_event(at, true)]);
        batch(&mut h, [press(at, PointerButton::Middle, true)]);
        let before = camera(&h);
        let mut events = Vec::new();
        if shortcut {
            events.extend(shortcut_events);
        }
        events.extend([
            primary_event(at, false),
            Event::PointerMoved(divider),
            primary_event(divider, true),
        ]);
        batch(&mut h, events);
        batch(&mut h, [Event::PointerMoved(far)]);
        assert_eq!(h.ctx.dragged_id(), Some(handle), "{case} actual divider");
        batch(&mut h, [primary_event(far, false)]);
        batch(&mut h, [press(far, PointerButton::Middle, false)]);
        h.run();
        assert!(
            PanelState::load(&h.ctx, id).unwrap().size().x < width.x - 10.,
            "{case}"
        );
        close(camera(&h).center, before.center);
        assert_eq!(h.state().session.map().dungeon(), &model, "{case}");
        assert_eq!(h.state().session.revision(), revision, "{case}");
    }
}

#[test]
fn focused_mode_transitions_cancel_held_stroke_marquee_paste_move_and_pointer() {
    for scale in [1., 1.5] {
        for source in ["stroke", "marquee", "paste", "Move", "Pointer"] {
            // Both key/release orderings, a split release, and a new primary
            // press arriving behind the resolving release in the same pass.
            for timing in [
                "split",
                "key first",
                "release first",
                "release+press",
                "Enter first",
            ] {
                if timing == "Enter first" && source != "paste" {
                    continue;
                }
                let root = tempfile::tempdir().unwrap();
                let mut h = prepared(root.path(), scale);
                match source {
                    "stroke" | "Move" | "Pointer" => key(&mut h, Modifiers::COMMAND, egui::Key::F),
                    "paste" => key(&mut h, Modifiers::COMMAND, egui::Key::V),
                    _ => {}
                }
                if source == "Move" {
                    choose(&mut h, "Move", MapMode::Move);
                }
                if source == "Pointer" {
                    choose(&mut h, "Pointer", MapMode::Pointer);
                }
                let (label, expected) = match source {
                    "stroke" | "paste" => ("Pointer", MapMode::Pointer),
                    "marquee" => ("Move", MapMode::Move),
                    _ => ("Pencil", MapMode::Pencil),
                };
                mode(&h, label).focus();
                h.run();
                assert!(mode(&h, label).is_focused());
                let start = if source == "Pointer" {
                    tile_center(&h, 0, 0)
                } else {
                    tile_center(&h, 6, 0)
                };
                let end = if matches!(source, "Pointer" | "paste") {
                    start
                } else {
                    start - vec2(24., 10.)
                };
                let case = format!("{scale}× {source} {timing}");
                let s = &h.state().session;
                let model = s.map().dungeon().clone();
                let copy = s.clipboard().unwrap().clone();
                let revision = s.revision();
                let undo_depth = s.map().retained_undo_depth();
                let dirty = s.unsaved();
                let retained = s.tool;
                let elevation = s.elevation;
                let orientation = s.orientation();
                let selection = h.state().canvas.selecting.selection(s.map_id());
                let target = h.state().canvas.inspection.current(s);
                h.hover_at(start);
                h.run();
                batch(
                    &mut h,
                    [primary_event(start, true), Event::PointerMoved(end)],
                );
                match source {
                    "stroke" => assert!(h.state().session.stroke().is_some(), "{case}"),
                    "marquee" => assert!(h.state().canvas.selecting.marquee_active(), "{case}"),
                    "paste" => assert!(h.state().canvas.selecting.paste_pressed(), "{case}"),
                    "Move" => assert!(h.state().canvas.move_active(), "{case}"),
                    _ => {}
                }
                assert!(mode(&h, label).is_focused(), "{case}");
                let before_transition = camera(&h);
                let release = primary_event(end, false);
                let activation = if timing == "Enter first" {
                    egui::Key::Enter
                } else {
                    egui::Key::Space
                };
                let mut events = key_events(activation).to_vec();
                match timing {
                    "split" => {}
                    "key first" | "Enter first" => events.push(release),
                    "release first" => events.insert(0, release),
                    _ => {
                        events.push(release);
                        events.push(primary_event(end, true));
                    }
                }
                batch(&mut h, events);
                assert_eq!(h.state().canvas.mode(), expected, "{case}");
                if timing == "split" || timing == "release+press" {
                    batch(
                        &mut h,
                        [
                            Event::PointerMoved(end + vec2(0., 12.)),
                            primary_event(end + vec2(0., 12.), false),
                        ],
                    );
                }
                h.run();
                let s = &h.state().session;
                assert_eq!(s.map().dungeon(), &model, "{case}");
                assert_eq!(
                    (s.revision(), s.map().retained_undo_depth(), s.unsaved()),
                    (revision, undo_depth, dirty),
                    "{case}"
                );
                assert!(s.can_undo() && s.can_redo(), "{case}");
                assert_eq!(s.clipboard(), Some(&copy), "{case}");
                assert_eq!(s.orientation(), orientation, "{case}");
                assert_eq!((s.tool, s.elevation), (retained, elevation), "{case}");
                assert_eq!(
                    h.state().canvas.selecting.selection(s.map_id()),
                    selection,
                    "{case}"
                );
                assert_eq!(h.state().canvas.inspection.current(s), target, "{case}");
                assert!(
                    !h.state().canvas.selecting.pasting()
                        && !h.state().canvas.selecting.marquee_active()
                        && !h.state().canvas.selecting.paste_pressed()
                );
                assert!(s.stroke().is_none() && !h.state().canvas.move_active());
                close(camera(&h).center, before_transition.center);
                clear_focus(&mut h);

                // The cancelled release didn't poison the next valid gesture.
                match expected {
                    MapMode::Pencil => {
                        let cell = Cell::new(6, 0, 0);
                        assert!(model.at(cell).is_none(), "{case}");
                        let id = model.next_node_id().unwrap();
                        let expected = model.edited(&[Edit::Paint(id, cell)]).unwrap();
                        let at = tile_center(&h, 6, 0);
                        click(&mut h, at, PointerButton::Primary);
                        let s = &mut h.state_mut().session;
                        // The discarded Redo label is never recycled; prove one
                        // exact new transaction rather than revision + 1.
                        let painted_revision = s.revision();
                        assert!(painted_revision > revision, "{case}");
                        assert_eq!(s.map().dungeon(), &expected, "{case}");
                        assert_eq!(s.map().retained_undo_depth(), undo_depth + 1, "{case}");
                        assert!(!s.can_redo(), "{case}");
                        assert!(s.undo(), "{case}");
                        assert_eq!(s.revision(), revision, "{case}");
                        let mut old_with_high_water = model.records();
                        old_with_high_water.allocations = expected.records().allocations;
                        assert_eq!(s.map().dungeon().records(), old_with_high_water, "{case}");
                        assert_eq!(s.map().retained_undo_depth(), undo_depth, "{case}");
                        assert!(s.redo(), "{case}");
                        assert_eq!(s.revision(), painted_revision, "{case}");
                        assert_eq!(s.map().dungeon(), &expected, "{case}");
                    }
                    MapMode::Pointer => {
                        let at = tile_center(&h, 1, 0);
                        click(&mut h, at, PointerButton::Primary);
                        assert_eq!(
                            h.state().inspected(),
                            Some(Target::Tile(NodeId(2))),
                            "{case}"
                        );
                    }
                    MapMode::Move => {
                        let (frame, before) = h.state().canvas.drawn.unwrap();
                        let p = frame.center();
                        drag(&mut h, p, p + vec2(20., 12.));
                        close(
                            camera(&h).center,
                            before.center - vec2(20., 12.) / before.zoom,
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn focused_mode_fallback_only_recovers_plain_unambiguous_activation() {
    use egui::accesskit::{Action, ActionRequest, TreeId};
    let eligible = |events: Vec<Event>| {
        let ctx = egui::Context::default();
        let mut accepted = false;
        ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| {
                accepted = ui.input(crate::workspace::focused_mode_fallback_key);
            },
        )
        .drop_without_applying_deltas();
        accepted
    };
    let event_key = |key, modifiers, repeat| Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat,
        modifiers,
    };
    for key in [egui::Key::Space, egui::Key::Enter] {
        assert!(eligible(key_events(key).to_vec()), "{key:?}");
    }
    let space = key_events(egui::Key::Space);
    for (label, competing) in [
        ("Tab", event_key(egui::Key::Tab, Modifiers::NONE, false)),
        (
            "Shift Tab",
            event_key(egui::Key::Tab, Modifiers::SHIFT, false),
        ),
        (
            "Arrow",
            event_key(egui::Key::ArrowRight, Modifiers::NONE, false),
        ),
        (
            "focus request",
            Event::AccessKitActionRequest(ActionRequest {
                action: Action::Focus,
                target_node: egui::Id::new("another control").accesskit_id(),
                target_tree: TreeId::ROOT,
                data: None,
            }),
        ),
        (
            "addressed click",
            Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                target_node: egui::Id::new("another control").accesskit_id(),
                target_tree: TreeId::ROOT,
                data: None,
            }),
        ),
        ("IME", Event::Ime(egui::ImeEvent::Commit("0.3".into()))),
        ("text", Event::Text("x".into())),
        ("clipboard", Event::Paste("4".into())),
        (
            "middle chord",
            press(pos2(5., 5.), PointerButton::Middle, true),
        ),
        (
            "secondary chord",
            press(pos2(5., 5.), PointerButton::Secondary, true),
        ),
        ("focus loss", Event::WindowFocused(false)),
    ] {
        let mut events = vec![competing];
        events.extend(space.clone());
        assert!(!eligible(events), "{label}");
    }
    assert!(
        !eligible(vec![event_key(egui::Key::Space, Modifiers::CTRL, false)]),
        "modified Space"
    );

    // egui derives repeat from its held-key state, rather than trusting an
    // isolated raw repeat flag. Establish an actual earlier down first.
    let ctx = egui::Context::default();
    ctx.run_ui(
        egui::RawInput {
            events: vec![event_key(egui::Key::Enter, Modifiers::NONE, false)],
            ..Default::default()
        },
        |_| {},
    )
    .drop_without_applying_deltas();
    ctx.run_ui(
        egui::RawInput {
            events: vec![event_key(egui::Key::Enter, Modifiers::NONE, true)],
            ..Default::default()
        },
        |ui| {
            assert!(ui.input(|i| i.events.iter().any(|event| matches!(
                event,
                Event::Key {
                    key: egui::Key::Enter,
                    pressed: true,
                    repeat: true,
                    ..
                }
            ))));
            assert!(
                !ui.input(crate::workspace::focused_mode_fallback_key),
                "repeat Enter"
            );
        },
    )
    .drop_without_applying_deltas();
}

#[test]
fn focused_mode_fallback_leaves_foreign_release_and_transferred_focus_with_their_owner() {
    for transfer_focus in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, _, _) = workspace(root.path());
        choose(&mut h, "Pointer", MapMode::Pointer);
        mode(&h, "Pencil").focus();
        h.run();
        assert!(mode(&h, "Pencil").is_focused());
        let frame = h.state().canvas.drawn.unwrap().0;
        let at = if transfer_focus {
            tile_center(&h, 0, 0)
        } else {
            pos2(frame.center().x, frame.top() + 1.)
        };
        let end = if transfer_focus {
            at
        } else {
            at - vec2(0., 3.)
        };
        assert!(frame.contains(at));
        if !transfer_focus {
            assert!(!frame.contains(end));
        }
        let model = h.state().session.map().dungeon().clone();
        h.hover_at(at);
        h.run();
        let start = next_radial_time(&h);
        radial_frame(&mut h, start, vec![primary_event(at, true)]);
        assert!(h.state().canvas.non_pencil_primary_active());
        assert!(mode(&h, "Pencil").is_focused());
        if transfer_focus {
            // Genuine focus traversal, not a stale mode ID: an ordinary
            // accepted Zoom activation may own subsequent keys instead.
            h.get_by_role_and_label(Role::Button, "Zoom out").focus();
            h.input_mut().time = Some(start + 0.025);
            h.step();
            h.input_mut().time = None;
            assert!(h
                .get_by_role_and_label(Role::Button, "Zoom out")
                .is_focused());
        }
        let mut events = key_events(egui::Key::Space).to_vec();
        events.extend([Event::PointerMoved(end), primary_event(end, false)]);
        radial_frame(&mut h, start + 0.050, events);
        // This is deliberately a completed actual click, not a long drag that
        // would invoke the ordinary egui keyboard activation rules.
        assert!(h.ctx.input(|i| i.pointer.any_click()));
        h.run();
        assert_eq!(h.state().canvas.mode(), MapMode::Pointer);
        assert_eq!(h.state().session.map().dungeon(), &model);
        assert_eq!(h.state().session.revision(), 0);
        assert!(!h.state().canvas.non_pencil_primary_active());
    }
}

#[test]
fn sidebar_radial_shortcuts_and_outliner_use_the_same_mode_transitions() {
    let root = tempfile::tempdir().unwrap();
    let mut h = prepared(root.path(), 1.);
    let copy = h.state().session.clipboard().unwrap().clone();
    let model = h.state().session.map().dungeon().clone();
    let rev = h.state().session.revision();
    choose(&mut h, "Move", MapMode::Move);
    brush(&h, "Select").click();
    h.run();
    assert_eq!(
        (h.state().canvas.mode(), h.state().session.tool),
        (MapMode::Pencil, Tool::Select)
    );
    choose(&mut h, "Pointer", MapMode::Pointer);
    clear_focus(&mut h);
    key(&mut h, Modifiers::COMMAND, egui::Key::W);
    assert_eq!(
        (h.state().canvas.mode(), h.state().session.tool),
        (MapMode::Pencil, Tool::Wall)
    );
    choose(&mut h, "Move", MapMode::Move);
    let at = tile_center(&h, 0, 0);
    let start = next_radial_time(&h);
    radial_frame(
        &mut h,
        start,
        vec![Event::PointerMoved(at), right_event(at, true)],
    );
    radial_frame(&mut h, start + 0.250, vec![]);
    assert!(h.state().canvas.palette_open());
    let bounds = h.ctx.memory(|m| m.area_rect("quick_tools").unwrap());
    let select = crate::palette::brush_point(bounds, Tool::Select);
    radial_frame(
        &mut h,
        start + 0.300,
        vec![Event::PointerMoved(select), right_event(select, false)],
    );
    assert_eq!(
        (h.state().canvas.mode(), h.state().session.tool),
        (MapMode::Pencil, Tool::Select)
    );

    choose(&mut h, "Move", MapMode::Move);
    clear_focus(&mut h);
    let at = tile_center(&h, 0, 0);
    h.hover_at(at);
    h.run();
    key(&mut h, Modifiers::NONE, egui::Key::P);
    h.run();
    assert!(h.state().canvas.palette_open() && !h.state().canvas.right_active());
    let bounds = h.ctx.memory(|m| m.area_rect("quick_tools").unwrap());
    let node = h
        .get_all_by_role_and_label(Role::Button, "Erase")
        .into_iter()
        .find(|node| bounds.contains_rect(node.rect()))
        .expect("the currently displayed persistent Erase sector");
    let erase = node.rect().center();
    assert!(!node.accesskit_node().is_disabled());
    h.hover_at(erase);
    h.run();
    let start = next_radial_time(&h);
    radial_frame(
        &mut h,
        start,
        vec![Event::PointerMoved(erase), primary_event(erase, true)],
    );
    assert!(h.state().canvas.palette_open());
    assert_eq!(h.state().canvas.mode(), MapMode::Move);
    radial_frame(&mut h, start + 0.050, vec![primary_event(erase, false)]);
    h.run();
    assert!(!h.state().canvas.palette_open());
    assert_eq!(
        (h.state().canvas.mode(), h.state().session.tool),
        (MapMode::Pencil, Tool::Erase)
    );

    choose(&mut h, "Move", MapMode::Move);
    h.get_by_label("Outliner").click();
    h.run();
    assert_eq!(h.state().canvas.mode(), MapMode::Pointer);
    choose(&mut h, "Move", MapMode::Move);
    h.get_by_label("Tile Space #1   (0, 0)").click();
    h.run();
    assert_eq!(h.state().canvas.mode(), MapMode::Pointer);
    assert_eq!(h.state().inspected(), Some(Target::Tile(NodeId(1))));
    choose(&mut h, "Move", MapMode::Move);
    h.get_by_label("Map List").click();
    h.run();
    assert_eq!(h.state().canvas.mode(), MapMode::Pencil);
    choose(&mut h, "Pointer", MapMode::Pointer);
    clear_focus(&mut h);
    assert_eq!(h.state().session.clipboard(), Some(&copy));
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    assert!(h.state().canvas.selecting.pasting());
    assert_eq!(h.state().canvas.mode(), MapMode::Pencil);
    let at = tile_center(&h, 6, 0);
    let turns = h.state().session.orientation().turns;
    short_right_at(&mut h, at);
    assert_eq!(h.state().session.orientation().turns, (turns + 1) % 4);
    let rotated_copy = copy.rotated_clockwise();
    assert_ne!(rotated_copy, copy);
    assert_eq!(h.state().session.clipboard(), Some(&rotated_copy));
    let start = next_radial_time(&h);
    radial_frame(
        &mut h,
        start,
        vec![Event::PointerMoved(at), right_event(at, true)],
    );
    radial_frame(&mut h, start + 1.200, vec![]);
    assert!(!h.state().canvas.selecting.pasting());
    assert_eq!(h.state().canvas.mode(), MapMode::Pencil);
    let orientation = h.state().session.orientation();
    assert_eq!(h.state().session.clipboard(), Some(&rotated_copy));
    radial_frame(&mut h, start + 1.201, vec![right_event(at, false)]);
    assert_eq!(h.state().session.orientation(), orientation);
    assert_eq!(h.state().session.clipboard(), Some(&rotated_copy));
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    assert!(h.state().canvas.selecting.pasting());
    choose(&mut h, "Pencil", MapMode::Pencil);
    assert!(!h.state().canvas.selecting.pasting());
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    assert!(h.state().canvas.selecting.pasting());
    key(&mut h, Modifiers::NONE, egui::Key::Escape);
    assert!(!h.state().canvas.selecting.pasting());
    assert_eq!(h.state().session.clipboard(), Some(&rotated_copy));
    assert_eq!(h.state().session.map().dungeon(), &model);
    assert_eq!(h.state().session.revision(), rev);
    assert!(h.state().session.can_undo() && h.state().session.can_redo());
}

#[test]
fn move_respects_focus_modal_numeric_and_map_switch_owners_and_recovers() {
    for interruption in ["focus", "number", "menu", "dialog", "map", "escape"] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, hall, yard) = workspace(root.path());
        choose(&mut h, "Move", MapMode::Move);
        let model = h.state().session.map().dungeon().clone();
        let before = camera(&h);
        let at = h.state().canvas.drawn.unwrap().0.center();
        let end = at + vec2(24., 18.);
        match interruption {
            "number" => {
                begin_elevation_input(&mut h, "-");
                h.run();
            }
            "menu" => {
                h.get_by_label("Edit").click();
                h.run();
            }
            _ => {
                button(&mut h, at, PointerButton::Primary, true);
                assert!(h.state().canvas.move_active(), "{interruption}");
                match interruption {
                    "focus" => batch(
                        &mut h,
                        [Event::WindowFocused(false), Event::WindowFocused(true)],
                    ),
                    "escape" => key(&mut h, Modifiers::NONE, egui::Key::Escape),
                    "dialog" => {
                        let draft = h.state().keymap.edit();
                        h.state_mut().ask(Dialog::Shortcuts(draft));
                        h.run();
                    }
                    "map" => {
                        h.state_mut().open_from_list(yard);
                        h.run();
                    }
                    _ => unreachable!(),
                }
            }
        }
        if matches!(interruption, "number" | "menu") {
            batch(&mut h, [Event::PointerMoved(at), primary_event(at, true)]);
        }
        batch(
            &mut h,
            [Event::PointerMoved(end), primary_event(end, false)],
        );
        h.run();
        assert!(!h.state().canvas.move_active(), "{interruption}");
        // Restore the actual input owner, then use a fresh gesture.
        match interruption {
            "focus" => batch(&mut h, [Event::WindowFocused(true)]),
            "dialog" => {
                assert!(h.state().dialog.is_some());
                h.state_mut().dialog = None;
                h.run();
            }
            "map" => {
                h.get_by_label(&format!("{} · Hall", hall.0)).click();
                h.run();
            }
            _ => key(&mut h, Modifiers::NONE, egui::Key::Escape),
        }
        h.run();
        assert_eq!(h.state().session.map_id(), hall);
        assert_eq!(h.state().canvas.mode(), MapMode::Move);
        close(camera(&h).center, before.center);
        assert_eq!(h.state().session.map().dungeon(), &model);
        assert_eq!(h.state().session.revision(), 0);
        clear_focus(&mut h);
        let (frame, view) = h.state().canvas.drawn.unwrap();
        let p = frame.center();
        drag(&mut h, p, p + vec2(21., -8.));
        close(camera(&h).center, view.center - vec2(21., -8.) / view.zoom);
    }
}

#[test]
fn move_navigates_sparse_overview_and_brush_shortcut_claims_old_primary_batch() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) =
        workspace_with(root.path(), &[Edit::Paint(NodeId(7), Cell::new(400, 0, 0))]);
    choose(&mut h, "Move", MapMode::Move);
    h.state_mut().canvas.frame_map();
    h.run();
    let (frame, before) = h.state().canvas.drawn.unwrap();
    assert!(before.zoom < 2., "must be below the Pencil editing limit");
    let p = frame.center();
    let end = p + vec2(21., 7.);
    drag(&mut h, p, end);
    close(camera(&h).center, before.center - (end - p) / before.zoom);
    let model = h.state().session.map().dungeon().clone();
    h.state_mut().canvas.set_view(View::new(vec2(4., 1.), 40.));
    h.run();

    for before in [true, false] {
        choose(&mut h, "Move", MapMode::Move);
        clear_focus(&mut h);
        let frame = h.state().canvas.drawn.unwrap().0;
        let at = frame.center();
        let end = at + vec2(16., 22.);
        h.hover_at(at);
        h.run();
        let camera_before = camera(&h);
        let shortcut = [true, false].map(|pressed| Event::Key {
            key: egui::Key::M,
            physical_key: Some(egui::Key::M),
            pressed,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        });
        let gesture = [
            primary_event(at, true),
            Event::PointerMoved(end),
            primary_event(end, false),
        ];
        let mut events = Vec::new();
        if before {
            events.extend(shortcut.clone());
            events.extend(gesture);
        } else {
            events.extend(gesture);
            events.extend(shortcut);
        }
        batch(&mut h, events);
        h.run();
        assert_eq!(h.state().canvas.mode(), MapMode::Pencil);
        assert_eq!(h.state().session.tool, Tool::Select);
        assert!(!h.state().canvas.selecting.marquee_active());
        assert!(h
            .state()
            .canvas
            .selecting
            .selection(h.state().session.map_id())
            .is_none());
        close(camera(&h).center, camera_before.center);
        assert_eq!(h.state().session.map().dungeon(), &model);
        assert_eq!(h.state().session.revision(), 0);
    }
}
