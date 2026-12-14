//! The Grimrock 2-style workspace: Project and Brushes on the left, the Map View in the centre,
//! and Preview, Inspector and Diagnostics on the right.
mod diagnostics;
mod inventory;
mod tabs;

use crate::dialogs::Dialog;
use crate::shortcuts::Action;
use crate::{Editor, Rename};
use bdrpg::navigation::FollowError;
use bdrpg::project::MapId;
use bdrpg::spatial::Elevation;
use bevy_egui::egui::{
    self, text::CCursorRange, vec2, Align, Button, Color32, Key, Layout, RichText, TextEdit,
};
pub(super) use diagnostics::Diagnostics;
use editor_model::{BrushShape, BrushSize, FillMode, Session, Tool, EDITABLE_ELEVATIONS};
pub(super) use inventory::Inventory;
pub(super) use tabs::MapTabs;

const HEADER: Color32 = Color32::from_rgb(36, 39, 46);
/// 5.2:1 on the selection colour.
const OPEN_MAP: Color32 = Color32::from_rgb(255, 210, 140);
const COLLAPSED: f32 = 22.0;

pub const BRUSHES: [(Tool, Key, &str, &str); 7] = [
    (
        Tool::Floor,
        Key::F,
        "Floor",
        "Paint floors at the active elevation",
    ),
    (
        Tool::Erase,
        Key::E,
        "Erase",
        "Erase floors at the active elevation",
    ),
    (Tool::Wall, Key::W, "Wall", "Paint walls on cell sides"),
    (Tool::Door, Key::D, "Door", "Click a side to place one door"),
    (
        Tool::Opening,
        Key::O,
        "Opening",
        "Paint openings: a side with no wall, even on the map's outer edge",
    ),
    (
        Tool::Clear,
        Key::C,
        "Clear",
        "Remove painted walls, doors and openings",
    ),
    (
        Tool::Fill,
        Key::B,
        "Fill",
        "Click empty space to add floors, or a floor to erase",
    ),
];

pub fn show(root: &mut egui::Ui, editor: &mut Editor) {
    editor.sync_tabs();
    // A foreground menu would receive the palette's outside click before the canvas.
    if editor.canvas.palette_open() {
        egui::Popup::close_all(root.ctx());
    }
    egui::Panel::top("menu").show(root, |ui| menu_bar(ui, editor));
    egui::Panel::bottom("status").show(root, |ui| status(ui, editor));

    let mut open = editor.left_open;
    let mut toggle = false;
    egui::Panel::show_switched(
        root,
        &mut open,
        egui::Panel::left("left_collapsed")
            .resizable(true)
            .exact_size(COLLAPSED),
        egui::Panel::left("left")
            .resizable(true)
            .default_size(210.0)
            .size_range(150.0..=420.0),
        |ui, expanded| {
            if expanded {
                left_column(ui, editor, &mut toggle);
            } else {
                toggle = collapsed_strip(ui, "\u{25b6}", "Show Project and Brushes");
            }
        },
    );
    editor.left_open = open != toggle;

    let right_max = (root.available_width() - crate::palette::SIZE.x - 4.0).clamp(170.0, 480.0);
    let mut open = editor.right_open;
    let mut toggle = false;
    egui::Panel::show_switched(
        root,
        &mut open,
        egui::Panel::right("right_collapsed")
            .resizable(true)
            .exact_size(COLLAPSED),
        egui::Panel::right("right")
            .resizable(true)
            .default_size(230.0)
            .size_range(170.0..=right_max),
        |ui, expanded| {
            if expanded {
                right_column(ui, editor, &mut toggle);
            } else {
                toggle = collapsed_strip(ui, "\u{25c0}", "Show Preview, Inspector and Diagnostics");
            }
        },
    );
    editor.right_open = open != toggle;

    egui::CentralPanel::no_frame().show(root, |ui| {
        egui::Panel::top("tool_options").show(ui, |ui| {
            tabs::show(ui, editor);
            tool_options(ui, editor);
        });
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let picked_marker = editor.canvas.show(
                ui,
                &mut editor.session,
                &mut editor.message,
                &editor.keymap,
                editor.inventory.is_some(),
            );
            if picked_marker {
                editor.right_open = true;
            }
        });
    });
    // Put the outside-click target above the workspace, below the foreground palette.
    if editor.canvas.palette_open() {
        // A menu click and the palette shortcut can arrive in the same pass.
        egui::Popup::close_all(root.ctx());
        root.interact(
            root.ctx().viewport_rect(),
            "dismiss_quick_tools".into(),
            egui::Sense::CLICK | egui::Sense::DRAG,
        );
    }
}

fn collapsed_strip(ui: &mut egui::Ui, icon: &str, hint: &str) -> bool {
    ui.vertical_centered(|ui| ui.small_button(icon).on_hover_text(hint).clicked())
        .inner
}

/// A titled strip across the panel, with optional buttons on its right.
fn header(ui: &mut egui::Ui, title: &str, right: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(if ui.visuals().dark_mode {
            HEADER
        } else {
            Color32::from_gray(222)
        })
        .inner_margin(egui::Margin::symmetric(6, 3))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.strong(title);
                ui.with_layout(Layout::right_to_left(Align::Center), right);
            });
        });
}

