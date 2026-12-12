use bevy::ecs::message::Messages;
use bevy::input::{keyboard::KeyCode, mouse::MouseButton, ButtonState};
use bevy::prelude::{Entity, Local, MessageReader, ResMut, Single, With};
use bevy::window::{PrimaryWindow, WindowEvent};
use bevy_egui::egui::{Event, PointerButton};
use bevy_egui::{input::EguiInputEvent, PrimaryEguiContext};

// bevy_egui stamps mouse buttons with the final keyboard state. Correct them before it adds touch events.
pub fn preserve_press_modifiers(
    mut events: MessageReader<WindowEvent>,
    mut output: ResMut<Messages<EguiInputEvent>>,
    window: Single<Entity, With<PrimaryWindow>>,
    context: Single<Entity, With<PrimaryEguiContext>>,
    mut keys: Local<[bool; 4]>,
) {
    let previous = output.len() - output.iter_current_update_messages().len();
    let mut cursor = output.get_cursor();
    let mut presses = cursor
        .read_mut(&mut output)
        .skip(previous)
        .filter_map(|message| match &mut message.event {
            Event::PointerButton {
                button: PointerButton::Primary,
                pressed: true,
                modifiers,
                ..
            } if message.context == *context => Some(modifiers),
            _ => None,
        });

    for event in events.read() {
        match event {
            WindowEvent::KeyboardInput(key) if key.window == *window => {
                let index = match key.key_code {
                    KeyCode::ControlLeft => 0,
                    KeyCode::ControlRight => 1,
                    KeyCode::ShiftLeft => 2,
                    KeyCode::ShiftRight => 3,
                    _ => continue,
                };
                keys[index] = key.state == ButtonState::Pressed;
            }
            WindowEvent::KeyboardFocusLost(_) => *keys = [false; 4],
            WindowEvent::WindowFocused(focus) if focus.window == *window && !focus.focused => {
                *keys = [false; 4];
            }
            WindowEvent::MouseButtonInput(button)
                if button.window == *window
                    && button.button == MouseButton::Left
                    && button.state == ButtonState::Pressed =>
            {
                if let Some(modifiers) = presses.next() {
                    let [left_ctrl, right_ctrl, left_shift, right_shift] = *keys;
                    modifiers.ctrl = left_ctrl || right_ctrl;
                    modifiers.shift = left_shift || right_shift;
                    if !cfg!(target_os = "macos") {
                        modifiers.command = modifiers.ctrl;
                    }
                }
            }
            _ => {}
        }
    }
}
