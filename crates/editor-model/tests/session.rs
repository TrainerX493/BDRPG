#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, NodeId};
use bdrpg::project::{ManifestProblem, MapEditError, MapId, Project};
use bdrpg::spatial::{Cell, Elevation, Side};
use bdrpg::storage::SaveError;
use editor_model::{Point, Session, Tool, EDITABLE_ELEVATIONS};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "editor-model-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A saved one-map project with floors at the given cells, IDs from 1.
fn session(dir: &TestDir, cells: &[Cell]) -> Session {
    session_with(dir, cells, &[])
}

fn session_with(dir: &TestDir, cells: &[Cell], more: &[Edit]) -> Session {
    let mut edits: Vec<_> = (1..)
        .zip(cells)
        .map(|(id, &cell)| Edit::Paint(NodeId(id), cell))
        .collect();
    edits.extend_from_slice(more);
    let mut project = Project::default();
    project
        .add_map("Test".into(), Dungeon::default().edited(&edits).unwrap())
        .unwrap();
    project.save(&dir.0).unwrap();
    Session::open(&dir.0, None).unwrap()
}

/// The centre of cell `(x, z)`.
fn at(x: i32, z: i32) -> Point {
    (x as f32 + 0.5, z as f32 + 0.5)
}

fn row(session: &Session, level: i16) -> Vec<i32> {
    let mut xs: Vec<_> = session
        .map()
        .dungeon()
        .floors()
        .values()
        .filter(|cell| cell.z == 0 && cell.level == Elevation(level))
        .map(|cell| cell.x)
        .collect();
    xs.sort();
    xs
}

#[test]
fn a_drag_across_new_cells_commits_one_transaction_and_undoes_in_one_step() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.begin_stroke(at(1, 0));
    session.extend_stroke(at(4, 0));
    assert_eq!(row(&session, 0), [0]);
    assert!(session.finish_stroke().unwrap());
    assert_eq!(row(&session, 0), [0, 1, 2, 3, 4]);
    assert_eq!(session.revision(), 1);

    assert!(session.undo());
    assert_eq!(row(&session, 0), [0]);
    assert_eq!(session.revision(), 0);
    assert!(!session.can_undo());
    assert!(session.redo());
    assert_eq!(row(&session, 0), [0, 1, 2, 3, 4]);
    assert_eq!(session.revision(), 1);
}

#[test]
fn an_overlapping_stroke_skips_occupied_and_revisited_cells() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0), Cell::new(1, 0, 0)]);
    session.begin_stroke(at(-1, 0));
    session.extend_stroke(at(2, 0));
    session.extend_stroke(at(0, 0));
    session.extend_stroke(at(3, 0));
    assert_eq!(session.stroke().unwrap().cells(), [(-1, 0), (2, 0), (3, 0)]);
    assert!(session.finish_stroke().unwrap());
    assert_eq!(row(&session, 0), [-1, 0, 1, 2, 3]);
}

#[test]
fn a_diagonal_drag_paints_floors_that_join_along_their_sides() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[]);
    session.begin_stroke(at(0, 0));
    session.extend_stroke(at(2, 2));
    assert_eq!(
        session.stroke().unwrap().cells(),
        [(0, 0), (0, 1), (1, 1), (1, 2), (2, 2)]
    );
}

#[test]
fn erasing_removes_floors_at_the_active_elevation_only() {
    let dir = TestDir::new();
    let mut session = session(
        &dir,
        &[Cell::new(0, 0, 0), Cell::new(1, 0, 0), Cell::new(0, 0, 4)],
    );
    session.tool = Tool::Erase;
    session.elevation = Elevation(4);
    session.begin_stroke(at(-1, 0));
    session.extend_stroke(at(1, 0));
    assert!(session.finish_stroke().unwrap());
    assert_eq!(row(&session, 0), [0, 1]);
    assert!(row(&session, 4).is_empty());
    assert!(session.undo());
    assert_eq!(row(&session, 4), [0]);
}

