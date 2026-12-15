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
use bdrpg::project::{MapEditError, MapId, Project};
use bdrpg::spatial::{Cell, Elevation, Side};
use common::TestDir;
use serde_json::{json, Value};
use std::fs;

const FIRST: NodeId = NodeId(1);
const SECOND: NodeId = NodeId(2);
const ORIGIN: Cell = Cell {
    x: 0,
    z: 0,
    level: Elevation::from_level(0),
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
        level: Elevation::from_level(0),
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
    let committed = project.maps()[&id].dungeon().clone();
    assert!(project.undo_map(id));

    let before = project.maps()[&id].dungeon().clone();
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
    let err = project.edit_map(id, &rejected).unwrap_err();
    assert_eq!(err, MapEditError::Edit(EditError::MissingNode(NodeId(999))));
    assert_eq!(err.to_string(), "MissingNode(NodeId(999))");
    let unknown = MapId(id.0 + 1);
    let err = project.edit_map(unknown, &next).unwrap_err();
    assert_eq!(err, MapEditError::UnknownMap(unknown));
    assert_eq!(
        err.to_string(),
        format!("the project has no map {}", unknown.0)
    );
    let taken = project.edit_map(id, &[Edit::Paint(NodeId(next_floor.0 + 1), ORIGIN)]);
    assert_eq!(
        taken.unwrap_err().to_string(),
        "cell (0, 0) at elevation 0 already has a floor (Occupied)"
    );
    assert_eq!(project.maps()[&id].dungeon(), &before);
    assert!(project.redo_map(id));
    assert_eq!(project.maps()[&id].dungeon(), &committed);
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
        assert_eq!(project.maps()[&id].dungeon().edited(&[edit]), Err(error));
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
    let map = reopened.maps()[&id].dungeon();
    assert_eq!(map, project.maps()[&id].dungeon());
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
                        level: Elevation::from_level(0),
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
    let original = project.maps()[&id].dungeon();
    assert_eq!(
        original
            .layout()
            .anchors_at([4, 4], Elevation::from_level(0), original.floors()),
        [AnchorRef::Floor(FIRST), floor_anchor, independent_anchor]
    );
    project
        .edit_map(id, &[Edit::Move(FIRST, Cell::new(-2, 3, 4))])
        .unwrap();
    let moved = project.maps()[&id].dungeon().clone();
    let location = moved.layout().anchor(floor_anchor, moved.floors()).unwrap();
    assert_eq!(location.owner, SurfaceRef::Floor(FIRST));
    assert_eq!(location.position, [-12, 28]);
    assert_eq!(location.level, Elevation::from_level(4));
    let location = moved
        .layout()
        .anchor(independent_anchor, moved.floors())
        .unwrap();
    assert_eq!(location.position, [4, 4]);
    assert_eq!(location.level, Elevation::from_level(0));

    project.save(&dir.0).unwrap();
    let mut reopened = Project::open(&dir.0).unwrap();
    assert_eq!(reopened.maps()[&id].dungeon(), &moved);
    reopened.edit_map(id, &[Edit::Erase(FIRST)]).unwrap();
    let erased = reopened.maps()[&id].dungeon();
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
    assert_eq!(reopened.maps()[&id].dungeon(), &moved);
    assert!(reopened.redo_map(id));
    let erased = reopened.maps()[&id].dungeon();
    assert!(erased
        .layout()
        .anchor(floor_anchor, erased.floors())
        .is_none());
}

