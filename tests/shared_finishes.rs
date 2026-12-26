use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError,
    Finish::{Ramp, Step},
    NodeId,
};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId::Neighbor, Obstruction, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};

const CENTER: NodeId = NodeId(12);
const ARMS: [NodeId; 4] = [NodeId(44), NodeId(3), NodeId(29), NodeId(1)];

fn at(cell: Cell, ticks: i32) -> Cell {
    Cell {
        level: Elevation::from_tenths(ticks).unwrap(),
        ..cell
    }
}

fn cross(heights: [i32; 4]) -> Dungeon {
    let center = Cell::new(-4, 7, 0);
    let mut edits = vec![Edit::Paint(CENTER, center)];
    for ((arm, side), ticks) in ARMS.into_iter().zip(Side::ALL).zip(heights) {
        edits.push(Edit::Paint(arm, at(center.neighbor(side).unwrap(), ticks)));
    }
    Dungeon::default().edited(&edits).unwrap()
}

#[test]
fn four_way_ramps_partition_the_floor_and_meet_at_shared_heights() {
    // From NW clockwise, the min/max pairs at the corners are (0,30),
    // (-10,30), (-10,60), (0,60). Each neighboring face shares its two ends.
    let base = cross([30, -10, 60, 20]);
    let painted = base.edited(&[Edit::PaintFinish(CENTER, Ramp)]).unwrap();
    let map = painted.compile();
    assert_eq!(map.links(), base.compile().links());
    assert_eq!(map.ramps().len(), 4);
    let center = [-7., 0., 15.];
    let corners = [
        [-8., 0.375, 14.],
        [-6., 0.25, 14.],
        [-6., 0.625, 16.],
        [-8., 0.75, 16.],
    ];
    let midpoints = [
        [-7., 0.375, 14.],
        [-6., -0.125, 15.],
        [-7., 0.75, 16.],
        [-8., 0.25, 15.],
    ];
    let triangles: Vec<_> = map
        .floor_facets()
        .iter()
        .filter(|f| f.floor == CENTER)
        .map(|f| f.points)
        .collect();
    assert_eq!(triangles.len(), 8);
    assert_eq!(map.standing_center(CENTER), Some([-7., 0.1875, 15.]));
    let east = map.walk_route(Neighbor(CENTER, ARMS[1])).unwrap();
    assert_eq!(
        east.points(),
        &[
            [-7., 0.1875, 15.],
            [-6.75, 0.1875, 15.],
            [-5., -0.03125, 15.]
        ]
    );
    let mut player = map.try_preview_at(CENTER).unwrap();
    for (i, arm) in ARMS.into_iter().enumerate() {
        for corner in [corners[i], corners[(i + 1) % 4]] {
            assert!(triangles.contains(&[center, midpoints[i], corner]));
            if map.floor_facets().iter().any(|f| f.floor == arm) {
                assert!(map
                    .floor_facets()
                    .iter()
                    .any(|f| f.floor == arm && f.points[1..] == [midpoints[i], corner]));
            } else {
                assert_eq!(midpoints[i][1], corner[1]);
            }
        }
        let out = map.walk_route(Neighbor(CENTER, arm)).unwrap();
        let back = map.walk_route(Neighbor(arm, CENTER)).unwrap();
        assert!(out.points().iter().eq(back.points().iter().rev()));
        assert_eq!(out.points().first().copied(), map.standing_center(CENTER));
        assert_eq!(out.points().last().copied(), map.standing_center(arm));
        assert!(out
            .points()
            .windows(2)
            .all(|p| p[0][0] != p[1][0] || p[0][2] != p[1][2]));
        for edge in [Neighbor(CENTER, arm), Neighbor(arm, CENTER)] {
            assert!(player.follow(edge));
        }
        let other = painted.edited(&[Edit::PaintFinish(arm, Step)]).unwrap();
        assert_eq!(other.compile().ramps().len(), 3);
        for id in ARMS {
            assert_eq!(
                other.finish(CENTER, id),
                Some(if id == arm { Step } else { Ramp })
            );
        }
        assert_eq!(
            other.edited(&[Edit::PaintFinish(CENTER, Ramp)]).unwrap(),
            painted
        );
    }
}