fn menu_bar(ui: &mut egui::Ui, editor: &mut Editor) {
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("File", |ui| {
            menu_action(ui, editor, Action::New, "New project…", true);
            menu_action(ui, editor, Action::Open, "Open…", true);
            ui.separator();
            menu_action(ui, editor, Action::Save, "Save", true);
            menu_action(ui, editor, Action::SaveAs, "Save As…", true);
            ui.separator();
            menu_action(ui, editor, Action::Quit, "Quit", true);
        });
        ui.menu_button("Edit", |ui| {
            let undo = editor.session.can_undo();
            let redo = editor.session.can_redo();
            menu_action(ui, editor, Action::Undo, "Undo", undo);
            menu_action(ui, editor, Action::Redo, "Redo", redo);
            ui.separator();
            if ui.button("Shortcuts…").clicked() {
                editor.session.cancel_stroke();
                editor.dialog = Some(Dialog::Shortcuts(editor.keymap.edit()));
                ui.close();
            }
        });
        ui.menu_button("View", |ui| {
            if ui.button("Frame map").clicked() {
                editor.session.cancel_stroke();
                editor.canvas.frame_map();
                ui.close();
            }
            ui.separator();
            ui.checkbox(&mut editor.canvas.show_grid, "Grid")
                .on_hover_text("The grid hides at overview zoom");
            ui.checkbox(&mut editor.canvas.show_generated, "Generated walls")
                .on_hover_text("Display only. Painted walls and the map’s exterior-wall setting are unchanged.");
            ui.checkbox(&mut editor.canvas.color_elevations, "Color by elevation")
                .on_hover_text("Show floors at every height. The active elevation stays brighter. This doesn’t change what your brush edits.");
            ui.separator();
            ui.checkbox(&mut editor.left_open, "Project and Brushes");
            ui.checkbox(&mut editor.right_open, "Preview, Inspector and Diagnostics");
        });
    });
}

fn menu_action(ui: &mut egui::Ui, editor: &mut Editor, action: Action, label: &str, enabled: bool) {
    let mut hint = editor.keymap.hint(action);
    if action == Action::Redo {
        hint += " / ";
        hint += &editor.keymap.hint(Action::AlternateRedo);
    }
    if ui
        .add_enabled(enabled, Button::new(label).right_text(hint))
        .clicked()
    {
        action.run(editor);
    }
}

fn left_column(ui: &mut egui::Ui, editor: &mut Editor, collapse: &mut bool) {
    let max = (ui.available_height() - 190.0).max(90.0);
    egui::Panel::top("project")
        .frame(egui::Frame::new())
        .resizable(true)
        .default_size(200.0_f32.min(max))
        .size_range(90.0..=max)
        .show(ui, |ui| project_panel(ui, editor, collapse));
    brushes_panel(ui, editor);
}

fn project_panel(ui: &mut egui::Ui, editor: &mut Editor, collapse: &mut bool) {
    header(ui, "Project", |ui| {
        *collapse = ui
            .small_button("\u{25c0}")
            .on_hover_text("Hide Project and Brushes")
            .clicked();
    });
    ui.horizontal(|ui| {
        let maps = ui.selectable_label(editor.inventory.is_none(), "Map List");
        if editor.inventory.is_some()
            && inventory::clicked(&maps)
            && inventory::allowed(ui.ctx(), editor)
        {
            editor.inventory = None;
            editor.canvas.inspection.set_picking(false);
            editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
        }
        let outliner = ui
            .add_enabled(
                editor.renaming.is_none(),
                Button::selectable(editor.inventory.is_some(), "Outliner"),
            )
            .on_disabled_hover_text("Finish renaming the map first")
            .on_hover_text("Inspect the open map. Choose a brush to paint again.");
        if inventory::clicked(&outliner) && inventory::allowed(ui.ctx(), editor) {
            editor.session.cancel_stroke();
            editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
            editor.canvas.inspection.set_picking(true);
            editor.canvas.inspection.reveal = true;
            editor.inventory.get_or_insert_default();
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add_enabled(editor.inventory.is_none(), Button::new("+").small())
                .on_hover_text("Add map")
                .on_disabled_hover_text("Switch to Map List to add a map")
                .clicked()
            {
                add_map(editor);
            }
        });
    });
    if editor.inventory.is_some() {
        inventory::show(ui, editor);
        return;
    }
    let (folder, path) = project_caption(editor.session.directory());
    ui.label(RichText::new(folder).weak()).on_hover_text(path);
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| map_list(ui, editor));
}

/// The folder name is visible even when the project argument is just `.`.
pub(super) fn project_caption(directory: &std::path::Path) -> (String, String) {
    let full = std::path::absolute(directory).unwrap_or_else(|_| directory.into());
    let folder = full.file_name().map_or_else(
        || full.display().to_string(),
        |n| n.to_string_lossy().into(),
    );
    (folder, full.display().to_string())
}

fn add_map(editor: &mut Editor) {
    match editor.session.add_map("New map") {
        Ok(id) => {
            editor.open_from_list(id);
            editor.renaming = Some(Rename {
                id,
                text: "New map".into(),
                started: false,
            });
        }
        Err(err) => editor.message = Some(format!("Could not add a map: {err}")),
    }
}

// inventory::clicked has already checked every primary press and release against this row.
fn batched_pair(input: &egui::InputState) -> bool {
    input
        .events
        .iter()
        .filter(|event| {
            matches!(
                event,
                egui::Event::PointerButton {
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    ..
                }
            )
        })
        .nth(1)
        .is_some()
}

