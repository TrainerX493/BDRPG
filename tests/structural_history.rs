#![cfg(not(target_family = "wasm"))]

mod common;

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::layout::{
    Anchor, AnchorId, AnchorRef, LayoutEdit, LayoutError, Surface, SurfaceId, SurfaceRef,
};
use bdrpg::navigation::{LinkId, Travel};
use bdrpg::project::{MapId, Project};
use bdrpg::spatial::{Cell, Elevation, Side};
use common::TestDir;
use std::fs;

const FIRST: NodeId = NodeId(1);
const SECOND: NodeId = NodeId(2);
const ORIGIN: Cell = Cell {
    x: 0,
    z: 0,
    level: Elevation(0),
};
const EAST: Cell = Cell { x: 1, ..ORIGIN };

fn portal(id: u64, to: NodeId) -> Transition {
    Transition {
        id: TransitionId(id),
        from: FIRST,
        to,
        kind: TransitionKind::Portal,
    }
}

fn wall(id: u64) -> Boundary {
    Boundary {
        id: BoundaryId(id),
        kind: BoundaryKind::Wall,
    }
}

#[test]
fn branch_and_failed_edit_preserve_the_correct_allocation_state_on_reopen() {
    let dir = TestDir::new();
    let mut project = Project::default();
    let id = project
        .add_map(
            "Branch".into(),
            Dungeon::default()
                .edited(&[Edit::Paint(FIRST, ORIGIN)])
                .unwrap(),
        )
        .unwrap();
    let surface = Surface {
        min: [0, 0],
        max: [4, 4],
        level: Elevation(0),
    };
    let anchor = Anchor {
        owner: SurfaceRef::Floor(FIRST),
        offset: [2, 2],
    };
    let branch = [
        Edit::Paint(SECOND, EAST),
        Edit::SetBoundary(SECOND, Side::East, wall(10)),
        Edit::AddTransition(portal(20, SECOND)),
        Edit::Layout(LayoutEdit::AddSurface(SurfaceId(30), surface)),
        Edit::Layout(LayoutEdit::AddAnchor(AnchorId(40), anchor)),
    ];
    project.edit_map(id, &branch).unwrap();
    let committed = project.maps()[&id].dungeon.clone();
    assert!(project.undo_map(id));

    let before = project.maps()[&id].dungeon.clone();
    let next_floor = NodeId(3);
    let next = [
        Edit::Paint(next_floor, EAST),
        Edit::SetBoundary(next_floor, Side::East, wall(11)),
        Edit::AddTransition(portal(21, next_floor)),
        Edit::Layout(LayoutEdit::AddSurface(SurfaceId(31), surface)),
        Edit::Layout(LayoutEdit::AddAnchor(AnchorId(41), anchor)),
    ];
    let mut rejected = next.to_vec();
    rejected.push(Edit::Erase(NodeId(999)));
    assert!(project.edit_map(id, &rejected).is_err());
    assert_eq!(project.maps()[&id].dungeon, before);
    assert!(project.redo_map(id));
    assert_eq!(project.maps()[&id].dungeon, committed);
    assert!(project.undo_map(id));

    for (edit, error) in [
        (branch[0].clone(), EditError::RetiredNode(SECOND)),
        (
            Edit::SetBoundary(FIRST, Side::North, wall(10)),
            EditError::RetiredBoundary(BoundaryId(10)),
        ),
        (
            Edit::AddTransition(portal(20, FIRST)),
            EditError::RetiredTransition(TransitionId(20)),
        ),
        (
            branch[3].clone(),
            EditError::InvalidLayout(LayoutError::UnavailableSurfaceId(SurfaceId(30))),
        ),
        (
            branch[4].clone(),
            EditError::InvalidLayout(LayoutError::UnavailableAnchorId(AnchorId(40))),
        ),
    ] {
        assert_eq!(project.maps()[&id].dungeon.edited(&[edit]), Err(error));
    }
    project.edit_map(id, &next).unwrap();
    assert!(!project.redo_map(id));
    project
        .edit_map(
            id,
            &[
                Edit::Erase(next_floor),
                Edit::Layout(LayoutEdit::RemoveSurface(SurfaceId(31))),
                Edit::Layout(LayoutEdit::RemoveAnchor(AnchorId(41))),
            ],
        )
        .unwrap();
    project.save(&dir.0).unwrap();
    let reopened = Project::open(&dir.0).unwrap();
    let map = &reopened.maps()[&id].dungeon;
    assert_eq!(map, &project.maps()[&id].dungeon);
    assert_eq!(map.next_node_id(), Some(NodeId(4)));
    assert_eq!(map.next_boundary_id(), Some(BoundaryId(12)));
    assert_eq!(map.next_transition_id(), Some(TransitionId(22)));
    assert_eq!(map.layout().next_surface_id(), Some(SurfaceId(32)));
    assert_eq!(map.layout().next_anchor_id(), Some(AnchorId(42)));
}