#[test]
fn clipped_ramps_meet_the_junction_on_the_exact_grid() {
    for (center, arms) in [(2, 32), (32, 2)] {
        let map = cross([arms; 4])
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    cell_mm: 2001,
                    ..Dimensions::default()
                }),
                Edit::MoveFloorElevations(vec![CENTER], Elevation::from_tenths(center).unwrap()),
                Edit::PaintFinish(CENTER, Ramp),
            ])
            .unwrap()
            .compile();
        let runs = map.smooth_runs();
        assert_eq!(runs.len(), 4);
        let [north, east, south, west] = ARMS.map(|id| {
            let bounds = runs
                .iter()
                .find(|r| r.from == id || r.to == id)
                .unwrap()
                .bounds;
            let edge = if center < arms {
                bounds.min
            } else {
                bounds.max
            };
            assert_eq!(edge[1], 0.425);
            bounds
        });
        assert_eq!(
            [north.max[2], east.min[0], south.min[2], west.max[0]],
            [14.007, -6.003, 16.008, -8.004]
        );
    }
}

#[test]
fn junction_underside_allows_exact_head_contact_over_a_lower_floor() {
    let below = NodeId(75);
    let center = Cell::new(-4, 7, 0);
    let base = cross([30, -10, 60, 20])
        .edited(&[
            Edit::Paint(below, at(center, -100)),
            Edit::PaintFinish(CENTER, Ramp),
        ])
        .unwrap();
    // At 200 mm east of center the roof drops 25 mm into the 2500 mm gap.
    for body_height_mm in [2475, 2476] {
        let map = base
            .edited(&[Edit::SetDimensions(Dimensions {
                body_height_mm,
                body_width_mm: 400,
                ..Default::default()
            })])
            .unwrap()
            .compile();
        assert_eq!(
            map.obstructed_floors().get(&below).copied(),
            (body_height_mm > 2475).then_some(Obstruction::Surface(SurfaceRef::Floor(CENTER)))
        );
    }
}

#[test]
fn pair_identity_survives_height_changes_without_guessing_on_a_stack() {
    let a = NodeId(7);
    let b = NodeId(9);
    let extra = NodeId(10);
    let origin = Cell::new(0, 0, 0);
    let next = Cell::new(1, 0, 0);
    let map = Dungeon::default()
        .edited(&[Edit::Paint(a, origin), Edit::PaintFinish(a, Ramp)])
        .unwrap();
    assert!(map.finishes().next().is_none());
    let level = map
        .edited(&[Edit::Paint(b, next), Edit::PaintFinish(b, Ramp)])
        .unwrap();
    assert_eq!(level.finishes().collect::<Vec<_>>(), [(a, b, Ramp)]);
    assert!(level.compile().ramps().is_empty());
    let moved = |ticks| {
        level
            .edited(&[Edit::MoveFloorElevations(vec![a], at(origin, ticks).level)])
            .unwrap()
    };
    for ticks in [70, 71, -70, -71] {
        let map = moved(ticks);
        let graph = map.compile();
        assert_eq!(graph.links().len(), if ticks.abs() == 70 { 2 } else { 0 });
        assert_eq!(graph.ramps().len(), usize::from(ticks.abs() == 70));
        assert_eq!(Dungeon::from_records(&map.records()).unwrap(), map);
    }
    let stack = moved(30)
        .edited(&[
            Edit::Paint(extra, at(next, 25)),
            Edit::PaintFinish(a, Step),
            Edit::PaintFinish(b, Step),
        ])
        .unwrap();
    assert_eq!(stack.finishes().collect::<Vec<_>>(), [(a, b, Ramp)]);
    assert!(stack.compile().ramps().is_empty());
    let again = stack.edited(&[Edit::Erase(extra)]).unwrap();
    assert!(again.compile().ramps().contains_key(&(b, a)));
    assert!(again
        .edited(&[Edit::Erase(a)])
        .unwrap()
        .finishes()
        .next()
        .is_none());
    let relocated = again
        .edited(&[
            Edit::Paint(NodeId(11), Cell::new(3, 0, 0)),
            Edit::Move(a, Cell::new(2, 0, 3)),
        ])
        .unwrap();
    assert_eq!(relocated.finish_neighbor(a, Side::West), Some(b));
    assert_eq!(relocated.finish_neighbor(a, Side::East), Some(NodeId(11)));
    assert!(relocated.finishes().next().is_none());
    for row in [(a, b, Step), (b, a, Ramp), (b, b, Step), (b, extra, Step)] {
        let mut records = again.records();
        records.finishes.push(row);
        assert!(Dungeon::from_records(&records).is_err());
    }
    assert_eq!(
        cross([0; 4]).edited(&[Edit::SetFinish(ARMS[0], ARMS[1], Ramp)]),
        Err(EditError::InvalidFinish(ARMS[0], ARMS[1]))
    );
}

