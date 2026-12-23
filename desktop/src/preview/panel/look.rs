//! Looking around by dragging the picture, and its View menu. Only the picture turns: the walk
//! and its heading change only when a step is taken toward the view (`Playback::command`).
use super::look_preferences::{LookMode, LookSettings, Return};
use super::{beside, camera_height, next_choice, Command};
use crate::shortcuts::Keymap;
use bevy_egui::egui::{
    self,
    containers::menu::{MenuConfig, SubMenuButton},
    Pos2, Rect, Ui, Vec2,
};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, TAU};

/// How far the view is dragged from straight ahead, in picture widths and heights.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Drag {
    x: f64,
    y: f64,
}

impl Drag {
    fn new(delta: Vec2, picture: Vec2) -> Self {
        if !picture.is_finite() || !delta.is_finite() || picture.x <= 0. || picture.y <= 0. {
            return Self::default();
        }
        Self {
            x: f64::from(delta.x) / f64::from(picture.x),
            y: f64::from(delta.y) / f64::from(picture.y),
        }
    }

    /// This drag, then another, as far as the settings let the view turn.
    fn then(self, more: Self, settings: LookSettings) -> Self {
        // A limit of 0 leaves nothing to drag, so nothing to undo either.
        let end = |limit: u8| if limit == 0 { 0. } else { 0.5 };
        let x = self.x + more.x;
        Self {
            x: match settings.mode {
                LookMode::Off => return Self::default(),
                // Half a picture reaches the limit.
                LookMode::Limited => x.clamp(-0.5, 0.5),
                // One picture width is a revolution, whatever its size or position.
                LookMode::Full => {
                    let turns = x.rem_euclid(1.);
                    if turns >= 0.5 {
                        turns - 1.
                    } else {
                        turns
                    }
                }
            },
            y: (self.y + more.y).clamp(-end(settings.up), end(settings.down)),
        }
    }

    /// Yaw and pitch from straight ahead, in radians.
    fn angles(self, settings: LookSettings) -> (f64, f64) {
        let yaw = match settings.mode {
            LookMode::Off => return (0., 0.),
            LookMode::Limited => 2. * self.x * FRAC_PI_3,
            LookMode::Full => self.x * TAU,
        };
        let limit = if self.y < 0. {
            settings.up
        } else {
            settings.down
        };
        (yaw, (-2. * self.y * f64::from(limit)).to_radians())
    }
}

#[derive(Clone, Copy)]
struct Held {
    mode: LookMode,
    origin: Pos2,
    /// The view when the drag began.
    from: Drag,
}

#[derive(Default)]
pub(super) struct Look {
    image: Option<Rect>,
    held: Option<Held>,
    at: Drag,
}

impl Look {
    /// The view's yaw and pitch from straight ahead.
    pub(super) fn angles(&self, settings: LookSettings) -> (f64, f64) {
        self.at.angles(settings)
    }

    /// Whether the view is turned and stays so without a drag.
    pub(super) fn turned(&self, settings: LookSettings) -> bool {
        self.held.is_none() && self.angles(settings) != (0., 0.)
    }

    /// Let go of a drag. Another needs a fresh press on a picture the user has seen.
    /// `update` then faces forward if that is when the view returns.
    pub(super) fn release(&mut self) {
        self.held = None;
        self.image = None;
    }

    pub(super) fn face_forward(&mut self) {
        *self = Self::default();
    }

    /// Follow the drag in this pass. Without `allowed`, any drag has ended.
    pub(super) fn update(&mut self, ui: &Ui, settings: LookSettings, allowed: bool) {
        // A batch may end far from the press. Start only on the image the user saw.
        let image = self.image.filter(|rect| allowed && rect.is_positive());
        match image {
            Some(image) => self.follow(ui, settings, image),
            None => self.release(),
        }
        if self.held.is_none() && settings.returns == Return::Release {
            self.at = Drag::default();
        }
    }

    fn follow(&mut self, ui: &Ui, settings: LookSettings, image: Rect) {
        let mode = settings.mode;
        let click = ui.options(|options| options.input_options.max_click_dist);
        let (ended, drag) = ui.input(|i| {
            use egui::PointerButton::{Extra1, Extra2, Middle, Primary, Secondary};
            let p = &i.pointer;
            if !i.focused
                || i.events.contains(&egui::Event::PointerGone)
                || i.key_pressed(egui::Key::Escape)
                || i.key_pressed(egui::Key::Tab)
                || [Secondary, Middle, Extra1, Extra2]
                    .into_iter()
                    .any(|b| p.button_down(b))
            {
                return (None, None);
            }
            // The release can share a batch with the drag's last movement.
            let ended = i.events.iter().find_map(|event| match *event {
                egui::Event::PointerButton {
                    pos,
                    button: Primary,
                    pressed: false,
                    ..
                } => Some(pos),
                _ => None,
            });
            let delta = if p.could_any_button_be_click() {
                Some(Vec2::ZERO)
            } else {
                p.total_drag_delta()
            };
            let drag = p
                .primary_down()
                .then(|| (p.primary_pressed(), p.press_origin(), delta));
            (ended, drag)
        });
        if let (Some(held), Some(end)) = (self.held.filter(|held| held.mode == mode), ended) {
            let delta = end - held.origin;
            if self.at != held.from || delta.length() > click {
                self.at = held.from.then(Drag::new(delta, image.size()), settings);
            }
        }
        let Some((pressed, Some(origin), Some(delta))) = drag else {
            self.held = None;
            return;
        };
        if pressed {
            if settings.returns == Return::Release {
                self.at = Drag::default(); // The last drag may have ended in this batch.
            }
            let here =
                image.contains(origin) && ui.ctx().layer_id_at(origin) == Some(ui.layer_id());
            self.held = here.then_some(Held {
                mode,
                origin,
                from: self.at,
            });
        }
        self.held = self.held.filter(|held| held.mode == mode);
        if let Some(held) = self.held {
            self.at = held.from.then(Drag::new(delta, image.size()), settings);
        }
    }

