//! Controls for the read-only reference overlay. Each one changes only the editor's display
//! settings for the open map: never the project, its history or its saved state.
use crate::compare::{self, Band, Offset, MAX_HEIGHT_TENTHS, MAX_OFFSET_CELLS};
use crate::Editor;
use bdrpg::project::MapId;
use bdrpg::spatial::Elevation;
use bevy_egui::egui::{self, Button, RichText, Ui};
use editor_model::EDITABLE_ELEVATIONS;

fn label(editor: &Editor, id: MapId) -> String {
    let name = editor
        .session
        .project()
        .maps()
        .get(&id)
        .map_or("", |map| map.name.as_str())
        .replace(['\n', '\r'], " ");
    format!("{} · {name}", id.0)
}

fn others(editor: &Editor) -> Vec<MapId> {
    let active = editor.session.map_id();
    editor
        .session
        .project()
        .maps()
        .keys()
        .copied()
        .filter(|&id| id != active)
        .collect()
}

/// Compare the open map with `reference`, or replace its current reference.
pub(super) fn choose(editor: &mut Editor, reference: MapId) {
    let active = editor.session.map_id();
    editor.canvas.comparisons.set_reference(active, reference);
}

pub(super) fn stop(editor: &mut Editor) {
    let active = editor.session.map_id();
    editor.canvas.comparisons.remove(active);
}

pub(super) fn reference(editor: &Editor) -> Option<MapId> {
    let active = editor.session.map_id();
    editor
        .canvas
        .comparisons
        .get(active)
        .map(|settings| settings.reference)
}

/// The View menu's entries: pick a reference by ID and name, or stop comparing.
pub(super) fn view_menu(ui: &mut Ui, editor: &mut Editor) {
    let current = reference(editor);
    let maps = others(editor);
    ui.add_enabled_ui(!maps.is_empty(), |ui| {
        ui.menu_button("Compare with map", |ui| {
            for id in maps {
                if ui
                    .radio(current == Some(id), label(editor, id))
                    .on_hover_text("Show this map read-only under the open map")
                    .clicked()
                {
                    choose(editor, id);
                    ui.close();
                }
            }
        })
        .response
        .on_disabled_hover_text("Add another map to compare with");
    });
    if ui
        .add_enabled(current.is_some(), Button::new("Stop comparing"))
        .clicked()
    {
        stop(editor);
        ui.close();
    }
}

