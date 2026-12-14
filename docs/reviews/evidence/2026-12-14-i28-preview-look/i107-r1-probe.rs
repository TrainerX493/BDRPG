// Append to desktop/src/preview/panel/tests/native.rs in an isolated copy of the reviewed revision.
mod i107_r1 {
    use super::*;
    use bevy::input::mouse::{MouseButton, MouseButtonInput};
    use bevy::window::{CursorLeft, CursorMoved};
    use bevy_egui::egui::{pos2, vec2, Pos2, Shape};
    use bevy_egui::input::write_pointer_moved_and_button_messages_system;
    use bevy_egui::EguiContext;

    // Exercise the same window-event to egui translation as the native app, with no OS window.
    fn wire(p: &mut Preview) {
        p.app.add_systems(
            PreUpdate,
            write_pointer_moved_and_button_messages_system.in_set(EguiInputSet::FocusContext),
        );
        let world = p.app.world_mut();
        world
            .resource_mut::<WindowToEguiContextMap>()
            .window_to_contexts
            .entry(p.window)
            .or_default()
            .insert(p.camera);
        world
            .get_mut::<Window>(p.window)
            .unwrap()
            .resolution
            .set(1280., 720.);
        p.step([]);
    }

    fn moved(window: Entity, at: Pos2) -> WindowEvent {
        WindowEvent::CursorMoved(CursorMoved {
            window,
            position: bevy::math::Vec2::new(at.x, at.y),
            delta: None,
        })
    }

    fn left(window: Entity, state: ButtonState) -> WindowEvent {
        WindowEvent::MouseButtonInput(MouseButtonInput {
            window,
            state,
            button: MouseButton::Left,
        })
    }

    fn batch(p: &mut Preview, events: impl IntoIterator<Item = WindowEvent>) {
        let events: Vec<_> = events.into_iter().collect();
        let mut window = p.app.world_mut().get_mut::<Window>(p.window).unwrap();
        for event in &events {
            match event {
                WindowEvent::CursorMoved(m) => window.set_cursor_position(Some(m.position)),
                WindowEvent::CursorLeft(_) => window.set_cursor_position(None),
                _ => {}
            }
        }
        p.step(events);
    }

    fn marker(p: &Preview) -> [Pos2; 2] {
        let mut lines = p.shapes.iter().filter_map(|shape| match &shape.shape {
            Shape::LineSegment { points, stroke }
                if stroke.color == egui::Color32::from_rgb(255, 212, 116) && stroke.width == 3. =>
            {
                Some(*points)
            }
            _ => None,
        });
        let arrow = lines.next().unwrap();
        assert_eq!(lines.next(), None);
        arrow
    }

    fn dimensions(p: &mut Preview, width: f32, height: f32) {
        use egui::containers::panel::PanelState;
        let mut ec = p.app.world_mut().get_mut::<EguiContext>(p.camera).unwrap();
        let ctx = ec.get_mut();
        for (id, horizontal, n) in [("right", true, width), ("preview_playing", false, height)] {
            let mut state = PanelState::load(ctx, id.into()).unwrap();
            if horizontal {
                state.outer_rect.set_width(n)
            } else {
                state.outer_rect.set_height(n)
            }
            ctx.data_mut(|d| d.insert_persisted(id.into(), state));
        }
        p.step([]);
        p.step([]);
    }

