//! How far the Preview camera sits above the player's feet. Only the picture uses it: the walk,
//! its collision and the map keep the eye height in the map's dimensions.
use super::{Command, Pose};
use crate::elevation::TICKS_PER_UNIT;
use crate::shortcuts::Keymap;
use bdrpg::metrics::Dimensions;
use bevy_egui::egui::{
    self, vec2, Align, Button, FontSelection, Id, Label, Layout, Popup, PopupCloseBehavior,
    RectAlign, Response, TextWrapMode, Ui, WidgetText,
};
use std::ops::RangeInclusive;

/// Room between the menu and its button, so its shadow stays off the picture.
const MENU_GAP: f32 = 24.;

/// The lowest height the number field takes, so the camera stays clear of the floor.
const LOWEST_METERS: f64 = 0.05;

/// High on the editor's elevation scale (owner, #335): from a floor at 0.50 it looks straight at
/// the wall mark at 1.00.
const HIGH: f64 = 0.5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum CameraHeight {
    /// Shows the next flat tile's centre in a level 16:9 view.
    Low,
    /// Half a unit of elevation up.
    #[default]
    High,
    /// Meters above the feet, chosen by hand.
    Custom(f64),
}

impl CameraHeight {
    /// Meters above the feet on a map with these dimensions.
    pub(super) fn meters(self, dimensions: Dimensions) -> f64 {
        // Neither preset raises an eye that is already lower.
        let high = (HIGH * unit_meters(dimensions)).min(eye_meters(dimensions));
        match self {
            Self::Low => (0.375 * dimensions.cell_meters()).min(high),
            Self::High => high,
            Self::Custom(meters) => {
                let range = allowed(dimensions);
                meters.clamp(*range.start(), *range.end())
            }
        }
    }

    /// What its key does: Low, or High when it's already as low as Low.
    pub(super) fn switched(self, dimensions: Dimensions) -> Self {
        if self.is(Self::Low, dimensions) {
            Self::High
        } else {
            Self::Low
        }
    }

    /// Whether a preset has this height, also when it was typed.
    fn is(self, preset: Self, dimensions: Dimensions) -> bool {
        (self.meters(dimensions) - preset.meters(dimensions)).abs() < 1e-9
    }

    /// The walk's pose, seen from this height. A walk's pose holds the map's own eye height.
    pub(super) fn view(self, mut pose: Pose, dimensions: Dimensions) -> Pose {
        pose.eye[1] += self.meters(dimensions) - eye_meters(dimensions);
        pose
    }

    /// Both presets and the number, on the scale of the wall marks with meters beside it.
    /// It opens beside the dock and stays open, so the picture shows each change. Returns whether
    /// it was open in this pass, when a press outside only closes it.
    pub(super) fn menu(
        &mut self,
        ui: &mut Ui,
        dimensions: Dimensions,
        keys: &Keymap,
        number_fields: &mut Vec<Id>,
    ) -> bool {
        let button = Button::new(egui::RichText::new("Preview").strong()).small();
        let response = ui.add(button).on_hover_text("Preview camera height");
        Popup::menu(&response)
            .align(RectAlign::LEFT_START)
            .gap(MENU_GAP)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                self.controls(ui, dimensions, number_fields);
                if let Some(hint) = keys.control_hint(Command::LowerCamera) {
                    ui.weak(format!("{hint} switches Low and High"));
                }
            })
            .is_some()
    }

    fn controls(&mut self, ui: &mut Ui, dimensions: Dimensions, number_fields: &mut Vec<Id>) {
        let title = ui.label("Camera height above the floor");
        // Every hint opens beside the menu, so it covers none of the numbers.
        let scale = "On the same scale as wall marks and elevations. Only the view changes.";
        show_hint(&title, RectAlign::LEFT, scale);
        let shown = *self;
        let high = elevation(Self::High.meters(dimensions), dimensions);
        let high_hint = if (high - HIGH).abs() < 1e-9 {
            "Level with the 1.00 mark from a floor at 0.50."
        } else {
            "The map's own eye height."
        };
        for (preset, name, hint) in [
            (Self::Low, "Low", "Show more floor directly ahead."),
            (Self::High, "High", high_hint),
        ] {
            let meters = preset.meters(dimensions);
            let units = number(ui, elevation(meters, dimensions));
            let text = format!("{name} · {units} ({})", meters_text(meters));
            let choice = ui.radio(shown.is(preset, dimensions), text);
            show_hint(&choice, RectAlign::LEFT, hint);
            if choice.clicked() {
                *self = preset;
                choice.surrender_focus();
            }
        }
        ui.horizontal(|ui| {
            let label = ui.label("Height").id;
            // Menus draw buttons without a background; keep the field's, as on the toolbar.
            let field = ui
                .ctx()
                .global_style()
                .visuals
                .widgets
                .inactive
                .weak_bg_fill;
            ui.visuals_mut().widgets.inactive.weak_bg_fill = field;
            number_fields.push(ui.next_auto_id());
            self.field(ui, dimensions, label);
            ui.label(meters_text(self.meters(dimensions)));
        });
    }

    /// The number. The picture follows each edit; Escape goes back to the height before typing.
    fn field(&mut self, ui: &mut Ui, dimensions: Dimensions, label: Id) {
        let before = *self;
        let range = allowed(dimensions);
        // The field drops the text being typed if its value differs from the one it last set, so
        // every value here is the nearest number to its hundredth.
        let units = |meters| hundredths(elevation(meters, dimensions));
        let mut value = units(self.meters(dimensions));
        let response = ui
            .add(
                egui::DragValue::new(&mut value)
                    .range(units(*range.start())..=units(*range.end()))
                    .clamp_existing_to_range(false)
                    .speed(1. / f64::from(TICKS_PER_UNIT))
                    .fixed_decimals(2)
                    .custom_parser(|text| parse(text).map(hundredths)),
            )
            .labelled_by(label);
        // Below and to the left, so the hint doesn't cover the picture while the height changes.
        let help = "Drag or type a height. Up and Down adjust it by 0.01.";
        show_hint(&response, RectAlign::BOTTOM_END, help);
        if response.changed() {
            *self = Self::Custom(hundredths(value) * unit_meters(dimensions));
        }
        if response.gained_focus() {
            ui.data_mut(|data| data.insert_temp(response.id, before));
        } else if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            *self = ui.data(|data| data.get_temp(response.id)).unwrap_or(before);
        }
    }
}

