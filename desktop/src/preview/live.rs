use bdrpg::dungeon::{Boundary, BoundaryKind, NodeId};
use bdrpg::layout::SurfaceRef;
use bdrpg::navigation::{CompiledMap, FollowError, Link, LinkId, Obstruction, Traversal};
use bdrpg::spatial::{Edge, Elevation, Side};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Control {
    Forward,
    Run,
    Back,
    RunBack,
    StrafeLeft,
    RunLeft,
    StrafeRight,
    RunRight,
    Left,
    Right,
}

impl Control {
    pub(crate) fn walking(self) -> Self {
        match self {
            Self::Run => Self::Forward,
            Self::RunBack => Self::Back,
            Self::RunLeft => Self::StrafeLeft,
            Self::RunRight => Self::StrafeRight,
            other => other,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Player {
    pub(crate) node: NodeId,
    pub(crate) facing: Side,
}

/// The exact authored object named by the blocked step, not a guessed neighbor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Blocker {
    Boundary(Edge, Boundary),
    Floor(NodeId),
}

/// A candidate of the refused directional step, not a selectable target.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct RouteCandidate {
    destination: NodeId,
    elevation: Elevation,
    physical: Option<Traversal>,
}

impl RouteCandidate {
    fn description(self, map: &CompiledMap) -> String {
        let status = match self.physical {
            Some(Traversal::Walk) => "physically clear".into(),
            Some(Traversal::Blocked(Obstruction::AuthoredBoundary(edge, id))) => {
                authored_boundary(map, edge)
                    .filter(|boundary| boundary.id == id && boundary.kind != BoundaryKind::Opening)
                    .map_or_else(
                        || format!("blocked by boundary #{}", id.0),
                        |boundary| format!("blocked by {:?} #{}", boundary.kind, id.0),
                    )
            }
            Some(Traversal::Blocked(Obstruction::Surface(SurfaceRef::Floor(id)))) => {
                format!("blocked by Tile Space #{}", id.0)
            }
            Some(Traversal::Blocked(Obstruction::Surface(SurfaceRef::Custom(id)))) => {
                format!("blocked by Custom Surface #{}", id.0)
            }
            Some(Traversal::Portal) | None => "physical status unknown".into(),
        };
        format!(
            "Tile Space #{} at Elevation {:.2}: {status}",
            self.destination.0,
            crate::elevation::display_elevation(self.elevation)
        )
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Refusal {
    pub(super) reason: String,
    // Where a blocked step was headed. None when no step was tried.
    pub(super) toward: Option<Side>,
    pub(super) blocker: Option<Blocker>,
    routes: Vec<RouteCandidate>,
}

impl Refusal {
    pub(super) fn route_count(&self) -> usize {
        self.routes.len()
    }

    pub(super) fn route_details(&self, map: &CompiledMap) -> Option<Vec<String>> {
        (!self.routes.is_empty()).then(|| {
            self.routes
                .iter()
                .map(|route| route.description(map))
                .collect()
        })
    }

    fn step(direction: Side, reason: &str) -> Self {
        Self {
            reason: format!("{direction:?}: {reason}"),
            toward: Some(direction),
            blocker: None,
            routes: Vec::new(),
        }
    }

    fn boundary(direction: Side, edge: Edge, boundary: Boundary) -> Self {
        let reason = format!("blocked by {:?} #{}", boundary.kind, boundary.id.0);
        Self {
            blocker: Some(Blocker::Boundary(edge, boundary)),
            ..Self::step(direction, &reason)
        }
    }

    fn surface(direction: Side, surface: SurfaceRef) -> Self {
        Self {
            blocker: match surface {
                SurfaceRef::Floor(id) => Some(Blocker::Floor(id)),
                SurfaceRef::Custom(_) => None,
            },
            ..Self::step(direction, "no clearance")
        }
    }
}

fn authored_boundary(map: &CompiledMap, edge: Edge) -> Option<Boundary> {
    let plan = map.boundaries();
    plan.binary_search_by_key(&edge, |p| p.edge)
        .ok()
        .map(|i| plan[i].boundary)
}

// Explain a missing directional link before the runtime can report its own collision.
fn explain_missing_route(map: &CompiledMap, node: NodeId, side: Side) -> Option<Refusal> {
    let from = map.floors()[&node];
    let edge = from.edge(side);
    if let Some(wall) = authored_boundary(map, edge).filter(|b| b.kind == BoundaryKind::Wall) {
        return Some(Refusal::boundary(side, edge, wall));
    }
    if map.ordinary_rise_exceeded(node, side) {
        return Some(Refusal::step(
            side,
            "elevation difference exceeds step limit",
        ));
    }
    let mut across = from.neighbor(side)?;
    let mut walls = map.boundaries().iter().filter(|p| {
        p.boundary.kind == BoundaryKind::Wall
            && p.edge.endpoints() == edge.endpoints()
            && map.allows_ordinary_step(p.edge.level(), from.level)
    });
    let wall = walls.next()?;
    across.level = wall.edge.level();
    (walls.next().is_none() && map.floors().values().any(|&floor| floor == across))
        .then(|| Refusal::boundary(side, wall.edge, wall.boundary))
}

impl Player {
    /// Turn in place by quarters, right positive.
    pub(super) fn turn(&mut self, quarters: i32) {
        self.facing = self.relative(quarters);
    }

    fn relative(self, quarters: i32) -> Side {
        let at = i32::from(self.facing.heading().index()) / 8 + quarters;
        Side::ALL[at.rem_euclid(4) as usize]
    }

    pub(crate) fn launch(map: &CompiledMap, at: Option<NodeId>) -> Result<Self, &'static str> {
        let preview = match at {
            Some(node) => map.try_preview_at(node),
            None => map.try_preview(),
        }
        .map_err(|err| match err {
            FollowError::MissingStart if at.is_none() => "Set a start or select a Tile Space",
            FollowError::MissingStart => "Tile Space not found",
            _ => "No room to stand",
        })?;
        Ok(Self {
            node: preview.current(),
            facing: Side::North,
        })
    }

    pub(super) fn act(
        &mut self,
        map: &CompiledMap,
        control: Control,
        permit: impl FnOnce(&Link) -> bool,
    ) -> Result<Option<LinkId>, Refusal> {
        let mut preview = map.try_preview_at(self.node).map_err(|_| Refusal {
            reason: "Restart Preview".into(),
            toward: None,
            blocker: None,
            routes: Vec::new(),
        })?;
        let direction = match control {
            Control::Forward | Control::Run => self.facing,
            Control::Back | Control::RunBack => self.facing.opposite(),
            Control::StrafeLeft | Control::RunLeft => self.relative(-1),
            Control::StrafeRight | Control::RunRight => self.relative(1),
            Control::Left | Control::Right => {
                self.turn(if control == Control::Right { 1 } else { -1 });
                return Ok(None);
            }
        };
        let id = self.route(map, direction)?;
        let refuse = |reason| Refusal::step(direction, reason);
        preview.try_follow(id, permit).map_err(|err| match err {
            FollowError::Denied => refuse("access denied"),
            FollowError::Blocked(Obstruction::AuthoredBoundary(edge, id)) => {
                authored_boundary(map, edge)
                    .filter(|b| b.id == id && b.kind != BoundaryKind::Opening)
                    .map(|b| Refusal::boundary(direction, edge, b))
                    .unwrap_or_else(|| refuse("wall or door blocks the way"))
            }
            FollowError::Blocked(Obstruction::Surface(surface)) => {
                Refusal::surface(direction, surface)
            }
            _ => refuse("no path this way"),
        })?;
        self.node = preview.current();
        Ok(Some(id))
    }

    fn directional_neighbors(
        self,
        map: &CompiledMap,
        direction: Side,
    ) -> impl Iterator<Item = LinkId> + '_ {
        let from = map.floors()[&self.node];
        let neighbor = |to| LinkId::Neighbor(self.node, NodeId(to));
        let neighbors = map.links().range(neighbor(0)..=neighbor(u64::MAX));
        neighbors.filter_map(move |(&id, link)| {
            let to = map.floors()[&link.to];
            let straight = match direction {
                Side::North => to.x == from.x && to.z < from.z,
                Side::East => to.z == from.z && to.x > from.x,
                Side::South => to.x == from.x && to.z > from.z,
                Side::West => to.z == from.z && to.x < from.x,
            };
            straight.then_some(id)
        })
    }