    #[test]
    fn widths_marker_look_and_release() {
        let (root, mut p) = launched();
        wire(&mut p);
        let window = p.window;
        let manifest = root.path().join("project.json");
        let bytes = std::fs::read(&manifest).unwrap();
        let mut widths = vec![];
        for (w, h) in [(170., 180.), (230., 225.), (480., 370.), (480., 150.)] {
            dimensions(&mut p, w, h);
            let image = p.image();
            widths.push(image.width());
            let front = p.walk().pose;
            let actor = p.walk().player;
            let arrow = marker(&p);
            let revision = p.editor().session.revision();
            let selection = p.editor().canvas.inspection.current(&p.editor().session);
            let tool = p.editor().session.tool;
            let a = image.center();
            batch(
                &mut p,
                [
                    moved(window, a),
                    left(window, Pressed),
                    left(window, Released),
                ],
            );
            assert_eq!(p.rendered(), front);
            // Below the image, then inside: the last event alone must not decide ownership.
            let below = image.center_bottom() + vec2(0., 7.);
            batch(
                &mut p,
                [
                    moved(window, below),
                    left(window, Pressed),
                    moved(window, a + vec2(34., 0.)),
                ],
            );
            assert_eq!(p.rendered(), front);
            batch(&mut p, [left(window, Released)]);
            batch(
                &mut p,
                [
                    moved(window, a),
                    left(window, Pressed),
                    moved(window, below),
                ],
            );
            assert_eq!(p.rendered(), front);
            let texture = p.walk().view.image.as_ref().unwrap().1.id();
            for frac in [-0.95, -0.5, -0.25, 0.0, 0.25, 0.5, 0.0] {
                let to = below + vec2(frac * image.width(), 0.);
                assert!((0.0..1280.).contains(&to.x));
                batch(&mut p, [moved(window, to)]);
                let degrees = (p.rendered().yaw - front.yaw).to_degrees();
                let target = f64::from((frac * 120.).clamp(-60., 60.));
                // A texture quad and the hit rectangle may differ by a subpixel at narrow sizes.
                assert!(
                    (degrees - target).abs() < 0.2,
                    "{image:?} {frac} {degrees} wanted {target}"
                );
                assert_eq!(p.rendered().eye, front.eye);
                assert_eq!(p.walk().pose, front);
                assert_eq!(p.walk().player, actor);
                assert_eq!(p.walk().view.image.as_ref().unwrap().1.id(), texture);
                assert_eq!(marker(&p), arrow);
                let e = p.editor();
                let s = &e.session;
                assert_eq!(s.revision(), revision);
                assert_eq!(e.canvas.inspection.current(s), selection);
                assert_eq!(s.tool, tool);
                assert!(!s.unsaved() && !s.can_undo() && !s.can_redo() && s.stroke().is_none());
            }
            batch(
                &mut p,
                [moved(window, below - vec2(40., 0.)), left(window, Released)],
            );
            assert_eq!(p.rendered(), front);
            assert_eq!(p.walk().player, actor);
            assert_eq!(marker(&p), arrow);
            batch(
                &mut p,
                [p_key_right(window, Pressed), p_key_right(window, Released)],
            );
            p.step([]);
        }
        assert!(
            widths.iter().copied().reduce(f32::max).unwrap()
                > 2. * widths.iter().copied().reduce(f32::min).unwrap()
        );
        eprintln!("resized widths {widths:?}; four headings; marker, eye, texture, revision, selection, tool and history stable");
        p.step([p.up(Pressed), p.up(Released)]);
        assert_eq!(p.node(), 2);
        assert_eq!(p.walk().player.facing, bdrpg::spatial::Side::North);
        assert_eq!(std::fs::read(manifest).unwrap(), bytes);
    }

    fn p_key_right(window: Entity, state: ButtonState) -> WindowEvent {
        WindowEvent::KeyboardInput(KeyboardInput {
            key_code: KeyCode::ArrowRight,
            logical_key: Key::ArrowRight,
            state,
            window,
            repeat: false,
            text: None,
        })
    }

    #[test]
    fn held_run_and_recovery() {
        let root = tempfile::tempdir().unwrap();
        let config = tempfile::tempdir().unwrap();
        let path = config.path().join("shortcuts.conf");
        std::fs::write(&path, "Preview run=J\n").unwrap();
        let mut e = run_hall(root.path());
        e.keymap = crate::shortcuts::Keymap::from_path(Ok(path), e.session.directory());
        let mut p = Preview::new(e);
        wire(&mut p);
        p.click("Play");
        let window = p.window;
        let j = || Key::Character("j".into());
        let jog = p.key(KeyCode::KeyJ, j(), Pressed);
        p.step([jog.clone()]);
        assert_eq!(p.node(), 2);
        assert!(p.walk().run_held);
        let at = p.image().center();
        let side = at - vec2(48., 0.);
        batch(
            &mut p,
            [
                moved(window, at),
                left(window, Pressed),
                moved(window, side),
            ],
        );
        assert!(!p.walk().run_held);
        assert!(p.rendered().yaw < 0.);
        p.step([p.repeat(KeyCode::KeyJ, j())]);
        p.step([p_key_right(window, Pressed), p_key_right(window, Released)]);
        assert_eq!(p.node(), 2);
        assert_eq!(p.walk().player.facing, bdrpg::spatial::Side::North);
        batch(&mut p, [left(window, Released)]);
        assert_eq!(p.rendered(), p.walk().pose);
        for _ in 0..3 {
            p.step([p.repeat(KeyCode::KeyJ, j())]);
        }
        assert_eq!(p.node(), 2);
        p.step([p.key(KeyCode::KeyJ, j(), Released), jog]);
        assert_eq!(p.node(), 3);
        assert!(p.walk().run_held);
    }

