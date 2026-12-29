//! Controls for the read-only reference overlay. Each one changes only the editor's display
//! settings for the open map: never the project, its history or its saved state.
use crate::compare::{self, Band, Offset, MAX_HEIGHT_TENTHS, MAX_OFFSET_CELLS};
use crate::elevation::{band_at_ticks, editable_bands, view_band, TICKS_PER_UNIT};
use crate::Editor;
use bdrpg::project::MapId;
use bdrpg::spatial::Elevation;
use bevy_egui::egui::{self, Button, RichText, Ui};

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

/// The deferred integer edit must not carry across actual Layers sessions.
/// Alternate between two field IDs, rather than accumulating private
/// DragValue edit states at a new ID on every reopening.
#[derive(Clone, Copy)]
struct BandEditSession {
    popup: egui::Id,
    last_drawn_pass: u64,
    slot: bool,
}

/// The reference bar under the tool options, shown while the open map has a reference. Returns
/// whether **Layers** was open in this pass, when a press outside only closes it.
pub(super) fn bar(ui: &mut Ui, editor: &mut Editor, level: Option<Elevation>) -> bool {
    let active = editor.session.map_id();
    let Some(settings) = editor.canvas.comparisons.get(active).copied() else {
        return false;
    };
    let band = view_band(level.unwrap_or(editor.session.elevation));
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
        //
        // A deferred DragValue edit survives the frame that hides its widget.
        // Egui reports lost focus for two passes, so immediately reopening
        // the same field ID can accept a draft that Esc or Layers canceled.
        // Use the real popup's state before toggling it, and keep its field
        // identity only while that same menu was drawn and remains open.
        let button_id = ui.next_auto_id();
        let session_id = button_id.with(("reference-band-session", active.0, settings.reference.0));
        let pass = ui.ctx().cumulative_pass_nr();
        let previous = ui.data(|data| data.get_temp::<BandEditSession>(session_id));
        let slot = previous.is_some_and(|session| {
            if session.last_drawn_pass.checked_add(1) == Some(pass)
                && egui::Popup::is_id_open(ui.ctx(), session.popup)
            {
                session.slot
            } else {
                !session.slot
            }
        });
        let layers = egui::containers::menu::MenuButton::new("Layers").config(
            egui::containers::menu::MenuConfig::new()
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
        );
        let (button, menu) = layers.ui(ui, |ui| {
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
                    Band::Follow => initial_fixed_band(follow),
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
                    let edited = ui
                        .push_id(("reference-band", active.0, settings.reference.0, slot), |ui| {
                            editor.number_fields.push(ui.next_auto_id());
                            ui.add_enabled(
                                matches!(next.band, Band::Fixed(_)),
                                egui::DragValue::new(&mut value)
                                    .range(editable_bands())
                                    .speed(1.)
                                    .fixed_decimals(0)
                                    // Parse the whole draft on exit, not its integer
                                    // prefix while the user types a rejected decimal.
                                    .update_while_editing(false)
                                    .custom_parser(|text| text.trim().parse::<i16>().ok().map(f64::from)),
                            )
                            .labelled_by(band_label)
                            .on_hover_text(
                                "Whole band number. Enter or click outside to accept; Esc or Layers cancels an unaccepted draft.",
                            )
                            .changed()
                        })
                        .inner;
                    if edited {
                        next.band = Band::Fixed(value);
                    }
                });
            });
        });
        // MenuButton uses next_auto_id for its button. Store only an actual
        // content pass; a closed/absent menu will not consume a slot. The
        // previous slot cannot be reused until another session and a close
        // have intervened, after egui's lost-focus window for that ID.
        debug_assert_eq!(button.id, button_id);
        layers_open = menu.is_some();
        if layers_open {
            ui.data_mut(|data| {
                data.insert_temp(
                    session_id,
                    BandEditSession {
                        popup: egui::Popup::default_response_id(&button),
                        last_drawn_pass: pass,
                        slot,
                    },
                );
            });
        }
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

/// The reference band at the center of the following filter, constrained to
/// the editable band range even when an offset places that center far away.
fn initial_fixed_band(filter: compare::Filter) -> i16 {
    let band = match filter {
        compare::Filter::Lands {
            active_band,
            height_tenths,
        } => band_at_ticks(
            i64::from(active_band) * i64::from(TICKS_PER_UNIT) - i64::from(height_tenths),
        ),
        compare::Filter::Fixed(band) => i64::from(band),
    };
    band.clamp(
        i64::from(*editable_bands().start()),
        i64::from(*editable_bands().end()),
    ) as i16
}

#[test]
fn switching_to_fixed_uses_the_signed_reference_band_and_editable_clamp() {
    let following = |active_band, height_tenths| compare::Filter::Lands {
        active_band,
        height_tenths,
    };
    assert_eq!(initial_fixed_band(following(1, 50)), 0);
    assert_eq!(initial_fixed_band(following(1, 49)), 1);
    assert_eq!(initial_fixed_band(following(0, 50)), -1);
    assert_eq!(initial_fixed_band(following(0, 49)), 0);
    assert_eq!(initial_fixed_band(following(0, MAX_HEIGHT_TENTHS)), -1);
    assert_eq!(initial_fixed_band(following(0, -MAX_HEIGHT_TENTHS)), 1);
    assert_eq!(initial_fixed_band(compare::Filter::Fixed(0)), 0);
}
