#![cfg(target_os = "linux")]

mod common;

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::project::{Binding, Found, MapId, Project};
use bdrpg::spatial::{Cell, Elevation};
use bdrpg::storage::{SaveError, SaveReport};
use common::TestDir;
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

fn saved(root: &Path, name: &str) -> (Project, PathBuf, Binding) {
    let project = demo();
    let directory = root.join(name);
    fs::create_dir(&directory).unwrap();
    let (binding, report) = project.save_as(&directory, Found::Nothing).unwrap();
    assert!(report.unsynced.is_none());
    (project, directory, binding)
}

fn manifest_stamp(directory: &Path) -> (u64, Vec<u8>) {
    let path = directory.join("project.json");
    (fs::metadata(&path).unwrap().ino(), fs::read(path).unwrap())
}

fn wrong_document(result: Result<SaveReport, SaveError>) {
    assert!(matches!(
        result,
        Err(SaveError::BeforeReplace(err)) if err.kind() == std::io::ErrorKind::InvalidInput
    ));
}

#[test]
fn independently_created_identical_documents_cannot_swap_bindings() {
    let root = TestDir::new();
    let (left, left_path, mut left_bound) = saved(&root.0, "Left");
    let (mut right, right_path, mut right_bound) = saved(&root.0, "Right");
    let before = manifest_stamp(&right_path);
    assert_eq!(manifest_stamp(&left_path).1, before.1);

    wrong_document(left.save_bound(&mut right_bound));
    assert_eq!(manifest_stamp(&right_path), before);
    assert_eq!(fs::read_dir(&right_path).unwrap().count(), 1);

    // Moving the document does not detach its own binding.
    let mut left = Box::new(left);
    assert!(left.rename_map(MapId(1), "Left path".into()));
    assert!(left.save_bound(&mut left_bound).unwrap().unsynced.is_none());
    assert!(right.rename_map(MapId(1), "Right path".into()));
    assert!(right
        .save_bound(&mut right_bound)
        .unwrap()
        .unsynced
        .is_none());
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
    let (mut left, _, _bound) = saved(&root.0, "Left");
    let (_, right_path, _bound) = saved(&root.0, "Right");
    let (mut right, mut right_bound) = Project::open_bound(&right_path).unwrap();
    let before = manifest_stamp(&right_path);
    assert!(left.rename_map(MapId(1), "Unrelated".into()));
    wrong_document(left.save_bound(&mut right_bound));
    assert_eq!(manifest_stamp(&right_path), before);
    assert_eq!(fs::read_dir(&right_path).unwrap().count(), 1);
    assert!(right.rename_map(MapId(1), "Reopened".into()));
    assert!(right
        .save_bound(&mut right_bound)
        .unwrap()
        .unsynced
        .is_none());
    assert_eq!(
        Project::open(&right_path).unwrap().maps()[&MapId(1)].name,
        "Reopened"
    );
}

#[test]
fn a_stale_model_cannot_borrow_a_fresh_binding_for_the_same_path() {
    let root = TestDir::new();
    let (mut current, path, mut current_bound) = saved(&root.0, "Walk");
    let (mut stale, mut stale_bound) = Project::open_bound(&path).unwrap();
    assert!(current.rename_map(MapId(1), "Current".into()));
    current.save_bound(&mut current_bound).unwrap();
    assert!(stale.rename_map(MapId(1), "Stale".into()));
    assert!(matches!(
        stale.save_bound(&mut stale_bound),
        Err(SaveError::Changed)
    ));

    let (mut reopened, mut fresh_bound) = Project::open_bound(&path).unwrap();
    let saved = manifest_stamp(&path);
    wrong_document(stale.save_bound(&mut fresh_bound));
    assert_eq!(manifest_stamp(&path), saved);
    assert_eq!(fs::read_dir(&path).unwrap().count(), 1);
    assert!(reopened.rename_map(MapId(1), "Current edit".into()));
    assert!(reopened
        .save_bound(&mut fresh_bound)
        .unwrap()
        .unsynced
        .is_none());
}

