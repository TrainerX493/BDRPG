use super::*;

use egui::{Event, Modifiers, MouseWheelUnit, PointerButton, Pos2, TouchPhase, Vec2};

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};

fn wheel(unit: MouseWheelUnit, delta: Vec2, modifiers: Modifiers) -> Event {
    Event::MouseWheel {
        unit,
        delta,
        phase: TouchPhase::Move,
        modifiers,
    }
}

fn map_view(root: &std::path::Path, size: Vec2, scale: f32) -> Harness<'static, Editor> {
    let mut editor = crate::shortcuts::tests::editor(root);
    editor
        .canvas
        .set_view(crate::canvas::View::new(vec2(3.5, -2.5), 40.0));
    let mut h = Harness::builder()
        .with_size(size / scale)
        .with_pixels_per_point(scale)
        .build_ui_state(show, editor);
    h.run();
    h
}

fn close(a: Pos2, b: Pos2) {
    assert!(a.distance(b) < 0.002, "expected {b:?}, got {a:?}");
}

#[test]
fn two_axis_scroll_pans_without_zoom_on_touchpad_and_mouse() {
    let root = tempfile::tempdir().unwrap();
    let mut h = map_view(root.path(), vec2(1366., 768.), 1.5);
    let anchor = h.state().canvas.drawn.unwrap().0.center() + vec2(73., -41.);
    let line = h.ctx.options(|o| o.input_options.line_scroll_speed);
    h.hover_at(anchor);
    h.run();

    for (unit, delta, modifiers, displacement) in [
        (
            MouseWheelUnit::Point,
            vec2(5.75, -3.25),
            Modifiers::NONE,
            vec2(5.75, -3.25),
        ),
        (
            MouseWheelUnit::Line,
            vec2(-0.5, 1.),
            Modifiers::NONE,
            line * vec2(-0.5, 1.),
        ),
        (
            MouseWheelUnit::Line,
            vec2(0., -1.),
            Modifiers::SHIFT,
            vec2(-line, 0.),
        ),
    ] {
        let (frame, before) = h.state().canvas.drawn.unwrap();
        let landmark = before.to_world(frame, anchor);
        h.event(wheel(unit, delta, modifiers));
        h.run_steps(24);
        let (frame, after) = h.state().canvas.drawn.unwrap();
        assert_eq!(after.zoom, before.zoom, "ordinary scroll must not zoom");
        close(after.to_screen(frame, landmark), anchor + displacement);
    }
    assert_eq!(h.state().session.revision(), 0);
    assert!(!h.state().session.unsaved());
}

#[test]
fn ctrl_scroll_anchors_at_cursor_without_panning() {
    let root = tempfile::tempdir().unwrap();
    let mut h = map_view(root.path(), vec2(1280., 720.), 1.);
    let (frame, before) = h.state().canvas.drawn.unwrap();
    let cursor = frame.center() + vec2(97., -59.);
    let landmark = before.to_world(frame, cursor);
    let speed = h.ctx.options(|o| o.input_options.scroll_zoom_speed);
    let delta = wheel(MouseWheelUnit::Point, vec2(0., 32.), CTRL);
    let factor = (32. * speed).exp();
    h.hover_at(cursor);
    h.run();
    h.event(delta.clone());
    h.run_steps(24);
    let (frame, after) = h.state().canvas.drawn.unwrap();
    assert!((after.zoom / before.zoom - factor).abs() < 0.001);
    close(after.to_screen(frame, landmark), cursor);

    // A pan and a Ctrl-scroll can land in one pass. Neither contributes to the other.
    let pan = vec2(5.5, -2.5);
    let plain = wheel(MouseWheelUnit::Point, pan, Modifiers::NONE);
    for events in [
        [plain.clone(), delta.clone()],
        [delta.clone(), plain.clone()],
    ] {
        let (frame, before) = h.state().canvas.drawn.unwrap();
        let landmark = before.to_world(frame, cursor - pan);
        h.input_mut().events.extend(events);
        h.run_steps(24);
        let (frame, after) = h.state().canvas.drawn.unwrap();
        assert!((after.zoom / before.zoom - factor).abs() < 0.001);
        close(after.to_screen(frame, landmark), cursor);
    }
    assert_eq!(h.state().session.revision(), 0);
    assert!(!h.state().session.unsaved());
}

#[test]
fn zoom_buttons_are_accessible_centered_and_do_not_edit_at_both_scales() {
    for scale in [1., 1.5] {
        for size in [vec2(1280., 720.), vec2(1366., 768.)] {
            let root = tempfile::tempdir().unwrap();
            let mut h = map_view(root.path(), size, scale);
            let (frame, before) = h.state().canvas.drawn.unwrap();
            let input = h.get_by_role(Role::SpinButton).rect();
            let zoom_in = h.get_by_role_and_label(Role::Button, "Zoom in");
            let zoom_out = h.get_by_role_and_label(Role::Button, "Zoom out");
            for rect in [zoom_in.rect(), zoom_out.rect()] {
                assert!(frame.left() <= rect.left() && rect.right() <= frame.right());
                assert!(0. < rect.top() && rect.bottom() <= frame.top());
                assert!(!rect.intersects(input), "{scale}x: {rect:?} / {input:?}");
            }
            assert!(zoom_in.rect().right() < zoom_out.rect().left());
            let active = h.state().session.map_id();
            let map_count = h.state().session.project().maps().len();
            zoom_in.click();
            h.run();
            let (next, larger) = h.state().canvas.drawn.unwrap();
            assert_eq!(next, frame);
            assert_eq!(larger.center, before.center);
            assert!(larger.zoom > before.zoom);

            h.get_by_role_and_label(Role::Button, "Zoom out").click();
            h.run();
            let (next, restored) = h.state().canvas.drawn.unwrap();
            assert_eq!(next, frame);
            assert_eq!(restored.center, before.center);
            assert!((restored.zoom - before.zoom).abs() < 0.001);
            assert_eq!(h.state().session.map_id(), active);
            assert_eq!(h.state().session.project().maps().len(), map_count);
            assert_eq!(h.state().session.revision(), 0);
            assert!(h.state().session.stroke().is_none());
            assert!(!h.state().session.unsaved());
            assert!(h.state().renaming.is_none());
        }
    }
}

