//! Prepared authored layouts for tests whose subject is a view of existing geometry.
use bdrpg::dungeon::Dungeon;
use bdrpg::project::canonical_records;
use editor_model::Session;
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
