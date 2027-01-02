use super::{describe, neighbour, Diagnostics};
use crate::canvas::View;
use crate::inspect::{representative, Target};
use bdrpg::dungeon::Dungeon;
use bdrpg::navigation::{LinkId, Traversal};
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
            if self.links.as_ref().is_none_or(|links| {
                links.level != level || links.physical.is_some() != self.show_physical_verdicts
            }) {
                self.links = Some(Links::build(session, level, self.show_physical_verdicts));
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
            let stroke = if active {
                (2., Color32::WHITE)
            } else {
                (1., INK)
            };
            painter.circle(center, radius, AMBER, stroke);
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

/// The physical mode reports all compiled ordinary directions in a projected
/// pair of horizontal cells. A single clear direction must not hide a blocked
/// reverse direction or another stacked pair.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Verdict {
    Clear,
    Blocked,
    Mixed,
    Unknown,
}

#[derive(Debug, Default, Eq, PartialEq)]
struct Verdicts {
    pairs: usize,
    clear: bool,
    blocked: bool,
    unknown: bool,
}

impl Verdicts {
    fn add(&mut self, directions: [Option<&Traversal>; 2]) {
        self.pairs += 1;
        for direction in directions {
            match direction {
                Some(Traversal::Walk) => self.clear = true,
                Some(Traversal::Blocked(_)) => self.blocked = true,
                _ => self.unknown = true,
            }
        }
    }

    fn verdict(&self) -> Verdict {
        match (self.unknown, self.clear, self.blocked) {
            (false, true, false) => Verdict::Clear,
            (false, false, true) => Verdict::Blocked,
            (false, true, true) => Verdict::Mixed,
            _ => Verdict::Unknown,
        }
    }
}

// Do not group on rounded Pos2. Distinct stacks (and distant horizontal
// cells) must never alias into a misleading aggregate.
type Cells = [(i32, i32); 2];

fn physical_centres(cells: Cells) -> Option<[Pos2; 2]> {
    let centre = |(x, z): (i32, i32)| {
        let exact = [f64::from(x) + 0.5, f64::from(z) + 0.5];
        let points = exact.map(|coordinate| coordinate as f32);
        (points.map(f64::from) == exact).then_some(pos2(points[0], points[1]))
    };
    let [a, b] = cells;
    let [a, b] = [centre(a)?, centre(b)?];
    (a != b).then_some([a, b])
}

#[derive(Debug, PartialEq)]
struct PhysicalLink {
    endpoints: [Pos2; 2],
    verdict: Verdict,
    pairs: usize,
}

impl PhysicalLink {
    fn paint(&self, painter: &Painter, view: View, frame: Rect) {
        let [a, b] = self.endpoints.map(|point| view.to_screen(frame, point));
        // Tiny strokes cannot communicate the pattern or a truthful stack
        // count. The legend tells the author to zoom in.
        let length = a.distance(b);
        if !length.is_finite() || length < 16. {
            return;
        }
        let middle = a + (b - a) * 0.5;
        let badge = (self.pairs > 1).then(|| {
            painter.layout_no_wrap(
                format!("×{}", self.pairs),
                FontId::proportional(11.),
                Color32::WHITE,
            )
        });
        if badge
            .as_ref()
            .is_some_and(|label| label.size().x + 8. > length)
        {
            return;
        }
        let part = |start, end, color| {
            painter.line_segment([a + (b - a) * start, a + (b - a) * end], (1.8, color));
        };
        match self.verdict {
            Verdict::Clear => part(0., 1., GENERATED),
            Verdict::Blocked => {
                for start in [0., 0.28, 0.56, 0.84] {
                    part(start, start + 0.16, AMBER);
                }
            }
            Verdict::Mixed => {
                // Dash-dot, not one coloured half per direction.
                for start in [0., 0.5] {
                    part(start, start + 0.25, GENERATED);
                    part(start + 0.35, start + 0.43, AMBER);
                }
            }
            Verdict::Unknown => {
                for at in [0., 0.2, 0.4, 0.6, 0.8, 1.] {
                    painter.circle_filled(a + (b - a) * at, 1.2, Color32::GRAY);
                }
            }
        }
        if let Some(label) = badge {
            let rect = Rect::from_center_size(middle, label.size() + vec2(4., 2.));
            painter.rect_filled(rect, 2., INK);
            painter.galley(middle - label.size() * 0.5, label, Color32::WHITE);
        }
    }
}

pub(super) struct Links {
    level: Elevation,
    generated: Vec<[Pos2; 2]>,
    authored: Vec<[Pos2; 2]>,
    physical: Option<Vec<PhysicalLink>>,
}

impl Links {
    fn build(session: &Session, level: Elevation, physical: bool) -> Self {
        let compiled = session.compiled();
        let mut generated = Vec::new();
        let mut authored = Vec::new();
        let mut groups = BTreeMap::<Cells, Verdicts>::new();
        for (&id, link) in compiled.links() {
            // As in plain Links before physical mode, skip reverse pairs
            // before looking up their floors.
            if !physical && matches!(id, LinkId::Neighbor(a, b) if a > b) {
                continue;
            }
            let (a, b) = (compiled.floors()[&link.from], compiled.floors()[&link.to]);
            if a.level != level && b.level != level {
                continue;
            }
            match id {
                LinkId::Neighbor(from, to) => {
                    let reverse = LinkId::Neighbor(to, from);
                    if physical {
                        // Count each actual pair once. A missing reverse or
                        // verdict is unknown, not implicitly clear.
                        if from > to && compiled.links().contains_key(&reverse) {
                            continue;
                        }
                        let mut cells = [(a.x, a.z), (b.x, b.z)];
                        cells.sort_unstable();
                        groups
                            .entry(cells)
                            .or_default()
                            .add([compiled.traversal(id), compiled.traversal(reverse)]);
                    } else if from <= to {
                        // Keep the original plain Links rendering unchanged.
                        generated.push([middle(a), middle(b)]);
                    }
                }
                LinkId::Transition(_) => authored.push([middle(a), middle(b)]),
            }
        }
        generated.sort_unstable_by(|a, b| a[0].y.total_cmp(&b[0].y));
        let physical = physical.then(|| {
            let mut links: Vec<_> = groups
                .into_iter()
                .filter_map(|(cells, verdicts)| {
                    Some(PhysicalLink {
                        endpoints: physical_centres(cells)?,
                        verdict: verdicts.verdict(),
                        pairs: verdicts.pairs,
                    })
                })
                .collect();
            links.sort_by(|a, b| a.endpoints[0].y.total_cmp(&b.endpoints[0].y));
            links
        });
        Self {
            level,
            generated,
            authored,
            physical,
        }
    }

