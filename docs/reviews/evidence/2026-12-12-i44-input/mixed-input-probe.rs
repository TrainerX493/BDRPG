mod input {
    include!(env!("PRESS_INPUT_SRC"));
}

use bevy::{
    app::{App, PreUpdate},
    ecs::schedule::IntoScheduleConfigs,
    input::{
        ButtonState,
        keyboard::{Key, KeyCode, KeyboardFocusLost, KeyboardInput},
        mouse::{MouseButton, MouseButtonInput},
        touch::{TouchInput, TouchPhase},
    },
    math::Vec2,
    prelude::{Entity, MessageReader, Single},
    window::{CursorMoved, PrimaryWindow, WindowEvent, WindowFocused},
};
use bevy_egui::{
    EguiContext, EguiContextSettings, EguiGlobalSettings, EguiInput, EguiOutput, EguiPreUpdateSet,
    EguiZoomFactor, PrimaryEguiContext,
    EguiInputSet,
    egui::{Event, Modifiers, PointerButton, Pos2, pos2},
    input::{
        EguiContextPointerPosition, EguiContextPointerTouchId, EguiInputEvent, ModifierKeysState,
        WindowToEguiContextMap, write_modifiers_keys_state_system,
        write_pointer_moved_and_button_messages_system, write_window_touch_messages_system,
    },
};

struct Probe {
    app: App,
    window: Entity,
    context: Entity,
}

fn store_events(mut reader: MessageReader<EguiInputEvent>, mut target: Single<&mut EguiInput>) {
    target.events.extend(reader.read().map(|message| message.event.clone()));
}

impl Probe {
    fn new() -> Self {
        let mut app = App::new();
        app.add_message::<WindowEvent>()
            .add_message::<KeyboardInput>()
            .add_message::<KeyboardFocusLost>()
            .add_message::<TouchInput>()
            .add_message::<EguiInputEvent>()
            .init_resource::<EguiGlobalSettings>()
            .init_resource::<ModifierKeysState>()
            .init_resource::<WindowToEguiContextMap>()
            .configure_sets(
                PreUpdate,
                (
                    EguiInputSet::InitReading,
                    EguiInputSet::FocusContext,
                    EguiInputSet::ReadBevyMessages,
                    EguiInputSet::WriteEguiEvents,
                ).chain().in_set(EguiPreUpdateSet::ProcessInput),
            )
            .configure_sets(PreUpdate, (EguiPreUpdateSet::ProcessInput, EguiPreUpdateSet::BeginPass).chain())
            .add_systems(PreUpdate, write_modifiers_keys_state_system.in_set(EguiInputSet::InitReading))
            .add_systems(
                PreUpdate,
                (write_pointer_moved_and_button_messages_system, write_window_touch_messages_system)
                    .in_set(EguiInputSet::FocusContext),
            )
            .add_systems(PreUpdate, store_events.in_set(EguiInputSet::WriteEguiEvents));
        #[cfg(not(old))]
        app.add_plugins(input::plugin);
        #[cfg(old)]
        app.add_systems(
            PreUpdate,
            input::preserve_press_modifiers
                .in_set(EguiInputSet::FocusContext)
                .after(write_pointer_moved_and_button_messages_system)
                .before(write_window_touch_messages_system),
        );
        // Mirror TimePlugin between fixed ticks: message buffers do not swap.
        if std::env::args().nth(2).as_deref() == Some("waiting") {
            app.world_mut().resource_mut::<bevy::ecs::message::MessageRegistry>().should_update =
                bevy::ecs::message::ShouldUpdateMessages::Waiting;
        }
        let window = app.world_mut().spawn(PrimaryWindow).id();
        let context = app.world_mut().spawn((
            EguiContext::default(),
            EguiContextSettings::default(),
            EguiZoomFactor { zoom_factor: 1.5 },
            EguiContextPointerPosition::default(),
            EguiContextPointerTouchId::default(),
            EguiInput::default(),
            EguiOutput::default(),
            PrimaryEguiContext,
        )).id();
        app.world_mut().resource_mut::<WindowToEguiContextMap>()
            .window_to_contexts.entry(window).or_default().insert(context);
        Self { app, window, context }
    }

    fn move_mouse(&mut self, x: f32, y: f32) {
        self.app.world_mut().write_message(WindowEvent::CursorMoved(CursorMoved {
            window: self.window,
            position: Vec2::new(x, y),
            delta: None,
        }));
    }

