#![cfg(not(target_family = "wasm"))]

//! #167 Q2: ordinary erase and selection removal share the same saved-wall
//! exposure rule, while explicit removal and clipboard intent still win.

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, Finish, NodeId,
};
use bdrpg::project::{MapEditError, Project};
use bdrpg::spatial::{Cell, Elevation, Side};
use editor_model::{
    CellRect, Clipboard, Filter, Levels, Orientation, RejectionTarget, RemoveError, Selection,
    Session, Tool,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "editor-model-i167-selection-exposure-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn level(ticks: i32) -> Elevation {
    Elevation::from_tenths(ticks).unwrap()
}

fn cell(x: i32, z: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z,
        level: level(ticks),
    }
}

fn side(node: u64, face: Side, id: u64, kind: BoundaryKind) -> Edit {
    Edit::SetBoundary(
        NodeId(node),
        face,
        Boundary {
            id: BoundaryId(id),
            kind,
        },
    )
}

fn session(dir: &TestDir, auto: bool, cells: &[Cell], more: &[Edit]) -> Session {
    let mut edits: Vec<_> = (1..)
        .zip(cells)
        .map(|(id, &c)| Edit::Paint(NodeId(id), c))
        .collect();
    edits.extend_from_slice(more);
    edits.push(Edit::SetExteriorWalls(auto));
    let mut project = Project::default();
    project
        .add_map("Test".into(), Dungeon::default().edited(&edits).unwrap())
        .unwrap();
    project.save(&dir.0).unwrap();
    Session::open(&dir.0, None).unwrap()
}

fn dungeon(s: &Session) -> &Dungeon {
    s.map().dungeon()
}

fn selection(x: i32, z: i32, floors: bool, boundaries: bool) -> Selection {
    Selection {
        area: CellRect::spanning((x, z), (x, z)),
        levels: Levels::Active,
        filter: Filter { floors, boundaries },
    }
}

#[derive(Clone, Copy, Debug)]
enum RemovalPath {
    Erase,
    Delete,
    Cut,
}

const REMOVAL_PATHS: [RemovalPath; 3] = [RemovalPath::Erase, RemovalPath::Delete, RemovalPath::Cut];

fn remove(s: &mut Session, path: RemovalPath, selected: &Selection) -> Result<bool, RemoveError> {
    match path {
        RemovalPath::Erase => {
            assert_eq!(selected.area.min, selected.area.max);
            assert_eq!(selected.levels, Levels::Active);
            assert!(selected.filter.floors && !selected.filter.boundaries);
            let (x, z) = selected.area.min;
            s.tool = Tool::Erase;
            s.begin_stroke((x as f32 + 0.5, z as f32 + 0.5));
            s.finish_stroke().map_err(RemoveError::Edit)
        }
        RemovalPath::Delete => {
            let plan = s.removal(selected).unwrap();
            s.remove(&plan)
        }
        RemovalPath::Cut => {
            let plan = s.removal(selected).unwrap();
            s.cut(selected, &plan)
        }
    }
}

/// Produce the exact restored map with one newly retired boundary ID. A
/// nonparticipating floor's missing side is only a place to advance the
/// expected allocation mark: setting then clearing it leaves no saved side.
fn with_retired_boundary(before: &Dungeon, remote: u64, id: u64) -> Dungeon {
    before
        .edited(&[
            side(remote, Side::North, id, BoundaryKind::Wall),
            Edit::ClearBoundary(NodeId(remote), Side::North),
        ])
        .unwrap()
}

