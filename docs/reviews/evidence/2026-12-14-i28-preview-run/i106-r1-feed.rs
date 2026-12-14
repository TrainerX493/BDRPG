// Test-only include in desktop/src/input.rs. No window backend, host input, clipboard, or renderer.
#[cfg(test)]
pub(crate) mod i106_input {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::input::keyboard::KeyboardFocusLost;
    use bevy::prelude::{Camera, Real, Time, Update, Window};
    use bevy::window::WindowFocused;
    use bevy_egui::input::{
        write_egui_input_system, write_modifiers_keys_state_system, EguiFileDragAndDropMessage,
        ModifierKeysState, WindowToEguiContextMap,
    };
    use bevy_egui::{EguiContext, EguiUserTextures};

    pub(crate) struct Feed {
        pub app: App,
        window: Entity,
        context: Entity,
    }

    impl Feed {
        pub fn new(editor: crate::Editor) -> Self {
            let mut app = App::new();
            app.add_message::<EguiInputEvent>()
                .add_message::<EguiFileDragAndDropMessage>()
                .add_message::<WindowEvent>()
                .add_message::<KeyboardInput>()
                .add_message::<KeyboardFocusLost>()
                .init_resource::<FrameStart>()
                .init_resource::<ModifierKeysState>()
                .init_resource::<WindowToEguiContextMap>()
                .init_resource::<EguiUserTextures>()
                .init_resource::<Time<Real>>()
                .insert_resource(editor)
                .add_systems(
                    Update,
                    (
                        write_modifiers_keys_state_system,
                        mark_frame_start,
                        preserve_press_modifiers,
                        write_egui_input_system,
                    )
                        .chain(),
                );
            let world = app.world_mut();
            let window = world
                .spawn((
                    PrimaryWindow,
                    Window {
                        focused: true,
                        ..Default::default()
                    },
                ))
                .id();
            let context = world.spawn((PrimaryEguiContext, Camera::default())).id();
            world
                .resource_mut::<WindowToEguiContextMap>()
                .context_to_window
                .insert(context, window);
            Self {
                app,
                window,
                context,
            }
        }

        pub fn focus(&mut self, focused: bool) {
            let world = self.app.world_mut();
            world.get_mut::<Window>(self.window).unwrap().focused = focused;
            world.write_message(WindowEvent::WindowFocused(WindowFocused {
                window: self.window,
                focused,
            }));
            if !focused {
                world.write_message(KeyboardFocusLost);
                world.write_message(WindowEvent::KeyboardFocusLost(KeyboardFocusLost));
            }
        }

        pub fn frame(
            &mut self,
            time: f64,
            keys: &[(KeyCode, Key, ButtonState, bool)],
        ) -> Vec<Event> {
            for (key_code, logical_key, state, repeat) in keys.iter().cloned() {
                let key = KeyboardInput {
                    key_code,
                    logical_key,
                    state,
                    repeat,
                    window: self.window,
                    text: None,
                };
                self.app.world_mut().write_message(key.clone());
                self.app
                    .world_mut()
                    .write_message(WindowEvent::KeyboardInput(key));
            }
            self.app.update();
            let world = self.app.world_mut();
            let mut raw = std::mem::take(&mut world.get_mut::<EguiInput>(self.context).unwrap().0);
            raw.time = Some(time);
            raw.screen_rect = Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280., 720.),
            ));
            let events = raw.events.clone();
            let ctx = world
                .get_mut::<EguiContext>(self.context)
                .unwrap()
                .get_mut()
                .clone();
            ctx.begin_pass(raw);
            world.run_system_once::<_, (), _>(crate::ui).unwrap();
            ctx.end_pass().drop_without_applying_deltas();
            events
        }
    }
}
