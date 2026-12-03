use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, EguiPlugin::default()))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .add_systems(EguiPrimaryContextPass, probe)
        .run();
}

fn probe(mut contexts: EguiContexts, mut clicks: Local<u32>) -> Result {
    egui::Window::new("BDRPG desktop probe").show(contexts.ctx_mut()?, |ui| {
        if ui.button("Check pointer input").clicked() {
            *clicks += 1;
        }
        ui.label(format!("Clicks: {}", *clicks));
    });
    Ok(())
}