    #[test]
    fn interruptions_and_press_origin() {
        for which in [
            "tab",
            "esc",
            "keyboard blur",
            "window blur",
            "leave",
            "gone",
            "another button",
            "pause",
        ] {
            let (_root, mut p) = launched();
            wire(&mut p);
            let window = p.window;
            let at = p.image().center();
            let side = at + vec2(30., 0.);
            let front = p.walk().pose;
            batch(
                &mut p,
                [
                    moved(window, at),
                    left(window, Pressed),
                    moved(window, side),
                ],
            );
            assert!(p.rendered().yaw > 0.);
            match which {
                "tab" => p.step([
                    p.key(KeyCode::Tab, Key::Tab, Pressed),
                    p.key(KeyCode::Tab, Key::Tab, Released),
                ]),
                "esc" => p.step([
                    p.key(KeyCode::Escape, Key::Escape, Pressed),
                    p.key(KeyCode::Escape, Key::Escape, Released),
                ]),
                "keyboard blur" => p.step([WindowEvent::KeyboardFocusLost(KeyboardFocusLost)]),
                "window blur" => {
                    p.step([false, true].map(|focused| {
                        WindowEvent::WindowFocused(WindowFocused { window, focused })
                    }))
                }
                "leave" => batch(
                    &mut p,
                    [
                        WindowEvent::CursorLeft(CursorLeft { window }),
                        moved(window, side),
                    ],
                ),
                "gone" => p.pointer([egui::Event::PointerGone, egui::Event::PointerMoved(side)]),
                "another button" => p.step([WindowEvent::MouseButtonInput(MouseButtonInput {
                    window,
                    state: Pressed,
                    button: MouseButton::Forward,
                })]),
                _ => {
                    p.app.world_mut().resource_mut::<Editor>().play.pause();
                    p.step([]);
                }
            }
            assert_eq!(p.rendered(), front, "{which}");
            if which == "another button" {
                p.step([WindowEvent::MouseButtonInput(MouseButtonInput {
                    window,
                    state: Released,
                    button: MouseButton::Forward,
                })]);
            }
            batch(&mut p, [moved(window, at - vec2(36., 0.))]);
            assert_eq!(p.rendered(), front, "{which}");
            batch(&mut p, [left(window, Released)]);
            if matches!(which, "window blur" | "keyboard blur" | "pause") {
                assert!(p.walk().paused);
                p.click("Resume");
            }
            batch(
                &mut p,
                [
                    moved(window, at),
                    left(window, Pressed),
                    moved(window, side),
                ],
            );
            assert!(p.rendered().yaw > 0., "{which}");
            batch(&mut p, [left(window, Released)]);
        }
    }

    #[test]
    fn bounds_without_cursorleft() {
        let (_root, mut p) = launched();
        wire(&mut p);
        let window = p.window;
        let at = p.image().center();
        let front = p.walk().pose;
        let side = at + vec2(27., 0.);
        batch(
            &mut p,
            [
                moved(window, at),
                left(window, Pressed),
                moved(window, side),
            ],
        );
        assert!(p.rendered().yaw > 0.);
        let beyond = pos2(1290., at.y);
        assert_eq!(p.app.world().get::<Window>(window).unwrap().width(), 1280.);
        batch(&mut p, [moved(window, beyond)]);
        assert!(p
            .app
            .world()
            .get::<Window>(window)
            .unwrap()
            .cursor_position()
            .is_none());
        let outside = p.rendered();
        batch(&mut p, [moved(window, side)]);
        let reentry = p.rendered();
        batch(&mut p, [left(window, Released)]);
        eprintln!("window 1280x720; start={at:?}, held at {beyond:?}: {:.3} deg; returned to {side:?} while held: {:.3} deg; released: {:.3} deg",
            outside.yaw.to_degrees(), reentry.yaw.to_degrees(),p.rendered().yaw.to_degrees());
        assert_eq!(p.rendered(), front);
        assert_eq!(
            (outside, reentry),
            (front, front),
            "leaving the window must cancel until a new press"
        );
    }

    #[test]
    fn leave_and_return_in_one_batch() {
        let (_root, mut p) = launched();
        wire(&mut p);
        let window = p.window;
        let at = p.image().center();
        let front = p.walk().pose;
        let side = at + vec2(27., 0.);
        let beyond = pos2(1290., at.y);
        batch(
            &mut p,
            [
                moved(window, at),
                left(window, Pressed),
                moved(window, side),
            ],
        );
        assert!(p.rendered().yaw > 0.);
        batch(&mut p, [moved(window, beyond), moved(window, side)]);
        let returned = p.rendered();
        batch(&mut p, [moved(window, at - vec2(44., 0.))]);
        let later = p.rendered();
        batch(&mut p, [left(window, Released)]);
        eprintln!("out/back in one batch: {:.3} deg; still held on next frame: {:.3} deg; released: {:.3} deg",
            returned.yaw.to_degrees(),later.yaw.to_degrees(),p.rendered().yaw.to_degrees());
        assert_eq!(p.rendered(), front);
        assert_eq!(
            (returned, later),
            (front, front),
            "an out-and-back batch must cancel too"
        );
    }

