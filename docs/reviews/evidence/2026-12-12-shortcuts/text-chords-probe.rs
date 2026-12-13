// Append only to a disposable desktop/src/shortcuts.rs on 50e0138 or e4b4b13.
#[cfg(all(test, not(target_os = "macos")))]
mod text_chord_probe {
    use super::*;
    use bevy::ecs::message::Messages;
    use bevy::input::{
        keyboard::{
            Key as Native,
            KeyCode::{self, *},
            KeyboardInput,
        },
        ButtonState::{Pressed, Released},
    };
    use bevy::prelude::{App, Entity};
    use bevy::window::{PrimaryWindow, WindowEvent};
    use bevy_egui::input::{EguiInputEvent, ModifierKeysState};
    use bevy_egui::{EguiContext, EguiGlobalSettings, PrimaryEguiContext};
    use editor_model::Session;
    use egui::RawInput;

    struct Rig {
        app: App,
        window: Entity,
        ctx: egui::Context,
        editor: Editor,
        text: String,
        _root: tempfile::TempDir,
    }

    fn letter(text: &str) -> Native {
        Native::Character(text.into())
    }

    impl Rig {
        fn new() -> Self {
            let root = tempfile::tempdir().unwrap();
            let session = Session::create(&root.path().join("project")).unwrap();
            let path = root.path().join("keys.conf");
            fs::write(
                &path,
                "Wall=Ctrl+Alt+A\nDoor=Alt+A\nFill=Ctrl+Alt+W\nClear=Ctrl+Alt+U\n",
            )
            .unwrap();
            let map = Keymap::from_path(Ok(path), session.directory());
            assert!(map.path.is_ok());
            let editor = Editor::new(session, map, None, None);
            let mut app = App::new();
            app.add_message::<WindowEvent>()
                .add_message::<EguiInputEvent>()
                .init_resource::<EguiGlobalSettings>()
                .init_resource::<ModifierKeysState>()
                .add_plugins(crate::input::plugin);
            let window = app.world_mut().spawn(PrimaryWindow).id();
            let camera = app.world_mut().spawn(PrimaryEguiContext).id();
            let ctx = app
                .world_mut()
                .get_mut::<EguiContext>(camera)
                .unwrap()
                .get_mut()
                .clone();
            Self {
                app,
                window,
                ctx,
                editor,
                text: "North Abbey".into(),
                _root: root,
            }
        }

        fn raw(
            &mut self,
            held: &[KeyCode],
            code: KeyCode,
            logical: Native,
            repeat: bool,
        ) -> RawInput {
            let modifier = |code| match code {
                ControlLeft => Native::Control,
                AltLeft => Native::Alt,
                AltRight => Native::AltGraph,
                ShiftLeft => Native::Shift,
                _ => panic!("not a probe modifier"),
            };
            let mut emit = |key_code, logical_key: Native, state, repeat| {
                let text = match &logical_key {
                    Native::Character(ch) if state == Pressed => Some(ch.clone()),
                    _ => None,
                };
                self.app
                    .world_mut()
                    .write_message(WindowEvent::KeyboardInput(KeyboardInput {
                        window: self.window,
                        key_code,
                        logical_key,
                        state,
                        repeat,
                        text,
                    }));
            };
            for &m in held {
                emit(m, modifier(m), Pressed, false);
            }
            emit(code, logical.clone(), Pressed, false);
            if repeat {
                emit(code, logical.clone(), Pressed, true);
            }
            emit(code, logical, Released, false);
            for &m in held.iter().rev() {
                emit(m, modifier(m), Released, false);
            }
            self.app.update();
            let events = self
                .app
                .world_mut()
                .resource_mut::<Messages<EguiInputEvent>>()
                .drain()
                .map(|msg| msg.event)
                .collect();
            RawInput {
                events,
                ..Default::default()
            }
        }

        fn field(&mut self, raw: RawInput) -> String {
            let output = self.ctx.run_ui(raw, |ui| {
                route(ui.ctx(), &mut self.editor);
                let response = ui.text_edit_singleline(&mut self.text);
                if !response.has_focus() {
                    response.request_focus();
                }
            });
            let copied = output
                .platform_output
                .commands
                .iter()
                .find_map(|cmd| {
                    if let egui::OutputCommand::CopyText(s) = cmd {
                        Some(s.clone())
                    } else {
                        None
                    }
                })
                .unwrap_or_default();
            output.drop_without_applying_deltas();
            assert!(self.ctx.text_edit_focused());
            assert_eq!(self.editor.session.tool, Tool::Floor);
            assert!(!self.editor.session.unsaved());
            assert!(self.editor.message.is_none());
            copied
        }
    }

