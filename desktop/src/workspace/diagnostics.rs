//! Only the active map owns projected rows, badges and an optional graph.
#[cfg(test)]
mod custom_surface_tests;
mod overlays;
mod reachability;
pub(crate) use reachability::Reachability;
#[cfg(test)]
mod tests;

use super::inventory::{allowed, clicked};
use crate::canvas::{Inspection, View};
use crate::diagnoses::{self, Kind, Row};
use crate::inspect::Target;
use crate::Editor;
use bdrpg::dungeon::Dungeon;
use bdrpg::navigation::LinkId;
use bdrpg::project::MapId;
use bevy_egui::egui::{self, pos2, vec2, Button, Rect, ScrollArea, Ui};
use editor_model::{Rejection, Session};
use std::collections::BTreeSet;

// The inspected object can be related to several problems, including both directions of a link.
pub(super) struct Choice {
    source: (MapId, u64),
    inspected: Option<Target>,
    kind: Kind,
    subject: Option<Target>,
    link: Option<LinkId>,
}

pub(crate) struct Diagnostics {
    source: Option<(MapId, u64, Option<Rejection>)>,
    rows: Vec<Row>,
    filter: Option<Kind>,
    visible: Vec<usize>,
    selected: Option<usize>,
    pub(super) choice: Option<Choice>,
    // None for Map List; Some(None) for the Outliner inspecting the map itself.
    inspected: Option<Option<Target>>,
    reveal: bool,
    pub(crate) show_markers: bool,
    hidden: BTreeSet<Kind>,
    markers: overlays::Markers,
    pub(crate) show_links: bool,
    show_physical_verdicts: bool,
    links: Option<overlays::Links>,
}

impl Default for Diagnostics {
    fn default() -> Self {
        Self {
            source: None,
            rows: Vec::new(),
            filter: None,
            visible: Vec::new(),
            selected: None,
            choice: None,
            inspected: None,
            reveal: false,
            show_markers: true,
            hidden: BTreeSet::new(),
            markers: overlays::Markers::default(),
            show_links: false,
            show_physical_verdicts: false,
            links: None,
        }
    }
}

impl Diagnostics {
    pub(crate) fn refresh(&mut self, session: &Session, inspection: Option<&Inspection>) {
        let source = (session.map_id(), session.revision(), session.rejection());
        let current = inspection.map(|i| i.current(session));
        if self.source != Some(source) {
            self.choice = self
                .choice
                .take()
                .filter(|c| c.source == (source.0, source.1));
            self.source = Some(source);
            self.rows = diagnoses::rows(session);
            self.selected = None;
            self.links = None;
            self.inspected = current;
            self.refilter(session.map().dungeon());
        } else if self.inspected != current {
            self.inspected = current;
            self.follow_inspector();
        }
    }

    fn refilter(&mut self, map: &Dungeon) {
        self.visible = (0..self.rows.len())
            .filter(|&i| self.filter.is_none_or(|kind| self.rows[i].kind == kind))
            .collect();
        self.markers = overlays::Markers::build(self, map);
        if self.choice.is_some()
            || !self
                .selected
                .is_some_and(|i| self.visible.binary_search(&i).is_ok())
        {
            self.follow_inspector();
        }
        self.reveal = true;
    }

    fn follow_inspector(&mut self) {
        self.selected = self.inspected.and_then(|target| {
            self.choice = self.choice.take().filter(|c| c.inspected == target);
            let find = |predicate: &dyn Fn(&Row) -> bool| {
                self.visible
                    .iter()
                    .copied()
                    .find(|&i| predicate(&self.rows[i]))
            };
            if let Some(choice) = &self.choice {
                if let Some(index) = find(&|row| {
                    row.kind == choice.kind
                        && row.target == choice.subject
                        && row.link == choice.link
                }) {
                    return Some(index);
                }
            }
            let target = target?;
            find(&|row| row.target == Some(target))
                .or_else(|| find(&|row| row.related.contains(&target)))
        });
        self.reveal = self.selected.is_some();
    }

