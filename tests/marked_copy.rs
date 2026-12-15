#![cfg(target_os = "linux")]

mod common;

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::project::{CopySaveError, MapId, Project, SavedCopy};
use bdrpg::spatial::{Cell, Elevation};
use common::TestDir;
use serde_json::Value;
use std::fs::{self, File};
use std::io::Write;
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

fn demo() -> Project {
    let mut project = Project::default();
    let raised = Cell {
        level: Elevation::from_tenths(6).unwrap(),
        ..Cell::new(0, 0, 0)
    };
    let graded = Dungeon::default()
        .edited(&[Edit::Paint(NodeId(1), raised)])
        .unwrap();
    project.add_map("Walk".into(), graded).unwrap();
    project
        .add_map("Cellar".into(), Dungeon::default())
        .unwrap();
    project
}

fn copy(root: &Path, name: &str) -> (Project, PathBuf, SavedCopy) {
    let project = demo();
    let directory = root.join(name);
    let (binding, warning) = project.create_graded_copy(&directory).unwrap();
    assert!(warning.is_none());
    (project, directory, binding)
}

fn seed(root: &Path, name: &str, manifest: &Value) -> PathBuf {
    let directory = root.join(name);
    fs::create_dir(&directory).unwrap();
    let out = File::create_new(directory.join("project.json")).unwrap();
    serde_json::to_writer(out, manifest).unwrap();
    directory
}

fn manifest_stamp(directory: &Path) -> (u64, Vec<u8>) {
    let path = directory.join("project.json");
    (fs::metadata(&path).unwrap().ino(), fs::read(path).unwrap())
}

fn wrong_document(result: Result<Option<std::io::Error>, CopySaveError>) {
    assert!(matches!(
        result,
        Err(CopySaveError::NotSaved(err)) if err.kind() == std::io::ErrorKind::InvalidInput
    ));
}

#[test]
fn independently_created_identical_documents_cannot_swap_bindings() {
    let root = TestDir::new();
    let (left, left_path, mut left_bound) = copy(&root.0, "Left");
    let (mut right, right_path, mut right_bound) = copy(&root.0, "Right");
    let before = manifest_stamp(&right_path);
    assert_eq!(manifest_stamp(&left_path).1, before.1);

    wrong_document(left.save_inside_copy(&mut right_bound));
    assert_eq!(manifest_stamp(&right_path), before);
    assert_eq!(fs::read_dir(&right_path).unwrap().count(), 1);

    // Moving the document does not detach its own binding.
    let mut left = Box::new(left);
    assert!(left.rename_map(MapId(1), "Left path".into()));
    assert!(left.save_inside_copy(&mut left_bound).unwrap().is_none());
    assert!(right.rename_map(MapId(1), "Right path".into()));
    assert!(right.save_inside_copy(&mut right_bound).unwrap().is_none());
    let reopened = Project::open(&left_path).unwrap();
    let map = &reopened.maps()[&MapId(1)];
    assert_eq!(map.name, "Left path");
    assert_eq!(map.dungeon().floors()[&NodeId(1)].level.tenths(), 6);
    assert_eq!(
        Project::open(&right_path).unwrap().maps()[&MapId(1)].name,
        "Right path"
    );
}

#[test]
fn an_independently_reopened_binding_stays_with_its_own_document() {
    let root = TestDir::new();
    let (mut left, _, _bound) = copy(&root.0, "Left");
    let (_, right_path, _bound) = copy(&root.0, "Right");
    let (mut right, _, right_bound) = Project::open_with_copy(&right_path).unwrap();
    let mut right_bound = right_bound.unwrap();
    let before = manifest_stamp(&right_path);
    assert!(left.rename_map(MapId(1), "Unrelated".into()));
    wrong_document(left.save_inside_copy(&mut right_bound));
    assert_eq!(manifest_stamp(&right_path), before);
    assert_eq!(fs::read_dir(&right_path).unwrap().count(), 1);
    assert!(right.rename_map(MapId(1), "Reopened".into()));
    assert!(right.save_inside_copy(&mut right_bound).unwrap().is_none());
    assert_eq!(
        Project::open(&right_path).unwrap().maps()[&MapId(1)].name,
        "Reopened"
    );
}

#[test]
fn a_stale_model_cannot_borrow_a_fresh_binding_for_the_same_path() {
    let root = TestDir::new();
    let (mut current, path, mut current_bound) = copy(&root.0, "Walk");
    let (mut stale, _, stale_bound) = Project::open_with_copy(&path).unwrap();
    assert!(current.rename_map(MapId(1), "Current".into()));
    current.save_inside_copy(&mut current_bound).unwrap();
    assert!(stale.rename_map(MapId(1), "Stale".into()));
    assert!(matches!(
        stale.save_inside_copy(&mut stale_bound.unwrap()),
        Err(CopySaveError::Changed)
    ));

    let (mut reopened, _, fresh_bound) = Project::open_with_copy(&path).unwrap();
    let mut fresh_bound = fresh_bound.unwrap();
    let saved = manifest_stamp(&path);
    wrong_document(stale.save_inside_copy(&mut fresh_bound));
    assert_eq!(manifest_stamp(&path), saved);
    assert_eq!(fs::read_dir(&path).unwrap().count(), 1);
    assert!(reopened.rename_map(MapId(1), "Current edit".into()));
    assert!(reopened
        .save_inside_copy(&mut fresh_bound)
        .unwrap()
        .is_none());
}

