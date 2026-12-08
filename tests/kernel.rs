#[path = "../fixtures/cardinal.rs"]
mod cardinal;
#[path = "../fixtures/door_and_shortcut.rs"]
mod door_and_shortcut;

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, History, NodeId, Transition,
    TransitionId, TransitionKind,
};
use bdrpg::navigation::{LinkId, Travel};
use bdrpg::spatial::{Cell, Elevation, Heading, Side};
use std::collections::BTreeSet;

fn step(from: u64, to: u64) -> LinkId {
    LinkId::Neighbor(NodeId(from), NodeId(to))
}

fn boundary(id: u64, kind: BoundaryKind) -> Boundary {
    Boundary {
        id: BoundaryId(id),
        kind,
    }
}

#[test]
fn headings_cover_full_domain_and_preserve_workshop_orientations() {
    for raw in 0..=u8::MAX {
        assert_eq!(Heading::from_index(raw).is_some(), raw < 32);
        assert_eq!(Heading::from_workshop(raw).is_some(), raw < 16);
    }
    for ticks in (-128..128).chain([i32::MIN, i32::MAX]) {
        let h = Heading::normalized(ticks);
        assert_eq!(h.index(), ticks.rem_euclid(32) as u8);
        assert_eq!(h.opposite().opposite(), h);
        assert_eq!(h.opposite().index(), (h.index() + 16) % 32);
    }
    for diagonal in [false, true] {
        let indices: Vec<_> = (0..32)
            .filter(|&i| Heading::normalized(i).on_brush(diagonal))
            .collect();
        assert_eq!(
            indices,
            if diagonal {
                [4, 12, 20, 28]
            } else {
                [0, 8, 16, 24]
            }
        );
    }
    for old in 0..16 {
        let h = Heading::from_workshop(old).unwrap();
        let x = bdrpg::vector(old.into(), 0);
        let z = bdrpg::vector(old.into(), 1);
        let angle = f64::from(x).atan2(-f64::from(z));
        assert_eq!(
            h,
            Heading::normalized((angle * 16.0 / std::f64::consts::PI).round() as i32)
        );
    }
}

#[test]
fn exact_elevation_and_canonical_edges_including_numeric_limits() {
    for e in i16::MIN..=i16::MAX {
        assert_eq!(Elevation(e).meters() * 4.0, f64::from(e));
    }
    for x in [i32::MIN, -1, 0, i32::MAX] {
        for z in [i32::MIN, -1, 0, i32::MAX] {
            let cell = Cell::new(x, z, -3);
            for side in Side::ALL {
                if let Some(other) = cell.neighbor(side) {
                    assert_eq!(other.neighbor(side.opposite()), Some(cell));
                    assert_eq!(cell.edge(side), other.edge(side.opposite()));
                }
                assert_eq!(side.heading().opposite(), side.opposite().heading());
            }
        }
    }
    assert_eq!(Cell::new(2, -2, -3).center_meters(), [5.0, -0.75, -3.0]);
    assert!(Cell::new(i32::MAX, 0, 0).neighbor(Side::East).is_none());
}

#[test]
fn walk_both_fixtures_and_keep_authored_state_isolated() {
    let map = cardinal::map();
    let before = map.clone();
    let revision = map.compile();
    assert_eq!(revision.links().len(), 6);
    let mut player = revision.preview().unwrap();
    assert!(!player.follow(step(20, 30)));
    for (a, b) in [(10, 20), (20, 30), (30, 40), (40, 30)] {
        assert!(player.follow(step(a, b)));
    }
    assert_eq!(player.current(), NodeId(30));
    assert_eq!(map, before);
    assert_eq!(revision.preview().unwrap().current(), NodeId(10));

    let archive = door_and_shortcut::map().compile();
    let mut visitor = archive.preview().unwrap();
    let exit = LinkId::Transition(TransitionId(1));
    assert!(!visitor.follow(exit));
    for (a, b) in [(1, 2), (2, 4), (4, 5)] {
        assert!(visitor.follow(step(a, b)));
    }
    assert!(visitor.follow(exit));
    assert_eq!(visitor.current(), NodeId(1));
    assert!(!visitor.follow(step(1, 5)));
}

