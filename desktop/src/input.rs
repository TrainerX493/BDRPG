use bevy::ecs::message::{MessageCursor, Messages};
use bevy::input::{
    keyboard::{Key, KeyCode, KeyboardInput},
    mouse::MouseButton,
    ButtonState,
};
use bevy::prelude::{
    App, Entity, IntoScheduleConfigs, Local, MessageReader, PreUpdate, Query, Res, ResMut,
    Resource, Single, With,
};
use bevy::window::{Ime, PrimaryWindow, RequestRedraw, WindowEvent};
use bevy_egui::egui::{self, Event, Modifiers, PointerButton};
use bevy_egui::helpers::{bevy_to_egui_key, bevy_to_egui_physical_key, vec2_into_egui_pos2};
use bevy_egui::input::{
    write_pointer_moved_and_button_messages_system, write_window_touch_messages_system,
    EguiContextPointerPosition, EguiInputEvent, HoveredNonWindowEguiContext,
    WindowToEguiContextMap,
};
use bevy_egui::{
    EguiClipboard, EguiContextSettings, EguiGlobalSettings, EguiInput, EguiInputSet,
    EguiZoomFactor, PrimaryEguiContext,
};
use std::collections::HashMap;
use std::time::Instant;

/// Keep the editor's primary-window pointer, keyboard and IME input in
/// WindowEvent order. The stock keyboard writer uses the frame's final modifiers.
pub fn plugin(app: &mut App) {
    {
        let mut settings = app.world_mut().resource_mut::<EguiGlobalSettings>();
        settings
            .input_system_settings
            .run_write_keyboard_input_messages_system = false;
        // WindowEvent already carries the same IME events as the typed Ime
        // reader. Disable only that input writer, not IME/output processing.
        settings.input_system_settings.run_write_ime_messages_system = false;
    }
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
    frame: Res<FrameStart>,
    mut start: Local<Option<Instant>>,
) {
    if frame.interrupted() {
        // A verified mismatch is exceptional. Prevent later stock input
        // producers (touch etc.) from adding a new actionable press to
        // this interrupted pass, but deliver their real releases.
        input.events.retain(safe_interrupted_event);
        input.focused = false;
    }
    input.time = Some(
        start
            .get_or_insert_with(Instant::now)
            .elapsed()
            .as_secs_f64(),
    );
}

// Message buffers swap only after a fixed tick, so use exact cursors around
// this frame's stock pointer output. Touch taps arrive after our bridge.
#[derive(Resource, Default)]
pub(crate) struct FrameStart {
    cursor: MessageCursor<EguiInputEvent>,
    // Includes the synthetic hover held over from the preceding release.
    motion: MessageCursor<EguiInputEvent>,
    held_motion: Option<(Entity, egui::Pos2)>,
    pointer_origin: Option<egui::Pos2>,
    interrupted: bool,
}

impl FrameStart {
    pub(crate) fn interrupted(&self) -> bool {
        self.interrupted
    }
}

fn mark_frame_start(
    mut output: ResMut<Messages<EguiInputEvent>>,
    mut start: ResMut<FrameStart>,
    pointer: Query<&EguiContextPointerPosition, With<PrimaryEguiContext>>,
) {
    start.interrupted = false;
    start.pointer_origin = pointer.single().ok().map(|p| p.position);
    start.motion = output.get_cursor_current();
    if let Some((context, pos)) = start.held_motion.take() {
        output.write(EguiInputEvent {
            context,
            event: Event::PointerMoved(pos),
        });
    }
    // A held hover is not an output of the stock raw WindowEvent writer.
    start.cursor = output.get_cursor_current();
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

// These descriptions validate the stock writer's output, not replace its
// conversions. In particular, actual positions, modifiers and other input
// fields come from the existing bevy_egui events.
#[derive(Clone, Copy)]
enum PointerSlot {
    Move(egui::Pos2),
    Button(PointerButton, bool),
}

struct PointerContract {
    window: Entity,
    mapped: bool,
    moves: bool,
    buttons: bool,
    zoom: f32,
    origin: Option<egui::Pos2>,
    non_window_override: bool,
}

// Preview can use a non-finite pointer coordinate to signal leaving the
// window. Pos2's equality debug-panics on NaN. Compare the stock position
// without changing its coordinates: keep ordinary component equality
// (including signed zero), but require exact NaN sentinel bits.
fn same_stock_position(a: egui::Pos2, b: egui::Pos2) -> bool {
    let same = |a: f32, b: f32| {
        if a.is_nan() || b.is_nan() {
            a.to_bits() == b.to_bits()
        } else {
            a == b
        }
    };
    same(a.x, b.x) && same(a.y, b.y)
}

impl PointerContract {
    fn slot(&self, event: &WindowEvent) -> Option<PointerSlot> {
        if !self.mapped {
            return None;
        }
        match event {
            WindowEvent::CursorMoved(moved) if self.moves && moved.window == self.window => Some(
                PointerSlot::Move(vec2_into_egui_pos2(moved.position / self.zoom)),
            ),
            WindowEvent::MouseButtonInput(button)
                if self.buttons && button.window == self.window =>
            {
                let kind = match button.button {
                    MouseButton::Left => PointerButton::Primary,
                    MouseButton::Right => PointerButton::Secondary,
                    MouseButton::Middle => PointerButton::Middle,
                    MouseButton::Back => PointerButton::Extra1,
                    MouseButton::Forward => PointerButton::Extra2,
                    _ => return None,
                };
                Some(PointerSlot::Button(kind, button.state.is_pressed()))
            }
            _ => None,
        }
    }

    // Validate the COMPLETE sequence before any output slot is rewritten.
    // The one-primary editor has no hovered non-window routing override.
    fn verify(
        &self,
        raw: &[&WindowEvent],
        stock: &[Event],
    ) -> Result<Vec<Option<Event>>, &'static str> {
        let mut position = self.origin;
        let mut actual = stock.iter();
        let mut slots = Vec::with_capacity(raw.len());
        for event in raw {
            if self.non_window_override && matches!(event, WindowEvent::MouseButtonInput(_)) {
                return Err("unexpected non-window pointer routing");
            }
            let Some(expected) = self.slot(event) else {
                slots.push(None);
                continue;
            };
            let Some(event) = actual.next() else {
                return Err("missing stock pointer output");
            };
            let valid = match (expected, event) {
                (PointerSlot::Move(wanted), Event::PointerMoved(pos)) => {
                    position = Some(wanted);
                    same_stock_position(*pos, wanted)
                }
                (
                    PointerSlot::Button(wanted, down),
                    Event::PointerButton {
                        pos,
                        button,
                        pressed,
                        ..
                    },
                ) => {
                    *button == wanted
                        && *pressed == down
                        && position.is_some_and(|at| same_stock_position(at, *pos))
                }
                _ => false,
            };
            if !valid {
                return Err("stock pointer type, button, state or position disagrees");
            }
            slots.push(Some(event.clone()));
        }
        if actual.next().is_some() {
            return Err("unexpected stock pointer output");
        }
        Ok(slots)
    }
}

fn safe_interrupted_event(event: &Event) -> bool {
    matches!(
        event,
        Event::PointerMoved(_)
            | Event::PointerGone
            | Event::PointerButton { pressed: false, .. }
            | Event::Key { pressed: false, .. }
            | Event::ModifiersChanged(_)
            | Event::WindowFocused(_)
            | Event::Touch {
                phase: egui::TouchPhase::End | egui::TouchPhase::Cancel,
                ..
            }
    )
}

fn productive_raw(event: &WindowEvent, window: Entity, ime_enabled: bool) -> bool {
    match event {
        WindowEvent::KeyboardInput(key) if key.window == window && key.state.is_pressed() => {
            !matches!(
                key.logical_key,
                Key::Shift | Key::Control | Key::Alt | Key::AltGraph | Key::Super | Key::Meta
            )
        }
        WindowEvent::Ime(
            Ime::Preedit { window: source, .. } | Ime::Commit { window: source, .. },
        ) => ime_enabled && *source == window,
        _ => false,
    }
}

