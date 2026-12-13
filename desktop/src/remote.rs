//! Agent remote control. Built with `--features remote` and started with `BDRPG_REMOTE=1`, the
//! editor listens for the Bevy Remote Protocol on 127.0.0.1 (port 15702, or `BRP_EXTRAS_PORT`),
//! so an agent can take screenshots and send keys, text and mouse input to the running editor.
//! The port has no authentication, so it opens only when both are set.
//! docs/agents/remote-control.md says how to connect and what the port exposes.

use bevy::prelude::*;

/// The environment variable that turns remote control on in a `remote` build.
pub const ENABLE: &str = "BDRPG_REMOTE";

/// Whether the variable asks for remote control: set to anything but empty or "0".
fn requested(value: Option<std::ffi::OsString>) -> bool {
    value.is_some_and(|v| !v.is_empty() && v != "0")
}

pub fn plugin(app: &mut App) {
    let requested = requested(std::env::var_os(ENABLE));
    #[cfg(feature = "remote")]
    if requested {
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
        warn!("{ENABLE} is set: remote control is listening on localhost with no authentication");
    } else {
        info!("This build has remote control; set {ENABLE}=1 to turn it on");
    }
    #[cfg(not(feature = "remote"))]
    if requested {
        warn!(
            "{ENABLE} is set, but this build has no remote control; rebuild with --features remote"
        );
    }
    let _ = app;
}

#[cfg(test)]
mod tests {
    use super::requested;

    #[test]
    fn only_a_non_empty_value_other_than_zero_turns_it_on() {
        assert!(!requested(None));
        assert!(!requested(Some("".into())));
        assert!(!requested(Some("0".into())));
        assert!(requested(Some("1".into())));
        assert!(requested(Some("yes".into())));
    }
}
