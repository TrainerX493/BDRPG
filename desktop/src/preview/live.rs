use bdrpg::dungeon::{Boundary, BoundaryKind, NodeId};
use bdrpg::layout::SurfaceRef;
use bdrpg::navigation::{CompiledMap, FollowError, Link, LinkId, Obstruction};
use bdrpg::spatial::{Edge, Side};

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

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Refusal {
    pub(super) reason: String,
    // Where a blocked step was headed. None when no step was tried.
    pub(super) toward: Option<Side>,
    pub(super) blocker: Option<Blocker>,
}

impl Refusal {
    fn step(direction: Side, reason: &str) -> Self {
        Self {
            reason: format!("{direction:?}: {reason}"),
            toward: Some(direction),
            blocker: None,
        }
    }

    fn exterior(direction: Side) -> Self {
        Self::step(direction, "exterior wall")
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
    if map.generated_walls().contains_key(&edge) {
        return Some(Refusal::exterior(side));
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
            FollowError::Blocked(Obstruction::GeneratedWall(_)) => Refusal::exterior(direction),
            FollowError::Blocked(Obstruction::Surface(surface)) => {
                Refusal::surface(direction, surface)
            }
            _ => refuse("no path this way"),
        })?;
        self.node = preview.current();
        Ok(Some(id))
    }

    // Choose by direction alone; portals have none. A blocked route never redirects a step to another floor.
    fn route(self, map: &CompiledMap, direction: Side) -> Result<LinkId, Refusal> {
        let from = map.floors()[&self.node];
        let neighbor = |to| LinkId::Neighbor(self.node, NodeId(to));
        let neighbors = map.links().range(neighbor(0)..=neighbor(u64::MAX));
        let mut choices = neighbors.filter_map(|(&id, link)| {
            let to = map.floors()[&link.to];
            let straight = match direction {
                Side::North => to.x == from.x && to.z < from.z,
                Side::East => to.z == from.z && to.x > from.x,
                Side::South => to.x == from.x && to.z > from.z,
                Side::West => to.z == from.z && to.x < from.x,
            };
            straight.then_some(id)
        });
        let id = choices.next().ok_or_else(|| {
            explain_missing_route(map, self.node, direction)
                .unwrap_or_else(|| Refusal::step(direction, "no path this way"))
        })?;
        if choices.next().is_some() {
            return Err(Refusal::step(direction, "multiple routes this way"));
        }
        Ok(id)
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
                (&room, "exterior wall", None),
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
    fn ordinary_rise_refusal_outranks_a_generated_wall_and_accepts_equality() {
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
                Edit::Paint(HOME, Cell::new(0, 0, 4)),
                Edit::Paint(NodeId(2), Cell::new(0, -1, 4)),
                Edit::Paint(NodeId(3), Cell::new(0, 0, 0)),
            ])
            .unwrap();
        for (edit, reason, blocker) in [
            (Edit::SetExteriorWalls(true), "exterior wall", None),
            (
                Edit::SetBoundary(NodeId(3), North, WALL),
                "blocked by Wall #1",
                Some(Blocker::Boundary(Cell::new(0, 0, 0).edge(North), WALL)),
            ),
        ] {
            let map = hall
                .edited(&[edit, Edit::SetBoundary(HOME, North, door)])
                .unwrap()
                .compile_with_ordinary_step_mm(250);
            assert_eq!(
                map.links()[&LinkId::Neighbor(HOME, NodeId(2))].travel,
                Travel::Door(door.id)
            );
            check_contact(&map, Forward, reason, blocker);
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
        use bdrpg::navigation::Traversal;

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
    fn stacked_routes_are_ambiguous_even_if_only_the_upper_one_is_clear() {
        let hall = Dungeon::default()
            .edited(&[
                Edit::Paint(HOME, Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, -1, 0)),
                Edit::Paint(NodeId(3), Cell::new(0, -1, 1)),
                Edit::SetStart(Some(HOME)),
            ])
            .unwrap();
        let map = hall.compile();
        assert_eq!(
            Player::launch(&map, Some(NodeId(2))),
            Err("No room to stand")
        );
        assert_eq!(
            Player::launch(&map, Some(NodeId(4))),
            Err("Tile Space not found")
        );
        let mut player = Player::launch(&map, None).unwrap();
        let start = player;
        assert_eq!(
            player.act(&map, Forward, unexpected_permission),
            refused(North, "multiple routes this way", None)
        );
        assert_eq!(player, start);

        let moved = hall
            .edited(&[Edit::Move(NodeId(3), Cell::new(0, -1, 4))])
            .unwrap();
        // The 0.4-high alternative is now admitted by the ordinary default,
        // even though the lower route is still physically blocked.
        check_contact(&moved.compile(), Forward, "multiple routes this way", None);
        let one_route = moved.compile_with_ordinary_step_mm(250);
        check_contact(
            &one_route,
            Forward,
            "no clearance",
            Some(Blocker::Floor(NodeId(3))),
        );
    }
}
