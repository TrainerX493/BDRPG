//! Read-only Floor/Finish-only hover text. Resolve the existing paint target and
//! actual connection, never the finish that the brush would apply.
use super::{
    display_elevation, nearest_edge, refused, Cell, Edge, Elevation, Plan, Rect, Session, Side,
    Vec2, View,
};
use bdrpg::dungeon::{Finish, NodeId};
use bdrpg::navigation::DEFAULT_ORDINARY_STEP_TICKS;
use bevy_egui::egui::{pos2, vec2, Pos2};
use editor_model::{
    editable_elevation, floor_paint_target, floors_paint_could_move, FloorPaintTarget,
};

/// The same nearest cardinal edge as the stroke preview, with its side relative
/// to the hovered cell rather than the edge's canonical endpoints.
pub(super) fn hover_cell(point: (f32, f32), brush: Elevation) -> (Cell, Side) {
    let cell = Cell {
        x: point.0.floor() as i32,
        z: point.1.floor() as i32,
        level: brush,
    };
    let edge = nearest_edge(point, brush);
    let side = Side::ALL
        .into_iter()
        .find(|&side| cell.edge(side) == edge)
        .unwrap();
    (cell, side)
}

fn floor_name(id: NodeId, level: Elevation) -> String {
    format!("Tile Space #{} at {}", id.0, display_elevation(level))
}

pub(super) fn connection(session: &Session, id: NodeId, side: Side) -> String {
    let map = session.map().dungeon();
    let here = map.floors()[&id];
    let Some(to) = map.finish_neighbor(id, side) else {
        // One face might be unique while the reverse face is stacked. Never
        // select a candidate by ID, nor label a different side of this tile.
        let nearby = here.neighbor(side).is_some_and(|column| {
            map.floors_within_ticks(column, DEFAULT_ORDINARY_STEP_TICKS)
                .next()
                .is_some()
        });
        return format!(
            "{side:?}: {}",
            if nearby {
                "Ambiguous connection"
            } else {
                "No connection"
            }
        );
    };
    let there = map.floors()[&to];
    let ramps = session.compiled().ramps();
    let active = ramps.contains_key(&(id, to)) || ramps.contains_key(&(to, id));
    // The Inspector uses the compiled ramp first, retains an authored inactive
    // Ramp, and otherwise treats a rise as Step. An unmarked level pair has
    // no Step/Ramp finish, rather than a Step guessed from its neighbour.
    let finish = match (active, map.finish(id, to)) {
        (true, _) => "Ramp",
        (false, Some(Finish::Ramp)) => "Ramp inactive",
        (false, None) if here.level == there.level => "Level",
        _ => "Step",
    };
    format!(
        "{side:?}: {finish} to #{} at {}",
        to.0,
        display_elevation(there.level)
    )
}

pub(super) fn valid_hover_point(point: (f32, f32)) -> bool {
    [point.0, point.1].into_iter().all(|p| {
        p.is_finite()
            && f64::from(p.floor()) >= f64::from(i32::MIN)
            && f64::from(p.floor()) <= f64::from(i32::MAX)
    })
}

