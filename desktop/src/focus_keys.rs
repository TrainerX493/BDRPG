//! Keys that were already down when the window gained focus.
//!
//! X11 keeps repeating such a key and the first repeat to arrive looks like a fresh press, so
//! coming back to the editor would take a step. winit names these keys in synthetic presses, which
//! Bevy drops. It passes them on only in the raw winit events.
use crate::input::HeldKeys;
use bevy::prelude::{App, IntoScheduleConfigs, MessageReader, PreUpdate, ResMut};
use bevy::winit::{converters::convert_physical_key_code, RawWinitWindowEvent};
use bevy_egui::EguiInputSet;
use winit::event::WindowEvent;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        PreUpdate,
        note_keys_already_down.in_set(EguiInputSet::InitReading),
    );
}

fn note_keys_already_down(
    mut events: MessageReader<RawWinitWindowEvent>,
    mut keys: ResMut<HeldKeys>,
) {
    for raw in events.read() {
        match &raw.event {
            WindowEvent::Focused(false) => keys.forget_already_down(),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: true,
                ..
            } if event.state.is_pressed() => {
                keys.already_down(convert_physical_key_code(event.physical_key));
            }
            _ => {}
        }
    }
}
