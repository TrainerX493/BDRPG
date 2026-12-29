//! What a key can do in Preview besides moving (#327). A key runs the same code as the control on
//! screen, and does nothing while that control is disabled or not there.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Command {
    Play,
    PlayHere,
    Pause,
    Resume,
    Stop,
    Reload,
    AlternateReload,
    Teleport,
    LowerCamera,
    FreeLook,
    FaceForward,
    Speed,
}

impl Command {
    /// At most one of these is ever on screen, so they may share a key.
    pub(crate) fn may_share_key(self, other: Self) -> bool {
        let toggles = |c| matches!(c, Self::Play | Self::Pause | Self::Resume);
        self != other && toggles(self) && toggles(other)
    }

    pub(crate) fn reloads(self) -> bool {
        matches!(self, Self::Reload | Self::AlternateReload)
    }
}

impl Playback {
    /// Whether the command's control is on screen and enabled. The caller checks what the
    /// controls share: a dock in view, and no dialog, menu, text field or stroke in the way.
    pub(crate) fn available(
        &self,
        session: &Session,
        selection: Option<Target>,
        command: Command,
    ) -> bool {
        let walk = self.walk.as_ref().filter(|walk| walk.on_map(session));
        match command {
            Command::Play => {
                self.geometry.is_none() && walk.is_none() && from_start(session).is_ok()
            }
            Command::PlayHere => {
                self.geometry.is_none()
                    && walk.is_none()
                    && from_selection(session, selection).is_ok()
            }
            Command::Pause => walk.is_some_and(|walk| !walk.paused),
            Command::Resume => walk.is_some_and(|walk| walk.paused),
            Command::Stop => walk.is_some(),
            Command::Reload | Command::AlternateReload => {
                walk.is_some_and(|walk| walk.outdated(session))
            }
            Command::Teleport => {
                walk.is_some_and(|walk| walk.paused) && inspected(session, selection).is_ok()
            }
            Command::FaceForward => {
                walk.is_some_and(|walk| walk.look.turned(self.look_preferences.settings))
            }
            Command::LowerCamera | Command::FreeLook | Command::Speed => true,
        }
    }

    /// Runs an available command. Returns a message for the status line if it has one.
    pub(crate) fn run(
        &mut self,
        session: &Session,
        selection: Option<Target>,
        command: Command,
    ) -> Option<String> {
        if !self.available(session, selection, command) {
            return None;
        }
        let dimensions = self.dimensions(session);
        match (command, &mut self.walk) {
            (Command::Play, walk) => {
                self.geometry_press = None;
                *walk = from_start(session).ok().map(|p| Walk::start(session, p));
            }
            (Command::PlayHere, walk) => {
                self.geometry_press = None;
                let player = from_selection(session, selection);
                *walk = player.ok().map(|p| Walk::start(session, p));
            }
            (Command::Stop, walk) => *walk = None,
            (Command::Pause, Some(walk)) => walk.set_paused(true),
            (Command::Resume, Some(walk)) => walk.set_paused(false),
            (Command::Reload | Command::AlternateReload, Some(walk)) => walk.reload(session),
            (Command::Teleport, Some(walk)) => {
                if let Ok(player) = inspected(session, selection) {
                    walk.teleport(session, player);
                }
            }
            (Command::FaceForward, Some(walk)) => walk.look.face_forward(),
            (Command::LowerCamera, _) => {
                self.camera_height = self.camera_height.switched(dimensions)
            }
            (Command::Speed, _) => self.speed = after(&SPEEDS, self.speed),
            (Command::FreeLook, _) => {
                let mut next = self.look_preferences.settings;
                next.mode = after(&LookMode::ALL, next.mode);
                self.set_look(next);
                return self.save_look(session.directory());
            }
            (_, None) => {}
        }
        None
    }
}

/// The choice after `current`, back to the first from the last.
fn after<T: Copy + PartialEq>(choices: &[T], current: T) -> T {
    let at = choices.iter().position(|&c| c == current);
    choices[at.map_or(0, |at| (at + 1) % choices.len())]
}

/// The keys to draw beside a row of buttons, or only in their tooltips where the row is too
/// narrow for them.
pub(super) struct Hints<'a> {
    keys: &'a Keymap,
    beside: bool,
}

impl<'a> Hints<'a> {
    pub(super) fn new(ui: &Ui, keys: &'a Keymap, row: &[(&str, Command)]) -> Self {
        let spacing = ui.spacing();
        let width = |text: String| {
            let font = egui::TextStyle::Button.resolve(ui.style());
            let color = ui.visuals().text_color();
            ui.painter().layout_no_wrap(text, font, color).size().x
        };
        let buttons: f32 = row
            .iter()
            .map(|&(label, command)| {
                let hint = keys.control_hint(command);
                let hint =
                    hint.map_or(0., |hint| spacing.icon_spacing + width(format!("({hint})")));
                width(label.into()) + hint + 2. * spacing.button_padding.x
            })
            .sum();
        let gaps = spacing.item_spacing.x * row.len().saturating_sub(1) as f32;
        Self {
            keys,
            beside: buttons + gaps <= ui.available_width(),
        }
    }

    pub(super) fn button(
        &self,
        ui: &mut Ui,
        label: &str,
        command: Command,
        enabled: bool,
    ) -> egui::Response {
        let hint = self.keys.control_hint(command);
        let button = match &hint {
            Some(hint) if self.beside => Button::new((label, key_text(ui, hint))),
            _ => Button::new(label),
        };
        let response = ui.add_enabled(enabled, button);
        announce(&response, label, hint.as_deref());
        match hint {
            Some(hint) if !self.beside => response.on_hover_text(hint),
            _ => response,
        }
    }
}

/// A key next to its control's name, a little dimmer but still easy to read on a button.
fn key_text(ui: &Ui, hint: &str) -> egui::RichText {
    let color = ui.visuals().widgets.inactive.text_color();
    let color = color.gamma_multiply(0.9);
    egui::RichText::new(format!("({hint})")).color(color)
}

/// Screen readers get the key as the control's shortcut instead of part of its name.
fn announce(response: &egui::Response, label: &str, hint: Option<&str>) {
    response.ctx.accesskit_node_builder(response.id, |node| {
        node.set_label(label);
        if let Some(hint) = hint {
            node.set_keyboard_shortcut(hint);
        }
    });
}