#[test]
fn painted_steps_stay_open_beside_ramps_unless_the_body_hits_the_roof() {
    let [north, east, _, west] = ARMS;
    let row = cross([90, 30, 90, 30])
        .edited(&[Edit::PaintFinish(west, Step), Edit::PaintFinish(east, Ramp)])
        .unwrap();
    let roof = SurfaceId(1);
    for (ticks, verdict) in [
        (102, Traversal::Walk),
        (
            101,
            Traversal::Blocked(Obstruction::Surface(SurfaceRef::Custom(roof))),
        ),
    ] {
        let map = row
            .edited(&[
                Edit::Layout(LayoutEdit::SetSubdivisions(20)),
                Edit::Layout(LayoutEdit::AddSurface(
                    roof,
                    Surface {
                        min: [-81, 147],
                        max: [-79, 153],
                        level: at(Cell::new(0, 0, 0), ticks).level,
                    },
                )),
            ])
            .unwrap()
            .compile();
        for edge in [Neighbor(west, CENTER), Neighbor(CENTER, west)] {
            assert_eq!(map.traversal(edge), Some(&verdict));
        }
    }
    for step_mm in [1, 268, 269] {
        let map = cross([-10, 6, 90, 90])
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    step_mm,
                    ..Default::default()
                }),
                Edit::PaintFinish(north, Step),
                Edit::PaintFinish(east, Ramp),
            ])
            .unwrap()
            .compile();
        for edge in [Neighbor(CENTER, north), Neighbor(north, CENTER)] {
            assert_eq!(map.traversal(edge), Some(&Traversal::Walk));
        }
    }
}

#[test]
fn legacy_smooth_yields_to_paint_and_boundaries_still_gate_both_directions() {
    let east = ARMS[1];
    let base = cross([71, 6, 71, 71])
        .edited(&[Edit::SetSmoothUphill(CENTER, true)])
        .unwrap();
    assert_eq!(base.compile().ramps().len(), 1);
    let stepped = base.edited(&[Edit::PaintFinish(east, Step)]).unwrap();
    assert!(stepped.compile().ramps().is_empty());
    let id = BoundaryId(4);
    for (owner, side) in [(CENTER, Side::East), (east, Side::West)] {
        let closed = stepped
            .edited(&[
                Edit::SetBoundary(
                    owner,
                    side,
                    Boundary {
                        id,
                        kind: BoundaryKind::Wall,
                    },
                ),
                Edit::PaintFinish(east, Ramp),
            ])
            .unwrap();
        assert!(closed.compile().links().is_empty());
        assert!(closed.compile().ramps().is_empty());
        let door = closed
            .edited(&[Edit::SetBoundary(
                owner,
                side,
                Boundary {
                    id,
                    kind: BoundaryKind::Door,
                },
            )])
            .unwrap();
        let clear = door.edited(&[Edit::Open(owner, side)]).unwrap();
        for (dungeon, travel) in [(door, Travel::Door(id)), (clear, Travel::Walk)] {
            let map = dungeon.compile();
            assert_eq!(map.boundaries()[0].boundary.id, id);
            assert_eq!(map.ramps().len(), 1);
            for (a, b) in [(east, CENTER), (CENTER, east)] {
                let edge = Neighbor(a, b);
                assert_eq!(map.links()[&edge].travel, travel);
                let mut p = map.try_preview_at(a).unwrap();
                assert_eq!(p.try_follow(edge, |_| false), Err(FollowError::Denied));
                assert_eq!(p.current(), a);
            }
        }
    }
}

#[test]
fn explicit_steps_replace_the_legacy_multiple_rises_diagnostic() {
    use bdrpg::navigation::SmoothUphillStatus::{Inferred, MultipleRises, Off};

    let legacy = cross([71, 30, 71, 30])
        .edited(&[Edit::SetSmoothUphill(CENTER, true)])
        .unwrap();
    let status = |map: &Dungeon| map.compile().smooth_uphill_status(CENTER);
    assert_eq!(status(&legacy), Some(MultipleRises));
    let paint = |finish| [ARMS[1], ARMS[3]].map(|to| Edit::SetFinish(CENTER, to, finish));
    let ramps = legacy.edited(&paint(Ramp)).unwrap();
    assert_eq!(status(&ramps), Some(Inferred));
    let steps = ramps.edited(&paint(Step)).unwrap();
    let reopened = Dungeon::from_records(&steps.records()).unwrap();
    assert!(reopened.smooth_uphill(CENTER));
    assert_eq!(status(&reopened), Some(Off));
    assert_eq!(
        status(&legacy.edited(&paint(Step)[..1]).unwrap()),
        Some(MultipleRises)
    );
}
