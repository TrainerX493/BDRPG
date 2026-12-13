//! Agent remote control. Built with `--features remote` and started with `BDRPG_REMOTE=1`, the
//! editor listens for the Bevy Remote Protocol on 127.0.0.1 (port 15702, or `BRP_EXTRAS_PORT`),
//! so an agent can take screenshots and send keys, text and mouse input to the running editor.
//! The port has no authentication, so it opens only when both are set.
//! docs/agents/remote-control.md says how to connect and what the port exposes.

use bevy::prelude::*;
use std::ffi::{OsStr, OsString};

/// The environment variable that turns remote control on in a `remote` build.
pub const ENABLE: &str = "BDRPG_REMOTE";

/// The environment variable that moves remote control off port 15702. bevy_brp_extras and its
/// MCP server read the same name.
pub const PORT: &str = "BRP_EXTRAS_PORT";

/// The port remote control uses when `BRP_EXTRAS_PORT` is not set.
#[cfg(feature = "remote")]
const DEFAULT_PORT: u16 = 15702;

/// Whether the variable asks for remote control: set to anything but empty or "0".
fn requested(value: Option<&OsStr>) -> bool {
    value.is_some_and(|v| !v.is_empty() && v != "0")
}

/// The port that `BRP_EXTRAS_PORT` names, or the default when it is unset or empty. `None` for
/// anything but a whole number from 1 to 65535: port 0 would let the system pick one that the
/// log could not name, and bevy_brp_extras would quietly fall back to 15702 for the rest.
#[cfg(feature = "remote")]
fn port(value: Option<&OsStr>) -> Option<u16> {
    match value {
        None => Some(DEFAULT_PORT),
        Some(value) if value.is_empty() => Some(DEFAULT_PORT),
        Some(value) => value.to_str()?.parse().ok().filter(|port| *port != 0),
    }
}

/// Adds remote control, read from `BDRPG_REMOTE` and `BRP_EXTRAS_PORT`. Add it before Bevy's
/// `DefaultPlugins`: see [`install`].
pub fn plugin(app: &mut App) {
    app.add_plugins(RemoteControl::from_vars(|name| std::env::var_os(name)));
}

/// Remote control, with the two variables' values passed in so tests need not set them.
struct RemoteControl {
    enable: Option<OsString>,
    #[cfg_attr(not(feature = "remote"), expect(dead_code))]
    port: Option<OsString>,
}

impl RemoteControl {
    /// Reads `BDRPG_REMOTE` and `BRP_EXTRAS_PORT` through `var`.
    fn from_vars(var: impl Fn(&str) -> Option<OsString>) -> Self {
        Self {
            enable: var(ENABLE),
            port: var(PORT),
        }
    }
}

impl Plugin for RemoteControl {
    fn build(&self, app: &mut App) {
        let requested = requested(self.enable.as_deref());
        #[cfg(feature = "remote")]
        let outcome = install(app, requested, self.port.as_deref());
        #[cfg(not(feature = "remote"))]
        let outcome = if requested {
            Outcome::NotBuilt
        } else {
            Outcome::Off
        };
        app.insert_resource(outcome);
    }

    /// Runs once every plugin is built. This plugin is added before the log and the editor's
    /// wait settings, so it says what happened and caps the waits here.
    fn finish(&self, app: &mut App) {
        let Some(outcome) = app.world_mut().remove_resource::<Outcome>() else {
            return;
        };
        match outcome {
            Outcome::Off => {
                #[cfg(feature = "remote")]
                info!("This build has remote control; set {ENABLE}=1 to turn it on");
            }
            Outcome::NotBuilt => warn!(
                "{ENABLE} is set, but this build has no remote control; rebuild with --features remote"
            ),
            Outcome::Refused(reason) => {
                error!("{ENABLE} is set, but {reason}; remote control stays off");
            }
            #[cfg(feature = "remote")]
            Outcome::Listening(port) => {
                cap_waits(app);
                warn!(
                    "{ENABLE} is set: remote control is listening on localhost:{port} with no \
                     authentication"
                );
            }
        }
    }
}

/// What remote control did, kept until the log can say so.
#[derive(Resource)]
enum Outcome {
    /// Not requested.
    Off,
    /// Requested, but this build has no remote control.
    #[cfg_attr(feature = "remote", expect(dead_code))]
    NotBuilt,
    /// Requested, but not opened, for this reason.
    #[cfg_attr(not(feature = "remote"), expect(dead_code))]
    Refused(String),
    /// Opened on this port.
    #[cfg(feature = "remote")]
    Listening(u16),
}

/// Opens remote control if it was requested, the port is valid and free, and Bevy's render app
/// does not exist yet, and says what it did.
///
/// The remote server binds in the background and fails without a word, so a port already held,
/// for example by another editor, would leave this one deaf while an agent drove the other. The
/// port is therefore tried here first, and remote control stays off if it is taken. Another
/// program could still take the port between this check and the server's bind.
///
/// Bevy's remote server also opens a second, render-world server on port 15703, whatever port
/// was asked for, if the render app exists when it is added. Adding remote control before
/// `DefaultPlugins` keeps it to the one port; if the render app is already there, remote control
/// stays off instead.
#[cfg(feature = "remote")]
fn install(app: &mut App, requested: bool, port_value: Option<&OsStr>) -> Outcome {
    if !requested {
        return Outcome::Off;
    }
    let Some(port) = port(port_value) else {
        return Outcome::Refused(format!(
            "{PORT} is \"{}\", not a port from 1 to 65535",
            port_value.unwrap_or_default().to_string_lossy()
        ));
    };
    if app.get_sub_app(bevy::render::RenderApp).is_some() {
        return Outcome::Refused(
            "remote control was added after Bevy's render app, which would open a second port. \
             Add it before DefaultPlugins"
                .into(),
        );
    }
    if let Err(error) = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)) {
        return Outcome::Refused(format!(
            "port {port} on localhost is not free ({error}). Close whatever holds it or set \
             {PORT} to another port"
        ));
    }
    app.add_plugins(bevy_brp_extras::BrpExtrasPlugin::with_port(port));
    Outcome::Listening(port)
}

