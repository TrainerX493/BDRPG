//! Agent remote control. Built with `--features remote` and started with `BDRPG_REMOTE=1`, the
//! editor listens for the Bevy Remote Protocol on 127.0.0.1 (port 15702, or `BRP_EXTRAS_PORT`),
//! so an agent can take screenshots and send keys, text and mouse input to the running editor.
//! The port has no authentication, so it opens only when both are set.
//! docs/agents/remote-control.md says how to connect and what the port exposes.

use bevy::prelude::*;

/// The environment variable that turns remote control on in a `remote` build.
pub const ENABLE: &str = "BDRPG_REMOTE";
/// The environment variable that moves remote control off its default port.
#[cfg(feature = "remote")]
const PORT: &str = "BRP_EXTRAS_PORT";

/// Whether the variable asks for remote control: set to anything but empty or "0".
fn requested(value: Option<std::ffi::OsString>) -> bool {
    value.is_some_and(|v| !v.is_empty() && v != "0")
}

/// Add before `DefaultPlugins`: once a render sub-app exists, Bevy also opens a render-world server
/// on port 15703, which `BRP_EXTRAS_PORT` does not move.
pub fn plugin(app: &mut App) {
    #[cfg(feature = "remote")]
    install(app, std::env::var_os(ENABLE), std::env::var_os(PORT));
    #[cfg(not(feature = "remote"))]
    if requested(std::env::var_os(ENABLE)) {
        warn!(
            "{ENABLE} is set, but this build has no remote control; rebuild with --features remote"
        );
    }
    let _ = app;
}

/// Opens remote control if `enable` asks for it, `port` is absent or a valid port, and nothing
/// else holds that port, and says whether it did.
///
/// The remote server binds in the background and fails without a word, so a port already held,
/// for example by another editor, would leave this one deaf while an agent drove the other. The
/// port is therefore tried here first, and remote control stays off if it is taken. Another
/// program could still take the port between this check and the server's bind.
#[cfg(feature = "remote")]
fn install(
    app: &mut App,
    enable: Option<std::ffi::OsString>,
    port: Option<std::ffi::OsString>,
) -> bool {
    if !requested(enable) {
        info!("This build has remote control; set {ENABLE}=1 to turn it on");
        return false;
    }
    let port = match port {
        None => bevy_brp_extras::DEFAULT_REMOTE_PORT,
        Some(value) => match value.to_str().and_then(|v| v.parse::<u16>().ok()) {
            Some(port) if port != 0 => port,
            _ => {
                error!("{PORT} must be a port from 1 to 65535, not {value:?}; remote control stays off");
                return false;
            }
        },
    };
    if app.get_sub_app(bevy::render::RenderApp).is_some() {
        error!("Remote control was added after the renderer, which would open a second port; it stays off");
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
        use super::super::install as install_with;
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

        fn install(app: &mut App, enable: bool, port: u16) -> bool {
            let enable = enable.then(|| "1".into());
            install_with(app, enable, Some(port.to_string().into()))
        }

        #[test]
        fn only_bdrpg_remote_and_a_valid_port_open_remote_control() {
            for port in ["0", "65536", "port", ""] {
                let mut app = app();
                assert!(
                    !install_with(&mut app, Some("1".into()), Some(port.into())),
                    "{port}"
                );
                assert!(!app.is_plugin_added::<BrpExtrasPlugin<PortConfigured>>());
            }
            let mut app = app();
            let port = Some(free_port().to_string().into());
            assert!(!install_with(&mut app, None, port.clone()));
            assert!(!install_with(&mut app, Some("0".into()), port));
            assert!(!app.is_plugin_added::<BrpExtrasPlugin<PortConfigured>>());
        }

        #[test]
        fn remote_control_refuses_an_app_that_already_renders() {
            let mut app = app();
            app.insert_sub_app(bevy::render::RenderApp, bevy::app::SubApp::new());

            assert!(!install(&mut app, true, free_port()));
            assert!(!app.is_plugin_added::<BrpExtrasPlugin<PortConfigured>>());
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
            assert_eq!(waits(&app), [Duration::from_millis(50); 2]);
        }
    }
}