#[allow(clippy::too_many_arguments)] // ECS resources include the two IME enable gates and mapping.
fn preserve_press_modifiers(
    mut events: MessageReader<WindowEvent>,
    mut output: ResMut<Messages<EguiInputEvent>>,
    mut start: ResMut<FrameStart>,
    window: Single<Entity, With<PrimaryWindow>>,
    context: Single<(Entity, &EguiContextSettings, &EguiZoomFactor), With<PrimaryEguiContext>>,
    egui_settings: Res<EguiGlobalSettings>,
    context_map: Res<WindowToEguiContextMap>,
    hovered_non_window: Option<Res<HoveredNonWindowEguiContext>>,
    mut keys: ResMut<HeldKeys>,
    mut clipboard: Option<ResMut<EguiClipboard>>,
) {
    let (context, context_settings, zoom) = *context;
    // The desktop editor has one primary window and one primary egui
    // context (the same pair as our custom keyboard writer).
    let mapped = context_map
        .window_to_contexts
        .get(&*window)
        .is_some_and(|contexts| contexts.contains(&context));
    let ime_enabled = egui_settings.enable_ime
        && context_settings.enable_ime
        && context_settings
            .input_system_settings
            .run_write_ime_messages_system
        && mapped;
    let contract = PointerContract {
        window: *window,
        mapped,
        moves: egui_settings
            .input_system_settings
            .run_write_window_pointer_moved_messages
            && context_settings
                .input_system_settings
                .run_write_window_pointer_moved_messages,
        buttons: egui_settings
            .input_system_settings
            .run_write_pointer_button_messages
            && context_settings
                .input_system_settings
                .run_write_pointer_button_messages,
        zoom: zoom.zoom_factor,
        origin: start.pointer_origin,
        non_window_override: hovered_non_window.is_some(),
    };
    let raw: Vec<_> = events.read().collect();
    let stock: Vec<_> = start
        .cursor
        .clone()
        .read(&output)
        .filter(|message| message.context == context)
        .map(|message| message.event.clone())
        .collect();
    let bridge = contract.verify(&raw, &stock);
    let productive = raw
        .iter()
        .any(|event| productive_raw(event, *window, ime_enabled))
        || stock.iter().any(|event| {
            matches!(
                event,
                Event::Key { pressed: true, .. }
                    | Event::Text(_)
                    | Event::Paste(_)
                    | Event::Copy
                    | Event::Cut
                    | Event::Ime(_)
                    | Event::AccessKitActionRequest(_)
            )
        });
    let mixed =
        productive && (!stock.is_empty() || raw.iter().any(|event| contract.slot(event).is_some()));
    let interrupted = bridge.is_err() && mixed;
    if let Err(reason) = &bridge {
        if mixed {
            start.interrupted = true;
            bevy::log::warn!("BDRPG input adapter discarded an ambiguous mixed-input frame: {reason}; {} raw events, {} stock slots. Release held input and try again.",
                raw.len(), stock.len());
        }
    }
    let mut ordered_input = Vec::new();
    let mut fallback_modifiers = Vec::new();
    let mut slots = bridge.ok().map(Vec::into_iter);
    let verified = slots.is_some();

    for event in raw {
        if let Some(mut pointer) = slots.as_mut().and_then(Iterator::next).flatten() {
            if let Event::PointerButton {
                button: PointerButton::Primary,
                pressed: true,
                modifiers,
                ..
            } = &mut pointer
            {
                *modifiers = keys.modifiers();
            }
            ordered_input.push(pointer);
        }

        match event {
            WindowEvent::KeyboardInput(key) if key.window == *window => {
                if !keys.update(key) && (!interrupted || !key.state.is_pressed()) {
                    keyboard_events(
                        key,
                        &mut keys,
                        || clipboard.as_mut()?.get_text(),
                        &mut ordered_input,
                    );
                }
            }
            WindowEvent::Ime(Ime::Preedit {
                window: source,
                value,
                cursor,
            }) if !interrupted && ime_enabled && *source == *window => {
                ordered_input.push(Event::Ime(egui::ImeEvent::Preedit {
                    text: value.clone(),
                    active_range_chars: cursor.map(|(start, end)| start..end),
                }));
            }
            WindowEvent::Ime(Ime::Commit {
                window: source,
                value,
            }) if !interrupted && ime_enabled && *source == *window => {
                ordered_input.push(Event::Ime(egui::ImeEvent::Commit(value.clone())));
            }
            // As in bevy_egui, Enabled/Disabled have no egui input event.
            WindowEvent::KeyboardFocusLost(_) => keys.blur(&mut ordered_input),
            WindowEvent::WindowFocused(focus) if focus.window == *window && !focus.focused => {
                keys.blur(&mut ordered_input);
            }
            WindowEvent::MouseButtonInput(button)
                if button.window == *window
                    && button.button == MouseButton::Left
                    && button.state == ButtonState::Pressed
                    && !verified =>
            {
                fallback_modifiers.push(keys.modifiers());
            }
            _ => {}
        }
    }
    if verified {
        // All primary stock slots have been validated. Reuse exactly those
        // slots, from after the previous frame's synthetic hover, and append
        // the remainder of the ordered primary input. Other contexts and
        // the later stock input writers are not touched.
        let mut ordered = ordered_input.into_iter();
        for message in start
            .cursor
            .clone()
            .read_mut(&mut output)
            .filter(|m| m.context == context)
        {
            message.event = ordered.next().expect("verified stock input slot");
        }
        output.write_batch(ordered.map(|event| EguiInputEvent { context, event }));
    } else {
        // Pointer-only synthetic fixtures and an unmatched nonproductive
        // update retain the old primary-press stamping, without reordering.
        // On an interrupted mixed frame keep actual releases and hover but
        // do not publish presses or editable keys/IME from uncertain slots.
        let mut modifiers = fallback_modifiers.into_iter();
        for message in start
            .cursor
            .clone()
            .read_mut(&mut output)
            .filter(|m| m.context == context)
        {
            if interrupted {
                if let Event::PointerButton {
                    pressed: true, pos, ..
                } = message.event
                {
                    message.event = Event::PointerMoved(pos);
                } else if !safe_interrupted_event(&message.event) {
                    message.event = Event::PointerGone;
                }
            } else if let Event::PointerButton {
                button: PointerButton::Primary,
                pressed: true,
                modifiers: old,
                ..
            } = &mut message.event
            {
                if let Some(next) = modifiers.next() {
                    *old = next;
                }
            }
        }
        if interrupted {
            keys.uninterrupted = None;
            ordered_input.retain(safe_interrupted_event);
        }
        output.write_batch(
            ordered_input
                .into_iter()
                .map(|event| EguiInputEvent { context, event }),
        );
    }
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
    world.init_resource::<EguiGlobalSettings>();
    world.init_resource::<WindowToEguiContextMap>();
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
    world.init_resource::<EguiGlobalSettings>();
    world.init_resource::<WindowToEguiContextMap>();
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

#[cfg(test)]
struct WindowInputHarness {
    app: App,
    window: Entity,
    context: Entity,
}

#[cfg(test)]
impl WindowInputHarness {
    fn new() -> Self {
        use bevy::input::{keyboard::KeyboardFocusLost, touch::TouchInput};
        use bevy::prelude::{Camera, Real, Time, Window};
        use bevy_egui::input::{
            write_egui_input_system, write_ime_messages_system, write_modifiers_keys_state_system,
            EguiFileDragAndDropMessage, ModifierKeysState,
        };

        let mut app = App::new();
        app.add_message::<WindowEvent>()
            .add_message::<Ime>()
            .add_message::<KeyboardInput>()
            .add_message::<KeyboardFocusLost>()
            .add_message::<TouchInput>()
            .add_message::<RequestRedraw>()
            .add_message::<EguiInputEvent>()
            .add_message::<EguiFileDragAndDropMessage>()
            .init_resource::<EguiGlobalSettings>()
            .init_resource::<WindowToEguiContextMap>()
            .init_resource::<ModifierKeysState>()
            .init_resource::<Time<Real>>()
            .add_plugins(plugin)
            .configure_sets(
                PreUpdate,
                (
                    EguiInputSet::InitReading,
                    EguiInputSet::FocusContext,
                    EguiInputSet::ReadBevyMessages,
                    EguiInputSet::WriteEguiEvents,
                )
                    .chain(),
            )
            .add_systems(
                PreUpdate,
                (
                    write_modifiers_keys_state_system.in_set(EguiInputSet::InitReading),
                    write_pointer_moved_and_button_messages_system
                        .in_set(EguiInputSet::FocusContext),
                    write_window_touch_messages_system.in_set(EguiInputSet::FocusContext),
                    // The actual stock writer, with the same two run gates
                    // as pinned bevy_egui. If our plugin fails to disable it,
                    // the typed Ime messages below deliver duplicate input.
                    write_ime_messages_system
                        .run_if(|s: Res<EguiGlobalSettings>| {
                            s.input_system_settings.run_write_ime_messages_system && s.enable_ime
                        })
                        .in_set(EguiInputSet::ReadBevyMessages),
                    write_egui_input_system.in_set(EguiInputSet::WriteEguiEvents),
                ),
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
        let mut map = world.resource_mut::<WindowToEguiContextMap>();
        map.window_to_contexts
            .entry(window)
            .or_default()
            .insert(context);
        map.context_to_window.insert(context, window);
        Self {
            app,
            window,
            context,
        }
    }

    fn produce(&mut self, events: Vec<WindowEvent>) {
        use bevy::prelude::Window;
        let world = self.app.world_mut();
        for event in events {
            // Winit publishes both the ordered aggregate WindowEvent and
            // each corresponding typed message. Exercise both producers
            // and the real EguiInput consumer, not an already sorted Vec.
            match &event {
                WindowEvent::Ime(ime) => {
                    world.write_message(ime.clone());
                }
                WindowEvent::KeyboardInput(key) => {
                    world.write_message(key.clone());
                }
                WindowEvent::KeyboardFocusLost(lost) => {
                    world.write_message(lost.clone());
                }
                WindowEvent::WindowFocused(focus) => {
                    if let Some(mut window) = world.get_mut::<Window>(focus.window) {
                        window.focused = focus.focused;
                    }
                }
                _ => {}
            }
            world.write_message(event);
        }
        self.app.update();
    }

    fn frame(&mut self, events: Vec<WindowEvent>) -> Vec<Event> {
        self.produce(events);
        std::mem::take(
            &mut self
                .app
                .world_mut()
                .get_mut::<EguiInput>(self.context)
                .unwrap()
                .events,
        )
    }
}

#[cfg(test)]
pub(crate) fn delivered_window_events(
    events: impl FnOnce(Entity) -> Vec<WindowEvent>,
) -> Vec<Event> {
    let mut h = WindowInputHarness::new();
    h.frame(events(h.window))
}

#[cfg(test)]
pub(crate) fn delivered_window_frames(
    frames: impl FnOnce(Entity) -> Vec<Vec<WindowEvent>>,
) -> Vec<Vec<Event>> {
    let mut h = WindowInputHarness::new();
    frames(h.window)
        .into_iter()
        .map(|frame| h.frame(frame))
        .collect()
}

#[cfg(test)]
pub(crate) fn raw_move(window: Entity, pos: egui::Pos2) -> WindowEvent {
    WindowEvent::CursorMoved(bevy::window::CursorMoved {
        window,
        position: bevy::math::Vec2::new(pos.x, pos.y),
        delta: None,
    })
}

#[cfg(test)]
fn raw_button(window: Entity, button: MouseButton, pressed: bool) -> WindowEvent {
    WindowEvent::MouseButtonInput(bevy::input::mouse::MouseButtonInput {
        window,
        button,
        state: if pressed {
            ButtonState::Pressed
        } else {
            ButtonState::Released
        },
    })
}

#[cfg(test)]
pub(crate) fn raw_primary(window: Entity, pressed: bool) -> WindowEvent {
    raw_button(window, MouseButton::Left, pressed)
}

#[cfg(test)]
fn raw_secondary(window: Entity, pressed: bool) -> WindowEvent {
    raw_button(window, MouseButton::Right, pressed)
}

#[cfg(test)]
pub(crate) fn raw_preedit(window: Entity, text: &str) -> WindowEvent {
    WindowEvent::Ime(Ime::Preedit {
        window,
        value: text.into(),
        cursor: None,
    })
}

#[cfg(test)]
pub(crate) fn raw_key(window: Entity, key_code: KeyCode, logical_key: Key) -> WindowEvent {
    WindowEvent::KeyboardInput(KeyboardInput {
        key_code,
        logical_key,
        state: ButtonState::Pressed,
        window,
        repeat: false,
        text: None,
    })
}

#[cfg(test)]
pub(crate) fn raw_commit(window: Entity, text: &str) -> WindowEvent {
    WindowEvent::Ime(Ime::Commit {
        window,
        value: text.into(),
    })
}

#[test]
fn window_input_keeps_ime_preedit_commit_and_keys_in_order_once() {
    use egui::{ImeEvent, Key as EguiKey};
    let mut h = WindowInputHarness::new();
    let settings = h.app.world().resource::<EguiGlobalSettings>();
    assert!(settings.enable_ime, "output IME remains enabled");
    assert!(!settings.input_system_settings.run_write_ime_messages_system);
    assert!(
        !settings
            .input_system_settings
            .run_write_keyboard_input_messages_system
    );
    let window = h.window;
    let foreign = h
        .app
        .world_mut()
        .spawn(bevy::prelude::Window::default())
        .id();
    let preedit = WindowEvent::Ime(Ime::Preedit {
        window,
        value: "0.5".into(),
        cursor: Some((1, 2)),
    });
    let events = h.frame(vec![
        WindowEvent::Ime(Ime::Enabled { window }),
        preedit,
        raw_key(window, KeyCode::ArrowUp, Key::ArrowUp),
        raw_commit(window, "0.5"),
        raw_key(window, KeyCode::ArrowDown, Key::ArrowDown),
        WindowEvent::Ime(Ime::Preedit {
            window,
            value: String::new(),
            cursor: None,
        }),
        WindowEvent::Ime(Ime::Disabled { window }),
        raw_commit(foreign, "foreign"),
    ]);
    assert_eq!(events.len(), 5, "{events:?}");
    assert_eq!(
        events[0],
        Event::Ime(ImeEvent::Preedit {
            text: "0.5".into(),
            active_range_chars: Some(1..2),
        })
    );
    assert!(matches!(
        &events[1],
        Event::Key {
            key: EguiKey::ArrowUp,
            pressed: true,
            ..
        }
    ));
    assert_eq!(events[2], Event::Ime(ImeEvent::Commit("0.5".into())));
    assert!(matches!(
        &events[3],
        Event::Key {
            key: EguiKey::ArrowDown,
            pressed: true,
            ..
        }
    ));
    assert_eq!(
        events[4],
        Event::Ime(ImeEvent::Preedit {
            text: String::new(),
            active_range_chars: None
        })
    );
    assert!(h.frame(vec![]).is_empty(), "no second-frame IME replay");

    // The opposite raw order must also remain distinct.
    let events = h.frame(vec![
        raw_commit(foreign, "not this window"),
        raw_commit(window, "0.6"),
        raw_key(window, KeyCode::Tab, Key::Tab),
    ]);
    assert_eq!(events.len(), 2, "{events:?}");
    assert_eq!(events[0], Event::Ime(ImeEvent::Commit("0.6".into())));
    assert!(matches!(
        &events[1],
        Event::Key {
            key: EguiKey::Tab,
            pressed: true,
            ..
        }
    ));
}

#[test]
fn window_input_respects_global_context_and_mapping_ime_gates() {
    for gate in 0..4 {
        let mut h = WindowInputHarness::new();
        let world = h.app.world_mut();
        match gate {
            0 => world.resource_mut::<EguiGlobalSettings>().enable_ime = false,
            1 => {
                world
                    .get_mut::<EguiContextSettings>(h.context)
                    .unwrap()
                    .enable_ime = false
            }
            2 => {
                world
                    .get_mut::<EguiContextSettings>(h.context)
                    .unwrap()
                    .input_system_settings
                    .run_write_ime_messages_system = false;
            }
            3 => {
                world
                    .resource_mut::<WindowToEguiContextMap>()
                    .window_to_contexts
                    .remove(&h.window);
            }
            _ => unreachable!(),
        }
        let events = h.frame(vec![
            WindowEvent::Ime(Ime::Preedit {
                window: h.window,
                value: "7".into(),
                cursor: None,
            }),
            raw_commit(h.window, "8"),
            raw_key(h.window, KeyCode::ArrowUp, Key::ArrowUp),
        ]);
        assert_eq!(events.len(), 1, "gate={gate}: {events:?}");
        assert!(matches!(
            &events[0],
            Event::Key {
                key: egui::Key::ArrowUp,
                ..
            }
        ));
    }
}

#[test]
fn window_input_ime_order_does_not_change_pointer_modifiers_or_focus_loss() {
    use bevy::input::mouse::MouseButtonInput;
    use bevy::window::{CursorMoved, WindowFocused};
    use egui::ImeEvent;

    let mut h = WindowInputHarness::new();
    let window = h.window;
    let button = |state| {
        WindowEvent::MouseButtonInput(MouseButtonInput {
            button: MouseButton::Left,
            state,
            window,
        })
    };
    let events = h.frame(vec![
        WindowEvent::CursorMoved(CursorMoved {
            window,
            position: bevy::math::Vec2::new(24., 36.),
            delta: None,
        }),
        raw_key(window, KeyCode::ShiftLeft, Key::Shift),
        button(ButtonState::Pressed),
        WindowEvent::KeyboardInput(KeyboardInput {
            key_code: KeyCode::ShiftLeft,
            logical_key: Key::Shift,
            state: ButtonState::Released,
            window,
            repeat: false,
            text: None,
        }),
        raw_commit(window, "1.5"),
        raw_key(window, KeyCode::ArrowUp, Key::ArrowUp),
        button(ButtonState::Released),
        WindowEvent::WindowFocused(WindowFocused {
            window,
            focused: false,
        }),
    ]);
    let pressed = events
        .iter()
        .find(|e| matches!(e, Event::PointerButton { pressed: true, .. }));
    assert!(matches!(pressed, Some(Event::PointerButton { modifiers, .. }) if modifiers.shift));
    let keyboard_order: Vec<_> = events
        .iter()
        .filter(|e| {
            matches!(
                e,
                Event::Ime(_) | Event::Key { .. } | Event::WindowFocused(_)
            )
        })
        .collect();
    assert_eq!(keyboard_order.len(), 3, "{events:?}");
    assert_eq!(
        keyboard_order[0],
        &Event::Ime(ImeEvent::Commit("1.5".into()))
    );
    assert!(
        matches!(keyboard_order[1], Event::Key { key: egui::Key::ArrowUp, modifiers, .. } if !modifiers.shift)
    );
    assert_eq!(keyboard_order[2], &Event::WindowFocused(false));
}

#[test]
fn window_input_interleaves_validated_stock_slots_for_all_pointer_buttons() {
    use egui::{ImeEvent, Key as EguiKey};
    let mut h = WindowInputHarness::new();
    h.app
        .world_mut()
        .get_mut::<EguiZoomFactor>(h.context)
        .unwrap()
        .zoom_factor = 2.;
    let window = h.window;
    let pos = egui::pos2(23., 45.);
    let mut raw = vec![
        raw_move(window, egui::pos2(46., 90.)),
        raw_key(window, KeyCode::ShiftLeft, Key::Shift),
        raw_commit(window, "before"),
        raw_primary(window, true),
        WindowEvent::KeyboardInput(KeyboardInput {
            key_code: KeyCode::ShiftLeft,
            logical_key: Key::Shift,
            state: ButtonState::Released,
            window,
            repeat: false,
            text: None,
        }),
        raw_key(window, KeyCode::ArrowUp, Key::ArrowUp),
        raw_primary(window, false),
    ];
    let buttons = [
        (MouseButton::Right, PointerButton::Secondary),
        (MouseButton::Middle, PointerButton::Middle),
        (MouseButton::Back, PointerButton::Extra1),
        (MouseButton::Forward, PointerButton::Extra2),
    ];
    for (button, _) in buttons {
        raw.extend([
            raw_button(window, button, true),
            raw_commit(window, "between"),
            raw_button(window, button, false),
        ]);
    }
    let events = h.frame(raw);
    assert!(!h.app.world().resource::<FrameStart>().interrupted());
    assert_eq!(events.len(), 5 + buttons.len() * 3, "{events:?}");
    assert_eq!(events[0], Event::PointerMoved(pos));
    assert_eq!(events[1], Event::Ime(ImeEvent::Commit("before".into())));
    assert!(
        matches!(&events[2], Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers } if *at == pos && modifiers.shift)
    );
    assert!(
        matches!(&events[3], Event::Key { key: EguiKey::ArrowUp, pressed: true, modifiers, .. } if !modifiers.shift)
    );
    assert_eq!(
        events[4],
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }
    );
    for (index, (_, button)) in buttons.into_iter().enumerate() {
        let at = 5 + index * 3;
        for (offset, pressed) in [(0, true), (2, false)] {
            assert_eq!(
                events[at + offset],
                Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: Modifiers::NONE
                },
            );
        }
        assert_eq!(
            events[at + 1],
            Event::Ime(ImeEvent::Commit("between".into()))
        );
    }
    assert!(h.frame(vec![]).is_empty(), "no duplicate or replay");
}