#[test]
fn cancelled_and_no_op_strokes_leave_history_untouched() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.begin_stroke(at(1, 0));
    assert!(session.finish_stroke().unwrap());
    session.begin_stroke(at(2, 0));
    assert!(session.finish_stroke().unwrap());
    assert!(session.undo());

    session.begin_stroke(at(5, 0));
    session.cancel_stroke();
    assert!(!session.finish_stroke().unwrap());

    session.begin_stroke(at(5, 0));
    assert!(!session.undo(), "undo during a stroke cancels it");
    assert!(session.stroke().is_none());
    session.begin_stroke(at(5, 0));
    assert!(!session.redo(), "redo during a stroke cancels it");
    assert!(session.stroke().is_none());
    assert_eq!(row(&session, 0), [0, 1]);

    session.begin_stroke(at(0, 0));
    session.extend_stroke(at(1, 0));
    assert!(!session.finish_stroke().unwrap());

    session.tool = Tool::Erase;
    session.begin_stroke(at(7, 0));
    assert!(!session.finish_stroke().unwrap());

    assert_eq!(row(&session, 0), [0, 1]);
    assert_eq!(session.revision(), 1);
    assert!(session.can_redo());
    assert!(session.redo());
    assert_eq!(row(&session, 0), [0, 1, 2]);
}

#[test]
fn unsaved_matches_the_last_saved_copy_after_save_edit_undo_and_redo() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    assert!(!session.unsaved());
    session.begin_stroke(at(1, 0));
    session.finish_stroke().unwrap();
    assert!(session.unsaved());
    // Undo keeps the paint's ID retired, so saving would still change the file.
    assert!(session.undo());
    assert!(session.unsaved());
    assert!(session.redo());
    session.save().unwrap();
    assert!(!session.unsaved());

    assert!(session.undo());
    assert!(session.unsaved());
    assert!(session.redo());
    assert!(!session.unsaved());

    session.tool = Tool::Erase;
    session.begin_stroke(at(0, 0));
    session.finish_stroke().unwrap();
    assert!(session.unsaved());
    assert!(session.undo());
    assert!(!session.unsaved());
}

#[test]
fn save_reopen_and_save_again_is_byte_identical_and_keeps_the_edit() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.begin_stroke(at(1, 0));
    session.extend_stroke(at(2, 0));
    session.finish_stroke().unwrap();
    session.save().unwrap();
    let manifest = dir.0.join("project.json");
    let first = std::fs::read_to_string(&manifest).unwrap();

    let mut reopened = Session::open(&dir.0, None).unwrap();
    assert_eq!(row(&reopened, 0), [0, 1, 2]);
    reopened.save().unwrap();
    assert_eq!(std::fs::read_to_string(&manifest).unwrap(), first);
}

#[test]
fn a_stroke_on_a_map_without_free_floor_ids_is_refused() {
    let dir = TestDir::new();
    let mut project = Project::default();
    let full = Dungeon::default()
        .edited(&[Edit::Paint(NodeId(u64::MAX), Cell::new(0, 0, 0))])
        .unwrap();
    project.add_map("Full".into(), full).unwrap();
    project.save(&dir.0).unwrap();
    let mut session = Session::open(&dir.0, None).unwrap();
    session.begin_stroke(at(1, 0));
    session.extend_stroke(at(3, 0));
    assert!(session.finish_stroke().is_err());
    assert_eq!(row(&session, 0), [0]);
    assert!(!session.can_undo());
}

fn boundary(session: &Session, cell: Cell, side: Side) -> Option<Boundary> {
    session
        .map()
        .dungeon()
        .boundaries()
        .get(&cell.edge(side))
        .copied()
}

fn generated(session: &Session, cell: Cell, side: Side) -> bool {
    session
        .compiled()
        .generated_walls()
        .contains_key(&cell.edge(side))
}

fn click(session: &mut Session, tool: Tool, point: Point) -> bool {
    session.tool = tool;
    session.begin_stroke(point);
    session.finish_stroke().unwrap()
}

