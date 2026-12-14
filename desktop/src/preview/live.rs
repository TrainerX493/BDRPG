use bdrpg::dungeon::{BoundaryKind, NodeId, TransitionId};
use bdrpg::navigation::{CompiledMap, FollowError, Link, LinkId, Obstruction};
use bdrpg::spatial::{Cell, Edge, Side};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Control {
    Forward,
    Back,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Player {
    pub(crate) node: NodeId,
    pub(crate) facing: Side,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Refusal {
    pub(super) reason: &'static str,
    pub(super) wall: Option<Side>,
}

fn authored_wall(map: &CompiledMap, edge: Edge) -> bool {
    let plan = map.boundaries();
    plan.binary_search_by_key(&edge, |p| p.edge)
        .is_ok_and(|i| plan[i].boundary.kind == BoundaryKind::Wall)
}

// A wall on either face removes the link before the runtime can report a collision.
fn wall_on_face(map: &CompiledMap, from: Cell, side: Side) -> bool {
    let edge = from.edge(side);
    if map.generated_walls().contains_key(&edge) || authored_wall(map, edge) {
        return true;
    }
    let Some(mut across) = from.neighbor(side) else {
        return false;
    };
    let dims = map.dimensions();
    let reach = dims.step_mm / dims.elevation_mm;
    let mut walls = map.boundaries().iter().filter(|p| {
        p.boundary.kind == BoundaryKind::Wall
            && p.edge.endpoints() == edge.endpoints()
            && u32::from(p.edge.level().0.abs_diff(from.level.0)) <= reach
    });
    let Some(wall) = walls.next() else {
        return false;
    };
    across.level = wall.edge.level();
    walls.next().is_none() && map.floors().values().any(|&floor| floor == across)
}

impl Player {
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
            reason: "Restart Preview",
            wall: None,
        })?;
        let direction = match control {
            Control::Forward => self.facing,
            Control::Back => self.facing.opposite(),
            Control::Left | Control::Right => {
                let right = match self.facing {
                    Side::North => Side::East,
                    Side::East => Side::South,
                    Side::South => Side::West,
                    Side::West => Side::North,
                };
                self.facing = if control == Control::Right {
                    right
                } else {
                    right.opposite()
                };
                return Ok(None);
            }
        };
        let id = self.route(map, direction)?;
        preview.try_follow(id, permit).map_err(|err| {
            let (reason, contact) = match err {
                FollowError::Denied => ("Access denied", false),
                FollowError::Blocked(Obstruction::AuthoredBoundary(edge, _)) => {
                    ("Wall or door blocks the way", authored_wall(map, edge))
                }
                FollowError::Blocked(Obstruction::GeneratedWall(_)) => ("Exterior wall", true),
                FollowError::Blocked(Obstruction::Surface(_)) => ("No clearance", false),
                FollowError::Blocked(Obstruction::StairTread(_)) => {
                    ("Stair tread in the way", false)
                }
                _ => ("No path this way", false),
            };
            Refusal {
                reason,
                wall: contact.then_some(direction),
            }
        })?;
        self.node = preview.current();
        Ok(Some(id))
    }

    // Choose by direction alone. A blocked route never redirects a step to another floor.
    fn route(self, map: &CompiledMap, direction: Side) -> Result<LinkId, Refusal> {
        let from = map.floors()[&self.node];
        let neighbor = |to| LinkId::Neighbor(self.node, NodeId(to));
        let neighbors = map.links().range(neighbor(0)..=neighbor(u64::MAX));
        let transitions = map.links().range(LinkId::Transition(TransitionId(0))..);
        let mut choices = neighbors.chain(transitions).filter_map(|(&id, link)| {
            if link.from != self.node {
                return None;
            }
            if let LinkId::Transition(stair) = id {
                map.stair_flight(stair)?;
            }
            let to = map.floors()[&link.to];
            let straight = match direction {
                Side::North => to.x == from.x && to.z < from.z,
                Side::East => to.z == from.z && to.x > from.x,
                Side::South => to.x == from.x && to.z > from.z,
                Side::West => to.z == from.z && to.x < from.x,
            };
            straight.then_some(id)
        });
        let id = choices.next().ok_or_else(|| Refusal {
            reason: "No path this way",
            wall: wall_on_face(map, from, direction).then_some(direction),
        })?;
        if choices.next().is_some() {
            return Err(Refusal {
                reason: "Multiple routes this way",
                wall: None,
            });
        }
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdrpg::dungeon::{Boundary, BoundaryId, Dungeon, Edit, Transition, TransitionKind};
    use bdrpg::metrics::Dimensions;
    use bdrpg::navigation::Travel;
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

    fn refused(reason: &'static str, wall: Option<Side>) -> Result<Option<LinkId>, Refusal> {
        Err(Refusal { reason, wall })
    }

    fn check_contact(
        map: &CompiledMap,
        control: Control,
        reason: &'static str,
        wall: Option<Side>,
    ) {
        let mut player = Player::launch(map, Some(HOME)).unwrap();
        let start = player;
        assert_eq!(
            player.act(map, control, unexpected_permission),
            refused(reason, wall)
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
            for (dungeon, wall) in [(&room, Some(side)), (&painted, Some(side)), (&open, None)] {
                check_contact(&dungeon.compile(), control, "No path this way", wall);
            }
        }
    }

    #[test]
    fn an_opposite_wall_needs_a_floor_across_the_step() {
        for (z, level, side, wall) in [
            (1, 1, North, Some(South)),
            (1, -1, North, Some(South)),
            (1, 2, North, None),
            (0, -1, South, None),
        ] {
            let map = Dungeon::default()
                .edited(&[
                    Edit::Paint(HOME, Cell::new(0, 0, 0)),
                    Edit::Paint(NodeId(2), Cell::new(0, z, level)),
                    Edit::SetBoundary(NodeId(2), side, WALL),
                ])
                .unwrap()
                .compile();
            check_contact(&map, Back, "No path this way", wall);
        }
    }

    #[test]
    fn a_lower_wall_can_obstruct_an_existing_link() {
        let hall = Dungeon::default()
            .edited(&[
                Edit::Paint(HOME, Cell::new(0, 0, 4)),
                Edit::Paint(NodeId(2), Cell::new(0, -1, 4)),
                Edit::Paint(NodeId(3), Cell::new(0, 0, 0)),
            ])
            .unwrap();
        for (edit, reason) in [
            (Edit::SetExteriorWalls(true), "Exterior wall"),
            (
                Edit::SetBoundary(NodeId(3), North, WALL),
                "Wall or door blocks the way",
            ),
        ] {
            check_contact(
                &hall.edited(&[edit]).unwrap().compile(),
                Forward,
                reason,
                Some(North),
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
        for (door_height_mm, expected, reason) in [
            (1799, None, "Wall or door blocks the way"),
            (1800, Some(Travel::Door(door.id)), "Access denied"),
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
                refused("No path this way", None)
            );
            assert_eq!(player, start);
            player.act(&map, Right, unexpected_permission).unwrap();
            let east = player;
            let mut asked = None;
            let result = player.act(&map, Forward, |link| {
                asked = Some(link.travel);
                false
            });
            assert_eq!(asked, expected);
            assert_eq!(result, refused(reason, None));
            assert_eq!(player, east);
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
    fn only_a_directed_physical_flight_crosses_the_gap_even_at_extreme_coordinates() {
        let upper = NodeId(2);
        let link = |id, kind| {
            Edit::AddTransition(Transition {
                id: TransitionId(id),
                from: HOME,
                to: upper,
                kind,
            })
        };
        let base = Dungeon::default()
            .edited(&[
                Edit::Paint(HOME, Cell::new(0, i32::MAX, 0)),
                Edit::Paint(upper, Cell::new(0, i32::MIN, 4)),
                link(1, TransitionKind::Portal),
                link(2, TransitionKind::Stair),
                Edit::SetStart(Some(HOME)),
            ])
            .unwrap();
        let gap = base.compile();
        let mut player = Player::launch(&gap, None).unwrap();
        assert_eq!(
            player.act(&gap, Forward, unexpected_permission),
            refused("No path this way", None)
        );
        assert_eq!(player.node, HOME);

        let stair = TransitionId(2);
        let map = base
            .edited(&[Edit::SetStairRun(stair, true)])
            .unwrap()
            .compile();
        let mut player = Player::launch(&map, None).unwrap();
        assert_eq!(
            player.act(&map, Forward, |_| true),
            Ok(Some(LinkId::Transition(stair)))
        );
        assert_eq!(
            player.act(&map, Back, unexpected_permission),
            refused("No path this way", None)
        );
        assert_eq!(
            player,
            Player {
                node: upper,
                facing: North
            }
        );
    }

    #[test]
    fn stacked_routes_are_ambiguous_even_if_only_the_upper_one_is_clear() {
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(HOME, Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, -1, 0)),
                Edit::Paint(NodeId(3), Cell::new(0, -1, 1)),
                Edit::SetStart(Some(HOME)),
            ])
            .unwrap()
            .compile();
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
            refused("Multiple routes this way", None)
        );
        assert_eq!(player, start);
    }
}
