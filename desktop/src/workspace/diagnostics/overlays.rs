use super::{describe, neighbour, Diagnostics};
use crate::canvas::View;
use crate::diagnoses::Kind;
use crate::inspect::{representative, Target};
use bdrpg::dungeon::Dungeon;
use bdrpg::navigation::LinkId;
use bdrpg::spatial::{Cell, Elevation};
use bevy_egui::egui::{self, pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Response};
use editor_model::Session;
use std::collections::BTreeMap;

pub(super) const AMBER: Color32 = Color32::from_rgb(255, 188, 89);
pub(super) const GENERATED: Color32 = Color32::from_rgb(98, 201, 209);
pub(super) const AUTHORED: Color32 = Color32::from_rgb(193, 161, 255);
const INK: Color32 = Color32::from_rgb(35, 28, 24);

#[derive(Default)]
pub(super) struct Markers {
    // All elevations at the same point share one badge, in list order.
    tiles: BTreeMap<(i32, i32), Vec<usize>>,
    map: Vec<usize>,
}

impl Markers {
    pub(super) fn build(diagnostics: &Diagnostics, map: &Dungeon) -> Self {
        let mut result = Self::default();
        for &i in &diagnostics.visible {
            let row = &diagnostics.rows[i];
            if diagnostics.hidden.contains(&row.kind) {
                continue;
            }
            let cell = match row.target {
                Some(Target::Tile(id) | Target::Start(id)) => Some(map.floors()[&id]),
                Some(Target::Link(id)) => Some(map.floors()[&map.transitions()[&id].from]),
                Some(Target::Boundary(edge, _)) => representative(map, edge).map(|(cell, _)| cell),
                // Custom surfaces are related obstructions, not floor markers.
                Some(Target::CustomSurface(_)) | None => row.cell,
            };
            if let Some(cell) = cell {
                result.tiles.entry((cell.z, cell.x)).or_default().push(i);
            } else {
                result.map.push(i);
            }
        }
        result
    }
}

// Leave both cell centres and painted edges available for ordinary picks.
fn badge(x: i32, z: i32) -> Pos2 {
    pos2(x as f32 + 0.73, z as f32 + 0.27)
}

fn map_badge(frame: Rect) -> Rect {
    Rect::from_min_size(frame.right_top() + vec2(-116., 8.), vec2(108., 20.))
}

impl Diagnostics {
    fn group(&self, frame: Rect, view: View, at: Pos2) -> Option<&[usize]> {
        if !self.show_markers {
            return None;
        }
        if !self.markers.map.is_empty() && map_badge(frame).contains(at) {
            return Some(&self.markers.map);
        }
        let world = view.to_world(frame, at);
        let (x, z) = (world.x.floor() as i32, world.y.floor() as i32);
        let group = self.markers.tiles.get(&(z, x))?;
        let center = view.to_screen(frame, badge(x, z));
        (at.distance(center) <= (view.zoom * 0.27).min(9.)).then_some(group)
    }

    pub(crate) fn marker_at(&self, frame: Rect, view: View, at: Pos2) -> Option<usize> {
        let group = self.group(frame, view, at)?;
        let next = self
            .selected
            .and_then(|selected| group.binary_search(&selected).ok())
            .map_or(0, |i| (i + 1) % group.len());
        Some(group[next])
    }

    pub(crate) fn hover(&self, response: &Response, frame: Rect, view: View, picking: bool) {
        let Some(at) = response.hover_pos() else {
            return;
        };
        let Some(group) = self.group(frame, view, at) else {
            return;
        };
        let response = if picking {
            response
                .clone()
                .on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response.clone()
        };
        response.on_hover_ui_at_pointer(|ui| {
            if group.len() == 1 {
                describe(ui, &self.rows[group[0]]);
            } else {
                ui.strong(format!("{} problems here", group.len()));
                for &i in group.iter().take(6) {
                    ui.label(&self.rows[i].label);
                }
                if picking {
                    ui.label("Click again to cycle through them.");
                }
            }
            if !picking {
                ui.label(
                    "Choose Inspect in Diagnostics to select markers. Your brush still paints.",
                );
            }
        });
    }