#[test]
fn deliberately_created_copies_of_one_document_keep_separate_valid_bindings() {
    let root = TestDir::new();
    let (mut project, first, mut first_bound) = copy(&root.0, "First");
    let second = root.0.join("Second");
    let (mut second_bound, _) = project.create_graded_copy(&second).unwrap();
    assert!(project.rename_map(MapId(1), "First edit".into()));
    assert!(project
        .save_inside_copy(&mut first_bound)
        .unwrap()
        .is_none());
    assert!(project.rename_map(MapId(1), "Second edit".into()));
    assert!(project
        .save_inside_copy(&mut second_bound)
        .unwrap()
        .is_none());
    assert_eq!(
        Project::open(&first).unwrap().maps()[&MapId(1)].name,
        "First edit"
    );
    assert_eq!(
        Project::open(&second).unwrap().maps()[&MapId(1)].name,
        "Second edit"
    );
}

#[test]
fn a_fresh_graded_copy_can_be_saved_again_after_reopening_with_whole_levels() {
    let root = TestDir::new();
    let source = root.0.join("Original");
    let copy = root.0.join("Garden");
    let mut project = Project::default();
    let tile = NodeId(8);
    let whole = Cell::new(1, 0, -1);
    let map = project
        .add_map(
            "Path".into(),
            Dungeon::default()
                .edited(&[Edit::Paint(tile, whole)])
                .unwrap(),
        )
        .unwrap();
    project.create_new(&source).unwrap();
    let original = fs::read(source.join("project.json")).unwrap();
    let mut fractional = whole;
    fractional.level = Elevation::from_tenths(-6).unwrap();
    project
        .edit_map(map, &[Edit::Move(tile, fractional)])
        .unwrap();

    let (mut bound, warning) = project.create_graded_copy(&copy).unwrap();
    assert!(warning.is_none());
    project.edit_map(map, &[Edit::Move(tile, whole)]).unwrap();
    assert!(!project.requires_v3());
    assert!(project.save_inside_copy(&mut bound).unwrap().is_none());
    drop(bound);

    let bytes = fs::read(copy.join("project.json")).unwrap();
    let file: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(file["created_copy"], 1);
    assert_eq!(file["maps"][0]["cardinal_version"], 3);
    assert_eq!(
        file["maps"][0]["records"]["floors"][0][1]["level_tenths"],
        -10
    );
    let moved = root.0.join("Moved");
    fs::rename(&copy, &moved).unwrap();
    let (mut reopened, v3, bound) = Project::open_with_copy(&moved).unwrap();
    assert!(v3 && !reopened.requires_v3());
    reopened.rename_map(map, "Garden Path".into());
    assert!(reopened
        .save_inside_copy(&mut bound.unwrap())
        .unwrap()
        .is_none());
    assert_eq!(
        Project::open(&moved).unwrap().maps()[&map].name,
        "Garden Path"
    );
    assert_eq!(fs::read(source.join("project.json")).unwrap(), original);
}

#[test]
fn readable_unmarked_unknown_and_mixed_copies_do_not_authorize_save() {
    let root = TestDir::new();
    let (project, marked, _binding) = copy(&root.0, "Marked");
    let mut marker: Value =
        serde_json::from_slice(&fs::read(marked.join("project.json")).unwrap()).unwrap();
    assert!(marker["maps"]
        .as_array()
        .unwrap()
        .iter()
        .all(|m| m["cardinal_version"] == 3));
    assert!(Project::open_with_copy(&marked).unwrap().2.is_some());

    marker.as_object_mut().unwrap().remove("created_copy");
    let (_, v3, binding) = Project::open_with_copy(&seed(&root.0, "Unmarked", &marker)).unwrap();
    assert!(v3 && binding.is_none());

    marker["created_copy"] = serde_json::json!(2);
    let (_, v3, binding) = Project::open_with_copy(&seed(&root.0, "Future", &marker)).unwrap();
    assert!(v3 && binding.is_none());

    let plain = root.0.join("Mixed");
    project.create_new(&plain).unwrap();
    let (_, v3, binding) = Project::open_with_copy(&plain).unwrap();
    assert!(v3 && binding.is_none());
    let mut mixed: Value =
        serde_json::from_slice(&fs::read(plain.join("project.json")).unwrap()).unwrap();
    mixed["created_copy"] = serde_json::json!(1);
    let (_, v3, binding) = Project::open_with_copy(&seed(&root.0, "MixedMarked", &mixed)).unwrap();
    assert!(v3 && binding.is_none());
}