#[test]
fn window_input_interleaving_preserves_held_hover_prefix_and_second_press() {
    use egui::ImeEvent;
    let mut h = WindowInputHarness::new();
    let window = h.window;
    let first = egui::pos2(40., 60.);
    let next = egui::pos2(80., 100.);
    let events = h.frame(vec![
        raw_move(window, first),
        raw_primary(window, true),
        raw_primary(window, false),
        raw_move(window, next),
        raw_commit(window, "after release"),
    ]);
    assert!(matches!(events[2], Event::PointerButton { pos, pressed: false, .. } if pos == first));
    assert_eq!(events[3], Event::PointerMoved(first));
    assert_eq!(
        events[4],
        Event::Ime(ImeEvent::Commit("after release".into()))
    );
    let events = h.frame(vec![
        raw_commit(window, "next frame"),
        raw_primary(window, true),
        raw_primary(window, false),
    ]);
    assert_eq!(
        events[0],
        Event::PointerMoved(next),
        "synthetic hover is a separate prefix"
    );
    assert_eq!(events[1], Event::Ime(ImeEvent::Commit("next frame".into())));
    assert!(matches!(events[2], Event::PointerButton { pos, pressed: true, .. } if pos == next));
    let events = h.frame(vec![
        raw_move(window, first),
        raw_primary(window, true),
        raw_primary(window, false),
        raw_move(window, next),
        raw_commit(window, "before second press"),
        raw_primary(window, true),
        raw_primary(window, false),
    ]);
    assert_eq!(
        events[4],
        Event::Ime(ImeEvent::Commit("before second press".into()))
    );
    assert!(matches!(events[5], Event::PointerButton { pos, pressed: true, .. } if pos == next));
    assert!(
        h.frame(vec![]).is_empty(),
        "second press consumes held motion"
    );
}

#[test]
fn window_input_pointer_bridge_respects_foreign_unsupported_and_writer_gates() {
    use egui::ImeEvent;
    // 0: both supported; 1/2: global move/button disabled;
    // 3/4: context move/button disabled; 5: no mapping (zero output).
    for gate in 0..6 {
        let mut h = WindowInputHarness::new();
        let world = h.app.world_mut();
        let foreign = world.spawn(bevy::prelude::Window::default()).id();
        match gate {
            1 => {
                world
                    .resource_mut::<EguiGlobalSettings>()
                    .input_system_settings
                    .run_write_window_pointer_moved_messages = false
            }
            2 => {
                world
                    .resource_mut::<EguiGlobalSettings>()
                    .input_system_settings
                    .run_write_pointer_button_messages = false
            }
            3 => {
                world
                    .get_mut::<EguiContextSettings>(h.context)
                    .unwrap()
                    .input_system_settings
                    .run_write_window_pointer_moved_messages = false
            }
            4 => {
                world
                    .get_mut::<EguiContextSettings>(h.context)
                    .unwrap()
                    .input_system_settings
                    .run_write_pointer_button_messages = false
            }
            5 => {
                world
                    .resource_mut::<WindowToEguiContextMap>()
                    .window_to_contexts
                    .remove(&h.window);
            }
            _ => {}
        }
        let at = egui::pos2(40., 60.);
        let events = h.frame(vec![
            raw_move(foreign, egui::pos2(900., 900.)),
            raw_primary(foreign, true),
            raw_move(h.window, at),
            raw_button(h.window, MouseButton::Other(7), true),
            raw_commit(h.window, "typed"),
            raw_primary(h.window, true),
            raw_primary(h.window, false),
            raw_key(h.window, KeyCode::ArrowUp, Key::ArrowUp),
        ]);
        let moves = !matches!(gate, 1 | 3 | 5);
        let buttons = !matches!(gate, 2 | 4 | 5);
        let mut expected = Vec::new();
        if moves {
            expected.push(Event::PointerMoved(at));
        }
        if gate != 5 {
            expected.push(Event::Ime(ImeEvent::Commit("typed".into())));
        }
        if buttons {
            let pos = if moves { at } else { egui::Pos2::ZERO };
            for pressed in [true, false] {
                expected.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
            }
        }
        assert_eq!(
            &events[..events.len() - 1],
            expected.as_slice(),
            "gate={gate}, {events:?}"
        );
        assert!(matches!(
            events.last(),
            Some(Event::Key {
                key: egui::Key::ArrowUp,
                ..
            })
        ));
        assert!(
            !h.app.world().resource::<FrameStart>().interrupted(),
            "valid zero-output gate={gate}"
        );
    }
}