/// The reference bar under the tool options, shown while the open map has a reference. Returns
/// whether **Layers** was open in this pass, when a press outside only closes it.
pub(super) fn bar(ui: &mut Ui, editor: &mut Editor, level: Option<Elevation>) -> bool {
    let active = editor.session.map_id();
    let Some(settings) = editor.canvas.comparisons.get(active).copied() else {
        return false;
    };
    let band = level.unwrap_or(editor.session.elevation).rounded_level();
    // Settings for a reference in other units would change nothing drawn, so they wait.
    let unsupported = editor
        .session
        .project()
        .maps()
        .get(&settings.reference)
        .and_then(|reference| {
            compare::units(
                editor.session.map().dungeon().dimensions(),
                reference.dungeon().dimensions(),
            )
            .err()
        });
    let supported = unsupported.is_none();
    let why = unsupported.map_or_else(String::new, |problem| {
        format!("The reference isn't drawn: {problem}")
    });
    let mut next = settings;
    let mut replace = None;
    let mut close = false;
    let mut layers_open = false;
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        ui.label(RichText::new("■").color(compare::INK))
            .on_hover_text("Reference map, drawn read-only in blue with dashed edges");
        ui.label("Reference");
        egui::ComboBox::from_id_salt(("compare_reference", active.0))
            .selected_text(label(editor, settings.reference))
            .width(150.)
            .truncate()
            .show_ui(ui, |ui| {
                for id in others(editor) {
                    if ui
                        .selectable_label(id == settings.reference, label(editor, id))
                        .clicked()
                    {
                        replace = Some(id);
                    }
                }
            })
            .response
            .on_hover_text(format!(
                "Editing {}. Choose the map to show under it.",
                label(editor, active)
            ));
        ui.add_enabled(supported, egui::Checkbox::new(&mut next.visible, "Show"))
            .on_hover_text("Hide the reference without forgetting its alignment")
            .on_disabled_hover_text(&why);
        // Start a new row when the label, slider and read-only percentage need more room.
        if ui.available_size_before_wrap().x < ui.spacing().slider_width + 140. {
            ui.end_row();
        }
        let opacity_label = ui.label("Opacity").id;
        ui.add_enabled(
            supported,
            egui::Slider::new(&mut next.opacity, 0..=100)
                .show_value(false)
                .step_by(5.),
        )
        .labelled_by(opacity_label)
        .on_disabled_hover_text(&why);
        ui.add_enabled(
            supported,
            egui::Label::new(format!("{}%", next.opacity)).selectable(false),
        );
        ui.separator();
        let cells = "Whole cells. The reference map itself never moves.";
        let x_label = ui.label("X").id;
        editor.number_fields.push(ui.next_auto_id());
        ui.add_enabled(
            supported,
            egui::DragValue::new(&mut next.offset.x)
                .range(-MAX_OFFSET_CELLS..=MAX_OFFSET_CELLS)
                .speed(1.),
        )
        .labelled_by(x_label)
        .on_hover_text(cells)
        .on_disabled_hover_text(&why);
        let z_label = ui.label("Z").id;
        editor.number_fields.push(ui.next_auto_id());
        ui.add_enabled(
            supported,
            egui::DragValue::new(&mut next.offset.z)
                .range(-MAX_OFFSET_CELLS..=MAX_OFFSET_CELLS)
                .speed(1.),
        )
        .labelled_by(z_label)
        .on_hover_text(cells)
        .on_disabled_hover_text(&why);
        let height_label = ui.label("Height").id;
        let ticks_per_unit = f64::from(crate::elevation::TICKS_PER_UNIT);
        let mut height = f64::from(next.offset.height_tenths) / ticks_per_unit;
        let limit = f64::from(MAX_HEIGHT_TENTHS) / ticks_per_unit;
        editor.number_fields.push(ui.next_auto_id());
        if ui
            .add_enabled(
                supported,
                egui::DragValue::new(&mut height)
                    .range(-limit..=limit)
                    .speed(0.01)
                    .fixed_decimals(2),
            )
            .labelled_by(height_label)
            .on_hover_text(
                "Elevations added to the reference's heights, to 0.01. Your brush keeps its own elevation.",
            )
            .on_disabled_hover_text(&why)
            .changed()
        {
            next.offset.height_tenths = (height * ticks_per_unit).round() as i32;
        }
        if ui
            .add_enabled(
                supported && next.offset != Offset::default(),
                Button::new("Reset"),
            )
            .on_hover_text("Put the reference back on the maps' shared origin")
            .clicked()
        {
            next.offset = Offset::default();
        }
        // Layers has settings to edit in place, not one-shot menu commands.
        let layers = egui::containers::menu::MenuButton::new("Layers").config(
            egui::containers::menu::MenuConfig::new()
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
        );
        let (_, menu) = layers.ui(ui, |ui| {
            ui.checkbox(&mut next.legend, "Legend")
                .on_hover_text("Name both maps and the reference heights in the Map View's corner");
            if !supported {
                ui.label(&why);
            }
            // A scope inside the menu, not around its button: the bar's wrapping row can't
            // place a scope, so the button would squeeze into the space left on the row.
            ui.add_enabled_ui(supported, |ui| {
                ui.separator();
                ui.checkbox(&mut next.floors, "Floors");
                ui.add_enabled(
                    next.floors,
                    egui::Checkbox::new(&mut next.outline_only, "Outline only"),
                )
                .on_hover_text("Draw floor edges without a fill, for crowded areas");
                ui.checkbox(&mut next.boundaries, "Walls, doors and openings")
                    .on_hover_text("Generated walls follow View › Generated walls");
                ui.separator();
                let follow = settings.filter(band);
                if ui
                    .radio(next.band == Band::Follow, "Heights that land on this band")
                    .on_hover_text(
                        "Show the reference heights that the height offset puts in the band you're viewing",
                    )
                    .clicked()
                {
                    next.band = Band::Follow;
                }
                let fixed = match next.band {
                    Band::Fixed(fixed) => fixed,
                    Band::Follow => Elevation::from_tenths(band_tenths(follow))
                        .map_or(0, Elevation::rounded_level),
                };
                ui.horizontal(|ui| {
                    if ui
                        .radio(matches!(next.band, Band::Fixed(_)), "Reference band")
                        .on_hover_text("Always show this band of the reference, whatever you view")
                        .clicked()
                    {
                        next.band = Band::Fixed(fixed);
                    }
                    let mut value = fixed;
                    let band_label = ui.label("Band elevation").id;
                    editor.number_fields.push(ui.next_auto_id());
                    if ui
                        .add_enabled(
                            matches!(next.band, Band::Fixed(_)),
                            egui::DragValue::new(&mut value)
                                .range(EDITABLE_ELEVATIONS)
                                .speed(1.)
                                .custom_formatter(|value, _| {
                                    compare::display_ticks((value * 10.).round() as i32)
                                        .trim_start_matches('+').to_owned()
                                })
                                .custom_parser(|text| compare::parse_tenths(text.trim()).map(f64::from)),
                        )
                        .labelled_by(band_label)
                        .changed()
                    {
                        next.band = Band::Fixed(value);
                    }
                });
            });
        });
        layers_open = menu.is_some();
        if ui
            .add(Button::new("×").frame(false))
            .on_hover_text("Stop comparing. The reference map is unchanged.")
            .clicked()
        {
            close = true;
        }
    });
    next.offset = next.offset.clamped();
    next.band = next.band.clamped();
    if close {
        editor.canvas.comparisons.remove(active);
    } else if let Some(id) = replace {
        editor.canvas.comparisons.set_reference(active, id);
    } else if next != settings {
        if let Some(stored) = editor.canvas.comparisons.get_mut(active) {
            *stored = next;
        }
    }
    layers_open
}

/// The reference height a following filter centres on, for a fixed band's first value.
fn band_tenths(filter: compare::Filter) -> i32 {
    match filter {
        compare::Filter::Lands {
            active_band,
            height_tenths,
        } => i32::from(active_band) * 10 - height_tenths,
        compare::Filter::Fixed(band) => i32::from(band) * 10,
    }
}