fn show_hint(response: &Response, align: RectAlign, text: &str) {
    let mut hint = egui::Tooltip::for_enabled(response);
    hint.popup = hint.popup.align(align);
    hint.show(|ui| {
        // At UI scale 1.5 a longer line has no room there, and egui would put it over the menu.
        ui.set_max_width(240.);
        ui.label(text)
    });
}

/// The walk's status, with the eye's elevation on the map at its right to compare with the marks
/// on a wall. A narrow dock shortens the status, never the elevation.
pub(super) fn status_line(ui: &mut Ui, status: &str, eye: f64, feet: f64, dimensions: Dimensions) {
    let at = number(ui, elevation(eye, dimensions));
    let above = number(ui, elevation(eye - feet, dimensions));
    let meters = meters_text(eye - feet);
    let text = WidgetText::from(format!("Eye {at}")).into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        FontSelection::Default,
    );
    // As tall as a plain label, so the line below stays where it was.
    let row = vec2(ui.available_width(), text.size().y);
    ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center), |ui| {
        ui.label(text).on_hover_text(format!(
            "The camera is at elevation {at} on the map, {above} ({meters}) above the player's feet.\n\
             Looking level, the wall mark at {at} is halfway up the picture."
        ));
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.add(Label::new(status).truncate()).on_hover_text(status);
        });
    });
}

/// The map's own eye height above the feet, which the walk's poses use.
pub(super) fn eye_meters(dimensions: Dimensions) -> f64 {
    f64::from(dimensions.eye_mm) / 1000.
}

/// The camera stays inside the body, whose clearance the walk already checks.
fn allowed(dimensions: Dimensions) -> RangeInclusive<f64> {
    let body = f64::from(dimensions.body_height_mm) / 1000.;
    LOWEST_METERS.min(body)..=body
}

/// Meters in 1.00 on the editor's elevation scale.
fn unit_meters(dimensions: Dimensions) -> f64 {
    f64::from(dimensions.elevation_mm) / 100.
}

fn elevation(meters: f64, dimensions: Dimensions) -> f64 {
    meters / unit_meters(dimensions)
}

/// Typed text, which may use the field's own minus sign.
fn parse(text: &str) -> Option<f64> {
    let value: f64 = text.trim().replace('−', "-").parse().ok()?;
    value.is_finite().then_some(value)
}

fn hundredths(value: f64) -> f64 {
    let ticks = f64::from(TICKS_PER_UNIT);
    // Adding zero turns -0 into 0.
    (value * ticks).round() / ticks + 0.
}

fn number(ui: &Ui, value: f64) -> String {
    ui.style().number_formatter.format(hundredths(value), 2..=2)
}

/// Two decimals, or three when a hundredth of elevation needs them (0.13 is 0.325 m).
fn meters_text(meters: f64) -> String {
    let text = format!("{meters:.3}");
    format!("{} m", text.strip_suffix('0').unwrap_or(&text))
}
