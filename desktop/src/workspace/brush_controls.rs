//! The brush's own controls at the end of the Map View options bar, and the bar's steady height.
//!
//! Floor, Fill and Select carry more controls than Erase, Wall and Door, so at some window
//! widths their part of the bar wraps onto a second line. The bar keeps the height of the
//! tallest bar any brush, Pointer, Move or paste would show at the current width, so switching
//! between them never moves the Map View (#228).

use super::{
    brush_options, elevation_label, fill_options, inspect_options, move_options, paint_finish,
    paste_options, select_options,
};
use bdrpg::spatial::Elevation;
use bevy_egui::egui::{self, pos2, vec2, Align, Layout, Rect, Ui, UiBuilder, Vec2};
use editor_model::{BrushShape, BrushSize, FillMode, Filter, Session, Tool};
use std::sync::Arc;

/// One brush's part of the options bar, read from the editor and written back after drawing.
/// Holding copies lets the bar also draw every other brush's part where nothing sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BrushControls {
    pub tool: Tool,
    pub exterior: bool,
    pub smooth: bool,
    pub finish_only: bool,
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
            finish_only: session.finish_only(),
            smooth_enabled: level.is_some_and(editor_model::editable_elevation),
            shape: session.brush_shape,
            size: session.brush_size,
            fill: session.fill_mode,
            elevation: session.elevation,
            filter: selecting.filter,
            range: selecting.range,
        }
    }

    /// Draws Auto Wall, the shared finish for Floor and Fill, and the brush's own options.
    pub fn show(&mut self, ui: &mut Ui, number_fields: &mut Vec<egui::Id>) {
        ui.checkbox(&mut self.exterior, "Auto Wall").on_hover_text(
            "Place walls on newly exposed edges when you paint or erase floors. Changing this setting keeps existing walls. New adjoining floors auto-join eligible walls, preserving doors and openings.",
        );
        if matches!(self.tool, Tool::Floor | Tool::Fill) {
            let finish = paint_finish(self.smooth);
            ui.add_enabled(
                self.smooth_enabled,
                egui::Checkbox::new(&mut self.smooth, finish),
            )
            .on_hover_text(if self.tool == Tool::Floor && self.finish_only {
                "Set the shared finish of the highlighted connection. Stacked choices stay unchanged."
            } else {
                "Floor paint sets all four connections to Steps or Ramps. Repaint either end to change a connection. Stacked choices stay unchanged."
            })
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
        if self.tool == Tool::Floor {
            ui.checkbox(&mut self.finish_only, "Finish only")
                .on_hover_text("Paint shared connections like sides, from either end at the exact active elevation. Never move or add floors.");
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

/// What the bar shows after the zoom and elevation controls. Erase stands for every brush that
/// shows only the brush shape and Draw Size.
#[derive(Clone, Copy, Debug)]
enum Part {
    Brush(Tool),
    Inspect,
    Move,
    Paste,
}

const PARTS: [Part; 8] = [
    Part::Brush(Tool::Floor),
    Part::Brush(Tool::Erase),
    Part::Brush(Tool::Door),
    Part::Brush(Tool::Fill),
    Part::Brush(Tool::Select),
    Part::Inspect,
    Part::Move,
    Part::Paste,
];

/// Room for the measured rows.
const MEASURE_HEIGHT: f32 = 10_000.0;

/// The sizes of the bar's own controls before the elevation label's text and after it, the same
/// in every mode. The measuring stands them in with empty space of these sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Prefix {
    /// Zoom with its + and − buttons.
    pub zoom: Vec2,
    /// Pencil, Pointer and Move as a wrapping group.
    pub modes: Vec2,
    /// The elevation field and its arrows.
    pub spinner: Vec2,
    /// The band label.
    pub band: Vec2,
}

/// Everything the bar's layout depends on.
#[derive(Clone)]
struct Key {
    /// Where the bar's row is. Measuring at the same place rounds to the same pixels.
    row: Rect,
    pixels_per_point: f32,
    /// The style the row started from, and the spacing it sets. A style compares by value,
    /// which is slow, so the row's own style, new every frame, is not compared.
    base_style: Arc<egui::Style>,
    item_spacing: Vec2,
    prefix: Prefix,
    controls: BrushControls,
}

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.row == other.row
            && self.pixels_per_point == other.pixels_per_point
            && self.prefix == other.prefix
            && self.controls == other.controls
            && self.item_spacing == other.item_spacing
            && (Arc::ptr_eq(&self.base_style, &other.base_style)
                || self.base_style == other.base_style)
    }
}