#[test]
fn pointer_contract_matches_nonfinite_stock_sentinels_without_relabeling() {
    let window = Entity::PLACEHOLDER;
    let sentinel = f32::from_bits(0x7fc0_1234);
    let raw_pos = egui::pos2(10., sentinel);
    let raw = [raw_move(window, raw_pos), raw_primary(window, true)];
    let raw: Vec<_> = raw.iter().collect();
    let contract = PointerContract {
        window,
        mapped: true,
        moves: true,
        buttons: true,
        zoom: 1.,
        origin: Some(egui::Pos2::ZERO),
        non_window_override: false,
    };
    let WindowEvent::CursorMoved(moved) = raw[0] else {
        panic!("expected raw cursor move");
    };
    // This is the exact pinned stock conversion, including any arithmetic
    // handling of the incoming NaN. Require identity of the converted sentinel.
    let converted = vec2_into_egui_pos2(moved.position / contract.zoom);
    assert!(converted.y.is_nan());
    let button = |pos| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    };
    let good = [Event::PointerMoved(converted), button(converted)];
    assert!(contract.verify(&raw, &good).is_ok());
    let different_payload = egui::pos2(converted.x, f32::from_bits(converted.y.to_bits() ^ 1));
    let different_finite = egui::pos2(converted.x + 1., converted.y);
    for bad in [different_payload, different_finite, egui::pos2(10., 0.)] {
        assert!(contract
            .verify(&raw, &[Event::PointerMoved(bad), good[1].clone()])
            .is_err());
        assert!(contract
            .verify(&raw, &[good[0].clone(), button(bad)])
            .is_err());
    }
    assert!(same_stock_position(
        egui::pos2(-0., f32::INFINITY),
        egui::pos2(0., f32::INFINITY)
    ));
    assert!(!same_stock_position(
        egui::pos2(0., f32::INFINITY),
        egui::pos2(0., f32::NEG_INFINITY)
    ));
}

#[test]
fn pointer_contract_rejects_entire_mismatched_sequence() {
    let window = Entity::PLACEHOLDER;
    let pos = egui::pos2(10., 20.);
    let raw = [
        raw_move(window, pos),
        raw_primary(window, true),
        raw_primary(window, false),
    ];
    let raw: Vec<_> = raw.iter().collect();
    let contract = PointerContract {
        window,
        mapped: true,
        moves: true,
        buttons: true,
        zoom: 1.,
        origin: Some(egui::Pos2::ZERO),
        non_window_override: false,
    };
    let button = |pos, button, pressed| Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let good = vec![
        Event::PointerMoved(pos),
        button(pos, PointerButton::Primary, true),
        button(pos, PointerButton::Primary, false),
    ];
    assert!(contract.verify(&raw, &good).is_ok());
    for bad in [
        vec![good[0].clone(), good[2].clone()],
        [good.clone(), vec![Event::PointerGone]].concat(),
        vec![
            good[0].clone(),
            button(pos, PointerButton::Secondary, true),
            good[2].clone(),
        ],
        vec![
            good[0].clone(),
            button(pos, PointerButton::Primary, false),
            good[2].clone(),
        ],
        vec![
            good[0].clone(),
            good[1].clone(),
            button(egui::Pos2::ZERO, PointerButton::Primary, false),
        ],
        vec![
            Event::PointerMoved(egui::Pos2::ZERO),
            good[1].clone(),
            good[2].clone(),
        ],
    ] {
        assert!(contract.verify(&raw, &bad).is_err(), "{bad:?}");
    }
}

#[cfg(test)]
#[derive(Resource, Default)]
struct CorruptNext(bool);

// Inject a bad release after the actual stock writer, not an artificial
// already-ordered egui event.
#[cfg(test)]
fn corrupt_next(
    mut corrupt: ResMut<CorruptNext>,
    start: Res<FrameStart>,
    mut output: ResMut<Messages<EguiInputEvent>>,
) {
    if std::mem::take(&mut corrupt.0) {
        let mut cursor = start.cursor.clone();
        for message in cursor.read_mut(&mut output) {
            if let Event::PointerButton {
                pressed: false,
                pos,
                ..
            } = &mut message.event
            {
                pos.x += 1.;
                return;
            }
        }
        panic!("expected stock release");
    }
}

#[cfg(test)]
pub(crate) struct EditorInputHarness {
    input: WindowInputHarness,
    nodes: Vec<(egui::accesskit::NodeId, egui::accesskit::Node)>,
}

#[cfg(test)]
impl EditorInputHarness {
    pub(crate) fn new(editor: crate::Editor) -> Self {
        use bevy_egui::{EguiContext, EguiPrimaryContextPass, EguiUserTextures};
        let mut input = WindowInputHarness::new();
        input
            .app
            .init_resource::<EguiUserTextures>()
            .init_resource::<CorruptNext>()
            .insert_resource(editor)
            .add_systems(EguiPrimaryContextPass, crate::ui)
            .add_systems(
                PreUpdate,
                corrupt_next
                    .in_set(EguiInputSet::FocusContext)
                    .after(write_pointer_moved_and_button_messages_system)
                    .before(preserve_press_modifiers),
            );
        input
            .app
            .world_mut()
            .get_mut::<EguiContext>(input.context)
            .unwrap()
            .get_mut()
            .enable_accesskit();
        Self {
            input,
            nodes: Vec::new(),
        }
    }

    pub(crate) fn window(&self) -> Entity {
        self.input.window
    }

    fn context(&self) -> Entity {
        self.input.context
    }

    pub(crate) fn world(&self) -> &bevy::prelude::World {
        self.input.app.world()
    }

    pub(crate) fn world_mut(&mut self) -> &mut bevy::prelude::World {
        self.input.app.world_mut()
    }

    pub(crate) fn corrupt_release(&mut self) {
        self.world_mut().resource_mut::<CorruptNext>().0 = true;
    }

    pub(crate) fn interrupted(&self) -> bool {
        self.world().resource::<FrameStart>().interrupted()
    }

    pub(crate) fn produce(&mut self, events: Vec<WindowEvent>) {
        self.input.produce(events);
        let context = self.context();
        self.world_mut()
            .get_mut::<EguiInput>(context)
            .unwrap()
            .screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280., 720.),
        ));
    }

    pub(crate) fn finish(&mut self) {
        use bevy_egui::{run_egui_context_pass_loop_system, EguiFullOutput};
        let context = self.context();
        run_egui_context_pass_loop_system(self.world_mut()).unwrap();
        let mut output = self
            .world_mut()
            .get_mut::<EguiFullOutput>(context)
            .unwrap()
            .0
            .take()
            .unwrap();
        if let Some(update) = output.platform_output.accesskit_update.take() {
            self.nodes = update.nodes;
        }
        // Like the other headless native tests, each rendered pass must
        // consume its texture deltas before the next FullOutput replaces it.
        output.drop_without_applying_deltas();
    }

    pub(crate) fn step(&mut self, events: Vec<WindowEvent>) {
        self.produce(events);
        self.finish();
    }

    // Observe the actual routed native events at a deterministic monotonic
    // egui input time. This controls the frame clock, not event ordering.
    fn step_at(&mut self, time: f64, events: Vec<WindowEvent>) {
        self.produce(events);
        let context = self.context();
        self.world_mut().get_mut::<EguiInput>(context).unwrap().time = Some(time);
        self.finish();
    }

    pub(crate) fn position(&self, label: &str) -> egui::Pos2 {
        let bounds = self
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label))
            .and_then(|(_, node)| node.bounds())
            .unwrap_or_else(|| panic!("missing actual accessible widget {label:?}"));
        egui::pos2(
            ((bounds.x0 + bounds.x1) / 2.) as f32,
            ((bounds.y0 + bounds.y1) / 2.) as f32,
        )
    }
}

#[test]
fn rejected_input_cannot_toggle_grid_on_release() {
    use crate::Editor;
    let root = tempfile::tempdir().unwrap();
    let mut h = EditorInputHarness::new(crate::shortcuts::tests::editor(root.path()));
    let w = h.window();
    h.step(vec![]);
    h.step(vec![]);
    let open_menu = |h: &mut EditorInputHarness| {
        h.step(vec![raw_move(w, h.position("View"))]);
        h.step(vec![raw_primary(w, true), raw_primary(w, false)]);
        h.step(vec![]);
        h.position("Grid")
    };
    let grid = open_menu(&mut h);
    let before = h.world().resource::<Editor>().canvas.show_grid;
    h.step(vec![raw_move(w, grid), raw_primary(w, true)]);
    h.corrupt_release();
    h.step(vec![raw_commit(w, "1"), raw_primary(w, false)]);
    assert!(h.interrupted());
    assert_eq!(h.world().resource::<Editor>().canvas.show_grid, before);

    let grid = open_menu(&mut h);
    h.step(vec![
        raw_move(w, grid),
        raw_primary(w, true),
        raw_primary(w, false),
    ]);
    assert_ne!(h.world().resource::<Editor>().canvas.show_grid, before);
}

#[test]
fn mismatched_stock_input_cancels_actual_stroke_and_allows_fresh_paint() {
    use crate::Editor;
    let root = tempfile::tempdir().unwrap();
    let mut h = EditorInputHarness::new(crate::shortcuts::tests::editor(root.path()));
    h.produce(vec![]);
    h.finish();
    let (frame, view) = h.world().resource::<Editor>().canvas.drawn.unwrap();
    let pos = view.to_screen(frame, egui::pos2(0.5, 0.5));
    let window = h.window();
    h.produce(vec![raw_move(window, pos), raw_primary(window, true)]);
    h.finish();
    assert!(h.world().resource::<Editor>().session.stroke().is_some());
    h.corrupt_release();
    h.produce(vec![
        raw_commit(window, "0.5"),
        raw_primary(window, false),
        raw_primary(window, true),
    ]);
    assert!(h.world().resource::<FrameStart>().interrupted());
    let input = h.world().get::<EguiInput>(h.context()).unwrap();
    assert!(!input.focused);
    assert!(
        input
            .events
            .iter()
            .any(|e| matches!(e, Event::PointerButton { pressed: false, .. })),
        "release clears held input"
    );
    assert!(
        input.events.iter().all(safe_interrupted_event),
        "{:?}",
        input.events
    );
    h.finish();
    let editor = h.world().resource::<Editor>();
    assert!(editor.session.stroke().is_none());
    assert_eq!(editor.session.revision(), 0);
    assert!(editor.session.map().dungeon().floors().is_empty());

    // A release from the refused new press and then a deliberate fresh
    // full gesture must not inherit the failed frame or stale IME value.
    h.produce(vec![raw_primary(window, false)]);
    h.finish();
    assert!(!h.world().resource::<FrameStart>().interrupted());
    h.produce(vec![
        raw_move(window, pos),
        raw_primary(window, true),
        raw_primary(window, false),
    ]);
    h.finish();
    let editor = h.world().resource::<Editor>();
    assert_eq!(editor.session.revision(), 1);
    assert!(editor
        .session
        .map()
        .dungeon()
        .at(bdrpg::spatial::Cell::new(0, 0, 0))
        .is_some());
}