#[test]
fn one_document_saved_in_two_folders_keeps_a_valid_binding_to_each() {
    let root = TestDir::new();
    let (mut project, first, mut first_bound) = saved(&root.0, "First");
    let second = root.0.join("Second");
    fs::create_dir(&second).unwrap();
    let (mut second_bound, _) = project.save_as(&second, Found::Nothing).unwrap();
    assert!(project.rename_map(MapId(1), "First edit".into()));
    assert!(project
        .save_bound(&mut first_bound)
        .unwrap()
        .unsynced
        .is_none());
    assert!(project.rename_map(MapId(1), "Second edit".into()));
    assert!(project
        .save_bound(&mut second_bound)
        .unwrap()
        .unsynced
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
fn a_stale_cooperative_editor_cannot_save_over_a_newer_revision() {
    let root = TestDir::new();
    let (mut editor, directory, mut expected) = saved(&root.0, "Garden");
    let (mut other, mut stale) = Project::open_bound(&directory).unwrap();
    editor.rename_map(MapId(1), "Current".into());
    editor.save_bound(&mut expected).unwrap();
    let current = fs::read(directory.join("project.json")).unwrap();
    other.rename_map(MapId(1), "Stale".into());
    assert!(matches!(
        other.save_bound(&mut stale),
        Err(SaveError::Changed)
    ));
    assert_eq!(fs::read(directory.join("project.json")).unwrap(), current);
    assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
}

#[test]
fn a_bound_current_project_never_overwrites_an_earlier_version_that_appears() {
    for earlier in [
        include_bytes!("../fixtures/earlier-project.json").as_slice(),
        include_bytes!("../fixtures/project-v2.json").as_slice(),
    ] {
        let root = TestDir::new();
        let (mut editor, directory, mut binding) = saved(&root.0, "Current");
        assert!(editor.rename_map(MapId(1), "Edited".into()));
        fs::write(directory.join("project.json"), earlier).unwrap();
        let before = manifest_stamp(&directory);
        assert!(matches!(
            editor.save_bound(&mut binding),
            Err(SaveError::Changed)
        ));
        assert_eq!(manifest_stamp(&directory), before);
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
    }
}

#[test]
fn an_overlapping_cooperative_save_never_enters_the_write_phase() {
    let root = TestDir::new();
    let (mut project, directory, mut binding) = saved(&root.0, "Garden");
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
        project.save_bound(&mut binding),
        Err(SaveError::BeforeReplace(err)) if err.kind() == std::io::ErrorKind::WouldBlock
    ));
    assert_eq!(fs::read(file).unwrap(), saved);
    assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
}

#[test]
fn different_bytes_on_the_same_inode_and_timestamp_are_refused() {
    let root = TestDir::new();
    let (mut project, directory, mut binding) = saved(&root.0, "Garden");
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
        project.save_bound(&mut binding),
        Err(SaveError::Changed)
    ));
    assert_eq!(fs::read_to_string(path).unwrap(), exact);
    assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
}

#[test]
fn text_added_after_the_project_is_refused() {
    let root = TestDir::new();
    let (project, directory, mut binding) = saved(&root.0, "Garden");
    let path = directory.join("project.json");
    let mut outside = File::options().append(true).open(&path).unwrap();
    outside.write_all(b"\n").unwrap();
    let longer = fs::read(&path).unwrap();
    assert!(matches!(
        project.save_bound(&mut binding),
        Err(SaveError::Changed)
    ));
    assert_eq!(fs::read(path).unwrap(), longer);
}

#[test]
fn moving_the_identical_manifest_into_a_different_directory_does_not_preserve_binding() {
    let root = TestDir::new();
    let (project, directory, mut binding) = saved(&root.0, "Garden");
    let displaced = root.0.join("Displaced");
    fs::rename(&directory, &displaced).unwrap();
    fs::create_dir(&directory).unwrap();
    let held = displaced.join("project.json");
    let wrong = directory.join("project.json");
    let expected = fs::read(&held).unwrap();
    fs::rename(&held, &wrong).unwrap();
    assert!(matches!(
        project.save_bound(&mut binding),
        Err(SaveError::Changed)
    ));
    assert_eq!(fs::read_dir(displaced).unwrap().count(), 0);
    assert_eq!(fs::read(&wrong).unwrap(), expected);
    assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
}

