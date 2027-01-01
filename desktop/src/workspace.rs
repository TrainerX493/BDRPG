//! The Grimrock 2-style workspace: Project and Brushes on the left, the Map View in the centre,
//! and Preview, Inspector and Diagnostics on the right.
mod brush_controls;
#[cfg(test)]
mod clear_checks;
mod compare;
mod diagnostics;
pub(crate) mod elevation;
mod inventory;
mod tabs;

pub use brush_controls::OptionsBar;

use crate::canvas::{MapInteraction, MapMode, MapViewControls, ZoomStep};
use crate::dialogs::Dialog;
use crate::elevation::{display_elevation, editable_display_range};
use crate::shortcuts::Action;
use crate::{Editor, Rename};
use bdrpg::navigation::FollowError;
use bdrpg::project::MapId;
use bdrpg::spatial::Elevation;
use bevy_egui::egui::{
    self, text::CCursorRange, vec2, Align, Button, Color32, Key, Layout, RichText, TextEdit,
};
pub(super) use diagnostics::Diagnostics;
pub(crate) use diagnostics::Reachability;
use editor_model::{BrushShape, BrushSize, FillMode, Tool};
pub(crate) use elevation::{
    claim_elevation_click_text, click_text_start, escape_press, keyboard_edit,
    single_primary_gesture, tab_press,
};
pub(super) use inventory::Inventory;
pub(crate) use inventory::{find_id, guarded_click, primary_events_inside};
pub(super) use tabs::MapTabs;

const HEADER: Color32 = Color32::from_rgb(36, 39, 46);
/// 5.2:1 on the selection colour.
const OPEN_MAP: Color32 = Color32::from_rgb(255, 210, 140);
const COLLAPSED: f32 = 22.0;

// A new brush with options of its own needs a row in brush_controls::PARTS.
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
    // The editor's Clear leaves an authored gap; model unassignment is separate.
    (
        Tool::Opening,
        Key::C,
        "Clear",
        "Leave an opening on a cell side, even where an automatic wall would appear",
    ),
    (
        Tool::Fill,
        Key::B,
        "Fill",
        "Click empty space to add floors, or a floor to erase",
    ),
    (
        Tool::Select,
        Key::M,
        "Select",
        "Drag a rectangle to select floors and sides to copy, cut or delete",
    ),
];

pub fn show(root: &mut egui::Ui, editor: &mut Editor) {
    editor.sync_tabs();
    let ctx = root.ctx();
    let routes_menu_was_open = crate::preview::Playback::routes_menu_open(ctx);
    if editor.dialog.is_some() || editor.renaming.is_some() || !root.is_enabled() {
        crate::preview::Playback::close_routes_menu(ctx);
    }
    editor.reachability.refresh(ctx, &editor.session);
    inventory::bind_connection_input(ctx, editor);
    let move_allowed = root.is_enabled()
        && inventory::allowed(ctx, editor)
        && !ctx.text_edit_focused()
        && !editor
            .number_fields
            .iter()
            .copied()
            .chain([find_id()])
            .any(|id| ctx.memory(|m| m.has_focus(id) || m.had_focus_last_frame(id)))
        && !egui::Popup::is_any_open(ctx);
    editor.canvas.preclaim_move(ctx, move_allowed);
    editor.canvas.settle_cancelled_primary(ctx);
    // Every number field drawn below adds itself again.
    editor.number_fields.clear();
    // Before any panel draws, so no control or legend shows a deleted reference.
    let (project, active) = (editor.session.project(), editor.session.map_id());
    if let Some(lost) = editor.canvas.comparisons.prune(project, active) {
        editor.message = Some(format!(
            "Stopped comparing with map {}, which was deleted",
            lost.0
        ));
    }
    if !editor.left_open {
        editor.tabs.list_clicks = MapListClicks::default();
    }
    // A fresh map-right press is recognized before layout. Draw other panels
    // normally but disable their actions for this claimed pass (including
    // controls that use egui's aggregate click/focus flags). The central map
    // itself stays enabled to finish the captured gesture.
    let marking = editor.canvas.right_claimed(root.ctx().cumulative_pass_nr());
    // A proven Geometry middle press owns its previous visible image before
    // egui panels can act on a false final-position divider drag.
    let geometry_visible = editor.play.geometry_direction().is_some()
        && editor.right_open
        && editor.tour.is_none()
        && editor.dialog.is_none()
        && editor.was_focused
        && root.is_enabled()
        && !marking
        && !editor.canvas.palette_owns_input();
    let geometry_allowed = geometry_visible && blocker_input_allowed(root.ctx(), editor);
    editor.play.begin_geometry_workspace(
        root.ctx(),
        &editor.session,
        geometry_visible,
        geometry_allowed,
    );
    // A foreground menu would receive the palette's outside click before the canvas.
    if editor.canvas.palette_owns_input() || marking {
        egui::Popup::close_all(root.ctx());
    }
    let look_menu = egui::Panel::top("menu")
        .show(root, |ui| {
            if marking {
                ui.disable();
            }
            menu_bar(ui, editor)
        })
        .inner;
    let pasting_at_status = editor.canvas.selecting.pasting();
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
            if marking {
                ui.disable();
            }
            if expanded {
                left_column(ui, editor, &mut toggle)
            } else {
                toggle = collapsed_strip(ui, "\u{25b6}", "Show Project and Brushes");
            }
        },
    );
    editor.left_open = open != toggle;

    let remaining = root.available_width();
    // Keep the two resize handles apart even when the Map View is narrowed.
    let handles = 2.0 * root.style().interaction.resize_grab_radius_side;
    let right_max = (0.6 * root.ctx().viewport_rect().width()).min((remaining - handles).max(0.0));
    let right_min = 170.0_f32.min(right_max);
    // Without a tour, the column takes PREVIEW_CELLS of the cells the Map View would
    // otherwise open with, so a cell keeps the size it had beside a 230 pt column.
    let default_width: f32 = if editor.tour.is_some() {
        410.0
    } else {
        use crate::canvas::{OPEN_CELLS, PREVIEW_CELLS};
        230.0 + PREVIEW_CELLS * ((remaining - 230.0) / (OPEN_CELLS + PREVIEW_CELLS)).max(0.0)
    };
    let right_default =
        default_width.min((remaining - crate::palette::SIZE.x - 4.0).max(right_min));
    let mut open = editor.right_open;
    let mut toggle = false;
    // Whether a menu that stays open over the map or the picture was open in this pass.
    let mut menu = look_menu || routes_menu_was_open;
    let tile_edit = egui::Panel::show_switched(
        root,
        &mut open,
        egui::Panel::right("right_collapsed")
            .resizable(true)
            .exact_size(COLLAPSED),
        egui::Panel::right("right")
            .resizable(true)
            .default_size(right_default)
            .size_range(right_min..=right_max),
        |ui, expanded| {
            if marking {
                ui.disable();
            }
            if expanded {
                right_column(ui, editor, &mut toggle, &mut menu)
            } else {
                toggle = collapsed_strip(ui, "\u{25c0}", "Show Preview, Inspector and Diagnostics");
                None
            }
        },
    )
    .inner;
    editor.right_open = open != toggle;
    if !editor.right_open {
        editor.play.release_geometry_drag(root.ctx());
        editor.play.pause();
    }

    egui::CentralPanel::no_frame().show(root, |ui| {
        let before = editor.session.elevation;
        let (controls, layers_menu) = egui::Panel::top("tool_options")
            .show(ui, |ui| {
                // The elevation field must still run its shared focus/draft
                // lifecycle. tool_options guards its non-field commands.
                tabs::show(ui, editor);
                let controls = tool_options(ui, editor, move_allowed);
                let layers_menu = compare::bar(ui, editor, controls.elevation);
                (controls, layers_menu)
            })
            .inner;
        // The Inspector is drawn earlier, but these two edits depend on the
        // elevation input in this pass. Recheck their owning IDs and permissions.
        if let Some(edit) = tile_edit {
            edit.apply(ui.ctx(), editor);
        }
        egui::CentralPanel::no_frame().show(ui, |ui| {
            if menu || layers_menu {
                // The menu lies over the map, so the click that closes it doesn't edit. Set only now,
                // because the tabs, Inspector and Diagnostics still take that click.
                editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
            }
            if before != editor.session.elevation && editor.canvas.has_map_press(ui.ctx()) {
                editor
                    .canvas
                    .keep_initial_view(ui.available_rect_before_wrap());
            }
            let interaction = editor.canvas.show(
                ui,
                &mut editor.session,
                &mut editor.message,
                &editor.keymap,
                editor.inventory.is_some(),
                controls,
            );
            if let Some(tour) = &editor.tour {
                tour.marker(ui, &editor.canvas, editor.session.compiled());
            } else if editor.right_open {
                editor.play.marker(ui, &editor.canvas, &editor.session);
            }
            match interaction {
                MapInteraction::None => {}
                MapInteraction::Marker => editor.right_open = true,
                MapInteraction::RightSelection => {
                    // Reuse the Outliner/Inspector selection without changing the
                    // active brush or entering persistent Inspect mode. Empty
                    // map space clears an existing selection, not the brush.
                    if editor.canvas.inspection.current(&editor.session).is_some() {
                        editor.inventory.get_or_insert_default();
                        editor.right_open = true;
                    }
                }
            }
        });
    });
    // The status bar was drawn before the controls and held-right timer.
    // Refresh it when those controls start or stop placement, even if the
    // editor receives no further input (for example, on a long right hold).
    if editor.canvas.selecting.pasting() != pasting_at_status {
        root.ctx().request_repaint();
    }
    elevation::restore_opening_click_focus_policy(root.ctx());
    // Tab switches and canvas edits happen after the dock.
    editor.reachability.refresh(root.ctx(), &editor.session);
    if editor.play.sync(&editor.session) {
        root.ctx().request_repaint();
    }
    if !editor.right_open
        || !editor.play.active()
        || editor.tour.is_some()
        || editor.dialog.is_some()
        || editor.renaming.is_some()
        || !root.is_enabled()
    {
        crate::preview::Playback::close_routes_menu(root.ctx());
    }
    editor
        .play
        .finish_geometry_workspace(root.ctx(), editor.right_open && editor.tour.is_none());
    // Put the outside-click target above the workspace, below the foreground palette.
    if editor.canvas.palette_owns_input() {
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
    header_row(
        ui,
        |ui| {
            ui.strong(title);
        },
        right,
    );
}

fn header_row(
    ui: &mut egui::Ui,
    title: impl FnOnce(&mut egui::Ui),
    right: impl FnOnce(&mut egui::Ui),
) {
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
                title(ui);
                ui.with_layout(Layout::right_to_left(Align::Center), right);
            });
        });
}

/// Returns whether the free-look submenu was open in this pass.
fn menu_bar(ui: &mut egui::Ui, editor: &mut Editor) -> bool {
    let mut look_menu = false;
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
            let selected = editor
                .canvas
                .selecting
                .selection(editor.session.map_id())
                .is_some();
            let copied = editor.session.clipboard().is_some();
            menu_action(ui, editor, Action::Copy, "Copy", selected);
            menu_action(ui, editor, Action::Cut, "Cut", selected);
            menu_action(ui, editor, Action::Paste, "Paste", copied);
            menu_action(ui, editor, Action::Delete, "Delete Select area", selected);
            menu_action(ui, editor, Action::ClearSelection, "Clear Select area", selected);
            ui.separator();
            menu_action(ui, editor, Action::Rotate, "Turn copy right", copied);
            menu_action(ui, editor, Action::Mirror, "Mirror copy", copied);
            ui.separator();
            if inventory::clicked(&ui.button("Shortcuts…")) {
                editor.session.cancel_stroke();
                editor.ask(Dialog::Shortcuts(editor.keymap.edit()));
                ui.close();
            }
        });
        ui.menu_button("View", |ui| {
            if inventory::clicked(&ui.button("Frame map")) {
                editor.session.cancel_stroke();
                editor.canvas.frame_map();
                ui.close();
            }
            let selected = editor
                .canvas
                .selecting
                .selection(editor.session.map_id())
                .is_some();
            if inventory::clicked(&ui.add_enabled(selected, Button::new("Frame Select area"))) {
                editor.session.cancel_stroke();
                crate::selection::frame(editor);
                ui.close();
            }
            ui.separator();
            ui.checkbox(&mut editor.canvas.show_grid, "Grid")
                .on_hover_text("The grid hides at overview zoom");
            ui.checkbox(&mut editor.canvas.color_elevations, "Color by elevation")
                .on_hover_text("Show floors at every height. The active band stays brighter. This doesn’t change what your brush edits.");
            ui.separator();
            compare::view_menu(ui, editor);
            ui.separator();
            ui.checkbox(&mut editor.left_open, "Project and Brushes");
            ui.checkbox(&mut editor.right_open, "Preview, Inspector and Diagnostics");
            ui.separator();
            editor.play.speed_menu(ui, &editor.keymap);
            let fields = &mut editor.number_fields;
            look_menu = editor.play.look_menu(ui, &editor.keymap, fields);
        });
    });
    // Once a drag or typing ends, also when that closed the menu, whose limits are the only
    // number fields drawn so far.
    let editing = ui.input(|i| i.pointer.any_down())
        || (editor.number_fields.iter()).any(|&id| ui.memory(|memory| memory.has_focus(id)));
    if !editing {
        if let Some(message) = editor.play.save_look(editor.session.directory()) {
            editor.message = Some(message);
        }
    }
    look_menu
}

fn menu_action(ui: &mut egui::Ui, editor: &mut Editor, action: Action, label: &str, enabled: bool) {
    let mut hint = editor.keymap.hint(action);
    if action == Action::Redo {
        hint += " / ";
        hint += &editor.keymap.hint(Action::AlternateRedo);
    }
    if inventory::clicked(&ui.add_enabled(enabled, Button::new(label).right_text(hint))) {
        if action == Action::Paste {
            editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
        }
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
    brushes_panel(ui, editor)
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
            editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
            editor
                .canvas
                .change_mode(&mut editor.session, MapMode::Pencil);
        }
        let outliner = ui
            .add_enabled(
                editor.renaming.is_none(),
                Button::selectable(editor.inventory.is_some(), "Outliner"),
            )
            .on_disabled_hover_text("Finish renaming the map first")
            .on_hover_text("Inspect the open map. Choose a brush to paint again.");
        if inventory::clicked(&outliner) && inventory::allowed(ui.ctx(), editor) {
            editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
            editor
                .canvas
                .change_mode(&mut editor.session, MapMode::Pointer);
            editor.canvas.inspection.reveal = true;
            editor.inventory.get_or_insert_default();
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let add = ui
                .add_enabled(editor.inventory.is_none(), Button::new("+").small())
                .on_hover_text("Add map")
                .on_disabled_hover_text("Switch to Map List to add a map");
            if inventory::clicked(&add) {
                add_map_from_header(ui.ctx(), editor);
            }
        });
    });
    if editor.inventory.is_some() {
        editor.tabs.list_clicks = MapListClicks::default();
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

/// Once a Map List command owns the input, an unfinished paint stroke must not
/// commit behind it, and the same pass must not start another gesture.
fn claim_map_list_action(ctx: &egui::Context, editor: &mut Editor) {
    editor.canvas.blocked_map_press_pass = Some(ctx.cumulative_pass_nr());
    editor.session.cancel_stroke();
}

fn add_map_from_header(ctx: &egui::Context, editor: &mut Editor) {
    // Unlike the row menu, + deliberately keeps the name being typed (#152).
    // It is drawn before the field can process the click's loss of focus.
    if editor.inventory.is_some() || !inventory::can_track_press(ctx, editor) {
        return;
    }
    claim_map_list_action(ctx, editor);
    add_map(editor);
}

fn add_map(editor: &mut Editor) {
    finish_rename(editor);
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

struct RowPoint {
    id: MapId,
    pos: egui::Pos2,
    time: f64,
}

#[derive(Default)]
struct MapListClicks {
    held: Option<RowPoint>,
    last: Option<(RowPoint, MapId)>,
}

enum ListAction {
    Inspect(MapId),
    Open(MapId, MapId),
}

impl MapListClicks {
    // Keep egui's hit-tested row, but pair its own presses and releases.
    fn update(
        &mut self,
        input: &egui::InputState,
        options: egui::InputOptions,
        row: Option<(MapId, &egui::Response)>,
        mut inspected: MapId,
    ) -> Option<ListAction> {
        use egui::{Event, PointerButton::Primary};

        if !input.focused
            || input.key_pressed(Key::Escape)
            || input.events.contains(&Event::WindowFocused(false))
        {
            *self = Self::default();
            return None;
        }

        let range = options.max_click_dist * options.max_click_dist;
        let mut action = None;
        for event in &input.events {
            let (pos, pressed) = match *event {
                Event::PointerButton {
                    pos,
                    button: Primary,
                    pressed,
                    ..
                } => (pos, pressed),
                Event::PointerMoved(pos)
                    if self
                        .held
                        .as_ref()
                        .is_some_and(|p| p.pos.distance_sq(pos) > range) =>
                {
                    *self = Self::default();
                    continue;
                }
                Event::PointerGone if self.held.is_some() => {
                    *self = Self::default();
                    continue;
                }
                Event::PointerButton { .. } => {
                    *self = Self::default();
                    continue;
                }
                _ => continue,
            };
            let point = row
                .filter(|(_, r)| r.interact_rect.contains(pos))
                .map(|(id, _)| RowPoint {
                    id,
                    pos,
                    time: input.time,
                });
            if pressed {
                if self.held.is_some()
                    || self.last.as_ref().is_some_and(|(last, _)| {
                        Some(last.id) != point.as_ref().map(|here| here.id)
                    })
                {
                    self.last = None;
                }
                self.held = point;
                continue;
            }
            let previous = self.last.take();
            let (Some(press), Some(release)) = (self.held.take(), point) else {
                continue;
            };
            if press.id != release.id
                || !(0.0..=options.max_click_duration).contains(&(release.time - press.time))
                || press.pos.distance_sq(pos) > range
            {
                continue;
            }
            if let Some((_, before)) = previous.filter(|(last, _)| {
                last.id == release.id
                    && (0.0..options.max_double_click_delay).contains(&(release.time - last.time))
                    && last.pos.distance_sq(pos) < range
            }) {
                return Some(ListAction::Open(release.id, before));
            }
            let id = release.id;
            self.last = Some((release, inspected));
            inspected = id;
            action = Some(ListAction::Inspect(id));
        }
        action
    }
}

#[derive(Clone, Copy, Debug)]
enum MapMenuAction {
    Open(MapId),
    Compare(MapId),
    StopComparing(MapId),
    Rename(MapId),
    Delete(MapId),
    Add,
}

impl MapMenuAction {
    fn apply(self, ctx: &egui::Context, editor: &mut Editor) {
        if editor.inventory.is_some() || !inventory::allowed(ctx, editor) {
            return;
        }

        // Recheck the command against the current map list before ending a stroke.
        let maps = editor.session.project().maps();
        let active = editor.session.map_id();
        let valid = match self {
            Self::Open(id) => id != active && maps.contains_key(&id),
            Self::Compare(id) => {
                id != active && maps.contains_key(&id) && compare::reference(editor) != Some(id)
            }
            Self::StopComparing(id) => {
                maps.contains_key(&id) && compare::reference(editor) == Some(id)
            }
            Self::Rename(id) => maps.contains_key(&id),
            Self::Delete(id) => maps.len() > 1 && maps.contains_key(&id),
            Self::Add => true,
        };
        if !valid {
            return;
        }
        claim_map_list_action(ctx, editor);
        match self {
            Self::Open(id) => editor.open_from_list(id),
            Self::Compare(id) => compare::choose(editor, id),
            Self::StopComparing(_) => compare::stop(editor),
            Self::Rename(id) => {
                editor.renaming = Some(Rename {
                    id,
                    text: editor.session.project().maps()[&id].name.clone(),
                    started: false,
                });
            }
            Self::Delete(id) => editor.ask(Dialog::Delete(id)),
            Self::Add => add_map(editor),
        }
    }
}

fn map_list(ui: &mut egui::Ui, editor: &mut Editor) {
    let ctx = ui.ctx().clone();
    let enabled = ui.is_enabled();
    let can_track = |editor: &Editor| {
        enabled && inventory::can_track_press(&ctx, editor) && !egui::Popup::is_any_open(&ctx)
    };
    let allowed = can_track(editor);
    let naming = editor.renaming.is_some();
    let mut keep_click = true;
    let mut pointer = None;
    let mut keyboard = None;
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
            keep_click = rename_field(ui, editor);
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
        // A delivered accessibility Click names a widget ID, not a row position.
        // Explicit child IDs omit the parent's positional auto salt, unlike push_id.
        // Keep a map's address while other rows disappear or its name changes, but
        // retire every old address when a different Session opens.
        let row_id = egui::Id::new((
            "bdrpg-map-list-row",
            editor.map_list_document_generation,
            id.0,
        ));
        let row = ui
            .scope_builder(egui::UiBuilder::new().id(row_id), |ui| {
                ui.add(
                    Button::selectable(editor.selected == id, label)
                        .min_size(vec2(ui.available_width(), 0.0)),
                )
            })
            .inner
            .on_hover_text(if open {
                "Open in the Map View"
            } else {
                "Double-click or press Enter to open"
            });
        if allowed {
            let clicked = row.clicked_by(egui::PointerButton::Primary);
            if clicked || row.is_pointer_button_down_on() {
                pointer = Some((id, row.clone()));
            } else if !naming && inventory::clicked(&row) {
                let enter = row.has_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                keyboard = Some((id, row.clone(), enter));
            }
        }
        row.context_menu(|ui| {
            if inventory::clicked(&ui.add_enabled(!open, Button::new("Open"))) {
                MapMenuAction::Open(id).apply(ui.ctx(), editor);
            }
            let compared = compare::reference(editor) == Some(id);
            if compared {
                if inventory::clicked(&ui.button("Stop comparing")) {
                    MapMenuAction::StopComparing(id).apply(ui.ctx(), editor);
                }
            } else {
                let item = ui
                    .add_enabled(!open, Button::new("Compare with this map"))
                    .on_hover_text("Show this map read-only under the open map")
                    .on_disabled_hover_text(
                        "This map is open. Open another map to compare with it.",
                    );
                if inventory::clicked(&item) {
                    MapMenuAction::Compare(id).apply(ui.ctx(), editor);
                }
            }
            if inventory::clicked(&ui.button("Rename")) {
                MapMenuAction::Rename(id).apply(ui.ctx(), editor);
            }
            let delete = ui
                .add_enabled(deletable, Button::new("Delete\u{2026}"))
                .on_disabled_hover_text("A project keeps at least one map");
            if inventory::clicked(&delete) {
                MapMenuAction::Delete(id).apply(ui.ctx(), editor);
            }
            ui.separator();
            if inventory::clicked(&ui.button("Add map")) {
                MapMenuAction::Add.apply(ui.ctx(), editor);
            }
        });
    }
    if !allowed || !keep_click || !can_track(editor) {
        editor.tabs.list_clicks = MapListClicks::default();
        return;
    }
    if let Some((id, response, enter)) = keyboard {
        editor.tabs.list_clicks = MapListClicks::default();
        if enter {
            editor.open_from_list(id);
            response.surrender_focus();
        } else {
            editor.selected = id;
        }
        ctx.request_repaint();
        return;
    }
    let options = ui.ctx().options(|options| options.input_options);
    let action = ui.input(|input| {
        editor.tabs.list_clicks.update(
            input,
            options,
            pointer.as_ref().map(|(id, row)| (*id, row)),
            editor.selected,
        )
    });
    // The name field gives up focus on release. Keep only the press until then.
    if editor.renaming.is_some() {
        editor.tabs.list_clicks.last = None;
        return;
    }
    match action {
        Some(ListAction::Inspect(id)) => editor.selected = id,
        Some(ListAction::Open(id, before)) => {
            // The first click was shown immediately; the opening pair must not change the old tab.
            editor.selected = before;
            editor.open_from_list(id);
            if let Some((_, row)) = pointer {
                row.surrender_focus();
            }
        }
        None => return,
    }
    ui.ctx().request_repaint();
}

fn rename_field(ui: &mut egui::Ui, editor: &mut Editor) -> bool {
    let Some(rename) = &mut editor.renaming else {
        return false;
    };
    // Don't shift the following rows' hit-test IDs when the name becomes a button.
    let mut output = TextEdit::singleline(&mut rename.text)
        .id_salt(("map_name", rename.id.0))
        .desired_width(f32::INFINITY)
        .show(ui);
    let response = output.response.response.clone();
    if !rename.started {
        rename.started = true;
        // The widget ID is stable, but text history belongs only to this draft.
        output.state.clear_undoer();
        output
            .state
            .cursor
            .set_char_range(Some(CCursorRange::select_all(&output.galley)));
        output.state.store(ui.ctx(), response.id);
        response.request_focus();
        return false;
    }
    if response.lost_focus() {
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            editor.renaming = None;
            return false;
        }
        return finish_rename(editor);
    }
    true
}