#[test]
fn raw_right_input_uses_ordered_positions_and_refuses_bad_stock_release_before_recovery() {
    use crate::{canvas::View, inspect::Target, Editor};
    use bdrpg::dungeon::NodeId;
    use editor_model::Tool;
    let root = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(root.path());
    editor.session.begin_stroke((0.5, 0.5));
    editor.session.finish_stroke().unwrap();
    editor.session.save().unwrap();
    editor.session.tool = Tool::Erase;
    editor.canvas.set_view(View::new(egui::vec2(0.5, 0.5), 40.));
    let revision = editor.session.revision();
    let original = editor.session.map().dungeon().clone();
    let mut h = EditorInputHarness::new(editor);
    let window = h.window();
    h.step_at(1., vec![]);
    h.step_at(1.01, vec![]);
    let (frame, view) = h.world().resource::<Editor>().canvas.drawn.unwrap();
    let pos = view.to_screen(frame, egui::pos2(0.5, 0.5));
    let empty = view.to_screen(frame, egui::pos2(2.5, 0.5));
    h.step_at(2., vec![raw_move(window, pos), raw_secondary(window, true)]);
    h.step_at(
        2.249,
        vec![raw_secondary(window, false), raw_move(window, empty)],
    );
    {
        let e = h.world().resource::<Editor>();
        assert_eq!(e.inspected(), Some(Target::Tile(NodeId(1))));
        assert!(!e.canvas.palette_open() && !e.canvas.inspection.picking());
        assert_eq!(e.session.tool, Tool::Erase);
        assert_eq!(e.session.map().dungeon(), &original);
    }
    // A new batched right click clears the target at the actual empty press
    // location, not the trailing moved position.
    h.step_at(
        3.,
        vec![
            raw_move(window, empty),
            raw_secondary(window, true),
            raw_secondary(window, false),
            raw_move(window, pos),
        ],
    );
    assert!(h.world().resource::<Editor>().inspected().is_none());

    // Same-pass shortcut and primary input cannot steal the right gesture.
    let release_key = |mut event: WindowEvent| {
        if let WindowEvent::KeyboardInput(key) = &mut event {
            key.state = ButtonState::Released;
        }
        event
    };
    let control = raw_key(window, KeyCode::ControlLeft, Key::Control);
    let floor = raw_key(window, KeyCode::KeyF, Key::Character("f".into()));
    h.step_at(
        4.,
        vec![
            raw_move(window, pos),
            raw_secondary(window, true),
            control.clone(),
            floor.clone(),
            raw_primary(window, true),
            raw_primary(window, false),
            release_key(floor),
            release_key(control),
        ],
    );
    assert!(h.world().resource::<Editor>().canvas.right_active());
    h.step_at(4.250, vec![]);
    assert!(h.world().resource::<Editor>().canvas.palette_open());
    let (frame, _) = h.world().resource::<Editor>().canvas.drawn.unwrap();
    let ring = crate::palette::Ring::new(frame, pos).unwrap();
    let choice = crate::palette::brush_point(ring.bounds(), Tool::Floor);
    h.corrupt_release();
    h.step_at(
        4.300,
        vec![
            raw_move(window, choice),
            raw_secondary(window, false),
            raw_key(window, KeyCode::KeyF, Key::Character("f".into())),
            raw_primary(window, true),
        ],
    );
    {
        let e = h.world().resource::<Editor>();
        assert!(h.interrupted());
        assert!(!e.canvas.palette_open() && !e.canvas.right_active());
        assert_eq!(e.session.tool, Tool::Erase);
        assert_eq!(e.session.map().dungeon(), &original);
        assert_eq!(e.session.revision(), revision);
        assert!(e.inspected().is_none());
    }
    h.step_at(
        4.400,
        vec![
            raw_primary(window, false),
            release_key(raw_key(window, KeyCode::KeyF, Key::Character("f".into()))),
        ],
    );
    // A deliberate fresh right gesture followed by a deliberate fresh paint
    // works on the same input entry point without inheriting the refused pass.
    h.step_at(
        5.,
        vec![
            raw_move(window, pos),
            raw_secondary(window, true),
            raw_secondary(window, false),
        ],
    );
    assert!(!h.interrupted());
    assert_eq!(
        h.world().resource::<Editor>().inspected(),
        Some(Target::Tile(NodeId(1)))
    );
    h.step_at(
        6.,
        vec![
            raw_move(window, pos),
            raw_primary(window, true),
            raw_primary(window, false),
        ],
    );
    let e = h.world().resource::<Editor>();
    assert_eq!(e.session.revision(), revision + 1);
    assert!(e.session.map().dungeon().floors().is_empty());
}

#[test]
fn raw_paste_right_deadline_blocks_fresh_primary_before_delayed_release() {
    use crate::{canvas::View, Editor};
    use editor_model::{CellRect, Filter, Levels, Selection};
    let root = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(root.path());
    editor.session.begin_stroke((0.5, 0.5));
    editor.session.finish_stroke().unwrap();
    editor.session.save().unwrap();
    let selection = Selection {
        area: CellRect::spanning((0, 0), (0, 0)),
        levels: Levels::Active,
        filter: Filter::default(),
    };
    assert!(editor.session.copy(&selection));
    editor.canvas.selecting.copied();
    crate::selection::paste(&mut editor);
    editor.canvas.set_view(View::new(egui::vec2(0.5, 0.5), 40.));
    let copy = editor.session.clipboard().unwrap().clone();
    let rev = editor.session.revision();
    let original = editor.session.orientation();
    let mut h = EditorInputHarness::new(editor);
    let w = h.window();
    h.step_at(1., vec![]);
    h.step_at(1.01, vec![]);
    let (frame, view) = h.world().resource::<Editor>().canvas.drawn.unwrap();
    let pos = view.to_screen(frame, egui::pos2(3.5, 0.5));
    h.step_at(2., vec![raw_move(w, pos), raw_secondary(w, true)]);
    h.step_at(3.199, vec![raw_secondary(w, false)]);
    let orientation = h.world().resource::<Editor>().session.orientation();
    assert_eq!(orientation.turns, (original.turns + 1) % 4);
    // Right precedes primary in the actual Bevy window batch. Even a full
    // left click cannot place behind the pending right hold.
    h.step_at(
        4.,
        vec![
            raw_move(w, pos),
            raw_secondary(w, true),
            raw_primary(w, true),
            raw_primary(w, false),
        ],
    );
    h.step_at(5.200, vec![raw_secondary(w, false)]);
    let e = h.world().resource::<Editor>();
    assert_eq!(e.session.orientation(), orientation);
    assert_eq!(e.session.revision(), rev);
    assert_eq!(e.session.map().dungeon().floors().len(), 1);
    assert!(!e.canvas.selecting.pasting() && !e.canvas.right_active() && !e.canvas.palette_open());
    assert_eq!(e.session.clipboard(), Some(&copy));
    h.step_at(
        6.,
        vec![
            raw_move(w, pos),
            raw_secondary(w, true),
            raw_secondary(w, false),
        ],
    );
    let e = h.world().resource::<Editor>();
    assert_eq!(e.session.clipboard(), Some(&copy));
    assert_eq!(e.session.orientation(), orientation);
    assert_eq!(e.session.revision(), rev);
    crate::selection::paste(&mut h.world_mut().resource_mut::<Editor>());
    h.step_at(7., vec![]);
    h.step_at(
        8.,
        vec![
            raw_move(w, pos),
            raw_primary(w, true),
            raw_primary(w, false),
        ],
    );
    let e = h.world().resource::<Editor>();
    assert_eq!(e.session.revision(), rev + 1);
    assert_eq!(e.session.map().dungeon().floors().len(), 2);
}

#[test]
fn raw_numeric_owner_and_secondary_map_press_do_not_retarget_each_other() {
    use crate::{canvas::View, Editor};
    let root = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(root.path());
    editor.canvas.set_view(View::new(egui::vec2(0.5, 0.5), 40.));
    let mut h = EditorInputHarness::new(editor);
    let w = h.window();
    h.step_at(1., vec![]);
    h.step_at(1.01, vec![]);
    let (frame, view) = h.world().resource::<Editor>().canvas.drawn.unwrap();
    let at = view.to_screen(frame, egui::pos2(0.5, 0.5));
    // Use the actual registered elevation DragValue response, not a guessed
    // coordinate or a mocked numeric owner.
    let field_id = h.world().resource::<Editor>().number_fields[0];
    let context = h.context();
    let field = h
        .world_mut()
        .get_mut::<bevy_egui::EguiContext>(context)
        .unwrap()
        .get_mut()
        .read_response(field_id)
        .unwrap()
        .interact_rect
        .center();
    h.step_at(
        2.,
        vec![
            raw_move(w, field),
            raw_primary(w, true),
            raw_primary(w, false),
            raw_commit(w, "0.63"),
        ],
    );
    // The original valid opening-click IME draft is established first,
    // before challenging that actual owner with a secondary press. A
    // mixed-owner opening batch remains conservatively bounded (#382).
    h.step_at(2.01, vec![]);
    let draft_context = h.context();
    assert!(h
        .world_mut()
        .get_mut::<bevy_egui::EguiContext>(draft_context)
        .unwrap()
        .get_mut()
        .memory(|m| m.has_focus(field_id)));
    h.step_at(2.02, vec![raw_move(w, at), raw_secondary(w, true)]);
    h.step_at(2.300, vec![]);
    h.step_at(2.350, vec![raw_secondary(w, false)]);
    {
        let e = h.world().resource::<Editor>();
        assert!(!e.canvas.palette_open() && !e.canvas.right_active());
        assert!(e.inspected().is_none());
        assert_eq!(e.session.revision(), 0);
        assert!(e.session.map().dungeon().floors().is_empty());
    }
    // Submit the original draft without retyping anything. Losing that
    // IME prefix must fail this exact-height assertion and the first paint.
    h.step_at(3., vec![raw_key(w, KeyCode::Enter, Key::Enter)]);
    h.step_at(3.1, vec![]);
    assert_eq!(
        h.world().resource::<Editor>().session.elevation,
        bdrpg::spatial::Elevation::from_tenths(63).unwrap()
    );
    let (frame, view) = h.world().resource::<Editor>().canvas.drawn.unwrap();
    let pos = view.to_screen(frame, egui::pos2(0.5, 0.5));
    h.step_at(
        5.,
        vec![
            raw_move(w, pos),
            raw_primary(w, true),
            raw_primary(w, false),
        ],
    );
    let e = h.world().resource::<Editor>();
    assert_eq!(e.session.revision(), 1);
    assert!(e
        .session
        .map()
        .dungeon()
        .at(bdrpg::spatial::Cell {
            x: 0,
            z: 0,
            level: bdrpg::spatial::Elevation::from_tenths(63).unwrap(),
        })
        .is_some());
}