    fn paint(&self, painter: &Painter, frame: Rect, view: View, visible: Rect) {
        let screen = |p| view.to_screen(frame, p);
        if let Some(links) = &self.physical {
            let first = links.partition_point(|link| link.endpoints[0].y < visible.top() - 1.);
            for link in &links[first..] {
                let [a, b] = link.endpoints;
                if a.y > visible.bottom() + 1. {
                    break;
                }
                if visible.intersects(Rect::from_two_pos(a, b)) {
                    link.paint(painter, view, frame);
                }
            }
        } else {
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
        }
        for &[a, b] in &self.authored {
            if visible.intersects(Rect::from_two_pos(a, b)) {
                arrow(painter, screen(a), screen(b), AUTHORED);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::diagnostics::tests::{app, verdict_fixture};
    use bdrpg::dungeon::NodeId;
    use bdrpg::layout::SurfaceRef;
    use bdrpg::navigation::Obstruction;

    #[test]
    fn physical_verdicts_classify_both_directions_and_unknowns() {
        let walk = Traversal::Walk;
        let blocked = Traversal::Blocked(Obstruction::Surface(SurfaceRef::Floor(NodeId(9))));
        let portal = Traversal::Portal;
        for (directions, expected) in [
            ([Some(&walk), Some(&walk)], Verdict::Clear),
            ([Some(&blocked), Some(&blocked)], Verdict::Blocked),
            ([Some(&walk), Some(&blocked)], Verdict::Mixed),
            ([Some(&blocked), Some(&walk)], Verdict::Mixed),
            ([Some(&walk), None], Verdict::Unknown),
            ([None, Some(&blocked)], Verdict::Unknown),
            ([Some(&portal), Some(&walk)], Verdict::Unknown),
        ] {
            let mut group = Verdicts::default();
            group.add(directions);
            assert_eq!(
                (group.pairs, group.verdict()),
                (1, expected),
                "{directions:?}"
            );
        }
        let mut stacked = Verdicts::default();
        stacked.add([Some(&walk), Some(&walk)]);
        stacked.add([Some(&blocked), Some(&blocked)]);
        assert_eq!((stacked.pairs, stacked.verdict()), (2, Verdict::Mixed));
        stacked.add([None, Some(&walk)]);
        assert_eq!((stacked.pairs, stacked.verdict()), (3, Verdict::Unknown));
    }

    #[test]
    fn physical_links_group_exact_stacks_and_filter_the_active_elevation() {
        let dir = tempfile::tempdir().unwrap();
        let h = app(&dir, verdict_fixture(), vec2(1366., 768.), 1.);
        let session = &h.state().session;
        let zero = Elevation::from_level(0);
        let four = Elevation::from_level(4);
        let base = Links::build(session, zero, false);
        let enhanced = Links::build(session, zero, true);
        assert_eq!(base.generated.len(), 5);
        assert!(base.physical.is_none() && enhanced.generated.is_empty());
        assert_eq!(enhanced.authored, base.authored);
        let groups = enhanced.physical.unwrap();
        assert_eq!(groups.len(), 3);
        assert!(
            groups.contains(&PhysicalLink {
                endpoints: [pos2(0.5, -0.5), pos2(0.5, 0.5)],
                verdict: Verdict::Mixed,
                pairs: 3,
            }),
            "{groups:?}"
        );
        assert!(
            groups.contains(&PhysicalLink {
                endpoints: [pos2(0.5, 0.5), pos2(1.5, 0.5)],
                verdict: Verdict::Clear,
                pairs: 1,
            }),
            "{groups:?}"
        );
        assert!(
            groups.contains(&PhysicalLink {
                endpoints: [pos2(3.5, 2.5), pos2(4.5, 2.5)],
                verdict: Verdict::Blocked,
                pairs: 1,
            }),
            "{groups:?}"
        );
        let upper = Links::build(session, four, true);
        assert!(upper.authored.is_empty());
        assert_eq!(
            upper.physical.unwrap(),
            [PhysicalLink {
                endpoints: [pos2(0.5, -0.5), pos2(0.5, 0.5)],
                verdict: Verdict::Clear,
                pairs: 1,
            }]
        );

        // Authored centres at these coordinates cannot be represented in f32
        // (even a link in the orthogonal direction could alias another column).
        assert_eq!(
            physical_centres([(-2, -1), (-1, -1)]),
            Some([pos2(-1.5, -0.5), pos2(-0.5, -0.5)])
        );
        assert_eq!(physical_centres([(i32::MAX - 1, 0), (i32::MAX, 0)]), None);
        assert_eq!(physical_centres([(i32::MAX, 0), (i32::MAX, 1)]), None);
    }
}
