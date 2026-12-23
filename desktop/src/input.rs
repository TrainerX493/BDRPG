use bevy::ecs::message::{MessageCursor, Messages};
use bevy::input::{
    keyboard::{Key, KeyCode, KeyboardInput},
    mouse::MouseButton,
    ButtonState,
};
use bevy::prelude::{
    App, Entity, IntoScheduleConfigs, Local, MessageReader, PreUpdate, ResMut, Resource, Single,
    With,
};
use bevy::window::{PrimaryWindow, RequestRedraw, WindowEvent};
use bevy_egui::egui::{self, Event, Modifiers, PointerButton};
use bevy_egui::helpers::{bevy_to_egui_key, bevy_to_egui_physical_key};
use bevy_egui::input::{
    write_pointer_moved_and_button_messages_system, write_window_touch_messages_system,
    EguiInputEvent,
};
use bevy_egui::{EguiClipboard, EguiGlobalSettings, EguiInput, EguiInputSet, PrimaryEguiContext};
use std::collections::HashMap;
use std::time::Instant;

/// bevy_egui stamps every press with the frame's final modifier state.
pub fn plugin(app: &mut App) {
    app.world_mut()
        .resource_mut::<EguiGlobalSettings>()
        .input_system_settings
        .run_write_keyboard_input_messages_system = false;
    app.init_resource::<FrameStart>()
        .init_resource::<HeldKeys>()
        .add_systems(
            PreUpdate,
            (
                mark_frame_start.before(write_pointer_moved_and_button_messages_system),
                (preserve_press_modifiers, hold_motion_after_release)
                    .chain()
                    .after(write_pointer_moved_and_button_messages_system)
                    .before(write_window_touch_messages_system),
            )
                .in_set(EguiInputSet::FocusContext),
        )
        .add_systems(
            PreUpdate,
            stamp_input_time
                .after(bevy_egui::input::write_egui_input_system)
                .in_set(EguiInputSet::WriteEguiEvents),
        );
}

// After idle, Bevy's previous render timestamp can make a short click look like a long press.
fn stamp_input_time(
    mut input: Single<&mut EguiInput, With<PrimaryEguiContext>>,
    mut start: Local<Option<Instant>>,
) {
    input.time = Some(
        start
            .get_or_insert_with(Instant::now)
            .elapsed()
            .as_secs_f64(),
    );
}

// Message buffers swap only after a fixed tick, so they can't tell which presses this frame wrote.
// Touch taps arrive later as primary presses, so read from the frame's start and before touch runs.
#[derive(Resource, Default)]
struct FrameStart {
    cursor: MessageCursor<EguiInputEvent>,
    // A second reader from the frame's start: the press pass above stops wherever its last match is.
    motion: MessageCursor<EguiInputEvent>,
    // Where the pointer went after a release that shared its update, replayed the next frame.
    held_motion: Option<(Entity, egui::Pos2)>,
}

fn mark_frame_start(mut output: ResMut<Messages<EguiInputEvent>>, mut start: ResMut<FrameStart>) {
    start.cursor = output.get_cursor_current();
    start.motion = start.cursor.clone();
    if let Some((context, pos)) = start.held_motion.take() {
        output.write(EguiInputEvent {
            context,
            event: Event::PointerMoved(pos),
        });
    }
}

// egui judges a click by where the pointer ends the frame, so a release followed by motion in one
// update clicks whatever the pointer moved onto too. The map took the press and paints, and the
// panel under the final position toggles. Motion after a release waits for the next frame, where
// it is only hover.
fn hold_motion_after_release(
    mut output: ResMut<Messages<EguiInputEvent>>,
    mut start: ResMut<FrameStart>,
    mut redraw: Option<ResMut<Messages<RequestRedraw>>>,
) {
    let mut cursor = std::mem::take(&mut start.motion);
    let mut released: HashMap<Entity, egui::Pos2> = HashMap::new();
    let mut held = None;
    for message in cursor.read_mut(&mut output) {
        match &mut message.event {
            Event::PointerButton {
                pressed: false,
                pos,
                ..
            } => {
                released.insert(message.context, *pos);
            }
            Event::PointerButton { pressed: true, .. } => {
                // A later press moves the pointer itself, so nothing is held back.
                released.remove(&message.context);
                if held.is_some_and(|(context, _)| context == message.context) {
                    held = None;
                }
            }
            Event::PointerMoved(pos) => {
                if let Some(at) = released.get(&message.context) {
                    held = Some((message.context, *pos));
                    *pos = *at;
                }
            }
            Event::PointerGone if held.is_some_and(|(context, _)| context == message.context) => {
                held = None;
            }
            _ => {}
        }
    }
    if held.is_some() {
        if let Some(redraw) = redraw.as_mut() {
            redraw.write(RequestRedraw);
        }
    }
    start.held_motion = held;
}