#[test]
fn a_wall_then_a_door_on_one_edge_keep_one_id_from_either_side() {
    let dir = TestDir::new();
    let (west, east) = (Cell::new(0, 0, 0), Cell::new(1, 0, 0));
    let mut session = session(&dir, &[west, east]);
    let fresh = session.map().dungeon().next_boundary_id().unwrap();

    assert!(click(&mut session, Tool::Wall, (0.9, 0.5)));
    let wall = boundary(&session, west, Side::East).unwrap();
    assert_eq!((wall.id, wall.kind), (fresh, BoundaryKind::Wall));

    assert!(click(&mut session, Tool::Door, (1.1, 0.4)));
    assert_eq!(
        boundary(&session, east, Side::West),
        Some(Boundary {
            id: fresh,
            kind: BoundaryKind::Door
        })
    );
    assert_eq!(session.map().dungeon().boundaries().len(), 1);
    assert!(session.undo());
    assert_eq!(boundary(&session, east, Side::West), Some(wall));
}

#[test]
fn an_opening_suppresses_the_generated_wall_and_clear_restores_it_across_undo_and_reopen() {
    let dir = TestDir::new();
    let floor = Cell::new(0, 0, 0);
    let mut session = session_with(&dir, &[floor], &[Edit::SetExteriorWalls(true)]);
    assert!(generated(&session, floor, Side::North));

    assert!(click(&mut session, Tool::Opening, (0.5, 0.1)));
    let opening = boundary(&session, floor, Side::North).unwrap();
    assert_eq!(opening.kind, BoundaryKind::Opening);
    assert!(!generated(&session, floor, Side::North));
    assert!(session.undo());
    assert!(generated(&session, floor, Side::North));
    assert!(session.redo());
    session.save().unwrap();

    let mut session = Session::open(&dir.0, None).unwrap();
    assert_eq!(boundary(&session, floor, Side::North), Some(opening));
    assert!(!generated(&session, floor, Side::North));
    assert!(click(&mut session, Tool::Clear, (0.5, -0.1)));
    assert_eq!(boundary(&session, floor, Side::North), None);
    assert!(generated(&session, floor, Side::North));
    assert!(session.undo());
    assert_eq!(boundary(&session, floor, Side::North), Some(opening));
    assert!(!generated(&session, floor, Side::North));
    assert!(session.redo());
    assert_eq!(boundary(&session, floor, Side::North), None);
    assert!(generated(&session, floor, Side::North));
    session.save().unwrap();

    let mut session = Session::open(&dir.0, None).unwrap();
    assert!(generated(&session, floor, Side::North));
    assert!(click(&mut session, Tool::Opening, (0.5, 0.1)));
    assert!(boundary(&session, floor, Side::North).unwrap().id > opening.id);
}

#[test]
fn toggling_exterior_walls_is_one_undo_step() {
    let dir = TestDir::new();
    let floor = Cell::new(0, 0, 0);
    let mut session = session_with(&dir, &[floor], &[Edit::SetExteriorWalls(true)]);
    assert!(!session.set_exterior_walls(true).unwrap());
    assert!(session.set_exterior_walls(false).unwrap());
    assert!(session.compiled().generated_walls().is_empty());
    assert!(session.set_exterior_walls(true).unwrap());
    assert_eq!(session.compiled().generated_walls().len(), 4);
    assert!(session.undo());
    assert!(session.compiled().generated_walls().is_empty());
    assert!(session.undo());
    assert_eq!(session.compiled().generated_walls().len(), 4);
    assert!(!session.can_undo());
}