#[test]
fn moving_a_floor_carries_its_anchor_and_deleting_it_preserves_independent_layout() {
    let dir = TestDir::new();
    let mut project = Project::default();
    let id = project
        .add_map("Layout".into(), Dungeon::default())
        .unwrap();
    let surface = SurfaceId(1);
    let floor_anchor = AnchorRef::Custom(AnchorId(1));
    let independent_anchor = AnchorRef::Custom(AnchorId(2));
    project
        .edit_map(
            id,
            &[
                Edit::Paint(FIRST, ORIGIN),
                Edit::Layout(LayoutEdit::SetSubdivisions(8)),
                Edit::Layout(LayoutEdit::AddSurface(
                    surface,
                    Surface {
                        min: [0, 0],
                        max: [8, 8],
                        level: Elevation(0),
                    },
                )),
                Edit::Layout(LayoutEdit::AddAnchor(
                    AnchorId(1),
                    Anchor {
                        owner: SurfaceRef::Floor(FIRST),
                        offset: [4, 4],
                    },
                )),
                Edit::Layout(LayoutEdit::AddAnchor(
                    AnchorId(2),
                    Anchor {
                        owner: SurfaceRef::Custom(surface),
                        offset: [4, 4],
                    },
                )),
            ],
        )
        .unwrap();
    let original = &project.maps()[&id].dungeon;
    assert_eq!(
        original
            .layout()
            .anchors_at([4, 4], Elevation(0), original.floors()),
        [AnchorRef::Floor(FIRST), floor_anchor, independent_anchor]
    );
    project
        .edit_map(id, &[Edit::Move(FIRST, Cell::new(-2, 3, 4))])
        .unwrap();
    let moved = project.maps()[&id].dungeon.clone();
    let location = moved.layout().anchor(floor_anchor, moved.floors()).unwrap();
    assert_eq!(location.owner, SurfaceRef::Floor(FIRST));
    assert_eq!(location.position, [-12, 28]);
    assert_eq!(location.level, Elevation(4));
    let location = moved
        .layout()
        .anchor(independent_anchor, moved.floors())
        .unwrap();
    assert_eq!(location.position, [4, 4]);
    assert_eq!(location.level, Elevation(0));

    project.save(&dir.0).unwrap();
    let mut reopened = Project::open(&dir.0).unwrap();
    assert_eq!(reopened.maps()[&id].dungeon, moved);
    reopened.edit_map(id, &[Edit::Erase(FIRST)]).unwrap();
    let erased = &reopened.maps()[&id].dungeon;
    assert_eq!(erased.layout().records().anchors.len(), 1);
    assert!(erased
        .layout()
        .anchor(floor_anchor, erased.floors())
        .is_none());
    assert_eq!(
        erased.layout().anchor(independent_anchor, erased.floors()),
        Some(location)
    );
    assert!(reopened.undo_map(id));
    assert_eq!(reopened.maps()[&id].dungeon, moved);
    assert!(reopened.redo_map(id));
    let erased = &reopened.maps()[&id].dungeon;
    assert!(erased
        .layout()
        .anchor(floor_anchor, erased.floors())
        .is_none());
}