    fn click(&mut self) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.app.world_mut().write_message(WindowEvent::MouseButtonInput(MouseButtonInput {
                window: self.window,
                button: MouseButton::Left,
                state,
            }));
        }
    }

    fn key(&mut self, key_code: KeyCode, state: ButtonState) {
        let logical_key =
            if matches!(key_code, KeyCode::ControlLeft | KeyCode::ControlRight) { Key::Control }
            else { Key::Shift };
        let event = KeyboardInput {
            key_code,
            logical_key,
            state,
            text: None,
            repeat: false,
            window: self.window,
        };
        self.app.world_mut().write_message(event.clone());
        self.app.world_mut().write_message(WindowEvent::KeyboardInput(event));
    }

    fn focus(&mut self, focused: bool) {
        self.app.world_mut().write_message(WindowEvent::WindowFocused(WindowFocused {
            window: self.window,
            focused,
        }));
    }

    fn keyboard_focus_lost(&mut self) {
        self.app.world_mut().write_message(KeyboardFocusLost);
        self.app.world_mut().write_message(WindowEvent::KeyboardFocusLost(KeyboardFocusLost));
    }

    fn touch(&mut self, phase: TouchPhase) {
        let touch = TouchInput {
            phase,
            position: Vec2::new(900.0, 600.0),
            window: self.window,
            force: None,
            id: 1,
        };
        self.app.world_mut().write_message(touch);
        self.app.world_mut().write_message(WindowEvent::TouchInput(touch));
    }

    fn frame(&mut self) -> Vec<(Pos2, Modifiers)> {
        self.app.update();
        let mut target = self.app.world_mut().entity_mut(self.context);
        let mut target = target.get_mut::<EguiInput>().unwrap();
        let events = std::mem::take(&mut target.events);
        println!("{events:?}");
        events.into_iter().filter_map(|event| match event {
            Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers } =>
                Some((pos, modifiers)),
            _ => None,
        }).collect()
    }
}