#[test]
fn removed_replaced_or_unreadable_manifests_are_never_recreated() {
    let root = TestDir::new();
    for case in ["Missing", "Identical", "Symlink", "NonFile"] {
        let (project, directory, mut binding) = saved(&root.0, case);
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
            matches!(project.save_bound(&mut binding), Err(SaveError::Changed)),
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

#[test]
fn a_save_keeps_the_file_permissions_and_a_linked_folder() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let root = TestDir::new();
    let (_, directory, _) = saved(&root.0, "Garden");
    let manifest = directory.join("project.json");
    fs::set_permissions(&manifest, fs::Permissions::from_mode(0o640)).unwrap();
    let link = root.0.join("Link");
    symlink(&directory, &link).unwrap();
    let (mut project, mut binding) = Project::open_bound(&link).unwrap();
    for name in ["Once", "Twice"] {
        assert!(project.rename_map(MapId(1), name.into()));
        project.save_bound(&mut binding).unwrap();
        let mode = fs::metadata(&manifest).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o640, "{name}");
        assert_eq!(
            Project::open(&directory).unwrap().maps()[&MapId(1)].name,
            name
        );
    }
    assert_eq!(fs::read_link(&link).unwrap(), directory);
    // The link now leads to another folder with the same bytes.
    let (_, other, _) = saved(&root.0, "Other");
    fs::copy(&manifest, other.join("project.json")).unwrap();
    fs::remove_file(&link).unwrap();
    symlink(&other, &link).unwrap();
    assert!(matches!(
        project.save_bound(&mut binding),
        Err(SaveError::Changed)
    ));
}

/// Every state a folder can be in between the look and the save, whatever was agreed to.
#[test]
fn save_as_replaces_only_what_was_found() {
    use std::os::unix::fs::symlink;
    let root = TestDir::new();
    let other = |name: &str| {
        let mut project = demo();
        assert!(project.rename_map(MapId(1), name.into()));
        let folder = root.0.join(name);
        project.create_new(&folder).unwrap();
        fs::read(folder.join("project.json")).unwrap()
    };
    let (theirs, newer) = (other("Theirs"), other("Newer"));
    let damaged = &theirs[..theirs.len() / 2];
    let elsewhere = root.0.join("elsewhere.json");
    fs::write(&elsewhere, &theirs).unwrap();
    let put = |folder: &Path, state: &str| {
        let file = folder.join("project.json");
        if state == "no folder" {
            return;
        }
        fs::create_dir(folder).unwrap();
        match state {
            "no project" => {}
            "theirs" => fs::write(file, &theirs).unwrap(),
            "newer" => fs::write(file, &newer).unwrap(),
            "damaged" => fs::write(file, damaged).unwrap(),
            "damaged again" => fs::write(file, b"{").unwrap(),
            "earlier v1" => {
                fs::write(file, include_bytes!("../fixtures/earlier-project.json")).unwrap()
            }
            "earlier v2" => fs::write(file, include_bytes!("../fixtures/project-v2.json")).unwrap(),
            "link" => symlink(&elsewhere, file).unwrap(),
            "dead link" => symlink("nowhere", file).unwrap(),
            "folder" => fs::create_dir(file).unwrap(),
            _ => unreachable!(),
        }
    };
    let states = [
        "no folder",
        "no project",
        "theirs",
        "newer",
        "damaged",
        "damaged again",
        "earlier v1",
        "earlier v2",
        "link",
        "dead link",
        "folder",
    ];
    let mut tried = 0;
    for before in ["no folder", "no project", "theirs", "damaged"] {
        for after in states {
            let case = format!("{before}, then {after}");
            let folder = root.0.join(&case);
            put(&folder, before);
            let found = Found::look(&folder).unwrap();
            // Change it the way an editor or a file manager would: a new file, or a new folder.
            let _ = fs::remove_dir_all(&folder);
            put(&folder, after);
            let there = || {
                let meta = fs::symlink_metadata(folder.join("project.json")).ok()?;
                Some((
                    meta.ino(),
                    meta.file_type(),
                    fs::read(folder.join("project.json")).ok(),
                ))
            };
            let untouched = there();
            let result = demo().save_as(&folder, found);
            tried += 1;
            if matches!(before, "no folder" | "no project")
                && matches!(after, "no folder" | "no project")
            {
                result.unwrap_or_else(|err| panic!("{case}: {err}"));
                assert_eq!(
                    Project::open(&folder).unwrap().maps()[&MapId(1)].name,
                    "Walk"
                );
                continue;
            }
            assert!(matches!(result, Err(SaveError::Changed)), "{case}");
            assert_eq!(there(), untouched, "{case}");
            assert_eq!(folder.exists(), after != "no folder", "{case}");
            let files = fs::read_dir(&folder).map_or(0, Iterator::count);
            assert_eq!(files, usize::from(untouched.is_some()), "{case}");
        }
    }
    assert_eq!(tried, 44);
    assert_eq!(fs::read(elsewhere).unwrap(), theirs);
}