#[test]
fn explicit_opening_overrides_regeneration_and_survives_undo_and_reopen() {
    let dir = TestDir::new();
    let mut project = Project::default();
    let id = project
        .add_map("Opening".into(), Dungeon::default())
        .unwrap();
    let edge = ORIGIN.edge(Side::East);
    project
        .edit_map(
            id,
            &[
                Edit::Paint(FIRST, ORIGIN),
                Edit::Paint(SECOND, EAST),
                Edit::SetExteriorWalls(true),
                Edit::SetBoundary(FIRST, Side::East, wall(10)),
            ],
        )
        .unwrap();
    project
        .edit_map(id, &[Edit::Open(SECOND, Side::West)])
        .unwrap();
    let open = &project.maps()[&id].dungeon;
    let opening = Boundary {
        id: BoundaryId(10),
        kind: BoundaryKind::Opening,
    };
    assert_eq!(open.boundaries()[&edge], opening);
    let compiled = open.compile();
    for (from, to) in [(FIRST, SECOND), (SECOND, FIRST)] {
        assert_eq!(
            compiled.links()[&LinkId::Neighbor(from, to)].travel,
            Travel::Walk
        );
    }

    project.edit_map(id, &[Edit::Erase(SECOND)]).unwrap();
    let open = &project.maps()[&id].dungeon;
    assert_eq!(open.boundaries()[&edge], opening);
    assert!(!open.compile().generated_walls().contains_key(&edge));
    project
        .edit_map(id, &[Edit::ClearBoundary(FIRST, Side::East)])
        .unwrap();
    let cleared = &project.maps()[&id].dungeon;
    assert!(!cleared.boundaries().contains_key(&edge));
    assert!(cleared.compile().generated_walls().contains_key(&edge));
    assert!(project.undo_map(id));
    let open = &project.maps()[&id].dungeon;
    assert_eq!(open.boundaries()[&edge], opening);
    project.save(&dir.0).unwrap();
    let reopened = Project::open(&dir.0).unwrap();
    let reopened = &reopened.maps()[&id].dungeon;
    assert_eq!(reopened, open);
    assert_eq!(reopened.compile(), open.compile());
}

#[test]
fn migrating_cardinal_v1_keeps_existing_ids_and_creates_implicit_layout() {
    let dir = TestDir::new();
    fs::write(
        dir.0.join("project.json"),
        include_bytes!("../fixtures/cardinal-project-v1.json"),
    )
    .unwrap();
    let id = MapId(9);
    let project = Project::open(&dir.0).unwrap();
    let map = &project.maps()[&id].dungeon;
    assert_eq!(
        map.floors().keys().copied().collect::<Vec<_>>(),
        [NodeId(21), NodeId(22), NodeId(23)]
    );
    assert_eq!(map.start(), Some(NodeId(21)));
    assert_eq!(map.next_node_id(), Some(NodeId(24)));
    assert_eq!(map.next_boundary_id(), Some(BoundaryId(33)));
    assert_eq!(map.next_transition_id(), Some(TransitionId(43)));
    assert_eq!(map.layout().subgrid_meters(map.dimensions()), 0.5);
    for (node, level) in [(NodeId(22), 0), (NodeId(23), 4)] {
        let anchor = map
            .layout()
            .anchor(AnchorRef::Floor(node), map.floors())
            .unwrap();
        assert_eq!(anchor.owner, SurfaceRef::Floor(node));
        assert_eq!(anchor.position, [6, -2]);
        assert_eq!(anchor.level, Elevation(level));
    }
    project.save(&dir.0).unwrap();
    let reopened = Project::open(&dir.0).unwrap();
    assert_eq!(&reopened.maps()[&id].dungeon, map);
}