#[test]
fn a_boundary_drag_walks_the_grid_lines_in_one_transaction_and_skips_edges_without_a_floor() {
    let dir = TestDir::new();
    let cells: Vec<_> = (0..4).map(|x| Cell::new(x, 0, 0)).collect();
    let mut session = session(&dir, &cells);
    session.tool = Tool::Wall;
    session.begin_stroke((0.1, 0.1));
    session.extend_stroke((3.4, 0.2));
    session.extend_stroke((6.4, -0.1));
    let north: Vec<_> = (0..4)
        .map(|x| Cell::new(x, 0, 0).edge(Side::North))
        .collect();
    assert_eq!(session.stroke().unwrap().edges(), north);
    assert!(session.finish_stroke().unwrap());
    assert_eq!(session.map().dungeon().boundaries().len(), 4);
    assert_eq!(session.revision(), 1);
    assert!(session.undo());
    assert!(session.map().dungeon().boundaries().is_empty());
    assert!(!session.can_undo());
}

#[test]
fn a_boundary_drag_starts_at_the_corner_nearest_the_press() {
    let dir = TestDir::new();
    let cells: Vec<_> = (-3..3).map(|x| Cell::new(x, 0, 0)).collect();
    let mut session = session(&dir, &cells);
    session.tool = Tool::Wall;
    session.begin_stroke((0.03, 0.02));
    assert_eq!(
        session.stroke().unwrap().edges(),
        [Cell::new(0, 0, 0).edge(Side::North)],
        "a press alone paints the nearest side"
    );
    session.extend_stroke((-3.0, 0.02));
    let west: Vec<_> = (1..=3)
        .map(|x| Cell::new(-x, 0, 0).edge(Side::North))
        .collect();
    assert_eq!(session.stroke().unwrap().edges(), west);
    let first = session.map().dungeon().next_boundary_id().unwrap().0;
    assert!(session.finish_stroke().unwrap());
    let ids: Vec<_> = (1..=3)
        .map(|x| {
            boundary(&session, Cell::new(-x, 0, 0), Side::North)
                .unwrap()
                .id
                .0
        })
        .collect();
    assert_eq!(
        ids,
        [first, first + 1, first + 2],
        "the dropped side takes no ID"
    );
}

#[test]
fn a_boundary_drag_steps_only_when_clearly_nearer_the_next_corner() {
    let dir = TestDir::new();
    let cells: Vec<_> = (0..4).map(|x| Cell::new(x, 0, 0)).collect();
    let mut session = session(&dir, &cells);
    session.tool = Tool::Wall;
    session.begin_stroke((0.03, 0.02));
    session.extend_stroke((2.6, 0.02));
    assert_eq!(session.stroke().unwrap().edges().len(), 2);
    session.extend_stroke((2.65, 0.02));
    assert_eq!(session.stroke().unwrap().edges().len(), 3);
}

#[test]
fn a_pointer_wobbling_near_a_cell_centre_paints_at_most_one_side() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.tool = Tool::Wall;
    session.begin_stroke((0.5, 0.1));
    for point in [(0.45, 0.55), (0.55, 0.45), (0.45, 0.55), (0.55, 0.55)] {
        session.extend_stroke(point);
    }
    assert!(session.stroke().unwrap().edges().len() <= 1);
}

#[test]
fn a_drag_that_doubles_back_paints_each_side_once() {
    let dir = TestDir::new();
    let cells: Vec<_> = (0..6).map(|x| Cell::new(x, 0, 0)).collect();
    let mut session = session(&dir, &cells);
    session.tool = Tool::Wall;
    session.begin_stroke((0.03, 0.02));
    session.extend_stroke((3.0, 0.02));
    session.extend_stroke((0.0, 0.02));
    session.extend_stroke((5.0, 0.02));
    let north: Vec<_> = (0..5)
        .map(|x| Cell::new(x, 0, 0).edge(Side::North))
        .collect();
    assert_eq!(session.stroke().unwrap().edges(), north);
    assert!(session.finish_stroke().unwrap());
    assert_eq!(session.map().dungeon().boundaries().len(), 5);
}