/// Keep the name being typed, as when its field loses focus. Something that replaces
/// the draft, such as adding a map or closing the window, runs before the field can see that.
pub(crate) fn finish_rename(editor: &mut Editor) -> bool {
    let Some(rename) = editor.renaming.take() else {
        return true;
    };
    if !editor.session.rename_map(rename.id, &rename.text) && rename.text.trim().is_empty() {
        editor.message = Some("A map needs a name, so it kept its old one".into());
        return false;
    }
    true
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
                            editor.canvas.mode() == MapMode::Pencil && editor.session.tool == tool,
                            name,
                        )
                        .right_text(editor.keymap.hint(action))
                        .min_size(vec2(ui.available_width(), 0.0)),
                    )
                    .on_hover_text(hint);
                // With the Outliner open, a brush click in the same frame as a row click is
                // dropped, as before. With the Map List, a real brush click after a map click
                // in the same frame still counts, so the brush a user just picked is never
                // lost to that map click (`a_brush_button_cannot_retarget_an_earlier_map_click`).
                // Other guarded buttons drop both clicks: losing a click is the safe failure.
                let picked = if editor.inventory.is_none() {
                    inventory::clicked_last(&brush) && inventory::can_track_press(ui.ctx(), editor)
                } else {
                    inventory::clicked(&brush) && inventory::allowed(ui.ctx(), editor)
                };
                if picked {
                    editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
                    action.run(editor);
                }
            }
        });
}

fn blocker_input_allowed(ctx: &egui::Context, editor: &Editor) -> bool {
    inventory::allowed(ctx, editor)
        && editor.session.stroke().is_none()
        && !editor.canvas.selecting.marquee_active()
        && !editor.canvas.non_pencil_primary_active()
        && !editor.canvas.selecting.pasting()
        && !editor.canvas.selecting.paste_pressed()
        && !editor.canvas.has_map_press(ctx)
        && !ctx.text_edit_focused()
        && !egui::Popup::is_any_open(ctx)
        && ctx.input(|i| i.focused && !i.events.contains(&egui::Event::WindowFocused(false)))
}

fn show_blocker(ctx: &egui::Context, editor: &mut Editor, target: crate::inspect::Target) {
    if !blocker_input_allowed(ctx, editor)
        || editor.play.blocking_target(&editor.session) != Ok(target)
    {
        return;
    }
    let Some(bounds) = target.bounds(editor.session.map().dungeon()) else {
        return;
    };
    // The selection belongs to the active map, but doesn't change the active brush, its
    // elevation, Inspect mode, the rectangular selection, or the walking revision.
    editor.canvas.blocked_map_press_pass = Some(ctx.cumulative_pass_nr());
    editor.inventory.get_or_insert_default();
    editor
        .canvas
        .inspection
        .reveal_target(editor.session.map_id(), target);
    editor.canvas.frame_selection(bounds);
    ctx.request_repaint();
}

fn right_column(
    ui: &mut egui::Ui,
    editor: &mut Editor,
    collapse: &mut bool,
    menu: &mut bool,
) -> Option<inventory::TileEdit> {
    editor.play.sync(&editor.session);
    let live = editor.play.active();
    let geometry_before = editor.play.geometry_direction();
    let geometry = geometry_before.is_some();
    let expanded = live || geometry;
    let reserve = if editor.tour.is_some() || expanded {
        184.0
    } else {
        140.0
    };
    let max = (ui.available_height() - reserve).max(80.0);
    let dock = egui::Panel::top(if live {
        "preview_playing"
    } else if geometry {
        "preview_geometry"
    } else {
        "preview"
    })
    .frame(egui::Frame::new());
    // A capture has no resize input. Don't feed the image's rounded height back into the next frame.
    let dock = if editor.tour.is_some() {
        dock.resizable(false)
            .exact_size((ui.available_width() * 9. / 16. + 58.).min(max))
    } else if expanded {
        // Walking and Geometry each have a separate, resizable image dock starting halfway
        // down the window, leaving the stopped Preview layout as it was.
        let half = ui.ctx().content_rect().height() * 0.5 - ui.cursor().top();
        dock.resizable(true)
            .default_size(half.clamp(150.0_f32.min(max), max))
            .size_range(150.0_f32.min(max)..=max)
    } else {
        dock.resizable(true)
            .default_size(130.0_f32.min(max))
            .size_range(100.0_f32.min(max)..=max)
    };
    dock.show(ui, |ui| {
        if expanded {
            ui.take_available_height();
        }
        let entry_allowed = blocker_input_allowed(ui.ctx(), editor) && !*menu;
        let show_entry = !live && !geometry && editor.tour.is_none();
        let entry_key = (editor.session.map_id().0, editor.session.revision());
        let mut entry = None;
        header_row(
            ui,
            |ui| {
                if editor.tour.is_some() {
                    ui.strong("Preview");
                } else if geometry {
                    ui.strong("Geometry");
                } else {
                    let fields = &mut editor.number_fields;
                    *menu |= editor
                        .play
                        .camera_menu(ui, &editor.session, &editor.keymap, fields);
                }
            },
            |ui| {
                *collapse = ui
                    .small_button("\u{25b6}")
                    .on_hover_text("Hide Preview, Inspector and Diagnostics")
                    .clicked();
                if show_entry {
                    entry = Some(
                        ui.push_id(("geometry_entry", entry_key), |ui| {
                            ui.add_enabled(entry_allowed, egui::Button::new("Geometry").small())
                                .on_hover_text(
                                    "Inspect the current map's geometry without walking.",
                                )
                        })
                        .inner,
                    );
                }
            },
        );
        if let Some(tour) = &mut editor.tour {
            tour.show(ui, editor.session.compiled());
            return;
        }
        let selection = editor.inspected();
        let allow_look = inventory::allowed(ui.ctx(), editor)
            && !*menu // The click that closes it is spent on it.
            && editor.session.stroke().is_none()
            && !egui::Popup::is_any_open(ui.ctx());
        let allow_blocker = allow_look && blocker_input_allowed(ui.ctx(), editor);
        if let Some(response) = &entry {
            editor
                .play
                .enter_geometry(response, allow_blocker && !*collapse && ui.is_enabled());
            if editor.play.geometry_direction().is_some() {
                // The entry release belongs to the old stopped dock. The new panel and its
                // controls appear together on the next pass.
                editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
                return;
            }
        }
        let allow_dock_action = allow_blocker && (!geometry || !*collapse);
        let (target, routes_menu) = editor.play.show(
            ui,
            &editor.session,
            selection,
            &editor.keymap,
            allow_look,
            allow_dock_action,
        );
        *menu |= routes_menu;
        if let Some(target) = target {
            if allow_blocker {
                show_blocker(ui.ctx(), editor, target);
            }
        }
        if editor.play.geometry_direction() != geometry_before {
            editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
        }
    });
    let max = (ui.available_height() - 70.0).max(60.0);
    diagnostics::refresh(editor);
    let tile_edit = egui::Panel::top("inspector")
        .frame(egui::Frame::new())
        .resizable(true)
        .default_size(150.0_f32.min(max))
        .size_range(60.0..=max)
        .show(ui, |ui| inspector(ui, editor))
        .inner;
    diagnostics::show(ui, editor);
    tile_edit
}

fn inspector(ui: &mut egui::Ui, editor: &mut Editor) -> Option<inventory::TileEdit> {
    ui.take_available_height();
    header(ui, "Inspector", |_| {});
    let selected = if editor.inventory.is_some() {
        if let Some(target) = editor.canvas.inspection.current(&editor.session) {
            return inventory::inspector(ui, editor, target);
        }
        editor.session.map_id()
    } else {
        editor.selected
    };
    let map = editor.session.project().maps().get(&selected)?;
    let dungeon = map.dungeon();
    if let Some(row) = editor.canvas.diagnostics.selected() {
        egui::ScrollArea::vertical()
            .min_scrolled_height(0.)
            .show(ui, |ui| {
                ui.strong(format!("Map {} · {}", selected.0, map.name));
                diagnostics::describe(ui, row);
            });
        return None;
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
    let wall_height = crate::dialogs::wall_height::label(dungeon.dimensions());
    ui.horizontal_wrapped(|ui| {
        ui.label(wall_height);
        if ui
            .add_enabled(
                selected == editor.session.map_id(),
                Button::new("Change wall height…"),
            )
            .on_disabled_hover_text("Open this map to change its wall height")
            .clicked()
        {
            crate::dialogs::ask_wall_height(editor, selected);
        }
    });
    if selected == editor.session.map_id() {
        if let Some(summary) = editor.canvas.selecting.summary(&editor.session) {
            ui.separator();
            ui.strong("Select area");
            ui.label(crate::selection::describe(
                summary.selection.area,
                &summary.contents,
            ));
            ui.horizontal_wrapped(|ui| {
                for (action, label) in [
                    (Action::Copy, "Copy"),
                    (Action::Cut, "Cut"),
                    (Action::Delete, "Delete"),
                ] {
                    if ui
                        .button(label)
                        .on_hover_text(editor.keymap.hint(action))
                        .clicked()
                    {
                        action.run(editor);
                    }
                }
                if ui.button("Frame").clicked() {
                    crate::selection::frame(editor);
                }
                if ui
                    .button("Clear")
                    .on_hover_text(editor.keymap.hint(Action::ClearSelection))
                    .clicked()
                {
                    crate::selection::clear(editor);
                }
            });
        }
    }
    None
}

/// The width of Add map's small + button beside Map List and Outliner. The
/// zoom buttons use it as their minimum, so a font whose − is narrower than
/// its + still gives both buttons Add map's size. In the bundled font the two
/// glyphs match and this changes nothing.
fn add_map_button_width(ui: &egui::Ui) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    ui.fonts_mut(|fonts| fonts.glyph_width(&font, '+')) + 2. * ui.spacing().button_padding.x
}

fn tool_options(ui: &mut egui::Ui, editor: &mut Editor, move_allowed: bool) -> MapViewControls {
    let marking = editor.canvas.right_claimed(ui.ctx().cumulative_pass_nr());
    let secondary_enabled = editor.was_focused
        && editor.dialog.is_none()
        && editor.renaming.is_none()
        && !ui.ctx().text_edit_focused()
        && !egui::Popup::is_any_open(ui.ctx())
        && editor
            .canvas
            .right_input_allowed(ui.ctx().cumulative_pass_nr());
    let navigation_enabled = editor.was_focused
        && editor.dialog.is_none()
        && !editor.canvas.palette_owns_input()
        && !marking
        && !egui::Popup::is_any_open(ui.ctx())
        && ui.input(|i| i.focused && !i.events.contains(&egui::Event::WindowFocused(false)));
    let mut zoom = None;
    // The column holds the row and the height it keeps for the tallest brush.
    let level = ui
        .vertical(|ui| {
            let row = ui.horizontal_wrapped(|ui| {
                // Taken before the spacing changes it, since that makes a new style every frame.
                let base_style = ui.style().clone();
                ui.spacing_mut().item_spacing.x = 4.;
                // Register modes before Zoom, retaining the established
                // reverse Tab path from Elevation to Zoom out.
                let modes = mode_controls(ui, editor);
                ui.separator();
                let width = add_map_button_width(ui);
                let font = egui::TextStyle::Body.resolve(ui.style());
                let title_width = ui.fonts_mut(|f| {
                    f.layout_no_wrap("Zoom".into(), font, Color32::WHITE)
                        .size()
                        .x
                });
                // Reserve the whole group, like the spinner below, before
                // its child draws; it cannot extend past a narrow wrap.
                let (_, zoom_rect) = ui.allocate_space(vec2(
                    title_width + 2. * width + 2. * ui.spacing().item_spacing.x + 4.,
                    ui.spacing().interact_size.y,
                ));
                let mut zoom_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("map_zoom")
                        .max_rect(zoom_rect)
                        .layout(Layout::left_to_right(Align::Center)),
                );
                zoom_ui.strong("Zoom");
                for (step, glyph, label) in [
                    (ZoomStep::In, "+", "Zoom in"),
                    (ZoomStep::Out, "−", "Zoom out"),
                ] {
                    let button = zoom_ui.add_enabled(
                        navigation_enabled,
                        Button::new(glyph).small().min_size(vec2(width, 0.0)),
                    );
                    button.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, button.enabled(), label)
                    });
                    if button
                        .on_hover_text(format!("{label} around the center of Map View"))
                        .clicked()
                    {
                        zoom = Some(step);
                    }
                }
                ui.separator();
                let session = &mut editor.session;
                ui.label(elevation_label(editor.canvas.mode() != MapMode::Pencil));
                let map_press = editor.canvas.has_map_press(ui.ctx());
                let (field, band) = elevation::widths(ui, session.elevation);
                let row = ui.spacing().interact_size.y;
                // Reserve both controls before rendering either: the parent toolbar
                // must wrap the whole spinner when the Preview dock narrows Map View.
                let (_, rect) =
                    ui.allocate_space(vec2(field + ui.spacing().item_spacing.x + row, row));
                let mut spinner = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt(("paint_height", session.map_id().0))
                        .max_rect(rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                spinner.spacing_mut().interact_size.x = field;
                let id = spinner.next_auto_id();
                editor.number_fields.push(id);
                let map = session.map_id();
                let level = elevation::field(
                    &mut spinner,
                    &mut session.elevation,
                    &mut editor.message,
                    map,
                    map_press,
                );
                let stepper_enabled =
                    navigation_enabled && !map_press && session.stroke().is_none();
                let preview = elevation::stepper(
                    &mut spinner,
                    id,
                    &mut session.elevation,
                    level,
                    stepper_enabled,
                );
                // An in-progress stroke owns its height until release.
                let level = preview.map(|height| {
                    if session.stroke().is_some() {
                        session.elevation
                    } else {
                        height
                    }
                });
                if level.is_none() {
                    // Do not perform an elevation-dependent edit at the previous level.
                    editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
                }
                let band = ui
                    .add_sized(
                        [band, ui.spacing().interact_size.y],
                        egui::Label::new(elevation::band_label(level.unwrap_or(session.elevation)))
                            .extend()
                            .sense(egui::Sense::hover()),
                    )
                    .on_hover_text(
                        "The view groups nearby heights. Brushes edit only the exact elevation.",
                    );
                ui.separator();
                // The height of the tallest bar any brush, Inspect or paste would show, so
                // switching between them leaves the Map View where it is (#228).
                let mut controls =
                    brush_controls::BrushControls::read(session, &editor.canvas.selecting, level);
                let prefix = brush_controls::Prefix {
                    zoom: zoom_rect.size(),
                    modes,
                    spinner: rect.size(),
                    band: band.rect.size(),
                };
                let tallest = editor
                    .options_bar
                    .tallest(ui, &base_style, &prefix, &controls);
                if editor.canvas.inspection.picking() {
                    inspect_options(ui);
                    return (level, tallest);
                }
                if editor.canvas.mode() == MapMode::Move {
                    move_options(ui);
                    return (level, tallest);
                }
                if editor.canvas.selecting.pasting() {
                    let (turn, mirror) = paste_options(ui, Some(&editor.keymap));
                    if turn && !marking {
                        session.rotate_clipboard();
                    }
                    if mirror && !marking {
                        session.mirror_clipboard();
                    }
                    return (level, tallest);
                }
                let before = controls;
                controls.show(ui, &mut editor.number_fields);
                if marking {
                    return (level, tallest);
                }
                if controls.exterior != before.exterior {
                    // A focused checkbox also takes Space during a held paint gesture.
                    // Its accepted edit owns this pass, not the unfinished stroke.
                    session.cancel_stroke();
                    editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
                    editor.message = session
                        .set_exterior_walls(controls.exterior)
                        .err()
                        .map(|err| format!("Auto Wall rejected: {err}"));
                }
                if controls.smooth != before.smooth {
                    session.set_smooth_paint_default(controls.smooth);
                }
                if controls.finish_only != before.finish_only {
                    // Switching between cell and side painting abandons the old
                    // stroke and prevents this input pass from starting another.
                    session.set_finish_only(controls.finish_only);
                    editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
                }
                session.brush_shape = controls.shape;
                session.brush_size = controls.size;
                session.fill_mode = controls.fill;
                editor.canvas.selecting.filter = controls.filter;
                editor.canvas.selecting.range = controls.range;
                (level, tallest)
            });
            let ((level, tallest), drawn) = (row.inner, row.response.rect.height());
            // Grow to the tallest bar's height. Space added after the row would also bring the
            // spacing between items, so even the tallest brush would gain a few points.
            ui.expand_to_include_y(row.response.rect.top() + tallest);
            // Measured from the layout, so a test sees any space beyond the tallest bar.
            editor.options_bar.reserved = ui.min_rect().height() - drawn;
            level
        })
        .inner;
    // Usually native Tab already found its next control in this toolbar.
    // If not, allow the rest of the map workspace to register its controls.
    if ui.memory(|mem| mem.focused().is_some()) {
        elevation::restore_opening_click_focus_policy(ui.ctx());
    }
    MapViewControls {
        elevation: level,
        zoom,
        navigation_enabled,
        move_enabled: move_allowed && !ui.ctx().text_edit_focused(),
        secondary_enabled,
    }
}

fn brush_options(ui: &mut egui::Ui, brush_shape: &mut BrushShape, brush_size: &mut BrushSize) {
    for (shape, label) in [
        (BrushShape::Freehand, "Freehand"),
        (BrushShape::Line, "Line"),
        (BrushShape::Rectangle, "Rectangle"),
    ] {
        ui.selectable_value(brush_shape, shape, label)
            .on_hover_text("Hold Ctrl when starting a drag to lock its axis");
    }
    if *brush_shape != BrushShape::Rectangle {
        ui.label("Draw Size");
        let size = *brush_size;
        let button = ui.button(size.width().to_string());
        button.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                true,
                format!("Draw Size {}", size.width()),
            )
        });
        if button
            .on_hover_text("Click for the next size: 1, 2 or 3 cells wide")
            .clicked()
        {
            *brush_size = next_draw_size(size);
        }
    }
}

fn next_draw_size(size: BrushSize) -> BrushSize {
    match size {
        BrushSize::One => BrushSize::Two,
        BrushSize::Two => BrushSize::Three,
        BrushSize::Three => BrushSize::One,
    }
}

fn paint_finish(smooth: bool) -> &'static str {
    if smooth {
        "Ramps"
    } else {
        "Steps"
    }
}

/// Input eligible for the narrow lost-fake-click recovery. Ordinary egui
/// keyboard activation does not need this extra arbitration.
fn focused_mode_fallback_key(i: &egui::InputState) -> bool {
    i.focused
        && !i.key_pressed(Key::Escape)
        && ![
            egui::PointerButton::Middle,
            egui::PointerButton::Secondary,
            egui::PointerButton::Extra1,
            egui::PointerButton::Extra2,
        ].into_iter().any(|button| i.pointer.button_down(button))
        && !i.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::WindowFocused(false)
                    | egui::Event::AccessKitActionRequest(_)
                    | egui::Event::Ime(_)
                    | egui::Event::Paste(_)
                    | egui::Event::Copy
                    | egui::Event::Cut
                    | egui::Event::Key {
                        key: Key::Tab
                            | Key::ArrowUp
                            | Key::ArrowDown
                            | Key::ArrowLeft
                            | Key::ArrowRight,
                        pressed: true,
                        ..
                    }
            ) || matches!(event, egui::Event::PointerButton { button, .. }
                if *button != egui::PointerButton::Primary)
              || matches!(event, egui::Event::Text(text) if !matches!(text.as_str(), " " | "\n" | "\r"))
        })
        && i.events.iter().any(|event| {
            matches!(event,
            egui::Event::Key {
                key: Key::Space | Key::Enter,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } if !modifiers.any())
        })
}

/// Mode buttons are grouped so that a narrow toolbar wraps all three together.
fn mode_controls(ui: &mut egui::Ui, editor: &mut Editor) -> egui::Vec2 {
    let allowed = inventory::allowed(ui.ctx(), editor) && !egui::Popup::is_any_open(ui.ctx());
    let modes = [
        (
            MapMode::Pencil,
            "Pencil",
            "Paint or Select with the retained brush",
        ),
        (
            MapMode::Pointer,
            "Pointer",
            "Inspect an item; click again to cycle",
        ),
        (MapMode::Move, "Move", "Left-drag to pan the Map View"),
    ];
    let font = egui::TextStyle::Button.resolve(ui.style());
    let padding = ui.spacing().button_padding.x;
    let row = ui.spacing().interact_size.y;
    let widths = modes.map(|(_, label, _)| {
        ui.fonts_mut(|f| {
            f.layout_no_wrap(label.into(), font.clone(), Color32::WHITE)
                .size()
                .x
        })
        .ceil()
            + 2. * padding
            + 2.
    });
    let (_, rect) = ui.allocate_space(vec2(
        widths.iter().sum::<f32>() + 2. * ui.spacing().item_spacing.x,
        row,
    ));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("map_modes")
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    if !allowed {
        child.disable();
    }
    let ui = &mut child;
    let focused_before_buttons = ui.memory(|m| m.focused());
    for ((mode, label, hint), width) in modes.into_iter().zip(widths) {
        let response = ui
            .add_sized(
                vec2(width, row),
                Button::selectable(editor.canvas.mode() == mode, label).truncate(),
            )
            .on_hover_text(hint);
        // A completed map release can make egui's preliminary response
        // read for Button styling surrender focus before the actual Button
        // response is built (and lose its simulated keyboard click). Honor a
        // plain Space/Enter belonging to this previously focused mode control
        // alongside genuine map primary input, but never a foreign click or
        // input that changes keyboard ownership.
        let keyboard = response.enabled()
            && focused_before_buttons.is_none_or(|id| id == response.id)
            && ui.memory(|m| m.had_focus_last_frame(response.id))
            && !ui.ctx().text_edit_focused()
            && ui.input(focused_mode_fallback_key)
            && (editor.session.stroke().is_some()
                || editor.canvas.selecting.marquee_active()
                || editor.canvas.selecting.paste_pressed()
                || editor.canvas.non_pencil_primary_active()
                || editor.canvas.has_map_press(ui.ctx()))
            && editor.canvas.primary_batch_on_map(ui.ctx());
        if (inventory::clicked_last(&response) || keyboard)
            && (editor.canvas.mode() != mode
                || mode == MapMode::Pencil && editor.canvas.selecting.pasting())
            && inventory::allowed(ui.ctx(), editor)
        {
            editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
            editor.canvas.change_mode(&mut editor.session, mode);
            if mode == MapMode::Pointer {
                editor.inventory.get_or_insert_default();
                editor.canvas.inspection.reveal = true;
            }
            ui.ctx().request_repaint();
        }
    }
    rect.size()
}