/// The same folder and the same bytes, but the file is another one or was written to in place.
#[test]
fn save_as_compares_the_file_and_not_only_its_bytes_or_its_name() {
    for damaged in [false, true] {
        let root = TestDir::new();
        let (_, directory, _) = saved(&root.0, "Garden");
        let path = directory.join("project.json");
        if damaged {
            fs::write(&path, b"{\"x\":").unwrap();
        }
        let bytes = fs::read(&path).unwrap();

        let found = Found::look(&directory).unwrap();
        fs::rename(&path, root.0.join("moved.json")).unwrap();
        fs::write(&path, &bytes).unwrap();
        let replaced = demo().save_as(&directory, found);
        assert!(matches!(replaced, Err(SaveError::Changed)));

        let found = Found::look(&directory).unwrap();
        let mut outside = File::options().append(true).open(&path).unwrap();
        outside.write_all(b" ").unwrap();
        let rewritten = demo().save_as(&directory, found);
        assert!(matches!(rewritten, Err(SaveError::Changed)));
        assert_eq!(fs::read(&path).unwrap(), [&bytes[..], b" "].concat());
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);

        // Asked again about what is there now, it saves.
        let found = Found::look(&directory).unwrap();
        let (_, report) = demo().save_as(&directory, found).unwrap();
        assert_eq!(report.kept.is_some(), damaged);
        if let Some(kept) = report.kept {
            assert_eq!(fs::read(kept).unwrap(), [&bytes[..], b" "].concat());
        }
        Project::open(&directory).unwrap();
    }
}

#[test]
fn save_as_refuses_a_busy_folder_and_leaves_it_alone() {
    let root = TestDir::new();
    let (_, taken, _) = saved(&root.0, "Taken");
    let damaged = root.0.join("Damaged");
    fs::create_dir(&damaged).unwrap();
    fs::write(damaged.join("project.json"), b"{").unwrap();
    let empty = root.0.join("Empty");
    fs::create_dir(&empty).unwrap();
    for folder in [taken, damaged, empty] {
        let files = || {
            fs::read_dir(&folder)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .map(|path| (path.clone(), fs::read(path).unwrap()))
                .collect::<Vec<_>>()
        };
        let before = files();
        let held = File::open(&folder).unwrap();
        held.try_lock().unwrap();
        let busy = demo().save_as(&folder, Found::look(&folder).unwrap());
        assert!(busy.unwrap_err().busy(), "{folder:?}");
        assert_eq!(files(), before);
        drop(held);
        demo()
            .save_as(&folder, Found::look(&folder).unwrap())
            .unwrap();
    }
}

#[test]
fn save_as_keeps_the_permissions_of_the_file_it_replaces() {
    use std::os::unix::fs::PermissionsExt;
    let root = TestDir::new();
    for (name, bytes) in [("Garden", None), ("Damaged", Some(b"{"))] {
        let (_, directory, _) = saved(&root.0, name);
        let manifest = directory.join("project.json");
        let mode = || fs::metadata(&manifest).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(), 0o600, "a new file is the user's own");
        if let Some(bytes) = bytes {
            fs::write(&manifest, bytes).unwrap();
        }
        fs::set_permissions(&manifest, fs::Permissions::from_mode(0o640)).unwrap();
        let found = Found::look(&directory).unwrap();
        demo().save_as(&directory, found).unwrap();
        assert_eq!(mode(), 0o640, "{name}");
    }
}