#[test]
fn faces_at_different_elevations_keep_their_own_records() {
    let dir = TestDir::new();
    let (low, high) = (Cell::new(0, 0, 0), Cell::new(1, 0, 1));
    let mut session = session(&dir, &[low, high]);
    assert!(click(&mut session, Tool::Wall, (0.9, 0.5)));
    session.elevation = Elevation(1);
    assert!(click(&mut session, Tool::Door, (1.1, 0.5)));
    let wall = boundary(&session, low, Side::East).unwrap();
    let door = boundary(&session, high, Side::West).unwrap();
    assert_eq!(
        (wall.kind, door.kind),
        (BoundaryKind::Wall, BoundaryKind::Door)
    );
    assert_ne!(wall.id, door.id);
    assert!(click(&mut session, Tool::Clear, (1.1, 0.5)));
    assert_eq!(boundary(&session, high, Side::West), None);
    assert_eq!(boundary(&session, low, Side::East), Some(wall));
}

#[test]
fn boundary_strokes_that_change_nothing_leave_history_untouched() {
    let dir = TestDir::new();
    let floor = Cell::new(0, 0, 0);
    let mut session = session(&dir, &[floor]);
    assert!(click(&mut session, Tool::Wall, (0.5, 0.1)));
    assert!(!click(&mut session, Tool::Wall, (0.5, 0.1)));
    assert!(!click(&mut session, Tool::Clear, (0.5, 0.9)));
    assert!(!click(&mut session, Tool::Opening, (3.5, 0.1)));
    session.tool = Tool::Door;
    session.begin_stroke((0.5, 0.9));
    assert!(!session.undo(), "undo during a drag cancels it");
    assert!(!session.finish_stroke().unwrap());
    assert_eq!(session.revision(), 1);
    assert!(boundary(&session, floor, Side::South).is_none());
}

#[test]
fn a_press_would_change_the_map_only_on_a_side_it_would_paint() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.tool = Tool::Wall;
    assert!(session.would_change((0.5, 0.1)));
    assert!(!session.would_change((3.5, 0.1)));
    assert!(click(&mut session, Tool::Wall, (0.5, 0.1)));
    assert!(!session.would_change((0.5, 0.1)));
}

#[test]
fn a_stroke_the_kernel_rejects_names_the_error_and_changes_nothing() {
    let dir = TestDir::new();
    let floor = Cell::new(0, 0, 0);
    let last = Boundary {
        id: BoundaryId(u64::MAX),
        kind: BoundaryKind::Wall,
    };
    let mut session = session_with(
        &dir,
        &[floor],
        &[Edit::SetBoundary(NodeId(1), Side::North, last)],
    );
    session.tool = Tool::Opening;
    session.begin_stroke((0.5, 0.9));
    let err = session.finish_stroke().unwrap_err();
    assert_eq!(err, MapEditError::Edit(EditError::IdExhausted));
    assert_eq!(
        err.to_string(),
        "the map has no free IDs left (IdExhausted)"
    );
    assert!(boundary(&session, floor, Side::South).is_none());
    assert!(!session.can_undo());

    session.tool = Tool::Wall;
    session.begin_stroke((0.5, 0.9));
    assert_eq!(
        session.finish_stroke(),
        Err(MapEditError::Edit(EditError::IdExhausted))
    );
    assert!(!session.can_undo());
}

fn names(session: &Session) -> Vec<(u64, &str)> {
    session
        .project()
        .maps()
        .iter()
        .map(|(id, map)| (id.0, map.name.as_str()))
        .collect()
}

#[test]
fn added_renamed_and_deleted_maps_survive_save_and_reopen_and_ids_stay_retired() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    let hall = session.add_map("Second").unwrap();
    let cellar = session.add_map("Third").unwrap();
    assert_eq!((hall, cellar), (MapId(2), MapId(3)));
    assert!(session.rename_map(hall, "  Hall "));
    assert!(session.delete_map(cellar));
    session.save().unwrap();

    let mut reopened = Session::open(&dir.0, None).unwrap();
    assert_eq!(names(&reopened), [(1, "Test"), (2, "Hall")]);
    assert_eq!(reopened.add_map("Fourth").unwrap(), MapId(4));
}