#[test]
fn same_boundary_edit_reaches_plan_solid_geometry_navigation_and_preview() {
    let mut history = History::new(door_and_shortcut::map());
    let door = history.map().compile();
    let entry = &door.boundaries()[0];
    assert_eq!(entry.edge.endpoints(), [[1, 1], [1, 2]]);
    assert_eq!(entry.blocks.len(), 3);
    assert!(entry
        .blocks
        .iter()
        .all(|b| !(b.min[1] < 1.6 && b.min[2] < 3.0 && 3.0 < b.max[2])));
    assert_eq!(
        door.links()[&step(1, 2)].travel,
        Travel::Door(BoundaryId(1))
    );
    let mut prior_visitor = door.preview().unwrap();
    history
        .commit(&[Edit::SetBoundary(
            NodeId(2),
            Side::West,
            boundary(1, BoundaryKind::Wall),
        )])
        .unwrap();
    let wall = history.map().compile();
    assert_eq!(wall.boundaries().len(), 1);
    assert_eq!(wall.boundaries()[0].edge, entry.edge);
    assert_eq!(wall.boundaries()[0].blocks.len(), 1);
    assert_eq!(wall.boundaries()[0].blocks[0].max, [2.1, 3.0, 4.0]);
    assert!(!wall.links().contains_key(&step(2, 1)));
    assert!(!wall.preview().unwrap().follow(step(1, 2)));
    assert!(prior_visitor.follow(step(1, 2)));

    history
        .commit(&[Edit::Open(NodeId(1), Side::East)])
        .unwrap();
    let open = history.map().compile();
    assert_eq!(open.boundaries().len(), 1);
    assert_eq!(open.boundaries()[0].edge, entry.edge);
    assert_eq!(open.boundaries()[0].boundary.kind, BoundaryKind::Opening);
    assert!(open.boundaries()[0].blocks.is_empty());
    assert_eq!(open.links()[&step(1, 2)].travel, Travel::Walk);
    assert!(open.preview().unwrap().follow(step(1, 2)));
    assert!(history.undo());
    assert_eq!(history.map().compile(), wall);
    assert!(history.undo());
    assert_eq!(history.map().compile(), door);
    assert!(history.redo());
    assert_eq!(history.map().compile(), wall);
}

#[test]
fn invalid_batches_preserve_map_and_redo_branch() {
    let mut history = History::new(door_and_shortcut::map());
    history.commit(&[Edit::Erase(NodeId(5))]).unwrap();
    let erased = history.map().clone();
    assert!(history.undo());
    let original = history.map().clone();
    let shortcut = original.transitions()[&TransitionId(1)];
    let cases = [
        (
            Edit::Paint(NodeId(1), Cell::new(99, 99, 0)),
            EditError::DuplicateNode(NodeId(1)),
        ),
        (
            Edit::Paint(NodeId(99), Cell::new(0, 1, 0)),
            EditError::Occupied(Cell::new(0, 1, 0)),
        ),
        (
            Edit::SetStart(Some(NodeId(77))),
            EditError::MissingNode(NodeId(77)),
        ),
        (
            Edit::SetBoundary(NodeId(2), Side::West, boundary(2, BoundaryKind::Wall)),
            EditError::EdgeOccupied(Cell::new(0, 1, 0).edge(Side::East)),
        ),
        (
            Edit::SetBoundary(NodeId(2), Side::East, boundary(1, BoundaryKind::Wall)),
            EditError::DuplicateBoundary(BoundaryId(1)),
        ),
        (
            Edit::AddTransition(shortcut),
            EditError::DuplicateTransition(TransitionId(1)),
        ),
        (
            Edit::AddTransition(Transition {
                id: TransitionId(2),
                to: NodeId(74),
                ..shortcut
            }),
            EditError::MissingNode(NodeId(74)),
        ),
        (
            Edit::AddTransition(Transition {
                id: TransitionId(2),
                kind: TransitionKind::Stair,
                ..shortcut
            }),
            EditError::InvalidStair(TransitionId(2)),
        ),
    ];
    for (edit, expected) in cases {
        assert_eq!(
            history.commit(&[Edit::Paint(NodeId(80), Cell::new(-5, 0, 0)), edit]),
            Err(expected)
        );
        assert_eq!(history.map(), &original);
    }
    history.commit(&[]).unwrap();
    assert!(history.redo());
    assert_eq!(history.map(), &erased);
    assert!(history.undo());
    history.commit(&[Edit::SetStart(Some(NodeId(2)))]).unwrap();
    assert!(!history.redo());
}