fn preserve_press_modifiers(
    mut events: MessageReader<WindowEvent>,
    mut output: ResMut<Messages<EguiInputEvent>>,
    mut start: ResMut<FrameStart>,
    window: Single<Entity, With<PrimaryWindow>>,
    context: Single<Entity, With<PrimaryEguiContext>>,
    mut keys: ResMut<HeldKeys>,
    mut clipboard: Option<ResMut<EguiClipboard>>,
) {
    let mut keyboard = Vec::new();
    let mut presses =
        start
            .cursor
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
                if !keys.update(key) {
                    keyboard_events(
                        key,
                        &mut keys,
                        || clipboard.as_mut()?.get_text(),
                        &mut keyboard,
                    );
                }
            }
            WindowEvent::KeyboardFocusLost(_) => keys.blur(&mut keyboard),
            WindowEvent::WindowFocused(focus) if focus.window == *window && !focus.focused => {
                keys.blur(&mut keyboard);
            }
            WindowEvent::MouseButtonInput(button)
                if button.window == *window
                    && button.button == MouseButton::Left
                    && button.state == ButtonState::Pressed =>
            {
                if let Some(modifiers) = presses.next() {
                    *modifiers = keys.modifiers();
                }
            }
            _ => {}
        }
    }
    output.write_batch(keyboard.into_iter().map(|event| EguiInputEvent {
        context: *context,
        event,
    }));
}

#[derive(Clone, Copy, PartialEq)]
enum Modifier {
    Ctrl,
    Shift,
    Alt,
    Super,
    SystemKey,
}

// The logical key names the modifier, so Caps Lock remapped to Ctrl counts as Ctrl.
// Each physical key keeps its own entry, so releasing one side leaves the other held.
#[derive(Default, Resource)]
pub(crate) struct HeldKeys {
    modifiers: Vec<(KeyCode, Modifier)>,
    pressed: HashMap<KeyCode, egui::Key>,
    // The last key pressed, while it stays down, and every modifier state since, current last.
    uninterrupted: Option<(egui::Key, Vec<Modifiers>)>,
    // Keys that were down before the window had focus. They count as repeats until they go up.
    already_down: Vec<KeyCode>,
}

impl HeldKeys {
    fn blur(&mut self, events: &mut Vec<Event>) {
        self.modifiers.clear();
        self.pressed.clear();
        self.uninterrupted = None;
        events.push(Event::WindowFocused(false));
    }

    pub(crate) fn already_down(&mut self, key: KeyCode) {
        self.already_down.push(key);
    }

    pub(crate) fn forget_already_down(&mut self) {
        self.already_down.clear();
    }

    // Shift or Num Lock can change the character mid-press. egui infers repeats by
    // logical key, so its key-down set must see the original key through release.
    fn shortcut_key(
        &mut self,
        key: &KeyboardInput,
        physical: Option<egui::Key>,
    ) -> Option<egui::Key> {
        if !key.state.is_pressed() {
            let logical = self.pressed.remove(&key.key_code)?;
            // Up and keypad Up share one egui key. Neither may repeat after it goes up.
            self.pressed.retain(|_, other| *other != logical);
            self.uninterrupted.take_if(|(key, _)| *key == logical);
            return Some(logical);
        }
        if key.repeat || self.already_down.contains(&key.key_code) {
            return self.pressed.get(&key.key_code).copied();
        }
        let logical = bevy_to_egui_key(&key.logical_key).or(physical)?;
        if !self.pressed.values().any(|&held| held == logical) {
            self.uninterrupted = Some((logical, vec![self.modifiers()]));
        }
        self.pressed.insert(key.key_code, logical);
        Some(logical)
    }