    pub(super) fn selected(&self) -> Option<&Row> {
        self.selected.map(|i| &self.rows[i])
    }

    pub(crate) fn select(
        &mut self,
        index: usize,
        related: Option<Target>,
        session: &Session,
        inspection: &mut Inspection,
    ) {
        self.selected = Some(index);
        let row = &self.rows[index];
        let inspected = related.or(row.target);
        self.inspected = Some(inspected);
        self.choice = (row.kind != Kind::Rejected).then_some(Choice {
            source: (session.map_id(), session.revision()),
            inspected,
            kind: row.kind,
            subject: row.target,
            link: row.link,
        });
        match inspected {
            Some(target) => inspection.select(session.map_id(), target),
            None => inspection.select_map(session.map_id()),
        }
        inspection.reveal = true;
        self.reveal = true;
    }

    fn select_and_frame(
        &mut self,
        index: usize,
        action: Action,
        session: &Session,
        inspection: &mut Inspection,
        drawn: Option<(Rect, View)>,
    ) -> Option<FrameRequest> {
        self.select(index, action.related(), session, inspection);
        frame_request(&self.rows[index], action, session.map().dungeon(), drawn)
    }

    fn controls(
        &mut self,
        ui: &mut Ui,
        map: &Dungeon,
        picking: bool,
        can_analyze: bool,
        serial: u64,
    ) -> (bool, bool) {
        let mut analyze = false;
        diagnostic_header(ui, |ui| {
            ui.menu_button("Overlays", |ui| {
                ui.checkbox(&mut self.show_links, "Links")
                    .on_hover_text("Links touching this elevation. Cyan lines connect neighbours. Violet arrows show portals. A link need not be passable.");
                ui.add_enabled_ui(self.show_links, |ui| {
                    ui.checkbox(&mut self.show_physical_verdicts, "Physical verdicts")
                        .on_hover_text("Show the compiled clearance of ordinary neighbour links, not permission or route selection.");
                    if self.show_physical_verdicts {
                        ui.label("Solid: all clear\nDashed: all blocked\nDash-dot: mixed\nDotted: unknown");
                        ui.label("×N: stacked pairs.\nBoth directions count.\nZoom in for short links and counts.");
                        ui.label("Physical only, not permission.\nNo line does not mean clear.\nPortals stay violet.");
                    }
                });
                ui.separator();
                ui.checkbox(&mut self.show_markers, "Markers")
                    .on_hover_text("Show problems from the filtered list on the map.");
                ui.add_enabled_ui(self.show_markers, |ui| {
                    for kind in Kind::ALL {
                        let mut show = !self.hidden.contains(&kind);
                        if ui.checkbox(&mut show, kind.label()).changed() {
                            if show {
                                self.hidden.remove(&kind);
                            } else {
                                self.hidden.insert(kind);
                            }
                            self.markers = overlays::Markers::build(self, map);
                        }
                    }
                });
            });
            analyze = reachability::analyze_button(ui, can_analyze, serial);
        });
        let inspect = ui.horizontal(|ui| {
            let mut filter = self.filter;
            let text = format!("{} ({})", filter.map_or("All kinds", Kind::label), self.visible.len());
            egui::ComboBox::from_id_salt("diagnostic_kind")
                .selected_text(&text)
                .width(ui.available_width() - 58.)
                .truncate()
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut filter, None, "All kinds");
                    for kind in Kind::ALL {
                        ui.selectable_value(&mut filter, Some(kind), kind.label());
                    }
                })
                .response.on_hover_text(format!("Filter by kind · {text}"));
            if filter != self.filter {
                self.filter = filter;
                self.refilter(map);
                ui.ctx().request_repaint();
            }
            clicked(&ui.selectable_label(picking, "Inspect")
                .on_hover_text("Click a map marker to inspect a problem. Click again to cycle. Choose a brush to paint."))
        }).inner;
        (inspect, analyze)
    }
}