/// Measures every bar in a context of its own, so the measuring adds no widgets, hover targets
/// or accessibility nodes to the editor's.
#[derive(Default)]
pub struct OptionsBar {
    ctx: Option<egui::Context>,
    last: Option<(Key, f32)>,
    /// The space the bar kept below the active bar's controls in the last pass. Only the
    /// tests read it: the tallest bar keeps none.
    pub(super) reserved: f32,
}

impl OptionsBar {
    /// The height of the tallest bar that any brush, Pointer, Move or paste would draw in `ui`, the
    /// bar's wrapping row, with the zoom and elevation controls of the sizes in `prefix`.
    /// `base_style` is the row's style before the row changed its spacing.
    pub(super) fn tallest(
        &mut self,
        ui: &Ui,
        base_style: &Arc<egui::Style>,
        prefix: &Prefix,
        current: &BrushControls,
    ) -> f32 {
        let key = Key {
            row: Rect::from_min_size(
                ui.max_rect().min,
                vec2(ui.max_rect().width(), ui.spacing().interact_size.y),
            ),
            pixels_per_point: ui.ctx().pixels_per_point(),
            base_style: base_style.clone(),
            item_spacing: ui.spacing().item_spacing,
            prefix: *prefix,
            controls: *current,
        };
        if let Some((last, height)) = &self.last {
            if *last == key {
                return *height;
            }
        }
        let ctx = self.ctx.get_or_insert_with(egui::Context::default);
        // The editor's fonts and text options, so every label measures as it draws. Copied on
        // each measurement, which runs only when the bar's layout can have changed.
        ctx.set_fonts(ui.ctx().fonts_mut(|fonts| fonts.definitions().clone()));
        ctx.set_global_style(ui.ctx().global_style());
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_max(
                pos2(0.0, 0.0),
                key.row.max + vec2(0.0, MEASURE_HEIGHT),
            )),
            ..Default::default()
        };
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(key.pixels_per_point);
        let style = ui.style().clone();
        let mut tallest = 0.0_f32;
        let output = ctx.run_ui(input, |root| {
            tallest = 0.0;
            for (i, part) in PARTS.into_iter().enumerate() {
                let mut row = root.new_child(
                    UiBuilder::new()
                        .id_salt(("options_bar_measure", i))
                        // Sized as `horizontal_wrapped` sizes the bar: one control high,
                        // growing with each wrapped line.
                        .max_rect(key.row)
                        .layout(Layout::left_to_right(Align::Center).with_main_wrap(true))
                        .style(style.clone()),
                );
                // The same controls as the bar, in the same order, as `tool_options` draws them.
                row.allocate_space(key.prefix.modes);
                row.separator();
                row.allocate_space(key.prefix.zoom);
                row.separator();
                row.label(elevation_label(matches!(part, Part::Inspect | Part::Move)));
                row.allocate_space(key.prefix.spinner);
                row.allocate_space(key.prefix.band);
                row.separator();
                match part {
                    Part::Brush(tool) => {
                        let mut controls = BrushControls {
                            tool,
                            ..key.controls
                        };
                        controls.show(&mut row, &mut Vec::new());
                    }
                    Part::Inspect => inspect_options(&mut row),
                    Part::Move => move_options(&mut row),
                    Part::Paste => {
                        paste_options(&mut row, None);
                    }
                }
                tallest = tallest.max(row.min_rect().bottom() - key.row.top());
            }
        });
        // The measuring context never shows anything, so its shapes and textures go unused.
        output.drop_without_applying_deltas();
        self.last = Some((key, tallest));
        tallest
    }
}
