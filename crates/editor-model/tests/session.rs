#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Elevation};
use editor_model::{Session, Tool};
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
    let edits: Vec<_> = (1..)
        .zip(cells)
        .map(|(id, &cell)| Edit::Paint(NodeId(id), cell))
        .collect();
    let mut project = Project::default();
    project
        .add_map("Test".into(), Dungeon::default().edited(&edits).unwrap())
        .unwrap();
    project.save(&dir.0).unwrap();
    Session::open(&dir.0, None).unwrap()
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
    session.begin_stroke((1, 0));
    session.extend_stroke((4, 0));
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
    session.begin_stroke((-1, 0));
    session.extend_stroke((2, 0));
    session.extend_stroke((0, 0));
    session.extend_stroke((3, 0));
    assert_eq!(session.stroke().unwrap().cells(), [(-1, 0), (2, 0), (3, 0)]);
    assert!(session.finish_stroke().unwrap());
    assert_eq!(row(&session, 0), [-1, 0, 1, 2, 3]);
}

#[test]
fn a_diagonal_drag_paints_floors_that_join_along_their_sides() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[]);
    session.begin_stroke((0, 0));
    session.extend_stroke((2, 2));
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
    session.begin_stroke((-1, 0));
    session.extend_stroke((1, 0));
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
    session.begin_stroke((1, 0));
    assert!(session.finish_stroke().unwrap());
    session.begin_stroke((2, 0));
    assert!(session.finish_stroke().unwrap());
    assert!(session.undo());

    session.begin_stroke((5, 0));
    session.cancel_stroke();
    assert!(!session.finish_stroke().unwrap());

    session.begin_stroke((5, 0));
    assert!(!session.undo(), "undo during a stroke cancels it");
    assert!(session.stroke().is_none());
    session.begin_stroke((5, 0));
    assert!(!session.redo(), "redo during a stroke cancels it");
    assert!(session.stroke().is_none());
    assert_eq!(row(&session, 0), [0, 1]);

    session.begin_stroke((0, 0));
    session.extend_stroke((1, 0));
    assert!(!session.finish_stroke().unwrap());

    session.tool = Tool::Erase;
    session.begin_stroke((7, 0));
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
    session.begin_stroke((1, 0));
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
    session.begin_stroke((0, 0));
    session.finish_stroke().unwrap();
    assert!(session.unsaved());
    assert!(session.undo());
    assert!(!session.unsaved());
}

#[test]
fn save_reopen_and_save_again_is_byte_identical_and_keeps_the_edit() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.begin_stroke((1, 0));
    session.extend_stroke((2, 0));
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
    session.begin_stroke((1, 0));
    session.extend_stroke((3, 0));
    assert!(session.finish_stroke().is_err());
    assert_eq!(row(&session, 0), [0]);
    assert!(!session.can_undo());
}
