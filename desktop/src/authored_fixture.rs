//! Prepared authored layouts for tests whose subject is a view of existing geometry.
use bdrpg::dungeon::Dungeon;
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Elevation};
use editor_model::{CellRect, Filter, Levels, Selection, Session};
use std::path::Path;

/// Open exactly the supplied authored records in a new, empty directory,
/// whatever the interactive brush would have made of them.
pub(crate) fn open(path: &Path, dungeon: &Dungeon) -> Session {
    let mut project = Project::default();
    project.add_map("Map 1".into(), dungeon.clone()).unwrap();
    project.save(path).unwrap();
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