    /// Returns whether a modifier or a system shortcut owns the event.
    fn update(&mut self, key: &KeyboardInput) -> bool {
        if !key.state.is_pressed() {
            self.already_down.retain(|down| *down != key.key_code);
        }
        let system = self.system_owns_keyboard();
        if system && key.repeat && key.state.is_pressed() {
            return true;
        }
        if (key.repeat || !key.state.is_pressed()) && self.pressed.contains_key(&key.key_code) {
            return false;
        }
        let modifier = match key.logical_key {
            Key::Control => Some(Modifier::Ctrl),
            Key::Shift => Some(Modifier::Shift),
            Key::Alt | Key::AltGraph => Some(Modifier::Alt),
            Key::Super | Key::Meta => Some(Modifier::Super),
            Key::Unidentified(_) => match key.key_code {
                KeyCode::ControlLeft | KeyCode::ControlRight => Some(Modifier::Ctrl),
                KeyCode::ShiftLeft | KeyCode::ShiftRight => Some(Modifier::Shift),
                KeyCode::AltLeft | KeyCode::AltRight => Some(Modifier::Alt),
                KeyCode::SuperLeft | KeyCode::SuperRight | KeyCode::Meta => Some(Modifier::Super),
                _ => None,
            },
            _ => None,
        };
        let held = self
            .modifiers
            .iter()
            .position(|(code, _)| *code == key.key_code);
        // Check the whole chord, including Super on platforms where egui omits it.
        let before = (self.modifiers(), system);
        match (key.state, held, modifier) {
            (ButtonState::Released, Some(index), _) => {
                self.modifiers.swap_remove(index);
            }
            (ButtonState::Pressed, None, Some(modifier)) => {
                self.modifiers.push((key.key_code, modifier))
            }
            (ButtonState::Pressed, None, None) if system => {
                // egui infers repeats from prior presses. Keep ignoring this key after Super goes up.
                self.modifiers.push((key.key_code, Modifier::SystemKey));
            }
            (_, None, None) => return false,
            _ => {}
        }
        let (modifiers, system) = (self.modifiers(), self.system_owns_keyboard());
        if before.1 != system {
            self.uninterrupted = None;
        } else if let Some((_, seen)) = &mut self.uninterrupted {
            // Each state once, so a long hold can't grow this without bound.
            seen.retain(|state| *state != modifiers);
            seen.push(modifiers);
        }
        true
    }

    /// The modifier states a key has been held through since its press, current last. None once
    /// it is up or another key, a system shortcut or a focus change interrupted it.
    pub(crate) fn held_through(&self, key: egui::Key) -> Option<&[Modifiers]> {
        let (held, seen) = self.uninterrupted.as_ref()?;
        (*held == key).then_some(seen)
    }

    fn system_owns_keyboard(&self) -> bool {
        !cfg!(target_os = "macos") && self.holds(Modifier::Super)
    }

    fn holds(&self, modifier: Modifier) -> bool {
        self.modifiers.iter().any(|(_, held)| *held == modifier)
    }

    fn modifiers(&self) -> Modifiers {
        let ctrl = self.holds(Modifier::Ctrl);
        let mac_cmd = cfg!(target_os = "macos") && self.holds(Modifier::Super);
        Modifiers {
            ctrl,
            shift: self.holds(Modifier::Shift),
            alt: self.holds(Modifier::Alt),
            mac_cmd,
            command: if cfg!(target_os = "macos") {
                mac_cmd
            } else {
                ctrl
            },
        }
    }
}

