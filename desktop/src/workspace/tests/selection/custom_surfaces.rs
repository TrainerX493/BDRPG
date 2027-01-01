//! #438, actual workspace routing through both native map-inspection gestures.
use super::*;
use crate::canvas::{MapMode, View};
use crate::inspect::Target;
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
use egui::{pos2, Pos2, Vec2};

fn surface(id: u64, min: [i64; 2], max: [i64; 2], ticks: i32) -> Edit {
    Edit::Layout(LayoutEdit::AddSurface(
        SurfaceId(id),
        Surface {
            min,
            max,
            level: Elevation::from_tenths(ticks).unwrap(),
        },
    ))
}

fn fixture(
    root: &std::path::Path,
    size: Vec2,
    scale: f32,
) -> (Harness<'static, Editor>, MapId, MapId) {
    let (mut h, hall, yard) = workspace_scaled(
        root,
        &[
            Edit::SetStart(Some(NodeId(1))),
            Edit::AddTransition(Transition {
                id: TransitionId(1),
                from: NodeId(1),
                to: NodeId(2),
                kind: TransitionKind::Portal,
            }),
            surface(1, [0, 0], [12, 4], 0),
            surface(2, [0, 0], [12, 4], 0),
            surface(3, [0, 0], [12, 4], 51),
            surface(4, [0, 0], [12, 4], 151),
            surface(5, [16, -3], [22, 5], 0),
            surface(6, [16, -3], [22, 5], 0),
        ],
        size,
        scale,
    );
    // The raised rectangles can intentionally obstruct ordinary Preview
    // routes. Suppress diagnostic markers in this picking test, as markers
    // retain their own (higher) Pointer precedence.
    h.state_mut().canvas.diagnostics.show_markers = false;
    h.run();
    for x in [8.5, 9.5] {
        h.state_mut().session.begin_stroke((x, 2.5));
        assert!(h.state_mut().session.finish_stroke().unwrap());
    }
    assert!(h.state_mut().session.undo());
    h.run();
    select_hall(&mut h);
    key(&mut h, Modifiers::COMMAND, egui::Key::C);
    assert!(h.state_mut().session.rotate_clipboard());
    brush(&h, "Wall").click();
    h.run();
    (h, hall, yard)
}

fn mode(h: &mut Harness<'_, Editor>, name: &str, expected: MapMode) {
    h.get_by_role_and_label(Role::Button, name).click();
    h.run();
    assert_eq!(h.state().canvas.mode(), expected);
}

fn locate(h: &Harness<'_, Editor>, world: Pos2) -> Pos2 {
    let (frame, view) = h.state().canvas.drawn.unwrap();
    let pos = view.to_screen(frame, world);
    assert!(frame.contains(pos), "{world:?} outside map {frame:?}");
    pos
}

fn center(h: &mut Harness<'_, Editor>) {
    h.state_mut()
        .canvas
        .set_view(View::new(vec2(2.0, 0.5), 32.));
    h.run();
}