#[test]
fn moving_and_deleting_floors_preserves_unrelated_records() {
    let initial = door_and_shortcut::map();
    let moved = initial
        .edited(&[Edit::Move(NodeId(5), Cell::new(3, -3, 0))])
        .unwrap();
    assert_eq!(moved.transitions(), initial.transitions());
    assert_eq!(moved.start(), initial.start());
    assert_eq!(moved.boundaries(), initial.boundaries());
    assert_eq!(moved.at(Cell::new(2, 0, 0)), None);
    let old = initial.compile();
    let deleted = initial.edited(&[Edit::Erase(NodeId(1))]).unwrap();
    assert_eq!(deleted.start(), None);
    assert!(deleted.transitions().is_empty());
    assert!(deleted.compile().preview().is_none());
    // Node 2 still owns the other face of the door.
    assert_eq!(deleted.boundaries(), initial.boundaries());
    let new = deleted.compile();
    for (id, link) in old.links() {
        if link.from == NodeId(1) || link.to == NodeId(1) {
            assert!(!new.links().contains_key(id));
        } else {
            assert_eq!(new.links().get(id), Some(link));
        }
    }
    let empty_edge = deleted.edited(&[Edit::Erase(NodeId(2))]).unwrap();
    assert!(empty_edge.boundaries().is_empty());
}

#[test]
fn stacked_floors_require_explicit_directed_transitions() {
    let lower = Cell::new(0, 0, 0);
    let upper = Cell::new(0, 0, 1);
    let stair = Transition {
        id: TransitionId(30),
        from: NodeId(3),
        to: NodeId(1),
        kind: TransitionKind::Stair,
    };
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(3), lower),
            Edit::Paint(NodeId(1), upper),
            Edit::SetStart(Some(NodeId(3))),
        ])
        .unwrap();
    assert!(map.compile().links().is_empty());
    let connected = map.edited(&[Edit::AddTransition(stair)]).unwrap();
    let revision = connected.compile();
    assert_eq!(revision.links().len(), 1);
    assert!(revision.links().contains_key(&LinkId::Transition(stair.id)));
    assert!(
        revision.preview().is_none(),
        "upper surface obstructs the start"
    );
    assert_eq!(
        connected.edited(&[Edit::Move(NodeId(1), Cell::new(1, 0, 0))]),
        Err(EditError::InvalidStair(stair.id)),
    );
}

#[test]
fn cardinal_compilation_matches_independent_small_grid_oracle() {
    // All occupancy subsets and all open/wall/door choices on the four interior edges of a 2x2.
    let cells = [
        Cell::new(0, 0, 0),
        Cell::new(1, 0, 0),
        Cell::new(0, 1, 0),
        Cell::new(1, 1, 0),
    ];
    let pairs = [
        (0, 1, Side::East),
        (0, 2, Side::South),
        (1, 3, Side::South),
        (2, 3, Side::East),
    ];
    for mask in 0u8..16 {
        for choices in 0..81 {
            let mut floors = Vec::new();
            for (i, &cell) in cells.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    floors.push(Edit::Paint(NodeId(i as u64), cell));
                }
            }
            let mut boundaries = Vec::new();
            let mut expected = BTreeSet::new();
            let mut digits = choices;
            for (i, &(a, b, side)) in pairs.iter().enumerate() {
                let choice = digits % 3;
                digits /= 3;
                if mask & (1 << a) == 0 || mask & (1 << b) == 0 {
                    continue;
                }
                if choice != 0 {
                    let kind = if choice == 1 {
                        BoundaryKind::Wall
                    } else {
                        BoundaryKind::Door
                    };
                    boundaries.push(Edit::SetBoundary(
                        NodeId(a as u64),
                        side,
                        boundary(i as u64, kind),
                    ));
                }
                if choice != 1 {
                    expected.insert(step(a as u64, b as u64));
                    expected.insert(step(b as u64, a as u64));
                }
            }
            let build = |mut floor_edits: Vec<Edit>| {
                floor_edits.extend_from_slice(&boundaries);
                Dungeon::default().edited(&floor_edits).unwrap().compile()
            };
            let revision = build(floors.clone());
            floors.reverse();
            assert_eq!(revision, build(floors));
            assert_eq!(
                revision.links().keys().copied().collect::<BTreeSet<_>>(),
                expected
            );
            for link in revision.links().values() {
                assert!(revision.floors().contains_key(&link.from));
                assert!(revision.floors().contains_key(&link.to));
            }
        }
    }
}

