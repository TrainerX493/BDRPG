use bevy::input::{keyboard::KeyCode, mouse::MouseButton, ButtonState};
use bevy::prelude::{Entity, Local, MessageReader, Single, With};
use bevy::window::{PrimaryWindow, WindowEvent};
use bevy_egui::egui::{pos2, Event, PointerButton, Pos2};
use bevy_egui::{EguiInput, EguiZoomFactor, PrimaryEguiContext};
use std::collections::VecDeque;

#[derive(Default)]
pub struct PressInput {
    keys: [bool; 4],
    cursor: Pos2,
}

// bevy_egui stamps each mouse button with the keyboard state at the end of its input batch.
pub fn preserve_press_modifiers(
    mut events: MessageReader<WindowEvent>,
    window: Single<Entity, With<PrimaryWindow>>,
    mut context: Single<(&EguiZoomFactor, &mut EguiInput), With<PrimaryEguiContext>>,
    mut input: Local<PressInput>,
) {
    let (zoom, raw) = &mut *context;
    let mut presses = VecDeque::new();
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
                input.keys[index] = key.state == ButtonState::Pressed;
            }
            WindowEvent::KeyboardFocusLost(_) => input.keys = [false; 4],
            WindowEvent::WindowFocused(focus) if focus.window == *window && !focus.focused => {
                input.keys = [false; 4];
            }
            WindowEvent::CursorMoved(motion) if motion.window == *window => {
                let at = motion.position / zoom.zoom_factor;
                input.cursor = pos2(at.x, at.y);
            }
            WindowEvent::MouseButtonInput(button)
                if button.window == *window
                    && button.button == MouseButton::Left
                    && button.state == ButtonState::Pressed =>
            {
                let [left_ctrl, right_ctrl, left_shift, right_shift] = input.keys;
                presses.push_back((
                    input.cursor,
                    left_ctrl || right_ctrl,
                    left_shift || right_shift,
                ));
            }
            _ => {}
        }
    }

    for event in &mut raw.events {
        if let Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers,
        } = event
        {
            if !presses.front().is_some_and(|(press, _, _)| press == pos) {
                continue;
            }
            if let Some((_, ctrl, shift)) = presses.pop_front() {
                modifiers.ctrl = ctrl;
                modifiers.shift = shift;
                if !cfg!(target_os = "macos") {
                    modifiers.command = ctrl;
                }
            }
        }
    }
}
