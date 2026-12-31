use crate::elevation::view_band;
use bdrpg::dungeon::{BoundaryId, Dungeon, NodeId, TransitionId};
use bdrpg::layout::SurfaceId;
use bdrpg::spatial::{Cell, Edge, Elevation, Side};
use bevy_egui::egui::{pos2, Pos2, Rect, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Target {
    Tile(NodeId),
    CustomSurface(SurfaceId),
    Boundary(Edge, BoundaryId),
    Link(TransitionId),
    Start(NodeId),
}

impl Target {
    /// Follow a remembered authored identity to its current location. Only a
    /// stale boundary edge needs the existing read-only boundary iterator.
    pub(crate) fn resolve(self, map: &Dungeon) -> Option<Self> {
        match self {
            Self::Boundary(edge, id) => {
                if map
                    .boundaries()
                    .get(&edge)
                    .is_some_and(|side| side.id == id)
                {
                    return Some(self);
                }
                map.boundaries()
                    .iter()
                    .find_map(|(&edge, side)| (side.id == id).then_some(Self::Boundary(edge, id)))
            }
            _ => self.level(map).map(|_| self),
        }
    }

    pub(crate) fn level(self, map: &Dungeon) -> Option<Elevation> {
        Some(self.locate(map)?.0)
    }

    pub(crate) fn bounds(self, map: &Dungeon) -> Option<Rect> {
        Some(self.locate(map)?.1)
    }

    fn locate(self, map: &Dungeon) -> Option<(Elevation, Rect)> {
        let square =
            |cell: &Cell| Rect::from_min_size(pos2(cell.x as f32, cell.z as f32), Vec2::splat(1.));
        match self {
            Self::Start(id) if map.start() != Some(id) => None,
            Self::Tile(id) | Self::Start(id) => {
                let cell = map.floors().get(&id)?;
                Some((cell.level, square(cell)))
            }
            Self::CustomSurface(id) => {
                let layout = map.layout();
                let surface = layout.custom_surfaces().get(&id)?;
                // The Map View uses construction cells; the authored rectangle uses
                // exact subgrid coordinates. Convert only at the view boundary.
                let subdivisions = f64::from(layout.subdivisions());
                let point = |[x, z]: [i64; 2]| {
                    pos2(
                        (x as f64 / subdivisions) as f32,
                        (z as f64 / subdivisions) as f32,
                    )
                };
                Some((
                    surface.level,
                    Rect::from_min_max(point(surface.min), point(surface.max)),
                ))
            }
            Self::Boundary(edge, id) => {
                if map.boundaries().get(&edge)?.id != id {
                    return None;
                }
                let [[x, z], [u, v]] = edge.endpoints();
                let rect = Rect::from_min_max(pos2(x as f32, z as f32), pos2(u as f32, v as f32));
                Some((edge.level(), rect))
            }
            Self::Link(id) => {
                let link = map.transitions().get(&id)?;
                let from = map.floors().get(&link.from)?;
                let to = map.floors().get(&link.to)?;
                Some((from.level, square(from).union(square(to))))
            }
        }
    }
}

// Match the lowest supporting floor ID used by Dungeon::records without exporting the map.
pub(crate) fn representative(map: &Dungeon, edge: Edge) -> Option<(Cell, Side)> {
    let [[x, z], [end_x, _]] = edge.endpoints();
    let faces = if x == end_x {
        [(x, z, Side::West), (x - 1, z, Side::East)]
    } else {
        [(x, z, Side::North), (x, z - 1, Side::South)]
    };
    faces
        .into_iter()
        .filter_map(|(x, z, side)| {
            let cell = Cell {
                x: x.try_into().ok()?,
                z: z.try_into().ok()?,
                level: edge.level(),
            };
            Some((map.at(cell)?, cell, side))
        })
        .min_by_key(|face| face.0)
        .map(|(_, cell, side)| (cell, side))
}

// The drawn surface and the first hit must agree, even across a rounding boundary.
pub(crate) fn view_rank(brush: Elevation, level: Elevation) -> (u16, u32, Elevation) {
    (
        view_band(brush).abs_diff(view_band(level)),
        brush.tenths().abs_diff(level.tenths()),
        level,
    )
}

pub(crate) fn hits(
    map: &Dungeon,
    at: Pos2,
    level: Elevation,
    zoom: f32,
    visible_custom: &[SurfaceId],
) -> Vec<Target> {
    if !at.is_finite() || !zoom.is_finite() || zoom <= 0. {
        return Vec::new();
    }
    let (x, z) = (f64::from(at.x), f64::from(at.y));
    let in_column = |cell: &Cell| f64::from(cell.x) == x.floor() && f64::from(cell.z) == z.floor();
    let rank = |e| view_rank(level, e);
    let mut picks = Vec::new();

    // Four points, at least half a wall wide but never more than a fifth of a cell.
    let radius = (4. / f64::from(zoom)).clamp(0.05, 0.2);
    for (&edge, boundary) in map.boundaries().iter() {
        let [[ax, az], [bx, bz]] = edge.endpoints();
        let dx = x - x.clamp(ax as f64, bx as f64);
        let dz = z - z.clamp(az as f64, bz as f64);
        let distance_sq = dx * dx + dz * dz;
        if distance_sq <= radius * radius {
            picks.push((
                rank(edge.level()),
                distance_sq,
                Target::Boundary(edge, boundary.id),
            ));
        }
    }
    for (&id, cell) in map.floors().iter() {
        if in_column(cell) {
            picks.push((rank(cell.level), f64::INFINITY, Target::Tile(id)));
            if map.start() == Some(id) {
                picks.push((rank(cell.level), f64::INFINITY, Target::Start(id)));
            }
        }
    }
    for link in map.transitions().values() {
        let nearest = [link.from, link.to]
            .into_iter()
            .filter_map(|id| map.floors().get(&id))
            .filter(|cell| in_column(cell))
            .map(|cell| rank(cell.level))
            .min();
        if let Some(key) = nearest {
            picks.push((key, f64::INFINITY, Target::Link(link.id)));
        }
    }

    // The caller has hit-tested the actual displayed custom footprints. Keep
    // ordinary targets first at equal rank, then independent IDs in their own
    // stable order (even when their rectangles and heights coincide).
    for &id in visible_custom {
        if let Some(surface) = map.layout().custom_surfaces().get(&id) {
            picks.push((
                rank(surface.level),
                f64::INFINITY,
                Target::CustomSurface(id),
            ));
        }
    }

    // Stable ties keep kernel order for edges and links, and the floor before its start.
    picks.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
    picks.into_iter().map(|(_, _, target)| target).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdrpg::dungeon::{Edit, Transition, TransitionKind};
    use Target::{Boundary, Link, Start, Tile};

    #[test]
    fn remembered_boundary_follows_its_live_identity_after_floor_replacement() {
        use bdrpg::dungeon::{Boundary as Record, BoundaryKind};
        let old = Cell::new(0, 0, 0);
        let new = Cell::new(0, 0, 1);
        let floor = NodeId(1);
        let id = BoundaryId(5);
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(floor, old),
                Edit::SetBoundary(
                    floor,
                    Side::East,
                    Record {
                        id,
                        kind: BoundaryKind::Wall,
                    },
                ),
            ])
            .unwrap();
        let remembered = Boundary(old.edge(Side::East), id);
        assert_eq!(remembered.resolve(&map), Some(remembered));
        let moved = map
            .edited(&[Edit::MoveFloorElevations(vec![floor], new.level)])
            .unwrap();
        let resolved = Boundary(new.edge(Side::East), id);
        assert_eq!(remembered.resolve(&moved), Some(resolved));
        assert_eq!(resolved.resolve(&map), Some(remembered));
        let changed = moved
            .edited(&[Edit::ClearBoundary(floor, Side::East)])
            .unwrap();
        assert_eq!(remembered.resolve(&changed), None);
    }

    #[test]
    fn custom_surfaces_have_their_own_fractional_bounds_and_identity() {
        use bdrpg::layout::{LayoutEdit, Surface};
        let lower = Elevation::from_tenths(13).unwrap();
        let upper = Elevation::from_tenths(57).unwrap();
        let surface = Surface {
            min: [-7, -3],
            max: [-1, 5],
            level: lower,
        };
        let first = Target::CustomSurface(SurfaceId(7));
        let second = Target::CustomSurface(SurfaceId(8));
        let floor = Tile(NodeId(7));
        let map = Dungeon::default()
            .edited(&[
                Edit::Layout(LayoutEdit::SetSubdivisions(8)),
                Edit::Paint(NodeId(7), Cell::new(-1, 0, 0)),
                Edit::Layout(LayoutEdit::AddSurface(SurfaceId(7), surface)),
                Edit::Layout(LayoutEdit::AddSurface(
                    SurfaceId(8),
                    Surface {
                        level: upper,
                        ..surface
                    },
                )),
            ])
            .unwrap();
        let expected = Rect::from_min_max(pos2(-0.875, -0.375), pos2(-0.125, 0.625));
        assert_ne!(first, floor);
        assert_ne!(first, second);
        assert_eq!(first.bounds(&map), Some(expected));
        assert_eq!(second.bounds(&map), Some(expected));
        assert_eq!(first.level(&map), Some(lower));
        assert_eq!(second.level(&map), Some(upper));
        let floor_bounds = Rect::from_min_max(pos2(-1.0, 0.0), pos2(0.0, 1.0));
        assert_eq!(floor.bounds(&map), Some(floor_bounds));

        let removed = map
            .edited(&[Edit::Layout(LayoutEdit::RemoveSurface(SurfaceId(7)))])
            .unwrap();
        assert_eq!(first.bounds(&removed), None);
        assert_eq!(first.level(&removed), None);
        assert_eq!(second.bounds(&removed), Some(expected));
        assert_eq!(second.level(&removed), Some(upper));
        assert_eq!(floor.bounds(&removed), Some(floor_bounds));
    }

    #[test]
    fn stacked_floors_put_the_active_elevation_first_then_the_nearest_lower_on_a_tie() {
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(-2, 3, 1)),
                Edit::Paint(NodeId(2), Cell::new(-2, 3, -1)),
                Edit::Paint(NodeId(3), Cell::new(-2, 3, i16::MIN)),
                Edit::Paint(NodeId(4), Cell::new(-1, 3, 0)),
            ])
            .unwrap();
        let pick = |level| {
            hits(
                &map,
                pos2(-1.25, 3.5),
                Elevation::from_level(level),
                24.,
                &[],
            )
        };
        assert_eq!(pick(0), [Tile(NodeId(2)), Tile(NodeId(1)), Tile(NodeId(3))]);
        assert_eq!(pick(1), [Tile(NodeId(1)), Tile(NodeId(2)), Tile(NodeId(3))]);
    }

    #[test]
    fn view_band_prefers_its_own_floors_then_neighbours_with_exact_lower_ties() {
        let edits: Vec<_> = [50, 51, 70, 90, 130, 151, -49, 251]
            .into_iter()
            .enumerate()
            .map(|(i, ticks)| {
                Edit::Paint(
                    NodeId(i as u64 + 1),
                    Cell {
                        x: 0,
                        z: 0,
                        level: Elevation::from_tenths(ticks).unwrap(),
                    },
                )
            })
            .collect();
        let map = Dungeon::default().edited(&edits).unwrap();
        let pick = |ticks| {
            hits(
                &map,
                pos2(0.5, 0.5),
                Elevation::from_tenths(ticks).unwrap(),
                32.,
                &[],
            )
        };
        assert_eq!(
            pick(51),
            [2, 3, 4, 5, 1, 7, 6, 8].map(|id| Tile(NodeId(id)))
        );
        assert_eq!(
            pick(80),
            [3, 4, 2, 5, 1, 6, 7, 8].map(|id| Tile(NodeId(id)))
        );
        assert_eq!(
            pick(140),
            [5, 4, 3, 2, 6, 1, 7, 8].map(|id| Tile(NodeId(id)))
        );
    }

    #[test]
    fn only_nearby_authored_sides_precede_the_floor() {
        let cell = Cell::new(-2, 1, -1);
        let next = Cell::new(-1, 1, -1);
        let map = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(true),
                Edit::Paint(NodeId(8), cell),
                Edit::Paint(NodeId(1), next),
                Edit::Open(NodeId(8), Side::East),
                Edit::Open(NodeId(8), Side::North),
            ])
            .unwrap();
        let edge = cell.edge(Side::East);
        let east = Boundary(edge, BoundaryId(1));
        let north = Boundary(cell.edge(Side::North), BoundaryId(2));
        let tile = Tile(NodeId(8));
        let pick = |x, z, zoom| hits(&map, pos2(x, z), cell.level, zoom, &[]);
        assert_eq!(pick(-1.125, 1.125, 20.), [north, east, tile]);
        assert_eq!(pick(-1.0625, 1.125, 20.), [east, north, tile]);
        assert_eq!(pick(-1.125, 1.125, 160.), [tile]);
        assert_eq!(pick(-1.5, 1.99, 0.01), [tile]);
        assert_eq!(representative(&map, edge), Some((next, Side::West)));
        assert_eq!(
            east.bounds(&map),
            Some(Rect::from_min_max(pos2(-1., 1.), pos2(-1., 2.)))
        );

        let replaced = map
            .edited(&[
                Edit::ClearBoundary(NodeId(8), Side::East),
                Edit::Open(NodeId(1), Side::West),
            ])
            .unwrap();
        assert_eq!(east.level(&replaced), None);
        assert_eq!(east.bounds(&replaced), None);
    }

    #[test]
    fn outer_faces_keep_their_support_at_the_grid_limits() {
        for n in [i32::MIN, i32::MAX] {
            let cell = Cell::new(n, n, 2);
            let map = Dungeon::default()
                .edited(&[Edit::Paint(NodeId(1), cell)])
                .unwrap();
            for side in Side::ALL {
                let map = map.edited(&[Edit::Open(NodeId(1), side)]).unwrap();
                assert_eq!(representative(&map, cell.edge(side)), Some((cell, side)));
            }
        }
    }

    #[test]
    fn a_link_hits_at_either_endpoint_but_only_once_on_stacked_floors() {
        let (a, b, c) = (NodeId(1), NodeId(2), NodeId(3));
        let link = |id, from, to| {
            Edit::AddTransition(Transition {
                id: TransitionId(id),
                from,
                to,
                kind: TransitionKind::Portal,
            })
        };
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(a, Cell::new(1, 2, 0)),
                Edit::Paint(b, Cell::new(-2, 3, 4)),
                Edit::Paint(c, Cell::new(1, 2, 4)),
                Edit::SetStart(Some(a)),
                link(9, a, b),
                link(3, c, a),
            ])
            .unwrap();
        let (vertical, across) = (Link(TransitionId(3)), Link(TransitionId(9)));
        assert_eq!(
            hits(&map, pos2(1.5, 2.5), Elevation::from_level(0), 20., &[]),
            [Tile(a), Start(a), vertical, across, Tile(c)]
        );
        assert_eq!(
            hits(&map, pos2(-1.5, 3.5), Elevation::from_level(4), 20., &[]),
            [Tile(b), across]
        );
        assert_eq!(vertical.level(&map), Some(Elevation::from_level(4)));
        assert_eq!(
            across.bounds(&map),
            Some(Rect::from_min_max(pos2(-2., 2.), pos2(2., 4.)))
        );
        assert_eq!(
            Start(a).bounds(&map),
            Some(Rect::from_min_max(pos2(1., 2.), pos2(2., 3.)))
        );

        let map = map
            .edited(&[Edit::SetStart(Some(b)), Edit::Erase(c)])
            .unwrap();
        for stale in [Start(a), Tile(c), vertical] {
            assert_eq!(stale.level(&map), None);
            assert_eq!(stale.bounds(&map), None);
        }
    }
}