    #[test]
    fn composed_text_survives_another_letter() {
        let mut failures = Vec::new();
        for (held, repeat, split) in [
            (&[ControlLeft, AltRight][..], false, true),
            (&[ControlLeft, AltRight][..], false, false),
            (&[AltRight][..], false, true),
            (&[ControlLeft, AltLeft][..], false, false),
            (&[ShiftLeft, AltRight, ControlLeft][..], true, false),
        ] {
            for (code, symbol) in [
                (KeyA, "ą"),
                (KeyH, "ħ"),
                (KeyK, "ķ"),
                (KeyU, "ü"),
                (KeyW, "ŵ"),
                (KeyZ, "ż"),
            ] {
                let mut r = Rig::new();
                r.field(RawInput::default());
                let left = r.raw(&[], ArrowLeft, Native::ArrowLeft, false);
                r.field(left);
                let mut chord = r.raw(held, code, letter(symbol), repeat);
                assert_eq!(
                    chord
                        .events
                        .iter()
                        .filter(|e| matches!(e, Event::Text(t) if t == symbol))
                        .count(),
                    if repeat { 2 } else { 1 }
                );
                assert!(chord.events.iter().any(|e| matches!(e, Event::Key { pressed: true, modifiers, .. } if modifiers.alt && modifiers.ctrl == held.contains(&ControlLeft))));
                let follow = r.raw(&[], KeyE, letter("e"), false);
                if split {
                    r.field(chord);
                    r.field(follow);
                } else {
                    chord.events.extend(follow.events);
                    r.field(chord);
                }
                let expected = format!("North Abbe{}ey", symbol.repeat(if repeat { 2 } else { 1 }));
                if r.text != expected {
                    failures.push(format!(
                        "{held:?}+{code:?} repeat={repeat} split={split}: {:?} != {expected:?}",
                        r.text
                    ));
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn native_map_chords_and_recorder_still_work() {
        let mut r = Rig::new();
        let both = &[ControlLeft, AltRight][..];
        for (held, code, symbol, tool) in [
            (both, KeyA, "ą", Tool::Wall),
            (&[AltRight][..], KeyA, "ą", Tool::Door),
            (both, KeyW, "ŵ", Tool::Fill),
            (both, KeyU, "ü", Tool::Clear),
        ] {
            let raw = r.raw(held, code, letter(symbol), false);
            r.ctx
                .run_ui(raw, |ui| route(ui.ctx(), &mut r.editor))
                .drop_without_applying_deltas();
            assert_eq!(r.editor.session.tool, tool);
        }
        let mut r = Rig::new();
        r.field(RawInput::default());
        let mut draft = r.editor.keymap.edit();
        draft.recording = draft
            .bindings
            .iter()
            .position(|b| b.action == Action::Brush(Tool::Wall));
        r.editor.dialog = Some(dialogs::Dialog::Shortcuts(draft));
        let raw = r.raw(both, KeyH, letter("ħ"), false);
        r.ctx
            .run_ui(raw, |ui| {
                route(ui.ctx(), &mut r.editor);
                if let Some(dialogs::Dialog::Shortcuts(draft)) = &mut r.editor.dialog {
                    draft.capture(ui.ctx());
                }
            })
            .drop_without_applying_deltas();
        let Some(dialogs::Dialog::Shortcuts(draft)) = r.editor.dialog.take() else {
            panic!()
        };
        assert!(draft.recording.is_none() && draft.error.is_none());
        r.editor.keymap.bindings = draft.bindings;
        let raw = r.raw(both, KeyH, letter("ħ"), false);
        egui::Context::default()
            .run_ui(raw, |ui| route(ui.ctx(), &mut r.editor))
            .drop_without_applying_deltas();
        assert_eq!(r.editor.session.tool, Tool::Wall);
    }

    #[test]
    fn ordinary_commands_and_nontext_keys_keep_their_meaning() {
        let mut r = Rig::new();
        r.field(RawInput::default());
        let ctrl = &[ControlLeft];
        let raw = r.raw(ctrl, KeyW, letter("w"), false);
        r.field(raw);
        assert_eq!(r.text, "North ");
        let raw = r.raw(ctrl, KeyZ, letter("z"), false);
        r.field(raw);
        assert_eq!(r.text, "North Abbey");
        let raw = r.raw(ctrl, KeyA, letter("a"), false);
        r.field(raw);
        let raw = r.raw(ctrl, KeyC, letter("c"), false);
        assert_eq!(r.field(raw), "North Abbey");
        assert_eq!(r.text, "North Abbey");
        let raw = r.raw(ctrl, KeyX, letter("x"), false);
        assert_eq!(r.field(raw), "North Abbey");
        assert!(r.text.is_empty());
        let mut raw = r.raw(ctrl, KeyV, letter("v"), false);
        raw.events.push(Event::Paste("East Tower".into())); // No OS clipboard in the harness.
        r.field(raw);
        assert_eq!(r.text, "East Tower");
        let raw = r.raw(
            &[ControlLeft, AltRight],
            Backspace,
            Native::Backspace,
            false,
        );
        r.field(raw);
        assert_eq!(r.text, "East ");
        let raw = r.raw(ctrl, KeyA, letter("a"), false);
        r.field(raw);
        let raw = r.raw(&[ControlLeft, AltRight], KeyA, letter("ą"), false);
        r.field(raw);
        let raw = r.raw(&[], KeyE, letter("e"), false);
        r.field(raw);
        assert_eq!(r.text, "ąe");
    }
}