    // Consider only ordinary links in the requested direction. The compiled physical
    // verdict can distinguish a sole open route in a stack; a permission refusal
    // on the selected route never redirects the step to another floor.
    fn route(self, map: &CompiledMap, direction: Side) -> Result<LinkId, Refusal> {
        let mut choices = self.directional_neighbors(map, direction);
        let id = choices.next().ok_or_else(|| {
            explain_missing_route(map, self.node, direction)
                .unwrap_or_else(|| Refusal::step(direction, "no path this way"))
        })?;
        let Some(second) = choices.next() else {
            // Keep a lone blocked link so try_follow can report its exact obstruction.
            return Ok(id);
        };
        let mut open = std::iter::once(id)
            .chain(std::iter::once(second))
            .chain(choices)
            .filter(|&id| map.traversal(id) == Some(&Traversal::Walk));
        match (open.next(), open.next()) {
            (Some(only), None) => Ok(only),
            _ => Err(Refusal {
                // Revisit the same read-only iterator only to explain an ambiguity.
                // The complete list comes from this walk's snapshot, not an edit
                // to the open map, and never invokes a permission callback.
                routes: self
                    .directional_neighbors(map, direction)
                    .map(|id| {
                        let destination = map.links()[&id].to;
                        RouteCandidate {
                            destination,
                            elevation: map.floors()[&destination].level,
                            physical: map.traversal(id).copied(),
                        }
                    })
                    .collect(),
                ..Refusal::step(direction, "multiple routes this way")
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdrpg::dungeon::{BoundaryId, Dungeon, Edit, Transition, TransitionId, TransitionKind};
    use bdrpg::metrics::Dimensions;
    use bdrpg::navigation::Travel;
    use bdrpg::spatial::{Cell, Elevation};
    use Control::{Back, Forward, Left, Right};
    use Side::{East, North, South, West};

    const HOME: NodeId = NodeId(1);
    const WALL: Boundary = Boundary {
        id: BoundaryId(1),
        kind: BoundaryKind::Wall,
    };

    fn unexpected_permission(_: &Link) -> bool {
        panic!("no traversal should have reached permission")
    }

    fn refused(
        toward: Side,
        reason: &str,
        blocker: Option<Blocker>,
    ) -> Result<Option<LinkId>, Refusal> {
        Err(Refusal {
            reason: format!("{toward:?}: {reason}"),
            toward: Some(toward),
            blocker,
            routes: Vec::new(),
        })
    }

    fn check_contact(map: &CompiledMap, control: Control, reason: &str, blocker: Option<Blocker>) {
        let mut player = Player::launch(map, Some(HOME)).unwrap();
        let start = player;
        assert_eq!(
            player.act(map, control, unexpected_permission),
            refused(if control == Back { South } else { North }, reason, blocker)
        );
        assert_eq!(player, start);
    }

    fn check_ambiguous(
        map: &CompiledMap,
        destinations: &[NodeId],
        control: Control,
        facing: Side,
        rows: &[&str],
    ) {
        let mut player = Player {
            facing,
            ..Player::launch(map, Some(HOME)).unwrap()
        };
        let start = player;
        let refusal = player.act(map, control, unexpected_permission).unwrap_err();
        assert_eq!(refusal.reason, "North: multiple routes this way");
        assert_eq!(refusal.toward, Some(North));
        assert_eq!(refusal.blocker, None);
        assert_eq!(player, start);
        let expected: Vec<_> = destinations
            .iter()
            .map(|&destination| RouteCandidate {
                destination,
                elevation: map.floors()[&destination].level,
                physical: map.traversal(LinkId::Neighbor(HOME, destination)).copied(),
            })
            .collect();
        assert_eq!(refusal.routes, expected);
        assert_eq!(refusal.route_details(map).unwrap(), rows);
    }

    #[test]
    fn a_missing_link_needs_a_wall_on_the_attempted_face() {
        let room = Dungeon::default()
            .edited(&[
                Edit::Paint(HOME, Cell::new(0, 0, 0)),
                Edit::SetExteriorWalls(true),
            ])
            .unwrap();
        for (control, side) in [(Forward, North), (Back, South)] {
            let painted = room.edited(&[Edit::SetBoundary(HOME, side, WALL)]).unwrap();
            let open = painted.edited(&[Edit::Open(HOME, side)]).unwrap();
            let door = Boundary {
                kind: BoundaryKind::Door,
                ..WALL
            };
            let doorway = room.edited(&[Edit::SetBoundary(HOME, side, door)]).unwrap();
            for (dungeon, reason, blocker) in [
                (&room, "no path this way", None),
                (
                    &painted,
                    "blocked by Wall #1",
                    Some(Blocker::Boundary(Cell::new(0, 0, 0).edge(side), WALL)),
                ),
                (&open, "no path this way", None),
                (&doorway, "no path this way", None),
            ] {
                check_contact(&dungeon.compile(), control, reason, blocker);
            }
        }
    }

    #[test]
    fn an_opposite_wall_needs_a_floor_across_the_step() {
        const TOO_HIGH: &str = "elevation difference exceeds step limit";
        for (z, level, side, reason, selectable) in [
            (1, 1, North, "blocked by Wall #1", true),
            (1, -1, North, "blocked by Wall #1", true),
            (1, 7, North, "blocked by Wall #1", true),
            (1, 8, North, TOO_HIGH, false),
            (0, -1, South, "no path this way", false),
        ] {
            let map = Dungeon::default()
                .edited(&[
                    Edit::Paint(HOME, Cell::new(0, 0, 0)),
                    Edit::Paint(NodeId(2), Cell::new(0, z, level)),
                    Edit::SetBoundary(NodeId(2), side, WALL),
                ])
                .unwrap()
                .compile();
            let blocker =
                selectable.then_some(Blocker::Boundary(Cell::new(0, z, level).edge(side), WALL));
            check_contact(&map, Back, reason, blocker);
        }
    }

    #[test]
    fn ordinary_rise_refusal_and_equality_ignore_auto_wall_preference() {
        for exterior in [false, true] {
            for ticks in [70, 71, -70, -71] {
                let target = NodeId(2);
                let next = Cell {
                    level: Elevation::from_tenths(ticks).unwrap(),
                    ..Cell::new(0, -1, 0)
                };
                let dungeon = Dungeon::default()
                    .edited(&[
                        Edit::Paint(HOME, Cell::new(0, 0, 0)),
                        Edit::Paint(target, next),
                        Edit::SetExteriorWalls(exterior),
                    ])
                    .unwrap();
                let map = dungeon.compile();
                if ticks == 70 || ticks == -70 {
                    let mut player = Player::launch(&map, Some(HOME)).unwrap();
                    assert_eq!(
                        player.act(&map, Forward, |_| true),
                        Ok(Some(LinkId::Neighbor(HOME, target)))
                    );
                    assert_eq!(player.node, target);
                } else {
                    check_contact(
                        &map,
                        Forward,
                        "elevation difference exceeds step limit",
                        None,
                    );
                    let walled = dungeon
                        .edited(&[Edit::SetBoundary(HOME, North, WALL)])
                        .unwrap()
                        .compile();
                    check_contact(
                        &walled,
                        Forward,
                        "blocked by Wall #1",
                        Some(Blocker::Boundary(Cell::new(0, 0, 0).edge(North), WALL)),
                    );
                }
            }
        }
    }

    #[test]
    fn an_out_of_range_stack_does_not_hide_an_eligible_authored_wall() {
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(HOME, Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, -1, 1)),
                Edit::Paint(NodeId(3), Cell::new(0, -1, 8)),
                Edit::SetBoundary(NodeId(2), South, WALL),
            ])
            .unwrap()
            .compile();
        check_contact(
            &map,
            Forward,
            "blocked by Wall #1",
            Some(Blocker::Boundary(Cell::new(0, -1, 1).edge(South), WALL)),
        );
    }

    #[test]
    fn stacked_opposite_walls_do_not_name_a_guess() {
        let lower = Boundary {
            id: BoundaryId(2),
            ..WALL
        };
        for (z, side) in [(-1, South), (0, North)] {
            let map = Dungeon::default()
                .edited(&[
                    Edit::Paint(HOME, Cell::new(0, 0, 0)),
                    Edit::Paint(NodeId(2), Cell::new(0, -1, 1)),
                    Edit::SetBoundary(NodeId(2), South, WALL),
                    Edit::Paint(NodeId(3), Cell::new(0, z, -1)),
                    Edit::SetBoundary(NodeId(3), side, lower),
                ])
                .unwrap()
                .compile();
            check_contact(&map, Forward, "no path this way", None);
        }
    }

    #[test]
    fn a_lower_wall_can_obstruct_an_existing_link() {
        let door = Boundary {
            id: BoundaryId(8),
            kind: BoundaryKind::Door,
        };
        let hall = Dungeon::default()
            .edited(&[
                Edit::Paint(
                    HOME,
                    Cell {
                        level: Elevation::from_tenths(90).unwrap(),
                        ..Cell::new(0, 0, 0)
                    },
                ),
                Edit::Paint(
                    NodeId(2),
                    Cell {
                        level: Elevation::from_tenths(30).unwrap(),
                        ..Cell::new(0, -1, 0)
                    },
                ),
                Edit::Paint(NodeId(3), Cell::new(0, 0, 0)),
            ])
            .unwrap();
        for auto_wall in [false, true] {
            let map = hall
                .edited(&[
                    Edit::SetExteriorWalls(auto_wall),
                    Edit::SetBoundary(NodeId(3), North, WALL),
                    Edit::SetBoundary(HOME, North, door),
                ])
                .unwrap()
                .compile_with_ordinary_step_mm(1500);
            assert_eq!(
                map.links()[&LinkId::Neighbor(HOME, NodeId(2))].travel,
                Travel::Door(door.id)
            );
            check_contact(
                &map,
                Forward,
                "blocked by Wall #1",
                Some(Blocker::Boundary(Cell::new(0, 0, 0).edge(North), WALL)),
            );
        }
    }

    #[test]
    fn turn_and_step_from_an_inspected_tile_space_without_a_start() {
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(HOME, Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, -1, 0)),
                Edit::Paint(NodeId(3), Cell::new(1, 0, 1)),
                Edit::Paint(NodeId(4), Cell::new(0, 1, 0)),
                Edit::Paint(NodeId(u64::MAX), Cell::new(-1, 0, 0)),
            ])
            .unwrap()
            .compile();
        assert!(Player::launch(&map, None).is_err());
        let mut player = Player::launch(&map, Some(HOME)).unwrap();
        assert_eq!(player.facing, North);
        for (turn, facing, to) in [
            (Left, West, NodeId(u64::MAX)),
            (Right, North, NodeId(2)),
            (Right, East, NodeId(3)),
            (Right, South, NodeId(4)),
            (Right, West, NodeId(u64::MAX)),
        ] {
            assert_eq!(player.act(&map, turn, unexpected_permission), Ok(None));
            assert_eq!(player, Player { node: HOME, facing });
            assert_eq!(
                player.act(&map, Forward, |_| true),
                Ok(Some(LinkId::Neighbor(HOME, to)))
            );
            assert_eq!(player, Player { node: to, facing });
            assert_eq!(
                player.act(&map, Back, |_| true),
                Ok(Some(LinkId::Neighbor(to, HOME)))
            );
            assert_eq!(player, Player { node: HOME, facing });
        }
    }

    #[test]
    fn a_door_needs_clearance_before_permission_and_neither_refusal_moves_the_player() {
        let door = Boundary {
            id: BoundaryId(7),
            kind: BoundaryKind::Door,
        };
        let hall = Dungeon::default()
            .edited(&[
                Edit::Paint(HOME, Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(1, 0, 0)),
                Edit::SetBoundary(HOME, East, door),
                Edit::SetStart(Some(HOME)),
            ])
            .unwrap();
        for (door_height_mm, expected, reason, blocker) in [
            (
                1799,
                None,
                "blocked by Door #7",
                Some(Blocker::Boundary(Cell::new(0, 0, 0).edge(East), door)),
            ),
            (1800, Some(Travel::Door(door.id)), "access denied", None),
        ] {
            let map = hall
                .edited(&[Edit::SetDimensions(Dimensions {
                    door_height_mm,
                    ..Dimensions::default()
                })])
                .unwrap()
                .compile();
            let mut player = Player::launch(&map, None).unwrap();
            let start = player;
            assert_eq!(
                player.act(&map, Forward, unexpected_permission),
                refused(North, "no path this way", None)
            );
            assert_eq!(player, start);
            player.act(&map, Right, unexpected_permission).unwrap();
            let east = player;
            for (control, facing) in [
                (Forward, East),
                (Control::Run, East),
                (Back, West),
                (Control::RunBack, West),
                (Control::StrafeLeft, South),
                (Control::RunLeft, South),
                (Control::StrafeRight, North),
                (Control::RunRight, North),
            ] {
                let mut player = Player { facing, ..east };
                let mut asked = None;
                let result = player.act(&map, control, |link| {
                    asked = Some(link.travel);
                    false
                });
                assert_eq!(asked, expected);
                assert_eq!(result, refused(East, reason, blocker));
                assert_eq!(player, Player { facing, ..east });
            }
            if expected.is_some() {
                assert_eq!(
                    player.act(&map, Forward, |_| true),
                    Ok(Some(LinkId::Neighbor(HOME, NodeId(2))))
                );
                assert_eq!(player.node, NodeId(2));
            }
        }
    }

    #[test]
    fn a_custom_surface_refusal_does_not_invent_an_authored_tile() {
        use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};

        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(HOME, Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(1, 0, 0)),
                Edit::Layout(LayoutEdit::AddSurface(
                    SurfaceId(1),
                    Surface {
                        min: [3, 1],
                        max: [5, 3],
                        level: Elevation::from_level(7),
                    },
                )),
            ])
            .unwrap()
            .compile();
        assert_eq!(
            map.traversal(LinkId::Neighbor(HOME, NodeId(2))),
            Some(&Traversal::Blocked(Obstruction::Surface(
                SurfaceRef::Custom(SurfaceId(1))
            )))
        );
        let mut player = Player::launch(&map, Some(HOME)).unwrap();
        player.turn(1);
        let start = player;
        assert_eq!(
            player.act(&map, Forward, unexpected_permission),
            refused(East, "no clearance", None)
        );
        assert_eq!(player, start);
    }

    #[test]
    fn a_step_never_takes_a_portal_even_one_that_points_the_same_way() {
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(HOME, Cell::new(0, i32::MAX, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, i32::MIN, 4)),
                Edit::AddTransition(Transition {
                    id: TransitionId(1),
                    from: HOME,
                    to: NodeId(2),
                    kind: TransitionKind::Portal,
                }),
                Edit::SetStart(Some(HOME)),
            ])
            .unwrap()
            .compile();
        let mut player = Player::launch(&map, None).unwrap();
        assert_eq!(
            player.act(&map, Forward, unexpected_permission),
            refused(North, "no path this way", None)
        );
        assert_eq!(player.node, HOME);
    }

    #[test]
    fn stacked_routes_take_the_only_clear_neighbor_not_an_earlier_blocked_one() {
        for (lower, upper) in [(NodeId(2), NodeId(3)), (NodeId(3), NodeId(2))] {
            let hall = Dungeon::default()
                .edited(&[
                    Edit::Paint(HOME, Cell::new(0, 0, 0)),
                    Edit::Paint(lower, Cell::new(0, -1, 0)),
                    Edit::Paint(upper, Cell::new(0, -1, 1)),
                    Edit::AddTransition(Transition {
                        id: TransitionId(1),
                        from: HOME,
                        to: upper,
                        kind: TransitionKind::Portal,
                    }),
                    Edit::SetStart(Some(HOME)),
                ])
                .unwrap();
            let map = hall.compile();
            let blocked = LinkId::Neighbor(HOME, lower);
            let clear = LinkId::Neighbor(HOME, upper);
            assert!(matches!(
                map.traversal(blocked),
                Some(Traversal::Blocked(_))
            ));
            assert_eq!(map.traversal(clear), Some(&Traversal::Walk));
            assert_eq!(Player::launch(&map, Some(lower)), Err("No room to stand"));
            assert_eq!(
                Player::launch(&map, Some(NodeId(4))),
                Err("Tile Space not found")
            );
            let start = Player::launch(&map, None).unwrap();
            for (control, facing) in [
                (Forward, North),
                (Control::Run, North),
                (Back, South),
                (Control::RunBack, South),
                (Control::StrafeLeft, East),
                (Control::RunLeft, East),
                (Control::StrafeRight, West),
                (Control::RunRight, West),
            ] {
                let start = Player { facing, ..start };
                for allowed in [false, true] {
                    let mut player = start;
                    let mut asked = None;
                    let result = player.act(&map, control, |link| {
                        asked = Some((link.from, link.to, link.travel));
                        allowed
                    });
                    assert_eq!(asked, Some((HOME, upper, Travel::Walk)));
                    if allowed {
                        assert_eq!(result, Ok(Some(clear)));
                        assert_eq!(
                            player,
                            Player {
                                node: upper,
                                ..start
                            }
                        );
                    } else {
                        assert_eq!(result, refused(North, "access denied", None));
                        assert_eq!(player, start);
                    }
                }
            }

            let moved = hall
                .edited(&[Edit::Move(upper, Cell::new(0, -1, 4))])
                .unwrap();
            let map = moved.compile();
            assert!(matches!(
                map.traversal(blocked),
                Some(Traversal::Blocked(_))
            ));
            assert_eq!(map.traversal(clear), Some(&Traversal::Walk));
            let mut player = Player::launch(&map, None).unwrap();
            assert_eq!(player.act(&map, Forward, |_| true), Ok(Some(clear)));

            // The old exact reduced-admission witness remains: only the lower blocked
            // neighbor is now admitted, so its actual upper-floor obstruction is reported.
            let one_route = moved.compile_with_ordinary_step_mm(250);
            assert!(!one_route.links().contains_key(&clear));
            check_contact(
                &one_route,
                Forward,
                "no clearance",
                Some(Blocker::Floor(upper)),
            );
        }
    }

    #[test]
    fn two_clear_stacked_routes_stay_ambiguous_without_a_priority_policy() {
        let dimensions = Dimensions {
            body_height_mm: 500,
            eye_mm: 400,
            ..Dimensions::default()
        };
        // Both floor paths have room for this supported shorter body; verify the
        // compiled physical verdicts independently of the Preview picker.
        let hall = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(dimensions),
                Edit::Paint(HOME, Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(100), Cell::new(0, -1, -4)),
                Edit::Paint(NodeId(2), Cell::new(0, -1, 4)),
                Edit::Paint(NodeId(50), Cell::new(1, 0, 0)),
                Edit::AddTransition(Transition {
                    id: TransitionId(1),
                    from: HOME,
                    to: NodeId(2),
                    kind: TransitionKind::Portal,
                }),
            ])
            .unwrap();
        let map = hall.compile();
        for target in [NodeId(100), NodeId(2)] {
            assert_eq!(
                map.traversal(LinkId::Neighbor(HOME, target)),
                Some(&Traversal::Walk)
            );
        }
        check_ambiguous(
            &map,
            &[NodeId(2), NodeId(100)],
            Forward,
            North,
            &[
                "Tile Space #2 at Elevation 0.40: physically clear",
                "Tile Space #100 at Elevation -0.40: physically clear",
            ],
        );

        // In ID order the upper route is clear, the lowest one becomes blocked,
        // and the third is clear. Looking only at the first two would invent a winner.
        let map = hall
            .edited(&[Edit::Paint(NodeId(101), Cell::new(0, -1, -3))])
            .unwrap()
            .compile();
        assert!(matches!(
            map.traversal(LinkId::Neighbor(HOME, NodeId(100))),
            Some(Traversal::Blocked(_))
        ));
        for target in [NodeId(2), NodeId(101)] {
            assert_eq!(
                map.traversal(LinkId::Neighbor(HOME, target)),
                Some(&Traversal::Walk)
            );
        }
        for (control, facing) in [
            (Forward, North),
            (Control::Run, North),
            (Back, South),
            (Control::RunBack, South),
            (Control::StrafeLeft, East),
            (Control::RunLeft, East),
            (Control::StrafeRight, West),
            (Control::RunRight, West),
        ] {
            check_ambiguous(
                &map,
                &[NodeId(2), NodeId(100), NodeId(101)],
                control,
                facing,
                &[
                    "Tile Space #2 at Elevation 0.40: physically clear",
                    "Tile Space #100 at Elevation -0.40: blocked by Tile Space #101",
                    "Tile Space #101 at Elevation -0.30: physically clear",
                ],
            );
        }
    }

    #[test]
    fn the_third_neighbor_can_be_the_only_clear_door() {
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(HOME, Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, -1, 0)),
                Edit::Paint(NodeId(3), Cell::new(0, -1, 1)),
                Edit::Paint(NodeId(4), Cell::new(0, -1, 2)),
                Edit::SetBoundary(
                    HOME,
                    North,
                    Boundary {
                        kind: BoundaryKind::Door,
                        ..WALL
                    },
                ),
            ])
            .unwrap()
            .compile();
        for target in [NodeId(2), NodeId(3)] {
            assert!(matches!(
                map.traversal(LinkId::Neighbor(HOME, target)),
                Some(Traversal::Blocked(_))
            ));
        }
        let clear = LinkId::Neighbor(HOME, NodeId(4));
        assert_eq!(map.traversal(clear), Some(&Traversal::Walk));
        let start = Player::launch(&map, Some(HOME)).unwrap();
        for allowed in [false, true] {
            let mut player = start;
            let mut asked = None;
            let result = player.act(&map, Forward, |link| {
                asked = Some(*link);
                allowed
            });
            assert_eq!(
                asked,
                Some(Link {
                    from: HOME,
                    to: NodeId(4),
                    travel: Travel::Door(WALL.id),
                })
            );
            if allowed {
                assert_eq!(result, Ok(Some(clear)));
                assert_eq!(
                    player,
                    Player {
                        node: NodeId(4),
                        ..start
                    }
                );
            } else {
                assert_eq!(result, refused(North, "access denied", None));
                assert_eq!(player, start);
            }
        }
    }

    #[test]
    fn candidate_details_use_display_elevation_and_typed_contact() {
        let edge = Cell::new(0, 0, 0).edge(North);
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(HOME, Cell::new(0, 0, 0)),
                Edit::SetBoundary(HOME, North, WALL),
            ])
            .unwrap()
            .compile();
        let candidate = RouteCandidate {
            destination: NodeId(20),
            elevation: Elevation::from_tenths(-35).unwrap(),
            physical: None,
        };
        let describe = |physical| {
            RouteCandidate {
                physical,
                ..candidate
            }
            .description(&map)
        };
        for (physical, expected) in [
            (None, "physical status unknown"),
            (Some(Traversal::Portal), "physical status unknown"),
            (Some(Traversal::Walk), "physically clear"),
            (
                Some(Traversal::Blocked(Obstruction::AuthoredBoundary(
                    edge, WALL.id,
                ))),
                "blocked by Wall #1",
            ),
            (
                Some(Traversal::Blocked(Obstruction::AuthoredBoundary(
                    edge,
                    BoundaryId(999),
                ))),
                "blocked by boundary #999",
            ),
            (
                Some(Traversal::Blocked(Obstruction::Surface(SurfaceRef::Floor(
                    NodeId(4),
                )))),
                "blocked by Tile Space #4",
            ),
        ] {
            assert_eq!(
                describe(physical),
                format!("Tile Space #20 at Elevation -0.35: {expected}")
            );
        }
    }

    #[test]
    fn multiple_blocked_neighbors_never_guess_a_blocker_or_ask_permission() {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    door_height_mm: 100,
                    ..Dimensions::default()
                }),
                Edit::Paint(HOME, Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, -1, 1)),
                Edit::Paint(NodeId(3), Cell::new(0, -1, 2)),
                Edit::SetBoundary(
                    HOME,
                    North,
                    Boundary {
                        kind: BoundaryKind::Door,
                        ..WALL
                    },
                ),
            ])
            .unwrap()
            .compile();
        for target in [NodeId(2), NodeId(3)] {
            assert!(matches!(
                map.traversal(LinkId::Neighbor(HOME, target)),
                Some(Traversal::Blocked(_))
            ));
        }
        check_ambiguous(
            &map,
            &[NodeId(2), NodeId(3)],
            Forward,
            North,
            &[
                "Tile Space #2 at Elevation 0.10: blocked by Door #1",
                "Tile Space #3 at Elevation 0.20: blocked by Door #1",
            ],
        );
    }
}