fn batched_click(h: &mut Harness<'_, Editor>, at: Pos2, which: PointerButton) {
    h.input_mut().events.extend([
        Event::PointerMoved(at),
        Event::PointerButton {
            pos: at,
            button: which,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
        Event::PointerButton {
            pos: at,
            button: which,
            pressed: false,
            modifiers: Modifiers::NONE,
        },
    ]);
    h.step();
    h.run();
}

fn custom(id: u64) -> Target {
    Target::CustomSurface(SurfaceId(id))
}

#[test]
fn map_pointer_and_short_right_cycle_visible_surfaces_without_authoring() {
    for (size, scale) in [(vec2(1280., 720.), 1.), (vec2(1366., 768.), 1.5)] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, hall, yard) = fixture(root.path(), size, scale);
        let before = h.state().session.map().dungeon().clone();
        let revision = h.state().session.revision();
        let depth = h.state().session.map().retained_undo_depth();
        let saved = std::fs::read(h.state().session.directory().join("project.json")).unwrap();
        let selection = h.state().canvas.selecting.selection(hall).unwrap();
        let copy = h.state().session.clipboard().unwrap().clone();
        let orientation = h.state().session.orientation();
        mode(&mut h, "Pointer", MapMode::Pointer);
        center(&mut h);
        // At equal rank the ordinary floor/start/link keep their order;
        // independent coincident IDs are real pick targets after them.
        for (index, target) in [
            Target::Tile(NodeId(1)),
            Target::Start(NodeId(1)),
            Target::Link(TransitionId(1)),
            custom(1),
            custom(2),
            custom(3),
        ]
        .into_iter()
        .enumerate()
        {
            let at = locate(&h, pos2(0.5, 0.5));
            if index % 2 == 0 {
                click(&mut h, at, PointerButton::Primary);
            } else {
                batched_click(&mut h, at, PointerButton::Primary);
            }
            assert_eq!(h.state().inspected(), Some(target), "{scale}× {target:?}");
        }

        // Changing the visible candidate set starts a new cycle at the floor.
        h.get_by_label("View").click();
        h.run();
        h.get_by_label("Color by elevation").click();
        h.run();
        assert!(h.state().canvas.color_elevations);
        for target in [
            Target::Tile(NodeId(1)),
            Target::Start(NodeId(1)),
            Target::Link(TransitionId(1)),
            custom(1),
            custom(2),
            custom(3),
            custom(4),
        ] {
            let at = locate(&h, pos2(0.5, 0.5));
            click(&mut h, at, PointerButton::Primary);
            assert_eq!(h.state().inspected(), Some(target), "{scale}× {target:?}");
        }

        // Same numeric ID as the custom surface, but the nearby ordinary wall
        // must still win. The independent surface can be cycled afterwards.
        let edge_at = locate(&h, pos2(2.99, 0.5));
        click(&mut h, edge_at, PointerButton::Primary);
        assert_eq!(
            h.state().inspected(),
            Some(Target::Boundary(
                Cell::new(2, 0, 0).edge(Side::East),
                BoundaryId(1)
            ))
        );
        mode(&mut h, "Pencil", MapMode::Pencil);
        let at = locate(&h, pos2(4.5, 0.25));
        short_right_at(&mut h, at);
        assert_eq!(h.state().inspected(), Some(custom(5)));
        let at = locate(&h, pos2(4.5, 0.25));
        let start = next_radial_time(&h);
        radial_frame(
            &mut h,
            start,
            vec![
                Event::PointerMoved(at),
                right_event(at, true),
                right_event(at, false),
            ],
        );
        h.run();
        assert_eq!(h.state().inspected(), Some(custom(6)));
        assert_eq!(h.state().canvas.mode(), MapMode::Pencil);
        assert!(h.state().inventory.is_some());

        // Other maps cannot alias this target; tab return remembers the ID.
        h.state_mut().open_from_list(yard);
        h.run();
        assert_eq!(h.state().inspected(), None);
        h.state_mut().open_from_list(hall);
        h.run();
        assert_eq!(h.state().inspected(), Some(custom(6)));
        let check = |h: &Harness<'_, Editor>| {
            let e = h.state();
            assert_eq!(e.session.map().dungeon(), &before);
            assert_eq!(e.session.revision(), revision);
            assert_eq!(e.session.map().retained_undo_depth(), depth);
            assert!(e.session.can_undo() && e.session.can_redo() && e.session.unsaved());
            assert!(e.session.stroke().is_none());
            assert_eq!(e.session.tool, Tool::Wall);
            assert_eq!(e.session.elevation, Elevation::from_level(0));
            assert_eq!(e.canvas.selecting.selection(hall), Some(selection));
            assert_eq!(e.session.clipboard(), Some(&copy));
            assert_eq!(e.session.orientation(), orientation);
        };
        check(&h);
        assert!(h.state_mut().session.redo());
        h.run();
        assert_eq!(h.state().inspected(), Some(custom(6)));
        assert!(h.state_mut().session.undo());
        h.run();
        assert_eq!(h.state().inspected(), Some(custom(6)));
        check(&h);

        // Actual empty click clears, including immediately outside a footprint.
        mode(&mut h, "Pointer", MapMode::Pointer);
        let outside = locate(&h, pos2(5.51, 0.25));
        click(&mut h, outside, PointerButton::Primary);
        assert_eq!(h.state().inspected(), None);
        check(&h);
        assert_eq!(
            std::fs::read(h.state().session.directory().join("project.json")).unwrap(),
            saved
        );
    }
}