// Key, text and clipboard events must all see the same modifiers, including AltGr.
fn keyboard_events(
    key: &KeyboardInput,
    keys: &mut HeldKeys,
    paste: impl FnOnce() -> Option<String>,
    events: &mut Vec<Event>,
) {
    use bevy_egui::egui::Key as EguiKey;
    let modifiers = keys.modifiers();
    let pressed = key.state.is_pressed();
    let altgr = !cfg!(target_os = "macos") && modifiers.ctrl && modifiers.alt;
    if pressed && !keys.holds(Modifier::Super) && (!modifiers.ctrl || altgr) {
        match &key.logical_key {
            Key::Character(text) if !text.contains(char::is_control) => {
                events.push(Event::Text(text.to_string()))
            }
            Key::Space => events.push(Event::Text(" ".into())),
            _ => {}
        }
    }
    let physical_key = bevy_to_egui_physical_key(&key.key_code);
    let Some(logical) = keys.shortcut_key(key, physical_key) else {
        return;
    };
    events.push(Event::Key {
        key: logical,
        physical_key,
        pressed,
        repeat: key.repeat,
        modifiers,
    });
    if pressed && modifiers.command && !modifiers.alt && !modifiers.shift {
        match logical {
            EguiKey::C => events.push(Event::Copy),
            EguiKey::X => events.push(Event::Cut),
            EguiKey::V => events.extend(paste().map(Event::Paste)),
            _ => {}
        }
    }
}