#[test]
fn raw_batched_field_opening_ime_and_secondary_press_cannot_retarget_or_author() {
    use crate::{canvas::View, inspect::Target, Editor};
    use bdrpg::{
        dungeon::NodeId,
        spatial::{Cell, Elevation},
    };

    let root = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(root.path());
    editor.session.begin_stroke((0.5, 0.5));
    editor.session.finish_stroke().unwrap();
    editor.session.save().unwrap();
    editor.canvas.set_view(View::new(egui::vec2(0.5, 0.5), 40.));
    let before = editor.session.map().dungeon().clone();
    let revision = editor.session.revision();
    let mut h = EditorInputHarness::new(editor);
    let w = h.window();
    h.step_at(1., vec![]);
    h.step_at(1.01, vec![]);
    let (frame, view) = h.world().resource::<Editor>().canvas.drawn.unwrap();
    let at = view.to_screen(frame, egui::pos2(0.5, 0.5));
    let field_id = h.world().resource::<Editor>().number_fields[0];
    let field_position = |h: &mut EditorInputHarness| {
        let context = h.context();
        h.world_mut()
            .get_mut::<bevy_egui::EguiContext>(context)
            .unwrap()
            .get_mut()
            .read_response(field_id)
            .unwrap()
            .interact_rect
            .center()
    };
    let field = field_position(&mut h);
    h.step_at(
        2.,
        vec![
            raw_move(w, field),
            raw_primary(w, true),
            raw_primary(w, false),
            raw_commit(w, "0.63"),
            raw_move(w, at),
            raw_secondary(w, true),
        ],
    );
    // A mixed-owner opening batch stays conservatively bounded (#382).
    // This checks the field-first denial, not preservation of an ambiguous
    // text suffix (the separate valid split-opening case checks retention).
    let assert_denied = |h: &EditorInputHarness| {
        let e = h.world().resource::<Editor>();
        assert!(!e.canvas.right_active() && !e.canvas.palette_open());
        assert!(e.inspected().is_none());
        assert_eq!(e.session.map().dungeon(), &before);
        assert_eq!(e.session.revision(), revision);
    };
    assert_denied(&h);
    h.step_at(2.250, vec![]);
    assert_denied(&h);
    h.step_at(2.300, vec![raw_secondary(w, false)]);
    assert_denied(&h);

    // Leave the ambiguous owner behind, then make a genuinely fresh valid
    // numeric gesture and paint at the submitted exact height.
    let release = |mut event: WindowEvent| {
        if let WindowEvent::KeyboardInput(key) = &mut event {
            key.state = ButtonState::Released;
        }
        event
    };
    let esc = raw_key(w, KeyCode::Escape, Key::Escape);
    h.step_at(3., vec![esc.clone(), release(esc)]);
    h.step_at(3.01, vec![]);
    let field = field_position(&mut h);
    h.step_at(
        4.,
        vec![
            raw_move(w, field),
            raw_primary(w, true),
            raw_primary(w, false),
            raw_commit(w, "0.71"),
        ],
    );
    h.step_at(4.01, vec![]);
    let enter = raw_key(w, KeyCode::Enter, Key::Enter);
    h.step_at(4.02, vec![enter.clone(), release(enter)]);
    h.step_at(4.03, vec![]);
    let level = Elevation::from_tenths(71).unwrap();
    assert_eq!(h.world().resource::<Editor>().session.elevation, level);
    let (frame, view) = h.world().resource::<Editor>().canvas.drawn.unwrap();
    let at = view.to_screen(frame, egui::pos2(1.5, 0.5));
    h.step_at(
        5.,
        vec![raw_move(w, at), raw_primary(w, true), raw_primary(w, false)],
    );
    let e = h.world().resource::<Editor>();
    assert_eq!(e.session.revision(), revision + 1);
    let placed = e.session.map().dungeon().at(Cell { x: 1, z: 0, level });
    assert!(placed.is_some() && placed != Some(NodeId(1)));
    // A genuinely fresh secondary click must also recover from the refused
    // prior hold, inspect the new exact tile and leave authored state alone.
    let (frame, view) = e.canvas.drawn.unwrap();
    let at = view.to_screen(frame, egui::pos2(1.5, 0.5));
    h.step_at(6., vec![raw_move(w, at), raw_secondary(w, true)]);
    h.step_at(6.249, vec![raw_secondary(w, false)]);
    let e = h.world().resource::<Editor>();
    assert_eq!(e.inspected(), placed.map(Target::Tile));
    assert_eq!(e.session.revision(), revision + 1);
    assert!(!e.canvas.right_active() && !e.canvas.palette_open());
}

#[test]
fn raw_claimed_right_input_drops_tab_direction_and_productive_suffix_before_focus_traversal() {
    use crate::{canvas::View, Editor};
    use editor_model::Tool;

    for split in [false, true] {
        for reverse in [false, true] {
            for arrow_suffix in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let mut editor = crate::shortcuts::tests::editor(root.path());
                editor.canvas.set_view(View::new(egui::vec2(0.5, 0.5), 40.));
                editor.session.tool = Tool::Erase;
                let before = editor.session.map().dungeon().clone();
                let level = editor.session.elevation;
                let revision = editor.session.revision();
                let mut h = EditorInputHarness::new(editor);
                let w = h.window();
                h.step_at(1., vec![]);
                h.step_at(1.01, vec![]);
                let (frame, view) = h.world().resource::<Editor>().canvas.drawn.unwrap();
                let at = view.to_screen(frame, egui::pos2(0.5, 0.5));
                let mut events = vec![raw_move(w, at), raw_secondary(w, true)];
                if split {
                    h.step_at(2., std::mem::take(&mut events));
                    assert!(h.world().resource::<Editor>().canvas.right_active());
                }
                if reverse {
                    events.push(raw_key(w, KeyCode::ShiftLeft, Key::Shift));
                }
                let release = |mut event: WindowEvent| {
                    if let WindowEvent::KeyboardInput(key) = &mut event {
                        key.state = ButtonState::Released;
                    }
                    event
                };
                let tab = raw_key(w, KeyCode::Tab, Key::Tab);
                events.extend([tab.clone(), release(tab)]);
                if reverse {
                    events.push(release(raw_key(w, KeyCode::ShiftLeft, Key::Shift)));
                }
                // A pure Tab/Shift+Tab plus productive suffix independently
                // protects the reset of egui's queued Next/Previous direction.
                // A following arrow would overwrite that direction before UI
                // dispatch, so test that case in its own separate schedule.
                if arrow_suffix {
                    let arrow = raw_key(w, KeyCode::ArrowUp, Key::ArrowUp);
                    events.extend([arrow.clone(), release(arrow)]);
                }
                let space = raw_key(w, KeyCode::Space, Key::Space);
                events.extend([raw_commit(w, "0.63"), space.clone(), release(space)]);
                h.step_at(if split { 2.020 } else { 2. }, events);
                let context = h.context();
                let focus = h
                    .world_mut()
                    .get_mut::<bevy_egui::EguiContext>(context)
                    .unwrap()
                    .get_mut()
                    .memory(|m| m.focused());
                assert!(
                    focus.is_none(),
                    "{split} {reverse} {arrow_suffix}: focus changed to {focus:?}"
                );
                let e = h.world().resource::<Editor>();
                assert!(e.canvas.right_active());
                assert_eq!(e.session.elevation, level);
                assert_eq!(e.session.revision(), revision);
                assert_eq!(e.session.map().dungeon(), &before);
                h.step_at(2.250, vec![]);
                let focus = h
                    .world_mut()
                    .get_mut::<bevy_egui::EguiContext>(context)
                    .unwrap()
                    .get_mut()
                    .memory(|m| m.focused());
                assert!(
                    focus.is_none(),
                    "{split} {reverse} {arrow_suffix}: deferred focus {focus:?}"
                );
                assert!(h.world().resource::<Editor>().canvas.palette_open());
                let (frame, _) = h.world().resource::<Editor>().canvas.drawn.unwrap();
                let ring = crate::palette::Ring::new(frame, at).unwrap();
                let choice = crate::palette::brush_point(ring.bounds(), Tool::Floor);
                h.step_at(2.300, vec![raw_move(w, choice), raw_secondary(w, false)]);
                let e = h.world().resource::<Editor>();
                assert!(!e.canvas.right_active() && !e.canvas.palette_open());
                assert_eq!(e.session.tool, Tool::Floor);
                assert_eq!(e.session.elevation, level);
                assert_eq!(e.session.revision(), revision);
                assert_eq!(e.session.map().dungeon(), &before);
                h.step_at(
                    3.,
                    vec![raw_move(w, at), raw_primary(w, true), raw_primary(w, false)],
                );
                let e = h.world().resource::<Editor>();
                assert_eq!(e.session.revision(), revision + 1);
                assert_eq!(e.session.map().dungeon().floors().len(), 1);
            }
        }
    }
}

#[test]
fn raw_tab_before_secondary_press_keeps_the_existing_focus_traversal_owner() {
    use crate::{canvas::View, Editor};

    let root = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(root.path());
    editor.canvas.set_view(View::new(egui::vec2(0.5, 0.5), 40.));
    let revision = editor.session.revision();
    let before = editor.session.map().dungeon().clone();
    let mut h = EditorInputHarness::new(editor);
    let w = h.window();
    h.step_at(1., vec![]);
    h.step_at(1.01, vec![]);
    let (frame, view) = h.world().resource::<Editor>().canvas.drawn.unwrap();
    let at = view.to_screen(frame, egui::pos2(0.5, 0.5));
    let mut up = raw_key(w, KeyCode::Tab, Key::Tab);
    if let WindowEvent::KeyboardInput(key) = &mut up {
        key.state = ButtonState::Released;
    }
    h.step_at(
        2.,
        vec![
            raw_key(w, KeyCode::Tab, Key::Tab),
            up,
            raw_move(w, at),
            raw_secondary(w, true),
        ],
    );
    h.step_at(2.250, vec![]);
    let context = h.context();
    let focus = h
        .world_mut()
        .get_mut::<bevy_egui::EguiContext>(context)
        .unwrap()
        .get_mut()
        .memory(|m| m.focused());
    assert!(focus.is_some(), "earlier Tab still traverses focus");
    {
        let e = h.world().resource::<Editor>();
        assert!(!e.canvas.right_active() && !e.canvas.palette_open());
        assert!(e.inspected().is_none());
        assert_eq!(e.session.revision(), revision);
    }
    h.step_at(2.300, vec![raw_secondary(w, false)]);
    let e = h.world().resource::<Editor>();
    assert!(!e.canvas.right_active() && !e.canvas.palette_open());
    assert_eq!(e.session.map().dungeon(), &before);
    assert_eq!(e.session.revision(), revision);
}