#[test]
fn layout_ids_may_arrive_in_any_order_and_stay_retired_after_undo_and_reopen() {
    let dir = TestDir::new();
    let mut project = Project::default();
    let id = project
        .add_map(
            "Order".into(),
            Dungeon::default()
                .edited(&[Edit::Paint(FIRST, ORIGIN)])
                .unwrap(),
        )
        .unwrap();
    let surface = Surface {
        min: [0, 0],
        max: [4, 4],
        level: Elevation::from_level(0),
    };
    let anchor = Anchor {
        owner: SurfaceRef::Floor(FIRST),
        offset: [2, 2],
    };
    project
        .edit_map(
            id,
            &[
                Edit::Layout(LayoutEdit::AddSurface(SurfaceId(3), surface)),
                Edit::Layout(LayoutEdit::AddSurface(SurfaceId(2), surface)),
                Edit::Layout(LayoutEdit::AddAnchor(AnchorId(5), anchor)),
                Edit::Layout(LayoutEdit::AddAnchor(AnchorId(4), anchor)),
            ],
        )
        .unwrap();
    let layout = project.maps()[&id].dungeon().layout();
    assert_eq!(layout.next_surface_id(), Some(SurfaceId(4)));
    assert_eq!(layout.next_anchor_id(), Some(AnchorId(6)));

    let duplicates = [
        [
            Edit::Layout(LayoutEdit::AddSurface(SurfaceId(7), surface)),
            Edit::Layout(LayoutEdit::RemoveSurface(SurfaceId(7))),
            Edit::Layout(LayoutEdit::AddSurface(SurfaceId(7), surface)),
        ],
        [
            Edit::Layout(LayoutEdit::AddAnchor(AnchorId(7), anchor)),
            Edit::Layout(LayoutEdit::RemoveAnchor(AnchorId(7))),
            Edit::Layout(LayoutEdit::AddAnchor(AnchorId(7), anchor)),
        ],
    ];
    let errors = [
        LayoutError::UnavailableSurfaceId(SurfaceId(7)),
        LayoutError::UnavailableAnchorId(AnchorId(7)),
    ];
    for (batch, error) in duplicates.iter().zip(errors) {
        assert_eq!(
            project.maps()[&id].dungeon().edited(batch),
            Err(EditError::InvalidLayout(error))
        );
    }

    assert!(project.undo_map(id));
    project.save(&dir.0).unwrap();
    let reopened = Project::open(&dir.0).unwrap();
    for map in [
        project.maps()[&id].dungeon(),
        reopened.maps()[&id].dungeon(),
    ] {
        assert!(map.layout().custom_surfaces().is_empty());
        for (edit, error) in [
            (
                LayoutEdit::AddSurface(SurfaceId(2), surface),
                LayoutError::UnavailableSurfaceId(SurfaceId(2)),
            ),
            (
                LayoutEdit::AddAnchor(AnchorId(4), anchor),
                LayoutError::UnavailableAnchorId(AnchorId(4)),
            ),
        ] {
            assert_eq!(
                map.edited(&[Edit::Layout(edit)]),
                Err(EditError::InvalidLayout(error))
            );
        }
    }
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
    let open = project.maps()[&id].dungeon();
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
    let open = project.maps()[&id].dungeon();
    assert_eq!(open.boundaries()[&edge], opening);
    assert!(!open.compile().generated_walls().contains_key(&edge));
    project
        .edit_map(id, &[Edit::ClearBoundary(FIRST, Side::East)])
        .unwrap();
    let cleared = project.maps()[&id].dungeon();
    assert!(!cleared.boundaries().contains_key(&edge));
    assert!(cleared.compile().generated_walls().contains_key(&edge));
    assert!(project.undo_map(id));
    let open = project.maps()[&id].dungeon();
    assert_eq!(open.boundaries()[&edge], opening);
    project.save(&dir.0).unwrap();
    let reopened = Project::open(&dir.0).unwrap();
    let reopened = reopened.maps()[&id].dungeon();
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
    let map = project.maps()[&id].dungeon();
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
        assert_eq!(anchor.level, Elevation::from_level(level));
    }
    project.save(&dir.0).unwrap();
    let reopened = Project::open(&dir.0).unwrap();
    assert_eq!(reopened.maps()[&id].dungeon(), map);
}

#[test]
fn undo_and_redo_availability_matches_what_undo_and_redo_would_do() {
    let mut project = Project::default();
    let id = project.add_map("Steps".into(), Dungeon::default()).unwrap();
    let available = |project: &Project| {
        let map = &project.maps()[&id];
        (map.can_undo(), map.can_redo())
    };
    assert_eq!(available(&project), (false, false));
    project.edit_map(id, &[Edit::Paint(FIRST, ORIGIN)]).unwrap();
    project.edit_map(id, &[]).unwrap();
    assert_eq!(available(&project), (true, false));
    assert!(project.undo_map(id));
    assert_eq!(available(&project), (false, true));
    assert!(project.edit_map(id, &[Edit::Erase(SECOND)]).is_err());
    assert_eq!(available(&project), (false, true));
    assert!(project.redo_map(id));
    assert_eq!(available(&project), (true, false));
}