#[test]
fn authored_records_round_trip_without_generated_or_runtime_state() {
    for map in [cardinal::map(), door_and_shortcut::map()] {
        let expected = map.records();
        let mut input = expected.clone();
        input.floors.reverse();
        input.transitions.reverse();
        let restored = Dungeon::from_records(&input).unwrap();
        assert_eq!(restored.records(), expected);
        assert_eq!(restored.compile(), map.compile());
    }
    let mut records = door_and_shortcut::map().records();
    // An importer may describe the same boundary from the opposite incident face.
    records.boundaries[0].floor = NodeId(2);
    records.boundaries[0].side = Side::West;
    assert_eq!(
        Dungeon::from_records(&records).unwrap(),
        door_and_shortcut::map()
    );
    records.boundaries.push(records.boundaries[0]);
    assert_eq!(
        Dungeon::from_records(&records),
        Err(EditError::DuplicateBoundary(BoundaryId(1)))
    );
    records.boundaries.clear();
    records.start = Some(NodeId(999));
    assert_eq!(
        Dungeon::from_records(&records),
        Err(EditError::MissingNode(NodeId(999)))
    );
}

#[test]
fn deletion_matches_membership_model_for_three_ids_and_both_link_states() {
    let nodes = [NodeId(7), NodeId(11), NodeId(42)];
    let base = Dungeon::default()
        .edited(&[
            Edit::Paint(nodes[0], Cell::new(0, 0, 0)),
            Edit::Paint(nodes[1], Cell::new(3, 0, 0)),
            Edit::Paint(nodes[2], Cell::new(6, 0, 0)),
        ])
        .unwrap();
    for gone in nodes {
        for from in nodes {
            for to in nodes {
                for present in [false, true] {
                    let t = Transition {
                        id: TransitionId(17),
                        from,
                        to,
                        kind: TransitionKind::Portal,
                    };
                    let map = if present {
                        base.edited(&[Edit::AddTransition(t)]).unwrap()
                    } else {
                        base.clone()
                    };
                    let compiled = map.edited(&[Edit::Erase(gone)]).unwrap().compile();
                    for node in nodes {
                        assert_eq!(compiled.floors().contains_key(&node), node != gone);
                    }
                    assert_eq!(
                        compiled.links().contains_key(&LinkId::Transition(t.id)),
                        present && from != gone && to != gone,
                    );
                }
            }
        }
    }
}

#[test]
fn boundary_identity_survives_opening_and_retires_after_removal() {
    let original = cardinal::map();
    let wall = boundary(1, BoundaryKind::Wall);
    let open = original
        .edited(&[Edit::Open(NodeId(30), Side::East)])
        .unwrap();
    assert_eq!(
        open.edited(&[Edit::SetBoundary(NodeId(10), Side::West, wall)]),
        Err(EditError::DuplicateBoundary(wall.id))
    );
    let clear = open
        .edited(&[Edit::ClearBoundary(NodeId(30), Side::East)])
        .unwrap();
    let restored = Dungeon::from_records(&clear.records()).unwrap();
    assert_eq!(clear, restored);
    assert_eq!(
        restored.edited(&[Edit::SetBoundary(NodeId(30), Side::East, wall)]),
        Err(EditError::RetiredBoundary(wall.id))
    );
}