/// The label before the elevation field. Non-Pencil modes retain the paint height.
fn elevation_label(inspecting: bool) -> &'static str {
    if inspecting {
        "Paint elevation"
    } else {
        "Elevation"
    }
}

fn inspect_options(ui: &mut egui::Ui) {
    ui.label("Click again to cycle. Choose Pencil to paint.");
}

fn move_options(ui: &mut egui::Ui) {
    ui.label("Left-drag to pan. Choose Pencil to paint.");
}

/// Returns whether Turn right and Mirror were clicked. `keys` gives their hover hints; the bar's
/// measuring draws it without them.
fn paste_options(ui: &mut egui::Ui, keys: Option<&crate::shortcuts::Keymap>) -> (bool, bool) {
    // The turn, mirror and landing elevation sit beside the preview, and the status bar says how
    // to place it, so this bar stays short and doesn't wrap mid-readout at 1.5x.
    ui.strong("Paste").on_hover_text(
        "The copy's lowest floor or side lands at the active elevation. Heights inside the copy keep their differences.",
    );
    let mut turn = ui.button("Turn right");
    let mut mirror = ui.button("Mirror");
    if let Some(keys) = keys {
        turn = turn.on_hover_text(format!("{} or right-click", keys.hint(Action::Rotate)));
        mirror = mirror.on_hover_text(keys.hint(Action::Mirror));
    }
    (turn.clicked(), mirror.clicked())
}

fn select_options(
    ui: &mut egui::Ui,
    elevation: Elevation,
    filter: &mut editor_model::Filter,
    selected_range: &mut Option<(Elevation, Elevation)>,
    number_fields: &mut Vec<egui::Id>,
) {
    ui.checkbox(&mut filter.floors, "Floors");
    ui.checkbox(&mut filter.boundaries, "Walls, doors, openings")
        .on_hover_text("Select walls, doors and openings, including automatically placed walls.");
    ui.separator();
    let mut range = selected_range.is_some();
    ui.selectable_value(&mut range, false, "Active elevation")
        .on_hover_text("Select only the exact elevation you edit");
    ui.selectable_value(&mut range, true, "Range")
        .on_hover_text("Select every exact elevation from the first to the second");
    if !range {
        *selected_range = None;
    } else {
        let (mut lo, mut hi) = selected_range.unwrap_or((elevation, elevation));
        let mut endpoint = |ui: &mut egui::Ui, level: &mut Elevation, label: &str| {
            number_fields.push(ui.next_auto_id());
            let mut value = display_elevation(*level);
            ui.add(
                egui::DragValue::new(&mut value)
                    .range(editable_display_range())
                    .speed(0.01)
                    .fixed_decimals(2)
                    .custom_parser(|text| elevation::parse(text).map(display_elevation)),
            )
            .on_hover_text(label);
            if let Some(new) = elevation::parse(&value.to_string()) {
                *level = new;
            }
        };
        endpoint(ui, &mut lo, "Lowest elevation");
        ui.label("to");
        endpoint(ui, &mut hi, "Highest elevation");
        *selected_range = Some((lo, hi));
    }
    // The size and counts sit beside the frame and in the Inspector, not in this bar. The bar
    // keeps the height of its tallest brush, so Select's options never move the Map View.
}

fn fill_options(ui: &mut egui::Ui, fill_mode: &mut FillMode) {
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
        ui.selectable_value(fill_mode, mode, label)
            .on_hover_text(hint);
    }
}

fn status(ui: &mut egui::Ui, editor: &Editor) {
    let session = &editor.session;
    // Explicit messages (including a refused placement or Stopped pasting)
    // take priority. The instructions disappear as soon as pasting ends.
    let notice = editor.message.as_deref().or_else(|| {
        (editor.canvas.selecting.pasting() && session.clipboard().is_some())
            .then_some(crate::selection::PASTE_INSTRUCTIONS)
    });
    ui.horizontal(|ui| {
        if !session.editable() && notice.is_some() {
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
            let range = editable_display_range();
            let text = format!(
                "Elevation {} is read-only (edit {} to {})",
                display_elevation(session.elevation),
                range.start(),
                range.end()
            );
            label(text, width)
        });

        let separator = ui
            .style()
            .separator_style(&Default::default(), Default::default())
            .spacing;
        // The refusal's own separator is left out here and taken from its share below, so the
        // other fields measure the same with or without a refused Reload.
        let gap = separator + 2.0 * ui.spacing().item_spacing.x;
        let gaps = 3 + usize::from(warning.is_some()) + usize::from(notice.is_some());
        let fixed = width
            - gaps as f32 * gap
            - revision.size().x
            - saved.size().x
            - warning.as_ref().map_or(0.0, |w| w.size().x);
        // Reserve the map ID and a few letters. Share tight space with the notice,
        // otherwise leave room for a full ordinary playability verdict.
        let id = session.map_id().0;
        let map_min = label(format!("Map {id}: …"), width).size().x.max(88.0);
        let verdict = match session.playable() {
            Ok(()) => "Playable from the start".into(),
            Err(FollowError::MissingStart) => "Start not set".into(),
            Err(FollowError::Blocked(cause)) => format!(
                "Start blocked by {}",
                crate::diagnoses::obstacle(session.map().dungeon(), cause)
            ),
            Err(err) => format!("Start unavailable: {err:?}"),
        };
        // A refused Preview Reload sits next to the start verdict; hovering it gives the way out.
        // Size the message and verdict without the refusal, then give the refusal the spare
        // width. When space is tight, the REFUSAL_MIN floor (subject to the caps below)
        // can take some of the verdict's room so part of the refusal remains visible.
        const REFUSAL_MIN: f32 = 40.0;
        let message_min = if notice.is_some() { 40.0 } else { 0.0 };
        let details = fixed - map_min;
        let message_room = (details - 160.0).max(details * 0.55);
        let message_alone = notice.map_or(0.0, |msg| label(msg.to_owned(), message_room).size().x);
        let verdict_alone = label(verdict.clone(), fixed - message_alone - map_min)
            .size()
            .x;
        let spare = fixed - gap - message_alone - verdict_alone - map_min;
        let refusal = editor.play.refusal(session).map(|reason| {
            let text = egui::RichText::new(reason).color(ui.visuals().warn_fg_color);
            egui::WidgetText::from(text).into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                (width * 0.4)
                    .min(spare.max(REFUSAL_MIN))
                    .min(fixed - gap - map_min - message_min)
                    .max(0.0),
                egui::FontSelection::Default,
            )
        });
        let remaining = fixed - refusal.as_ref().map_or(0.0, |r| gap + r.size().x);
        let message = notice.map(|msg| {
            label(
                msg.to_owned(),
                message_room.min(remaining - map_min).max(message_min),
            )
        });
        let available = remaining - message.as_ref().map_or(0.0, |m| m.size().x);
        let playable = label(verdict, available - map_min);
        let map = format!("Map {id}: {}", session.map().name);
        ui.label(label(map, available - playable.size().x));
        for field in [Some(revision), Some(saved), Some(playable)]
            .into_iter()
            .flatten()
        {
            ui.separator();
            ui.label(field);
        }
        if let Some(refusal) = refusal {
            ui.separator();
            ui.label(refusal).on_hover_text(crate::preview::RECOVERY);
        }
        for field in [warning, message].into_iter().flatten() {
            ui.separator();
            ui.label(field);
        }
    });
}

/// Panel tests drive the real workspace through egui_kittest, which finds widgets by their
/// accessible label the way a screen reader would, and clicks or types into them.
#[cfg(test)]
mod tests {
    mod compare;
    mod finish_only;
    mod guards;
    mod map_view;
    mod pending;
    mod selection;

    use super::*;
    use bdrpg::spatial::Elevation;
    use editor_model::Session;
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