pub(super) fn refresh(editor: &mut Editor) {
    editor.canvas.diagnostics.refresh(
        &editor.session,
        editor.inventory.as_ref().map(|_| &editor.canvas.inspection),
    );
}

// The dock's minimum *outer* size is 170 points, so reserve room for both
// readable actions inside the panel and header margins. Only this narrow
// header uses compact horizontal spacing; keep normal button height.
fn diagnostic_header(ui: &mut Ui, right: impl FnOnce(&mut Ui)) {
    if ui.available_width() >= 212. {
        super::header(ui, "Diagnostics", right);
        return;
    }
    egui::Frame::new()
        .fill(if ui.visuals().dark_mode {
            super::HEADER
        } else {
            egui::Color32::from_gray(222)
        })
        .inner_margin(egui::Margin::symmetric(2, 3))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.x = 2.;
            ui.spacing_mut().button_padding.x = 2.;
            ui.horizontal(|ui| {
                let heading = ui.strong("Diag.");
                heading.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Label,
                        heading.enabled(),
                        "Diagnostics",
                    )
                });
                heading.on_hover_text("Diagnostics");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), right);
            });
        });
}

pub(super) fn describe(ui: &mut Ui, row: &Row) {
    ui.strong(&row.label);
    ui.label(&row.detail);
    if !row.context.is_empty() {
        ui.label(&row.context);
    }
}

#[derive(Clone, Copy)]
enum Action {
    Inspect,
    Related { target: Target, frame: bool },
    Frame,
}

impl Action {
    fn related(self) -> Option<Target> {
        match self {
            Self::Related { target, .. } => Some(target),
            _ => None,
        }
    }
}

// The shown label and the action it hands to Diagnostics are one value. Keep
// the ordinary Inspect behavior and add an explicit framing choice only for a
// related custom surface.
fn related_menu_items(target: Target, map: &Dungeon) -> impl Iterator<Item = (String, Action)> {
    let name = target.name(map);
    let inspect = (
        format!("Inspect {name}"),
        Action::Related {
            target,
            frame: false,
        },
    );
    let frame = matches!(target, Target::CustomSurface(_)).then(|| {
        (
            format!("Inspect and frame {name}"),
            Action::Related {
                target,
                frame: true,
            },
        )
    });
    std::iter::once(inspect).chain(frame)
}

#[derive(Debug, PartialEq)]
enum FrameRequest {
    Selection(Rect),
    Map,
}

fn frame_request(
    row: &Row,
    action: Action,
    map: &Dungeon,
    drawn: Option<(Rect, View)>,
) -> Option<FrameRequest> {
    let Some(bounds) = selected_bounds(row, action.related(), map) else {
        return matches!(action, Action::Frame).then_some(FrameRequest::Map);
    };
    let offscreen = drawn.is_some_and(|(frame, view)| {
        !frame.contains(view.to_screen(frame, bounds.min))
            || !frame.contains(view.to_screen(frame, bounds.max))
    });
    (offscreen || matches!(action, Action::Frame | Action::Related { frame: true, .. }))
        .then_some(FrameRequest::Selection(bounds))
}