impl Plan {
    pub(super) fn floor_hover_label(
        &self,
        session: &Session,
        point: (f32, f32),
        brush: Elevation,
    ) -> Option<String> {
        // Do not invent a tile at a saturated integer coordinate when panning
        // outside the representable map.
        if !valid_hover_point(point) {
            return None;
        }
        let (cell, side) = hover_cell(point, brush);
        let map = session.map().dungeon();
        let brush_height = display_elevation(brush);

        // This is the floor actually drawn in this column, including a faint
        // adjacent-height floor. Plan's rank is also Inspect's first-hit rank.
        let visible = self
            .columns
            .binary_search_by_key(&(cell.z, cell.x), |c| (c.z, c.x))
            .ok()
            .and_then(|i| {
                let c = self.columns[i];
                map.at(c).map(|id| (id, c))
            });
        let visible_note = |target: Option<NodeId>| {
            visible
                .filter(|&(id, _)| Some(id) != target)
                .map_or_else(String::new, |(id, c)| {
                    format!(" · Visible {}", floor_name(id, c.level))
                })
        };

        if session.finish_only() {
            // Match visit_boundary: first the exact hovered endpoint, then the
            // exact other endpoint at the same height. Never pick a visual
            // stack member or replacement floor for Finish-only.
            let endpoint = if editable_elevation(brush) {
                map.at(cell).map(|id| (id, side)).or_else(|| {
                    cell.neighbor(side)
                        .and_then(|c| map.at(c))
                        .map(|id| (id, side.opposite()))
                })
            } else {
                None
            };
            let changes = session.would_change_at(point, brush);
            let prefix = if changes {
                "Finish only".to_owned()
            } else {
                format!("Finish only · No change at {brush_height}")
            };
            let Some((id, side)) = endpoint else {
                let prefix = if changes {
                    format!("{prefix} · Brush {brush_height}")
                } else {
                    prefix
                };
                return Some(format!(
                    "{prefix} · No exact editable endpoint on hovered edge{}",
                    visible_note(None)
                ));
            };
            return Some(format!(
                "{prefix} · {} · {}{}",
                floor_name(id, brush),
                connection(session, id, side),
                visible_note(Some(id))
            ));
        }

        // Ordinary Floor: keep the whole-click refusal and exact replacement
        // wording. The finish describes the current floor, not the future
        // moved position, and is only resolved when a target is unique.
        let target = floor_paint_target(map, cell);
        if target == Some(FloorPaintTarget::Ambiguous) {
            let heights: Vec<_> = floors_paint_could_move(map, cell)
                .map(|(floor, _)| display_elevation(floor.level).to_string())
                .collect();
            return Some(format!(
                "Tile Spaces at {} could move · Paint refused here · Brush {brush_height}{}",
                heights.join(" and "),
                visible_note(None)
            ));
        }
        let actual = match target {
            Some(FloorPaintTarget::Exact) => map.at(cell),
            Some(FloorPaintTarget::Replace(id)) => Some(id),
            _ => None,
        };
        let refusal = session.refusal_at(point, brush).map(refused);
        if let Some(id) = actual {
            let here = map.floors()[&id];
            let label = match (refusal, target) {
                (Some(reason), _) => format!(
                    "{reason} · {} · Brush {brush_height}",
                    floor_name(id, here.level)
                ),
                (None, Some(FloorPaintTarget::Replace(_))) => format!(
                    "Move Tile Space #{} from {} to {brush_height}",
                    id.0,
                    display_elevation(here.level)
                ),
                _ => floor_name(id, here.level),
            };
            return Some(format!(
                "{label} · {}{}",
                connection(session, id, side),
                visible_note(Some(id))
            ));
        }
        if let Some((id, here)) = visible {
            // A drawn floor outside the brush's exact target still has a
            // readable finish; identify it as visible rather than editable.
            let intent = if editable_elevation(brush) {
                format!("Empty at {brush_height}")
            } else {
                format!("Read-only brush {brush_height}")
            };
            let label = format!(
                "Visible {} · {intent} · {}",
                floor_name(id, here.level),
                connection(session, id, side)
            );
            return Some(match refusal {
                Some(reason) => format!("{reason} · {label}"),
                None => label,
            });
        }
        refusal
    }
}

/// The hovered edge's two faces and the incident cells of all actual
/// stamped Finish-only edges should remain visible, even when an endpoint
/// is on the opposite face or a wider brush highlights a different edge.
pub(super) fn finish_hover_target(
    frame: Rect,
    view: View,
    point: (f32, f32),
    brush: Elevation,
    edges: &[Edge],
) -> Rect {
    let (cell, side) = hover_cell(point, brush);
    let rect = |c: Cell| Rect::from_min_size(pos2(c.x as f32, c.z as f32), Vec2::splat(1.));
    let mut target = rect(cell);
    if let Some(other) = cell.neighbor(side) {
        target = target.union(rect(other));
    }
    for &edge in edges {
        let [[ax, az], [bx, bz]] = edge.endpoints();
        // A cardinal edge spans one cell along its length; include a cell
        // perpendicular to it on each side without choosing either floor.
        let faces = Rect::from_two_pos(pos2(ax as f32, az as f32), pos2(bx as f32, bz as f32))
            .expand2(if ax == bx { vec2(1., 0.) } else { vec2(0., 1.) });
        target = target.union(faces);
    }
    view.rect_to_screen(frame, target)
}

