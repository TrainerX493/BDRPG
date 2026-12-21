//! The brush's own controls at the end of the Map View options bar, and the bar's steady height.
//!
//! Floor, Fill and Select carry more controls than Erase, Wall and Door, so at some window
//! widths their part of the bar wraps onto a second line. The bar keeps the height of its
//! tallest brush at the current width, so switching brushes never moves the Map View (#228).

use super::{brush_options, fill_options, new_floor_finish, select_options};
use bdrpg::spatial::Elevation;
use bevy_egui::egui::{self, pos2, vec2, Align, Layout, Rect, Ui, UiBuilder};
use editor_model::{BrushShape, BrushSize, FillMode, Filter, Session, Tool};
use std::sync::Arc;

/// One brush's part of the options bar, read from the editor and written back after drawing.
/// Holding copies lets the bar also draw every other brush's part where nothing sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BrushControls {
    pub tool: Tool,
    pub exterior: bool,
    pub smooth: bool,
    /// Ramps can only be chosen at an editable elevation.
    pub smooth_enabled: bool,
    pub shape: BrushShape,
    pub size: BrushSize,
    pub fill: FillMode,
    pub elevation: Elevation,
    pub filter: Filter,
    pub range: Option<(Elevation, Elevation)>,
}

impl BrushControls {
    pub fn read(
        session: &Session,
        selecting: &crate::selection::Selecting,
        level: Option<Elevation>,
    ) -> Self {
        Self {
            tool: session.tool,
            exterior: session.map().dungeon().exterior_walls(),
            smooth: session.smooth_paint_default(),
            smooth_enabled: level.is_some_and(editor_model::editable_elevation),
            shape: session.brush_shape,
            size: session.brush_size,
            fill: session.fill_mode,
            elevation: session.elevation,
            filter: selecting.filter,
            range: selecting.range,
        }
    }

    /// Draws Auto Wall, the new-floor finish for Floor and Fill, and the brush's own options.
    pub fn show(&mut self, ui: &mut Ui, number_fields: &mut Vec<egui::Id>) {
        ui.checkbox(&mut self.exterior, "Auto Wall").on_hover_text(
            "Automatically wall exposed floor edges. Joined floors leave their shared side open; painted sides take precedence.",
        );
        if matches!(self.tool, Tool::Floor | Tool::Fill) {
            let finish = new_floor_finish(self.smooth);
            ui.add_enabled(
                self.smooth_enabled,
                egui::Checkbox::new(&mut self.smooth, finish),
            )
            .on_hover_text("Steps: new floors are stepped. Ramps: new floors request Smooth uphill on any map. Existing floors keep their settings.")
            .on_disabled_hover_text("Choose an editable elevation first.");
            // Steps and Ramps differ in width; keep the wider so a toggle leaves the toolbar still.
            let font = egui::TextStyle::Button.resolve(ui.style());
            let width = |label: &str| {
                ui.fonts_mut(|f| {
                    f.layout_no_wrap(label.into(), font.clone(), egui::Color32::WHITE)
                        .size()
                        .x
                })
            };
            let widest = width("Steps").max(width("Ramps"));
            let shown = width(finish);
            ui.add_space((widest - shown).max(0.));
        }
        ui.separator();
        match self.tool {
            Tool::Door => {
                ui.label("Click a side to place one door");
            }
            Tool::Fill => fill_options(ui, &mut self.fill),
            Tool::Select => select_options(
                ui,
                self.elevation,
                &mut self.filter,
                &mut self.range,
                number_fields,
            ),
            _ => brush_options(ui, &mut self.shape, &mut self.size),
        }
    }
}

/// The brushes whose part of the bar differs, one for each kind. Erase stands for every
/// brush that shows only the brush shape and Draw Size.
const KINDS: [Tool; 5] = [
    Tool::Floor,
    Tool::Erase,
    Tool::Door,
    Tool::Fill,
    Tool::Select,
];

/// Room for the measured rows.
const MEASURE_HEIGHT: f32 = 10_000.0;

/// Where the brush's part of the bar starts, and what it shows.
#[derive(Clone, PartialEq)]
struct Key {
    width: f32,
    /// From the bar's left edge to where the brush's part starts on its line.
    lead: f32,
    /// The height of the controls already on that line.
    line: f32,
    pixels_per_point: f32,
    style: Arc<egui::Style>,
    controls: BrushControls,
}

/// Measures every brush's part of the bar in a context of its own, so the measuring adds no
/// widgets, hover targets or accessibility nodes to the editor's.
#[derive(Default)]
pub struct OptionsBar {
    ctx: Option<egui::Context>,
    last: Option<(Key, f32)>,
    /// The space the bar kept below the active brush's controls in the last pass. The
    /// tallest brush keeps none.
    pub(super) reserved: f32,
}

impl OptionsBar {
    /// The height, from the top of the line the cursor is on, that the tallest brush's part
    /// of the bar would take if it started at the cursor. `ui` is the bar's wrapping row,
    /// drawn up to where the brush's part begins.
    pub(super) fn tallest(&mut self, ui: &Ui, current: &BrushControls) -> f32 {
        let cursor = ui.cursor();
        let spacing = ui.spacing().item_spacing.x;
        let key = Key {
            width: ui.max_rect().width(),
            lead: cursor.left() - ui.max_rect().left(),
            line: (ui.min_rect().bottom() - cursor.top()).max(0.0),
            pixels_per_point: ui.ctx().pixels_per_point(),
            style: ui.style().clone(),
            controls: *current,
        };
        if let Some((last, height)) = &self.last {
            if *last == key {
                return *height;
            }
        }
        let ctx = self.ctx.get_or_insert_with(|| {
            let measure = egui::Context::default();
            // The editor's fonts, so every label measures as it draws.
            measure.set_fonts(ui.ctx().fonts_mut(|fonts| fonts.definitions().clone()));
            measure
        });
        // Text options come from the context's own style.
        ctx.set_global_style(ui.ctx().global_style());
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                vec2(key.width, MEASURE_HEIGHT),
            )),
            ..Default::default()
        };
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(key.pixels_per_point);
        let mut tallest = 0.0_f32;
        let output = ctx.run_ui(input, |root| {
            tallest = 0.0;
            for tool in KINDS {
                let mut row = root.new_child(
                    UiBuilder::new()
                        .id_salt(("options_bar_measure", format!("{tool:?}")))
                        // Sized as `horizontal_wrapped` sizes the bar: one control high,
                        // growing with each wrapped line.
                        .max_rect(Rect::from_min_size(
                            pos2(0.0, 0.0),
                            vec2(key.width, key.style.spacing.interact_size.y),
                        ))
                        .layout(Layout::left_to_right(Align::Center).with_main_wrap(true))
                        .style(key.style.clone()),
                );
                // Stand in for the zoom and elevation controls before the brush's part.
                if key.lead > spacing {
                    row.allocate_space(vec2(key.lead - spacing, key.line));
                }
                let mut controls = BrushControls {
                    tool,
                    ..key.controls
                };
                controls.show(&mut row, &mut Vec::new());
                tallest = tallest.max(row.min_rect().height());
            }
        });
        // The measuring context never shows anything, so its shapes and textures go unused.
        output.drop_without_applying_deltas();
        self.last = Some((key, tallest));
        tallest
    }
}
