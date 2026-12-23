use super::common::TestDir;
use super::*;
use std::sync::Barrier;
use std::thread;

#[test]
fn failed_encoder_leaves_previous_file_intact_and_retry_replaces_it() {
    let dir = TestDir::new();
    let path = dir.0.join("archive.json");
    save_atomic(&path, |out| out.write_all(b"old")).unwrap();
    let failed = save_atomic(&path, |out| {
        out.write_all(b"partial")?;
        assert_eq!(fs::read(&path)?, b"old");
        Err(io::Error::other("injected encoding failure"))
    });
    assert!(failed.is_err());
    assert_eq!(fs::read(&path).unwrap(), b"old");
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    save_atomic(&path, |out| out.write_all(b"new")).unwrap();
    assert_eq!(fs::read(path).unwrap(), b"new");
}

#[test]
fn racing_saves_publish_a_whole_revision() {
    let dir = TestDir::new();
    let path = dir.0.join("project.json");
    let rendezvous = Barrier::new(2);
    thread::scope(|s| {
        for marker in *b"ab" {
            let (path, rendezvous) = (&path, &rendezvous);
            s.spawn(move || {
                save_atomic(path, |out| {
                    out.write_all(&[marker; 4096])?;
                    rendezvous.wait();
                    out.write_all(&[marker; 4096])
                })
                .unwrap();
            });
        }
    });
    let bytes = fs::read(path).unwrap();
    assert!(bytes == [b'a'; 8192] || bytes == [b'b'; 8192]);
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
}

#[test]
fn directory_destination_is_rejected_and_preserved() {
    let dir = TestDir::new();
    let path = dir.0.join("occupied");
    fs::create_dir(&path).unwrap();
    let refused = save_atomic(&path, |out| out.write_all(b"project"));
    assert!(refused.is_err());
    assert!(path.is_dir());
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn saving_through_a_symlink_keeps_the_link_and_its_target() {
    use std::os::unix::fs::symlink;
    let dir = TestDir::new();
    let original = dir.0.join("project.json");
    let alias = dir.0.join("alias.json");
    fs::write(&original, b"prior revision").unwrap();
    symlink(&original, &alias).unwrap();
    let result = save_atomic(&alias, |out| out.write_all(b"new revision"));
    assert!(result.is_err());
    assert_eq!(fs::read_link(&alias).unwrap(), original);
    assert_eq!(fs::read(&original).unwrap(), b"prior revision");
}

/// Filesystems such as FAT have no hard links.
#[cfg(target_os = "linux")]
mod without_hard_links {
    use super::*;

    fn no_hard_links(_: &Path, _: &Path) -> io::Result<()> {
        Err(io::Error::from_raw_os_error(libc::EPERM))
    }

    fn names(dir: &Path) -> Vec<std::ffi::OsString> {
        fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect()
    }

    #[test]
    fn snapshot_without_hard_links_is_renamed_into_place() {
        let dir = TestDir::new();
        let path = dir.0.join("project.unreadable-1.json");
        publish(&path, |out| out.write_all(b"original"), Some(no_hard_links)).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"original");
        assert_eq!(names(&dir.0), ["project.unreadable-1.json"]);
    }

    #[test]
    fn a_failed_fallback_reports_the_link_error() {
        fn link_fails_after_losing_the_staged_file(from: &Path, _: &Path) -> io::Result<()> {
            fs::remove_file(from)?;
            no_hard_links(from, from)
        }
        let dir = TestDir::new();
        let path = dir.0.join("project.unreadable-1.json");
        let result = publish(
            &path,
            |out| out.write_all(b"original"),
            Some(link_fails_after_losing_the_staged_file),
        );
        let Err(err) = result else {
            panic!("save did not fail");
        };
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
        assert!(names(&dir.0).is_empty());
    }

    #[test]
    fn snapshot_without_hard_links_never_replaces_an_existing_file() {
        for existing in [&b"original"[..], b"other"] {
            let dir = TestDir::new();
            let path = dir.0.join("project.unreadable-1.json");
            fs::write(&path, existing).unwrap();
            let result = publish(&path, |out| out.write_all(b"original"), Some(no_hard_links));
            let Err(err) = result else {
                panic!("existing sidecar was not refused");
            };
            assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
            assert_eq!(fs::read(&path).unwrap(), existing);
            assert_eq!(names(&dir.0), ["project.unreadable-1.json"]);
        }
    }
}

#[test]
fn a_change_during_a_save_leaves_the_outside_file_alone() {
    let dir = TestDir::new();
    let path = dir.0.join("project.json");
    fs::write(&path, b"opened").unwrap();
    let owner = std::sync::Arc::new(());
    let mut binding = binding::Binding::open(&dir.0, &owner, || {
        Ok((File::open(&path)?, fs::read(&path)?))
    })
    .unwrap();
    let refused = binding.save(&owner, || {
        fs::write(&path, b"outside")?;
        Ok(b"edited".into())
    });
    assert!(matches!(refused, Err(SaveError::Changed)));
    assert_eq!(fs::read(path).unwrap(), b"outside");
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
}

fn published(directory: &Path) -> Result<((), SaveReport), SaveError> {
    fs::write(directory.join("project.json"), b"project").unwrap();
    Ok(((), SaveReport::default()))
}

#[test]
fn a_folder_made_for_a_save_is_synced_into_its_parent() {
    let dir = TestDir::new();
    let project = dir.0.join("project");
    let refuse = |path: &Path| Err(io::Error::other(path.display().to_string()));
    let ((), report) = in_folder(&project, false, refuse, || published(&project)).unwrap();
    let unsynced = report.unsynced.expect("the parent did not sync");
    assert_eq!(unsynced.to_string(), dir.0.display().to_string());
    assert_eq!(fs::read(project.join("project.json")).unwrap(), b"project");

    // The folder is there now, so its parent has nothing new to sync.
    let ((), report) = in_folder(&project, false, refuse, || published(&project)).unwrap();
    assert!(report.unsynced.is_none());
}

#[test]
fn a_failed_save_removes_only_the_folder_it_made() {
    let dir = TestDir::new();
    let project = dir.0.join("project");
    let fail = || Err::<((), _), _>(SaveError::BeforeReplace(io::Error::other("disk full")));
    for made in [false, true] {
        if made {
            fs::create_dir(&project).unwrap();
        }
        in_folder(&project, false, sync_folder, fail).unwrap_err();
        assert_eq!(project.exists(), made);
    }
    // A sidecar was kept before the save failed.
    fs::remove_dir(&project).unwrap();
    let late = in_folder(&project, false, sync_folder, || {
        published(&project)?;
        fail()
    });
    late.unwrap_err();
    assert!(project.join("project.json").exists());
}
