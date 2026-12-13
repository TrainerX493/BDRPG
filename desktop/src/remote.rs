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
    {
        let (port, _) = bevy_brp_extras::BrpExtrasPlugin::default().get_effective_port();
        install(app, requested, port);
    }
    #[cfg(not(feature = "remote"))]
    if requested {
        warn!(
            "{ENABLE} is set, but this build has no remote control; rebuild with --features remote"
        );
    }
    let _ = app;
}

/// Opens remote control on `port` if it was requested and nothing else holds the port, and says
/// whether it did.
///
/// The remote server binds in the background and fails without a word, so a port already held,
/// for example by another editor, would leave this one deaf while an agent drove the other. The
/// port is therefore tried here first, and remote control stays off if it is taken. Another
/// program could still take the port between this check and the server's bind.
#[cfg(feature = "remote")]
fn install(app: &mut App, requested: bool, port: u16) -> bool {
    if !requested {
        info!("This build has remote control; set {ENABLE}=1 to turn it on");
        return false;
    }
    if let Err(error) = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)) {
        error!(
            "{ENABLE} is set, but port {port} on localhost is not free ({error}); remote control \
             stays off. Close whatever holds it or set BRP_EXTRAS_PORT to another port"
        );
        return false;
    }
    cap_waits(app);
    app.add_plugins(bevy_brp_extras::BrpExtrasPlugin::with_port(port));
    warn!(
        "{ENABLE} is set: remote control is listening on localhost:{port} with no authentication"
    );
    true
}

/// The editor sleeps until a window event, and up to a minute while unfocused, but remote
/// requests are answered between frames and a screenshot takes several. Wake at least every
/// 50 ms; the bench's continuous mode is left alone.
#[cfg(feature = "remote")]
fn cap_waits(app: &mut App) {
    use bevy::winit::{UpdateMode, WinitSettings};
    use std::time::Duration;

    const WAIT: Duration = Duration::from_millis(50);
    let Some(mut settings) = app.world_mut().get_resource_mut::<WinitSettings>() else {
        warn!(
            "WinitSettings is not set yet, so remote requests may wait for the next window event"
        );
        return;
    };
    let settings = &mut *settings;
    for mode in [&mut settings.focused_mode, &mut settings.unfocused_mode] {
        if let UpdateMode::Reactive { wait, .. } = mode {
            *wait = (*wait).min(WAIT);
        }
    }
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

    #[cfg(feature = "remote")]
    mod remote {
        use super::super::install;
        use bevy::prelude::*;
        use bevy::winit::{UpdateMode, WinitSettings};
        use bevy_brp_extras::{BrpExtrasPlugin, PortConfigured};
        use std::time::Duration;

        fn app() -> App {
            let mut app = App::new();
            app.insert_resource(WinitSettings::desktop_app());
            app
        }

        fn waits(app: &App) -> Vec<Duration> {
            let settings = app.world().resource::<WinitSettings>();
            [&settings.focused_mode, &settings.unfocused_mode]
                .into_iter()
                .filter_map(|mode| match mode {
                    UpdateMode::Reactive { wait, .. } => Some(*wait),
                    UpdateMode::Continuous => None,
                })
                .collect()
        }

        fn free_port() -> u16 {
            let probe = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
            probe.local_addr().unwrap().port()
        }

        #[test]
        fn remote_control_stays_off_unless_requested() {
            let mut app = app();
            let before = waits(&app);

            assert!(!install(&mut app, false, free_port()));
            assert!(!app.is_plugin_added::<BrpExtrasPlugin<PortConfigured>>());
            assert_eq!(waits(&app), before);
        }

        #[test]
        fn a_taken_port_leaves_remote_control_off() {
            let held = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
            let port = held.local_addr().unwrap().port();
            let mut app = app();
            let before = waits(&app);

            assert!(!install(&mut app, true, port));
            assert!(!app.is_plugin_added::<BrpExtrasPlugin<PortConfigured>>());
            assert!(!app.is_plugin_added::<BrpExtrasPlugin>());
            assert_eq!(waits(&app), before);
        }

        #[test]
        fn a_free_port_opens_remote_control_and_caps_the_waits() {
            let mut app = app();

            assert!(install(&mut app, true, free_port()));
            assert!(app.is_plugin_added::<BrpExtrasPlugin<PortConfigured>>());
            let waits = waits(&app);
            assert_eq!(waits.len(), 2);
            assert!(
                waits.iter().all(|wait| *wait <= Duration::from_millis(50)),
                "{waits:?}"
            );
        }
    }
}