#[test]
fn a_stale_cooperative_editor_cannot_save_over_a_newer_revision() {
    let root = TestDir::new();
    let (mut editor, directory, mut expected) = copy(&root.0, "Garden");
    let (mut other, _, stale) = Project::open_with_copy(&directory).unwrap();
    let mut stale = stale.unwrap();
    editor.rename_map(MapId(1), "Current".into());
    editor.save_inside_copy(&mut expected).unwrap();
    let current = fs::read(directory.join("project.json")).unwrap();
    other.rename_map(MapId(1), "Stale".into());
    assert!(matches!(
        other.save_inside_copy(&mut stale),
        Err(CopySaveError::Changed)
    ));
    assert_eq!(fs::read(directory.join("project.json")).unwrap(), current);
    assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
}

#[test]
fn an_overlapping_cooperative_save_never_enters_the_write_phase() {
    let root = TestDir::new();
    let (mut project, directory, mut binding) = copy(&root.0, "Garden");
    let file = directory.join("project.json");
    let saved = fs::read(&file).unwrap();
    let held = File::open(&directory).unwrap();
    // SAFETY: the synthetic directory FD stays open until after the assertion.
    assert_eq!(
        unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
        0
    );
    project.rename_map(MapId(1), "Blocked".into());
    assert!(matches!(
        project.save_inside_copy(&mut binding),
        Err(CopySaveError::NotSaved(err)) if err.kind() == std::io::ErrorKind::WouldBlock
    ));
    assert_eq!(fs::read(file).unwrap(), saved);
    assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
}

#[test]
fn different_bytes_on_the_same_inode_and_timestamp_are_refused() {
    let root = TestDir::new();
    let (mut project, directory, mut binding) = copy(&root.0, "Garden");
    let path = directory.join("project.json");
    let before = fs::metadata(&path).unwrap();
    let exact = fs::read_to_string(&path).unwrap().replace("Walk", "Ford");
    let mut outside = File::options().write(true).open(&path).unwrap();
    outside.write_all(exact.as_bytes()).unwrap();
    outside.set_modified(before.modified().unwrap()).unwrap();
    let after = outside.metadata().unwrap();
    assert_eq!(
        (before.ino(), before.len(), before.modified().unwrap()),
        (after.ino(), after.len(), after.modified().unwrap())
    );
    project.rename_map(MapId(1), "My edit".into());
    assert!(matches!(
        project.save_inside_copy(&mut binding),
        Err(CopySaveError::Changed)
    ));
    assert_eq!(fs::read_to_string(path).unwrap(), exact);
    assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
}

#[test]
fn moving_the_identical_manifest_into_a_different_directory_does_not_preserve_binding() {
    let root = TestDir::new();
    let (project, directory, mut binding) = copy(&root.0, "Garden");
    let displaced = root.0.join("Displaced");
    fs::rename(&directory, &displaced).unwrap();
    fs::create_dir(&directory).unwrap();
    let held = displaced.join("project.json");
    let wrong = directory.join("project.json");
    let expected = fs::read(&held).unwrap();
    fs::rename(&held, &wrong).unwrap();
    assert!(matches!(
        project.save_inside_copy(&mut binding),
        Err(CopySaveError::Changed)
    ));
    assert_eq!(fs::read_dir(displaced).unwrap().count(), 0);
    assert_eq!(fs::read(&wrong).unwrap(), expected);
    assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
}

#[test]
fn removed_replaced_or_unreadable_manifests_are_never_recreated() {
    let root = TestDir::new();
    for case in ["Missing", "Identical", "Symlink", "NonFile"] {
        let (project, directory, mut binding) = copy(&root.0, case);
        let manifest = directory.join("project.json");
        let initial = fs::read(&manifest).unwrap();
        let prior = root.0.join(format!("{case}-original.json"));
        fs::rename(&manifest, &prior).unwrap();
        match case {
            "Missing" => {}
            "Identical" => File::create_new(&manifest)
                .unwrap()
                .write_all(&initial)
                .unwrap(),
            "Symlink" => std::os::unix::fs::symlink(&prior, &manifest).unwrap(),
            "NonFile" => fs::create_dir(&manifest).unwrap(),
            _ => unreachable!(),
        }
        let inode = fs::symlink_metadata(&manifest).ok().map(|m| m.ino());
        assert!(
            matches!(
                project.save_inside_copy(&mut binding),
                Err(CopySaveError::Changed)
            ),
            "{case}"
        );
        assert_eq!(
            fs::symlink_metadata(&manifest).ok().map(|m| m.ino()),
            inode,
            "{case}"
        );
        assert_eq!(fs::read(&prior).unwrap(), initial, "{case}");
        assert_eq!(
            fs::read_dir(directory).unwrap().count(),
            usize::from(inode.is_some()),
            "{case}"
        );
    }
}