/// The editor sleeps until a window event, and up to a minute while unfocused, but remote
/// requests are answered between frames and a screenshot takes several. Wake at least every
/// 50 ms; the bench's continuous mode is left alone.
#[cfg(feature = "remote")]
fn cap_waits(app: &mut App) {
    use bevy::winit::{UpdateMode, WinitSettings};

    let Some(mut settings) = app.world_mut().get_resource_mut::<WinitSettings>() else {
        warn!("WinitSettings is not set, so remote requests may wait for the next window event");
        return;
    };
    let settings = &mut *settings;
    for mode in [&mut settings.focused_mode, &mut settings.unfocused_mode] {
        if let UpdateMode::Reactive { wait, .. } = mode {
            *wait = (*wait).min(WAIT);
        }
    }
}

/// The longest the editor sleeps while remote control is on.
#[cfg(feature = "remote")]
const WAIT: std::time::Duration = std::time::Duration::from_millis(50);

#[cfg(test)]
mod tests {
    use super::requested;

    #[test]
    fn only_a_non_empty_value_other_than_zero_turns_it_on() {
        assert!(!requested(None));
        assert!(!requested(Some("".as_ref())));
        assert!(!requested(Some("0".as_ref())));
        assert!(requested(Some("1".as_ref())));
        assert!(requested(Some("yes".as_ref())));
    }

    #[cfg(feature = "remote")]
    mod remote {
        use super::super::{port, RemoteControl, WAIT};
        use bevy::prelude::*;
        use bevy::winit::{UpdateMode, WinitSettings};
        use bevy_brp_extras::{BrpExtrasPlugin, PortConfigured};
        use std::time::Duration;

        /// An app with the editor's wait settings, with remote control added by its real entry
        /// point from the two variables' values, then finished as `run` would.
        fn app_with(enable: Option<&str>, port: Option<&str>) -> App {
            let mut app = App::new();
            app.add_plugins(RemoteControl {
                enable: enable.map(Into::into),
                port: port.map(Into::into),
            });
            app.insert_resource(WinitSettings::desktop_app());
            app.finish();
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

        fn is_on(app: &App) -> bool {
            app.is_plugin_added::<BrpExtrasPlugin<PortConfigured>>()
                || app.is_plugin_added::<BrpExtrasPlugin>()
        }

        fn assert_off(app: &App) {
            assert!(!is_on(app));
            let defaults = WinitSettings::desktop_app();
            let mut app_defaults = App::new();
            app_defaults.insert_resource(defaults);
            assert_eq!(waits(app), waits(&app_defaults));
        }

        fn free_port() -> String {
            let probe = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
            probe.local_addr().unwrap().port().to_string()
        }

        #[test]
        fn remote_control_reads_each_variable_by_its_own_name() {
            let port = free_port();
            let vars = |enable: Option<&'static str>| {
                let port = port.clone();
                move |name: &str| match name {
                    "BDRPG_REMOTE" => enable.map(Into::into),
                    "BRP_EXTRAS_PORT" => Some(port.clone().into()),
                    _ => None,
                }
            };
            let read = |enable| {
                let mut app = App::new();
                app.add_plugins(RemoteControl::from_vars(vars(enable)));
                app.insert_resource(WinitSettings::desktop_app());
                app.finish();
                app
            };

            assert_off(&read(None));
            assert!(is_on(&read(Some("1"))));
        }

        #[test]
        fn the_port_variable_alone_does_not_turn_it_on() {
            assert_off(&app_with(None, Some(&free_port())));
            assert_off(&app_with(Some("0"), Some(&free_port())));
        }

        #[test]
        fn a_free_port_opens_remote_control_and_caps_both_waits_at_50_ms() {
            let app = app_with(Some("1"), Some(&free_port()));

            assert!(app.is_plugin_added::<BrpExtrasPlugin<PortConfigured>>());
            assert_eq!(WAIT, Duration::from_millis(50));
            assert_eq!(waits(&app), [Duration::from_millis(50); 2]);
        }

        #[test]
        fn a_taken_port_leaves_remote_control_off() {
            let held = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
            let taken = held.local_addr().unwrap().port().to_string();

            assert_off(&app_with(Some("1"), Some(&taken)));
        }

        #[test]
        fn an_invalid_port_leaves_remote_control_off() {
            for value in ["0", "65536", "-1", "port", " 15702"] {
                assert_eq!(port(Some(value.as_ref())), None, "{value:?}");
                assert_off(&app_with(Some("1"), Some(value)));
            }
            assert_eq!(port(None), Some(15702));
            assert_eq!(port(Some("".as_ref())), Some(15702));
            assert_eq!(port(Some("65535".as_ref())), Some(65535));
        }

        #[test]
        fn remote_control_added_after_the_render_app_stays_off() {
            // Bevy's remote server would open a second, render-world port.
            let mut app = App::new();
            app.insert_sub_app(bevy::render::RenderApp, SubApp::new());
            app.add_plugins(RemoteControl {
                enable: Some("1".into()),
                port: Some(free_port().into()),
            });

            assert!(!is_on(&app));
        }
    }
}