#[test]
fn ids_stay_retired_after_the_undo_cap_drops_their_snapshots() {
    let mut project = Project::default();
    let id = project
        .add_map("Capped".into(), Dungeon::default())
        .unwrap();
    for n in 1..=60 {
        project
            .edit_map(
                id,
                &[Edit::Paint(
                    NodeId(n),
                    Cell {
                        x: n as i32,
                        ..ORIGIN
                    },
                )],
            )
            .unwrap();
    }
    let mut undone = 0;
    while project.undo_map(id) {
        undone += 1;
    }
    assert_eq!(undone, 50);
    let map = project.maps()[&id].dungeon();
    assert_eq!(
        map.floors().keys().copied().collect::<Vec<_>>(),
        (1..=10).map(NodeId).collect::<Vec<_>>()
    );
    assert_eq!(map.next_node_id(), Some(NodeId(61)));
    project
        .edit_map(id, &[Edit::Paint(NodeId(61), Cell::new(-1, 0, 0))])
        .unwrap();
    assert!(!project.redo_map(id));
    let map = project.maps()[&id].dungeon();
    for n in [11, 60] {
        assert_eq!(
            map.edited(&[Edit::Paint(NodeId(n), Cell::new(-2, 0, 0))]),
            Err(EditError::RetiredNode(NodeId(n)))
        );
    }
}

#[test]
fn opening_an_edge_reports_exhaustion_at_the_last_boundary_id() {
    let last = BoundaryId(u64::MAX);
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(FIRST, ORIGIN),
            Edit::Paint(SECOND, EAST),
            Edit::SetBoundary(FIRST, Side::North, wall(last.0)),
        ])
        .unwrap();
    assert_eq!(map.next_boundary_id(), None);
    assert_eq!(
        map.edited(&[Edit::Open(FIRST, Side::East)]),
        Err(EditError::IdExhausted)
    );
    let reopened = map.edited(&[Edit::Open(FIRST, Side::North)]).unwrap();
    assert_eq!(
        reopened.boundaries()[&ORIGIN.edge(Side::North)],
        Boundary {
            id: last,
            kind: BoundaryKind::Opening,
        }
    );
}

#[test]
fn unset_allocation_admits_node_zero_and_zero_allocation_retires_it() {
    let dir = TestDir::new();
    let zero = NodeId(0);
    let fresh = Dungeon::default();
    assert_eq!(fresh.next_node_id(), Some(NodeId(1)));
    let painted = fresh.edited(&[Edit::Paint(zero, ORIGIN)]).unwrap();
    assert_eq!(painted.next_node_id(), Some(NodeId(1)));

    let mut project = Project::default();
    let empty = project.add_map("Empty".into(), fresh).unwrap();
    let floored = project.add_map("Zero".into(), painted).unwrap();
    project.save(&dir.0).unwrap();
    let path = dir.0.join("project.json");
    let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let nodes = |map: usize| format!("/maps/{map}/records/spatial/allocations/nodes");
    assert_eq!(saved.pointer(&nodes(0)), Some(&Value::Null));
    assert_eq!(saved.pointer(&nodes(1)), Some(&json!(0)));

    let paint_zero = [Edit::Paint(zero, EAST)];
    let reopened = Project::open(&dir.0).unwrap();
    assert!(reopened.maps()[&empty]
        .dungeon()
        .edited(&paint_zero)
        .is_ok());
    let erased = reopened.maps()[&floored]
        .dungeon()
        .edited(&[Edit::Erase(zero)])
        .unwrap();
    assert_eq!(
        erased.edited(&paint_zero),
        Err(EditError::RetiredNode(zero))
    );

    let write = |map: usize, value: Value| {
        let mut changed = saved.clone();
        *changed.pointer_mut(&nodes(map)).unwrap() = value;
        fs::write(&path, serde_json::to_vec(&changed).unwrap()).unwrap();
    };
    write(0, json!(0));
    assert_eq!(
        Project::open(&dir.0).unwrap().maps()[&empty]
            .dungeon()
            .edited(&paint_zero),
        Err(EditError::RetiredNode(zero))
    );
    write(1, Value::Null);
    let err = Project::open(&dir.0).unwrap_err().to_string();
    assert!(err.contains("map 2: InvalidAllocation"), "{err}");
}