#[test]
fn erase_delete_and_cut_expose_only_missing_sides_of_surviving_near_floors() {
    for path in REMOVAL_PATHS {
        for auto in [false, true] {
            for retained_stack in [false, true] {
                let dir = TestDir::new();
                // East's stacked floors at .70 and .71 differ by one tick. Only
                // the first was near the removed floor at zero. A surviving
                // floor at 1.40 in the removed column, when present, still
                // supplies a .70 neighbor to the first floor.
                let mut cells = vec![
                    cell(0, 0, 0),
                    cell(1, 0, 70),
                    cell(1, 0, 71),
                    cell(0, -1, 70),
                    cell(0, 1, -70),
                    cell(-1, 0, 0),
                    cell(8, 8, 0),
                    cell(9, 8, 10),
                ];
                if retained_stack {
                    cells.push(cell(0, 0, 140));
                }
                let mut s = session(
                    &dir,
                    auto,
                    &cells,
                    &[
                        side(4, Side::South, 10, BoundaryKind::Door),
                        side(5, Side::North, 11, BoundaryKind::Opening),
                        side(6, Side::East, 12, BoundaryKind::Wall),
                        Edit::SetFinish(NodeId(7), NodeId(8), Finish::Ramp),
                    ],
                );
                let selected = selection(0, 0, true, false);
                s.elevation = level(0);
                assert!(s.copy(&selection(8, 8, true, false)));
                assert!(s.rotate_clipboard());
                assert!(s.mirror_clipboard());
                let old_copy = s.clipboard().cloned();
                let old_orientation = s.orientation();
                let before = dungeon(&s).clone();
                let cut_copy = Clipboard::copy(&before, &selected, s.elevation).unwrap();
                let creates = auto && !retained_stack;
                let mut expected_edits = vec![Edit::Erase(NodeId(1))];
                if creates {
                    expected_edits.push(side(2, Side::West, 13, BoundaryKind::Wall));
                }
                let expected = before.edited(&expected_edits).unwrap();

                assert_eq!(
                    remove(&mut s, path, &selected),
                    Ok(true),
                    "{path:?} auto={auto} stack={retained_stack}"
                );
                assert_eq!(
                    dungeon(&s),
                    &expected,
                    "{path:?} auto={auto} stack={retained_stack}"
                );
                assert_eq!(s.compiled(), &expected.compile());
                assert_eq!(s.revision(), 1);
                assert!(s.unsaved() && s.can_undo() && !s.can_redo());
                match path {
                    RemovalPath::Cut => {
                        assert_eq!(s.clipboard(), Some(&cut_copy));
                        assert_eq!(s.orientation(), Orientation::default());
                    }
                    _ => {
                        assert_eq!(s.clipboard().cloned(), old_copy);
                        assert_eq!(s.orientation(), old_orientation);
                    }
                }
                let applied_copy = s.clipboard().cloned();
                let applied_orientation = s.orientation();
                assert!(s.undo());
                let restored = if creates {
                    with_retired_boundary(&before, 7, 13)
                } else {
                    before
                };
                assert_eq!(dungeon(&s), &restored);
                assert_eq!(s.revision(), 0);
                assert!(!s.can_undo() && s.can_redo());
                assert_eq!(s.clipboard().cloned(), applied_copy);
                assert_eq!(s.orientation(), applied_orientation);
                assert!(s.redo());
                assert_eq!(dungeon(&s), &expected);
                assert_eq!(s.compiled(), &expected.compile());
                assert_eq!(s.revision(), 1);
                assert!(s.can_undo() && !s.can_redo());
                assert_eq!(s.clipboard().cloned(), applied_copy);
                assert_eq!(s.orientation(), applied_orientation);
                #[cfg(target_os = "linux")]
                {
                    s.save().unwrap();
                    let reopened = Session::open(&dir.0, None).unwrap();
                    assert_eq!(dungeon(&reopened), &expected);
                    assert_eq!(reopened.compiled(), &expected.compile());
                    assert_eq!(reopened.revision(), 0);
                    assert!(!reopened.unsaved() && !reopened.can_undo());
                }
            }
        }
    }
}

#[test]
fn explicit_side_removal_wins_in_boundary_only_and_mixed_selections() {
    for path in [RemovalPath::Delete, RemovalPath::Cut] {
        for auto in [false, true] {
            for floors in [false, true] {
                for kind in [
                    BoundaryKind::Wall,
                    BoundaryKind::Door,
                    BoundaryKind::Opening,
                ] {
                    let dir = TestDir::new();
                    let mut s = session(
                        &dir,
                        auto,
                        &[cell(0, 0, 0), cell(-1, 0, 0), cell(1, 0, 0), cell(8, 8, 0)],
                        &[
                            side(2, Side::East, 20, kind),
                            side(2, Side::West, 21, BoundaryKind::Opening),
                        ],
                    );
                    // The west side belongs to both the selected floor and
                    // the surviving left floor. Its removal is explicit, so
                    // even Auto Wall on may not put it back. The missing east
                    // side was not selected and should be added if a floor
                    // removal exposes it.
                    let selected = selection(0, 0, floors, true);
                    let before = dungeon(&s).clone();
                    let copy = Clipboard::copy(&before, &selected, s.elevation).unwrap();
                    let plan = s.removal(&selected).unwrap();
                    assert_eq!(plan.boundaries, 1);
                    assert_eq!(plan.floors, if floors { 1 } else { 0 });
                    let creates = auto && floors;
                    let mut edits = vec![Edit::ClearBoundary(NodeId(2), Side::East)];
                    if floors {
                        edits.push(Edit::Erase(NodeId(1)));
                    }
                    if creates {
                        edits.push(side(3, Side::West, 22, BoundaryKind::Wall));
                    }
                    let expected = before.edited(&edits).unwrap();
                    assert_eq!(remove(&mut s, path, &selected), Ok(true));
                    assert_eq!(
                        dungeon(&s),
                        &expected,
                        "{path:?} auto={auto} floors={floors} kind={kind:?}"
                    );
                    assert_eq!(s.revision(), 1);
                    assert_eq!(s.compiled(), &expected.compile());
                    if matches!(path, RemovalPath::Cut) {
                        assert_eq!(s.clipboard(), Some(&copy));
                    }
                    assert!(s.undo());
                    let restored = if creates {
                        with_retired_boundary(&before, 4, 22)
                    } else {
                        before
                    };
                    assert_eq!(dungeon(&s), &restored);
                    assert!(!s.can_undo() && s.can_redo());
                    assert!(s.redo());
                    assert_eq!(dungeon(&s), &expected);
                    assert!(!s.can_redo());
                }
            }
        }
    }
}