/// The hint is only painter output. Try all sides of the target, then all
/// sides of the pointer when the entire target cannot be kept clear. Never
/// obscure a previous selection caption just to fit this transient readout.
pub(super) fn label_position(
    frame: Rect,
    target: Rect,
    cursor: Pos2,
    size: Vec2,
    reserved: &[Rect],
) -> Option<Pos2> {
    let inner = frame.shrink(4.);
    let max = (inner.max - size).max(inner.min);
    let clamp = |at: Pos2| at.clamp(inner.min, max);
    let clear = |pos, avoid: Option<Rect>| {
        let background = Rect::from_min_size(pos, size).expand(4.);
        !avoid.is_some_and(|r| r.intersects(background))
            && reserved.iter().all(|r| !r.intersects(background))
            && (reserved.is_empty() || frame.contains_rect(background))
    };
    let preferred = cursor + vec2(12., 12.);
    // If the natural near-cursor sites collide with an older caption, try the
    // bounded spaces beside its actual background. Include both clip edges:
    // a small free slot away from the cursor should beat obscuring a label.
    let gap_position = |avoid: Option<Rect>| {
        if reserved.is_empty() {
            return None;
        }
        let mut xs = vec![inner.left(), max.x, preferred.x];
        let mut ys = vec![inner.top(), max.y, preferred.y];
        for rect in reserved.iter().copied().chain(avoid) {
            // One point of clearance beyond the four-point background.
            xs.extend([rect.left() - size.x - 5., rect.right() + 5.]);
            ys.extend([rect.top() - size.y - 5., rect.bottom() + 5.]);
        }
        xs.into_iter()
            .flat_map(|x| ys.iter().map(move |&y| pos2(x, y)))
            .map(clamp)
            .filter(|&pos| clear(pos, avoid))
            .min_by(|a, b| {
                a.distance_sq(preferred)
                    .total_cmp(&b.distance_sq(preferred))
            })
    };
    for avoid in [target, Rect::from_center_size(cursor, Vec2::splat(8.))] {
        let gap = 8.;
        for at in [
            pos2(avoid.right() + gap, cursor.y + gap),
            pos2(avoid.left() - gap - size.x, cursor.y + gap),
            pos2(cursor.x + gap, avoid.bottom() + gap),
            pos2(cursor.x + gap, avoid.top() - gap - size.y),
        ] {
            let pos = clamp(at);
            if clear(pos, Some(avoid)) {
                return Some(pos);
            }
        }
        if let Some(pos) = gap_position(Some(avoid)) {
            return Some(pos);
        }
    }
    if reserved.is_empty() {
        // A tiny/short frame may not even fit the text. The existing clipped
        // painter keeps it inside the map and never creates a hit target.
        Some(clamp(preferred))
    } else {
        // Only suppress the transient hint when no available slot remains.
        gap_position(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit};
    use bdrpg::spatial::Cell;
    use bevy_egui::egui;
    use editor_model::{BrushSize, CellRect, Filter, Levels, Selection, Tool};

    fn cell(x: i32, z: i32, ticks: i32) -> Cell {
        Cell {
            x,
            z,
            level: Elevation::from_tenths(ticks).unwrap(),
        }
    }

    fn pair_fixture() -> Dungeon {
        Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), cell(0, 0, -13)),
                Edit::Paint(NodeId(2), cell(-1, 0, 17)),
                Edit::Paint(NodeId(3), cell(1, 0, 27)),
                Edit::SetFinish(NodeId(1), NodeId(2), Finish::Step),
                Edit::SetFinish(NodeId(1), NodeId(3), Finish::Ramp),
                Edit::Paint(NodeId(4), cell(4, 0, 13)),
                Edit::Paint(NodeId(5), cell(5, 0, 43)),
                Edit::SetBoundary(
                    NodeId(4),
                    Side::East,
                    Boundary {
                        id: BoundaryId(1),
                        kind: BoundaryKind::Wall,
                    },
                ),
                Edit::SetFinish(NodeId(4), NodeId(5), Finish::Ramp),
                Edit::Paint(NodeId(6), cell(8, 0, 13)),
                Edit::Paint(NodeId(7), cell(9, 0, 13)),
            ])
            .unwrap()
    }

    fn label(session: &Session, at: (f32, f32), ticks: i32) -> Option<String> {
        let brush = Elevation::from_tenths(ticks).unwrap();
        let mut plan = Plan::default();
        plan.rebuild(session, brush, true);
        plan.hover_label(session, at, brush)
    }

    #[test]
    fn exact_floor_readout_describes_actual_signed_directional_finishes_not_brush_intent() {
        let root = tempfile::tempdir().unwrap();
        let before = pair_fixture();
        let mut s = crate::authored_fixture::open(root.path(), &before);
        assert!(s.compiled().ramps().contains_key(&(NodeId(1), NodeId(3))));
        assert!(!s.compiled().ramps().contains_key(&(NodeId(4), NodeId(5))));
        // The brush wants Ramp, but the west connection is still Step.
        s.set_smooth_paint_default(true);
        assert_eq!(
            label(&s, (0.08, 0.5), -13).as_deref(),
            Some("Tile Space #1 at -0.13 · West: Step to #2 at 0.17")
        );
        // And the opposite direction is actually Ramp even when the brush is Step.
        s.set_smooth_paint_default(false);
        assert_eq!(
            label(&s, (0.92, 0.5), -13).as_deref(),
            Some("Tile Space #1 at -0.13 · East: Ramp to #3 at 0.27")
        );
        assert_eq!(
            label(&s, (1.08, 0.5), 27).as_deref(),
            Some("Tile Space #3 at 0.27 · West: Ramp to #1 at -0.13")
        );
        assert_eq!(
            label(&s, (0.5, 0.08), -13).as_deref(),
            Some("Tile Space #1 at -0.13 · North: No connection")
        );
        assert_eq!(
            label(&s, (4.92, 0.5), 13).as_deref(),
            Some("Tile Space #4 at 0.13 · East: Ramp inactive to #5 at 0.43")
        );
        assert_eq!(
            label(&s, (8.92, 0.5), 13).as_deref(),
            Some("Tile Space #6 at 0.13 · East: Level to #7 at 0.13")
        );
        assert_eq!(
            label(&s, (0.08, 0.5), -12).as_deref(),
            Some("Move Tile Space #1 from -0.13 to -0.12 · West: Step to #2 at 0.17")
        );
        assert_eq!(label(&s, (13.5, 0.5), 13), None);
        assert_eq!(s.map().dungeon(), &before);
        assert_eq!(s.revision(), 0);
        assert!(!s.can_undo() && !s.can_redo());
    }

    #[test]
    fn floor_readout_does_not_choose_between_stacked_connections_or_too_far_floors() {
        let root = tempfile::tempdir().unwrap();
        let before = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), cell(0, 0, 13)),
                Edit::Paint(NodeId(2), cell(1, 0, 43)),
                Edit::Paint(NodeId(3), cell(1, 0, 53)),
                Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp),
                Edit::Paint(NodeId(4), cell(4, 0, -13)),
                Edit::Paint(NodeId(5), cell(5, 0, 58)), // .71, outside .70
                Edit::Paint(NodeId(6), cell(8, 0, 151)), // read-only drawn height
            ])
            .unwrap();
        let mut s = crate::authored_fixture::open(root.path(), &before);
        assert_eq!(
            label(&s, (0.92, 0.5), 13).as_deref(),
            Some("Tile Space #1 at 0.13 · East: Ambiguous connection")
        );
        // Reciprocal ambiguity, not just a forward neighbour count.
        assert_eq!(
            label(&s, (1.08, 0.5), 43).as_deref(),
            Some("Tile Space #2 at 0.43 · West: Ambiguous connection")
        );
        assert_eq!(label(&s, (1.08, 0.5), 48).as_deref(), Some("Tile Spaces at 0.43 and 0.53 could move · Paint refused here · Brush 0.48 · Visible Tile Space #2 at 0.43"));
        assert_eq!(
            label(&s, (4.92, 0.5), -13).as_deref(),
            Some("Tile Space #4 at -0.13 · East: No connection")
        );
        assert_eq!(
            label(&s, (8.5, 0.08), 120).as_deref(),
            Some("Visible Tile Space #6 at 1.51 · Empty at 1.2 · North: No connection")
        );
        assert_eq!(
            label(&s, (8.5, 0.08), 151).as_deref(),
            Some("Visible Tile Space #6 at 1.51 · Read-only brush 1.51 · North: No connection")
        );
        s.set_finish_only(true);
        assert_eq!(
            label(&s, (0.92, 0.5), 13).as_deref(),
            Some("Finish only · No change at 0.13 · Tile Space #1 at 0.13 · East: Ambiguous connection")
        );
        assert_eq!(
            label(&s, (1.08, 0.5), 43).as_deref(),
            Some("Finish only · No change at 0.43 · Tile Space #2 at 0.43 · West: Ambiguous connection")
        );
        assert_eq!(s.map().dungeon(), &before);
    }

    #[test]
    fn finish_only_readout_matches_exact_either_face_and_keeps_whole_stroke_change_verdict() {
        let root = tempfile::tempdir().unwrap();
        let mut s = crate::authored_fixture::open(root.path(), &pair_fixture());
        s.set_finish_only(true);
        s.set_smooth_paint_default(true);
        let west = (0.08, 0.5);
        let opposite = (-0.08, 0.5);
        let brush = Elevation::from_tenths(-13).unwrap();
        assert!(s.would_change_at(west, brush) && s.would_change_at(opposite, brush));
        assert_eq!(
            label(&s, west, -13).as_deref(),
            Some("Finish only · Tile Space #1 at -0.13 · West: Step to #2 at 0.17")
        );
        // Opposite face shows the same exact target, although another floor is drawn there.
        assert_eq!(label(&s, opposite, -13).as_deref(), Some("Finish only · Tile Space #1 at -0.13 · West: Step to #2 at 0.17 · Visible Tile Space #2 at 0.17"));
        assert_eq!(
            label(&s, opposite, 17).as_deref(),
            Some("Finish only · Tile Space #2 at 0.17 · East: Step to #1 at -0.13")
        );
        assert_eq!(label(&s, west, -12).as_deref(), Some("Finish only · No change at -0.12 · No exact editable endpoint on hovered edge · Visible Tile Space #1 at -0.13"));
        assert_eq!(label(&s, (0.92, 0.5), -13).as_deref(), Some("Finish only · No change at -0.13 · Tile Space #1 at -0.13 · East: Ramp to #3 at 0.27"));
        assert_eq!(
            label(&s, (15.5, 0.5), -13).as_deref(),
            Some("Finish only · No change at -0.13 · No exact editable endpoint on hovered edge")
        );
        // Wide brush: nearest hovered edge is unsupported but another stamped
        // edge can change. Do not say the whole stroke would do nothing.
        let root2 = tempfile::tempdir().unwrap();
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), cell(1, 0, 13)),
                Edit::Paint(NodeId(2), cell(1, 1, 43)),
                Edit::SetFinish(NodeId(1), NodeId(2), Finish::Step),
            ])
            .unwrap();
        let mut wide = crate::authored_fixture::open(root2.path(), &map);
        wide.set_finish_only(true);
        wide.set_smooth_paint_default(true);
        wide.brush_size = BrushSize::Two;
        let brush = Elevation::from_tenths(13).unwrap();
        let at = (0.5, 0.92);
        assert!(wide.would_change_at(at, brush));
        assert_eq!(
            label(&wide, at, 13).as_deref(),
            Some("Finish only · Brush 0.13 · No exact editable endpoint on hovered edge")
        );
        assert_eq!(wide.map().dungeon(), &map);
    }

    #[test]
    fn readout_layout_stays_near_each_edge_and_clear_of_target_when_space_exists() {
        for size in [vec2(380., 230.), vec2(140., 110.)] {
            let frame = Rect::from_min_size(pos2(100., 60.), size);
            let text = vec2(75., 30.);
            for center in [
                frame.left_top() + vec2(6., 6.),
                frame.right_top() + vec2(-6., 6.),
                frame.left_bottom() + vec2(6., -6.),
                frame.right_bottom() - vec2(6., 6.),
                frame.center(),
            ] {
                let target = Rect::from_center_size(center, vec2(26., 26.));
                let pos = label_position(frame, target, center, text, &[]).unwrap();
                let label = Rect::from_min_size(pos, text).expand(4.);
                assert!(frame.contains_rect(label), "{frame:?} {label:?}");
                assert!(!label.intersects(target), "{target:?} {label:?}");
                assert!(label.center().distance(center) < 110.);
            }
        }
        // If a zoomed-in target fills the view, fall back clear of the pointer,
        // and keep the text and its background inside the clip.
        let frame = Rect::from_min_size(pos2(10., 20.), vec2(100., 70.));
        let cursor = frame.center();
        let label = Rect::from_min_size(
            label_position(frame, frame, cursor, vec2(55., 15.), &[]).unwrap(),
            vec2(55., 15.),
        )
        .expand(4.);
        assert!(frame.contains_rect(label) && !label.contains(cursor));
        // Even an oversized text box is positioned without a negative clamp
        // interval; the painter clips what physically cannot fit.
        let pos = label_position(frame, frame, cursor, vec2(120., 100.), &[]).unwrap();
        assert_eq!(pos, frame.min + Vec2::splat(4.));
    }

    #[test]
    fn readout_layout_reserves_selection_caption_before_using_available_space() {
        let frame = Rect::from_min_size(Pos2::ZERO, vec2(350., 180.));
        let cursor = frame.center();
        let target = Rect::from_center_size(cursor, Vec2::splat(36.));
        let size = vec2(280., 30.);
        // A typical selection summary below the selected cell. The natural
        // lower hover site would cover it; the same readout fits above.
        let summary = Rect::from_min_size(pos2(154., 111.), vec2(170., 21.));
        let original = label_position(frame, target, cursor, size, &[]).unwrap();
        assert!(Rect::from_min_size(original, size)
            .expand(4.)
            .intersects(summary));
        let pos = label_position(frame, target, cursor, size, &[summary]).unwrap();
        let background = Rect::from_min_size(pos, size).expand(4.);
        assert!(frame.contains_rect(background));
        assert!(!background.intersects(target) && !background.intersects(summary));
        assert!(background.bottom() < target.top());

        // When a caption also prevents the natural top site, another clear
        // slot still wins if it exists. A fully reserved view has none.
        let top = Rect::from_min_size(pos2(0., 0.), vec2(350., 32.));
        let pos = label_position(frame, target, cursor, size, &[summary, top]).unwrap();
        let background = Rect::from_min_size(pos, size).expand(4.);
        assert!(
            frame.contains_rect(background)
                && !background.intersects(target)
                && !background.intersects(summary)
                && !background.intersects(top)
        );
        assert!(label_position(frame, target, cursor, size, &[frame]).is_none());
    }

    fn caption_background(output: &egui::FullOutput, expected: &str) -> Rect {
        let index = output.shapes.iter().position(|shape| {
            matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == expected)
        }).expect("caption painted");
        let egui::Shape::Rect(background) = &output.shapes[index.checked_sub(1).unwrap()].shape
        else {
            panic!("caption background painted immediately before the text");
        };
        background.rect
    }

    fn rendered_hints(output: &egui::FullOutput) -> Vec<(&egui::epaint::TextShape, Rect)> {
        output
            .shapes
            .iter()
            .filter_map(|shape| {
                let egui::Shape::Text(text) = &shape.shape else {
                    return None;
                };
                let label = text.galley.text();
                (label.starts_with("Tile Space #")
                    || label.starts_with("Move Tile Space #")
                    || label.starts_with("Finish only ·")
                    || label.starts_with("Visible Tile Space #"))
                .then_some((text, shape.clip_rect))
            })
            .collect()
    }

    /// Real canvas output from a settled pointer on a 36-point cell grid.
    fn hover_output(
        session: &mut Session,
        screen: Vec2,
        at: Pos2,
    ) -> (egui::FullOutput, Rect, View) {
        let mut canvas = Canvas::new(Some(View::new(vec2(0.5, 0.5), 36.)));
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, screen);
        let keys = crate::shortcuts::Keymap::for_capture();
        let mut frame = |session: &mut Session, events| {
            let out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    canvas.show(ui, session, &mut None, &keys, false, None);
                },
            );
            let (frame, view) = canvas.drawn.unwrap();
            (out, frame, view)
        };
        let (initial, bounds, view) = frame(session, vec![]);
        initial.drop_without_applying_deltas();
        frame(
            session,
            vec![egui::Event::PointerMoved(view.to_screen(bounds, at))],
        )
    }

    #[test]
    fn routed_floor_readout_reserves_the_entire_stock_wide_brush_highlight() {
        use editor_model::BrushShape;

        let root = tempfile::tempdir().unwrap();
        let map = Dungeon::default()
            .edited(&[Edit::Paint(NodeId(1), cell(0, 0, 13))])
            .unwrap();
        let mut s = crate::authored_fixture::open(root.path(), &map);
        for (shape, size, expected_min, width) in [
            (BrushShape::Freehand, BrushSize::Two, pos2(0., 0.), 2.),
            (BrushShape::Freehand, BrushSize::Three, pos2(-1., -1.), 3.),
            (BrushShape::Line, BrushSize::Three, pos2(-1., -1.), 3.),
            // Rectangle's initial hover is still the stock single cell,
            // regardless of the stored ordinary brush size.
            (BrushShape::Rectangle, BrushSize::Three, pos2(0., 0.), 1.),
        ] {
            s.brush_shape = shape;
            s.brush_size = size;
            let (out, frame, view) = hover_output(&mut s, vec2(700., 400.), pos2(0.5, 0.5));
            let hints = rendered_hints(&out);
            assert_eq!(hints.len(), 1);
            let (text, clip) = hints[0];
            assert!(text.galley.text().starts_with("Tile Space #1 at 0.13"));
            let background = caption_background(&out, text.galley.text());
            let outlines: Vec<_> = out
                .shapes
                .iter()
                .filter_map(|shape| {
                    let egui::Shape::Rect(rect) = &shape.shape else {
                        return None;
                    };
                    (rect.stroke.color == crate::canvas::HOVER && rect.stroke.width == 1.)
                        .then_some(rect)
                })
                .collect();
            let expected =
                view.rect_to_screen(frame, Rect::from_min_size(expected_min, Vec2::splat(width)));
            assert_eq!(outlines.len(), 1, "{shape:?} {size:?}");
            // Check the real stock draw command and the opaque readout
            // background, not just its text or the cell under the cursor.
            assert_eq!(outlines[0].rect, expected, "{shape:?} {size:?}");
            assert!(clip.contains_rect(background));
            assert!(
                !background.intersects(outlines[0].visual_bounding_rect()),
                "{shape:?} {size:?}: {background:?} covers {expected:?}"
            );
            assert_eq!(s.map().dungeon(), &map);
            assert_eq!(s.revision(), 0);
            assert!(s.stroke().is_none() && !s.can_undo());
            out.drop_without_applying_deltas();
        }
    }

    #[test]
    fn routed_finish_only_readout_reserves_all_stamped_edges_and_incident_cells() {
        let root = tempfile::tempdir().unwrap();
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), cell(0, 0, 13)),
                Edit::Paint(NodeId(2), cell(1, 0, 43)),
                Edit::Paint(NodeId(3), cell(2, 0, 13)),
                Edit::SetFinish(NodeId(1), NodeId(2), Finish::Step),
                Edit::SetFinish(NodeId(2), NodeId(3), Finish::Step),
            ])
            .unwrap();
        let mut s = crate::authored_fixture::open(root.path(), &map);
        s.set_finish_only(true);
        s.set_smooth_paint_default(true);
        s.brush_size = BrushSize::Three;
        let at = pos2(0.92, 0.5);
        // The exact hovered connection is the first edge. The same actual
        // wide preview changes one more edge further east, from its other face.
        let expected_edges = [
            cell(0, 0, 13).edge(Side::East),
            cell(2, 0, 13).edge(Side::West),
        ];
        let preview = s.preview_stroke_at((at.x, at.y), s.elevation).unwrap();
        assert_eq!(preview.edges(), expected_edges);
        let (out, frame, view) = hover_output(&mut s, vec2(1200., 400.), at);
        let hints = rendered_hints(&out);
        assert_eq!(hints.len(), 1);
        let (text, clip) = hints[0];
        assert_eq!(
            text.galley.text(),
            "Finish only · Tile Space #1 at 0.13 · East: Step to #2 at 0.43"
        );
        let background = caption_background(&out, text.galley.text());
        let outlines: Vec<_> = out
            .shapes
            .iter()
            .filter_map(|shape| {
                let egui::Shape::Rect(rect) = &shape.shape else {
                    return None;
                };
                (rect.stroke.color == crate::canvas::HOVER_SIDE && rect.stroke.width == 1.5)
                    .then_some(rect)
            })
            .collect();
        assert_eq!(outlines.len(), expected_edges.len());
        let edges: Vec<_> = expected_edges
            .into_iter()
            .map(|edge| {
                let [[ax, az], [bx, bz]] = edge.endpoints();
                let a = view.to_screen(frame, pos2(ax as f32, az as f32));
                let b = view.to_screen(frame, pos2(bx as f32, bz as f32));
                a.lerp(b, 0.5)
            })
            .collect();
        for expected in edges {
            assert!(outlines
                .iter()
                .any(|rect| (rect.rect.center() - expected).length() < 0.01));
        }
        let faces = view.rect_to_screen(frame, Rect::from_min_max(pos2(0., 0.), pos2(3., 1.)));
        assert!(clip.contains_rect(background));
        assert!(
            !background.intersects(faces),
            "{background:?} covers {faces:?}"
        );
        assert!(outlines
            .iter()
            .all(|rect| !background.intersects(rect.visual_bounding_rect())));
        assert_eq!(s.map().dungeon(), &map);
        assert_eq!(s.revision(), 0);
        assert!(!s.can_undo() && s.stroke().is_none());
        out.drop_without_applying_deltas();
    }

    #[test]
    fn routed_floor_hover_switches_and_clears_without_mutating_history_copy_or_input() {
        use egui::{Event, Modifiers, PointerButton};
        let root = tempfile::tempdir().unwrap();
        let map = pair_fixture();
        let mut s = crate::authored_fixture::open(root.path(), &map);
        let original = s.map_id();
        let empty = s.add_map("Empty").unwrap();
        s.elevation = Elevation::from_tenths(-13).unwrap();
        // Nonempty undo and redo to detect a discarded history branch.
        for x in [20.5, 22.5] {
            s.begin_stroke((x, 0.5));
            assert!(s.finish_stroke().unwrap());
        }
        let redo_map = s.map().dungeon().clone();
        let redo_revision = s.revision();
        assert!(s.undo());
        assert!(s.can_undo() && s.can_redo());
        s.save().unwrap();
        let saved = std::fs::read(root.path().join("project.json")).unwrap();
        let before = s.map().dungeon().clone();
        let revision = s.revision();
        let undo = s.map().retained_undo_depth();
        let selection = Selection {
            area: CellRect::spanning((0, 0), (0, 0)),
            levels: Levels::Active,
            filter: Filter {
                floors: true,
                boundaries: false,
            },
        };
        assert!(s.copy(&selection));
        assert!(s.rotate_clipboard());
        let clipboard = s.clipboard().unwrap().clone();
        let orientation = s.orientation();
        let mut canvas = Canvas::new(Some(View::new(vec2(0.5, 0.5), 36.)));
        assert!(canvas.selecting.choose(&s, selection));
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(350., 180.));
        let keys = crate::shortcuts::Keymap::for_capture();
        let draw = |canvas: &mut Canvas, s: &mut Session, events| {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    // A separate toolbar-sized region above the Map View.
                    ui.allocate_space(vec2(ui.available_width(), 18.));
                    canvas.show(ui, s, &mut None, &keys, false, None);
                },
            )
        };
        draw(&mut canvas, &mut s, vec![]).drop_without_applying_deltas();
        let (frame, view) = canvas.drawn.unwrap();
        let west = view.to_screen(frame, pos2(0.08, 0.5));
        let east = view.to_screen(frame, pos2(0.92, 0.5));
        for (at, expected) in [
            (west, "Tile Space #1 at -0.13 · West: Step to #2 at 0.17"),
            (east, "Tile Space #1 at -0.13 · East: Ramp to #3 at 0.27"),
        ] {
            let out = draw(&mut canvas, &mut s, vec![Event::PointerMoved(at)]);
            let hints = rendered_hints(&out);
            assert_eq!(hints.len(), 1);
            let (text, clip) = hints[0];
            assert_eq!(text.galley.text(), expected);
            assert!(clip.contains_rect(text.visual_bounding_rect()));
            assert!(!text.visual_bounding_rect().intersects(
                view.rect_to_screen(frame, Rect::from_min_size(pos2(0., 0.), Vec2::splat(1.)))
            ));
            // Real painted backgrounds, not merely the text shapes: the
            // existing selected-area label must stay visible under hover.
            let summary = caption_background(&out, "1 × 1 · 1 floor · 0 sides");
            let hint = caption_background(&out, expected);
            assert!(clip.contains_rect(summary) && clip.contains_rect(hint));
            assert!(!summary.intersects(hint), "{summary:?} {hint:?}");
            out.drop_without_applying_deltas();
        }
        // Empty world column, then a pointer move into the non-map area.
        // The hint is not latched to its last successful tile.
        let empty_column = view.to_screen(frame, pos2(0.5, -0.5));
        assert!(frame.contains(empty_column));
        let out = draw(&mut canvas, &mut s, vec![Event::PointerMoved(empty_column)]);
        assert!(rendered_hints(&out).is_empty());
        out.drop_without_applying_deltas();
        let out = draw(&mut canvas, &mut s, vec![Event::PointerMoved(west)]);
        assert_eq!(rendered_hints(&out).len(), 1);
        out.drop_without_applying_deltas();
        let other_area = pos2(frame.center().x, frame.top() - 6.);
        assert!(screen.contains(other_area) && !frame.contains(other_area));
        let out = draw(&mut canvas, &mut s, vec![Event::PointerMoved(other_area)]);
        assert!(rendered_hints(&out).is_empty());
        out.drop_without_applying_deltas();
        let out = draw(&mut canvas, &mut s, vec![Event::PointerGone]);
        assert!(rendered_hints(&out).is_empty());
        out.drop_without_applying_deltas();
        s.tool = Tool::Erase;
        let out = draw(&mut canvas, &mut s, vec![Event::PointerMoved(west)]);
        assert!(rendered_hints(&out).is_empty());
        out.drop_without_applying_deltas();
        s.tool = Tool::Floor;
        // Leaving the active map invalidates the floor and its hint without a
        // persistent hover cache; returning to the original map restores it.
        assert!(s.open_map(empty));
        let out = draw(&mut canvas, &mut s, vec![Event::PointerMoved(west)]);
        assert!(rendered_hints(&out).is_empty());
        out.drop_without_applying_deltas();
        let out = draw(&mut canvas, &mut s, vec![Event::PointerMoved(west)]);
        assert!(rendered_hints(&out).is_empty());
        out.drop_without_applying_deltas();
        assert!(s.open_map(original));
        s.elevation = Elevation::from_tenths(-13).unwrap();
        draw(&mut canvas, &mut s, vec![Event::PointerMoved(west)]).drop_without_applying_deltas();
        assert_eq!(s.map().dungeon(), &before);
        assert_eq!(s.revision(), revision);
        assert_eq!(s.map().retained_undo_depth(), undo);
        assert!(s.can_undo() && s.can_redo() && !s.unsaved());
        assert!(s.stroke().is_none());
        assert_eq!(canvas.selecting.selection(original), Some(selection));
        assert_eq!(s.clipboard(), Some(&clipboard));
        assert_eq!(s.orientation(), orientation);
        assert_eq!(s.tool, Tool::Floor);
        assert_eq!(s.elevation.tenths(), -13);
        s.save().unwrap();
        assert_eq!(
            std::fs::read(root.path().join("project.json")).unwrap(),
            saved
        );

        // Check the actual retained branch, not just the enabled Redo flag.
        assert!(s.redo());
        assert_eq!(s.map().dungeon(), &redo_map);
        assert_eq!(s.revision(), redo_revision);
        assert!(s.undo());
        assert_eq!(s.map().dungeon(), &before);
        assert_eq!(s.revision(), revision);
        assert!(!s.unsaved());
        assert_eq!(s.clipboard(), Some(&clipboard));
        assert_eq!(s.orientation(), orientation);

        // A normal map click at a point currently covered by the painted hint
        // must go through to the map, not a new interactive widget.
        let out = draw(&mut canvas, &mut s, vec![Event::PointerMoved(west)]);
        let hints = rendered_hints(&out);
        assert_eq!(hints.len(), 1);
        let box_rect = hints[0].0.visual_bounding_rect().intersect(frame);
        let click = [0.25, 0.5, 0.75]
            .into_iter()
            .find_map(|u| {
                let at = pos2(
                    egui::lerp(box_rect.left()..=box_rect.right(), u),
                    box_rect.center().y,
                );
                let world = view.to_world(frame, at);
                let cell = Cell {
                    x: world.x.floor() as i32,
                    z: world.y.floor() as i32,
                    level: s.elevation,
                };
                (floor_paint_target(s.map().dungeon(), cell) == Some(FloorPaintTarget::New))
                    .then_some((at, cell))
            })
            .expect("label must cover an otherwise empty cell in this fixture");
        out.drop_without_applying_deltas();
        let button = |pressed| Event::PointerButton {
            pos: click.0,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        draw(&mut canvas, &mut s, vec![button(true), button(false)]).drop_without_applying_deltas();
        assert!(s.map().dungeon().at(click.1).is_some());
        assert!(s.revision() > revision);
        assert_eq!(s.map().dungeon().floors().len(), before.floors().len() + 1);
    }
}