#[cfg(not(target_os = "macos"))]
#[test]
fn batched_shortcuts_keep_their_modifiers_and_do_not_type_over_a_selection() {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::World;
    use ButtonState::{Pressed, Released};

    let mut world = World::new();
    world.init_resource::<Messages<WindowEvent>>();
    world.init_resource::<Messages<EguiInputEvent>>();
    world.init_resource::<FrameStart>();
    world.init_resource::<HeldKeys>();
    let window = world.spawn(PrimaryWindow).id();
    world.spawn(PrimaryEguiContext);
    for (key_code, logical_key, state) in [
        (KeyCode::ControlLeft, Key::Control, Pressed),
        (KeyCode::KeyO, Key::Character("o".into()), Pressed),
        (KeyCode::KeyC, Key::Character("c".into()), Pressed),
        (KeyCode::KeyX, Key::Character("x".into()), Pressed),
        (KeyCode::KeyV, Key::Character("v".into()), Pressed),
        (KeyCode::ControlLeft, Key::Control, Released),
        (KeyCode::KeyD, Key::Character("d".into()), Pressed),
        (KeyCode::AltRight, Key::AltGraph, Pressed),
        (KeyCode::ControlLeft, Key::Control, Pressed),
        (KeyCode::KeyC, Key::Character("©".into()), Pressed),
        (KeyCode::ControlLeft, Key::Control, Released),
        (KeyCode::AltRight, Key::AltGraph, Released),
        (KeyCode::CapsLock, Key::Control, Pressed),
        (KeyCode::KeyC, Key::Character("c".into()), Pressed),
        (KeyCode::CapsLock, Key::Control, Released),
        (KeyCode::KeyE, Key::Character("e".into()), Pressed),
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
    let events: Vec<_> = world
        .resource_mut::<Messages<EguiInputEvent>>()
        .drain()
        .map(|msg| msg.event)
        .collect();
    assert!(
        matches!(events.first(), Some(Event::Key { key:egui::Key::O, modifiers, .. }) if modifiers.ctrl)
    );
    let edits: Vec<_> = events
        .into_iter()
        .filter(|e| !matches!(e, Event::Key { .. }))
        .collect();
    assert_eq!(
        edits,
        [
            Event::Copy,
            Event::Cut,
            Event::Text("d".into()),
            Event::Text("©".into()),
            Event::Copy,
            Event::Text("e".into())
        ]
    );
    let mut pasted = Vec::new();
    let mut keys = HeldKeys::default();
    keys.modifiers.push((KeyCode::ControlLeft, Modifier::Ctrl));
    keyboard_events(
        &KeyboardInput {
            key_code: KeyCode::KeyV,
            logical_key: Key::Character("v".into()),
            state: Pressed,
            window,
            repeat: false,
            text: None,
        },
        &mut keys,
        || Some("Abbey".into()),
        &mut pasted,
    );
    assert_eq!(pasted.last(), Some(&Event::Paste("Abbey".into())));
}

#[test]
fn motion_after_a_release_waits_for_the_next_frame() {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::World;

    let mut world = World::new();
    world.init_resource::<Messages<WindowEvent>>();
    world.init_resource::<Messages<EguiInputEvent>>();
    world.init_resource::<Messages<RequestRedraw>>();
    world.init_resource::<FrameStart>();
    world.init_resource::<HeldKeys>();
    let window = world.spawn(PrimaryWindow).id();
    let context = world.spawn(PrimaryEguiContext).id();
    // The press pass reads ahead looking for a press per window press, so give it one too many.
    let window_press = || {
        WindowEvent::MouseButtonInput(bevy::input::mouse::MouseButtonInput {
            button: MouseButton::Left,
            state: ButtonState::Pressed,
            window,
        })
    };
    let run = |world: &mut World| {
        world.run_system_once(preserve_press_modifiers).unwrap();
        world.run_system_once(hold_motion_after_release).unwrap();
    };
    let map = egui::pos2(400.0, 300.0);
    let panel = egui::pos2(1200.0, 120.0);
    let button = |pressed| Event::PointerButton {
        pos: map,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    world.run_system_once(mark_frame_start).unwrap();
    world.write_message_batch(
        [
            Event::PointerMoved(map),
            button(true),
            button(false),
            Event::PointerMoved(panel),
        ]
        .map(|event| EguiInputEvent { context, event }),
    );
    world.write_message(window_press());
    world.write_message(window_press());
    run(&mut world);
    let first: Vec<_> = world
        .resource_mut::<Messages<EguiInputEvent>>()
        .drain()
        .map(|msg| msg.event)
        .collect();
    assert_eq!(first.last(), Some(&Event::PointerMoved(map)));
    assert!(!first.contains(&Event::PointerMoved(panel)));
    assert!(!world.resource::<Messages<RequestRedraw>>().is_empty());

    world.resource_mut::<Messages<WindowEvent>>().clear();
    world.run_system_once(mark_frame_start).unwrap();
    run(&mut world);
    let second: Vec<_> = world
        .resource_mut::<Messages<EguiInputEvent>>()
        .drain()
        .map(|msg| msg.event)
        .collect();
    assert_eq!(second, [Event::PointerMoved(panel)]);

    // A drag that has not been released moves freely, and leaving the window drops held motion.
    world.run_system_once(mark_frame_start).unwrap();
    world.write_message_batch(
        [
            button(true),
            Event::PointerMoved(panel),
            button(false),
            Event::PointerMoved(map),
            Event::PointerGone,
        ]
        .map(|event| EguiInputEvent { context, event }),
    );
    run(&mut world);
    let third: Vec<_> = world
        .resource_mut::<Messages<EguiInputEvent>>()
        .drain()
        .map(|msg| msg.event)
        .collect();
    assert_eq!(third[1], Event::PointerMoved(panel));
    world.run_system_once(mark_frame_start).unwrap();
    assert!(world.resource::<Messages<EguiInputEvent>>().is_empty());

    // A second click in the same update carries its own position, so nothing waits after it.
    world.write_message_batch(
        [
            button(true),
            button(false),
            Event::PointerMoved(panel),
            Event::PointerButton {
                pos: panel,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ]
        .map(|event| EguiInputEvent { context, event }),
    );
    run(&mut world);
    world.resource_mut::<Messages<EguiInputEvent>>().clear();
    world.run_system_once(mark_frame_start).unwrap();
    assert!(world.resource::<Messages<EguiInputEvent>>().is_empty());
}

#[cfg(not(target_os = "macos"))]
#[test]
fn system_shortcuts_do_not_steal_releases_or_turn_repeats_into_presses() {
    use bevy::input::keyboard::NativeKey;
    use bevy_egui::egui::Key as EguiKey;
    use ButtonState::{Pressed, Released};

    let mut keys = HeldKeys::default();
    let mut events = Vec::new();
    let unknown = Key::Unidentified(NativeKey::Unidentified);
    let e = || Key::Character("e".into());
    for (key_code, logical_key, state, repeat) in [
        (KeyCode::ShiftLeft, unknown, Pressed, false),
        (KeyCode::ArrowUp, Key::ArrowUp, Pressed, false),
        (KeyCode::SuperLeft, Key::Super, Pressed, false),
        (KeyCode::ArrowUp, Key::ArrowUp, Pressed, true),
        (KeyCode::ArrowUp, Key::ArrowUp, Released, false),
        (KeyCode::ShiftLeft, Key::Shift, Released, false),
        (KeyCode::KeyE, e(), Pressed, false),
        (KeyCode::SuperLeft, Key::Super, Released, false),
        (KeyCode::KeyE, e(), Pressed, true),
        (KeyCode::KeyE, e(), Released, false),
        (KeyCode::ControlLeft, Key::CapsLock, Pressed, false),
        (KeyCode::AltRight, Key::Shift, Pressed, false),
        (KeyCode::KeyE, e(), Pressed, false),
    ] {
        let key = KeyboardInput {
            key_code,
            logical_key,
            state,
            window: Entity::PLACEHOLDER,
            repeat,
            text: None,
        };
        if !keys.update(&key) {
            keyboard_events(&key, &mut keys, || None, &mut events);
        }
    }
    assert!(matches!(
        events.as_slice(),
        [
            Event::Key { key: EguiKey::ArrowUp, pressed: true, modifiers: start, .. },
            Event::Key { key: EguiKey::ArrowUp, pressed: false, .. },
            Event::Text(text),
            Event::Key { key: EguiKey::E, pressed: true, modifiers: end, .. },
        ] if *start == Modifiers::SHIFT && text == "e" && *end == Modifiers::SHIFT
    ));
}

#[test]
fn digit_repeats_and_releases_follow_the_original_press() {
    use bevy_egui::egui::{self, Key::Exclamationmark, Key::Num1};
    use ButtonState::{Pressed, Released};

    let mut keys = Default::default();
    let mut raw = egui::RawInput::default();
    for (text, state, repeat) in [
        ("1", Pressed, false),
        ("!", Released, false),
        ("1", Pressed, false),
        ("1", Released, false),
        ("!", Pressed, false),
        ("1", Pressed, true),
        ("1", Released, false),
    ] {
        keyboard_events(
            &KeyboardInput {
                key_code: KeyCode::Digit1,
                logical_key: Key::Character(text.into()),
                state,
                window: Entity::PLACEHOLDER,
                repeat,
                text: None,
            },
            &mut keys,
            || None,
            &mut raw.events,
        );
    }
    egui::Context::default()
        .run_ui(raw, |ui| {
            let mut presses = Vec::new();
            let mut typed = String::new();
            ui.input(|i| {
                for event in &i.events {
                    match event {
                        Event::Key {
                            key,
                            pressed: true,
                            repeat,
                            ..
                        } => presses.push((*key, *repeat)),
                        Event::Text(text) => typed.push_str(text),
                        _ => {}
                    }
                }
                assert_eq!(typed, "11!1");
                assert_eq!(
                    presses,
                    [
                        (Num1, false),
                        (Num1, false),
                        (Exclamationmark, false),
                        (Exclamationmark, true)
                    ]
                );
                assert!(i.keys_down.is_empty());
            });
        })
        .drop_without_applying_deltas();
}

#[test]
fn a_long_hold_keeps_each_modifier_state_once_with_the_current_one_last() {
    use ButtonState::{Pressed, Released};

    let mut keys = HeldKeys::default();
    let press = |keys: &mut HeldKeys, key_code, logical_key, state| {
        let key = KeyboardInput {
            key_code,
            logical_key,
            state,
            window: Entity::PLACEHOLDER,
            repeat: false,
            text: None,
        };
        if !keys.update(&key) {
            keyboard_events(&key, keys, || None, &mut Vec::new());
        }
    };
    press(&mut keys, KeyCode::ArrowUp, Key::ArrowUp, Pressed);
    for _ in 0..20 {
        press(&mut keys, KeyCode::ShiftLeft, Key::Shift, Pressed);
        let seen = [Modifiers::NONE, Modifiers::SHIFT];
        assert_eq!(keys.held_through(egui::Key::ArrowUp), Some(&seen[..]));
        press(&mut keys, KeyCode::ShiftLeft, Key::Shift, Released);
        let seen = [Modifiers::SHIFT, Modifiers::NONE];
        assert_eq!(keys.held_through(egui::Key::ArrowUp), Some(&seen[..]));
    }
    press(&mut keys, KeyCode::ArrowUp, Key::ArrowUp, Released);
    assert_eq!(keys.held_through(egui::Key::ArrowUp), None);
}