    fn abbey() -> (std::path::PathBuf, Editor) {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../i107-r1-abbey");
        let editor = Editor::new(
            editor_model::Session::open(&root, None).unwrap(),
            crate::shortcuts::Keymap::for_capture(),
            None,
            None,
        );
        (root.join("project.json"), editor)
    }

    #[test]
    fn doorway_status_is_not_a_window_exit() {
        let (file, e) = abbey();
        let mut p = Preview::new(e);
        wire(&mut p);
        let original = std::fs::read(&file).unwrap();
        p.click("Play");
        assert_eq!(p.node(), 288);
        for dest in [265, 242] {
            p.step([p.up(Pressed), p.up(Released)]);
            p.step([]);
            p.step([]);
            assert_eq!(p.node(), dest);
        }
        let window = p.window;
        let at = p.image().center();
        let front = p.walk().pose;
        let arrow = marker(&p);
        let status = p
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text().contains("Tile Space #242") => {
                    Some(t.visual_bounding_rect())
                }
                _ => None,
            })
            .unwrap();
        let over = pos2(status.left() + 5., status.center().y);
        assert!(!p.image().contains(over) && status.contains(over));
        batch(
            &mut p,
            [
                moved(window, at),
                left(window, Pressed),
                moved(window, over),
            ],
        );
        let held = p.rendered();
        assert!(held.yaw < 0.);
        assert_eq!(held.eye, front.eye);
        assert_eq!(marker(&p), arrow);
        batch(&mut p, [left(window, Released)]);
        assert_eq!(p.rendered(), front);
        assert_eq!(marker(&p), arrow);
        p.step([p.up(Pressed), p.up(Released)]);
        assert_eq!(p.node(), 219);
        assert_eq!(p.walk().player.facing, bdrpg::spatial::Side::North);
        let s = &p.editor().session;
        assert!(!s.unsaved() && !s.can_undo() && !s.can_redo() && s.stroke().is_none());
        assert_eq!(s.revision(), 0);
        assert_eq!(std::fs::read(file).unwrap(), original);
        eprintln!("Abbey #242 status {over:?}: {:.3} deg while held; 0 on release; Up -> #219 north, revision 0, same bytes",held.yaw.to_degrees());
    }

    #[test]
    fn tour_unchanged() {
        let (file, mut e) = abbey();
        let script =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/abbey-tour.json");
        let bytes = std::fs::read(file).unwrap();
        let tour = crate::preview::Tour::load(&script, &e.session).unwrap();
        let mut expected = vec![];
        tour.write_trace(&mut expected).unwrap();
        e.tour = Some(tour);
        let mut p = Preview::new(e);
        wire(&mut p);
        let window = p.window;
        let rect = p.editor().tour.as_ref().unwrap().drawn.unwrap();
        let at = rect.center();
        for frame in 0..82 {
            if frame == 0 {
                batch(
                    &mut p,
                    [
                        moved(window, at),
                        left(window, Pressed),
                        moved(window, at + vec2(50., 0.)),
                    ],
                );
            } else if frame == 81 {
                batch(&mut p, [left(window, Released)]);
            } else {
                batch(
                    &mut p,
                    [moved(
                        window,
                        at + vec2(if frame % 2 == 0 { 58. } else { -58. }, 0.),
                    )],
                );
            }
            let tour = p.editor().tour.as_ref().unwrap();
            assert!(!p.editor().play.active());
            assert_eq!(tour.drawn, Some(rect));
            assert_eq!(tour.index(), frame);
            assert_eq!(tour.view.image.as_ref().unwrap().0, tour.steps[frame].pose);
            let advance = p
                .app
                .world_mut()
                .resource_mut::<Editor>()
                .tour
                .as_mut()
                .unwrap()
                .advance();
            assert_eq!(advance, frame != 81);
        }
        let mut actual = vec![];
        p.editor()
            .tour
            .as_ref()
            .unwrap()
            .write_trace(&mut actual)
            .unwrap();
        assert_eq!(actual, expected);
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        let filename = if cfg!(debug_assertions) {
            "tour-debug.jsonl"
        } else {
            "tour-release.jsonl"
        };
        let mut trace = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(folder.join(filename))
            .unwrap();
        std::io::Write::write_all(&mut trace, &actual).unwrap();
        assert_eq!(
            std::fs::read(folder.join("i107-r1-abbey/project.json")).unwrap(),
            bytes
        );
    }
}
