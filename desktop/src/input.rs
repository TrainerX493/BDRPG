use bevy::ecs::message::{MessageCursor, Messages};
use bevy::input::{keyboard::KeyCode, mouse::MouseButton, ButtonState};
use bevy::prelude::{
    App, Entity, IntoScheduleConfigs, Local, MessageReader, PreUpdate, Res, ResMut, Resource,
    Single, With,
};
use bevy::window::{PrimaryWindow, WindowEvent};
use bevy_egui::egui::{Event, Modifiers, PointerButton};
use bevy_egui::helpers::{bevy_to_egui_key, bevy_to_egui_physical_key};
use bevy_egui::input::{
    write_keyboard_input_messages_system, write_pointer_moved_and_button_messages_system,
    write_window_touch_messages_system, EguiInputEvent,
};
use bevy_egui::{EguiInputSet, PrimaryEguiContext};

/// bevy_egui stamps every press with the frame's final modifier state.
pub fn plugin(app: &mut App) {
    app.init_resource::<FrameStart>()
        .add_systems(
            PreUpdate,
            (
                mark_frame_start.before(write_pointer_moved_and_button_messages_system),
                preserve_press_modifiers
                    .after(write_pointer_moved_and_button_messages_system)
                    .before(write_window_touch_messages_system),
            )
                .in_set(EguiInputSet::FocusContext),
        )
        .add_systems(
            PreUpdate,
            restore_key_modifiers
                .after(write_keyboard_input_messages_system)
                .in_set(EguiInputSet::ReadBevyMessages),
        );
}

// Message buffers swap only after a fixed tick, so they can't tell which presses this frame wrote.
// Touch taps arrive later as primary presses, so read from the frame's start and before touch runs.
#[derive(Resource, Default)]
struct FrameStart {
    cursor: MessageCursor<EguiInputEvent>,
    key_presses: Vec<Modifiers>,
}

fn mark_frame_start(output: Res<Messages<EguiInputEvent>>, mut start: ResMut<FrameStart>) {
    start.cursor = output.get_cursor_current();
    start.key_presses.clear();
}

fn preserve_press_modifiers(
    mut events: MessageReader<WindowEvent>,
    mut output: ResMut<Messages<EguiInputEvent>>,
    mut start: ResMut<FrameStart>,
    window: Single<Entity, With<PrimaryWindow>>,
    context: Single<Entity, With<PrimaryEguiContext>>,
    mut keys: Local<[bool; 8]>,
) {
    let FrameStart {
        cursor,
        key_presses,
    } = &mut *start;
    let mut presses = cursor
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
                    KeyCode::AltLeft => 4,
                    KeyCode::AltRight => 5,
                    KeyCode::SuperLeft => 6,
                    KeyCode::SuperRight => 7,
                    _ => {
                        if key.state.is_pressed()
                            && bevy_to_egui_key(&key.logical_key)
                                .or_else(|| bevy_to_egui_physical_key(&key.key_code))
                                .is_some()
                        {
                            key_presses.push(modifiers_at_press(*keys));
                        }
                        continue;
                    }
                };
                keys[index] = key.state == ButtonState::Pressed;
            }
            WindowEvent::KeyboardFocusLost(_) => *keys = [false; 8],
            WindowEvent::WindowFocused(focus) if focus.window == *window && !focus.focused => {
                *keys = [false; 8];
            }
            WindowEvent::MouseButtonInput(button)
                if button.window == *window
                    && button.button == MouseButton::Left
                    && button.state == ButtonState::Pressed =>
            {
                if let Some(modifiers) = presses.next() {
                    *modifiers = modifiers_at_press(*keys);
                }
            }
            _ => {}
        }
    }
}

fn modifiers_at_press(keys: [bool; 8]) -> Modifiers {
    let ctrl = keys[0] || keys[1];
    let mac_cmd = cfg!(target_os = "macos") && (keys[6] || keys[7]);
    Modifiers {
        ctrl,
        shift: keys[2] || keys[3],
        alt: keys[4] || keys[5],
        mac_cmd,
        command: if cfg!(target_os = "macos") {
            mac_cmd
        } else {
            ctrl
        },
    }
}

fn restore_key_modifiers(
    mut output: ResMut<Messages<EguiInputEvent>>,
    mut start: ResMut<FrameStart>,
    context: Single<Entity, With<PrimaryEguiContext>>,
) {
    let FrameStart {
        cursor,
        key_presses,
    } = &mut *start;
    let keys = cursor
        .read_mut(&mut output)
        .filter_map(|message| match &mut message.event {
            Event::Key {
                pressed: true,
                modifiers,
                ..
            } if message.context == *context => Some(modifiers),
            _ => None,
        });
    for (modifiers, at_press) in keys.zip(key_presses.iter()) {
        *modifiers = *at_press;
    }
}

#[test]
fn releasing_ctrl_in_the_same_frame_does_not_turn_open_into_a_brush_press() {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::prelude::World;
    use bevy_egui::egui;
    use ButtonState::{Pressed, Released};

    let mut world = World::new();
    world.init_resource::<Messages<WindowEvent>>();
    world.init_resource::<Messages<EguiInputEvent>>();
    world.init_resource::<FrameStart>();
    let window = world.spawn(PrimaryWindow).id();
    let context = world.spawn(PrimaryEguiContext).id();
    for (key_code, logical_key, state) in [
        (KeyCode::ControlLeft, Key::Control, Pressed),
        (KeyCode::KeyO, Key::Character("o".into()), Pressed),
        (KeyCode::ControlLeft, Key::Control, Released),
    ] {
        world.write_message(WindowEvent::KeyboardInput(KeyboardInput {
            key_code,
            logical_key,
            state,
            window,
            repeat: false,
            text: None,
        }));
    }
    world.run_system_once(mark_frame_start).unwrap();
    world.run_system_once(preserve_press_modifiers).unwrap();
    world.write_message(EguiInputEvent {
        context,
        event: Event::Key {
            key: egui::Key::O,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        },
    });
    world.run_system_once(restore_key_modifiers).unwrap();
    let mut events = world.resource_mut::<Messages<EguiInputEvent>>();
    assert!(
        matches!(events.drain().next().unwrap().event, Event::Key { modifiers, .. } if modifiers.ctrl)
    );
}
