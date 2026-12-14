// Include at the end of desktop/src/preview/panel/tests/native.rs in a disposable copy.
mod i107_r1b {
    use super::*;
    use bevy::input::mouse::{MouseButton, MouseButtonInput};
    use bevy::window::{CursorLeft, CursorMoved, WindowResolution};
    use bevy_egui::input::write_pointer_moved_and_button_messages_system;
    use egui::{pos2, vec2, Pos2};

    fn wire(p: &mut Preview, w: u32, h: u32, scale: f32) {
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
        world.get_mut::<Window>(p.window).unwrap().resolution =
            WindowResolution::new(w, h).with_scale_factor_override(scale);
        frame(p, []);
        frame(p, []);
    }

    // Mirror Preview::step, but match both display metrics to the Bevy window.
    fn frame(p: &mut Preview, events: impl IntoIterator<Item = WindowEvent>) {
        let world = p.app.world_mut();
        for event in events {
            if let WindowEvent::CursorMoved(m) = &event {
                if m.window == p.window {
                    world
                        .get_mut::<Window>(p.window)
                        .unwrap()
                        .set_cursor_position(Some(m.position));
                }
            }
            world.write_message(event);
        }
        p.app.update();
        let world = p.app.world_mut();
        let w = world.get::<Window>(p.window).unwrap();
        let (size, scale) = (vec2(w.width(), w.height()), w.scale_factor());
        let mut input = world.get_mut::<EguiInput>(p.camera).unwrap();
        input.time = Some(f64::from(p.frame) / 60.);
        p.frame += 1;
        input.screen_rect = Some(egui::Rect::from_min_size(Pos2::ZERO, size));
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(scale);
        run_egui_context_pass_loop_system(world).unwrap();
        let mut output = world
            .get_mut::<EguiFullOutput>(p.camera)
            .unwrap()
            .0
            .take()
            .unwrap();
        p.shapes = std::mem::take(&mut output.shapes);
        output.drop_without_applying_deltas();
    }

    fn move_to(window: Entity, at: Pos2) -> WindowEvent {
        WindowEvent::CursorMoved(CursorMoved {
            window,
            position: bevy::math::Vec2::new(at.x, at.y),
            delta: None,
        })
    }

    fn primary(window: Entity, state: ButtonState) -> WindowEvent {
        WindowEvent::MouseButtonInput(MouseButtonInput {
            window,
            state,
            button: MouseButton::Left,
        })
    }

    #[test]
    fn fractional_edges_and_exit_during_initial_press_batch() {
        for (w, h, scale) in [
            (1366, 768, 1.5),
            (1280, 720, 1.5),
            (1366, 768, 1.25),
            (1280, 720, 1.),
        ] {
            let (_root, mut p) = launched();
            wire(&mut p, w, h, scale);
            let window = p.window;
            let other = p.camera;
            let (width, height) = (w as f32 / scale, h as f32 / scale);
            let image = p.image();
            let at = image.center();
            let front = p.rendered();
            let player = p.walk().player;
            let side = at - vec2(image.width() * 0.25, 0.);
            let m = |at| move_to(window, at);
            let press = || primary(window, Pressed);
            let release = || primary(window, Released);
            let last = pos2(width - 1. / scale, height - 1. / scale);
            frame(&mut p, [m(at), press(), m(side)]);
            let yaw = p.rendered().yaw.to_degrees();
            assert!((yaw + 30.).abs() < 0.2, "{image:?} {yaw}");
            frame(
                &mut p,
                [
                    WindowEvent::CursorLeft(CursorLeft { window: other }),
                    move_to(other, pos2(-2., -2.)),
                ],
            );
            assert_eq!(yaw, p.rendered().yaw.to_degrees());
            frame(&mut p, [m(last)]);
            assert!(p.rendered().yaw > 0.);
            frame(&mut p, [m(pos2(width, last.y)), m(side)]);
            assert_eq!(front, p.rendered());
            frame(&mut p, [m(last), release()]);
            for edge in [
                pos2(-0.25, at.y),
                pos2(at.x, -0.25),
                pos2(at.x, height),
                pos2(width, at.y),
            ] {
                frame(&mut p, [m(at), press(), m(side), m(edge), m(side)]);
                assert_eq!(p.rendered(), front);
                frame(&mut p, [m(last)]);
                assert_eq!(p.rendered(), front);
                frame(&mut p, [release()]);
            }
            frame(&mut p, [m(at), press(), m(side)]);
            assert_eq!(yaw, p.rendered().yaw.to_degrees());
            frame(&mut p, [release()]);
            assert_eq!(p.rendered(), front);
            assert_eq!(p.walk().player, player);
            eprintln!(
                "{w}x{h} scale {scale}: {width} x {height}, {image:?}, quarter = {yaw:.3} deg"
            );
        }
    }

    #[test]
    fn release_over_controls_is_not_a_click() {
        let (_root, mut p) = launched();
        wire(&mut p, 1366, 768, 1.5);
        let window = p.window;
        let front = p.rendered();
        for control in ["Pause", "Stop"] {
            let at = p.image().center();
            let over = p
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(text) if text.galley.text() == control => {
                        Some(text.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap();
            frame(
                &mut p,
                [
                    move_to(window, at),
                    primary(window, Pressed),
                    move_to(window, over),
                ],
            );
            assert!(p.rendered().yaw < 0., "{control}");
            frame(&mut p, [primary(window, Released)]);
            assert!(p.editor().play.running(&p.editor().session));
            assert_eq!(p.rendered(), front);
            assert_eq!(p.node(), 1);
        }
    }

    #[test]
    fn compare_fresh_press_after_out_and_back() {
        let (_root, mut p) = launched();
        wire(&mut p, 1280, 720, 1.);
        let window = p.window;
        let at = p.image().center();
        let m = |x| move_to(window, pos2(x, at.y));
        for split in [true, false] {
            frame(&mut p, [m(at.x), primary(window, Pressed), m(at.x - 50.)]);
            assert!(p.rendered().yaw < 0.);
            let mut events = vec![m(1290.), m(at.x), primary(window, Released)];
            if split {
                frame(&mut p, events.drain(..));
                assert_eq!(p.rendered(), p.walk().pose);
            }
            events.extend([m(at.x), primary(window, Pressed), m(at.x + 36.)]);
            frame(&mut p, events);
            let first = p.rendered().yaw.to_degrees();
            frame(&mut p, [m(at.x + 55.)]);
            let second = p.rendered().yaw.to_degrees();
            frame(&mut p, [primary(window, Released)]);
            assert_eq!(p.rendered(), p.walk().pose);
            eprintln!("split={split}, fresh press after out/back/release at {at:?}: {first:.3}, next motion {second:.3} deg");
            assert!(first > 0. && second > first, "split={split}");
        }
    }
}