    pub(super) fn show(&mut self, ui: &Ui, rect: Rect, settings: LookSettings, keys: &Keymap) {
        let response = ui.interact(rect, ui.make_persistent_id("look"), egui::Sense::hover());
        self.image = Some(response.interact_rect);
        if self.held.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else {
            let response = response.on_hover_cursor(egui::CursorIcon::Grab);
            let forward = match (settings.returns, keys.control_hint(Command::FaceForward)) {
                (Return::Release, _) => "Release to face forward.".to_owned(),
                (Return::Move, _) => "Walk or turn to face forward.".to_owned(),
                (Return::Key, Some(key)) => format!("Press {key} to face forward."),
                (Return::Key, None) => NO_KEY.to_owned(),
            };
            beside(&response, &format!("Drag to look around.\n{forward}"));
        }
    }
}

const NO_KEY: &str = "Give Preview face forward a key in Edit → Shortcuts.";

/// The look to ease away while the heading turns by these quarters, so that the view sweeps the
/// short way round.
pub(super) fn shortest(yaw: f64, quarters: i32) -> f64 {
    let sweep = yaw - f64::from(quarters) * FRAC_PI_2;
    yaw - (sweep / TAU).round() * TAU
}

/// The quarter turns, right positive, to the side nearest the view.
pub(super) fn quarters(yaw: f64) -> i32 {
    (yaw / FRAC_PI_2).round() as i32
}

/// Everything about looking around. It stays open while a limit changes, with the picture in view.
/// Returns whether it was open in this pass.
pub(super) fn menu(
    ui: &mut Ui,
    settings: &mut LookSettings,
    keys: &Keymap,
    number_fields: &mut Vec<egui::Id>,
) -> bool {
    let title = format!("Preview free-look · {}", settings.mode.label());
    let stay = MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let (_, open) = SubMenuButton::new(title).config(stay).ui(ui, |ui| {
        let choose = |ui: &mut Ui, choice: egui::Response| {
            if choice.clicked() {
                choice.surrender_focus();
                ui.close();
            }
        };
        for mode in LookMode::ALL {
            let choice = ui.radio_value(&mut settings.mode, mode, mode.label());
            choose(ui, choice);
        }
        next_choice(ui, keys, Command::FreeLook);
        ui.separator();
        ui.add_enabled_ui(settings.mode != LookMode::Off, |ui| {
            egui::Grid::new("look_limits")
                .num_columns(2)
                .show(ui, |ui| {
                    limit(ui, "Look up", &mut settings.up, number_fields);
                    ui.end_row();
                    limit(ui, "Look down", &mut settings.down, number_fields);
                    ui.end_row();
                });
            ui.separator();
            ui.label("Face forward again");
            let key = keys.control_hint(Command::FaceForward);
            let press = key.as_ref().map_or_else(
                || "When you press a key".to_owned(),
                |key| format!("When you press {key}"),
            );
            for (returns, label, hint) in [
                (Return::Release, "When you let go", ""),
                (
                    Return::Move,
                    "When you walk or turn",
                    "Forward turns you to the side you're looking at, then steps.",
                ),
                (
                    Return::Key,
                    press.as_str(),
                    if key.is_some() { "" } else { NO_KEY },
                ),
            ] {
                let mut choice = ui.radio_value(&mut settings.returns, returns, label);
                if !hint.is_empty() {
                    choice = choice.on_hover_text(hint);
                }
                choose(ui, choice);
            }
        });
    });
    open.is_some()
}

fn limit(ui: &mut Ui, name: &str, degrees: &mut u8, number_fields: &mut Vec<egui::Id>) {
    let label = ui.label(name).id;
    camera_height::field_background(ui);
    number_fields.push(ui.next_auto_id());
    let before = *degrees;
    let field = ui
        .add(
            egui::DragValue::new(degrees)
                .range(0..=LookSettings::STEEPEST)
                .suffix("°"),
        )
        .labelled_by(label)
        .on_hover_text("How far the view tilts from level, up to 90°. Drag or type.");
    // As in the camera menu, Escape goes back to the number before typing.
    if field.gained_focus() {
        ui.data_mut(|data| data.insert_temp(field.id, before));
    } else if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        *degrees = ui.data(|data| data.get_temp(field.id)).unwrap_or(before);
    }
}

/// Yaw and pitch after these drags on a picture, one after the other.
#[cfg(test)]
pub(super) fn offsets(settings: LookSettings, picture: Vec2, drags: &[Vec2]) -> (f64, f64) {
    let at = drags.iter().fold(Drag::default(), |at, &delta| {
        at.then(Drag::new(delta, picture), settings)
    });
    at.angles(settings)
}