#[test]
fn stale_custom_presses_and_paste_right_clicks_do_not_select_a_surface() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, hall, yard) = fixture(root.path(), vec2(1366., 768.), 1.5);
    mode(&mut h, "Pointer", MapMode::Pointer);
    center(&mut h);
    let before = h.state().session.map().dungeon().clone();
    let revision = h.state().session.revision();
    let at = locate(&h, pos2(4.5, 0.25));

    // A held primary from a previous layer cannot select in the new one.
    button(&mut h, at, PointerButton::Primary, true);
    h.state_mut().canvas.color_elevations = true;
    h.run();
    button(&mut h, at, PointerButton::Primary, false);
    assert_eq!(h.state().inspected(), None);
    click(&mut h, at, PointerButton::Primary);
    assert_eq!(h.state().inspected(), Some(custom(5)));
    let outside = locate(&h, pos2(5.9, 0.25));
    click(&mut h, outside, PointerButton::Primary);
    assert_eq!(h.state().inspected(), None);

    // A foreign toolbar press released over the footprint is not a map pick.
    let foreign = h
        .get_by_role_and_label(Role::Button, "Move")
        .rect()
        .center();
    button(&mut h, foreign, PointerButton::Primary, true);
    button(&mut h, at, PointerButton::Primary, false);
    assert_eq!(h.state().inspected(), None);
    assert_eq!(h.state().canvas.mode(), MapMode::Pointer);

    // Returning the map to an earlier revision during a held press cannot
    // use its old footprint picture. A deliberate redo restores the fixture.
    button(&mut h, at, PointerButton::Primary, true);
    assert!(h.state_mut().session.undo());
    h.run();
    button(&mut h, at, PointerButton::Primary, false);
    assert_eq!(h.state().inspected(), None);
    assert!(h.state_mut().session.redo());
    h.run();
    assert_eq!(h.state().session.revision(), revision);
    assert_eq!(h.state().session.map().dungeon(), &before);

    // A map switch while the gesture is held invalidates that capture.
    let at = locate(&h, pos2(4.5, 0.25));
    button(&mut h, at, PointerButton::Primary, true);
    h.state_mut().open_from_list(yard);
    h.run();
    button(&mut h, at, PointerButton::Primary, false);
    assert_eq!(h.state().inspected(), None);
    h.state_mut().open_from_list(hall);
    h.run();
    assert_eq!(h.state().inspected(), None);
    let at = locate(&h, pos2(4.5, 0.25));

    // Refuse a release belonging to a different camera picture, even if the
    // screen coordinate still lies within the same authored rectangle.
    button(&mut h, at, PointerButton::Primary, true);
    let old_view = h.state().canvas.drawn.unwrap().1;
    h.state_mut()
        .canvas
        .set_view(View::new(old_view.center + vec2(0.1, 0.), old_view.zoom));
    h.run();
    button(&mut h, at, PointerButton::Primary, false);
    assert_eq!(h.state().inspected(), None);
    // Focus loss cancels the held primary instead of letting its release pick.
    let at = locate(&h, pos2(4.5, 0.25));
    button(&mut h, at, PointerButton::Primary, true);
    h.input_mut().events.push(Event::WindowFocused(false));
    h.run();
    h.input_mut().events.push(Event::WindowFocused(true));
    h.run();
    button(&mut h, at, PointerButton::Primary, false);
    assert_eq!(h.state().inspected(), None);

    // The secondary press must retain the visible picture as well.
    mode(&mut h, "Pencil", MapMode::Pencil);
    let at = locate(&h, pos2(4.5, 0.25));
    let start = next_radial_time(&h);
    radial_frame(
        &mut h,
        start,
        vec![Event::PointerMoved(at), right_event(at, true)],
    );
    h.state_mut().canvas.color_elevations = false;
    radial_frame(&mut h, start + 0.1, vec![]);
    radial_frame(&mut h, start + 0.2, vec![right_event(at, false)]);
    h.run();
    assert_eq!(h.state().inspected(), None);
    let at = locate(&h, pos2(4.5, 0.25));
    short_right_at(&mut h, at);
    assert_eq!(h.state().inspected(), Some(custom(5)));

    // Existing paste ownership wins: short right turns a copy, never picks.
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    assert!(h.state().canvas.selecting.pasting());
    let orientation = h.state().session.orientation();
    let inspected = h.state().inspected();
    let at = locate(&h, pos2(4.5, 0.25));
    short_right_at(&mut h, at);
    assert_ne!(h.state().session.orientation(), orientation);
    assert_eq!(h.state().inspected(), inspected);
    assert!(h.state().canvas.selecting.pasting());
    assert_eq!(h.state().session.map().dungeon(), &before);
    assert_eq!(h.state().session.revision(), revision);
    assert!(h.state().session.can_undo() && h.state().session.can_redo());
}