#[test]
fn indirect_auto_wall_on_read_only_neighbor_keeps_the_same_exposure_rule() {
    for path in REMOVAL_PATHS {
        for auto in [false, true] {
            let dir = TestDir::new();
            // Only #1 is directly editable at 1.20. The resulting missing
            // shared side may be indirectly authored on #2 at 1.90, but
            // the floor itself is not moved or erased. #3 is .71 away.
            let mut s = session(
                &dir,
                auto,
                &[cell(0, 0, 120), cell(1, 0, 190), cell(1, 0, 191)],
                &[],
            );
            s.elevation = level(120);
            let before = dungeon(&s).clone();
            let mut expected_edits = vec![Edit::Erase(NodeId(1))];
            if auto {
                expected_edits.push(side(2, Side::West, 1, BoundaryKind::Wall));
            }
            let expected = before.edited(&expected_edits).unwrap();
            assert_eq!(
                remove(&mut s, path, &selection(0, 0, true, false)),
                Ok(true)
            );
            assert_eq!(dungeon(&s), &expected);
            assert_eq!(dungeon(&s).floors()[&NodeId(2)], cell(1, 0, 190));
            assert_eq!(dungeon(&s).floors()[&NodeId(3)], cell(1, 0, 191));
        }
    }
}

#[test]
fn last_two_ids_allow_exposure_and_one_short_refuses_every_removal_atomically() {
    for path in REMOVAL_PATHS {
        for auto in [false, true] {
            for enough in [false, true] {
                let dir = TestDir::new();
                let initial_mark = if enough { u64::MAX - 2 } else { u64::MAX - 1 };
                let mut s = session(
                    &dir,
                    auto,
                    &[
                        cell(0, 0, 0),
                        cell(-1, 0, 0),
                        cell(1, 0, 70),
                        cell(8, 8, 0),
                        cell(9, 8, 10),
                    ],
                    &[
                        side(1, Side::North, initial_mark, BoundaryKind::Wall),
                        Edit::SetFinish(NodeId(4), NodeId(5), Finish::Ramp),
                    ],
                );
                // Keep a real redo step at the current revision without
                // consuming an allocation; failure may not destroy it.
                assert!(s.set_exterior_walls(!auto).unwrap());
                assert!(s.undo());
                assert!(s.can_redo() && !s.can_undo());
                let prior_selection = Selection {
                    area: CellRect::spanning((8, 8), (9, 8)),
                    levels: Levels::Range(level(0), level(10)),
                    filter: Filter::default(),
                };
                assert!(s.copy(&prior_selection));
                assert!(s.rotate_clipboard());
                assert!(s.mirror_clipboard());
                let old_copy = s.clipboard().cloned();
                let old_orientation = s.orientation();
                let before = dungeon(&s).clone();
                let before_compiled = s.compiled().clone();
                let revision = s.revision();
                let unsaved = s.unsaved();
                let node_cursor = before.next_node_id();
                let boundary_cursor = before.next_boundary_id();
                let transition_cursor = before.next_transition_id();
                let selected = selection(0, 0, true, false);
                let cut_copy = Clipboard::copy(&before, &selected, s.elevation).unwrap();
                s.tool = Tool::Erase;
                let exhausted = auto && !enough;
                assert_eq!(
                    s.refusal_at((0.5, 0.5), level(0)),
                    exhausted.then_some(EditError::IdExhausted)
                );
                assert_eq!(s.would_change_at((0.5, 0.5), level(0)), !exhausted);
                let outcome = remove(&mut s, path, &selected);

                if exhausted {
                    let error = MapEditError::Edit(EditError::IdExhausted);
                    assert_eq!(outcome, Err(RemoveError::Edit(error)));
                    let rejection = s.rejection().unwrap();
                    assert_eq!(rejection.error, error);
                    assert_eq!(rejection.target, RejectionTarget::Floor(NodeId(1)));
                    assert_eq!(dungeon(&s), &before);
                    assert_eq!(s.compiled(), &before_compiled);
                    assert_eq!(s.revision(), revision);
                    assert_eq!(s.unsaved(), unsaved);
                    assert_eq!(dungeon(&s).next_node_id(), node_cursor);
                    assert_eq!(dungeon(&s).next_boundary_id(), boundary_cursor);
                    assert_eq!(dungeon(&s).next_transition_id(), transition_cursor);
                    assert_eq!(s.clipboard().cloned(), old_copy);
                    assert_eq!(s.orientation(), old_orientation);
                    assert!(!s.can_undo() && s.can_redo());
                    assert!(s.redo());
                    assert!(!dungeon(&s).exterior_walls());
                    assert_eq!(s.clipboard().cloned(), old_copy);
                    assert_eq!(s.orientation(), old_orientation);
                } else {
                    let mut edits = vec![Edit::Erase(NodeId(1))];
                    if auto {
                        // Canonical edge order: the west neighbor's east
                        // edge at x=0 precedes the east neighbor's west
                        // edge at x=1. Exactly the last two IDs are used.
                        edits.push(side(2, Side::East, u64::MAX - 1, BoundaryKind::Wall));
                        edits.push(side(3, Side::West, u64::MAX, BoundaryKind::Wall));
                    }
                    let expected = before.edited(&edits).unwrap();
                    assert_eq!(outcome, Ok(true));
                    assert_eq!(dungeon(&s), &expected);
                    assert_eq!(s.compiled(), &expected.compile());
                    assert_eq!(
                        dungeon(&s).next_boundary_id(),
                        if auto { None } else { boundary_cursor }
                    );
                    assert_eq!(dungeon(&s).next_node_id(), node_cursor);
                    assert_eq!(dungeon(&s).next_transition_id(), transition_cursor);
                    assert!(s.can_undo() && !s.can_redo());
                    match path {
                        RemovalPath::Cut => {
                            assert_eq!(s.clipboard(), Some(&cut_copy));
                            assert_eq!(s.orientation(), Orientation::default());
                        }
                        _ => {
                            assert_eq!(s.clipboard().cloned(), old_copy);
                            assert_eq!(s.orientation(), old_orientation);
                        }
                    }
                    assert!(s.undo());
                    let restored = if auto {
                        with_retired_boundary(&before, 4, u64::MAX)
                    } else {
                        before
                    };
                    assert_eq!(dungeon(&s), &restored);
                    assert_eq!(s.revision(), revision);
                    assert!(!s.can_undo() && s.can_redo());
                    assert!(s.redo());
                    assert_eq!(dungeon(&s), &expected);
                    assert!(!s.can_redo());
                }
            }
        }
    }
}