fn map_list(ui: &mut egui::Ui, editor: &mut Editor) {
    let before_click = if ui.input(|i| i.pointer.any_click()) {
        editor.tabs.inspected_before_click.take()
    } else {
        None
    };
    let maps: Vec<(MapId, String)> = editor
        .session
        .project()
        .maps()
        .iter()
        .map(|(&id, map)| (id, map.name.clone()))
        .collect();
    let deletable = maps.len() > 1;
    for (id, name) in maps {
        if editor.renaming.as_ref().is_some_and(|r| r.id == id) {
            rename_field(ui, editor);
            continue;
        }
        let open = id == editor.session.map_id();
        let label = RichText::new(format!("{}  {name}", id.0));
        let label = if open {
            label.color(if ui.visuals().dark_mode {
                OPEN_MAP
            } else {
                Color32::from_rgb(76, 42, 0)
            })
        } else {
            label
        };
        let row = ui
            .add(
                Button::selectable(editor.selected == id, label)
                    .min_size(vec2(ui.available_width(), 0.0)),
            )
            .on_hover_text(if open {
                "Open in the Map View"
            } else {
                "Double-click or press Enter to open"
            });
        if inventory::clicked(&row) && inventory::allowed(ui.ctx(), editor) {
            // egui counts clicks across nearby rows, and rapid pairs can end in a triple.
            let batched = ui.input(batched_pair);
            let prior = before_click.filter(|&(clicked, _)| clicked == id && !batched);
            let double =
                (row.double_clicked() || row.triple_clicked()) && (batched || prior.is_some());
            if double || (row.has_focus() && ui.input(|i| i.key_pressed(Key::Enter))) {
                // A single click inspects immediately; an opening pair must not change the old tab.
                if let Some((_, inspected)) = prior.filter(|_| double) {
                    editor.selected = inspected;
                }
                editor.open_from_list(id);
                row.surrender_focus();
            } else {
                if row.clicked_by(egui::PointerButton::Primary) {
                    editor.tabs.inspected_before_click = Some((id, editor.selected));
                }
                editor.selected = id;
            }
        }
        row.context_menu(|ui| {
            if inventory::clicked(&ui.add_enabled(!open, Button::new("Open")))
                && inventory::allowed(ui.ctx(), editor)
            {
                editor.open_from_list(id);
            }
            if ui.button("Rename").clicked() {
                editor.renaming = Some(Rename {
                    id,
                    text: name.clone(),
                    started: false,
                });
            }
            if ui
                .add_enabled(deletable, Button::new("Delete\u{2026}"))
                .on_disabled_hover_text("A project keeps at least one map")
                .clicked()
            {
                editor.dialog = Some(Dialog::Delete(id));
            }
            ui.separator();
            if ui.button("Add map").clicked() {
                add_map(editor);
            }
        });
    }
}

fn rename_field(ui: &mut egui::Ui, editor: &mut Editor) {
    let Some(rename) = &mut editor.renaming else {
        return;
    };
    let mut output = TextEdit::singleline(&mut rename.text)
        .desired_width(f32::INFINITY)
        .show(ui);
    let response = output.response.response.clone();
    if !rename.started {
        rename.started = true;
        output
            .state
            .cursor
            .set_char_range(Some(CCursorRange::select_all(&output.galley)));
        output.state.store(ui.ctx(), response.id);
        response.request_focus();
        return;
    }
    if response.lost_focus() {
        let rename = editor.renaming.take().expect("renaming");
        if !ui.input(|i| i.key_pressed(Key::Escape))
            && !editor.session.rename_map(rename.id, &rename.text)
            && rename.text.trim().is_empty()
        {
            editor.message = Some("A map needs a name, so it kept its old one".into());
        }
    }
}

fn brushes_panel(ui: &mut egui::Ui, editor: &mut Editor) {
    header(ui, "Brushes", |_| {});
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            for (tool, _, name, hint) in BRUSHES {
                let action = Action::Brush(tool);
                let brush = ui
                    .add(
                        Button::selectable(
                            !editor.canvas.inspection.picking && editor.session.tool == tool,
                            name,
                        )
                        .right_text(editor.keymap.hint(action))
                        .min_size(vec2(ui.available_width(), 0.0)),
                    )
                    .on_hover_text(hint);
                if brush.clicked()
                    && (editor.inventory.is_none()
                        || (inventory::clicked(&brush) && inventory::allowed(ui.ctx(), editor)))
                {
                    editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
                    action.run(editor);
                }
            }
        });
}

fn right_column(ui: &mut egui::Ui, editor: &mut Editor, collapse: &mut bool) {
    let max = (ui.available_height() - 140.0).max(80.0);
    egui::Panel::top("preview")
        .frame(egui::Frame::new())
        .resizable(true)
        .default_size(130.0_f32.min(max))
        .size_range(60.0..=max)
        .show(ui, |ui| {
            header(ui, "Preview", |ui| {
                *collapse = ui
                    .small_button("\u{25b6}")
                    .on_hover_text("Hide Preview, Inspector and Diagnostics")
                    .clicked();
            });
            ui.add_enabled_ui(false, |ui| {
                ui.horizontal(|ui| {
                    let _ = ui.button("Play");
                    let _ = ui.button("Pause");
                    let _ = ui.button("Stop");
                });
            });
            ui.add_space(12.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("The 3D preview arrives in a later build").weak());
            });
        });
    let max = (ui.available_height() - 70.0).max(60.0);
    diagnostics::refresh(editor);
    egui::Panel::top("inspector")
        .frame(egui::Frame::new())
        .resizable(true)
        .default_size(150.0_f32.min(max))
        .size_range(60.0..=max)
        .show(ui, |ui| inspector(ui, editor));
    diagnostics::show(ui, editor);
}

