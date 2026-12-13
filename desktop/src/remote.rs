//! Agent remote control. Built with `--features remote`, the editor listens for the Bevy Remote
//! Protocol on 127.0.0.1 (port 15702, or `BRP_EXTRAS_PORT`), so an agent can take screenshots
//! and send keys, text and mouse input to the running editor. docs/agents/remote-control.md
//! says how to connect. Without the feature this plugin adds nothing and no port opens.

use bevy::prelude::*;

#[cfg_attr(not(feature = "remote"), allow(unused_variables))]
pub fn plugin(app: &mut App) {
    #[cfg(feature = "remote")]
    {
        use bevy::winit::{UpdateMode, WinitSettings};
        use std::time::Duration;

        // The editor sleeps until a window event, and up to a minute while unfocused, but remote
        // requests are answered between frames and a screenshot takes several. Wake at least
        // every 50 ms; the bench's continuous mode is left alone.
        const WAIT: Duration = Duration::from_millis(50);
        if let Some(mut settings) = app.world_mut().get_resource_mut::<WinitSettings>() {
            let settings = &mut *settings;
            for mode in [&mut settings.focused_mode, &mut settings.unfocused_mode] {
                if let UpdateMode::Reactive { wait, .. } = mode {
                    *wait = (*wait).min(WAIT);
                }
            }
        }
        app.add_plugins(bevy_brp_extras::BrpExtrasPlugin::default());
    }
}