#[test]
fn map_tabs_and_popup_keep_their_input_separate_from_map_navigation() {
    let root = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(root.path());
    let first = editor.session.map_id();
    for _ in 2..=8 {
        let id = editor.session.add_map("Hall").unwrap();
        editor.open_from_list(id);
    }
    editor.open_from_list(first);
    let mut h = Harness::builder()
        .with_size(vec2(1366., 768.) / 1.5)
        .with_pixels_per_point(1.5)
        .build_ui_state(show, editor);
    h.run();

    let (frame, before) = h.state().canvas.drawn.unwrap();
    let first_title = "1 · Map 1";
    h.get_by_role_and_label(Role::Button, first_title).hover();
    h.run();
    h.event(wheel(
        MouseWheelUnit::Point,
        vec2(-360., 0.),
        Modifiers::NONE,
    ));
    h.run_steps(24);
    assert!(h
        .query_by_role_and_label(Role::Button, first_title)
        .is_none_or(|tab| tab.rect().right() <= frame.left()));
    let (next, after) = h.state().canvas.drawn.unwrap();
    assert_eq!(
        (next, after.center, after.zoom),
        (frame, before.center, before.zoom)
    );
    let fourth = h.get_by_role_and_label(Role::Button, "4 · Hall");
    assert!(frame.x_range().contains(fourth.rect().center().x));
    fourth.click();
    h.run();
    assert_eq!(h.state().session.map_id(), MapId(4));

    let (frame, before) = h.state().canvas.drawn.unwrap();
    let pos = frame.center();
    h.hover_at(pos);
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    h.run();
    assert!(h.state().canvas.palette_open());
    h.hover_at(frame.right_bottom() - vec2(12., 12.));
    h.event(wheel(MouseWheelUnit::Point, vec2(6., 3.), Modifiers::NONE));
    h.event(wheel(MouseWheelUnit::Point, vec2(0., 20.), CTRL));
    h.run_steps(24);
    let (next, after) = h.state().canvas.drawn.unwrap();
    assert_eq!(
        (next, after.center, after.zoom),
        (frame, before.center, before.zoom)
    );

    // The first outside click dismisses the palette; it must not zoom or pick a tab.
    h.get_by_role_and_label(Role::Button, "Zoom in").click();
    h.run();
    assert!(!h.state().canvas.palette_open());
    let after = h.state().canvas.drawn.unwrap().1;
    assert_eq!((after.center, after.zoom), (before.center, before.zoom));
    assert_eq!(h.state().session.map_id(), MapId(4));
    assert_eq!(h.state().session.revision(), 0);
}

/// Switching brushes, or a brush's own settings, leaves the Map View's top edge where it was
/// (#228). The bar keeps the tallest brush's height, so the tallest adds no space of its own.
#[test]
fn switching_brushes_leaves_the_map_view_top_where_it_was() {
    let names: Vec<&str> = BRUSHES.iter().map(|(_, _, name, _)| *name).collect();
    // Physical size and display scale. The widest fits every brush on one line.
    for (size, scale) in [
        (vec2(1280., 720.), 1.),
        (vec2(1366., 768.), 1.),
        (vec2(1920., 1080.), 1.5),
        (vec2(1366., 768.), 1.5),
        (vec2(2560., 1440.), 1.),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut h = map_view(root.path(), size, scale);
        let mut tops = Vec::new();
        let mut reserved = Vec::new();
        for (shape, range) in [(BrushShape::Freehand, false), (BrushShape::Rectangle, true)] {
            h.state_mut().session.brush_shape = shape;
            h.state_mut().canvas.selecting.range =
                range.then_some((Elevation::from_level(0), Elevation::from_level(1)));
            for name in &names {
                brush(&h, name).click();
                h.run();
                tops.push((*name, h.state().canvas.drawn.unwrap().0.top()));
                reserved.push(h.state().options_bar.reserved);
            }
        }
        // Inspect shows a shorter bar of its own.
        h.state_mut().canvas.inspection.picking = true;
        h.run();
        tops.push(("Inspect", h.state().canvas.drawn.unwrap().0.top()));
        let first = tops[0].1;
        for (name, top) in &tops {
            assert!(
                (top - first).abs() < 0.01,
                "{size:?} at {scale}×: {name} put the Map View top at {top}, Floor at {first}"
            );
        }
        let least = reserved.iter().copied().fold(f32::INFINITY, f32::min);
        assert!(
            least < 0.01,
            "{size:?} at {scale}×: the tallest brush added {least} pt"
        );
        if size.x / scale >= 2000. {
            assert!(
                reserved.iter().all(|r| *r < 0.01),
                "every brush fits one line here, so none needs space: {reserved:?}"
            );
        }
    }
}