#[test]
fn map_changes_stay_outside_undo_and_leave_the_project_unsaved_until_saved() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    let added = session.add_map("Second").unwrap();
    assert!(session.unsaved());
    assert!(!session.can_undo());
    assert!(!session.undo());
    assert_eq!(names(&session).len(), 2);
    session.save().unwrap();
    assert!(!session.unsaved());

    assert!(!session.rename_map(added, "Second"), "an unchanged name");
    assert!(!session.rename_map(added, "  "), "a blank name");
    assert!(!session.unsaved());
    assert!(session.rename_map(added, "Hall"));
    assert!(session.unsaved());
    session.save().unwrap();

    assert!(session.delete_map(added));
    assert!(session.unsaved());
    assert!(!session.can_undo());
    session.save().unwrap();
    assert!(!session.unsaved());
}

#[test]
fn the_last_map_stays_and_deleting_the_open_map_opens_another() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    let second = session.add_map("Second").unwrap();
    assert!(session.open_map(second));
    session.begin_stroke(at(0, 0));
    assert!(session.delete_map(second));
    assert_eq!(session.map_id(), MapId(1));
    assert!(session.stroke().is_none());
    assert!(!session.delete_map(MapId(1)));
    assert_eq!(names(&session), [(1, "Test")]);
}

#[test]
fn each_map_keeps_its_own_undo_history_and_revisions() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    let second = session.add_map("Second").unwrap();
    session.begin_stroke(at(1, 0));
    session.finish_stroke().unwrap();
    assert_eq!(session.revision(), 1);

    assert!(session.open_map(second));
    assert_eq!(session.revision(), 0);
    assert!(!session.can_undo());
    session.begin_stroke(at(5, 0));
    session.finish_stroke().unwrap();
    assert!(session.undo());
    assert_eq!(session.revision(), 0);
    assert!(row(&session, 0).is_empty());

    assert!(session.open_map(MapId(1)));
    assert_eq!(session.revision(), 1);
    assert!(session.undo());
    assert_eq!((session.revision(), row(&session, 0)), (0, vec![0]));
    assert!(session.redo());
    assert_eq!((session.revision(), row(&session, 0)), (1, vec![0, 1]));
}

#[test]
fn save_as_creates_the_folder_and_keeps_editing_there() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    let copy = dir.0.join("copy");
    assert_eq!(session.save_as(&copy).unwrap(), None);
    assert_eq!(session.directory(), copy);
    session.begin_stroke(at(1, 0));
    session.finish_stroke().unwrap();
    session.save().unwrap();
    assert_eq!(row(&Session::open(&copy, None).unwrap(), 0), [0, 1]);
    assert_eq!(row(&Session::open(&dir.0, None).unwrap(), 0), [0]);
}

#[test]
fn a_corrupt_destination_is_refused_with_its_problem_and_recovery_keeps_it_then_saves() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.begin_stroke(at(1, 0));
    session.finish_stroke().unwrap();
    let destination = TestDir::new();
    let manifest = destination.0.join("project.json");
    let corrupt = br#"{"format": "bendy-dungeon-project", "project_ver"#;
    fs::write(&manifest, corrupt).unwrap();

    let Err(SaveError::Unreadable(refused)) = session.save_as(&destination.0) else {
        panic!("the corrupt manifest was not refused");
    };
    assert_eq!(refused.path, manifest);
    assert!(matches!(refused.problem, ManifestProblem::Truncated));
    assert_eq!(fs::read(&manifest).unwrap(), corrupt);
    assert_eq!(session.directory(), dir.0);
    assert!(
        session.unsaved(),
        "a refused save keeps the unsaved-changes prompt"
    );

    let kept = session.save_preserving_unreadable(&destination.0).unwrap();
    let sidecar = destination.0.join("project.unreadable-1.json");
    assert_eq!(kept.as_ref(), Some(&sidecar));
    assert_eq!(fs::read(&sidecar).unwrap(), corrupt);
    assert_eq!(session.directory(), destination.0);
    assert!(!session.unsaved());
    assert_eq!(
        row(&Session::open(&destination.0, None).unwrap(), 0),
        [0, 1]
    );
}

