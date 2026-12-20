use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{Block, FollowError, Link, LinkId, Obstruction, Travel, Traversal};
use bdrpg::spatial::{Cell, Side};

#[test]
fn portal_landing_is_retained_when_the_next_walk_hits_an_authored_wall() {
    const START: NodeId = NodeId(23);
    const LANDING: NodeId = NodeId(7);
    const EXIT: NodeId = NodeId(61);
    const PORTAL: TransitionId = TransitionId(19);
    const WALL: BoundaryId = BoundaryId(43);

    let exit_cell = Cell::new(4, -2, 4);
    let wall = Boundary {
        id: WALL,
        kind: BoundaryKind::Wall,
    };
    let wall_edge = exit_cell.edge(Side::East);
    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_000,
                elevation_mm: 250,
                body_width_mm: 1_600,
                body_height_mm: 1_800,
                wall_thickness_mm: 800,
                wall_height_mm: 3_000,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Paint(START, Cell::new(-2, 1, 0)),
            Edit::Paint(LANDING, Cell::new(3, -2, 4)),
            Edit::Paint(EXIT, exit_cell),
            Edit::SetBoundary(EXIT, Side::East, wall),
            Edit::AddTransition(Transition {
                id: PORTAL,
                from: START,
                to: LANDING,
                kind: TransitionKind::Portal,
            }),
            Edit::SetStart(Some(START)),
        ])
        .expect("valid Portal wing with an authored Wall beyond the shared edge")
        .compile();

    let portal = LinkId::Transition(PORTAL);
    let walk = LinkId::Neighbor(LANDING, EXIT);
    assert_eq!(
        map.links().get(&portal),
        Some(&Link {
            from: START,
            to: LANDING,
            travel: Travel::Transition(TransitionKind::Portal),
        })
    );
    assert_eq!(
        map.links().get(&walk),
        Some(&Link {
            from: LANDING,
            to: EXIT,
            travel: Travel::Walk,
        }),
        "the Wall is not on the shared edge, so this is not a missing link"
    );

    // The Wall is centered at x=10 m. Its inner face is x=9.6 m.
    // The 0.8 m half-body reaches x=7.8 m at LANDING and x=9.8 m at EXIT.
    let [boundary] = map.boundaries() else {
        panic!("expected exactly one authored boundary");
    };
    assert_eq!((boundary.edge, boundary.boundary), (wall_edge, wall));
    assert_eq!(
        boundary.blocks.as_slice(),
        &[Block {
            min: [9.6, 1.0, -4.0],
            max: [10.4, 4.0, -2.0],
        }]
    );
    let obstruction = Obstruction::AuthoredBoundary(wall_edge, WALL);
    assert_eq!(map.obstructed_floors().get(&LANDING), None);
    assert_eq!(map.obstructed_floors().get(&EXIT), Some(&obstruction));
    assert_eq!(map.traversal(portal), Some(&Traversal::Portal));
    assert_eq!(map.traversal(walk), Some(&Traversal::Blocked(obstruction)));

    let mut preview = map.try_preview().expect("clear authored Start");
    assert_eq!(preview.current(), START);
    assert!(preview.follow(portal), "Portal should commit its landing");
    let arrived = preview.current();
    assert_eq!(arrived, LANDING);
    assert_eq!(map.standing_center(arrived), Some([7.0, 1.0, -3.0]));

    assert_eq!(
        preview.try_follow(walk, |_| true),
        Err(FollowError::Blocked(obstruction))
    );
    assert_eq!(
        preview.current(),
        arrived,
        "the same Preview stays at the committed Portal landing"
    );
}