#[test]
fn stale_and_directly_read_only_removal_plans_still_refuse_before_exposure() {
    let dir = TestDir::new();
    let mut s = session(
        &dir,
        true,
        &[cell(0, 0, 0), cell(1, 0, 0), cell(0, 0, 130), cell(8, 8, 0)],
        &[],
    );
    assert!(s.copy(&selection(8, 8, true, false)));
    assert!(s.rotate_clipboard());
    let selected = selection(0, 0, true, false);
    let stale = s.removal(&selected).unwrap();
    assert!(s.set_exterior_walls(false).unwrap());
    assert!(s.set_exterior_walls(true).unwrap());
    let before = dungeon(&s).clone();
    let compiled = s.compiled().clone();
    let revision = s.revision();
    let unsaved = s.unsaved();
    let copy = s.clipboard().cloned();
    let orientation = s.orientation();
    assert_eq!(s.remove(&stale), Err(RemoveError::Stale));
    assert_eq!(s.cut(&selected, &stale), Err(RemoveError::Stale));
    let high = Selection {
        levels: Levels::Range(level(130), level(130)),
        ..selected
    };
    let readonly = s.removal(&high).unwrap();
    assert!(!readonly.editable());
    assert_eq!(s.remove(&readonly), Err(RemoveError::NotEditable));
    assert_eq!(s.cut(&high, &readonly), Err(RemoveError::NotEditable));
    assert_eq!(dungeon(&s), &before);
    assert_eq!(s.compiled(), &compiled);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.unsaved(), unsaved);
    assert_eq!(s.clipboard().cloned(), copy);
    assert_eq!(s.orientation(), orientation);
    assert!(s.can_undo() && !s.can_redo());
}