// #382 committed mixed-owner regressions. These named tests compare
// actual WindowEvent/typed delivery with an independently constructed ordered
// egui input sequence. No product behavior is altered.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(crate) enum I382Input {
    Move(egui::Pos2),
    Button(egui::Pos2, PointerButton, bool),
    Commit(&'static str),
    Preedit(&'static str),
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum I382Case {
    SuffixOnly,
    PrefixOnly,
    Both,
    Split,
    SplitPrefix,
    /// `Both` and `Split` as winit sends them, with an empty Preedit before each Commit.
    PlatformBoth,
    PlatformSplit,
    /// `PlatformBoth` from an input method that clears its composition after each Commit too.
    ClearedBoth,
    Ambiguous,
    PriorPreedit,
    MixedPreedit,
    EmptyTerminal,
    Between,
    ClearBetween,
    LiveAfter,
}

#[cfg(test)]
impl I382Case {
    pub(crate) const ALL: [Self; 9] = [
        Self::SuffixOnly,
        Self::PrefixOnly,
        Self::Both,
        Self::Split,
        Self::SplitPrefix,
        Self::PlatformBoth,
        Self::PlatformSplit,
        Self::ClearedBoth,
        Self::Ambiguous,
    ];

    /// The text after the click belongs to the newly opened field.
    pub(crate) fn accepts_suffix(self) -> bool {
        matches!(
            self,
            Self::SuffixOnly
                | Self::Both
                | Self::Split
                | Self::SplitPrefix
                | Self::PlatformBoth
                | Self::PlatformSplit
                | Self::ClearedBoth
        )
    }

    pub(crate) const FIND_NEGATIVES: [Self; 6] = [
        Self::PriorPreedit,
        Self::MixedPreedit,
        Self::EmptyTerminal,
        Self::Between,
        Self::ClearBetween,
        Self::LiveAfter,
    ];

    pub(crate) fn batches(self, pos: egui::Pos2, suffix: &'static str) -> Vec<Vec<I382Input>> {
        use I382Input::*;
        let prefix = Commit("9");
        let click = vec![
            Move(pos),
            Button(pos, PointerButton::Primary, true),
            Button(pos, PointerButton::Primary, false),
        ];
        let after = Commit(suffix);
        match self {
            Self::SuffixOnly => vec![[click, vec![after]].concat()],
            Self::PrefixOnly => vec![[vec![prefix], click].concat()],
            Self::Both => vec![[vec![prefix], click, vec![after]].concat()],
            Self::Split => vec![vec![prefix], click, vec![after]],
            Self::SplitPrefix => vec![vec![prefix], [click, vec![after]].concat()],
            Self::PlatformBoth => {
                vec![[vec![Preedit(""), prefix], click, vec![Preedit(""), after]].concat()]
            }
            Self::PlatformSplit => vec![vec![Preedit(""), prefix], click, vec![Preedit(""), after]],
            Self::ClearedBoth => vec![[
                vec![Preedit(""), prefix, Preedit("")],
                click,
                vec![Preedit(""), after, Preedit("")],
            ]
            .concat()],
            Self::ClearBetween => vec![vec![
                prefix,
                Move(pos),
                Button(pos, PointerButton::Primary, true),
                Preedit(""),
                Button(pos, PointerButton::Primary, false),
                after,
            ]],
            Self::LiveAfter => vec![[vec![prefix], click, vec![after, Preedit("7")]].concat()],
            Self::PriorPreedit => vec![
                vec![Preedit("7")],
                [vec![prefix], click, vec![after]].concat(),
            ],
            Self::MixedPreedit => vec![[vec![Preedit("7"), prefix], click, vec![after]].concat()],
            Self::EmptyTerminal => vec![[vec![Commit(""), prefix], click, vec![after]].concat()],
            Self::Between => vec![vec![
                prefix,
                Move(pos),
                Button(pos, PointerButton::Primary, true),
                Commit("8"),
                Button(pos, PointerButton::Primary, false),
                after,
            ]],
            Self::Ambiguous => vec![[
                vec![prefix],
                click,
                vec![
                    Button(pos, PointerButton::Secondary, true),
                    after,
                    Button(pos, PointerButton::Secondary, false),
                ],
            ]
            .concat()],
        }
    }
}

#[cfg(test)]
impl EditorInputHarness {
    pub(crate) fn i382_context(&mut self) -> egui::Context {
        let entity = self.context();
        self.world_mut()
            .get_mut::<bevy_egui::EguiContext>(entity)
            .unwrap()
            .get_mut()
            .clone()
    }

    pub(crate) fn i382_node_id(&self, label: &str) -> egui::accesskit::NodeId {
        self.nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label))
            .map(|(id, _)| *id)
            .unwrap_or_else(|| panic!("missing actual accessible widget {label:?}"))
    }

    pub(crate) fn i382_disabled(&self, label: &str) -> Option<bool> {
        self.nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label))
            .map(|(_, node)| node.is_disabled())
    }

    pub(crate) fn i382_click(&mut self, time: f64, pos: egui::Pos2) {
        let w = self.window();
        self.step_at(
            time,
            vec![
                raw_move(w, pos),
                raw_primary(w, true),
                raw_primary(w, false),
            ],
        );
        self.step_at(time + 0.01, vec![]);
    }

    pub(crate) fn i382_settle(&mut self, time: f64) {
        self.step_at(time, vec![]);
        self.step_at(time + 0.01, vec![]);
    }

    pub(crate) fn i382_key(&mut self, time: f64, key_code: KeyCode, logical_key: Key) {
        let w = self.window();
        let press = raw_key(w, key_code, logical_key);
        let mut release = press.clone();
        let WindowEvent::KeyboardInput(input) = &mut release else {
            unreachable!();
        };
        input.state = ButtonState::Released;
        self.step_at(time, vec![press, release]);
        self.i382_settle(time + 0.01);
    }

    pub(crate) fn i382_batch(&mut self, time: f64, raw: bool, batch: &[I382Input]) {
        use I382Input::*;
        let w = self.window();
        // Explicit independent ordered oracle (not a copy of actual adapter
        // output), including all pointer positions, buttons and IME commits.
        let expected: Vec<Event> = batch
            .iter()
            .map(|e| match *e {
                Move(pos) => Event::PointerMoved(pos),
                Button(pos, button, pressed) => Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
                Commit(text) => Event::Ime(egui::ImeEvent::Commit(text.into())),
                Preedit(text) => Event::Ime(egui::ImeEvent::Preedit {
                    text: text.into(),
                    active_range_chars: None,
                }),
            })
            .collect();
        let incoming: Vec<WindowEvent> = batch
            .iter()
            .map(|e| match *e {
                Move(pos) => raw_move(w, pos),
                Button(_, PointerButton::Primary, pressed) => raw_primary(w, pressed),
                Button(_, PointerButton::Secondary, pressed) => raw_secondary(w, pressed),
                Button(..) => panic!("unsupported investigation button"),
                Commit(text) => raw_commit(w, text),
                Preedit(text) => raw_preedit(w, text),
            })
            .collect();
        let world = self.world();
        let settings = world.resource::<EguiGlobalSettings>();
        assert!(settings.enable_ime);
        assert!(!settings.input_system_settings.run_write_ime_messages_system);
        let local = world.get::<EguiContextSettings>(self.context()).unwrap();
        assert!(local.enable_ime && local.input_system_settings.run_write_ime_messages_system);
        self.produce(if raw { incoming } else { vec![] });
        assert!(!self.interrupted(), "actual adapter interrupted");
        let context = self.context();
        let mut input = self.world_mut().get_mut::<EguiInput>(context).unwrap();
        if raw {
            assert_eq!(
                input.events, expected,
                "actual stock/ordered adapter output"
            );
        } else {
            assert!(
                input.events.is_empty(),
                "ordered control had extra raw input"
            );
            input.events = expected;
        }
        input.time = Some(time);
        self.finish();
    }
}

// #463: already-delivered delayed AccessKit actions must not retarget Map List rows.
// Observe addresses from real UI output; no OS screen-reader latency claim.
#[cfg(test)]
mod map_list_delayed_address {
    use super::*;
    use crate::{
        canvas::MapMode,
        dialogs::{self, After, Dialog},
        inspect::Target,
        Editor,
    };
    use bdrpg::{project::MapId, records::MapRecords, spatial::Elevation};
    use editor_model::{Clipboard, Orientation, Session, Tool};
    use egui::accesskit::{Action, ActionRequest, Node, NodeId, Role, TreeId};
    use std::{collections::BTreeMap, path::PathBuf};

    #[derive(Clone, Debug, Eq, PartialEq)]
    struct MapReceipt {
        id: MapId,
        name: String,
        records: MapRecords,
        revision: u64,
        undo_depth: usize,
        can_undo: bool,
        can_redo: bool,
    }

    fn maps(s: &Session) -> Vec<MapReceipt> {
        s.project()
            .maps()
            .iter()
            .map(|(&id, m)| MapReceipt {
                id,
                name: m.name.clone(),
                records: m.dungeon().records(),
                revision: s.map_revision(id),
                undo_depth: m.retained_undo_depth(),
                can_undo: m.can_undo(),
                can_redo: m.can_redo(),
            })
            .collect()
    }

    #[derive(Debug, Eq, PartialEq)]
    struct Receipt {
        active: MapId,
        directory: PathBuf,
        maps: Vec<MapReceipt>,
        unsaved: bool,
        manifest: Vec<u8>,
        feedback: Option<String>,
        tool: Tool,
        mode: MapMode,
        elevation: Elevation,
        inspected: Option<Target>,
        clipboard: Option<Clipboard>,
        orientation: Orientation,
    }

    fn receipt(h: &EditorInputHarness) -> Receipt {
        let e = h.world().resource::<Editor>();
        Receipt {
            active: e.session.map_id(),
            directory: e.session.directory().to_owned(),
            maps: maps(&e.session),
            unsaved: e.session.unsaved(),
            manifest: std::fs::read(e.session.directory().join("project.json")).unwrap(),
            feedback: e.message.clone(),
            tool: e.session.tool,
            mode: e.canvas.mode(),
            elevation: e.session.elevation,
            inspected: e.inspected(),
            clipboard: e.session.clipboard().cloned(),
            orientation: e.session.orientation(),
        }
    }

    fn selected(h: &EditorInputHarness) -> MapId {
        h.world().resource::<Editor>().selected
    }

    // Compare the actual adjacent retained history states, not just flags,
    // restoring the exact current state before the UI run.
    type Revision = (MapRecords, u64);
    type Edges = BTreeMap<MapId, (Option<Revision>, Option<Revision>)>;

    fn history_edges(s: &mut Session) -> Edges {
        let active = s.map_id();
        let ids: Vec<_> = s.project().maps().keys().copied().collect();
        let state = |s: &Session| (s.map().dungeon().records(), s.revision());
        let mut result = BTreeMap::new();
        for id in ids {
            assert!(s.open_map(id));
            let current = state(s);
            let prior = if s.can_undo() {
                assert!(s.undo());
                let value = state(s);
                assert!(s.redo());
                assert_eq!(state(s), current);
                Some(value)
            } else {
                None
            };
            let future = if s.can_redo() {
                assert!(s.redo());
                let value = state(s);
                assert!(s.undo());
                assert_eq!(state(s), current);
                Some(value)
            } else {
                None
            };
            result.insert(id, (prior, future));
        }
        assert!(s.open_map(active));
        result
    }

    fn populate(s: &mut Session, names: [&str; 2], offset: f32) {
        assert_eq!(s.add_map(names[0]).unwrap(), MapId(2));
        assert_eq!(s.add_map(names[1]).unwrap(), MapId(3));
        for n in 1..=3 {
            assert!(s.open_map(MapId(n)));
            for x in [offset + n as f32 * 4. + 0.5, offset + n as f32 * 4. + 2.5] {
                s.begin_stroke((x, 0.5));
                assert!(s.finish_stroke().unwrap());
            }
            assert!(s.undo());
            assert!(s.can_undo() && s.can_redo());
        }
        assert!(s.open_map(MapId(1)));
        s.save().unwrap();
        assert!(!s.unsaved());
    }