    fn elevation_harness(root: &std::path::Path, scale: f32) -> Harness<'static, Editor> {
        paint_height_harness_for_editor(crate::shortcuts::tests::editor(root), scale)
    }

    fn paint_height_harness_for_editor(mut editor: Editor, scale: f32) -> Harness<'static, Editor> {
        editor
            .canvas
            .set_view(crate::canvas::View::new(vec2(0.5, 0.5), 40.0));
        let mut h = Harness::builder()
            .with_size(vec2(1366., 768.) / scale)
            .with_pixels_per_point(scale)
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

    fn begin_elevation_input(h: &mut Harness<'_, Editor>, text: &str) {
        h.get_by_role(Role::SpinButton).click();
        h.run();
        h.input_mut().events.push(egui::Event::Text(text.into()));
    }

    fn tile_center(h: &Harness<'_, Editor>, x: i32, z: i32) -> egui::Pos2 {
        let (rect, view) = h.state().canvas.drawn.unwrap();
        view.to_screen(rect, egui::pos2(x as f32 + 0.5, z as f32 + 0.5))
    }

    fn elevation_button(h: &mut Harness<'_, Editor>, pos: egui::Pos2, pressed: bool) {
        h.input_mut().events.extend([
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
    }

    fn click_through_elevation(
        h: &mut Harness<'_, Editor>,
        input: &str,
        offset: egui::Vec2,
        split: bool,
    ) {
        begin_elevation_input(h, input);
        if split {
            h.run();
        }
        let (frame, view) = h.state().canvas.drawn.unwrap();
        let at = tile_center(h, 0, 0) + offset;
        let point = view.to_world(frame, at);
        assert_eq!(point.floor(), egui::Pos2::ZERO);
        for pressed in [true, false] {
            elevation_button(h, at, pressed);
            if split || !pressed {
                h.run();
                let (next, drawn) = h.state().canvas.drawn.unwrap();
                assert_eq!(
                    drawn.to_world(next, at),
                    point,
                    "press {at:?}, {frame:?} -> {next:?}"
                );
            }
        }
    }

    #[test]
    fn toolbar_alignment_keeps_the_clicked_cell_when_the_band_changes_width() {
        use bdrpg::spatial::Cell;

        for scale in [1., 1.5] {
            for split in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), scale);
                h.set_size(vec2(1220., 720.));
                h.run();
                click_through_elevation(&mut h, "−1.17", vec2(0., -16.), split);
                let target = Cell {
                    x: 0,
                    z: 0,
                    level: "-11.7".parse().unwrap(),
                };
                assert!(h.state().session.map().dungeon().at(target).is_some());
                assert_eq!(h.state().session.revision(), 1);
                assert!(h.state_mut().session.undo());
                assert!(h.state().session.map().dungeon().floors().is_empty());
            }
        }
    }

    // Use the app's full viewport, not the harness's extra 8-point margins.
    fn full_workspace(ui: &mut egui::Ui, editor: &mut Editor) {
        let ctx = ui.ctx();
        crate::shortcuts::route(ctx, editor);
        let mut root = egui::Ui::new(
            ctx.clone(),
            "root".into(),
            egui::UiBuilder::new()
                .layer_id(egui::LayerId::background())
                .max_rect(ctx.viewport_rect()),
        );
        show(&mut root, editor);
    }

    fn drag_column(h: &mut Harness<'_, Editor>, from: f32, to: f32) {
        let start = egui::pos2(from, 300.);
        let end = egui::pos2(to, 300.);
        h.hover_at(start);
        h.drag_at(start);
        h.run();
        h.hover_at(end);
        h.run();
        h.drop_at(end);
        h.run();
    }

    fn map_frame(h: &Harness<'_, Editor>) -> egui::Rect {
        h.state().canvas.drawn.unwrap().0
    }

    #[test]
    fn preview_column_uses_sixty_percent_of_the_full_window_when_dragged() {
        for (pixels, scale, dock, map) in [
            (vec2(1280., 720.), 1., 768., 302.),
            (vec2(1366., 768.), 1.5, 546.4, 154.27),
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut editor = crate::shortcuts::tests::editor(root.path());
            let session = &mut editor.session;
            session.begin_stroke((0.5, 0.5));
            session.finish_stroke().unwrap();
            let start = *session.compiled().floors().keys().next().unwrap();
            session.set_start(start).unwrap();
            let revision = session.revision();
            let size = pixels / scale;
            let mut h = Harness::builder()
                .with_size(size)
                .with_pixels_per_point(scale)
                .with_max_steps(24)
                .build_ui_state(full_workspace, editor);
            h.run();
            let initial = map_frame(&h);
            let pixel = 1. / scale;
            assert!((initial.left() - 210.).abs() <= pixel, "{initial:?}");
            // The right column opens five cells wider than 230 pt, at the cell size a
            // 230 pt column gave, so the Map View opens 27 cells across.
            let cell = (size.x - initial.left() - 230.) / 32.;
            let right = size.x - initial.right();
            assert!(
                (right - 230. - 5. * cell).abs() <= 1.,
                "{right} with {cell}"
            );
            assert!((initial.width() / crate::canvas::OPEN_CELLS - cell).abs() <= 0.1);
            assert!(initial.width() >= crate::palette::SIZE.x + 4.);

            h.key_press(Key::P);
            h.run();
            let palette = h.ctx.memory(|m| m.area_rect("quick_tools").unwrap());
            assert!(initial.contains_rect(palette), "{initial:?}: {palette:?}");
            h.key_press(Key::Escape);
            h.run();

            h.get_by_label("Play").click();
            h.run();
            drag_column(&mut h, initial.right() + 2., size.x * 0.25);
            let frame = map_frame(&h);
            let width = size.x - frame.right();
            assert!((width - dock).abs() <= pixel, "{size:?}: dock {width}");
            assert!((frame.width() - map).abs() <= pixel, "{frame:?}");
            assert_eq!(frame.left(), initial.left());
            for label in ["Preview", "Pause", "Inspector", "Diagnostics"] {
                let rect = h.get_by_label(label).rect();
                assert!(frame.right() <= rect.left() && rect.right() <= size.x);
            }

            let view = h
                .output()
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Rect(rect) if rect.brush.is_some() => {
                        Some((rect.rect, shape.clip_rect))
                    }
                    _ => None,
                });
            let (view, clip) = view.expect("the drawn Preview image");
            assert!(view.left() >= frame.right() && clip.expand(pixel).contains_rect(view));
            assert!((view.width() * 9. / 16. - view.height()).abs() <= pixel);

            h.get_by_label("\u{25b6}").click();
            h.run();
            assert!(!h.state().right_open && map_frame(&h).right() > frame.right());
            h.get_all_by_label("\u{25c0}")
                .find(|arrow| arrow.rect().left() > frame.right())
                .unwrap()
                .click();
            h.run();
            h.get_by_label("Resume");
            assert_eq!(map_frame(&h), frame);

            if scale == 1.5 {
                let inside = frame.right_center() - vec2(8., 0.);
                h.hover_at(inside);
                h.key_press(Key::P);
                h.run();
                assert!(h.state().canvas.palette_open());
                let outside = inside + vec2(20., 0.);
                for pressed in [true, false] {
                    elevation_button(&mut h, outside, pressed);
                    h.run();
                }
                assert!(
                    !h.state().canvas.palette_open(),
                    "click on the right dock did not dismiss the clipped palette"
                );

                drag_column(&mut h, frame.right() + 2., initial.right());
                let widened = map_frame(&h);
                assert_eq!(widened, initial);
                h.key_press(Key::P);
                h.run();
                let palette = h.ctx.memory(|m| m.area_rect("quick_tools").unwrap());
                assert!(widened.contains_rect(palette));
                assert!(h.state().canvas.palette_open());
                let wall = h
                    .output()
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) if text.galley.text() == "Wall" => {
                            let rect = text.visual_bounding_rect();
                            palette.contains_rect(rect).then_some(rect.center())
                        }
                        _ => None,
                    })
                    .expect("visible Wall tool");
                h.hover_at(wall);
                h.run();
                for pressed in [true, false] {
                    elevation_button(&mut h, wall, pressed);
                }
                h.run();
                assert_eq!(h.state().session.tool, Tool::Wall);
                assert!(!h.state().canvas.palette_open());
            }
            if scale == 1. {
                h.set_size(vec2(910., 512.)).run();
                let shrunk = map_frame(&h);
                assert!((shrunk.width() - 154.).abs() <= 1., "{shrunk:?}");
                assert_eq!(map_frame(&h).left(), initial.left());
                h.set_size(size).run();
                let edge = map_frame(&h).right();
                drag_column(&mut h, edge + 2., size.x * 0.25);
                assert_eq!(map_frame(&h), frame);
            }
            assert_eq!(h.state().session.revision(), revision);
        }
    }

    #[test]
    fn preview_column_keeps_the_launch_reserve_but_separator_grabs_stay_separate() {
        let root = tempfile::tempdir().unwrap();
        let editor = crate::shortcuts::tests::editor(root.path());
        let mut h = Harness::builder()
            .with_size(vec2(620., 512.))
            .with_max_steps(24)
            .build_ui_state(full_workspace, editor);
        h.run();
        assert_eq!(map_frame(&h).width(), 195., "fresh launch reserve");

        h.set_size(vec2(1366., 768.) / 1.5).run();
        let frame = map_frame(&h);
        drag_column(&mut h, frame.left() - 2., 420.);
        let frame = map_frame(&h);
        drag_column(&mut h, frame.right() + 2., 220.);
        let frame = map_frame(&h);
        let handles = h.ctx.global_style().interaction.resize_grab_radius_side * 2.;
        assert!(
            frame.width() >= handles - 0.1,
            "resize handles overlap: {frame:?}"
        );
        assert_eq!(frame.left(), 420.);
        // A narrower left dock restores room; each handle must still work.
        drag_column(&mut h, frame.left() - 2., 210.);
        let frame = map_frame(&h);
        drag_column(&mut h, frame.right() + 2., 220.);
        assert!(map_frame(&h).width() > handles);
        assert_eq!(map_frame(&h).left(), 210.);
        let recovered = map_frame(&h);
        assert!((recovered.right() - 364.27).abs() <= 1., "{recovered:?}");
    }

    #[test]
    fn toolbar_alignment_after_a_sidebar_resize_never_turns_a_fill_into_an_erase() {
        use bdrpg::spatial::Cell;

        for scale in [1., 1.5] {
            for split in [false, true] {
                for (tool, width, divider, old) in [
                    (Tool::Floor, 1205., None, 0),
                    (Tool::Floor, 1205., None, -12),
                    (Tool::Fill, 1217., None, 0),
                    (Tool::Floor, 1280., Some(285.), 0),
                    (Tool::Fill, 1280., Some(273.), 0),
                    (Tool::Floor, 1366., Some(371.), 0),
                    (Tool::Fill, 1366., Some(359.), 0),
                ] {
                    let root = tempfile::tempdir().unwrap();
                    let mut editor = crate::shortcuts::tests::editor(root.path());
                    editor
                        .canvas
                        .set_view(crate::canvas::View::new(vec2(0.5, 0.5), 12.));
                    let s = &mut editor.session;
                    let mut target = Cell::new(0, 0, 0);
                    let text = if old == 0 {
                        target.level = "-11.7".parse().unwrap();
                        "−1.17"
                    } else {
                        "−0.0"
                    };
                    if tool == Tool::Fill {
                        s.elevation = target.level;
                        for at in [(0.5, -0.5), (1.5, 0.5), (0.5, 1.5), (-0.5, 0.5)] {
                            s.begin_stroke(at);
                            assert!(s.finish_stroke().unwrap());
                        }
                    }
                    s.elevation = Elevation::from_level(old);
                    s.tool = tool;
                    let before = s.revision();
                    let original = s.map().dungeon().floors().clone();
                    let mut h = Harness::builder()
                        .with_size(vec2(width, if width == 1366. { 768. } else { 720. }))
                        .with_pixels_per_point(scale)
                        .build_ui_state(full_workspace, editor);
                    h.run();
                    if let Some(x) = divider {
                        let start = egui::pos2(208., 380.);
                        let end = egui::pos2(x, 380.);
                        h.hover_at(start);
                        h.drag_at(start);
                        h.run();
                        h.hover_at(end);
                        h.run();
                        h.drop_at(end);
                        h.run();
                        assert_eq!(h.state().canvas.drawn.unwrap().0.left(), x);
                    }

                    click_through_elevation(&mut h, text, egui::Vec2::ZERO, split);
                    let s = &mut h.state_mut().session;
                    let actual = s.map().dungeon().floors();
                    assert_eq!(s.elevation, target.level);
                    assert_eq!(s.revision(), before + 1);
                    assert!(
                        s.map().dungeon().at(target).is_some(),
                        "{tool:?} {width} {actual:?}"
                    );
                    assert_eq!(actual.len(), original.len() + 1);
                    assert!(original
                        .iter()
                        .all(|(id, cell)| actual.get(id) == Some(cell)));
                    assert!(s.undo());
                    assert_eq!(s.map().dungeon().floors(), &original);
                }
            }
        }
    }

    #[test]
    fn toolbar_alignment_keeps_erase_and_side_ties_on_the_displayed_grid() {
        use bdrpg::spatial::{Cell, Side};
        for scale in [1., 1.5] {
            for (tool, offset) in [(Tool::Erase, vec2(0., 16.)), (Tool::Wall, vec2(5., -5.))] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), scale);
                h.set_size(vec2(1068., 720.));
                let s = &mut h.state_mut().session;
                // The manual side press must author a wall on a vacant side, not
                // be a no-op on an already placed exterior wall.
                assert!(s.set_exterior_walls(false).unwrap());
                s.begin_stroke((0.5, 0.5));
                s.extend_stroke((0.5, 1.5));
                assert!(s.finish_stroke().unwrap());
                let revision = s.revision();
                s.elevation = "-11.7".parse().unwrap();
                s.tool = tool;
                h.run();

                click_through_elevation(&mut h, "0", offset, true);
                let s = &h.state().session;
                let tile = Cell::new(0, 0, 0);
                let map = s.map().dungeon();
                assert_eq!(s.revision(), revision + 1);
                assert_eq!(s.elevation, tile.level);
                assert!(map.at(Cell::new(0, 1, 0)).is_some());
                assert_eq!(map.at(tile).is_some(), tool == Tool::Wall);
                if tool == Tool::Wall {
                    assert_eq!(
                        map.boundaries()[&tile.edge(Side::North)].kind,
                        bdrpg::dungeon::BoundaryKind::Wall
                    );
                }
            }
        }
    }

    #[test]
    fn toolbar_alignment_keeps_a_long_draft_from_extending_a_stroke_after_pan_and_zoom() {
        use bdrpg::spatial::Cell;
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            h.set_size(vec2(1250., 720.));
            h.run();
            let start = tile_center(&h, 0, 0);
            let middle = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Middle,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            h.input_mut()
                .events
                .extend([egui::Event::PointerMoved(start), middle(start, true)]);
            h.run();
            let end = start + vec2(42., -25.);
            h.input_mut().events.push(egui::Event::PointerMoved(end));
            h.run();
            h.input_mut().events.push(middle(end, false));
            h.run();
            let panned = h.state().canvas.drawn.unwrap().1;
            assert_ne!(panned.center, vec2(0.5, 0.5));
            h.input_mut().events.push(egui::Event::Zoom(1.25));
            h.run();
            let (frame, zoomed) = h.state().canvas.drawn.unwrap();
            assert!(zoomed.zoom > panned.zoom);

            click_through_elevation(
                &mut h,
                "−000000001.17",
                vec2(0., zoomed.zoom * 0.5 - 3.),
                true,
            );
            let (next, after) = h.state().canvas.drawn.unwrap();
            let target = Cell {
                x: 0,
                z: 0,
                level: "-11.7".parse().unwrap(),
            };
            assert!(h.state().session.map().dungeon().at(target).is_some());
            assert_eq!(h.state().session.map().dungeon().floors().len(), 1);
            assert_eq!(
                (next, after.center, after.zoom),
                (frame, zoomed.center, zoomed.zoom)
            );
        }
    }

    #[test]
    fn paint_elevation_blur_commits_to_the_same_press_without_enter() {
        use bdrpg::spatial::Cell;
        for (scale, split, input, exact) in [
            (1., true, "−0.06", "-0.6"),
            (1.5, true, "0.06", "0.6"),
            (1., false, "1", "10"),
            (1.5, false, "−0.06", "-0.6"),
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            begin_elevation_input(&mut h, input);
            if split {
                h.run(); // The native key and initial press normally arrive in separate updates.
            }
            let pos = tile_center(&h, 0, 0);
            elevation_button(&mut h, pos, true);
            if split {
                h.run(); // Resolve the focused number before taking ownership of this stroke.
            }
            elevation_button(&mut h, pos, false);
            h.run();
            let session = &h.state().session;
            let target = Cell {
                x: 0,
                z: 0,
                level: exact.parse().unwrap(),
            };
            assert_eq!(session.elevation, target.level, "{scale}x / split {split}");
            assert!(
                session.map().dungeon().at(target).is_some(),
                "{scale}x / split {split}"
            );
            assert!(session.map().dungeon().at(Cell::new(0, 0, 0)).is_none());
            assert!(h.state_mut().session.undo());
            assert!(h.state().session.map().dungeon().floors().is_empty());
        }
    }

    #[test]
    fn paint_elevation_reopens_whole_levels_and_exact_hundredths() {
        use bdrpg::dungeon::NodeId;
        use bdrpg::spatial::Cell;
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), 1.5);
        for (input, level, meters) in [("1.2", 12, 3.), ("0.4", 4, 1.)] {
            click_through_elevation(&mut h, input, egui::Vec2::ZERO, true);
            let s = &h.state().session;
            let dungeon = s.map().dungeon();
            assert!(dungeon.at(Cell::new(0, 0, level)).is_some());
            assert_eq!(dungeon.dimensions().height(s.elevation), meters);
        }
        // 0.71 under 0.4, so Paint adds a floor instead of moving that one (#124).
        click_through_elevation(&mut h, "−0.31", egui::Vec2::ZERO, false);
        let s = &mut h.state_mut().session;
        s.save().unwrap();
        let reopened = Session::open(s.directory(), None).unwrap();
        for (id, ticks) in [(1, 120), (2, 40), (3, -31)] {
            assert_eq!(
                reopened.map().dungeon().floors()[&NodeId(id)]
                    .level
                    .tenths(),
                ticks
            );
        }
    }

    #[test]
    fn paint_elevation_blur_rejects_invalid_paint_instead_of_using_old_height() {
        for (scale, text) in [(1., "1.129"), (1.5, "1.29"), (1., "-1.21"), (1.5, "oops")] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            let level = "0.6".parse().unwrap();
            h.state_mut().session.elevation = level;
            h.run();
            begin_elevation_input(&mut h, text);
            h.run();
            let pos = tile_center(&h, 0, 0);
            elevation_button(&mut h, pos, true);
            h.run();
            elevation_button(&mut h, pos, false);
            h.run();
            let editor = h.state();
            assert_eq!(editor.session.elevation, level);
            assert!(
                editor.session.map().dungeon().floors().is_empty(),
                "{scale}x / {text}"
            );
            assert!(!editor.session.can_undo());
            assert!(!editor.session.unsaved());
            assert!(editor
                .message
                .as_deref()
                .unwrap()
                .contains("Enter an elevation"));
            elevation_button(&mut h, pos, true);
            elevation_button(&mut h, pos, false);
            h.run();
            assert_eq!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .floors()
                    .values()
                    .next()
                    .unwrap()
                    .level,
                level
            );
        }
    }

    #[test]
    fn paint_elevation_blur_fills_only_at_the_new_height() {
        use bdrpg::spatial::Cell;
        for (scale, nudge) in [(1., false), (1., true), (1.5, false), (1.5, true)] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            let lower = (if nudge { "-1" } else { "-0.6" }).parse().unwrap();
            let session = &mut h.state_mut().session;
            session.elevation = lower;
            for z in -1..=1 {
                for x in -1..=1 {
                    if (x, z) != (0, 0) {
                        session.begin_stroke((x as f32 + 0.5, z as f32 + 0.5));
                        assert!(session.finish_stroke().unwrap());
                    }
                }
            }
            // A visible floor in the same band is still an empty seed at the brush height.
            session.elevation = "-1.4".parse().unwrap();
            session.begin_stroke((0.5, 0.5));
            assert!(session.finish_stroke().unwrap());
            let revision = session.revision();
            session.elevation = Elevation::from_level(0);
            session.tool = Tool::Fill;
            h.run();
            begin_elevation_input(&mut h, "-0.06");
            if nudge {
                elevation_keys(&mut h, &[Key::ArrowDown]);
            }
            let pos = tile_center(&h, 0, 0);
            elevation_button(&mut h, pos, true);
            h.run(); // Fill is dispatched on press, even before any click or release.
            let session = &h.state().session;
            let dungeon = session.map().dungeon();
            assert!(
                dungeon
                    .at(Cell {
                        x: 0,
                        z: 0,
                        level: lower
                    })
                    .is_some(),
                "{scale}x"
            );
            assert!(dungeon.at(Cell::new(0, 0, 0)).is_none());
            assert_eq!(session.tool, Tool::Fill);
            assert_eq!(session.revision(), revision + 1);
            elevation_button(&mut h, pos, false);
            h.run();
            assert_eq!(h.state().session.revision(), revision + 1);

            // Were parsing to fall back to the current height, the same fill would
            // erase the entire pocket. Never turn an invalid draft into that edit.
            begin_elevation_input(&mut h, "1.29");
            elevation_button(&mut h, pos, true);
            elevation_button(&mut h, pos, false);
            h.run();
            assert_eq!(h.state().session.revision(), revision + 1);
            assert_eq!(h.state().session.map().dungeon().floors().len(), 10);
        }
    }

    #[test]
    fn paint_elevation_blur_preserves_the_visible_canvas_cell_when_auto_framed() {
        use bdrpg::spatial::Cell;
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            let upper = Elevation::from_tenths(63).unwrap();
            let session = &mut h.state_mut().session;
            session.begin_stroke((0.5, 0.5));
            assert!(session.finish_stroke().unwrap());
            session.elevation = Elevation::from_tenths(84).unwrap();
            session.begin_stroke((20.5, 0.5));
            assert!(session.finish_stroke().unwrap());
            session.elevation = Elevation::from_level(0);
            h.state_mut().canvas.switch_map(None);
            h.run();
            // Cross from band 0 to band 1 without moving the pointer or framing.
            begin_elevation_input(&mut h, "0.63");
            let same_cell = tile_center(&h, 0, 0);
            elevation_button(&mut h, same_cell, true);
            elevation_button(&mut h, same_cell, false);
            h.run();
            let dungeon = h.state().session.map().dungeon();
            assert!(dungeon
                .at(Cell {
                    x: 0,
                    z: 0,
                    level: upper
                })
                .is_some());
            assert!(dungeon
                .at(Cell {
                    x: 20,
                    z: 0,
                    level: Elevation::from_tenths(84).unwrap()
                })
                .is_some());
            // Paint has moved the nearby floor in the clicked column, not
            // allocated a third floor. Keep the same position/frame checks.
            assert_eq!(dungeon.floors().len(), 2);
            assert_eq!(
                dungeon.at(Cell {
                    x: 0,
                    z: 0,
                    level: upper
                }),
                Some(bdrpg::dungeon::NodeId(1))
            );
            assert!(dungeon.at(Cell::new(0, 0, 0)).is_none());
            h.get_by_label("View").click();
            h.run();
            h.get_by_label("Frame map").click();
            h.run();
            assert_eq!(h.state().canvas.drawn.unwrap().1.center, vec2(10.5, 0.5));
        }
    }

    #[test]
    fn paint_elevation_blur_validates_an_inspector_edit_before_applying_it() {
        use bdrpg::dungeon::NodeId;
        for (scale, split) in [(1., false), (1., true), (1.5, false), (1.5, true)] {
            for label in ["Set start here", "Smooth uphill"] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), scale);
                let session = &mut h.state_mut().session;
                session.begin_stroke((0.5, 0.5));
                assert!(session.finish_stroke().unwrap());
                session.elevation = Elevation::from_level(1);
                session.begin_stroke((1.5, 0.5));
                assert!(session.finish_stroke().unwrap());
                session.elevation = Elevation::from_level(0);
                let revision = session.revision();
                h.run();
                h.get_by_label("Outliner").click();
                h.run();
                h.get_by_label("Tile Space #1   (0, 0)").click();
                h.run();
                let button = h.get_by_label(label).rect().center();
                begin_elevation_input(&mut h, "1.29");
                elevation_button(&mut h, button, true);
                if split {
                    h.step();
                }
                elevation_button(&mut h, button, false);
                h.run();
                assert_eq!(h.state().session.revision(), revision, "{scale}x / {label}");
                assert!(h
                    .state()
                    .message
                    .as_deref()
                    .unwrap()
                    .contains("Enter an elevation"));
                let selected = |editor: &Editor| editor.canvas.inspection.current(&editor.session);
                assert_eq!(
                    selected(h.state()),
                    Some(crate::inspect::Target::Tile(NodeId(1)))
                );

                begin_elevation_input(&mut h, "-0.06");
                let button = h.get_by_label(label).rect().center();
                elevation_button(&mut h, button, true);
                if split {
                    h.step();
                }
                elevation_button(&mut h, button, false);
                h.run();
                assert_eq!(
                    h.state().session.revision(),
                    revision + 1,
                    "{scale}x / {label}"
                );
                assert_eq!(h.state().session.elevation.tenths(), -6);
                assert_eq!(
                    selected(h.state()),
                    Some(crate::inspect::Target::Tile(NodeId(1)))
                );
                assert!(h.state_mut().session.undo());
            }
        }
    }

    #[test]
    fn unfinished_preedit_blocks_inspector_press_and_matching_release() {
        use egui::ImeEvent;
        for split in [false, true] {
            for deferred in [false, true] {
                for label in ["Set start here", "Smooth uphill"] {
                    let root = tempfile::tempdir().unwrap();
                    let mut h = elevation_harness(root.path(), 1.);
                    let session = &mut h.state_mut().session;
                    session.begin_stroke((0.5, 0.5));
                    assert!(session.finish_stroke().unwrap());
                    session.elevation = Elevation::from_level(1);
                    session.begin_stroke((1.5, 0.5));
                    assert!(session.finish_stroke().unwrap());
                    session.elevation = Elevation::from_level(0);
                    let revision = session.revision();
                    h.run();
                    h.get_by_label("Outliner").click();
                    h.run();
                    h.get_by_label("Tile Space #1   (0, 0)").click();
                    h.run();
                    if deferred {
                        h.ctx
                            .options_mut(|options| options.max_passes = 1.try_into().unwrap());
                        let pos = h.get_by_role(Role::SpinButton).rect().center();
                        h.event(egui::Event::PointerMoved(pos));
                        h.run();
                        elevation_button(&mut h, pos, true);
                        elevation_button(&mut h, pos, false);
                    } else {
                        h.get_by_role(Role::SpinButton).click();
                        h.run();
                    }
                    h.input_mut()
                        .events
                        .push(egui::Event::Ime(ImeEvent::Preedit {
                            text: "0.5".into(),
                            active_range_chars: None,
                        }));
                    h.step();
                    if !deferred {
                        h.run();
                    }
                    let button = h.get_by_label(label).rect().center();
                    elevation_button(&mut h, button, true);
                    if split {
                        h.step();
                    }
                    h.input_mut()
                        .events
                        .push(egui::Event::Ime(ImeEvent::Commit("0.8".into())));
                    if split {
                        h.step();
                        assert_eq!(h.state().session.revision(), revision);
                    }
                    elevation_button(&mut h, button, false);
                    h.run();
                    let case = format!("{label}, split={split}, deferred={deferred}");
                    assert_eq!(h.state().session.revision(), revision, "{case}");
                    assert_eq!(
                        h.state().session.elevation,
                        Elevation::from_level(0),
                        "{case}"
                    );
                    assert_eq!(
                        h.state().canvas.inspection.current(&h.state().session),
                        Some(crate::inspect::Target::Tile(bdrpg::dungeon::NodeId(1))),
                        "{case}"
                    );
                    begin_elevation_input(&mut h, "-0.06");
                    let button = h.get_by_label(label).rect().center();
                    elevation_button(&mut h, button, true);
                    if split {
                        h.step();
                    }
                    elevation_button(&mut h, button, false);
                    h.run();
                    assert_eq!(h.state().session.elevation.tenths(), -6, "{case}");
                    assert_eq!(h.state().session.revision(), revision + 1, "{case}");
                    assert!(h.state_mut().session.undo(), "{case}");
                }
            }
        }
    }

    #[test]
    fn floor_fresh_ime_after_an_ordinary_caret_click_uses_that_caret() {
        use egui::ImeEvent;
        for split in [false, true] {
            for preedit in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), 1.);
                begin_elevation_input(&mut h, "0.3");
                h.run();
                let rect = h.get_by_role(Role::SpinButton).rect();
                let pos = egui::pos2(rect.right() - 2.0, rect.center().y);
                h.event(egui::Event::PointerMoved(pos));
                h.run();
                elevation_button(&mut h, pos, true);
                if split {
                    h.step();
                }
                elevation_button(&mut h, pos, false);
                if split {
                    h.step();
                }
                let mut events = vec![egui::Event::Ime(ImeEvent::Preedit {
                    text: String::new(),
                    active_range_chars: None,
                })];
                if preedit {
                    events.push(egui::Event::Ime(ImeEvent::Preedit {
                        text: "7".into(),
                        active_range_chars: None,
                    }));
                }
                events.push(egui::Event::Ime(ImeEvent::Commit("5".into())));
                for event in events {
                    h.input_mut().events.push(event);
                    if split {
                        h.step();
                    }
                }
                if !split {
                    h.step();
                }
                h.run();
                let pos = tile_center(&h, 0, 0);
                elevation_button(&mut h, pos, true);
                elevation_button(&mut h, pos, false);
                h.run();
                let level = Elevation::from_tenths(35).unwrap();
                assert_eq!(
                    h.state().session.elevation,
                    level,
                    "split={split}, preedit={preedit}"
                );
                assert!(h
                    .state()
                    .session
                    .map()
                    .dungeon()
                    .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
                    .is_some());
                assert_eq!(h.state().session.revision(), 1);
            }
        }
    }

    #[test]
    fn unfinished_preedit_blocks_fill_until_a_fresh_gesture() {
        use egui::ImeEvent;
        for deferred in [false, true] {
            for split in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), 1.);
                let session = &mut h.state_mut().session;
                for point in [(-0.5, 0.5), (1.5, 0.5), (0.5, -0.5), (0.5, 1.5)] {
                    session.begin_stroke(point);
                    assert!(session.finish_stroke().unwrap());
                }
                session.tool = Tool::Fill;
                let revision = session.revision();
                h.run();
                if deferred {
                    h.ctx
                        .options_mut(|options| options.max_passes = 1.try_into().unwrap());
                    let pos = h.get_by_role(Role::SpinButton).rect().center();
                    h.event(egui::Event::PointerMoved(pos));
                    h.run();
                    elevation_button(&mut h, pos, true);
                    elevation_button(&mut h, pos, false);
                } else {
                    h.get_by_role(Role::SpinButton).click();
                    h.run();
                }
                h.input_mut()
                    .events
                    .push(egui::Event::Ime(ImeEvent::Preedit {
                        text: "0.5".into(),
                        active_range_chars: None,
                    }));
                h.step();
                if !deferred {
                    h.run();
                }
                let pos = tile_center(&h, 0, 0);
                let cell = bdrpg::spatial::Cell::new(0, 0, 0);
                elevation_button(&mut h, pos, true);
                if split {
                    h.step();
                }
                h.input_mut()
                    .events
                    .push(egui::Event::Ime(ImeEvent::Commit("0.8".into())));
                if split {
                    h.step();
                    assert_eq!(h.state().session.revision(), revision);
                }
                elevation_button(&mut h, pos, false);
                h.run();
                let case = format!("split={split}, deferred={deferred}");
                assert_eq!(h.state().session.revision(), revision, "{case}");
                assert!(
                    h.state().session.map().dungeon().at(cell).is_none(),
                    "{case}"
                );
                elevation_button(&mut h, pos, true);
                elevation_button(&mut h, pos, false);
                h.run();
                assert_eq!(h.state().session.revision(), revision + 1, "{case}");
                assert!(
                    h.state().session.map().dungeon().at(cell).is_some(),
                    "{case}"
                );
            }
        }
    }

    #[test]
    fn paint_elevation_blur_keeps_exact_boundary_and_erase_targets() {
        use bdrpg::dungeon::BoundaryKind;
        use bdrpg::spatial::{Cell, Side};
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), 1.5);
        let old = Elevation::from_level(0);
        let upper = "0.6".parse().unwrap();
        let ordinary = Cell::new(0, 0, 0);
        let raised = Cell {
            level: upper,
            ..ordinary
        };
        let session = &mut h.state_mut().session;
        session.elevation = old;
        session.begin_stroke((0.5, 0.5));
        assert!(session.finish_stroke().unwrap());
        crate::authored_fixture::add_exact_stack_floor(session, ordinary, upper);
        let wall = session.map().dungeon().boundaries()[&ordinary.edge(Side::East)];
        assert_eq!(wall.kind, BoundaryKind::Wall);
        // The lower wall was automatically placed, while the raised floor was
        // pasted without new walls. A typed height selects only the raised side.
        h.run();

        for (tool, expected) in [
            (Tool::Wall, Some(BoundaryKind::Wall)),
            (Tool::Door, Some(BoundaryKind::Door)),
            (Tool::Opening, Some(BoundaryKind::Opening)),
            (Tool::Clear, None),
            (Tool::Erase, None),
        ] {
            h.state_mut().session.elevation = old;
            h.state_mut().session.tool = tool;
            h.run();
            begin_elevation_input(&mut h, "0.06");
            let pos = tile_center(&h, 0, 0) + vec2(16., 0.);
            elevation_button(&mut h, pos, true);
            h.run();
            elevation_button(&mut h, pos, false);
            h.run();
            let session = &h.state().session;
            let dungeon = session.map().dungeon();
            assert_eq!(session.tool, tool);
            assert_eq!(session.elevation, upper);
            assert!(dungeon.at(ordinary).is_some());
            assert_eq!(dungeon.at(raised).is_some(), tool != Tool::Erase);
            assert_eq!(dungeon.boundaries()[&ordinary.edge(Side::East)], wall);
            assert_eq!(
                dungeon
                    .boundaries()
                    .get(&raised.edge(Side::East))
                    .map(|b| b.kind),
                expected,
                "{tool:?}"
            );
        }
    }

    #[test]
    fn paint_elevation_escape_discards_draft_without_forwarding_a_batched_press() {
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), 1.5);
        begin_elevation_input(&mut h, "0.06");
        h.run();
        for pressed in [true, false] {
            h.input_mut().events.push(egui::Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        }
        let pos = tile_center(&h, 0, 0);
        elevation_button(&mut h, pos, true);
        elevation_button(&mut h, pos, false);
        h.run();
        assert_eq!(h.state().session.elevation, Elevation::from_level(0));
        assert!(!h.state().session.unsaved());
        assert!(!h.state().session.can_undo());
        elevation_button(&mut h, pos, true);
        elevation_button(&mut h, pos, false);
        h.run();
        assert!(h
            .state()
            .session
            .map()
            .dungeon()
            .at(bdrpg::spatial::Cell::new(0, 0, 0))
            .is_some());
    }

    fn elevation_keys(h: &mut Harness<'_, Editor>, keys: &[Key]) {
        h.input_mut().events.extend(keys.iter().flat_map(|&key| {
            [true, false].map(move |pressed| egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            })
        }));
    }

    fn elevation_select_all(h: &mut Harness<'_, Editor>) {
        h.input_mut()
            .events
            .extend([true, false].map(|pressed| egui::Event::Key {
                key: Key::A,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::CTRL | egui::Modifiers::COMMAND,
            }));
    }

    fn ordered_draft(
        h: &mut Harness<'_, Editor>,
        split: bool,
        actions: impl FnOnce(&mut Harness<'_, Editor>),
    ) {
        actions(h);
        if split {
            h.step();
        }
    }

    #[test]
    fn paint_elevation_ordered_replacement_uses_the_following_text_for_floor_and_fill() {
        use bdrpg::spatial::Cell;
        for (scale, split, fill, paste, after) in [
            (1., false, false, false, false),
            (1.5, false, false, true, true),
            (1., true, false, true, false),
            (1.5, true, false, false, true),
            (1., false, true, true, false),
            (1.5, false, true, false, false),
            (1.5, true, true, false, false),
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            let (replacement, ticks) = if fill {
                ("-0.06", -6)
            } else {
                ("0.60", 60 + 10 * i32::from(after))
            };
            let target = Elevation::from_tenths(ticks).unwrap();
            let revision = if fill {
                let s = &mut h.state_mut().session;
                s.elevation = target;
                for z in -1..=1 {
                    for x in -1..=1 {
                        if (x, z) != (0, 0) {
                            s.begin_stroke((x as f32 + 0.5, z as f32 + 0.5));
                            assert!(s.finish_stroke().unwrap());
                        }
                    }
                }
                s.elevation = Elevation::from_level(0);
                s.tool = Tool::Fill;
                s.revision()
            } else {
                0
            };
            h.run();
            begin_elevation_input(&mut h, "0.31");
            h.run();
            ordered_draft(&mut h, split, |h| elevation_keys(h, &[Key::ArrowUp]));
            ordered_draft(&mut h, split, elevation_select_all);
            ordered_draft(&mut h, split, |h| {
                h.input_mut().events.push(if paste {
                    egui::Event::Paste(replacement.into())
                } else {
                    egui::Event::Text(replacement.into())
                });
            });
            if after {
                elevation_keys(&mut h, &[Key::ArrowUp]);
            }
            let pos = tile_center(&h, 0, 0);
            elevation_button(&mut h, pos, true);
            elevation_button(&mut h, pos, false);
            h.run();

            let cell = Cell {
                x: 0,
                z: 0,
                level: target,
            };
            let s = &mut h.state_mut().session;
            assert_eq!(
                s.elevation, target,
                "{scale}× split={split} fill={fill} paste={paste} after={after}"
            );
            assert!(s.map().dungeon().at(cell).is_some());
            assert_eq!(s.revision(), revision + 1);
            assert!(s.undo());
            assert!(s.map().dungeon().at(cell).is_none());
            assert!(s.redo());
            assert!(s.map().dungeon().at(cell).is_some());
        }
    }

    #[test]
    fn paint_elevation_ordered_partial_edit_observes_the_nudged_digits() {
        use bdrpg::spatial::Cell;
        for scale in [1., 1.5] {
            for (split, initial_settled) in [(true, true), (false, true), (false, false)] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), scale);
                begin_elevation_input(&mut h, "0.91");
                if initial_settled {
                    h.run();
                }
                ordered_draft(&mut h, split, |h| elevation_keys(h, &[Key::ArrowUp]));
                ordered_draft(&mut h, split, |h| elevation_keys(h, &[Key::Backspace]));
                ordered_draft(&mut h, split, |h| {
                    h.input_mut().events.push(egui::Event::Text("1".into()));
                });
                let pos = tile_center(&h, 0, 0);
                elevation_button(&mut h, pos, true);
                elevation_button(&mut h, pos, false);
                h.run();
                let s = &h.state().session;
                assert_eq!(
                    s.elevation.tenths(),
                    110,
                    "{scale}× split={split}, initial settled={initial_settled}"
                );
                assert_eq!(s.revision(), 1);
                assert!(s
                    .map()
                    .dungeon()
                    .at(Cell {
                        x: 0,
                        z: 0,
                        level: s.elevation
                    })
                    .is_some());
            }
        }
    }

    fn elevation_modified_key(h: &mut Harness<'_, Editor>, key: Key, mods: egui::Modifiers) {
        h.input_mut()
            .events
            .extend([true, false].map(|pressed| egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: mods,
            }));
    }

    fn expect_resized_elevation(
        initial: Option<&str>,
        ticks: i32,
        fill: bool,
        edits: impl Fn(&mut Harness<'_, Editor>, bool),
    ) {
        for scale in [1., 1.5] {
            for (split, delayed) in [(false, false), (false, true), (true, true)] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), scale);
                let target = Elevation::from_tenths(ticks).unwrap();
                let start = if fill {
                    let session = &mut h.state_mut().session;
                    session.elevation = target;
                    for z in -1..=1 {
                        for x in -1..=1 {
                            if (x, z) != (0, 0) {
                                session.begin_stroke((x as f32 + 0.5, z as f32 + 0.5));
                                assert!(session.finish_stroke().unwrap());
                            }
                        }
                    }
                    session.elevation = Elevation::from_level(0);
                    session.tool = Tool::Fill;
                    session.revision()
                } else {
                    0
                };
                h.run();
                if let Some(text) = initial {
                    begin_elevation_input(&mut h, text);
                } else {
                    h.get_by_role(Role::SpinButton).click();
                }
                h.run();

                let case = format!(
                    "{scale}× {initial:?} → {ticks} ticks, split={split}, delayed={delayed}, fill={fill}"
                );
                edits(&mut h, split);
                if delayed {
                    h.run();
                    let spinner = h.get_by_role(Role::SpinButton);
                    let displayed = spinner.accesskit_node().value().unwrap().replace('−', "-");
                    assert_eq!(
                        displayed.parse::<f64>(),
                        Ok(f64::from(ticks) / 100.),
                        "{case}: {displayed}"
                    );
                }
                assert_eq!(h.state().session.revision(), start, "{case}");
                let pos = tile_center(&h, 0, 0);
                elevation_button(&mut h, pos, true);
                if split {
                    h.step();
                }
                elevation_button(&mut h, pos, false);
                h.run();

                let cell = bdrpg::spatial::Cell {
                    x: 0,
                    z: 0,
                    level: target,
                };
                let s = &mut h.state_mut().session;
                assert_eq!(s.elevation, target, "{case}");
                let id = s.map().dungeon().at(cell).expect(&case);
                assert_eq!(id.0, if fill { 9 } else { 1 }, "{case}");
                assert_eq!(s.revision(), start + 1, "{case}");
                assert!(s.undo());
                assert!(s.map().dungeon().at(cell).is_none(), "{case}");
                assert!(s.redo());
                assert_eq!(s.map().dungeon().at(cell), Some(id), "{case}");
            }
        }
    }

    #[test]
    fn paint_elevation_nudge_preserves_initial_selection_when_sign_appears() {
        expect_resized_elevation(None, 100, false, |h, split| {
            ordered_draft(h, split, |h| elevation_keys(h, &[Key::ArrowDown]));
            h.input_mut().events.push(egui::Event::Text("1".into()));
        });
    }

    #[test]
    fn paint_elevation_nudge_resizes_whole_selection_in_both_directions() {
        for (initial, arrows, replacement, expected) in [
            ("1", &[Key::ArrowUp][..], "0.6", 60),
            ("0.0", &[Key::ArrowDown][..], "1", 100),
            ("0.91", &[Key::ArrowUp][..], "1.2", 120),
            ("−0.91", &[Key::ArrowDown][..], "1", 100),
            ("1.00", &[Key::ArrowDown][..], "0.81", 81),
            ("−0.1", &[Key::ArrowUp][..], "0.2", 20),
            ("01.0", &[Key::ArrowDown, Key::ArrowUp][..], "1", 100),
        ] {
            for reverse in [false, true] {
                expect_resized_elevation(Some(initial), expected, false, |h, split| {
                    ordered_draft(h, split, |h| {
                        if reverse {
                            elevation_keys(h, &[Key::End]);
                            elevation_modified_key(h, Key::Home, egui::Modifiers::SHIFT);
                        } else {
                            elevation_select_all(h);
                        }
                    });
                    for &key in arrows {
                        ordered_draft(h, split, |h| elevation_keys(h, &[key]));
                    }
                    h.input_mut().events.push(if reverse {
                        egui::Event::Paste(replacement.into())
                    } else {
                        egui::Event::Text(replacement.into())
                    });
                });
            }
        }
    }

    #[test]
    fn paint_elevation_nudge_keeps_end_caret_through_carry_and_sign_changes() {
        for (initial, key, replacement, expected) in [
            ("0.91", Key::ArrowUp, "1", 110),
            ("0.0", Key::ArrowDown, "4", -40),
            ("−0.91", Key::ArrowDown, "1", -110),
            ("1.01", Key::ArrowDown, "2", 120),
            ("−0.1", Key::ArrowUp, "4", 40),
        ] {
            expect_resized_elevation(Some(initial), expected, false, |h, split| {
                ordered_draft(h, split, |h| elevation_keys(h, &[key]));
                ordered_draft(h, split, |h| elevation_keys(h, &[Key::Backspace]));
                h.input_mut()
                    .events
                    .push(egui::Event::Text(replacement.into()));
            });
        }
    }

    #[test]
    fn paint_elevation_nudge_preserves_start_and_place_value_carets() {
        for (initial, arrow, movement, delete, text, expected) in [
            ("0.0", Key::ArrowDown, &[Key::Home][..], Key::Delete, "", 10),
            (
                "0.0",
                Key::ArrowDown,
                &[Key::ArrowLeft][..],
                Key::Delete,
                "4",
                -40,
            ),
            (
                "0.91",
                Key::ArrowUp,
                &[Key::ArrowLeft][..],
                Key::Delete,
                "1",
                101,
            ),
            (
                "1.01",
                Key::ArrowDown,
                &[Key::ArrowLeft][..],
                Key::Backspace,
                "1",
                110,
            ),
        ] {
            expect_resized_elevation(Some(initial), expected, false, |h, split| {
                ordered_draft(h, split, |h| elevation_keys(h, movement));
                ordered_draft(h, split, |h| elevation_keys(h, &[arrow]));
                ordered_draft(h, split, |h| elevation_keys(h, &[delete]));
                if !text.is_empty() {
                    h.input_mut().events.push(egui::Event::Text(text.into()));
                }
            });
        }
    }

    #[test]
    fn paint_elevation_nudge_keeps_directed_selection_for_first_fill() {
        for reverse in [false, true] {
            expect_resized_elevation(Some("0.1"), -6, true, |h, split| {
                ordered_draft(h, split, |h| {
                    if reverse {
                        elevation_modified_key(h, Key::Home, egui::Modifiers::SHIFT);
                    } else {
                        elevation_select_all(h);
                    }
                });
                for _ in 0..2 {
                    ordered_draft(h, split, |h| elevation_keys(h, &[Key::ArrowDown]));
                }
                if reverse {
                    // Move the active (left) edge right by one; keep the new minus sign.
                    ordered_draft(h, split, |h| {
                        elevation_modified_key(h, Key::ArrowRight, egui::Modifiers::SHIFT)
                    });
                }
                h.input_mut().events.push(egui::Event::Text(
                    if reverse { "0.06" } else { "−0.06" }.into(),
                ));
            });
        }
    }

    #[test]
    fn paint_elevation_tab_commits_only_the_preceding_edits() {
        for mods in [egui::Modifiers::NONE, egui::Modifiers::SHIFT] {
            for (up, replacement, after, ticks) in [
                (true, None, false, 40),
                (true, Some("0.60"), false, 60),
                (false, Some("0.6"), false, 60),
                (false, None, true, 31),
            ] {
                expect_resized_elevation(Some("0.31"), ticks, false, |h, split| {
                    if up {
                        ordered_draft(h, split, |h| elevation_keys(h, &[Key::ArrowUp]));
                    }
                    if let Some(text) = replacement {
                        ordered_draft(h, split, elevation_select_all);
                        ordered_draft(h, split, |h| {
                            h.input_mut().events.push(egui::Event::Text(text.into()))
                        });
                    }
                    ordered_draft(h, split, |h| elevation_modified_key(h, Key::Tab, mods));
                    if after {
                        elevation_keys(h, &[Key::ArrowUp]);
                    }
                });
            }
        }
    }

    #[test]
    fn paint_elevation_tab_activates_exterior_walls_only_after_navigation() {
        for scale in [1., 1.5] {
            for split in [true, false] {
                for key in [Key::Space, Key::Enter] {
                    for after in [true, false] {
                        let root = tempfile::tempdir().unwrap();
                        let mut h = elevation_harness(root.path(), scale);
                        begin_elevation_input(&mut h, "0.31");
                        h.run();
                        let walls = h.state().session.map().dungeon().exterior_walls();
                        let activate = |h: &mut Harness<'_, Editor>| {
                            if key == Key::Space {
                                h.input_mut().events.push(egui::Event::Text(" ".into()));
                            }
                            elevation_keys(h, &[key]);
                        };
                        if after {
                            ordered_draft(&mut h, split, |h| elevation_keys(h, &[Key::Tab]));
                            activate(&mut h);
                        } else {
                            ordered_draft(&mut h, split, activate);
                            elevation_keys(&mut h, &[Key::Tab]);
                        }
                        h.run();

                        let case = format!("{scale}× {key:?} after Tab={after} split={split}");
                        assert!(!h.get_by_role(Role::SpinButton).is_focused(), "{case}");
                        if after || !split || key == Key::Space {
                            assert!(h.get_by_label("Auto Wall").is_focused(), "{case}");
                        }
                        let s = &mut h.state_mut().session;
                        assert_eq!(s.elevation.tenths(), 31, "{case}");
                        assert!(s.map().dungeon().floors().is_empty(), "{case}");
                        assert_eq!(s.map().dungeon().exterior_walls(), walls ^ after, "{case}");
                        assert_eq!(s.revision(), u64::from(after), "{case}");
                        assert_eq!(s.undo(), after, "{case}");
                        assert_eq!(s.map().dungeon().exterior_walls(), walls, "{case}");
                        assert_eq!(s.redo(), after, "{case}");
                        assert_eq!(s.map().dungeon().exterior_walls(), walls ^ after, "{case}");
                    }
                }
            }
        }
    }

    #[test]
    fn auto_wall_activation_cancels_held_stroke_and_blocks_new_press_in_the_pass() {
        use bdrpg::spatial::Cell;

        for scale in [1., 1.5] {
            for (batch_release, new_press) in [(false, false), (true, false), (true, true)] {
                let case =
                    format!("{scale}×: batch_release={batch_release}, new_press={new_press}");
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), scale);
                let exterior = h.state().session.map().dungeon().exterior_walls();
                begin_elevation_input(&mut h, "0");
                h.run();
                elevation_keys(&mut h, &[Key::Tab]);
                h.run();
                assert!(h.get_by_label("Auto Wall").is_focused(), "{case}");
                assert_eq!(h.state().session.revision(), 0, "{case}");

                let start = tile_center(&h, 0, 0);
                let end = tile_center(&h, 1, 0);
                let next = tile_center(&h, 2, 0);
                elevation_button(&mut h, start, true);
                h.step();
                h.input_mut().events.push(egui::Event::PointerMoved(end));
                h.step();
                assert!(h.ctx.input(|i| i.pointer.primary_down()), "{case}");
                assert!(h.get_by_label("Auto Wall").is_focused(), "{case}");
                let s = &h.state().session;
                assert_eq!(s.stroke().unwrap().cells(), [(0, 0), (1, 0)], "{case}");
                assert!(s.map().dungeon().floors().is_empty(), "{case}");
                assert_eq!(s.revision(), 0, "{case}");

                h.input_mut().events.push(egui::Event::Text(" ".into()));
                elevation_keys(&mut h, &[Key::Space]);
                if batch_release {
                    elevation_button(&mut h, end, false);
                }
                if new_press {
                    // Even a later real press in this same pass belongs to the
                    // input before the accepted setting change.
                    elevation_button(&mut h, next, true);
                }
                h.step();
                let s = &h.state().session;
                assert_eq!(s.map().dungeon().exterior_walls(), !exterior, "{case}");
                assert!(s.stroke().is_none(), "{case}");
                assert!(s.map().dungeon().floors().is_empty(), "{case}");
                assert_eq!(s.revision(), 1, "{case}");

                if !batch_release || new_press {
                    elevation_button(&mut h, if new_press { next } else { end }, false);
                }
                h.run();
                {
                    let s = &mut h.state_mut().session;
                    assert_eq!(s.map().dungeon().exterior_walls(), !exterior, "{case}");
                    assert!(s.stroke().is_none(), "{case}");
                    assert!(s.map().dungeon().floors().is_empty(), "{case}");
                    assert_eq!(s.revision(), 1, "{case}");
                    assert_eq!(s.map().retained_undo_depth(), 1, "{case}");
                    assert!(s.undo(), "{case}");
                    assert_eq!(s.map().dungeon().exterior_walls(), exterior, "{case}");
                    assert!(s.map().dungeon().floors().is_empty(), "{case}");
                    assert_eq!(s.revision(), 0, "{case}");
                    assert!(!s.can_undo(), "{case}");
                    assert!(s.redo(), "{case}");
                    assert_eq!(s.map().dungeon().exterior_walls(), !exterior, "{case}");
                    assert!(s.map().dungeon().floors().is_empty(), "{case}");
                    assert_eq!(s.revision(), 1, "{case}");
                    assert!(!s.can_redo(), "{case}");
                }

                // A genuinely new click uses the changed setting and commits once.
                h.run();
                let next = tile_center(&h, 2, 0);
                elevation_button(&mut h, next, true);
                elevation_button(&mut h, next, false);
                h.run();
                let s = &mut h.state_mut().session;
                assert!(s.map().dungeon().at(Cell::new(2, 0, 0)).is_some(), "{case}");
                assert_eq!(s.map().dungeon().floors().len(), 1, "{case}");
                assert_eq!(s.map().dungeon().exterior_walls(), !exterior, "{case}");
                assert_eq!(s.revision(), 2, "{case}");
                assert_eq!(s.map().retained_undo_depth(), 2, "{case}");
                assert!(s.undo(), "{case}");
                assert!(s.map().dungeon().floors().is_empty(), "{case}");
                assert_eq!(s.map().dungeon().exterior_walls(), !exterior, "{case}");
                assert_eq!(s.revision(), 1, "{case}");
            }
        }
    }

    #[test]
    fn paint_elevation_tab_uses_the_submitted_edits_for_floor_and_fill() {
        for mods in [egui::Modifiers::NONE, egui::Modifiers::SHIFT] {
            for (replacement, ticks) in [(None, 40), (Some("0.6"), 60), (Some("-0.06"), -6)] {
                expect_resized_elevation(Some("0.31"), ticks, ticks == -6, |h, split| {
                    if let Some(text) = replacement {
                        ordered_draft(h, split, elevation_select_all);
                        ordered_draft(h, split, |h| {
                            h.input_mut().events.push(egui::Event::Text(text.into()))
                        });
                    } else {
                        ordered_draft(h, split, |h| elevation_keys(h, &[Key::ArrowUp]));
                    }
                    ordered_draft(h, split, |h| elevation_keys(h, &[Key::Enter]));
                    elevation_modified_key(h, Key::Tab, mods);
                });
            }
        }
    }

    #[test]
    fn raw_window_floor_terminal_and_first_paint_match_ordered_oracle() {
        use crate::input::{
            delivered_window_events, raw_commit, raw_move, raw_preedit, raw_primary,
        };
        use egui::ImeEvent;

        for deferred in [false, true] {
            for click_first in [false, true] {
                for empty in [false, true] {
                    let mut outcomes = Vec::new();
                    for raw in [false, true] {
                        let root = tempfile::tempdir().unwrap();
                        let mut h = elevation_harness(root.path(), 1.);
                        if deferred {
                            h.ctx
                                .options_mut(|options| options.max_passes = 1.try_into().unwrap());
                            let pos = h.get_by_role(Role::SpinButton).rect().center();
                            h.event(egui::Event::PointerMoved(pos));
                            h.run();
                            elevation_button(&mut h, pos, true);
                            elevation_button(&mut h, pos, false);
                            h.input_mut().events.push(egui::Event::Text("0.3".into()));
                        } else {
                            begin_elevation_input(&mut h, "0.3");
                            h.run();
                        }
                        elevation_select_all(&mut h);
                        h.input_mut()
                            .events
                            .push(egui::Event::Ime(ImeEvent::Preedit {
                                text: "0.7".into(),
                                active_range_chars: None,
                            }));
                        h.step();
                        if !deferred {
                            h.run();
                        }
                        let pos = tile_center(&h, 0, 0);
                        let events = if raw {
                            delivered_window_events(|window| {
                                let mut events = vec![raw_move(window, pos)];
                                let click = [raw_primary(window, true), raw_primary(window, false)];
                                let mut terminal = Vec::new();
                                if empty {
                                    terminal.push(raw_preedit(window, ""));
                                }
                                terminal.push(raw_commit(window, "0.5"));
                                if click_first {
                                    events.extend(click);
                                    events.extend(terminal);
                                } else {
                                    events.extend(terminal);
                                    events.extend(click);
                                }
                                events
                            })
                        } else {
                            let mut events = vec![egui::Event::PointerMoved(pos)];
                            let click = [true, false].map(|pressed| egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            });
                            let mut terminal = Vec::new();
                            if empty {
                                terminal.push(egui::Event::Ime(ImeEvent::Preedit {
                                    text: String::new(),
                                    active_range_chars: None,
                                }));
                            }
                            terminal.push(egui::Event::Ime(ImeEvent::Commit("0.5".into())));
                            if click_first {
                                events.extend(click);
                                events.extend(terminal);
                            } else {
                                events.extend(terminal);
                                events.extend(click);
                            }
                            events
                        };
                        h.input_mut().events.extend(events);
                        h.step();
                        h.run();
                        let session = &h.state().session;
                        let level = Elevation::from_tenths(50).unwrap();
                        outcomes.push((
                            session.elevation.tenths(),
                            session.revision(),
                            session
                                .map()
                                .dungeon()
                                .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
                                .is_some(),
                        ));
                    }
                    let case =
                        format!("deferred={deferred}, click_first={click_first}, empty={empty}");
                    assert_eq!(outcomes[1], outcomes[0], "{case}: raw vs ordered egui");
                    if !click_first {
                        assert_eq!(outcomes[0], (50, 1, true), "{case}");
                    } else {
                        assert_eq!(
                            outcomes[0],
                            (0, 0, false),
                            "{case}: no authored interrupted candidate"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn raw_window_ime_and_nudge_order_reaches_first_floor_paint() {
        use crate::input::{delivered_window_events, raw_commit, raw_key};
        use bevy::input::keyboard::{Key as NativeKey, KeyCode};

        for reverse in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), 1.);
            h.get_by_role(Role::SpinButton).click();
            h.run();
            let events = delivered_window_events(|window| {
                let commit = raw_commit(window, "0.5");
                let up = raw_key(window, KeyCode::ArrowUp, NativeKey::ArrowUp);
                if reverse {
                    vec![up, commit]
                } else {
                    vec![commit, up]
                }
            });
            h.input_mut().events.extend(events);
            h.step();
            h.run();
            assert_eq!(h.state().session.revision(), 0, "reverse={reverse}");
            let pos = tile_center(&h, 0, 0);
            elevation_button(&mut h, pos, true);
            elevation_button(&mut h, pos, false);
            h.run();
            let level = Elevation::from_tenths(if reverse { 50 } else { 60 }).unwrap();
            assert_eq!(h.state().session.elevation, level, "reverse={reverse}");
            assert!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
                    .is_some(),
                "reverse={reverse}"
            );
            assert_eq!(h.state().session.revision(), 1);
        }
    }

    #[test]
    fn caret_keys_during_preedit_cannot_change_the_first_painted_height() {
        for split in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), 1.);
            let field = h.get_by_role(Role::SpinButton).rect().center();
            h.event(egui::Event::PointerMoved(field));
            h.run();
            elevation_button(&mut h, field, true);
            elevation_button(&mut h, field, false);
            h.step();
            h.input_mut()
                .events
                .push(egui::Event::Ime(egui::ImeEvent::Preedit {
                    text: "1".into(),
                    active_range_chars: None,
                }));
            elevation_keys(&mut h, &[Key::ArrowRight]);
            if split {
                h.step();
                assert!(h.get_by_role(Role::SpinButton).is_focused());
            }
            h.input_mut()
                .events
                .push(egui::Event::Ime(egui::ImeEvent::Commit("0.5".into())));
            elevation_keys(&mut h, &[Key::ArrowUp]);
            h.step();
            h.run();
            assert_eq!(h.state().session.revision(), 0);
            let pos = tile_center(&h, 0, 0);
            elevation_button(&mut h, pos, true);
            elevation_button(&mut h, pos, false);
            h.run();
            let level = Elevation::from_tenths(60).unwrap();
            assert!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
                    .is_some(),
                "split={split}"
            );
            assert_eq!(h.state().session.revision(), 1);
        }
    }

    #[test]
    fn arrow_after_tab_keeps_the_elevation_focus_target() {
        for settled in [true, false] {
            for reverse in [true, false] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), 1.);
                let field = h.get_by_role(Role::SpinButton).rect().center();
                h.event(egui::Event::PointerMoved(field));
                h.run();
                elevation_button(&mut h, field, true);
                elevation_button(&mut h, field, false);
                h.step();
                if settled {
                    h.run();
                }
                let before = h.state().session.map().dungeon().exterior_walls();
                h.input_mut()
                    .events
                    .push(egui::Event::Ime(egui::ImeEvent::Commit("0.5".into())));
                let mods = if reverse {
                    egui::Modifiers::SHIFT
                } else {
                    egui::Modifiers::NONE
                };
                elevation_modified_key(&mut h, Key::Tab, mods);
                elevation_keys(&mut h, &[Key::ArrowUp, Key::Space]);
                h.step();
                h.run();
                let target = if reverse { "Zoom out" } else { "Auto Wall" };
                assert!(
                    h.get_by_label(target).is_focused(),
                    "{target}, settled={settled}"
                );
                let session = &h.state().session;
                assert_eq!(
                    session.map().dungeon().exterior_walls(),
                    if reverse { before } else { !before }
                );
                assert_eq!(session.revision(), u64::from(!reverse));
                let level = Elevation::from_tenths(50).unwrap();
                assert_eq!(session.elevation, level);
                let pos = tile_center(&h, 0, 0);
                elevation_button(&mut h, pos, true);
                elevation_button(&mut h, pos, false);
                h.run();
                assert!(h
                    .state()
                    .session
                    .map()
                    .dungeon()
                    .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
                    .is_some());
            }
        }
    }

    #[test]
    fn raw_window_ime_tab_space_reaches_floor_successor_and_first_paint() {
        use crate::input::{delivered_window_events, raw_commit, raw_key};
        use bevy::input::keyboard::{Key as NativeKey, KeyCode};

        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), 1.);
        h.get_by_role(Role::SpinButton).click();
        h.run();
        let before = h.state().session.map().dungeon().exterior_walls();
        let events = delivered_window_events(|window| {
            vec![
                raw_commit(window, "0.5"),
                raw_key(window, KeyCode::Tab, NativeKey::Tab),
                raw_commit(window, "0.9"),
                raw_key(window, KeyCode::Space, NativeKey::Space),
            ]
        });
        h.input_mut().events.extend(events);
        h.step();
        h.run();
        let level = Elevation::from_tenths(50).unwrap();
        assert!(h.get_by_label("Auto Wall").is_focused());
        assert_eq!(h.state().session.map().dungeon().exterior_walls(), !before);
        assert_eq!(h.state().session.elevation, level);
        assert_eq!(
            h.state().session.revision(),
            1,
            "only the Auto Wall action authored"
        );
        h.get_by_role(Role::SpinButton).click();
        h.run();
        let pos = tile_center(&h, 0, 0);
        elevation_button(&mut h, pos, true);
        elevation_button(&mut h, pos, false);
        h.run();
        assert_eq!(
            h.state().session.elevation,
            level,
            "no stale suffix on refocus"
        );
        assert!(h
            .state()
            .session
            .map()
            .dungeon()
            .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
            .is_some());
        assert_eq!(h.state().session.revision(), 2);
    }

    #[test]
    fn paint_elevation_orders_ime_commits_nudges_and_tab_before_the_first_stroke() {
        use egui::ImeEvent;
        let ime = |s: &str| egui::Event::Ime(ImeEvent::Commit(s.into()));
        let preedit = |s: &str| {
            egui::Event::Ime(ImeEvent::Preedit {
                text: s.into(),
                active_range_chars: None,
            })
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for (events, ticks, leaving) in [
            (vec![ime("0.5"), key(Key::ArrowUp)], 60, false),
            (
                vec![egui::Event::Text("0.5".into()), key(Key::ArrowUp), ime("6")],
                66,
                false,
            ),
            (vec![key(Key::ArrowUp), key(Key::Tab), ime("0.5")], 10, true),
            (
                vec![preedit("0.5"), ime("0.5"), key(Key::ArrowUp)],
                60,
                false,
            ),
            (vec![ime(""), key(Key::ArrowUp)], 10, false),
            (vec![preedit("0.5"), key(Key::Enter), ime("0.7")], 0, true),
            (
                vec![
                    egui::Event::Text("0.5".into()),
                    key(Key::ArrowUp),
                    preedit("0.7"),
                    key(Key::Tab),
                ],
                60,
                true,
            ),
            (
                vec![
                    egui::Event::Text("0.3".into()),
                    preedit("0.5"),
                    key(Key::Enter),
                    ime("0.7"),
                ],
                30,
                true,
            ),
        ] {
            for split in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), 1.);
                h.get_by_role(Role::SpinButton).click();
                h.run();
                let case = format!("split={split}, {events:?}");
                for event in events.iter().cloned() {
                    h.input_mut().events.push(event);
                    if split {
                        h.step();
                    }
                }
                if !split {
                    h.step();
                }
                h.run();
                assert_eq!(
                    h.get_by_role(Role::SpinButton).is_focused(),
                    !leaving,
                    "{case}"
                );
                assert_eq!(h.state().session.revision(), 0, "{case}");
                let pos = tile_center(&h, 0, 0);
                elevation_button(&mut h, pos, true);
                elevation_button(&mut h, pos, false);
                h.run();
                let session = &h.state().session;
                let level = Elevation::from_tenths(ticks).unwrap();
                assert_eq!(session.elevation, level, "{case}");
                assert!(
                    session
                        .map()
                        .dungeon()
                        .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
                        .is_some(),
                    "{case}"
                );
                assert_eq!(session.revision(), 1, "{case}");
            }
        }
    }

    #[test]
    fn paint_elevation_new_preedit_retains_the_prior_native_commit() {
        use egui::ImeEvent;
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for split in [false, true] {
            for boundary in [Key::Tab, Key::Enter] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), 1.);
                h.get_by_role(Role::SpinButton).click();
                h.run();
                h.event(egui::Event::Ime(ImeEvent::Preedit {
                    text: "0.5".into(),
                    active_range_chars: None,
                }));
                h.run();
                for event in [
                    egui::Event::Ime(ImeEvent::Commit("0.5".into())),
                    egui::Event::Ime(ImeEvent::Preedit {
                        text: "0.7".into(),
                        active_range_chars: None,
                    }),
                    key(boundary),
                    egui::Event::Ime(ImeEvent::Commit("0.8".into())),
                ] {
                    h.input_mut().events.push(event);
                    if split {
                        h.step();
                    }
                }
                if !split {
                    h.step();
                }
                h.run();
                assert_eq!(
                    h.state().session.elevation.tenths(),
                    50,
                    "split={split} {boundary:?}"
                );
                assert_eq!(h.state().session.revision(), 0);
                let pos = tile_center(&h, 0, 0);
                elevation_button(&mut h, pos, true);
                elevation_button(&mut h, pos, false);
                h.run();
                assert_eq!(h.state().session.revision(), 1);
                assert!(h
                    .state()
                    .session
                    .map()
                    .dungeon()
                    .at(bdrpg::spatial::Cell {
                        x: 0,
                        z: 0,
                        level: Elevation::from_tenths(50).unwrap()
                    })
                    .is_some());
            }
        }
    }

    #[test]
    fn opening_floor_live_preedit_does_not_discard_the_closed_prefix_before_tab() {
        use egui::ImeEvent;
        for split in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), 1.);
            let pos = h.get_by_role(Role::SpinButton).rect().center();
            h.event(egui::Event::PointerMoved(pos));
            h.run();
            elevation_button(&mut h, pos, true);
            elevation_button(&mut h, pos, false);
            if split {
                h.step();
                h.run();
            }
            h.input_mut().events.push(egui::Event::Text("0.5".into()));
            elevation_keys(&mut h, &[Key::ArrowUp]);
            h.input_mut()
                .events
                .push(egui::Event::Ime(ImeEvent::Preedit {
                    text: "0.7".into(),
                    active_range_chars: None,
                }));
            elevation_keys(&mut h, &[Key::Tab]);
            h.input_mut()
                .events
                .push(egui::Event::Ime(ImeEvent::Commit("0.8".into())));
            h.step();
            h.run();
            assert_eq!(h.state().session.elevation.tenths(), 60, "split={split}");
            assert_eq!(h.state().session.revision(), 0);
            assert!(!h.get_by_role(Role::SpinButton).is_focused());
        }
    }

    #[test]
    fn paint_elevation_live_preedit_never_becomes_an_authored_height() {
        use egui::ImeEvent;
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), 1.);
        begin_elevation_input(&mut h, "0.3");
        h.run();
        elevation_select_all(&mut h);
        h.input_mut()
            .events
            .push(egui::Event::Ime(ImeEvent::Preedit {
                text: "0.5".into(),
                active_range_chars: None,
            }));
        h.step();
        h.run();
        assert_eq!(h.state().session.revision(), 0);
        assert_eq!(h.state().session.elevation, Elevation::from_level(0));
        let pos = tile_center(&h, 0, 0);
        elevation_button(&mut h, pos, true);
        elevation_button(&mut h, pos, false);
        h.run();
        assert_eq!(h.state().session.revision(), 0);
        assert!(h.state().session.map().dungeon().floors().is_empty());
        assert_eq!(h.state().session.elevation, Elevation::from_level(0));
    }

    #[test]
    fn floor_same_field_pointer_interrupts_preedit_before_paint() {
        use egui::ImeEvent;
        for split in [false, true] {
            for terminal in [
                ImeEvent::Preedit {
                    text: String::new(),
                    active_range_chars: None,
                },
                ImeEvent::Commit("0.7".into()),
            ] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), 1.);
                begin_elevation_input(&mut h, "0.3");
                h.run();
                elevation_select_all(&mut h);
                h.input_mut()
                    .events
                    .push(egui::Event::Ime(ImeEvent::Preedit {
                        text: "0.5".into(),
                        active_range_chars: None,
                    }));
                h.step();
                h.run();
                let rect = h.get_by_role(Role::SpinButton).rect();
                let pos = egui::pos2(rect.right() - 2.0, rect.center().y);
                h.event(egui::Event::PointerMoved(pos));
                h.run();
                elevation_button(&mut h, pos, true);
                if split {
                    h.step();
                }
                elevation_button(&mut h, pos, false);
                if split {
                    h.step();
                }
                h.input_mut()
                    .events
                    .push(egui::Event::Ime(terminal.clone()));
                h.step();
                h.run();
                assert_eq!(h.state().session.revision(), 0);
                let pos = tile_center(&h, 0, 0);
                elevation_button(&mut h, pos, true);
                elevation_button(&mut h, pos, false);
                h.run();
                let level = Elevation::from_tenths(30).unwrap();
                assert_eq!(
                    h.state().session.elevation,
                    level,
                    "split={split}, {terminal:?}"
                );
                assert!(h
                    .state()
                    .session
                    .map()
                    .dungeon()
                    .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
                    .is_some());
                assert_eq!(h.state().session.revision(), 1);
            }
        }
    }

    #[test]
    fn floor_native_and_deferred_same_field_single_terminal_then_fresh_paint() {
        use egui::ImeEvent;
        for deferred in [false, true] {
            for split in [false, true] {
                for new_preedit in [false, true] {
                    let root = tempfile::tempdir().unwrap();
                    let mut h = elevation_harness(root.path(), 1.);
                    let rect = h.get_by_role(Role::SpinButton).rect();
                    let pos = egui::pos2(rect.right() - 2., rect.center().y);
                    if deferred {
                        h.ctx
                            .options_mut(|options| options.max_passes = 1.try_into().unwrap());
                        h.event(egui::Event::PointerMoved(pos));
                        h.run();
                        elevation_button(&mut h, pos, true);
                        elevation_button(&mut h, pos, false);
                    } else {
                        h.get_by_role(Role::SpinButton).click();
                        h.run();
                    }
                    h.input_mut()
                        .events
                        .push(egui::Event::Ime(ImeEvent::Preedit {
                            text: "0.5".into(),
                            active_range_chars: None,
                        }));
                    h.step();
                    if !deferred {
                        h.run();
                    }
                    elevation_button(&mut h, pos, true);
                    if split {
                        h.step();
                    }
                    elevation_button(&mut h, pos, false);
                    if split {
                        h.step();
                    }
                    if new_preedit {
                        elevation_select_all(&mut h);
                        h.input_mut()
                            .events
                            .push(egui::Event::Ime(ImeEvent::Preedit {
                                text: "0.7".into(),
                                active_range_chars: None,
                            }));
                        h.input_mut()
                            .events
                            .push(egui::Event::Ime(ImeEvent::Commit("0.35".into())));
                    } else {
                        h.input_mut()
                            .events
                            .push(egui::Event::Ime(ImeEvent::Commit("0.8".into())));
                        h.step();
                        h.run();
                        assert_eq!(h.state().session.elevation, Elevation::from_level(0));
                        elevation_select_all(&mut h);
                        h.input_mut()
                            .events
                            .push(egui::Event::Ime(ImeEvent::Commit("0.35".into())));
                    }
                    // The completed fresh same-field draft must resolve even
                    // though the preceding live composition was abandoned.
                    elevation_keys(&mut h, &[Key::Enter]);
                    h.step();
                    h.run();
                    let level = Elevation::from_tenths(35).unwrap();
                    let case = format!("deferred={deferred}, split={split}, new={new_preedit}");
                    assert_eq!(h.state().session.elevation, level, "{case}");
                    assert_eq!(h.state().session.revision(), 0, "{case}");
                    let pos = tile_center(&h, 0, 0);
                    elevation_button(&mut h, pos, true);
                    elevation_button(&mut h, pos, false);
                    h.run();
                    assert!(
                        h.state()
                            .session
                            .map()
                            .dungeon()
                            .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
                            .is_some(),
                        "{case}"
                    );
                    assert_eq!(h.state().session.revision(), 1, "{case}");
                }
            }
        }
    }

    #[test]
    fn floor_same_caret_batch_rejects_old_terminal_and_accepts_fresh_submit() {
        use egui::ImeEvent;
        for deferred in [false, true] {
            for recover in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), 1.);
                let rect = h.get_by_role(Role::SpinButton).rect();
                let pos = egui::pos2(rect.right() - 2., rect.center().y);
                if deferred {
                    h.ctx
                        .options_mut(|options| options.max_passes = 1.try_into().unwrap());
                    h.event(egui::Event::PointerMoved(pos));
                    h.run();
                    elevation_button(&mut h, pos, true);
                    elevation_button(&mut h, pos, false);
                    h.input_mut().events.push(egui::Event::Text("0.3".into()));
                } else {
                    begin_elevation_input(&mut h, "0.3");
                    h.run();
                }
                elevation_select_all(&mut h);
                h.input_mut()
                    .events
                    .push(egui::Event::Ime(ImeEvent::Preedit {
                        text: "0.5".into(),
                        active_range_chars: None,
                    }));
                h.step();
                if !deferred {
                    h.run();
                }

                // Both the ambiguous terminal and, when requested, the
                // distinct committed edit and Enter are in the same caret
                // batch. Without overwrite, a real first stroke proves the
                // earlier valid 0.3 draft survived the rejected terminal.
                elevation_button(&mut h, pos, true);
                elevation_button(&mut h, pos, false);
                h.input_mut()
                    .events
                    .push(egui::Event::Ime(ImeEvent::Commit("0.8".into())));
                if recover {
                    elevation_select_all(&mut h);
                    h.input_mut()
                        .events
                        .push(egui::Event::Ime(ImeEvent::Commit("0.35".into())));
                    elevation_keys(&mut h, &[Key::Enter]);
                }
                h.step();
                h.run();
                let level = Elevation::from_tenths(if recover { 35 } else { 30 }).unwrap();
                let case = format!("deferred={deferred}, recover={recover}");
                if recover {
                    assert_eq!(h.state().session.elevation, level, "{case}");
                }
                assert_eq!(h.state().session.revision(), 0, "{case}");
                let pos = tile_center(&h, 0, 0);
                elevation_button(&mut h, pos, true);
                elevation_button(&mut h, pos, false);
                h.run();
                assert_eq!(h.state().session.elevation, level, "{case}");
                assert!(
                    h.state()
                        .session
                        .map()
                        .dungeon()
                        .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
                        .is_some(),
                    "{case}"
                );
                assert_eq!(h.state().session.revision(), 1, "{case}");
            }
        }
    }

    #[test]
    fn floor_focused_press_accepts_ime_before_matching_release() {
        use egui::ImeEvent;
        for schedule in 0..3 {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), 1.);
            begin_elevation_input(&mut h, "0.3");
            h.run();
            let rect = h.get_by_role(Role::SpinButton).rect();
            let pos = egui::pos2(rect.right() - 2., rect.center().y);
            h.event(egui::Event::PointerMoved(pos));
            h.run();
            elevation_button(&mut h, pos, true);
            if schedule == 2 {
                h.step();
            }
            h.input_mut()
                .events
                .push(egui::Event::Ime(ImeEvent::Preedit {
                    text: "7".into(),
                    active_range_chars: None,
                }));
            if schedule != 0 {
                h.step();
            }
            elevation_button(&mut h, pos, false);
            if schedule == 2 {
                h.step();
            }
            h.input_mut()
                .events
                .push(egui::Event::Ime(ImeEvent::Commit("5".into())));
            h.step();
            h.run();
            let pos = tile_center(&h, 0, 0);
            elevation_button(&mut h, pos, true);
            elevation_button(&mut h, pos, false);
            h.run();
            let level = Elevation::from_tenths(35).unwrap();
            assert_eq!(h.state().session.elevation, level, "schedule={schedule}");
            assert!(h
                .state()
                .session
                .map()
                .dungeon()
                .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
                .is_some());
            assert_eq!(h.state().session.revision(), 1);
        }
    }

    #[test]
    fn floor_focused_caret_ime_tab_activates_the_native_successor() {
        use egui::ImeEvent;
        for split in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), 1.);
            begin_elevation_input(&mut h, "0.3");
            h.run();
            let before = h.state().session.map().dungeon().exterior_walls();
            let pos = h.get_by_role(Role::SpinButton).rect().center();
            h.event(egui::Event::PointerMoved(pos));
            h.run();
            elevation_button(&mut h, pos, true);
            elevation_button(&mut h, pos, false);
            if split {
                h.step();
                h.run();
            }
            elevation_select_all(&mut h);
            h.input_mut()
                .events
                .push(egui::Event::Ime(ImeEvent::Commit("0.35".into())));
            if split {
                h.step();
            }
            elevation_keys(&mut h, &[Key::Tab]);
            if split {
                h.step();
                h.run();
                assert!(h.get_by_label("Auto Wall").is_focused());
            }
            elevation_keys(&mut h, &[Key::Space]);
            h.step();
            h.run();
            assert!(h.get_by_label("Auto Wall").is_focused(), "split={split}");
            assert_eq!(h.state().session.elevation.tenths(), 35, "split={split}");
            assert_eq!(
                h.state().session.map().dungeon().exterior_walls(),
                !before,
                "split={split}"
            );
            assert_eq!(h.state().session.revision(), 1, "split={split}");
        }
    }

    #[test]
    fn native_floor_preedit_external_press_and_held_terminal_leave_map_unchanged() {
        use egui::ImeEvent;
        for split in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), 1.);
            h.get_by_role(Role::SpinButton).click();
            h.run();
            h.event(egui::Event::Ime(ImeEvent::Preedit {
                text: "0.5".into(),
                active_range_chars: None,
            }));
            h.run();
            let pos = tile_center(&h, 0, 0);
            elevation_button(&mut h, pos, true);
            if split {
                h.step();
            }
            h.input_mut()
                .events
                .push(egui::Event::Ime(ImeEvent::Commit("0.8".into())));
            if split {
                h.step();
                assert_eq!(h.state().session.revision(), 0);
            }
            elevation_button(&mut h, pos, false);
            h.run();
            assert_eq!(h.state().session.revision(), 0, "split={split}");
            assert!(
                h.state().session.map().dungeon().floors().is_empty(),
                "split={split}"
            );
            begin_elevation_input(&mut h, "0.35");
            h.run();
            elevation_button(&mut h, pos, true);
            elevation_button(&mut h, pos, false);
            h.run();
            let level = Elevation::from_tenths(35).unwrap();
            assert_eq!(h.state().session.elevation, level, "split={split}");
            assert!(h
                .state()
                .session
                .map()
                .dungeon()
                .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
                .is_some());
            assert_eq!(h.state().session.revision(), 1);
        }
    }

    #[test]
    fn opening_deferred_preedit_blocks_the_immediately_following_map_press() {
        use egui::ImeEvent;
        for with_closed_prefix in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), 1.);
            h.ctx
                .options_mut(|options| options.max_passes = 1.try_into().unwrap());
            let pos = h.get_by_role(Role::SpinButton).rect().center();
            h.event(egui::Event::PointerMoved(pos));
            h.run();
            elevation_button(&mut h, pos, true);
            elevation_button(&mut h, pos, false);
            if with_closed_prefix {
                h.input_mut().events.push(egui::Event::Text("0.3".into()));
                elevation_keys(&mut h, &[Key::ArrowUp]);
            }
            h.input_mut()
                .events
                .push(egui::Event::Ime(ImeEvent::Preedit {
                    text: "0.5".into(),
                    active_range_chars: None,
                }));
            h.step();
            let level = Elevation::from_tenths(if with_closed_prefix { 40 } else { 0 }).unwrap();
            assert_eq!(h.state().session.elevation, level);
            // Do not deliver an empty intermediate frame: the opening
            // composition is still deferred when the real map press arrives.
            let pos = tile_center(&h, 0, 0);
            elevation_button(&mut h, pos, true);
            h.step();
            h.input_mut()
                .events
                .push(egui::Event::Ime(ImeEvent::Commit("0.8".into())));
            h.step();
            elevation_button(&mut h, pos, false);
            h.step();
            h.run();
            assert_eq!(
                h.state().session.revision(),
                0,
                "prefix={with_closed_prefix}"
            );
            assert!(h.state().session.map().dungeon().floors().is_empty());
            elevation_button(&mut h, pos, true);
            elevation_button(&mut h, pos, false);
            h.run();
            assert_eq!(h.state().session.elevation, level);
            assert!(h
                .state()
                .session
                .map()
                .dungeon()
                .at(bdrpg::spatial::Cell { x: 0, z: 0, level })
                .is_some());
            assert_eq!(h.state().session.revision(), 1);
        }
    }

    #[test]
    fn paint_elevation_tab_repeats_preserve_the_edit_before_the_first_tab() {
        for mods in [egui::Modifiers::NONE, egui::Modifiers::SHIFT] {
            expect_resized_elevation(Some("0.31"), 40, false, |h, split| {
                ordered_draft(h, split, |h| elevation_keys(h, &[Key::ArrowUp]));
                ordered_draft(h, split, |h| elevation_modified_key(h, Key::Tab, mods));
                elevation_modified_key(h, Key::Tab, mods);
            });
        }
    }

    #[test]
    fn paint_elevation_tab_refuses_an_invalid_draft_without_authoring_at_the_previous_level() {
        for scale in [1., 1.5] {
            for mods in [egui::Modifiers::NONE, egui::Modifiers::SHIFT] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), scale);
                begin_elevation_input(&mut h, "0.31");
                h.run();

                elevation_select_all(&mut h);
                h.input_mut().events.push(egui::Event::Text("1.29".into()));
                elevation_modified_key(&mut h, Key::Tab, mods);
                let pos = tile_center(&h, 0, 0);
                elevation_button(&mut h, pos, true);
                elevation_button(&mut h, pos, false);
                h.run();

                assert_eq!(h.state().session.elevation.tenths(), 0);
                assert_eq!(h.state().session.revision(), 0);
                assert!(h.state().session.map().dungeon().floors().is_empty());
                assert!(h
                    .state()
                    .message
                    .as_deref()
                    .is_some_and(|hint| hint.contains("Enter an elevation")));
                assert!(!h.get_by_role(Role::SpinButton).is_focused());
            }
        }
    }

    #[test]
    fn paint_elevation_ordered_selection_and_key_repeat_stay_with_the_field() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            begin_elevation_input(&mut h, "0.56");
            elevation_select_all(&mut h);
            elevation_keys(&mut h, &[Key::ArrowUp]);
            // The nudge does not discard the existing whole-field selection.
            h.input_mut().events.push(egui::Event::Text("1.18".into()));
            for (pressed, repeat) in [(true, false), (true, true), (true, true), (false, false)] {
                h.input_mut().events.push(egui::Event::Key {
                    key: Key::ArrowUp,
                    physical_key: None,
                    pressed,
                    repeat,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            elevation_keys(&mut h, &[Key::ArrowDown]);
            h.run();
            assert_eq!(h.state().session.elevation.tenths(), 110);
            assert!(!h.state().session.unsaved());
            let spinner = h.get_by_role(Role::SpinButton);
            assert_eq!(spinner.accesskit_node().value().as_deref(), Some("1.1"));
        }
    }

    #[test]
    fn paint_elevation_ordered_edit_preserves_horizontal_drag_and_click_to_type() {
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), 1.5);
        let from = h.get_by_role(Role::SpinButton).rect().center();
        elevation_button(&mut h, from, true);
        h.step();
        let to = from + vec2(32., 0.);
        h.input_mut().events.push(egui::Event::PointerMoved(to));
        h.step();
        elevation_button(&mut h, to, false);
        h.run();
        let dragged = h.state().session.elevation.tenths();
        assert!((1..=120).contains(&dragged), "dragged to {dragged}");
        assert!(!h.state().session.unsaved());
        begin_elevation_input(&mut h, "−0.13");
        elevation_keys(&mut h, &[Key::ArrowDown]);
        h.run();
        assert_eq!(h.state().session.elevation.tenths(), -20);
        assert!(!h.state().session.unsaved());
    }

    #[test]
    fn paint_elevation_nudges_the_typed_number_before_the_first_stroke() {
        for scale in [1., 1.5] {
            for (draft, keys, ticks, split) in [
                ("0.56", &[Key::ArrowUp][..], 60, true),
                ("−0.13", &[Key::ArrowDown][..], -20, true),
                ("0.1", &[Key::ArrowDown][..], 0, false),
                ("-0.2", &[Key::ArrowUp; 3][..], 10, false),
                ("1.19", &[Key::ArrowUp; 3][..], 120, true),
                ("1.20", &[Key::ArrowUp, Key::ArrowDown][..], 110, false),
                ("−1.19", &[Key::ArrowDown; 3][..], -120, false),
            ] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), scale);
                begin_elevation_input(&mut h, draft);
                if split {
                    h.run();
                    assert_eq!(h.state().session.elevation.tenths(), 0);
                }
                elevation_keys(&mut h, keys);
                h.run();
                assert_eq!(
                    h.state().session.elevation.tenths(),
                    ticks,
                    "{scale}×: {draft} {keys:?}"
                );
                let spinner = h.get_by_role(Role::SpinButton);
                let value = spinner.accesskit_node().value().unwrap();
                let shown = value.replace('−', "-").parse::<f64>().unwrap();
                assert_eq!(
                    shown,
                    f64::from(ticks) / 100.,
                    "{scale}×: display after {draft} {keys:?}"
                );
                assert!(!h.state().session.unsaved());

                let pos = tile_center(&h, 0, 0);
                elevation_button(&mut h, pos, true);
                h.step();
                elevation_button(&mut h, pos, false);
                h.run();
                let session = &h.state().session;
                let floor = session.map().dungeon().floors().values().next().unwrap();
                assert_eq!(floor.level.tenths(), ticks, "{scale}×: {draft} {keys:?}");
                assert_eq!(session.revision(), 1);
            }
        }
    }

    #[test]
    fn paint_elevation_nudges_never_fall_back_to_an_old_height_for_invalid_text() {
        for (scale, draft) in [(1., "0.129"), (1.5, "−1.21"), (1.5, "NaN")] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            h.state_mut().session.elevation = "0.6".parse().unwrap();
            h.run();
            begin_elevation_input(&mut h, draft);
            h.run();
            elevation_keys(&mut h, &[Key::ArrowDown, Key::ArrowUp, Key::ArrowUp]);
            h.run();
            assert_eq!(h.state().session.elevation.tenths(), 6, "{scale}×: {draft}");
            assert!(h
                .state()
                .message
                .as_deref()
                .is_some_and(|hint| hint.contains("Enter an elevation")));

            let pos = tile_center(&h, 0, 0);
            elevation_button(&mut h, pos, true);
            h.step();
            elevation_button(&mut h, pos, false);
            h.run();
            assert!(h.state().session.map().dungeon().floors().is_empty());
            assert_eq!(h.state().session.revision(), 0);
            assert!(!h.state().session.unsaved());
        }
    }

    #[test]
    fn paint_elevation_nudges_leave_map_wheel_and_other_focus_alone() {
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), 1.5);
        begin_elevation_input(&mut h, "0.56");
        h.run();
        let start_view = h.state().canvas.drawn.unwrap().1;
        let cursor = tile_center(&h, 0, 0);
        h.input_mut().events.extend([
            egui::Event::PointerMoved(cursor),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0., 100.),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        h.run();
        let after = h.state().canvas.drawn.unwrap().1;
        assert_eq!(after.zoom, start_view.zoom);
        assert!(after.center.y < start_view.center.y);
        assert_eq!(h.state().session.elevation.tenths(), 0);

        elevation_keys(&mut h, &[Key::ArrowUp]);
        h.run();
        assert_eq!(h.state().session.elevation.tenths(), 60);
        elevation_keys(&mut h, &[Key::Escape]);
        h.run();
        elevation_keys(&mut h, &[Key::ArrowDown]);
        h.run();
        assert_eq!(h.state().session.elevation.tenths(), 60);
        assert!(!h.state().session.unsaved());
    }

    #[test]
    fn brush_types_fine_text_before_first_paint_without_a_mode() {
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), 1.0);
        assert!(h.query_by_label("Exact height").is_none());
        click_through_elevation(&mut h, "−0.06", egui::Vec2::ZERO, true);
        let session = &h.state().session;
        assert_eq!(session.elevation.tenths(), -6);
        assert_eq!(session.revision(), 1);
        assert_eq!(session.map().dungeon().floors().len(), 1);
        assert_eq!(
            session
                .map()
                .dungeon()
                .floors()
                .values()
                .next()
                .unwrap()
                .level
                .tenths(),
            -6
        );
    }

    #[test]
    fn brush_drag_and_arrows_show_the_resulting_height() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            let field = h.get_by_role(Role::SpinButton);
            assert_eq!(field.accesskit_node().value().as_deref(), Some("0.0"));
            let from = field.rect().center();
            h.event(egui::Event::PointerMoved(from));
            h.run();
            elevation_button(&mut h, from, true);
            h.step();

            // Cross the drag threshold, then move by small increments.
            // DragValue's smart aim can favor a nearby tenth, so require
            // an actual positive hundredth away from that grid before release.
            let mut fine = None;
            for offset in (12..=45).step_by(3) {
                let to = from + vec2(offset as f32, 0.);
                h.event(egui::Event::PointerMoved(to));
                h.step();
                let ticks = h.state().session.elevation.tenths();
                assert_eq!(h.state().session.revision(), 0, "{scale}×");
                if ticks > 0 && ticks % 10 != 0 {
                    fine = Some((to, ticks));
                    break;
                }
            }
            let (to, ticks) = fine.expect("drag must reach a positive fine height");
            elevation_button(&mut h, to, false);
            h.run();
            assert_eq!(h.state().session.elevation.tenths(), ticks, "{scale}×");
            let shown = h
                .get_by_role(Role::SpinButton)
                .accesskit_node()
                .value()
                .unwrap();
            assert_eq!(elevation::parse(&shown).unwrap().tenths(), ticks);
            assert!(!h.state().session.unsaved());
            assert_eq!(h.state().session.revision(), 0);

            h.get_by_role_and_label(Role::Button, "Decrease elevation")
                .click();
            h.run();
            let down = ticks / 10 * 10;
            let expected = format!("{:.1}", f64::from(down) / 100.);
            assert_eq!(h.state().session.elevation.tenths(), down, "{scale}×");
            assert_eq!(
                h.get_by_role(Role::SpinButton)
                    .accesskit_node()
                    .value()
                    .as_deref(),
                Some(expected.as_str())
            );
            assert_eq!(h.state().session.revision(), 0);
            assert!(!h.state().session.unsaved());
            let at = tile_center(&h, 0, 0);
            elevation_button(&mut h, at, true);
            h.step();
            elevation_button(&mut h, at, false);
            h.run();
            let session = &h.state().session;
            assert_eq!(session.revision(), 1);
            let floors = session.map().dungeon().floors();
            assert_eq!(floors.len(), 1);
            assert_eq!(
                floors.values().next().unwrap().level.tenths(),
                down,
                "{scale}×"
            );
        }
    }

    #[test]
    fn brush_focus_exit_commits_only_valid_drafts_without_a_mode() {
        for (text, ticks) in [("0.6", 60), ("0.65", 65), ("0.655", 0), ("1.21", 0)] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), 1.0);
            begin_elevation_input(&mut h, text);
            h.run();
            assert_eq!(h.state().session.elevation.tenths(), 0);
            elevation_keys(&mut h, &[Key::Tab]);
            h.run();
            assert_eq!(h.state().session.elevation.tenths(), ticks, "{text}");
            if ticks == 0 {
                assert!(h
                    .state()
                    .message
                    .as_deref()
                    .is_some_and(|s| s.contains("Enter an elevation")));
            }
            assert_eq!(h.state().session.revision(), 0);
            assert!(h.state().session.map().dungeon().floors().is_empty());
        }
    }

    #[test]
    fn brush_precision_keeps_fine_layer_editable_without_erasing_the_other_layer() {
        use bdrpg::dungeon::{Dungeon, Edit, NodeId};
        use bdrpg::spatial::Cell;

        let root = tempfile::tempdir().unwrap();
        let ordinary = Cell::new(0, 0, 1);
        let fine = Cell {
            level: Elevation::from_tenths(5).unwrap(),
            ..ordinary
        };
        // Ordinary Paint now replaces close floors. Prepare an already-authored
        // stack so the exact-band Erase and restored-height assertions below
        // still exercise the same two layers, not a replacement gesture.
        let stack = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), ordinary),
                Edit::Paint(NodeId(2), fine),
            ])
            .unwrap();
        let path = root.path().join("stack");
        std::fs::create_dir(&path).unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        editor.session = crate::authored_fixture::open(&path, &stack);
        editor.session.elevation = fine.level;
        let mut h = paint_height_harness_for_editor(editor, 1.0);
        assert!(h.state().session.map().dungeon().at(ordinary).is_some());
        assert!(h.state().session.map().dungeon().at(fine).is_some());
        let baseline = h.state().session.revision();

        // A map or tab can restore a fine brush without rounding it.
        h.run();
        assert_eq!(h.state().session.elevation, fine.level);
        assert!(h.query_by_label("Exact height").is_none());
        assert_eq!(
            h.get_by_role(Role::SpinButton)
                .accesskit_node()
                .value()
                .as_deref(),
            Some("0.05")
        );

        brush(&h, "Erase").click();
        h.run();
        click_through_elevation(&mut h, "0.05", egui::Vec2::ZERO, true);
        let dungeon = h.state().session.map().dungeon();
        assert!(dungeon.at(ordinary).is_some());
        assert!(dungeon.at(fine).is_none());
        assert_eq!(h.state().session.elevation, fine.level);
        assert_eq!(h.state().session.revision(), baseline + 1);

        begin_elevation_input(&mut h, "0.1");
        h.key_press(Key::Enter);
        h.run();
        assert_eq!(h.state().session.elevation, ordinary.level);
        assert_eq!(h.state().session.revision(), baseline + 1);
        assert!(h.query_by_label("Exact height").is_none());
    }

    #[test]
    fn brush_precision_fill_at_a_tenth_preserves_a_fine_floor_in_its_band() {
        use bdrpg::spatial::Cell;

        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), 1.0);
        let ordinary = Cell::new(0, 0, 1);
        let fine = Cell {
            level: Elevation::from_tenths(5).unwrap(),
            ..ordinary
        };
        let session = &mut h.state_mut().session;
        session.elevation = ordinary.level;
        for z in -1..=1 {
            for x in -1..=1 {
                if (x, z) != (0, 0) {
                    session.begin_stroke((x as f32 + 0.5, z as f32 + 0.5));
                    assert!(session.finish_stroke().unwrap());
                }
            }
        }
        session.elevation = fine.level;
        session.begin_stroke((0.5, 0.5));
        assert!(session.finish_stroke().unwrap());
        let fine_id = session.map().dungeon().at(fine).unwrap();
        let revision = session.revision();
        session.elevation = Elevation::from_level(0);
        session.tool = Tool::Fill;
        h.run();

        click_through_elevation(&mut h, "0.1", egui::Vec2::ZERO, true);
        let session = &h.state().session;
        assert_eq!(session.map().dungeon().at(fine), Some(fine_id));
        assert!(session.map().dungeon().at(ordinary).is_some());
        assert_eq!(session.map().dungeon().floors().len(), 10);
        assert_eq!(session.revision(), revision + 1);
    }

    #[test]
    fn paint_elevation_takes_exact_hundredths_and_one_tenth_per_arrow() {
        let root = tempfile::tempdir().unwrap();
        let mut h = harness(root.path());
        h.run();
        assert!(h.query_by_label("Exact height").is_none());
        let enter = |h: &mut Harness<'_, Editor>, text| {
            h.get_by_role(Role::SpinButton).click();
            h.run();
            h.event(egui::Event::Text(String::from(text)));
            h.run();
            h.key_press(Key::Enter);
            h.run();
        };
        for (input, ticks) in [
            ("1", 100),
            ("+0.1", 10),
            ("0.01", 1),
            ("−0.00", 0),
            ("0.06", 6),
            ("−0.01", -1),
            ("-1.20", -120),
            ("1.2", 120),
        ] {
            enter(&mut h, input);
            assert_eq!(h.state().session.elevation.tenths(), ticks, "{input}");
        }
        h.get_by_role(Role::SpinButton).click();
        h.run();
        for (key, ticks) in [(Key::ArrowUp, 120), (Key::ArrowDown, 110)] {
            h.key_press(key);
            h.run();
            assert_eq!(h.state().session.elevation.tenths(), ticks);
        }
        h.key_press(Key::Enter);
        h.run();
        for input in ["0.067", "NaN", "1e0", "-1.21", "1.21"] {
            enter(&mut h, input);
            assert_eq!(h.state().session.elevation.tenths(), 110, "{input}");
        }
        assert!(!h.state().session.unsaved());
    }

    #[test]
    fn elevation_stepper_buttons_use_exact_tenths_and_clamp_at_limits() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            for (input, action, expected) in [
                ("0.03", "Increase elevation", 10),
                ("0.03", "Decrease elevation", 0),
                ("1.17", "Increase elevation", 120),
                ("-1.17", "Decrease elevation", -120),
                ("1.2", "Increase elevation", 120),
                ("-1.2", "Decrease elevation", -120),
            ] {
                begin_elevation_input(&mut h, input);
                h.run();
                h.key_press(Key::Enter);
                h.run();
                let (_, before) = h.state().canvas.drawn.unwrap();
                let spin = h.get_by_role(Role::SpinButton).rect();
                let up = h.get_by_role_and_label(Role::Button, "Increase elevation");
                let down = h.get_by_role_and_label(Role::Button, "Decrease elevation");
                assert!(up.rect().left() >= spin.right());
                assert_eq!(up.rect().left(), down.rect().left());
                assert!(up.rect().bottom() <= down.rect().top());
                let button = h.get_by_role_and_label(Role::Button, action);
                assert_eq!(
                    button.accesskit_node().is_disabled(),
                    input == "1.2" || input == "-1.2"
                );
                button.click();
                h.run();
                let (_, after) = h.state().canvas.drawn.unwrap();
                assert_eq!((after.center, after.zoom), (before.center, before.zoom));
                assert_eq!(
                    h.state().session.elevation.tenths(),
                    expected,
                    "{scale}× {input}"
                );
                assert!(!h.state().session.unsaved());
                assert!(h.state().session.map().dungeon().floors().is_empty());
            }
            assert!(h.query_by_role_and_label(Role::Button, "Zoom in").is_some());
        }
    }

    #[test]
    fn elevation_spinner_wraps_without_hiding_either_arrow_at_wide_preview_widths() {
        for (pixels, scale) in [(vec2(1280., 720.), 1.), (vec2(1366., 768.), 1.5)] {
            for fraction in [0.5, 0.6] {
                let root = tempfile::tempdir().unwrap();
                let editor = crate::shortcuts::tests::editor(root.path());
                let size = pixels / scale;
                let mut h = Harness::builder()
                    .with_size(size)
                    .with_pixels_per_point(scale)
                    .build_ui_state(full_workspace, editor);
                h.run();
                let initial = map_frame(&h);
                let divider = size.x * (1.0 - fraction);
                drag_column(&mut h, initial.right() + 2.0, divider);
                let frame = map_frame(&h);
                assert!((frame.right() - divider).abs() <= 1.0 / scale, "{frame:?}");
                let field = h.get_by_role(Role::SpinButton).rect();
                let up = h.get_by_role_and_label(Role::Button, "Increase elevation");
                let down = h.get_by_role_and_label(Role::Button, "Decrease elevation");
                assert!(up.rect().left() >= field.right());
                assert_eq!(up.rect().left(), down.rect().left());
                assert!(up.rect().bottom() <= down.rect().top());
                for rect in [field, up.rect(), down.rect()] {
                    assert!(rect.left() >= frame.left() && rect.right() <= frame.right());
                    assert!(rect.bottom() <= frame.top());
                }
                up.click();
                h.run();
                assert_eq!(h.state().session.elevation.tenths(), 10);
                h.get_by_role_and_label(Role::Button, "Decrease elevation")
                    .click();
                h.run();
                assert_eq!(h.state().session.elevation.tenths(), 0);
                assert!(!h.state().session.unsaved());
            }
        }
    }

    #[test]
    fn elevation_stepper_accesskit_return_to_base_updates_the_focused_draft_before_paint() {
        for scale in [1., 1.5] {
            for (draft, label, draft_value) in [
                ("−0.1", "Increase elevation", -0.1),
                ("0.1", "Decrease elevation", 0.1),
            ] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), scale);
                begin_elevation_input(&mut h, draft);
                h.run();
                let visible = |h: &Harness<'_, Editor>| {
                    h.get_by_role(Role::SpinButton)
                        .accesskit_node()
                        .value()
                        .unwrap()
                        .replace('−', "-")
                        .parse::<f64>()
                        .unwrap()
                };
                assert_eq!(visible(&h), draft_value);
                assert_eq!(h.state().session.elevation.tenths(), 0);
                h.get_by_role_and_label(Role::Button, label)
                    .click_accesskit();
                h.run();
                assert!(h.get_by_role(Role::SpinButton).is_focused());
                assert_eq!(visible(&h), 0., "{scale}×: {draft} then {label}");
                assert_eq!(h.state().session.elevation.tenths(), 0);
                assert_eq!(h.state().session.revision(), 0);

                let pos = tile_center(&h, 0, 0);
                elevation_button(&mut h, pos, true);
                h.step();
                elevation_button(&mut h, pos, false);
                h.run();
                let session = &h.state().session;
                assert_eq!(session.revision(), 1);
                let floors = session.map().dungeon().floors();
                assert_eq!(floors.len(), 1);
                assert_eq!(floors.values().next().unwrap().level.tenths(), 0);
            }
        }
    }

    #[test]
    fn elevation_stepper_uses_valid_draft_and_never_steps_from_invalid_text() {
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), 1.);
        begin_elevation_input(&mut h, "0.03");
        h.run();
        h.get_by_role_and_label(Role::Button, "Increase elevation")
            .click();
        h.run();
        assert_eq!(h.state().session.elevation.tenths(), 10);
        begin_elevation_input(&mut h, "0.121");
        h.run();
        h.get_by_role_and_label(Role::Button, "Decrease elevation")
            .click();
        h.run();
        assert_eq!(h.state().session.elevation.tenths(), 10);
        assert!(!h.state().session.unsaved());
        assert!(h.state().session.map().dungeon().floors().is_empty());
    }

    fn finish_label(h: &Harness<'_, Editor>) -> &'static str {
        paint_finish(h.state().session.smooth_paint_default())
    }

    #[test]
    fn smooth_brush_is_shared_by_floor_fill_bands_and_tabs_without_editing() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            let session = &mut h.state_mut().session;
            let second = session.add_map("Loft").unwrap();
            session.save().unwrap();
            h.run();
            let checked = |h: &Harness<'_, Editor>| {
                h.get_by_label(finish_label(h)).accesskit_node().toggled() == Some(Toggled::True)
            };
            assert!(!checked(&h));
            assert!(!h.get_by_label(finish_label(&h)).is_focused());
            for size in [vec2(1366., 768.), vec2(1280., 720.)] {
                h.set_size(size / scale);
                h.run();
                let frame = h.state().canvas.drawn.unwrap().0;
                let box_rect = h.get_by_label(finish_label(&h)).rect();
                let exterior = h.get_by_label("Auto Wall").rect();
                assert!(box_rect.left() >= frame.left() && box_rect.right() <= frame.right());
                assert!(box_rect.bottom() <= frame.top() && !box_rect.intersects(exterior));
                assert!(frame.height() >= crate::palette::SIZE.y);
                assert!(h.output().shapes.iter().any(|shape| matches!(&shape.shape,
                    egui::Shape::Text(text) if text.galley.text() == finish_label(&h)
                    && !text.galley.elided && shape.clip_rect.expand(1.).contains_rect(text.visual_bounding_rect())
                )));
            }

            begin_elevation_input(&mut h, "0.64");
            h.run();
            assert!(h.query_by_label("Ramps").is_none());
            let freehand = h.get_by_label("Freehand").rect();
            h.get_by_label("Steps").click();
            h.run();
            assert!(checked(&h));
            assert!(h.query_by_label("Steps").is_none());
            assert_eq!(h.get_by_label("Freehand").rect(), freehand);
            assert!(h.get_by_label("Ramps").accesskit_node().toggled() == Some(Toggled::True));
            h.get_by_label("Band 1");
            assert_eq!(h.state().session.elevation.tenths(), 64);
            brush(&h, "Erase").click();
            h.run();
            assert!(h.query_by_label("Steps").is_none() && h.query_by_label("Ramps").is_none());
            brush(&h, "Fill").click();
            h.run();
            assert!(checked(&h));
            h.get_by_role_and_label(Role::Button, "2  Loft").focus();
            h.run();
            h.key_press(Key::Enter);
            h.run();
            assert_eq!(h.state().session.map_id(), second);
            for ticks in [0, 31, -5, -121] {
                h.state_mut().session.elevation = Elevation::from_tenths(ticks).unwrap();
                h.run();
                assert!(checked(&h));
                assert_eq!(
                    h.get_by_label(finish_label(&h))
                        .accesskit_node()
                        .is_disabled(),
                    ticks == -121
                );
            }
            h.state_mut().session.elevation = "3.1".parse().unwrap();
            h.run();
            h.get_by_label(finish_label(&h)).click();
            h.run();
            h.get_by_role_and_label(Role::Button, "1 · Map 1").click();
            h.run();
            assert_eq!(h.state().session.elevation.tenths(), 64);
            assert!(!checked(&h));
            let s = &h.state().session;
            assert!(!s.unsaved() && !s.can_undo());
            assert_eq!(s.revision(), 0);
        }
    }

    #[test]
    fn smooth_brush_tab_and_first_typed_press_create_one_undoable_floor_or_fill() {
        use bdrpg::spatial::Cell;
        for (tool, input, ticks) in [(Tool::Floor, "0.05", 5), (Tool::Fill, "-0.06", -6)] {
            for scale in [1., 1.5] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), scale);
                let session = &mut h.state_mut().session;
                let level = Elevation::from_tenths(ticks).unwrap();
                if tool == Tool::Fill {
                    session.elevation = level;
                    for point in [(-0.5, 0.5), (1.5, 0.5), (0.5, -0.5), (0.5, 1.5)] {
                        session.begin_stroke(point);
                        assert!(session.finish_stroke().unwrap());
                    }
                }
                session.tool = tool;
                let before = session.revision();
                h.run();
                begin_elevation_input(&mut h, "0.31");
                h.run();
                h.key_press(Key::Tab);
                h.run();
                assert!(h.get_by_label("Auto Wall").is_focused());
                h.key_press(Key::Tab);
                h.run();
                assert!(h.get_by_label(finish_label(&h)).is_focused());
                h.key_press(Key::Space);
                h.run();
                assert!(h.state().session.smooth_paint_default());
                assert_eq!(h.state().session.revision(), before);
                begin_elevation_input(&mut h, input);
                let at = tile_center(&h, 0, 0) - vec2(0., 18.);
                elevation_button(&mut h, at, true);
                h.run();
                assert_eq!(h.state().session.elevation, level);
                assert_eq!(
                    h.state().session.revision(),
                    before + u64::from(tool == Tool::Fill)
                );
                elevation_button(&mut h, at, false);
                h.run();
                let s = &mut h.state_mut().session;
                let cell = Cell { x: 0, z: 0, level };
                let id = s.map().dungeon().at(cell).unwrap();
                assert_eq!(s.revision(), before + 1);
                let finishes = s.map().dungeon().finishes().collect::<Vec<_>>();
                assert_eq!(finishes.len(), if tool == Tool::Fill { 4 } else { 0 });
                assert!(finishes
                    .iter()
                    .all(|&(_, _, f)| f == bdrpg::dungeon::Finish::Ramp));
                assert!(s.undo());
                assert_eq!(s.revision(), before);
                assert!(s.map().dungeon().at(cell).is_none());
                assert!(s.redo());
                assert_eq!(s.map().dungeon().at(cell), Some(id));
                assert_eq!(s.map().dungeon().finishes().collect::<Vec<_>>(), finishes);
                s.save().unwrap();
                assert!(s.smooth_paint_default());
                let reopened = Session::open(s.directory(), None).unwrap();
                h.state_mut().replace_session(reopened);
                h.run();
                assert_eq!(
                    h.get_by_label(finish_label(&h)).accesskit_node().toggled(),
                    Some(Toggled::False)
                );
                assert_eq!(
                    h.state()
                        .session
                        .map()
                        .dungeon()
                        .finishes()
                        .collect::<Vec<_>>(),
                    finishes
                );
            }
        }
    }

    #[test]
    fn view_band_picks_and_cycles_the_drawn_stack_without_moving_the_brush() {
        use crate::inspect::Target::{Boundary, Tile};
        use bdrpg::dungeon::{Boundary as Record, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
        use bdrpg::spatial::{Cell, Side};

        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut edits = vec![Edit::SetExteriorWalls(true)];
            for (i, (ticks, kind)) in [(50, BoundaryKind::Door), (60, BoundaryKind::Wall)]
                .into_iter()
                .enumerate()
            {
                let id = NodeId(i as u64 + 1);
                edits.push(Edit::Paint(
                    id,
                    Cell {
                        x: 0,
                        z: 0,
                        level: Elevation::from_tenths(ticks).unwrap(),
                    },
                ));
                edits.push(Edit::SetBoundary(
                    id,
                    Side::North,
                    Record {
                        id: BoundaryId(id.0),
                        kind,
                    },
                ));
            }
            let dungeon = Dungeon::default().edited(&edits).unwrap();
            let path = root.path().join("authored-stack");
            std::fs::create_dir(&path).unwrap();
            let mut editor = crate::shortcuts::tests::editor(root.path());
            editor.session = crate::authored_fixture::open(&path, &dungeon);
            let mut h = paint_height_harness_for_editor(editor, scale);
            let session = &mut h.state_mut().session;
            let side = |id| {
                Boundary(
                    session.map().dungeon().floors()[&NodeId(id)].edge(Side::North),
                    BoundaryId(id),
                )
            };
            let (door, wall) = (side(1), side(2));
            let revision = session.revision();
            session.elevation = "5.1".parse().unwrap();
            session.tool = Tool::Erase;
            h.run();
            let center = tile_center(&h, 0, 0);
            h.hover_at(center);
            h.run();
            assert!(h.output().shapes.iter().any(|shape| matches!(&shape.shape,
                egui::Shape::Text(text) if text.galley.text().contains("#2 at 0.6")
                    && text.galley.text().contains("Empty at 0.51")
                    && shape.clip_rect.contains_rect(text.visual_bounding_rect())
            )));
            for tool in [Tool::Erase, Tool::Fill, Tool::Clear] {
                h.state_mut().session.tool = tool;
                h.run();
                let at =
                    tile_center(&h, 0, 0) - vec2(0., if tool == Tool::Clear { 18. } else { 0. });
                if tool == Tool::Clear {
                    h.hover_at(at);
                    h.run();
                    assert!(h.output().shapes.iter().any(|shape| matches!(&shape.shape,
                        egui::Shape::Text(text) if text.galley.text() == "Wall #2 at 0.6 · Brush 0.51"
                    )));
                }
                elevation_button(&mut h, at, true);
                elevation_button(&mut h, at, false);
                h.run();
                assert_eq!(h.state().session.revision(), revision);
            }

            h.get_by_label("Outliner").click();
            h.run();
            h.get_by_label("Band 1");
            let lower = Tile(NodeId(1));
            let upper = Tile(NodeId(2));
            for (offset, expected) in [
                (0., upper),
                (0., lower),
                (0., upper),
                (18., wall),
                (18., upper),
                (18., door),
                (18., lower),
                (18., wall),
            ] {
                let at = tile_center(&h, 0, 0) - vec2(0., offset);
                elevation_button(&mut h, at, true);
                h.run();
                elevation_button(&mut h, at, false);
                h.run();
                let editor = h.state();
                assert_eq!(
                    editor.canvas.inspection.current(&editor.session),
                    Some(expected)
                );
                assert_eq!(editor.session.elevation.tenths(), 51);
                assert_eq!(editor.session.revision(), revision);
            }
            assert!(h.query_by_label("Frame selection").is_none());
            assert!(h.query_by_label("Frame").is_none());
            h.get_by_label("Wall #2 · Elev. 0.6").click_secondary();
            h.run();
            h.get_by_label("Frame selection").click();
            h.run();
            let editor = h.state();
            assert_eq!(editor.canvas.drawn.unwrap().1.center, vec2(0.5, 0.));
            assert_eq!(
                editor.canvas.inspection.current(&editor.session),
                Some(wall)
            );
            assert_eq!(editor.session.elevation.tenths(), 51);
            assert_eq!(editor.session.revision(), revision);
        }
    }

    #[test]
    fn view_toggles_elevation_colors_without_editing_the_map() {
        let root = tempfile::tempdir().unwrap();
        let mut harness = harness(root.path());
        harness.run();
        assert!(!harness.state().canvas.color_elevations);
        harness.get_by_label("View").click();
        harness.run();
        assert!(harness.query_by_label("Generated walls").is_none());
        harness.get_by_label("Color by elevation").click();
        harness.run();
        let editor = harness.state();
        assert!(editor.canvas.color_elevations);
        assert!(editor.canvas.show_grid);
        assert!(!editor.session.unsaved() && !editor.session.can_undo());
    }

    #[test]
    fn auto_wall_changes_future_paint_not_existing_stored_sides() {
        use bdrpg::dungeon::BoundaryKind;
        use bdrpg::spatial::{Cell, Side};
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), 1.);
        let first = Cell::new(0, 0, 0);
        let second = Cell::new(1, 0, 0);
        let point = tile_center(&h, first.x, first.z);
        elevation_button(&mut h, point, true);
        elevation_button(&mut h, point, false);
        h.run();
        let session = &h.state().session;
        let before = session.map().dungeon().boundaries().clone();
        let revision = session.revision();
        assert_eq!(before.len(), 4);
        for side in Side::ALL {
            assert_eq!(before[&first.edge(side)].kind, BoundaryKind::Wall);
        }

        h.get_by_label("Auto Wall").click();
        h.run();
        let session = &h.state().session;
        assert!(!session.map().dungeon().exterior_walls());
        assert_eq!(session.map().dungeon().boundaries(), &before);
        assert_eq!(session.revision(), revision + 1);
        // Even with Auto Wall off, painting the new adjacent floor joins the
        // newly shared wall. It creates no missing exterior walls of its own.
        let point = tile_center(&h, second.x, second.z);
        elevation_button(&mut h, point, true);
        elevation_button(&mut h, point, false);
        h.run();
        let session = &mut h.state_mut().session;
        let map = session.map().dungeon();
        assert!(map.at(second).is_some());
        assert_eq!(map.boundaries().len(), 3);
        let shared = first.edge(Side::East);
        assert!(!map.boundaries().contains_key(&shared));
        for (&edge, wall) in before.iter().filter(|(edge, _)| **edge != shared) {
            assert_eq!(&map.boundaries()[&edge], wall);
        }
        assert_eq!(session.revision(), revision + 2);
        assert!(session.undo());
        assert_eq!(session.map().dungeon().boundaries(), &before);
        assert!(!session.map().dungeon().exterior_walls());
        assert!(session.map().dungeon().at(second).is_none());
        assert!(session.undo());
        assert_eq!(session.map().dungeon().boundaries(), &before);
        assert!(session.map().dungeon().exterior_walls());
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
            for (key, value) in [("Map", "1"), ("Tile Spaces", "16"), ("Boundaries", "34")] {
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
        editor.session.elevation = "6.1".parse().unwrap();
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
        assert_eq!(editor.session.elevation, Elevation::from_level(0));
        assert!(!editor.session.can_undo());
        assert!(editor.session.compiled().floors().is_empty());
        let other = View::new(vec2(-10., 30.), 55.);
        editor.canvas.set_view(other);
        editor.session.elevation = "-5".parse().unwrap();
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
        assert_eq!(editor.session.elevation, "6.1".parse().unwrap());
        harness.get_by_label("Band 1");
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
        assert_eq!(editor.session.elevation, "-5".parse().unwrap());
        harness.get_by_label("Band -1");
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

    fn queue_map_list_button(h: &mut Harness<'_, Editor>, pos: egui::Pos2, pressed: bool) {
        h.input_mut().events.push(egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        });
    }

    fn queue_map_list_click(h: &mut Harness<'_, Editor>, pos: egui::Pos2) {
        h.input_mut().events.push(egui::Event::PointerMoved(pos));
        queue_map_list_button(h, pos, true);
        queue_map_list_button(h, pos, false);
    }

    #[test]
    fn map_tabs_count_the_click_that_finishes_a_name() {
        for scale in [1., 1.5] {
            for (edited, active) in [(1, 1), (3, 1), (4, 4)] {
                let root = tempfile::tempdir().unwrap();
                let mut h = tab_workspace(root.path(), scale);
                if edited == 4 {
                    h.get_by_role_and_label(Role::Button, "+").click();
                } else {
                    open_row_menu(&mut h, edited);
                    h.get_by_role_and_label(Role::Button, "Rename").click();
                }
                h.run();
                h.get_by_role(Role::TextInput).type_text("Garden");
                h.run();

                let court = h.get_by_label("2  Court").rect().center();
                h.hover_at(court);
                h.step();
                queue_map_list_button(&mut h, court, true);
                h.step();
                assert!(h.state().renaming.is_some());
                assert_eq!(h.state().selected, MapId(active));

                queue_map_list_button(&mut h, court, false);
                h.input_mut().events.push(egui::Event::Text("8".into()));
                h.step();
                let editor = h.state();
                assert!(editor.renaming.is_none());
                assert_eq!(
                    editor.session.project().maps()[&MapId(edited)].name,
                    "Garden8"
                );
                assert_eq!(editor.session.map_id(), MapId(active));
                assert_eq!(editor.selected, MapId(2));

                queue_map_list_click(&mut h, court);
                h.run();
                assert_eq!(h.state().session.map_id(), MapId(2));
            }
        }
    }

    #[test]
    fn map_name_undo_stays_in_the_current_edit() {
        use crate::dialogs::{request, After};

        let command = egui::Modifiers::CTRL | egui::Modifiers::COMMAND;
        let redo = command | egui::Modifiers::SHIFT;
        let start_rename = |h: &mut Harness<'static, Editor>| {
            open_row_menu(h, 3);
            h.get_by_role_and_label(Role::Button, "Rename").click();
            h.run_steps(2);
            assert!(h.get_by_role(Role::TextInput).is_focused());
        };
        let draft = |h: &Harness<'_, Editor>| h.get_by_role(Role::TextInput).value().unwrap();

        for scale in [1., 1.5] {
            for another_project in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let mut h = tab_workspace(root.path(), scale);
                start_rename(&mut h);
                h.get_by_role(Role::TextInput).type_text("Cancelled name");
                h.step();
                // Let egui checkpoint the draft before cancelling it.
                h.input_mut().time = Some(h.ctx.input(|i| i.time) + 3.);
                h.step();
                h.key_press(Key::Escape);
                h.run();
                assert_eq!(h.state().session.project().maps()[&MapId(3)].name, "Walk");
                assert!(!h.state().session.unsaved());

                let (original, target, label) = if another_project {
                    let other = root.path().join("other");
                    let mut session = Session::create(&other).unwrap();
                    let skipped = session.add_map("Harbor").unwrap();
                    assert_eq!(session.add_map("Gate").unwrap(), MapId(3));
                    let target = session.add_map("Road").unwrap();
                    assert!(session.delete_map(skipped));
                    session.save().unwrap();
                    request(h.state_mut(), After::Open(other));
                    ("Gate", target, "4  Road")
                } else {
                    ("Walk", MapId(2), "2  Court")
                };
                let session = &mut h.state_mut().session;
                session.begin_stroke((0.5, 0.5));
                assert!(session.finish_stroke().unwrap());
                session.save().unwrap();
                h.run();

                start_rename(&mut h);
                // Both fragments arrive in the first focused update.
                h.input_mut()
                    .events
                    .extend(["Ar", "ch"].map(|text| egui::Event::Text(text.into())));
                h.step();
                assert_eq!(draft(&h), "Arch");
                h.key_press_modifiers(command, Key::Z);
                h.step();
                assert_eq!(
                    draft(&h),
                    original,
                    "project changed: {another_project}, scale: {scale}"
                );
                h.key_press_modifiers(redo, Key::Z);
                h.step();
                assert_eq!(draft(&h), "Arch");

                let row = h.get_by_label(label).rect().center();
                h.input_mut()
                    .events
                    .extend([true, false].map(|pressed| egui::Event::Key {
                        key: Key::Z,
                        physical_key: Some(Key::Z),
                        pressed,
                        repeat: false,
                        modifiers: command,
                    }));
                queue_map_list_click(&mut h, row);
                h.step();
                let e = h.state();
                assert!(e.renaming.is_none());
                assert_eq!(e.session.project().maps()[&MapId(3)].name, original);
                assert_eq!((e.session.map_id(), e.selected), (MapId(1), target));
                assert_eq!(e.session.revision(), 1);
                assert!(!e.session.unsaved());

                h.key_press_modifiers(command, Key::Z);
                h.run();
                assert_eq!(h.state().session.revision(), 0);
                h.key_press_modifiers(redo, Key::Z);
                h.run();
                assert_eq!(h.state().session.revision(), 1);
                assert!(!h.state().session.unsaved());
            }
        }
    }

    #[test]
    fn map_tabs_rejecting_a_blank_name_does_not_count_as_a_row_click() {
        let root = tempfile::tempdir().unwrap();
        let mut h = tab_workspace(root.path(), 1.);
        open_row_menu(&mut h, 3);
        h.get_by_role_and_label(Role::Button, "Rename").click();
        h.run();
        h.get_by_role(Role::TextInput).type_text("   ");
        h.run();
        let court = h.get_by_label("2  Court").rect().center();
        queue_map_list_click(&mut h, court);
        h.step();
        assert_eq!(h.state().session.project().maps()[&MapId(3)].name, "Walk");
        assert!(!h.state().session.unsaved());
        assert_eq!(h.state().selected, MapId(1));
        assert_eq!(
            h.state().message.as_deref(),
            Some("A map needs a name, so it kept its old one")
        );
        queue_map_list_click(&mut h, court);
        h.run();
        assert_eq!(h.state().selected, MapId(2));
        assert_eq!(h.state().session.map_id(), MapId(1));
    }

    #[test]
    fn map_tabs_ignore_the_old_row_bounds_when_a_name_wraps() {
        let root = tempfile::tempdir().unwrap();
        let mut h = tab_workspace(root.path(), 1.5);
        open_row_menu(&mut h, 2);
        h.get_by_role_and_label(Role::Button, "Rename").click();
        h.run();
        let long = "Gallery overlooking the court and the steps to the garden";
        h.get_by_role(Role::TextInput).type_text(long);
        h.run();
        let walk = h.get_by_label("3  Walk").rect().center();
        queue_map_list_click(&mut h, walk);
        h.step();
        assert_eq!(h.state().selected, MapId(3));

        queue_map_list_click(&mut h, walk);
        h.run_steps(3);
        assert!(h.get_by_label(&format!("2  {long}")).rect().contains(walk));
        assert_eq!(h.state().session.map_id(), MapId(1));

        queue_map_list_click(&mut h, walk);
        h.step();
        assert_eq!(h.state().selected, MapId(2));
        assert_eq!(h.state().session.map_id(), MapId(1));
        queue_map_list_click(&mut h, walk);
        h.run();
        assert_eq!(h.state().session.map_id(), MapId(2));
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
                for _ in 0..count {
                    queue_map_list_click(&mut h, pos);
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
    fn map_tabs_time_the_two_clicks_on_that_row() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = tab_workspace(root.path(), scale);
            let court = h.get_by_label("2  Court").rect().center();
            let walk = h.get_by_label("3  Walk").rect().center();
            queue_map_list_click(&mut h, walk);
            h.run_steps(5);
            queue_map_list_click(&mut h, court);
            h.run_steps(24);
            queue_map_list_click(&mut h, court);
            h.step();
            assert_eq!(
                h.state().session.map_id(),
                MapId(1),
                "the pair was 400 ms apart"
            );
            assert_eq!(h.state().selected, MapId(2));

            h.input_mut().events.extend([
                egui::Event::WindowFocused(false),
                egui::Event::WindowFocused(true),
            ]);
            h.step();
            queue_map_list_click(&mut h, court);
            h.step();
            assert_eq!(
                h.state().session.map_id(),
                MapId(1),
                "focus loss broke the pair"
            );

            queue_map_list_click(&mut h, court);
            h.run();
            assert_eq!(
                h.state().session.map_id(),
                MapId(2),
                "a fresh quick pair opens"
            );
        }
    }

    #[test]
    fn map_tabs_do_not_pair_a_release_with_the_next_click() {
        for scale in [1., 1.5] {
            for same_row in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let mut h = tab_workspace(root.path(), scale);
                let court = h.get_by_label("2  Court").rect().center_bottom() - vec2(0., 0.5);
                let walk = h.get_by_label("3  Walk").rect().center_top() + vec2(0., 0.5);
                let start = if same_row { walk } else { court };
                h.hover_at(start);
                h.step();
                queue_map_list_button(&mut h, start, true);
                h.step();
                h.input_mut().events.push(egui::Event::PointerMoved(walk));
                queue_map_list_button(&mut h, walk, false);
                queue_map_list_click(&mut h, walk);
                h.run();
                assert_eq!(
                    h.state().session.map_id(),
                    MapId(if same_row { 3 } else { 1 })
                );
                assert_eq!(h.state().selected, MapId(3));
            }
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
        assert!(tab.rect().bottom() <= harness.get_by_label("Zoom").rect().top());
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
            "Could not save: {}. No project was replaced, and your edits are still open",
            "folder/".repeat(40)
        );
        let warning = "Elevation -3276.8 is read-only (edit -1.2 to 1.2)";
        for (width, scale) in [(800.0, 1.0), (1200.0, 1.5), (1280.0, 1.5), (1366.0, 1.0)] {
            let root = tempfile::tempdir().unwrap();
            let mut editor = crate::shortcuts::tests::editor(root.path());
            let id = editor.session.map_id();
            assert!(editor.session.rename_map(id, &name));
            editor.session.elevation = Elevation::from_level(i16::MIN);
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
            h.state_mut().session.elevation = Elevation::from_level(0);
            h.state_mut().message = None;
            h.run();
            assert_eq!(visible(&h, "Saved"), "Saved");
            let playable = "Start not set";
            assert_eq!(visible(&h, playable), playable);
            let saved = h.get_by_label("Saved").rect();
            let verdict = h.get_by_label(playable).rect();
            assert!(verdict.y_range().intersects(saved.y_range()));
        }
    }

    #[test]
    fn brushes_have_no_height_toggle_and_clear_title_in_narrowest_column() {
        let root = tempfile::tempdir().unwrap();
        let mut h = Harness::builder()
            .with_size(vec2(150., 300.))
            .build_ui_state(brushes_panel, crate::shortcuts::tests::editor(root.path()));
        h.run();
        let title = h.get_by_label("Brushes").rect();
        let floor = brush(&h, "Floor").rect();
        assert!(h.query_by_label("Exact height").is_none());
        assert!(
            !title.intersects(floor),
            "title {title:?} overlaps Floor {floor:?}"
        );
    }

    #[test]
    fn draw_size_is_one_button_that_cycles_one_two_three() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            brush(&h, "Wall").click();
            h.run();
            assert!(h.query_by_label("Size").is_none());
            let label = h.get_by_label("Draw Size").rect();
            for (width, next) in [(1, 2), (2, 3), (3, 1), (1, 2)] {
                assert_eq!(h.state().session.brush_size.width(), width);
                let name = format!("Draw Size {width}");
                let button = h.get_by_role_and_label(Role::Button, &name);
                assert!(button.rect().left() >= label.right());
                assert!(button.rect().y_range().intersects(label.y_range()));
                for other in [1, 2, 3].into_iter().filter(|&w| w != width) {
                    let name = format!("Draw Size {other}");
                    assert!(h.query_by_label(&name).is_none(), "{name}");
                }
                assert!(h.output().shapes.iter().any(|shape| matches!(&shape.shape,
                    egui::Shape::Text(text) if text.galley.text() == width.to_string()
                        && button.rect().contains_rect(text.visual_bounding_rect()))));
                button.click();
                h.run();
                assert_eq!(h.state().session.brush_size.width(), next);
            }
            assert!(!h.state().session.unsaved());
            h.get_by_label("Rectangle").click();
            h.run();
            assert!(h.query_by_label("Draw Size").is_none());
            assert!(h.query_by_label_contains("Draw Size ").is_none());
        }
    }

    #[test]
    fn zoom_buttons_match_add_map_and_the_label_reads_zoom() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            h.run();
            let add = h.get_by_role_and_label(Role::Button, "+").rect();
            let zoom = h.get_by_label("Zoom").rect();
            let mut right = zoom.right();
            for name in ["Zoom in", "Zoom out"] {
                let button = h.get_by_role_and_label(Role::Button, name).rect();
                assert!(
                    (button.width() - add.width()).abs() < 0.01,
                    "{name} {button:?} {add:?}"
                );
                assert!(
                    (button.height() - add.height()).abs() < 0.01,
                    "{name} {button:?} {add:?}"
                );
                assert!(button.left() >= right);
                assert!(button.y_range().intersects(zoom.y_range()));
                right = button.right();
            }
            let before = h.state().canvas.drawn.unwrap().1;
            h.get_by_role_and_label(Role::Button, "Zoom in").click();
            h.run();
            assert!(h.state().canvas.drawn.unwrap().1.zoom > before.zoom);
            assert!(h.query_by_label("Map View").is_none());
        }
    }

    #[test]
    fn elevation_field_fits_minus_twelve_hundredths_and_grows_only_for_a_wider_height() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            let style = h.ctx.global_style();
            let padding = style.spacing.button_padding.x;
            let font = style.drag_value_text_style.resolve(&style);
            let text_width = |text: &str| {
                h.ctx
                    .fonts_mut(|f| {
                        f.layout_no_wrap(text.into(), font.clone(), egui::Color32::WHITE)
                    })
                    .size()
                    .x
            };
            let sized = text_width("-12.00") + 2. * padding;
            // Before 2026-12-20 the field was sized for the lowest stored height.
            let old = (text_width("−3276.80") + 2. * padding).max(style.spacing.interact_size.x);
            for (tenths, shown) in [(0, "0.0"), (-117, "-1.17"), (120, "1.2"), (-120, "-1.2")] {
                h.state_mut().session.elevation = Elevation::from_tenths(tenths).unwrap();
                h.run();
                let field = h.get_by_role(Role::SpinButton).rect();
                assert!(
                    field.width() >= sized - 0.5 && field.width() <= sized + 6.,
                    "{tenths} {field:?} {sized}"
                );
                assert!(field.width() <= old - 10., "{tenths} {field:?} {old}");
                assert!(
                    h.output().shapes.iter().any(|shape| matches!(&shape.shape,
                    egui::Shape::Text(text) if text.galley.text() == shown
                        && !text.galley.elided
                        && field.contains_rect(text.visual_bounding_rect()))),
                    "{shown}"
                );
                let up = h
                    .get_by_role_and_label(Role::Button, "Increase elevation")
                    .rect();
                assert!(up.left() >= field.right());
            }
            // A read-only height wider than −12.00 widens the field to show it whole.
            h.state_mut().session.elevation = Elevation::from_level(-10000);
            h.run();
            let field = h.get_by_role(Role::SpinButton).rect();
            assert!(field.width() > sized + 1.0, "{field:?}");
            assert!(h.output().shapes.iter().any(|shape| matches!(&shape.shape,
                egui::Shape::Text(text) if text.galley.text() == "-1000.0"
                    && field.contains_rect(text.visual_bounding_rect()))));
            let up = h
                .get_by_role_and_label(Role::Button, "Increase elevation")
                .rect();
            assert!(up.left() >= field.right());
            // The toolbar reserved the wider field, so the band label still follows the arrows.
            let band = h.get_by_label_contains("Band ").rect();
            // The toolbar's usual 4-point gap, as between the arrows and the field.
            assert!(band.left() >= up.right() + 3.5, "{band:?} {up:?}");
        }
    }
}