fn inspector(ui: &mut egui::Ui, editor: &mut Editor) {
    ui.take_available_height();
    let selected = if editor.inventory.is_some() {
        if let Some(target) = editor.canvas.inspection.current(&editor.session) {
            inventory::inspector(ui, editor, target);
            return;
        }
        editor.session.map_id()
    } else {
        editor.selected
    };
    header(ui, "Inspector", |_| {});
    let Some(map) = editor.session.project().maps().get(&selected) else {
        return;
    };
    let dungeon = map.dungeon();
    if let Some(row) = editor.canvas.diagnostics.selected() {
        egui::ScrollArea::vertical()
            .min_scrolled_height(0.)
            .show(ui, |ui| {
                ui.strong(format!("Map {} · {}", selected.0, map.name));
                diagnostics::describe(ui, row);
            });
        return;
    }
    egui::Grid::new("map_details")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label("Map");
            ui.add(egui::Label::new(selected.0.to_string()).wrap());
            ui.end_row();
            ui.label("Name");
            ui.add(egui::Label::new(&map.name).truncate());
            ui.end_row();
            ui.label("Tile Spaces");
            ui.label(dungeon.floors().len().to_string());
            ui.end_row();
            ui.label("Boundaries");
            ui.label(dungeon.boundaries().len().to_string());
            ui.end_row();
        });
}

fn tool_options(ui: &mut egui::Ui, editor: &mut Editor) {
    ui.horizontal_wrapped(|ui| {
        let session = &mut editor.session;
        ui.strong("Map View");
        ui.separator();
        ui.label(if editor.canvas.inspection.picking {
            "Paint elevation"
        } else {
            "Elevation"
        });
        let mut level = session.elevation.0;
        let field = ui.add(
            egui::DragValue::new(&mut level)
                .range(EDITABLE_ELEVATIONS)
                .clamp_existing_to_range(false),
        );
        // Arrow keys skip egui's clamp when existing values are left unclamped.
        if field.changed() {
            level = level.clamp(*EDITABLE_ELEVATIONS.start(), *EDITABLE_ELEVATIONS.end());
        }
        session.elevation = Elevation(level);
        ui.separator();
        if editor.canvas.inspection.picking {
            ui.strong("Inspect");
            ui.label("Click again to cycle. Choose a brush to paint.");
            return;
        }
        let mut exterior = session.map().dungeon().exterior_walls();
        if ui
            .checkbox(&mut exterior, "Exterior walls")
            .on_hover_text("Generate walls along floor edges that face nothing")
            .changed()
        {
            editor.message = session
                .set_exterior_walls(exterior)
                .err()
                .map(|err| format!("Exterior walls rejected: {err}"));
        }
        ui.separator();
        match session.tool {
            Tool::Door => {
                ui.label("Click a side to place one door");
            }
            Tool::Fill => fill_options(ui, session),
            _ => brush_options(ui, session),
        }
    });
}

fn brush_options(ui: &mut egui::Ui, session: &mut Session) {
    for (shape, label) in [
        (BrushShape::Freehand, "Freehand"),
        (BrushShape::Line, "Line"),
        (BrushShape::Rectangle, "Rectangle"),
    ] {
        ui.selectable_value(&mut session.brush_shape, shape, label)
            .on_hover_text("Hold Ctrl when starting a drag to lock its axis");
    }
    if session.brush_shape != BrushShape::Rectangle {
        ui.label("Size");
        for size in [BrushSize::One, BrushSize::Two, BrushSize::Three] {
            ui.selectable_value(&mut session.brush_size, size, size.width().to_string());
        }
    }
}

fn fill_options(ui: &mut egui::Ui, session: &mut Session) {
    for (mode, label, hint) in [
        (
            FillMode::Contiguous,
            "Contiguous",
            "Fill cells connected by a side",
        ),
        (
            FillMode::BoundaryAware,
            "Boundary-aware",
            "Stop the fill at walls and doors",
        ),
        (
            FillMode::AllMatching,
            "All matching",
            "Fill every matching floor or every enclosed pocket",
        ),
    ] {
        ui.selectable_value(&mut session.fill_mode, mode, label)
            .on_hover_text(hint);
    }
}

fn status(ui: &mut egui::Ui, editor: &Editor) {
    let session = &editor.session;
    ui.horizontal(|ui| {
        if !session.editable() && editor.message.is_some() {
            ui.spacing_mut().item_spacing.x = 2.0;
        }
        // Lay out each label once. egui keeps the full text for hover and accessibility.
        let label = |text: String, width: f32| {
            egui::WidgetText::from(text).into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                width.max(0.0),
                egui::FontSelection::Default,
            )
        };
        let width = ui.available_width();
        let revision = label(format!("Revision {}", session.revision()), width);
        let state = if session.unsaved() {
            "\u{2022} Unsaved"
        } else {
            "Saved"
        };
        let saved = label(state.into(), width);
        let warning = (!session.editable()).then(|| {
            let text = format!(
                "Elevation {} is outside {} to {}, so it can't be edited",
                session.elevation.0,
                EDITABLE_ELEVATIONS.start(),
                EDITABLE_ELEVATIONS.end()
            );
            label(text, width)
        });

        let separator = ui
            .style()
            .separator_style(&Default::default(), Default::default())
            .spacing;
        let gaps = 3 + usize::from(warning.is_some()) + usize::from(editor.message.is_some());
        let remaining = width
            - gaps as f32 * (separator + 2.0 * ui.spacing().item_spacing.x)
            - revision.size().x
            - saved.size().x
            - warning.as_ref().map_or(0.0, |w| w.size().x);

        // Reserve the map ID and a few letters. Share tight space with the notice,
        // otherwise leave room for a full ordinary playability verdict.
        let id = session.map_id().0;
        let map_min = label(format!("Map {id}: …"), width).size().x.max(88.0);
        let details = remaining - map_min;
        let message = editor
            .message
            .as_ref()
            .map(|msg| label(msg.clone(), (details - 160.0).max(details * 0.55)));
        let available = remaining - message.as_ref().map_or(0.0, |m| m.size().x);
        let verdict = match session.playable() {
            Ok(()) => "Playable from the start".into(),
            Err(FollowError::MissingStart) => "Not playable: no start floor".into(),
            Err(FollowError::Blocked(cause)) => format!(
                "Not playable: start blocked by {}",
                crate::diagnoses::obstacle(session.map().dungeon(), cause)
            ),
            Err(err) => format!("Not playable: {err:?}"),
        };
        let playable = label(verdict, available - map_min);
        let map = format!("Map {id}: {}", session.map().name);
        ui.label(label(map, available - playable.size().x));
        for field in [
            Some(revision),
            Some(saved),
            Some(playable),
            warning,
            message,
        ]
        .into_iter()
        .flatten()
        {
            ui.separator();
            ui.label(field);
        }
    });
}