pub(super) fn show(ui: &mut Ui, editor: &mut Editor) {
    refresh(editor);
    editor.reachability.refresh(ui.ctx(), &editor.session);
    if editor.reachability.visible() {
        reachability::show(ui, editor);
        return;
    }
    let can_analyze = reachability::can_start(ui, editor);
    let serial = reachability::serial(editor);
    let map = editor.session.map().dungeon();
    let d = &mut editor.canvas.diagnostics;
    let (inspect, analyze) = d.controls(
        ui,
        map,
        editor.canvas.inspection.picking(),
        can_analyze,
        serial,
    );
    let mut action = None;
    if d.visible.is_empty() {
        ui.weak(if d.rows.is_empty() {
            "No problems found."
        } else {
            "No problems of this kind."
        });
    } else {
        let mut list = ScrollArea::vertical()
            .id_salt("diagnostics")
            .auto_shrink(false)
            .min_scrolled_height(0.);
        let height = ui.spacing().interact_size.y;
        if std::mem::take(&mut d.reveal) {
            let at = d
                .selected
                .and_then(|index| d.visible.binary_search(&index).ok())
                .unwrap_or(0);
            let step = height + ui.spacing().item_spacing.y;
            let offset = at as f32 * step + (height - ui.available_height()) / 2.;
            let end =
                d.visible.len() as f32 * step - ui.spacing().item_spacing.y - ui.available_height();
            list = list.vertical_scroll_offset(offset.clamp(0., end.max(0.)));
        }
        let owner = editor.session.map_id();
        list.show_rows(ui, height, d.visible.len(), |ui, range| {
            for &i in &d.visible[range] {
                let row = &d.rows[i];
                let key = (
                    owner.0,
                    editor.session.revision(),
                    i,
                    &row.label,
                    &row.detail,
                    &row.context,
                );
                ui.push_id(key, |ui| {
                    let button = Button::selectable(d.selected == Some(i), &row.label)
                        .min_size(vec2(ui.available_width(), height))
                        .truncate();
                    let response = ui.add(button).on_hover_ui(|ui| describe(ui, row));
                    if clicked(&response) || response.secondary_clicked() {
                        action = Some((i, Action::Inspect));
                    }
                    response.context_menu(|ui| {
                        let frame = if row.target.is_some() || row.cell.is_some() {
                            "Frame problem"
                        } else {
                            "Frame map"
                        };
                        if clicked(&ui.button(frame)) {
                            action = Some((i, Action::Frame));
                            ui.close();
                        }
                        for &target in row.target.iter().chain(&row.related) {
                            for (label, related_action) in related_menu_items(target, map) {
                                if clicked(&ui.button(label)) {
                                    action = Some((i, related_action));
                                    ui.close();
                                }
                            }
                        }
                    });
                });
            }
        });
    }
    if analyze {
        reachability::analyze(ui.ctx(), editor);
    } else if (inspect || action.is_some()) && allowed(ui.ctx(), editor) {
        editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());
        editor
            .canvas
            .change_mode(&mut editor.session, crate::canvas::MapMode::Pointer);
        editor.inventory.get_or_insert_default();
        let canvas = &mut editor.canvas;
        if let Some((index, action)) = action {
            match canvas.diagnostics.select_and_frame(
                index,
                action,
                &editor.session,
                &mut canvas.inspection,
                canvas.drawn,
            ) {
                Some(FrameRequest::Selection(bounds)) => canvas.frame_selection(bounds),
                Some(FrameRequest::Map) => canvas.frame_map(),
                None => {}
            }
        } else {
            canvas.inspection.reveal = true;
        }
        ui.ctx().request_repaint();
    }
}

fn selected_bounds(row: &Row, related: Option<Target>, map: &Dungeon) -> Option<Rect> {
    // A missing custom surface must not frame the diagnosed floor or route instead.
    match related {
        Some(target @ Target::CustomSurface(_)) => target.bounds(map),
        _ => related
            .and_then(|target| target.bounds(map))
            .or_else(|| bounds(row, map)),
    }
}

fn bounds(row: &Row, map: &Dungeon) -> Option<Rect> {
    if let Some(cell) = row.cell {
        return Some(Rect::from_min_size(
            pos2(cell.x as f32, cell.z as f32),
            vec2(1., 1.),
        ));
    }
    let first = row.target?.bounds(map)?;
    if let Some((from, to)) = neighbour(row) {
        return Some(from.bounds(map)?.union(to.bounds(map)?));
    }
    Some(first)
}

fn neighbour(row: &Row) -> Option<(Target, Target)> {
    match row.link? {
        bdrpg::navigation::LinkId::Neighbor(from, to) => {
            Some((Target::Tile(from), Target::Tile(to)))
        }
        bdrpg::navigation::LinkId::Transition(_) => None,
    }
}
