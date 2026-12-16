use super::*;

use bdrpg::spatial::Cell;
use egui::{Event, Modifiers, MouseWheelUnit, PointerButton, TouchPhase};

#[derive(Debug, Clone, Copy)]
enum ScrollTiming {
    WhileHeld,
    WithRelease,
    EntireClick,
}

fn verify_inspect_click(timing: ScrollTiming) {
    let root = tempfile::tempdir().unwrap();
    let mut session = Session::create(&root.path().join("map")).unwrap();
    let keys =
        crate::shortcuts::Keymap::from_path(Ok(root.path().join("keys.conf")), session.directory());
    session.begin_stroke((0.5, 0.5));
    session.extend_stroke((1.5, 0.5));
    assert!(session.finish_stroke().unwrap());
    session.save().unwrap();
    let map = session.map().dungeon();
    assert_eq!(map.floors().len(), 2);
    let west = Target::Tile(map.at(Cell::new(0, 0, 0)).unwrap());
    let east = Target::Tile(map.at(Cell::new(1, 0, 0)).unwrap());
    assert_ne!(west, east);
    let revision = session.revision();

    for zoom in [40.0, 1.25] {
        let mut canvas = Canvas::new(Some(View {
            center: vec2(1., 0.5),
            zoom,
            min_zoom: zoom.min(MIN_ZOOM),
        }));
        canvas.inspection.set_picking(true);
        let ctx = egui::Context::default();
        let frame = |canvas: &mut Canvas, session: &mut Session, events| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(840., 600.))),
                events,
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                canvas.show(ui, session, &mut None, &keys, false, None);
            })
            .drop_without_applying_deltas();
            canvas.drawn.unwrap()
        };
        let (rect, before) = frame(&mut canvas, &mut session, vec![]);
        let cursor = before.to_screen(rect, pos2(0.5, 0.5));
        frame(&mut canvas, &mut session, vec![Event::PointerMoved(cursor)]);
        let button = |pressed| Event::PointerButton {
            pos: cursor,
            pressed,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        };
        // If accepted, this pan moves the east tile exactly under the west tile's old cursor.
        let wheel = Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(-zoom, 0.0),
            phase: TouchPhase::Move,
            modifiers: Modifiers::NONE,
        };

        let (after_rect, after) = match timing {
            ScrollTiming::WhileHeld => {
                frame(&mut canvas, &mut session, vec![button(true)]);
                frame(&mut canvas, &mut session, vec![wheel.clone()]);
                frame(&mut canvas, &mut session, vec![button(false)])
            }
            ScrollTiming::WithRelease => {
                frame(&mut canvas, &mut session, vec![button(true)]);
                frame(
                    &mut canvas,
                    &mut session,
                    vec![button(false), wheel.clone()],
                )
            }
            ScrollTiming::EntireClick => frame(
                &mut canvas,
                &mut session,
                vec![button(true), wheel.clone(), button(false)],
            ),
        };
        assert_eq!(
            canvas.inspection.current(&session),
            Some(west),
            "{timing:?} at {zoom}: wheel redirected the Inspect click",
        );
        assert_eq!(
            (after_rect, after.center, after.zoom),
            (rect, before.center, before.zoom)
        );

        // Scrolling without an Inspect press must still pan, even below painting zoom.
        let (after_rect, panned) = frame(&mut canvas, &mut session, vec![wheel]);
        assert_eq!(after_rect, rect);
        assert_eq!(panned.zoom, before.zoom);
        assert_eq!(panned.center, before.center + vec2(1.0, 0.0));
        frame(&mut canvas, &mut session, vec![button(true), button(false)]);
        assert_eq!(canvas.inspection.current(&session), Some(east));
        assert_eq!(session.revision(), revision);
        assert!(session.stroke().is_none());
        assert!(!session.unsaved());
    }
}

#[test]
fn held_inspect_press_owns_view_until_release() {
    verify_inspect_click(ScrollTiming::WhileHeld);
}

#[test]
fn inspect_release_is_not_retargeted_by_same_pass_scroll() {
    verify_inspect_click(ScrollTiming::WithRelease);
}

#[test]
fn click_and_scroll_in_one_pass_are_safe_even_at_overview_zoom() {
    verify_inspect_click(ScrollTiming::EntireClick);
}
