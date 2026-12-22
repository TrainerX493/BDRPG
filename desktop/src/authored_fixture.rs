//! Prepared authored layouts for tests whose subject is a view of existing geometry.
use bdrpg::dungeon::Dungeon;
use bdrpg::project::canonical_records;
use bdrpg::spatial::{Cell, Elevation};
use editor_model::{CellRect, Filter, Levels, Selection, Session};
use std::fs::OpenOptions;
use std::path::Path;

/// The caller provides a new disposable directory. Open exactly the supplied
/// authored records, independently of the interactive brush's creation policy.
pub(crate) fn open(path: &Path, dungeon: &Dungeon) -> Session {
    let version = if dungeon.requires_v3() { 3 } else { 2 };
    let manifest = serde_json::json!({
        "format":"bendy-dungeon-project", "project_version":1, "last_map_id":1,
        "maps":[{"id":1, "name":"Map 1", "cardinal_version":version,
                 "records":canonical_records(dungeon)}]
    });
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path.join("project.json"))
        .unwrap();
    serde_json::to_writer(file, &manifest).unwrap();
    Session::open(path, None).unwrap()
}

/// Fixture-only insertion of a second exact floor over an existing unadorned
/// floor. Keep the two ordinary revisions and distinct IDs; Floor Paint now
/// moves a unique nearby floor instead. No UI gesture is involved.
pub(crate) fn add_exact_stack_floor(session: &mut Session, lower: Cell, upper: Elevation) {
    let old = session.map().dungeon().at(lower).unwrap();
    let target = Cell {
        level: upper,
        ..lower
    };
    assert!(session.map().dungeon().at(target).is_none());
    session.elevation = lower.level;
    let coord = (lower.x, lower.z);
    assert!(session.copy(&Selection {
        area: CellRect::spanning(coord, coord),
        levels: Levels::Active,
        filter: Filter {
            floors: true,
            boundaries: false
        },
    }));
    session.elevation = upper;
    let fresh = session.map().dungeon().next_node_id().unwrap();
    let revision = session.revision();
    assert!(session
        .paste((i64::from(coord.0), i64::from(coord.1)))
        .unwrap());
    assert_eq!(session.map().dungeon().at(lower), Some(old));
    assert_eq!(session.map().dungeon().at(target), Some(fresh));
    assert_eq!(session.revision(), revision + 1);
}