/// Panel tests drive the real workspace through egui_kittest, which finds widgets by their
/// accessible label the way a screen reader would, and clicks or types into them.
#[cfg(test)]
mod tests {
    use super::*;
    use egui::accesskit::{Role, Toggled};
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;

    fn harness(root: &std::path::Path) -> Harness<'static, Editor> {
        Harness::builder()
            .with_size(vec2(1280.0, 720.0))
            .build_ui_state(show, crate::shortcuts::tests::editor(root))
    }

    /// A brush button's label is its name followed by its shortcut, such as "Wall W".
    fn brush<'t>(harness: &'t Harness<'static, Editor>, name: &str) -> egui_kittest::Node<'t> {
        let name = name.to_owned();
        harness.get_by(move |node| {
            node.role() == Role::Button
                && node.label().is_some_and(|label| {
                    label == name
                        || label
                            .strip_prefix(&name)
                            .is_some_and(|hint| hint.starts_with(' '))
                })
        })
    }

    #[test]
    fn view_toggles_elevation_colors_without_editing_the_map() {
        let root = tempfile::tempdir().unwrap();
        let mut harness = harness(root.path());
        harness.run();
        assert!(!harness.state().canvas.color_elevations);
        harness.get_by_label("View").click();
        harness.run();
        harness.get_by_label("Color by elevation").click();
        harness.run();
        let editor = harness.state();
        assert!(editor.canvas.color_elevations);
        assert!(editor.canvas.show_grid && editor.canvas.show_generated);
        assert!(!editor.session.unsaved() && !editor.session.can_undo());
    }

    #[test]
    fn clicking_a_brush_selects_its_tool() {
        let root = tempfile::tempdir().unwrap();
        let mut harness = harness(root.path());
        harness.run();
        assert_eq!(harness.state().session.tool, Tool::Floor);

        let selected = |harness: &Harness<'static, Editor>, name| {
            brush(harness, name).accesskit_node().toggled() == Some(Toggled::True)
        };
        assert!(selected(&harness, "Floor"));

        brush(&harness, "Wall").click();
        harness.run();
        assert_eq!(harness.state().session.tool, Tool::Wall);
        assert!(selected(&harness, "Wall") && !selected(&harness, "Floor"));

        brush(&harness, "Fill").click();
        harness.run();
        assert_eq!(harness.state().session.tool, Tool::Fill);
        assert!(selected(&harness, "Fill") && !selected(&harness, "Wall"));
    }

    #[test]
    fn inspector_keeps_counts_visible_and_shows_long_names_on_hover() {
        const NAME: &str = "Main hall: the lanterns of the western atrium and northern bell tower, lower crypt and the cloister beyond";
        for scale in [1.0, 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut editor = crate::shortcuts::tests::editor(root.path());
            let selected = editor.selected;
            editor.session.begin_stroke((0.5, 0.5));
            editor.session.extend_stroke((15.5, 0.5));
            assert!(editor.session.finish_stroke().unwrap());
            let other = editor.session.add_map("Courtyard").unwrap();
            editor.session.open_map(other);
            let size = vec2(1366., 768.) / scale;
            let mut harness = Harness::builder()
                .with_size(size)
                .with_pixels_per_point(scale)
                .build_ui_state(show, editor);
            harness.run();
            let short = harness.get_by_label("Map 1").rect();
            assert!(harness.state_mut().session.rename_map(selected, NAME));
            harness.run();

            let name = harness.get_by_label(NAME);
            assert_eq!(name.rect().left_top(), short.left_top());
            assert_eq!(name.rect().height(), short.height());
            for (key, value) in [("Map", "1"), ("Tile Spaces", "16"), ("Boundaries", "0")] {
                let key = harness.get_by_label(key).rect();
                let value = harness.get_by_role_and_label(Role::Label, value).rect();
                assert!(key.right() < value.left() && value.right() <= size.x);
                assert!(key.y_range().contains(value.center().y));
            }

            name.hover();
            harness.run_steps(6);
            let mut names = harness
                .output()
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == NAME => {
                        assert!(s.clip_rect.contains_rect(t.visual_bounding_rect()));
                        Some(&t.galley)
                    }
                    _ => None,
                });
            let line = names.next().unwrap();
            assert_eq!(line.rows.len(), 1);
            assert!(line.rows[0].text().ends_with('…'));
            let tooltip = names.next().expect("full name on hover");
            assert!(!tooltip.elided && tooltip.rows.len() > 1);
        }
    }

    #[test]
    fn a_new_map_starts_renaming_and_enter_keeps_the_typed_name() {
        let root = tempfile::tempdir().unwrap();
        let mut harness = harness(root.path());
        harness.run();
        let before = harness.state().session.project().maps().len();

        harness.get_by_role_and_label(Role::Button, "+").click();
        harness.run();
        let editor = harness.state();
        assert_eq!(editor.session.project().maps().len(), before + 1);
        let added = editor
            .renaming
            .as_ref()
            .expect("the new map is being renamed")
            .id;
        assert_eq!(editor.session.map_id(), added);

        // The field starts with "New map" selected, so typing replaces it.
        harness.get_by_role(Role::TextInput).type_text("Cellars");
        harness.key_press(Key::Enter);
        harness.run();
        let editor = harness.state();
        assert!(editor.renaming.is_none());
        assert_eq!(editor.session.project().maps()[&added].name, "Cellars");
    }

    #[test]
    fn map_tabs_restore_the_view_elevation_and_inspected_row_without_editing() {
        use crate::canvas::View;

        let root = tempfile::tempdir().unwrap();
        let mut harness = harness(root.path());
        let editor = harness.state_mut();
        let first = editor.session.map_id();
        let quay = editor.session.add_map("Quay").unwrap();
        let keep = editor.session.add_map("Keep").unwrap();
        editor.session.begin_stroke((0.5, 0.5));
        assert!(editor.session.finish_stroke().unwrap());
        editor.session.save().unwrap();
        let view = View::new(vec2(5.0, 6.0), 24.);
        editor.canvas.set_view(view);
        editor.session.elevation = Elevation(3);
        harness.run();
        let single = harness.state().canvas.drawn.unwrap().0;

        harness
            .get_by_role_and_label(Role::Button, "2  Quay")
            .focus();
        harness.run();
        harness.key_press(Key::Enter);
        harness.run();
        let editor = harness.state_mut();
        assert_eq!(editor.session.map_id(), quay);
        assert_eq!(editor.session.elevation, Elevation(0));
        assert!(!editor.session.can_undo());
        assert!(editor.session.compiled().floors().is_empty());
        let other = View::new(vec2(-10., 30.), 55.);
        editor.canvas.set_view(other);
        editor.session.elevation = Elevation(-4);
        harness
            .get_by_role_and_label(Role::Button, "3  Keep")
            .click();
        harness.run();
        assert_eq!(harness.state().selected, keep);
        assert_eq!(harness.state().session.map_id(), quay);

        harness.state_mut().session.begin_stroke((1.5, 1.5));
        harness
            .get_by_role_and_label(Role::Button, "1 · Map 1")
            .click();
        harness.run();
        let editor = harness.state();
        assert_eq!((editor.session.map_id(), editor.selected), (first, first));
        assert_eq!(editor.session.elevation, Elevation(3));
        let (rect, restored) = editor.canvas.drawn.unwrap();
        assert!(rect.top() > single.top());
        assert_eq!((restored.center, restored.zoom), (view.center, view.zoom));
        assert!(editor.session.stroke().is_none());
        assert!(editor.session.can_undo());
        assert_eq!(editor.session.revision(), 1);
        assert_eq!(editor.session.compiled().floors().len(), 1);

        harness
            .get_by_role_and_label(Role::Button, "2 · Quay")
            .click();
        harness.run();
        let editor = harness.state();
        assert_eq!((editor.session.map_id(), editor.selected), (quay, keep));
        assert_eq!(editor.session.elevation, Elevation(-4));
        let (_, restored) = editor.canvas.drawn.unwrap();
        assert_eq!((restored.center, restored.zoom), (other.center, other.zoom));
        harness.get_by_role_and_label(Role::Button, "×").click();
        harness.run();
        let editor = harness.state();
        assert_eq!(editor.canvas.drawn.unwrap().0, single);
        assert_eq!((editor.session.map_id(), editor.selected), (quay, keep));
        assert_eq!(editor.session.project().maps().len(), 3);
        assert!(!editor.session.unsaved());
    }

    #[test]
    fn map_tabs_double_click_keeps_the_outgoing_inspection() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        for name in ["Court", "Walk", "Pier"] {
            editor.session.add_map(name).unwrap();
        }
        let mut harness = Harness::builder()
            .with_size(vec2(1280., 720.))
            .with_step_dt(1. / 30.)
            .with_max_steps(12)
            .build_ui_state(show, editor);
        harness.run();
        let mut check = |label: &str, clicks, active, inspected| {
            let button = harness.get_by_role_and_label(Role::Button, label);
            for _ in 0..clicks {
                button.click();
            }
            harness.run_steps(4);
            assert_eq!(harness.state().session.map_id(), MapId(active), "{label}");
            assert_eq!(harness.state().selected, MapId(inspected), "{label}");
        };
        check("2  Court", 2, 2, 2);
        check("3  Walk", 2, 3, 3);
        check("2 · Court", 1, 2, 2);
        check("1 · Map 1", 1, 1, 1);
        check("4  Pier", 1, 1, 4);
        check("3  Walk", 2, 3, 3);
        check("1 · Map 1", 1, 1, 4);
    }

    fn tab_workspace(root: &std::path::Path, scale: f32) -> Harness<'static, Editor> {
        let mut editor = crate::shortcuts::tests::editor(root);
        editor.session.add_map("Court").unwrap();
        editor.session.add_map("Walk").unwrap();
        editor.session.save().unwrap();
        let mut h = Harness::builder()
            .with_size(vec2(1366., 768.) / scale)
            .with_pixels_per_point(scale)
            .with_step_dt(1. / 60.)
            .with_max_steps(64)
            .build_ui_state(
                |ui, editor| {
                    crate::shortcuts::route(ui.ctx(), editor);
                    show(ui, editor);
                },
                editor,
            );
        h.run();
        h
    }

    #[test]
    fn map_tabs_open_only_on_a_pair_of_clicks_on_the_same_row() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = tab_workspace(root.path(), scale);
            let court = h.get_by_label("2  Court").rect().center_bottom() - vec2(0., 0.5);
            let walk = h.get_by_label("3  Walk").rect().center_top() + vec2(0., 0.5);
            assert!(court.distance(walk) < 6.);
            for (pos, count, open, selected) in [
                (court, 1, 1, 2),
                (walk, 1, 1, 3),
                (court, 1, 1, 2),
                (court, 1, 2, 2),
                (walk, 2, 3, 3),
            ] {
                h.hover_at(pos);
                h.step();
                for _ in 0..count {
                    for pressed in [true, false] {
                        h.input_mut().events.push(egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        });
                    }
                }
                h.run_steps(3);
                assert_eq!(h.state().session.map_id(), MapId(open));
                assert_eq!(h.state().selected, MapId(selected));
            }
            h.get_by_label("1 · Map 1").click();
            h.run();
            assert_eq!(h.state().selected, MapId(3));
            h.get_by_label("2 · Court").click();
            h.run();
            assert_eq!(h.state().selected, MapId(2));
        }
    }

    #[test]
    fn map_tabs_and_rows_release_keyboard_focus_for_save_and_undo() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = tab_workspace(root.path(), scale);
            for (label, id) in [("2  Court", 2), ("1 · Map 1", 1), ("1 · Map 1", 1)] {
                for _ in 0..80 {
                    if h.get_by_label(label).is_focused() {
                        break;
                    }
                    h.key_press(Key::Tab);
                    h.run();
                }
                assert!(h.get_by_label(label).is_focused());
                h.key_press(Key::Enter);
                h.run();
                let session = &mut h.state_mut().session;
                assert_eq!(session.map_id(), MapId(id));
                session.begin_stroke((0.5, 0.5));
                assert!(session.finish_stroke().unwrap());
                assert!(session.unsaved());
                let ctrl = egui::Modifiers::COMMAND | egui::Modifiers::CTRL;
                h.key_press_modifiers(ctrl, Key::S);
                h.run();
                assert!(!h.state().session.unsaved(), "{label}");
                h.key_press_modifiers(ctrl, Key::Z);
                h.run();
                assert!(h.state().session.can_redo(), "{label}");
                assert_eq!(h.state().session.revision(), 0);
            }
        }
    }

    #[test]
    fn map_tabs_reveal_the_active_map_and_reset_with_the_project() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        for _ in 2..=8 {
            editor.session.add_map("Hall").unwrap();
        }
        let mut harness = Harness::builder()
            .with_size(vec2(1366., 768.) / 1.5)
            .with_pixels_per_point(1.5)
            .with_step_dt(1. / 30.)
            .with_max_steps(32)
            .build_ui_state(show, editor);
        harness.run();
        let single = harness.state().canvas.drawn.unwrap().0;
        let row = harness.get_by_role_and_label(Role::Button, "2  Hall");
        row.click();
        row.click();
        harness.run();
        assert_eq!(harness.state().session.map_id(), MapId(2));
        for id in 3..=8 {
            let row = format!("{id}  Hall");
            harness.get_by_role_and_label(Role::Button, &row).focus();
            harness.run();
            harness.key_press(Key::Enter);
            harness.run();
        }
        let canvas = harness.state().canvas.drawn.unwrap().0;
        let active = "8 · Hall";
        harness.get_by_role_and_label(Role::Button, active).hover();
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0., 500.),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run();
        assert!(harness
            .query_by_role_and_label(Role::Button, active)
            .is_none_or(|tab| tab.rect().left() >= canvas.right()));
        harness
            .get_by_role_and_label(Role::Button, "8  Hall")
            .focus();
        harness.run();
        harness.key_press(Key::Enter);
        harness.run();
        let revealed = harness.get_by_role_and_label(Role::Button, active).rect();
        assert!(canvas.left() <= revealed.left() && revealed.right() <= canvas.right());

        let name = "Lantern hall ".repeat(12);
        assert!(harness.state_mut().session.rename_map(MapId(8), &name));
        harness.run();
        let title = format!("8 · {}", name.trim());
        let tab = harness.get_by_role_and_label(Role::Button, &title);
        assert_eq!(tab.accesskit_node().toggled(), Some(Toggled::True));
        let canvas = harness.state().canvas.drawn.unwrap().0;
        assert!(canvas.left() <= tab.rect().left() && tab.rect().right() <= canvas.right());
        assert!(tab.rect().bottom() <= harness.get_by_label("Map View").rect().top());
        assert!(canvas.height() >= crate::palette::SIZE.y);
        let printed = harness
            .output()
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(t) if t.galley.text() == title => {
                    assert!(shape.clip_rect.contains_rect(t.visual_bounding_rect()));
                    Some(t.galley.rows[0].text())
                }
                _ => None,
            })
            .expect("active tab label");
        assert!(
            printed.starts_with("8 · Lantern") && printed.ends_with('…'),
            "{printed}"
        );

        let fresh = Session::create(&root.path().join("fresh")).unwrap();
        harness.state_mut().replace_session(fresh);
        harness.run();
        assert!(harness
            .query_by_role_and_label(Role::Button, &title)
            .is_none());
        assert_eq!(harness.state().canvas.drawn.unwrap().0, single);
        assert_eq!(harness.state().selected, MapId(1));
    }

    /// Opens the context menu of the map row whose label starts with the map's id.
    fn open_row_menu(harness: &mut Harness<'static, Editor>, id: u64) {
        let row = format!("{id}  ");
        harness
            .get_by(move |node| {
                node.role() == Role::Button && node.label().is_some_and(|l| l.starts_with(&row))
            })
            .click_secondary();
        harness.run();
    }

    #[test]
    fn the_last_map_cannot_be_deleted_from_its_menu() {
        let root = tempfile::tempdir().unwrap();
        let mut harness = harness(root.path());
        harness.run();
        let editor = harness.state();
        assert_eq!(editor.session.project().maps().len(), 1);
        let id = editor.session.map_id().0;

        open_row_menu(&mut harness, id);
        let delete = harness.get_by_role_and_label(Role::Button, "Delete\u{2026}");
        assert!(delete.accesskit_node().is_disabled());
        assert!(!harness
            .get_by_role_and_label(Role::Button, "Rename")
            .accesskit_node()
            .is_disabled());
    }

    #[test]
    fn delete_is_enabled_when_another_map_remains() {
        let root = tempfile::tempdir().unwrap();
        let mut harness = harness(root.path());
        let (first, _) = add_second_map(&mut harness);

        open_row_menu(&mut harness, first.0);
        let delete = harness.get_by_role_and_label(Role::Button, "Delete\u{2026}");
        assert!(!delete.accesskit_node().is_disabled());
        delete.click();
        harness.run();
        assert!(matches!(
            harness.state().dialog,
            Some(crate::dialogs::Dialog::Delete(id)) if id == first
        ));
    }

    #[test]
    fn the_open_map_can_be_deleted_when_another_remains() {
        let root = tempfile::tempdir().unwrap();
        let mut harness = harness(root.path());
        let (_, open) = add_second_map(&mut harness);

        open_row_menu(&mut harness, open.0);
        let delete = harness.get_by_role_and_label(Role::Button, "Delete\u{2026}");
        assert!(!delete.accesskit_node().is_disabled());
        delete.click();
        harness.run();
        assert!(matches!(
            harness.state().dialog,
            Some(crate::dialogs::Dialog::Delete(id)) if id == open
        ));
    }

    /// Adds a second map with the + button and returns the first map and the open one.
    fn add_second_map(harness: &mut Harness<'static, Editor>) -> (MapId, MapId) {
        harness.run();
        let first = harness.state().session.map_id();
        harness.get_by_role_and_label(Role::Button, "+").click();
        harness.run();
        harness.key_press(Key::Enter);
        harness.run();
        assert_eq!(harness.state().session.project().maps().len(), 2);
        let open = harness.state().session.map_id();
        assert_ne!(open, first, "adding a map should open it");
        (first, open)
    }

    #[test]
    fn long_map_names_leave_status_and_warnings_visible() {
        let name = "Gallery".repeat(40);
        let message = format!(
            "Could not save, so nothing changed: {}",
            "folder/".repeat(40)
        );
        let warning = "Elevation -32768 is outside -12 to 12, so it can't be edited";
        for (width, scale) in [(800.0, 1.0), (1200.0, 1.5), (1280.0, 1.5), (1366.0, 1.0)] {
            let root = tempfile::tempdir().unwrap();
            let mut editor = crate::shortcuts::tests::editor(root.path());
            let id = editor.session.map_id();
            assert!(editor.session.rename_map(id, &name));
            editor.session.elevation = Elevation(i16::MIN);
            editor.message = Some(message.clone());
            let mut h = Harness::builder()
                .with_size(vec2(width / scale, 450.0))
                .with_pixels_per_point(scale)
                .build_ui_state(show, editor);
            h.run();

            let visible = |h: &Harness<'_, Editor>, label: &str| {
                let rect = h.get_by_label(label).rect();
                assert!(rect.right() <= width / scale, "{label}: {rect:?}");
                for shape in &h.output().shapes {
                    let egui::Shape::Text(text) = &shape.shape else {
                        continue;
                    };
                    if text.galley.text() == label {
                        assert!(shape.clip_rect.contains_rect(rect), "{label}: {rect:?}");
                        let row = text.galley.rows[0].text();
                        let font = &text.galley.job.sections[0].format.font_id;
                        assert!(
                            h.ctx.fonts_mut(|fonts| fonts.has_glyphs(font, &row)),
                            "Missing glyph in {row:?} for {font:?}"
                        );
                        return row;
                    }
                }
                panic!("Status label not painted: {label}");
            };
            assert_eq!(visible(&h, "• Unsaved"), "• Unsaved");
            assert_eq!(visible(&h, warning), warning);
            assert!(visible(&h, &message).starts_with("Could not save"));
            assert!(visible(&h, &format!("Map {}: {name}", id.0)).starts_with("Map 1: Gal"));

            h.get_by_label(&message).hover();
            h.run_steps(4);
            assert!(h.output().shapes.iter().any(|shape| matches!(
                &shape.shape,
                egui::Shape::Text(text)
                    if text.galley.text() == message
                        && !text.galley.elided
                        && shape.clip_rect.contains_rect(text.visual_bounding_rect())
            )));

            h.state_mut().session.save().unwrap();
            h.state_mut().session.elevation = Elevation(0);
            h.state_mut().message = None;
            h.run();
            assert_eq!(visible(&h, "Saved"), "Saved");
            let playable = "Not playable: no start floor";
            assert_eq!(visible(&h, playable), playable);
        }
    }
}
