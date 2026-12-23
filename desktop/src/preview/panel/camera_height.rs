//! How far the Preview camera sits above the player's feet. Only the picture uses it: the walk,
//! its collision and the map keep the eye height in the map's dimensions.
use super::Pose;
use crate::elevation::TICKS_PER_UNIT;
use bdrpg::metrics::Dimensions;
use bevy_egui::egui::{
    self, vec2, Align, Button, FontSelection, Id, Label, Layout, Popup, PopupCloseBehavior,
    RectAlign, TextWrapMode, Ui, WidgetText,
};
use std::ops::RangeInclusive;

/// Room between the menu and its button, so its shadow stays off the picture.
const MENU_GAP: f32 = 24.;

/// The lowest height the number field takes, so the camera stays clear of the floor.
const LOWEST_METERS: f64 = 0.05;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum CameraHeight {
    /// Shows the next flat tile's centre in a level 16:9 view.
    #[default]
    Low,
    /// The map's own eye height.
    High,
    /// Meters above the feet, chosen by hand.
    Custom(f64),
}

impl CameraHeight {
    /// Meters above the feet on a map with these dimensions.
    pub(super) fn meters(self, dimensions: Dimensions) -> f64 {
        let standard = f64::from(dimensions.eye_mm) / 1000.;
        match self {
            // Never raises an eye that is already lower.
            Self::Low => (0.375 * dimensions.cell_meters()).min(standard),
            Self::High => standard,
            Self::Custom(meters) => {
                let range = allowed(dimensions);
                meters.clamp(*range.start(), *range.end())
            }
        }
    }

    /// The walk's pose, seen from this height. A walk's pose already holds the standard eye height.
    pub(super) fn view(self, mut pose: Pose, dimensions: Dimensions) -> Pose {
        pose.eye[1] += self.meters(dimensions) - Self::High.meters(dimensions);
        pose
    }

    /// Both presets and the number, on the scale of the wall marks with meters beside it.
    /// It opens beside the dock and stays open, so the picture shows each change.
    pub(super) fn menu(
        &mut self,
        ui: &mut Ui,
        dimensions: Dimensions,
        number_fields: &mut Vec<Id>,
    ) {
        let button = Button::new(egui::RichText::new("Preview").strong()).small();
        let response = ui.add(button).on_hover_text("Preview camera height");
        Popup::menu(&response)
            .align(RectAlign::LEFT_START)
            .gap(MENU_GAP)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| self.controls(ui, dimensions, number_fields));
    }

    fn controls(&mut self, ui: &mut Ui, dimensions: Dimensions, number_fields: &mut Vec<Id>) {
        ui.label("Camera height above the floor").on_hover_text(
            "On the same scale as wall marks and elevations. Only the view changes.",
        );
        let shown = self.meters(dimensions);
        for (preset, name, hint) in [
            (Self::Low, "Low", "Show more floor directly ahead."),
            (Self::High, "High", "The map's own eye height."),
        ] {
            let meters = preset.meters(dimensions);
            let units = number(ui, elevation(meters, dimensions));
            let text = format!("{name} · {units} ({})", meters_text(meters));
            let choice = ui
                .radio((meters - shown).abs() < 1e-9, text)
                .on_hover_text(hint);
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
            if let Some(meters) = height_field(ui, self.meters(dimensions), dimensions, label) {
                *self = Self::Custom(meters);
            }
            ui.label(meters_text(self.meters(dimensions)));
        });
    }
}

/// Returns the new height in meters after an edit.
fn height_field(ui: &mut Ui, meters: f64, dimensions: Dimensions, label: Id) -> Option<f64> {
    let range = allowed(dimensions);
    // The field drops the text being typed if its value differs from the one it last set, so
    // every value here is the nearest number to its hundredth.
    let field = |meters| hundredths(elevation(meters, dimensions));
    let mut value = field(meters);
    let limits = field(*range.start())..=field(*range.end());
    let response = ui
        .add(
            egui::DragValue::new(&mut value)
                .range(limits)
                .clamp_existing_to_range(false)
                .speed(1. / f64::from(TICKS_PER_UNIT))
                .fixed_decimals(2)
                .custom_parser(|text| parse(text).map(hundredths)),
        )
        .labelled_by(label);
    // Below and to the left, so the hint doesn't cover the picture while the height changes.
    let mut hint = egui::Tooltip::for_enabled(&response);
    hint.popup = hint.popup.align(RectAlign::BOTTOM_END);
    hint.show(|ui| ui.label("Drag or type a height. Up and Down adjust it by 0.01."));
    response
        .changed()
        .then(|| hundredths(value) * unit_meters(dimensions))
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
