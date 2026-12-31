//! Only the active map owns a compiled revision, a draw plan and an Outliner index.
use super::{diagnostics, inventory, MapListClicks};
use crate::canvas::View;
use crate::Editor;
use bdrpg::project::MapId;
use bdrpg::spatial::Elevation;
use bevy_egui::egui::{self, Button, Ui};

pub(crate) struct MapTabs {
    open: Vec<MapTab>,
    revealed: Option<(MapId, usize, f32)>,
    pub(super) list_clicks: MapListClicks,
}

impl MapTabs {
    pub(crate) fn new(id: MapId) -> Self {
        Self {
            open: vec![MapTab { id, saved: None }],
            revealed: None,
            list_clicks: MapListClicks::default(),
        }
    }
}

struct MapTab {
    id: MapId,
    // The active tab lives in Session and Canvas. Inspection keeps an object ID per map.
    saved: Option<TabState>,
}

struct TabState {
    view: Option<View>,
    elevation: Elevation,
    inspected_row: MapId,
    diagnostic: Option<diagnostics::Choice>,
}

impl Editor {
    // A project change can also open a different map between frames.
    pub(super) fn sync_tabs(&mut self) {
        let id = self.session.map_id();
        let maps = self.session.project().maps();
        self.tabs
            .open
            .retain(|tab| tab.id == id || (tab.saved.is_some() && maps.contains_key(&tab.id)));
        if !maps.contains_key(&self.selected) {
            self.selected = id;
        }
        let (view, diagnostic) =
            if let Some(tab) = self.tabs.open.iter_mut().find(|tab| tab.id == id) {
                let Some(saved) = tab.saved.take() else {
                    return;
                };
                self.selected = if maps.contains_key(&saved.inspected_row) {
                    saved.inspected_row
                } else {
                    id
                };
                self.session.elevation = saved.elevation;
                (saved.view, saved.diagnostic)
            } else {
                self.tabs.open.push(MapTab { id, saved: None });
                (None, None)
            };
        self.reachability.invalidate();
        self.canvas.switch_map(view);
        self.canvas.diagnostics.choice = diagnostic;
        self.tabs.list_clicks = MapListClicks::default();
        if let Some(index) = &mut self.inventory {
            *index = inventory::Inventory::default();
        }
    }

    fn switch_tab(&mut self, id: MapId) {
        let current = self.session.map_id();
        let elevation = self.session.elevation;
        let Some(tab) = self.tabs.open.iter_mut().find(|tab| tab.id == current) else {
            return;
        };
        if id == current || !self.session.open_map(id) {
            return;
        }
        tab.saved = Some(TabState {
            view: self.canvas.drawn.map(|(_, view)| view),
            elevation,
            inspected_row: self.selected,
            diagnostic: self.canvas.diagnostics.choice.take(),
        });
        self.selected = id;
        self.sync_tabs();
    }

    pub(crate) fn open_from_list(&mut self, id: MapId) {
        self.switch_tab(id);
        self.selected = self.session.map_id();
        self.tabs.revealed = None;
        self.tabs.list_clicks = MapListClicks::default();
    }
}

pub(super) fn show(ui: &mut Ui, editor: &mut Editor) {
    if editor.tabs.open.len() < 2 {
        editor.tabs.revealed = None;
        return;
    }
    let active = editor.session.map_id();
    let layout = (active, editor.tabs.open.len(), ui.available_width());
    let reveal = editor.tabs.revealed.replace(layout) != Some(layout);
    let mut switch = None;
    let mut close = None;
    let allowed = inventory::allowed(ui.ctx(), editor);
    ui.style_mut().always_scroll_the_only_direction = true;
    ui.spacing_mut().scroll = egui::style::ScrollStyle {
        foreground_color: true,
        bar_width: 6.,
        floating_width: 3.,
        dormant_handle_opacity: 0.55,
        ..egui::style::ScrollStyle::thin()
    };
    egui::ScrollArea::horizontal()
        .id_salt("map_tabs")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.;
                for tab in &editor.tabs.open {
                    let id = tab.id;
                    let name = editor.session.project().maps()[&id]
                        .name
                        .replace(['\n', '\r'], " ");
                    let title = format!("{} · {name}", id.0);
                    ui.push_id(id.0, |ui| {
                        let width = if id == active { 148. } else { 124. };
                        let response = ui
                            .add_sized(
                                [width, 22.],
                                Button::selectable(id == active, &title).truncate(),
                            )
                            .on_hover_text(&title);
                        if allowed && inventory::clicked(&response) {
                            response.surrender_focus();
                            if id != active {
                                switch = Some(id);
                            }
                        }
                        if id == active {
                            if reveal {
                                response.scroll_to_me_animation(
                                    None,
                                    egui::style::ScrollAnimation::none(),
                                );
                            }
                            return;
                        }
                        let button = ui
                            .add_sized([21., 22.], Button::new("×").frame(false))
                            .on_hover_text(format!("Close tab {title} without deleting the map"));
                        if allowed && inventory::clicked(&button) {
                            button.surrender_focus();
                            close = Some(id);
                        }
                    });
                }
            });
        });
    if let Some(id) = switch {
        editor.switch_tab(id);
        ui.ctx().request_repaint();
    } else if let Some(id) = close {
        editor.tabs.open.retain(|tab| tab.id != id);
        editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
        ui.ctx().request_repaint();
    }
}
