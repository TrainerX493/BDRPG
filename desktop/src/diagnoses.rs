use crate::elevation::display_elevation;
use crate::inspect::{representative, Target};
use bdrpg::dungeon::{Dungeon, EditError, NodeId, TransitionKind};
use bdrpg::layout::SurfaceRef;
use bdrpg::navigation::{LinkId, Obstruction};
use bdrpg::project::MapEditError;
#[cfg(test)]
use bdrpg::spatial::Side;
use bdrpg::spatial::{Cell, Edge};
use editor_model::{Diagnostic, Rejection, RejectionTarget, Session};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) enum Kind {
    Rejected,
    BlockedLink,
    InvalidStairRun,
    AbstractStair,
    ObstructedFloor,
    Start,
}

impl Kind {
    pub(crate) const ALL: [Self; 6] = [
        Self::Rejected,
        Self::BlockedLink,
        Self::InvalidStairRun,
        Self::AbstractStair,
        Self::ObstructedFloor,
        Self::Start,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Rejected => "Rejected edit",
            Self::BlockedLink => "Blocked link",
            Self::InvalidStairRun => "Invalid stair",
            Self::AbstractStair => "Abstract stair",
            Self::ObstructedFloor => "No room to stand",
            Self::Start => "Start",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Row {
    pub kind: Kind,
    pub label: String,
    pub detail: String,
    pub context: String,
    pub target: Option<Target>,
    pub link: Option<LinkId>,
    pub related: Vec<Target>,
    pub cell: Option<Cell>,
}

fn location(cell: Cell) -> String {
    format!(
        "({}, {}), elev. {}",
        cell.x,
        cell.z,
        display_elevation(cell.level)
    )
}

fn tile(map: &Dungeon, id: NodeId) -> String {
    format!("Tile Space #{} · {}", id.0, location(map.floors()[&id]))
}

fn edge_location(edge: Edge) -> String {
    let [[x, z], [u, v]] = edge.endpoints();
    format!(
        "({x}, {z}) to ({u}, {v}), elev. {}",
        display_elevation(edge.level())
    )
}

pub(super) fn edit_reason(error: MapEditError) -> String {
    match error {
        MapEditError::Edit(EditError::Occupied(cell)) => {
            format!("the cell {} already has a Tile Space", location(cell))
        }
        MapEditError::Edit(EditError::AmbiguousFloorReplacement(cell)) => {
            format!(
                "more than one nearby editable Tile Space matches the cell {}; choose an exact height instead",
                location(cell)
            )
        }
        MapEditError::Edit(EditError::EdgeOccupied(edge)) => {
            format!("the side {} already has a boundary", edge_location(edge))
        }
        error => error.to_string(),
    }
}

/// The status bar needs a short name even when the Inspector is collapsed.
pub(crate) fn obstacle(map: &Dungeon, cause: Obstruction) -> String {
    match cause {
        Obstruction::AuthoredBoundary(edge, id) => {
            format!("{:?} #{}", map.boundaries()[&edge].kind, id.0)
        }
        Obstruction::GeneratedWall(_) => "Generated wall".into(),
        Obstruction::Surface(SurfaceRef::Floor(id)) => format!("Tile Space #{}", id.0),
        Obstruction::Surface(SurfaceRef::Custom(id)) => format!("Custom surface #{}", id.0),
        Obstruction::StairTread(id) => format!("Tread of stair #{}", id.0),
        Obstruction::InvalidStairRun => "an invalid stair".into(),
    }
}

impl Row {
    fn new(kind: Kind, label: impl Into<String>, target: Option<Target>) -> Self {
        Self {
            kind,
            label: label.into(),
            detail: String::new(),
            context: String::new(),
            target,
            link: None,
            related: Vec::new(),
            cell: None,
        }
    }

    fn relate(&mut self, target: Target) {
        if self.target != Some(target) && !self.related.contains(&target) {
            self.related.push(target);
        }
    }

    fn blocked_by(&mut self, map: &Dungeon, cause: Obstruction) {
        let what = obstacle(map, cause);
        let where_at = match cause {
            Obstruction::AuthoredBoundary(edge, id) => {
                self.relate(Target::Boundary(edge, id));
                edge_location(edge)
            }
            Obstruction::GeneratedWall(edge) => {
                let (cell, side) =
                    representative(map, edge).expect("a generated wall borders a floor");
                let id = map.at(cell).expect("representative floor exists");
                self.relate(Target::Tile(id));
                format!("{side:?} side of {}", tile(map, id))
            }
            Obstruction::Surface(SurfaceRef::Floor(id)) => {
                self.relate(Target::Tile(id));
                location(map.floors()[&id])
            }
            Obstruction::Surface(SurfaceRef::Custom(id)) => {
                let surface = map.layout().custom_surfaces()[&id];
                let [x, z] = surface.min;
                let [u, v] = surface.max;
                format!(
                    "subgrid ({x}, {z}) to ({u}, {v}), elev. {}",
                    display_elevation(surface.level)
                )
            }
            Obstruction::StairTread(id) => {
                self.relate(Target::Link(id));
                let stair = map.transitions()[&id];
                format!("#{} to #{}", stair.from.0, stair.to.0)
            }
            Obstruction::InvalidStairRun => {
                self.detail =
                    "A straight flight won't fit. Check alignment, length and rise.".into();
                return;
            }
        };
        self.detail = format!("Blocked by {what} · {where_at}");
    }
}

fn rejected(session: &Session, rejection: Rejection) -> Row {
    let map = session.map().dungeon();
    let reason = match (rejection.error, rejection.target) {
        (MapEditError::Edit(EditError::MissingNode(id)), _) => {
            format!("No Tile Space #{} exists.", id.0)
        }
        (MapEditError::Edit(EditError::IdExhausted), RejectionTarget::Side(..)) => {
            "Not enough boundary IDs for this edit.".into()
        }
        (MapEditError::Edit(EditError::IdExhausted), RejectionTarget::Cell(_)) => {
            "Not enough Tile Space IDs for this edit.".into()
        }
        (MapEditError::Edit(EditError::IdExhausted), _) => "Not enough IDs for this edit.".into(),
        (error, _) => edit_reason(error),
    };
    let mut row = Row::new(Kind::Rejected, "Edit rejected", None);
    row.detail = format!("Map #{} · {reason}", session.map_id().0);
    match rejection.target {
        RejectionTarget::Map => {}
        RejectionTarget::Cell(cell) => {
            row.cell = Some(cell);
            row.context = format!("Cell {}", location(cell));
        }
        RejectionTarget::Floor(id) | RejectionTarget::Side(id, _) => {
            row.target = Some(Target::Tile(id));
            write!(row.label, " · #{}", id.0).unwrap();
            row.context = tile(map, id);
            if let RejectionTarget::Side(_, side) = rejection.target {
                write!(row.context, " · {side:?} side").unwrap();
                let edge = map.floors()[&id].edge(side);
                if let Some(boundary) = map.boundaries().get(&edge) {
                    row.relate(Target::Boundary(edge, boundary.id));
                    write!(row.context, " · {:?} #{}", boundary.kind, boundary.id.0).unwrap();
                }
            }
        }
    }
    row
}

pub(crate) fn rows(session: &Session) -> Vec<Row> {
    let map = session.map().dungeon();
    let link_row = |id: LinkId, kind, status: &str, cause| {
        let link = session.compiled().links()[&id];
        let (name, target) = match id {
            LinkId::Neighbor(from, to) => (format!("#{} to #{}", from.0, to.0), Target::Tile(from)),
            LinkId::Transition(id) => {
                let name = match map.transitions()[&id].kind {
                    TransitionKind::Stair => "stair",
                    TransitionKind::Portal => "portal",
                };
                (format!("{name} #{}", id.0), Target::Link(id))
            }
        };
        let mut row = Row::new(kind, format!("{status} {name}"), Some(target));
        row.link = Some(id);
        row.context = format!("From {}\nTo {}", tile(map, link.from), tile(map, link.to));
        row.relate(Target::Tile(link.from));
        row.relate(Target::Tile(link.to));
        if let Some(cause) = cause {
            row.blocked_by(map, cause);
        } else {
            row.detail = "No physical flight is enabled. Preview cannot use this stair.".into();
        }
        row
    };

    session
        .diagnostics()
        .map(|problem| match problem {
            Diagnostic::Rejected(rejection) => rejected(session, rejection),
            Diagnostic::MissingStart => {
                let advice = if map.floors().is_empty() {
                    "Paint a Tile Space, select it in the Outliner and choose Set start here."
                } else {
                    "Select a clear Tile Space in the Outliner and choose Set start here."
                };
                let mut row = Row::new(Kind::Start, "Missing start", None);
                row.detail = format!("Map #{} · {advice}", session.map_id().0);
                row
            }
            Diagnostic::BlockedStart(id, cause) => {
                let mut row = Row::new(
                    Kind::Start,
                    format!("Start blocked · #{}", id.0),
                    Some(Target::Start(id)),
                );
                row.context = format!("Start on {}", tile(map, id));
                row.relate(Target::Tile(id));
                row.blocked_by(map, cause);
                row
            }
            Diagnostic::BlockedLink { id, cause, via } => {
                let mut row = link_row(id, Kind::BlockedLink, "Blocked", Some(cause));
                if let Some((edge, gate)) = via {
                    row.relate(Target::Boundary(edge, gate));
                    write!(
                        row.context,
                        "\nVia Door #{} · {}",
                        gate.0,
                        edge_location(edge)
                    )
                    .unwrap();
                }
                row
            }
            Diagnostic::AbstractStair(id) => link_row(id, Kind::AbstractStair, "Abstract", None),
            Diagnostic::InvalidStairRun(id) => link_row(
                id,
                Kind::InvalidStairRun,
                "Invalid",
                Some(Obstruction::InvalidStairRun),
            ),
            Diagnostic::ObstructedFloor(id, cause) => {
                let mut row = Row::new(
                    Kind::ObstructedFloor,
                    format!("No room to stand · #{}", id.0),
                    Some(Target::Tile(id)),
                );
                row.context = tile(map, id);
                row.blocked_by(map, cause);
                row
            }
        })
        .collect()
}

#[cfg(test)]
pub(crate) fn fixture() -> Dungeon {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Edit, Transition, TransitionId};
    use bdrpg::metrics::Dimensions;

    let stair = |id, to| {
        Edit::AddTransition(Transition {
            id: TransitionId(id),
            from: NodeId(31),
            to: NodeId(to),
            kind: TransitionKind::Stair,
        })
    };
    Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                door_width_mm: 499,
                ..Dimensions::default()
            }),
            Edit::Paint(NodeId(11), Cell::new(-3, 1, 0)),
            Edit::Paint(NodeId(44), Cell::new(-3, 1, 4)),
            Edit::SetStart(Some(NodeId(11))),
            Edit::Paint(NodeId(21), Cell::new(0, 1, 0)),
            Edit::Paint(NodeId(22), Cell::new(1, 1, 0)),
            Edit::SetBoundary(
                NodeId(21),
                Side::East,
                Boundary {
                    id: BoundaryId(57),
                    kind: BoundaryKind::Door,
                },
            ),
            Edit::Paint(NodeId(31), Cell::new(3, 1, 0)),
            Edit::Paint(NodeId(32), Cell::new(4, 2, 4)),
            Edit::Paint(NodeId(33), Cell::new(5, 1, 4)),
            stair(61, 32),
            Edit::SetStairRun(TransitionId(61), true),
            stair(62, 33),
        ])
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Edit, Transition, TransitionId};
    use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
    use bdrpg::metrics::Dimensions;
    use bdrpg::navigation::FollowError;
    use bdrpg::project::Project;
    use bdrpg::spatial::Elevation;
    use editor_model::Tool;
    use Target::{Boundary as Face, Link, Start, Tile};

    fn open(dir: &tempfile::TempDir, map: Dungeon) -> Session {
        let mut project = Project::default();
        project.add_map("Diagnostics".into(), map).unwrap();
        project.save(dir.path()).unwrap();
        Session::open(dir.path(), None).unwrap()
    }

    #[test]
    fn isolated_standing_floor_and_start_have_separate_diagnostics() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir, fixture());
        let original = rows(&session);
        assert_eq!(original.len(), 6);
        let start = &original[0];
        let floor = &original[5];
        assert_eq!(
            (start.kind, start.target),
            (Kind::Start, Some(Start(NodeId(11))))
        );
        assert_eq!(start.related, [Tile(NodeId(11)), Tile(NodeId(44))]);
        assert_eq!(
            (floor.kind, floor.target),
            (Kind::ObstructedFloor, Some(Tile(NodeId(11))))
        );
        assert_eq!(floor.related, [Tile(NodeId(44))]);
        for row in [start, floor] {
            assert!(row.context.contains("Tile Space #11 · (-3, 1), elev. 0"));
            assert!(row
                .detail
                .contains("Blocked by Tile Space #44 · (-3, 1), elev. 0.4"));
        }
        assert!(session.set_start(NodeId(21)).unwrap());
        assert_eq!(rows(&session), original[1..]);
        assert!(session.undo());
        assert_eq!(rows(&session), original);
        let clear = fixture()
            .edited(&[Edit::Move(NodeId(44), Cell::new(-3, 1, 8))])
            .unwrap();
        assert_eq!(rows(&open(&dir, clear)), original[1..5]);
    }

    #[test]
    fn a_narrow_door_and_two_different_stair_problems_clear_without_removing_links() {
        let dir = tempfile::tempdir().unwrap();
        let problems = rows(&open(&dir, fixture()));
        let door = Face(Cell::new(0, 1, 0).edge(Side::East), BoundaryId(57));
        for (row, from, to) in [(&problems[1], 21, 22), (&problems[2], 22, 21)] {
            assert_eq!(
                (row.kind, row.target),
                (Kind::BlockedLink, Some(Tile(NodeId(from))))
            );
            assert_eq!(row.label, format!("Blocked #{from} to #{to}"));
            assert_eq!(row.link, Some(LinkId::Neighbor(NodeId(from), NodeId(to))));
            assert_eq!(row.related, [Tile(NodeId(to)), door]);
            assert!(row
                .detail
                .contains("Blocked by Door #57 · (1, 1) to (1, 2), elev. 0"));
        }
        for (row, kind, id, to) in [
            (&problems[3], Kind::InvalidStairRun, 61, 32),
            (&problems[4], Kind::AbstractStair, 62, 33),
        ] {
            assert_eq!((row.kind, row.target), (kind, Some(Link(TransitionId(id)))));
            assert_eq!(row.label, format!("{} #{id}", kind.label()));
            assert_eq!(row.related, [Tile(NodeId(31)), Tile(NodeId(to))]);
            assert!(row.context.contains("From Tile Space #31"));
            assert!(row.context.contains(&format!("To Tile Space #{to}")));
        }
        let fixed = fixture()
            .edited(&[
                Edit::SetDimensions(Dimensions::default()),
                Edit::Move(NodeId(32), Cell::new(3, 3, 4)),
                Edit::Move(NodeId(33), Cell::new(3, -1, 4)),
                Edit::SetStairRun(TransitionId(62), true),
            ])
            .unwrap();
        let session = open(&dir, fixed);
        assert_eq!(session.compiled().links().len(), 4);
        assert_eq!(rows(&session), [problems[0].clone(), problems[5].clone()]);
    }

    #[test]
    fn missing_start_and_failed_edits_never_point_to_nonexistent_objects() {
        let dir = tempfile::tempdir().unwrap();
        let id = NodeId(u64::MAX);
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(id, Cell::new(0, 0, 0)),
                Edit::SetBoundary(
                    id,
                    Side::North,
                    Boundary {
                        id: BoundaryId(u64::MAX),
                        kind: BoundaryKind::Wall,
                    },
                ),
            ])
            .unwrap();
        let mut session = open(&dir, map);
        let missing = rows(&session);
        assert_eq!(missing.len(), 1);
        assert_eq!(
            (missing[0].kind, missing[0].target, missing[0].cell),
            (Kind::Start, None, None)
        );
        assert!(missing[0].detail.contains("Map #1"));
        session.set_start(NodeId(99)).unwrap_err();
        let failed = rows(&session);
        assert_eq!(failed[1..], missing);
        assert_eq!((failed[0].kind, failed[0].target), (Kind::Rejected, None));
        assert!(failed[0].detail.contains("Tile Space #99"));
        assert!(session.set_start(id).unwrap());
        assert!(rows(&session).is_empty());

        session.tool = Tool::Floor;
        session.begin_stroke((-0.5, 2.5));
        session.finish_stroke().unwrap_err();
        let failed = &rows(&session)[0];
        assert_eq!(
            (failed.target, failed.cell),
            (None, Some(Cell::new(-1, 2, 0)))
        );
        assert!(failed.context.contains("Cell (-1, 2), elev. 0"));

        session.tool = Tool::Opening;
        session.begin_stroke((0.5, 0.9));
        session.finish_stroke().unwrap_err();
        let failed = &rows(&session)[0];
        assert_eq!((failed.target, failed.cell), (Some(Tile(id)), None));
        assert!(failed.related.is_empty());
        assert!(failed.context.contains(&format!("Tile Space #{}", id.0)));
        assert!(failed.context.contains("South side"));
        assert!(failed.detail.contains("boundary IDs"));
        session.begin_stroke((0.5, 0.1));
        assert!(session.finish_stroke().unwrap());
        assert!(rows(&session).is_empty());
    }

    #[test]
    fn the_gate_is_not_the_lower_wall_and_permission_is_not_an_obstruction() {
        let dir = tempfile::tempdir().unwrap();
        let upper = Cell::new(0, 0, 0);
        let lower = Cell::new(0, 0, -8);
        let gate = Face(upper.edge(Side::East), BoundaryId(71));
        let base = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), upper),
                Edit::Paint(NodeId(2), Cell::new(1, 0, 0)),
                Edit::Paint(NodeId(3), lower),
                Edit::SetStart(Some(NodeId(1))),
                Edit::SetBoundary(
                    NodeId(1),
                    Side::East,
                    Boundary {
                        id: BoundaryId(71),
                        kind: BoundaryKind::Door,
                    },
                ),
                Edit::SetExteriorWalls(true),
            ])
            .unwrap();
        let generated = rows(&open(&dir, base.clone()));
        assert_eq!(generated.len(), 2);
        assert_eq!(
            generated[0].related,
            [Tile(NodeId(2)), Tile(NodeId(3)), gate]
        );
        assert!(generated[0]
            .detail
            .contains("Generated wall · East side of Tile Space #3"));
        assert!(generated[0].context.contains("Via Door #71"));
        let wall = Boundary {
            id: BoundaryId(86),
            kind: BoundaryKind::Wall,
        };
        let painted = base
            .edited(&[Edit::SetBoundary(NodeId(3), Side::East, wall)])
            .unwrap();
        let authored = rows(&open(&dir, painted.clone()));
        assert_eq!(
            authored[0].related,
            [Tile(NodeId(2)), Face(lower.edge(Side::East), wall.id), gate]
        );
        assert!(authored[0]
            .detail
            .contains("Blocked by Wall #86 · (1, 0) to (1, 1), elev. -0.8"));
        for map in [base, painted] {
            let clear = map.edited(&[Edit::Open(NodeId(3), Side::East)]).unwrap();
            let session = open(&dir, clear);
            let mut player = session.compiled().try_preview().unwrap();
            assert_eq!(
                player.try_follow(LinkId::Neighbor(NodeId(1), NodeId(2)), |_| false),
                Err(FollowError::Denied)
            );
            assert!(rows(&session).is_empty());
        }
    }

    #[test]
    fn surfaces_treads_and_parallel_portals_never_alias_matching_floor_ids() {
        let dir = tempfile::tempdir().unwrap();
        let base = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(7), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(8), Cell::new(1, 0, 0)),
                Edit::SetStart(Some(NodeId(7))),
            ])
            .unwrap();
        let roof = base
            .edited(&[Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(7),
                Surface {
                    min: [3, 1],
                    max: [5, 3],
                    level: Elevation::from_level(7),
                },
            ))])
            .unwrap();
        let surface = rows(&open(&dir, roof));
        assert_eq!(surface[0].related, [Tile(NodeId(8))]);
        assert!(surface[0]
            .detail
            .contains("Custom surface #7 · subgrid (3, 1) to (5, 3), elev. 0.7"));
        let portal = |id| {
            Edit::AddTransition(Transition {
                id: TransitionId(id),
                from: NodeId(7),
                to: NodeId(8),
                kind: TransitionKind::Portal,
            })
        };
        let blocked = base
            .edited(&[
                Edit::Paint(NodeId(9), Cell::new(1, 0, 7)),
                portal(7),
                portal(8),
            ])
            .unwrap();
        let issues = rows(&open(&dir, blocked));
        for (row, id) in [(&issues[2], 7), (&issues[3], 8)] {
            assert_eq!(row.target, Some(Link(TransitionId(id))));
            assert_eq!(row.label, format!("Blocked portal #{id}"));
            assert_eq!(
                row.related,
                [Tile(NodeId(7)), Tile(NodeId(8)), Tile(NodeId(9))]
            );
            assert!(row.detail.contains("Blocked by Tile Space #9"));
        }
        let step = base
            .edited(&[
                Edit::Move(NodeId(8), Cell::new(1, 0, 1)),
                Edit::AddTransition(Transition {
                    id: TransitionId(7),
                    from: NodeId(7),
                    to: NodeId(8),
                    kind: TransitionKind::Stair,
                }),
                Edit::SetStairRun(TransitionId(7), true),
            ])
            .unwrap();
        let treads = rows(&open(&dir, step));
        assert_eq!(treads[0].related, [Tile(NodeId(8)), Link(TransitionId(7))]);
        assert!(treads[0].detail.contains("Tread of stair #7"));
    }
}