fn main() {
    use ButtonState::{Pressed, Released};
    use KeyCode::{ControlLeft, ControlRight, ShiftRight};
    let mut probe = Probe::new();
    probe.move_mouse(600.0, 450.0);
    let mode = std::env::args().nth(1).unwrap();
    match mode.as_str() {
        "multiple" => {
            probe.key(ControlLeft, Pressed);
            probe.key(ControlRight, Pressed);
            probe.key(ControlLeft, Released);
            probe.click();
            probe.key(ControlRight, Released);
            probe.key(ShiftRight, Pressed);
            probe.click();
            probe.key(ShiftRight, Released);
            probe.move_mouse(750.0, 525.0);
            probe.click();
            let clicks = probe.frame();
            assert_eq!(clicks.len(), 3);
            assert_eq!(clicks.iter().map(|(pos, _)| *pos).collect::<Vec<_>>(),
                vec![pos2(400.0, 300.0), pos2(400.0, 300.0), pos2(500.0, 350.0)]);
            assert_eq!(clicks.iter().map(|(_, mods)| (mods.ctrl, mods.shift, mods.command)).collect::<Vec<_>>(),
                vec![(true, false, true), (false, true, false), (false, false, false)]);
        }
        "focus" => {
            probe.key(ControlLeft, Pressed);
            probe.frame();
            probe.focus(false);
            probe.frame();
            probe.keyboard_focus_lost();
            probe.focus(true);
            probe.click();
            assert!(!probe.frame()[0].1.ctrl);
            probe.key(ControlRight, Pressed);
            probe.click();
            assert!(probe.frame()[0].1.ctrl);
        }
        "mixed" => {
            probe.frame();
            probe.touch(TouchPhase::Started);
            probe.touch(TouchPhase::Ended);
            let taps = probe.frame();
            assert_eq!(taps.len(), 1);
            assert!(!taps[0].1.ctrl && !taps[0].1.shift);
            probe.click();
            probe.move_mouse(750.0, 525.0);
            probe.key(ControlRight, Pressed);
            probe.click();
            probe.key(ControlRight, Released);
            let clicks = probe.frame();
            assert_eq!(clicks.len(), 2);
            assert_eq!(clicks[1].0, pos2(500.0, 350.0));
            assert!(clicks[1].1.ctrl, "a preceding unmatched primary press lost Ctrl on the later, position-correct mouse press");
        }
        "interleaved" => {
            probe.key(ControlRight, Pressed);
            probe.click();
            probe.key(ControlRight, Released);
            probe.touch(TouchPhase::Started);
            probe.touch(TouchPhase::Ended);
            let clicks = probe.frame();
            assert_eq!(clicks.len(), 2);
            assert!(clicks[0].1.ctrl, "mouse click lost press-time Ctrl");
            assert!(!clicks[1].1.ctrl && !clicks[1].1.shift, "touch inherited mouse modifiers");
        }
        "frames" | "frames-touch" => {
            probe.frame();
            probe.key(ControlLeft, Pressed);
            probe.click();
            probe.key(ControlLeft, Released);
            if mode == "frames-touch" {
                probe.touch(TouchPhase::Started);
                probe.touch(TouchPhase::Ended);
            }
            let first = probe.frame();
            assert!(first[0].1.ctrl && !first[0].1.shift, "first-frame press lost Ctrl");
            if mode == "frames-touch" {
                assert_eq!(first.len(), 2);
                assert!(!first[1].1.ctrl && !first[1].1.shift, "touch inherited mouse modifiers");
            }
            probe.move_mouse(750.0, 525.0);
            probe.key(ShiftRight, Pressed);
            probe.click();
            probe.key(ShiftRight, Released);
            probe.key(ControlRight, Pressed);
            probe.click();
            probe.key(ControlRight, Released);
            let second = probe.frame();
            println!("second {second:?}");
            assert_eq!(second.len(), 2);
            assert_eq!(second[0].0, pos2(500.0, 350.0));
            assert!(second[0].1.shift && !second[0].1.ctrl, "second-frame press lost press-time Shift");
            assert!(second[1].1.ctrl && !second[1].1.shift, "second-frame press lost press-time Ctrl");
        }

        "fuzz" => {
            use KeyCode::ShiftLeft;
            let waiting = std::env::args().nth(2).as_deref() == Some("waiting");
            let mut seed: u64 = std::env::args().nth(3).map(|s| s.parse().unwrap()).unwrap_or(1) | 1;
            let mut rand = move |n: u64| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed % n };
            let mut held = [false; 4];
            let mut logical = (false, false);
            let mut x = 600.0f32;
            let (mut mouse_total, mut touch_total, mut ticks) = (0, 0, 0);
            for frame in 0..400 {
                if waiting && rand(4) == 0 {
                    ticks += 1;
                    probe.app.world_mut().resource_mut::<bevy::ecs::message::MessageRegistry>().should_update =
                        bevy::ecs::message::ShouldUpdateMessages::Ready;
                }
                let mut expected = vec![];
                let mut touched = false;
                let mut focus_lost = false;
                let mut key_events = vec![];
                for _ in 0..rand(7) {
                    match rand(6) {
                        0 | 5 => {
                            let k = rand(4) as usize;
                            held[k] = !held[k];
                            probe.key([ControlLeft, ControlRight, ShiftLeft, ShiftRight][k], if held[k] { Pressed } else { Released });
                            key_events.push((k < 2, held[k]));
                        }
                        1 | 2 => {
                            x += 1.0;
                            probe.move_mouse(x, 450.0);
                            probe.click();
                            expected.push((pos2(x / 1.5, 300.0), held[0] || held[1], held[2] || held[3]));
                        }
                        3 if !touched => {
                            probe.touch(TouchPhase::Started);
                            probe.touch(TouchPhase::Ended);
                            touched = true;
                        }
                        4 => {
                            probe.keyboard_focus_lost();
                            held = [false; 4];
                            focus_lost = true;
                        }
                        _ => {}
                    }
                }
                if focus_lost { logical = (false, false); }
                for (ctrl, pressed) in key_events { if ctrl { logical.0 = pressed } else { logical.1 = pressed } }
                let got = probe.frame();
                assert_eq!(got.len(), expected.len() + touched as usize, "frame {frame}: press count");
                for (i, (pos, ctrl, shift)) in expected.iter().enumerate() {
                    assert_eq!(got[i].0, *pos, "frame {frame}: mouse press {i} position");
                    assert_eq!((got[i].1.ctrl, got[i].1.shift), (*ctrl, *shift), "frame {frame}: mouse press {i} modifiers");
                    assert_eq!(got[i].1.command, *ctrl, "frame {frame}: mouse press {i} command");
                }
                if touched {
                    let t = got[expected.len()];
                    assert_eq!(t.0, pos2(600.0, 400.0), "frame {frame}: touch position");
                    assert_eq!((t.1.ctrl, t.1.shift), logical, "frame {frame}: touch modifiers changed");
                }
                mouse_total += expected.len();
                touch_total += touched as usize;
            }
            eprintln!("fuzz ok: {mouse_total} mouse presses, {touch_total} touch taps, {ticks} buffer swaps");
        }
        _ => unreachable!(),
    }
}
