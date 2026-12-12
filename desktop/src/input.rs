use bevy::ecs::message::{MessageCursor, Messages};
use bevy::input::{keyboard::KeyCode, mouse::MouseButton, ButtonState};
use bevy::prelude::{
    App, Entity, IntoScheduleConfigs, Local, MessageReader, PreUpdate, Res, ResMut, Resource,
    Single, With,
};
use bevy::window::{PrimaryWindow, WindowEvent};
use bevy_egui::egui::{Event, PointerButton};
use bevy_egui::input::{
    write_pointer_moved_and_button_messages_system, write_window_touch_messages_system,
    EguiInputEvent,
};
use bevy_egui::{EguiInputSet, PrimaryEguiContext};

/// bevy_egui stamps mouse buttons with the final keyboard state; this restores each press's own.
pub fn plugin(app: &mut App) {
    app.init_resource::<FrameStart>().add_systems(
        PreUpdate,
        (
            mark_frame_start.before(write_pointer_moved_and_button_messages_system),
            preserve_press_modifiers
                .after(write_pointer_moved_and_button_messages_system)
                .before(write_window_touch_messages_system),
        )
            .in_set(EguiInputSet::FocusContext),
    );
}

// Message buffers swap only after a fixed tick, so they can't tell which presses this frame wrote.
// Touch taps arrive later as primary presses, so read from the frame's start and before touch runs.
#[derive(Resource, Default)]
struct FrameStart(MessageCursor<EguiInputEvent>);

fn mark_frame_start(output: Res<Messages<EguiInputEvent>>, mut start: ResMut<FrameStart>) {
    start.0 = output.get_cursor_current();
}

fn preserve_press_modifiers(
    mut events: MessageReader<WindowEvent>,
    mut output: ResMut<Messages<EguiInputEvent>>,
    mut start: ResMut<FrameStart>,
    window: Single<Entity, With<PrimaryWindow>>,
    context: Single<Entity, With<PrimaryEguiContext>>,
    mut keys: Local<[bool; 4]>,
) {
    let FrameStart(start) = &mut *start;
    let mut presses = start
        .read_mut(&mut output)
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