    fn actionable<'a>(h: &'a EditorInputHarness, label: &str) -> (NodeId, &'a Node) {
        let matches: Vec<_> = h
            .nodes
            .iter()
            .filter(|(_, node)| {
                node.label() == Some(label)
                    && node.role() == Role::Button
                    && node.supports_action(Action::Click)
                    && !node.is_disabled()
            })
            .map(|(id, node)| (*id, node))
            .collect();
        assert_eq!(
            matches.len(),
            1,
            "expected one drawn enabled clickable Button for {label:?}"
        );
        matches[0]
    }

    fn address(h: &EditorInputHarness, label: &str) -> NodeId {
        actionable(h, label).0
    }

    fn position(h: &EditorInputHarness, label: &str) -> egui::Pos2 {
        let bounds = actionable(h, label)
            .1
            .bounds()
            .unwrap_or_else(|| panic!("missing actual accessible bounds for {label:?}"));
        assert!(
            bounds.x0.is_finite()
                && bounds.y0.is_finite()
                && bounds.x1.is_finite()
                && bounds.y1.is_finite()
                && bounds.x0 < bounds.x1
                && bounds.y0 < bounds.y1
        );
        egui::pos2(
            ((bounds.x0 + bounds.x1) / 2.) as f32,
            ((bounds.y0 + bounds.y1) / 2.) as f32,
        )
    }

    fn deliver(h: &mut EditorInputHarness, time: f64, node: NodeId) {
        h.produce(vec![]);
        let context = h.context();
        {
            let mut input = h.world_mut().get_mut::<EguiInput>(context).unwrap();
            input.time = Some(time);
            // Inject the already-delivered accessibility request at the egui
            // input boundary. Raw pointer steps still use the stock producer.
            input
                .events
                .push(Event::AccessKitActionRequest(ActionRequest {
                    target_tree: TreeId::ROOT,
                    target_node: node,
                    action: Action::Click,
                    data: None,
                }));
        }
        h.finish();
    }

    fn diagnose(
        h: &mut EditorInputHarness,
        delayed: NodeId,
        current: &str,
        expected: MapId,
        time: f64,
    ) -> (MapId, MapId, NodeId) {
        let before = receipt(h);
        let before_selected = selected(h);
        assert_eq!(before_selected, MapId(1));
        let fresh = address(h, current);
        println!(
            "old AccessKit node {delayed:?}, current {fresh:?}, aliased={}",
            delayed == fresh
        );
        deliver(h, time, delayed);
        let stale_selected = selected(h);
        let stale_effect = receipt(h);

        // The positive control must not pass vacuously if the old request
        // already selected the fresh row. First select map 1 deliberately.
        let neutral = address(h, "1  Map 1");
        deliver(h, time + 0.1, neutral);
        assert_eq!(selected(h), MapId(1));
        assert_eq!(
            receipt(h),
            before,
            "fresh neutral row changed authored state"
        );
        let fresh = address(h, current);
        deliver(h, time + 0.2, fresh);
        assert_eq!(
            selected(h),
            expected,
            "fresh addressed current row did not work"
        );
        assert_eq!(receipt(h), before, "fresh row changed authored state");
        assert_eq!(
            stale_effect, before,
            "delayed addressed row changed authored state"
        );
        (stale_selected, before_selected, fresh)
    }

    #[test]
    fn delayed_map_list_address_after_deleting_earlier_row() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        populate(&mut editor.session, ["Court", "Walk"], 0.);
        let mut expected_history = history_edges(&mut editor.session);
        expected_history.remove(&MapId(2));
        let mut h = EditorInputHarness::new(editor);
        let w = h.window();
        h.step_at(1., vec![]);
        h.step_at(1.01, vec![]);
        let delayed = address(&h, "2  Court");
        let surviving_address = address(&h, "3  Walk");
        let before_delete = receipt(&h);
        assert!(!before_delete.unsaved);

        // Genuine Map List context menu, not a direct delete_map call.
        let row = position(&h, "2  Court");
        h.step_at(
            2.,
            vec![
                raw_move(w, row),
                raw_secondary(w, true),
                raw_secondary(w, false),
            ],
        );
        h.step_at(2.01, vec![]);
        let item = position(&h, "Delete…");
        h.step_at(
            2.1,
            vec![
                raw_move(w, item),
                raw_primary(w, true),
                raw_primary(w, false),
            ],
        );
        h.step_at(2.11, vec![]);
        assert!(matches!(
            h.world().resource::<Editor>().dialog,
            Some(Dialog::Delete(MapId(2)))
        ));
        let confirm = position(&h, "Delete");
        h.step_at(2.2, vec![raw_move(w, confirm), raw_primary(w, true)]);
        h.step_at(2.21, vec![raw_primary(w, false)]);
        h.step_at(2.22, vec![]);
        let after_delete = receipt(&h);
        assert!(h.world().resource::<Editor>().dialog.is_none());
        assert_eq!(after_delete.active, MapId(1));
        assert!(after_delete.unsaved);
        assert_eq!(after_delete.manifest, before_delete.manifest);
        let expected_maps: Vec<_> = before_delete
            .maps
            .into_iter()
            .filter(|m| m.id != MapId(2))
            .collect();
        assert_eq!(
            after_delete.maps, expected_maps,
            "legitimate delete changed survivors"
        );
        // Compare adjacent history on the surviving maps after both controls
        // even if the delayed activation itself later fails the assertion.
        let (stale_selected, before_selected, fresh) =
            diagnose(&mut h, delayed, "3  Walk", MapId(3), 3.);
        let actual_history = history_edges(&mut h.world_mut().resource_mut::<Editor>().session);
        assert_eq!(actual_history, expected_history);
        assert_eq!(
            stale_selected, before_selected,
            "delayed addressed row selected a different live map; old={delayed:?} current={fresh:?}"
        );
        assert_ne!(delayed, fresh, "retired row address aliases live row");
        assert_eq!(
            surviving_address, fresh,
            "surviving map lost its stable address"
        );
    }

    #[test]
    fn delayed_map_list_address_after_opening_same_numbered_project() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        populate(&mut editor.session, ["Court", "Walk"], 0.);
        let old_path = editor.session.directory().join("project.json");
        let old_bytes = std::fs::read(&old_path).unwrap();
        let next = root.path().join("second-project");
        let mut next_session = Session::create(&next).unwrap();
        populate(&mut next_session, ["New Court", "New Walk"], 20.);
        let expected_maps: Vec<_> = maps(&next_session)
            .into_iter()
            .map(|m| (m.id, m.name, m.records))
            .collect();
        drop(next_session);

        let mut h = EditorInputHarness::new(editor);
        h.step_at(1., vec![]);
        h.step_at(1.01, vec![]);
        let delayed = address(&h, "2  Court");

        // Production open completion seam after a path was chosen. The
        // clean old project needs no Unsaved prompt or actual file picker.
        dialogs::request(
            &mut h.world_mut().resource_mut::<Editor>(),
            After::Open(next.clone()),
        );
        h.step_at(2., vec![]);
        h.step_at(2.01, vec![]);
        let opened = receipt(&h);
        assert_eq!(opened.directory, next);
        assert_eq!(opened.active, MapId(1));
        assert!(!opened.unsaved);
        assert!(opened
            .maps
            .iter()
            .all(|m| m.revision == 0 && m.undo_depth == 0 && !m.can_undo && !m.can_redo));
        assert_eq!(
            opened
                .maps
                .iter()
                .map(|m| (m.id, m.name.clone(), m.records.clone()))
                .collect::<Vec<_>>(),
            expected_maps
        );
        let (stale_selected, before_selected, fresh) =
            diagnose(&mut h, delayed, "2  New Court", MapId(2), 3.);
        assert_eq!(std::fs::read(&old_path).unwrap(), old_bytes);
        assert_eq!(
            stale_selected, before_selected,
            "delayed addressed row selected a different live map; old={delayed:?} current={fresh:?}"
        );
        assert_ne!(delayed, fresh, "retired document address aliases live row");
    }

    #[test]
    fn delayed_map_list_address_after_reopening_same_path() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        populate(&mut editor.session, ["Court", "Walk"], 0.);
        let path = editor.session.directory().to_owned();
        let mut h = EditorInputHarness::new(editor);
        h.step_at(1., vec![]);
        h.step_at(1.01, vec![]);
        let delayed = address(&h, "2  Court");
        let old = receipt(&h);
        assert!(!old.unsaved);

        // Same pathname still creates a new incarnation via the real Open completion.
        dialogs::request(
            &mut h.world_mut().resource_mut::<Editor>(),
            After::Open(path.clone()),
        );
        h.step_at(2., vec![]);
        h.step_at(2.01, vec![]);
        let opened = receipt(&h);
        assert_eq!(opened.directory, path);
        assert_eq!(opened.active, MapId(1));
        assert_eq!(opened.manifest, old.manifest);
        assert!(!opened.unsaved);
        assert!(opened
            .maps
            .iter()
            .all(|m| m.revision == 0 && m.undo_depth == 0 && !m.can_undo && !m.can_redo));
        assert_eq!(
            opened
                .maps
                .iter()
                .map(|m| (&m.id, &m.name, &m.records))
                .collect::<Vec<_>>(),
            old.maps
                .iter()
                .map(|m| (&m.id, &m.name, &m.records))
                .collect::<Vec<_>>()
        );
        let (stale_selected, before_selected, fresh) =
            diagnose(&mut h, delayed, "2  Court", MapId(2), 3.);
        assert_eq!(
            stale_selected, before_selected,
            "delayed same-path address selected a live map; old={delayed:?} current={fresh:?}"
        );
        assert_ne!(
            delayed, fresh,
            "same-path reopen reused a retired row address"
        );
    }

    #[test]
    fn map_list_address_survives_committed_rename() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        populate(&mut editor.session, ["Court", "Walk"], 0.);
        let expected_history = history_edges(&mut editor.session);
        let mut h = EditorInputHarness::new(editor);
        let w = h.window();
        h.step_at(1., vec![]);
        h.step_at(1.01, vec![]);
        let original_address = address(&h, "2  Court");
        let sibling_address = address(&h, "3  Walk");
        let mut expected = receipt(&h);
        assert!(!expected.unsaved);

        // The actual row context menu enters the real rename TextEdit, which starts
        // a selected-all fresh draft. Only the same typed MapId survives the rename.
        let row = position(&h, "2  Court");
        h.step_at(
            2.,
            vec![
                raw_move(w, row),
                raw_secondary(w, true),
                raw_secondary(w, false),
            ],
        );
        h.step_at(2.01, vec![]);
        let rename = position(&h, "Rename");
        h.step_at(
            2.1,
            vec![
                raw_move(w, rename),
                raw_primary(w, true),
                raw_primary(w, false),
            ],
        );
        h.step_at(2.11, vec![]);
        h.step_at(2.12, vec![]);
        let context = h.context();
        let focused = h
            .world_mut()
            .get_mut::<bevy_egui::EguiContext>(context)
            .unwrap()
            .get_mut()
            .memory(|m| m.focused())
            .expect("rename field has focus");
        assert!(h
            .nodes
            .iter()
            .any(|(id, node)| *id == NodeId(focused.value())
                && node.role() == Role::TextInput
                && !node.is_disabled()));
        assert!(h
            .world()
            .resource::<Editor>()
            .renaming
            .as_ref()
            .is_some_and(|r| r.id == MapId(2) && r.started));
        h.step_at(2.2, vec![raw_commit(w, "Gallery")]);
        assert_eq!(
            h.world()
                .resource::<Editor>()
                .renaming
                .as_ref()
                .unwrap()
                .text,
            "Gallery"
        );
        let enter = raw_key(w, KeyCode::Enter, Key::Enter);
        let mut release = enter.clone();
        let WindowEvent::KeyboardInput(input) = &mut release else {
            unreachable!("raw Enter is keyboard input");
        };
        input.state = ButtonState::Released;
        h.step_at(2.3, vec![enter]);
        h.step_at(2.31, vec![release]);
        h.step_at(2.32, vec![]);
        assert!(h.world().resource::<Editor>().renaming.is_none());
        expected
            .maps
            .iter_mut()
            .find(|m| m.id == MapId(2))
            .unwrap()
            .name = "Gallery".into();
        expected.unsaved = true;
        assert_eq!(
            receipt(&h),
            expected,
            "rename changed unrelated authored state"
        );
        let current = address(&h, "2  Gallery");
        assert_eq!(
            current, original_address,
            "same map lost its address on rename"
        );
        assert_eq!(
            address(&h, "3  Walk"),
            sibling_address,
            "sibling address changed"
        );
        let neutral = address(&h, "1  Map 1");
        deliver(&mut h, 3., neutral);
        assert_eq!(selected(&h), MapId(1));
        deliver(&mut h, 3.1, original_address);
        assert_eq!(
            selected(&h),
            MapId(2),
            "same typed map address no longer selects the renamed map"
        );
        assert_eq!(receipt(&h), expected);
        assert_eq!(
            history_edges(&mut h.world_mut().resource_mut::<Editor>().session),
            expected_history
        );
    }
}