    pub(crate) fn paint(
        &mut self,
        painter: &Painter,
        frame: Rect,
        view: View,
        visible: Rect,
        session: &Session,
        level: Elevation,
    ) {
        if self.show_links {
            if self.links.as_ref().is_none_or(|links| links.level != level) {
                self.links = Some(Links::build(session, level));
            }
            if let Some(links) = &self.links {
                links.paint(painter, frame, view, visible);
            }
        } else {
            self.links = None;
        }
        if !self.show_markers {
            return;
        }
        if let Some(row) = self
            .selected()
            .filter(|row| !self.hidden.contains(&row.kind))
        {
            let map = session.map().dungeon();
            if let Some((from, to)) = neighbour(row) {
                let center = |t: Target| view.to_screen(frame, t.bounds(map).unwrap().center());
                arrow(painter, center(from), center(to), AMBER);
            } else if let Some(cell) = row.cell {
                painter.rect_stroke(
                    Rect::from_center_size(
                        view.to_screen(frame, middle(cell)),
                        vec2(view.zoom, view.zoom),
                    ),
                    0.,
                    (2., AMBER),
                    egui::StrokeKind::Outside,
                );
            }
        }
        let range =
            (visible.top().floor() as i32, i32::MIN)..=(visible.bottom().floor() as i32, i32::MAX);
        let radius = (view.zoom * 0.25).clamp(0.6, 8.);
        for (&(z, x), group) in self.markers.tiles.range(range) {
            let anchor = badge(x, z);
            if !visible.contains(anchor) {
                continue;
            }
            let center = view.to_screen(frame, anchor);
            let active = self
                .selected
                .is_some_and(|i| group.binary_search(&i).is_ok());
            let fill = if self.rows[group[0]].kind == Kind::AbstractStair {
                AUTHORED
            } else {
                AMBER
            };
            let stroke = if active {
                (2., Color32::WHITE)
            } else {
                (1., INK)
            };
            painter.circle(center, radius, fill, stroke);
            if radius >= 4. || (radius >= 3. && group.len() > 1) {
                let text = match group.len() {
                    1 => "!".to_string(),
                    n @ 2..=99 => n.to_string(),
                    _ => "+".to_string(),
                };
                painter.text(
                    center,
                    Align2::CENTER_CENTER,
                    text,
                    FontId::proportional((radius * 1.7).clamp(7., 12.)),
                    INK,
                );
            } else if group.len() > 1 {
                painter.circle_filled(center, radius * 0.45, INK);
            }
        }
        let group = &self.markers.map;
        if !group.is_empty() {
            let badge = map_badge(frame);
            let label = if group.len() == 1 {
                self.rows[group[0]].label.clone()
            } else {
                format!("Map: {} problems", group.len())
            };
            let active = self.selected.is_some_and(|i| group.contains(&i));
            painter.rect_filled(badge, 4., if active { AMBER } else { INK });
            painter.rect_stroke(badge, 4., (1., AMBER), egui::StrokeKind::Inside);
            painter.text(
                badge.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(12.),
                if active { INK } else { AMBER },
            );
        }
    }
}

fn middle(cell: Cell) -> Pos2 {
    pos2(cell.x as f32 + 0.5, cell.z as f32 + 0.5)
}

fn arrow(painter: &Painter, a: Pos2, b: Pos2, color: Color32) {
    let stroke = (1.8, color);
    if a == b {
        painter.circle_stroke(a, 4., stroke);
    } else {
        let head = (b - a).normalized() * a.distance(b).min(20.);
        painter.line_segment([a, b - head], stroke);
        painter.arrow(b - head, head, stroke);
    }
}

pub(super) struct Links {
    level: Elevation,
    generated: Vec<[Pos2; 2]>,
    authored: Vec<[Pos2; 2]>,
}

impl Links {
    fn build(session: &Session, level: Elevation) -> Self {
        let compiled = session.compiled();
        let mut generated = Vec::new();
        let mut authored = Vec::new();
        for (id, link) in compiled.links() {
            // Generated neighbour pairs always have their reverse.
            if matches!(id, LinkId::Neighbor(a, b) if a > b) {
                continue;
            }
            let (a, b) = (compiled.floors()[&link.from], compiled.floors()[&link.to]);
            if a.level == level || b.level == level {
                let endpoints = [middle(a), middle(b)];
                match id {
                    LinkId::Neighbor(..) => generated.push(endpoints),
                    LinkId::Transition(_) => authored.push(endpoints),
                }
            }
        }
        generated.sort_unstable_by(|a, b| a[0].y.total_cmp(&b[0].y));
        Self {
            level,
            generated,
            authored,
        }
    }

    fn paint(&self, painter: &Painter, frame: Rect, view: View, visible: Rect) {
        let screen = |p| view.to_screen(frame, p);
        let first = self
            .generated
            .partition_point(|[a, _]| a.y < visible.top() - 1.);
        for &[a, b] in &self.generated[first..] {
            if a.y > visible.bottom() + 1. {
                break;
            }
            if visible.intersects(Rect::from_two_pos(a, b)) {
                painter.line_segment([screen(a), screen(b)], (1.3, GENERATED));
            }
        }
        for &[a, b] in &self.authored {
            if visible.intersects(Rect::from_two_pos(a, b)) {
                arrow(painter, screen(a), screen(b), AUTHORED);
            }
        }
    }
}