#[test]
fn saving_a_v1_project_keeps_the_original_as_pre_v2_and_says_so_once() {
    let dir = TestDir::new();
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/cardinal-project-v1.json");
    fs::copy(&fixture, dir.0.join("project.json")).unwrap();
    let mut session = Session::open(&dir.0, None).unwrap();
    let backup = dir.0.join("project.pre-v2.json");
    assert_eq!(session.save().unwrap(), Some(backup.clone()));
    assert_eq!(fs::read(&backup).unwrap(), fs::read(&fixture).unwrap());
    assert_eq!(session.save().unwrap(), None);
}

#[test]
fn a_new_project_has_one_saved_empty_map_and_refuses_a_folder_holding_a_project() {
    let parent = TestDir::new();
    let path = parent.0.join("new");
    let session = Session::create(&path).unwrap();
    assert_eq!(names(&session), [(1, "Map 1")]);
    assert!(!session.unsaved());
    assert!(session.map().dungeon().floors().is_empty());
    assert_eq!(names(&Session::open(&path, None).unwrap()), [(1, "Map 1")]);

    let refused = Session::create(&path)
        .err()
        .expect("the folder holds a project");
    assert_eq!(refused.kind(), std::io::ErrorKind::AlreadyExists);
    let empty = parent.0.join("empty");
    fs::create_dir(&empty).unwrap();
    assert!(Session::create(&empty).is_ok());
}

#[test]
fn strokes_stay_within_the_editable_elevations_and_other_levels_still_open() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 13), Cell::new(0, 0, -13)]);
    assert_eq!(EDITABLE_ELEVATIONS, -12..=12);
    assert_eq!(session.elevation, Elevation(13));
    assert_eq!(row(&session, 13), [0]);
    for (level, tool, point) in [
        (13, Tool::Floor, at(1, 0)),
        (-13, Tool::Erase, at(0, 0)),
        (13, Tool::Wall, (0.5, 0.1)),
    ] {
        session.elevation = Elevation(level);
        session.tool = tool;
        assert!(!session.editable());
        assert!(!session.would_change(point));
        session.begin_stroke(point);
        assert!(session.stroke().is_none(), "level {level}, {tool:?}");
        assert!(!session.finish_stroke().unwrap());
    }
    assert!(!session.can_undo());

    session.elevation = Elevation(12);
    session.tool = Tool::Floor;
    assert!(session.editable());
    session.begin_stroke(at(0, 0));
    assert!(session.finish_stroke().unwrap());
    assert_eq!(row(&session, 12), [0]);
}

#[test]
fn save_as_asks_before_replacing_only_another_readable_project() {
    let dir = TestDir::new();
    let session = session(&dir, &[Cell::new(0, 0, 0)]);
    assert!(!session.holds_other_project(&dir.0), "the same folder");
    fs::create_dir(dir.0.join("sub")).unwrap();
    assert!(
        !session.holds_other_project(&dir.0.join("sub").join("..")),
        "the same folder, spelled differently"
    );
    #[cfg(unix)]
    {
        let link = TestDir::new();
        std::os::unix::fs::symlink(&dir.0, link.0.join("own")).unwrap();
        assert!(
            !session.holds_other_project(&link.0.join("own")),
            "the same folder, through a symlink"
        );
    }

    let other = TestDir::new();
    Project::default().save(&other.0).unwrap();
    assert!(
        session.holds_other_project(&other.0),
        "another readable project"
    );

    let unreadable = TestDir::new();
    fs::write(unreadable.0.join("project.json"), b"{").unwrap();
    assert!(
        !session.holds_other_project(&unreadable.0),
        "recovery handles it"
    );

    assert!(
        !session.holds_other_project(&dir.0.join("missing")),
        "a missing folder"
    );
}

#[test]
fn opening_the_open_map_keeps_the_elevation_and_stroke() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.elevation = Elevation(3);
    session.begin_stroke(at(1, 0));
    assert!(session.open_map(MapId(1)));
    assert_eq!(session.elevation, Elevation(3));
    assert!(session.stroke().is_some());
}
