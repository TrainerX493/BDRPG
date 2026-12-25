use super::binding::{replace, Baseline, Binding};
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
    let baseline = Baseline::read(&dir.0, || Ok((File::open(&path)?, fs::read(&path)?))).unwrap();
    let mut binding = Binding::new(&dir.0, &owner, baseline);
    let refused = binding.save(&owner, || {
        fs::write(&path, b"outside")?;
        Ok(b"edited".into())
    });
    assert!(matches!(refused, Err(SaveError::Changed)));
    assert_eq!(fs::read(path).unwrap(), b"outside");
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
}

#[test]
fn a_file_that_appears_during_a_save_is_left_alone() {
    let dir = TestDir::new();
    let path = dir.0.join("project.json");
    let refused = replace(&dir.0, None, |_| {
        fs::write(&path, b"outside")?;
        Ok(b"new".into())
    });
    assert!(matches!(refused, Err(SaveError::Changed)));
    assert_eq!(fs::read(path).unwrap(), b"outside");
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
}

/// A program that ignores the lock creates the file in the last instant, right before the rename.
#[cfg(target_os = "linux")]
#[test]
fn a_file_that_appears_after_the_last_check_is_left_alone() {
    use crate::project::{Found, Project};
    for folder_exists in [true, false] {
        let dir = TestDir::new();
        let folder = dir.0.join("project");
        let path = folder.join("project.json");
        if folder_exists {
            fs::create_dir(&folder).unwrap();
        }
        binding::hooks::before_rename({
            let path = path.clone();
            move || fs::write(path, b"outside").unwrap()
        });
        let refused = Project::default().save_as(&folder, Found::Nothing);
        assert!(matches!(refused, Err(SaveError::Changed)));
        assert_eq!(fs::read(path).unwrap(), b"outside");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
    }
}

/// NFS and others can't refuse an existing file in the rename. A save still creates the file
/// there, and its own checks refuse what they see.
#[cfg(target_os = "linux")]
#[test]
fn a_file_is_created_without_help_from_the_file_system() {
    use binding::hooks::fail_create;
    for errno in [libc::EINVAL, libc::ENOSYS, libc::EOPNOTSUPP] {
        fail_create(Some(errno));
        let dir = TestDir::new();
        let path = dir.0.join("project.json");
        std::os::unix::fs::symlink("nowhere", &path).unwrap();
        let refused = replace(&dir.0, None, |_| Ok(b"new".into()));
        assert!(matches!(refused, Err(SaveError::Changed)), "a dead link");
        assert_eq!(fs::read_link(&path).unwrap(), Path::new("nowhere"));
        fs::remove_file(&path).unwrap();

        let refused = replace(&dir.0, None, |_| {
            fs::write(&path, b"outside")?;
            Ok(b"new".into())
        });
        assert!(matches!(refused, Err(SaveError::Changed)));
        assert_eq!(fs::read(&path).unwrap(), b"outside");
        fs::remove_file(&path).unwrap();

        replace(&dir.0, None, |_| Ok(b"new".into())).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    }

    // Any other error is the save's own, and nothing is written.
    let dir = TestDir::new();
    fail_create(Some(libc::EIO));
    let failed = replace(&dir.0, None, |_| Ok(b"new".into()));
    fail_create(None);
    assert!(
        matches!(failed, Err(SaveError::BeforeReplace(err)) if err.raw_os_error() == Some(libc::EIO))
    );
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 0);
}

/// Another program saves into the empty folder during a save, or puts a link to nothing there, and
/// swaps that folder away. It is swapped back while the last check runs, after that has looked at
/// the path. The file was in the locked folder all along, so the check finds it, even where the
/// rename can't refuse it.
#[cfg(target_os = "linux")]
#[test]
fn a_folder_swapped_away_and_back_hides_no_file() {
    use binding::hooks::{before_look_in_folder, before_prepare, fail_create};
    for link in [false, true] {
        let dir = TestDir::new();
        let [folder, other, spare] = ["project", "other", "spare"].map(|name| dir.0.join(name));
        fs::create_dir(&folder).unwrap();
        fs::create_dir(&other).unwrap();
        let path = folder.join("project.json");
        let swap = move || {
            fs::rename(&folder, &spare).unwrap();
            fs::rename(&other, &folder).unwrap();
            fs::rename(&spare, &other).unwrap();
        };
        before_prepare({
            let path = path.clone();
            move || {
                if link {
                    std::os::unix::fs::symlink("nothing", path).unwrap();
                } else {
                    fs::write(path, b"outside").unwrap();
                }
                swap();
                before_look_in_folder(swap);
            }
        });
        fail_create(Some(libc::EINVAL));
        let refused = replace(path.parent().unwrap(), None, |_| Ok(b"new".into()));
        fail_create(None);
        assert!(matches!(refused, Err(SaveError::Changed)), "link: {link}");
        if link {
            assert_eq!(fs::read_link(path).unwrap(), Path::new("nothing"));
        } else {
            assert_eq!(fs::read(path).unwrap(), b"outside");
        }
    }
}

/// The new file is whole on the disk before it takes the name, and the name is synced after.
#[cfg(target_os = "linux")]
#[test]
fn a_save_syncs_the_file_before_the_rename_and_the_folder_after() {
    use std::cell::RefCell;
    use std::rc::Rc;
    for old in [None, Some(b"old".to_vec())] {
        let dir = TestDir::new();
        let path = dir.0.join("project.json");
        let expected = old.as_ref().map(|bytes| {
            fs::write(&path, bytes).unwrap();
            Baseline::read(&dir.0, || Ok((File::open(&path)?, bytes.clone()))).unwrap()
        });
        let synced = Rc::new(RefCell::new(Vec::new()));
        binding::hooks::on_sync({
            let (synced, path) = (synced.clone(), path.clone());
            move |file| {
                let meta = file.metadata().unwrap();
                let size = meta.is_file().then_some(meta.len());
                synced.borrow_mut().push((size, fs::read(&path).ok()));
                Ok(())
            }
        });
        replace(&dir.0, expected.as_ref(), |_| Ok(b"whole".into())).unwrap();
        // What was synced, a file with its size or a folder, and what project.json held by then.
        let whole = Some(b"whole".to_vec());
        assert_eq!(synced.take(), [(Some(5), old), (None, whole)]);
    }
}

/// Another program writes the file while the new one is being synced. The last check comes after
/// that, so it finds this, even where the rename can't refuse an existing file.
#[cfg(target_os = "linux")]
#[test]
fn a_change_while_the_new_file_is_synced_is_noticed() {
    use binding::hooks::{fail_create, on_sync};
    for old in [None, Some("old")] {
        let dir = TestDir::new();
        let path = dir.0.join("project.json");
        let expected = old.map(|bytes| {
            fs::write(&path, bytes).unwrap();
            Baseline::read(&dir.0, || Ok((File::open(&path)?, bytes.into()))).unwrap()
        });
        on_sync({
            let path = path.clone();
            move |_| fs::write(&path, "outside")
        });
        fail_create(Some(libc::EINVAL));
        let refused = replace(&dir.0, expected.as_ref(), |_| Ok(b"new".into()));
        fail_create(None);
        on_sync(|_| Ok(()));
        assert!(matches!(refused, Err(SaveError::Changed)), "{old:?}");
        assert_eq!(fs::read(&path).unwrap(), b"outside");
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    }
}

/// The rename is done by then, so the save worked, and it says what the disk may not have yet.
#[cfg(target_os = "linux")]
#[test]
fn a_save_whose_folder_does_not_sync_worked_and_says_so() {
    use binding::hooks::on_sync;
    for old in [None, Some("old")] {
        let dir = TestDir::new();
        let path = dir.0.join("project.json");
        let expected = old.map(|bytes| {
            fs::write(&path, bytes).unwrap();
            Baseline::read(&dir.0, || Ok((File::open(&path)?, bytes.into()))).unwrap()
        });
        on_sync(|file| match file.metadata()?.is_dir() {
            true => Err(io::Error::from_raw_os_error(libc::EIO)),
            false => Ok(()),
        });
        let saved = replace(&dir.0, expected.as_ref(), |_| Ok(b"new".into()));
        on_sync(|_| Ok(()));
        let (_, unsynced) = saved.unwrap();
        assert_eq!(unsynced.unwrap().raw_os_error(), Some(libc::EIO));
        assert_eq!(fs::read(&path).unwrap(), b"new");
    }
}

/// A save that first moved the old file aside, or deleted it, would leave no project if it ended
/// there. The system tells which files in the folder were moved away, deleted or written.
#[cfg(target_os = "linux")]
#[test]
fn the_old_file_stays_in_place_until_the_rename() {
    use std::io::Read;
    use std::os::fd::FromRawFd;
    let dir = TestDir::new();
    let path = dir.0.join("project.json");
    fs::write(&path, b"old").unwrap();
    let old = Baseline::read(&dir.0, || Ok((File::open(&path)?, b"old".into()))).unwrap();
    let folder = std::ffi::CString::new(dir.0.to_str().unwrap()).unwrap();
    let away = libc::IN_MOVED_FROM | libc::IN_DELETE | libc::IN_MODIFY;
    // SAFETY: the name lives through the call, and nothing else owns the new FD.
    let mut events = unsafe {
        let fd = libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK);
        assert!(fd >= 0, "{}", io::Error::last_os_error());
        let watched = libc::inotify_add_watch(fd, folder.as_ptr(), away);
        assert!(watched >= 0, "{}", io::Error::last_os_error());
        File::from_raw_fd(fd)
    };
    replace(&dir.0, Some(&old), |_| Ok(b"new".into())).unwrap();
    let mut told = [0; 4096];
    let len = events.read(&mut told).unwrap();
    let names = String::from_utf8_lossy(&told[..len]);
    assert!(names.contains(".bdrpg-save-"), "{names:?}");
    assert!(!names.contains("project.json"), "{names:?}");
}

/// The copy of an unreadable file must be on the disk before that file is replaced.
#[cfg(target_os = "linux")]
#[test]
fn a_copy_that_does_not_sync_stops_the_save() {
    use crate::project::{Found, Project};
    use std::cell::Cell;
    use std::rc::Rc;
    // A copy that isn't on the disk goes again. One whose folder isn't stays, whole.
    for (failing, left) in [(1, None), (2, Some(b"{".to_vec()))] {
        let dir = TestDir::new();
        let path = dir.0.join("project.json");
        fs::write(&path, b"{").unwrap();
        let found = Found::look(&dir.0).unwrap();
        // First the copy itself is synced, and then its folder.
        let syncs = Rc::new(Cell::new(0));
        binding::hooks::on_sync({
            let syncs = syncs.clone();
            move |_| {
                syncs.set(syncs.get() + 1);
                match syncs.get() == failing {
                    true => Err(io::Error::from_raw_os_error(libc::EIO)),
                    false => Ok(()),
                }
            }
        });
        let refused = Project::default().save_as(&dir.0, found);
        assert!(
            matches!(refused, Err(SaveError::BeforeReplace(err)) if err.raw_os_error() == Some(libc::EIO))
        );
        assert_eq!(syncs.get(), failing, "nothing follows");
        assert_eq!(fs::read(&path).unwrap(), b"{");
        let files = 1 + usize::from(left.is_some());
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), files);
        let copy = dir.0.join("project.unreadable-1.json");
        assert_eq!(fs::read(copy).ok(), left);
    }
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

#[test]
fn a_folder_that_another_program_is_saving_in_stays() {
    let dir = TestDir::new();
    let project = dir.0.join("project");
    let busy = in_folder(&project, false, sync_folder, || {
        let err = io::ErrorKind::WouldBlock.into();
        Err::<((), _), _>(SaveError::BeforeReplace(err))
    });
    assert!(busy.unwrap_err().busy());
    assert!(project.is_dir());
}

/// Two editors and one folder. The first is stopped at the worst moment, right before its rename.
#[cfg(target_os = "linux")]
mod two_editors {
    use super::*;
    use crate::dungeon::Dungeon;
    use crate::project::{Found, MapId, Project};
    use std::cell::RefCell;
    use std::rc::Rc;

    type Outcome = Result<(), SaveError>;

    fn project(name: &str) -> Project {
        let mut project = Project::default();
        project.add_map(name.into(), Dungeon::default()).unwrap();
        project
    }

    fn name(folder: &Path) -> String {
        Project::open(folder).unwrap().maps()[&MapId(1)]
            .name
            .clone()
    }

    /// Open the project, rename its map and save it in place.
    fn save(folder: &Path, name: &str) -> Outcome {
        let (mut project, mut binding) = Project::open_bound(folder).unwrap();
        assert!(project.rename_map(MapId(1), name.into()));
        project.save_bound(&mut binding).map(drop)
    }

    /// Agree to replace whatever is there.
    fn save_as(folder: &Path, name: &str) -> Outcome {
        let found = Found::look(folder).unwrap();
        project(name).save_as(folder, found).map(drop)
    }

    fn save_as_new(folder: &Path, name: &str) -> Outcome {
        project(name).save_as(folder, Found::Nothing).map(drop)
    }

    fn save_without_asking(folder: &Path, name: &str) -> Outcome {
        project(name).save(folder).map(drop)
    }

    fn create_new(folder: &Path, name: &str) -> Outcome {
        project(name).create_new(folder).map(drop)
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Holds {
        NoFolder,
        NoFile,
        Whole,
        Damaged,
    }

    #[test]
    fn no_save_lands_between_another_ones_last_check_and_its_rename() {
        use Holds::*;
        type Save = fn(&Path, &str) -> Outcome;
        let firsts: [(&str, Save, &[Holds]); 5] = [
            ("Save", save, &[Whole]),
            ("Save As", save_as, &[NoFolder, NoFile, Whole, Damaged]),
            ("New", save_as_new, &[NoFolder, NoFile]),
            ("save", save_without_asking, &[NoFile, Whole]),
            ("create_new", create_new, &[NoFolder]),
        ];
        let seconds: [(&str, Save, &[Holds]); 4] = [
            ("Save", save, &[Whole]),
            ("Save As", save_as, &[NoFolder, NoFile, Whole, Damaged]),
            ("New", save_as_new, &[NoFolder, NoFile, Whole, Damaged]),
            ("save", save_without_asking, &[NoFolder, NoFile, Whole]),
        ];
        let mut tried = 0;
        for (first, save_first, states) in firsts {
            for &state in states {
                for (second, save_second, allowed) in seconds {
                    if !allowed.contains(&state) {
                        continue;
                    }
                    let case = format!("{second} during {first}, {state:?}");
                    let dir = TestDir::new();
                    let folder = dir.0.join("shared");
                    let file = folder.join("project.json");
                    if state != NoFolder {
                        fs::create_dir(&folder).unwrap();
                    }
                    match state {
                        Whole => project("Old").save(&folder).map(drop).unwrap(),
                        Damaged => fs::write(&file, b"{").unwrap(),
                        NoFolder | NoFile => {}
                    }
                    let outcome = Rc::new(RefCell::new(None));
                    binding::hooks::before_rename({
                        let (outcome, folder) = (outcome.clone(), folder.clone());
                        move || *outcome.borrow_mut() = Some(save_second(&folder, "Second"))
                    });
                    save_first(&folder, "First").unwrap_or_else(|err| panic!("{case}: {err}"));
                    let refused = outcome.take().expect("the save never reached its rename");
                    assert!(
                        matches!(&refused, Err(err) if err.busy()),
                        "{case}: {refused:?}"
                    );
                    assert_eq!(name(&folder), "First", "{case}");
                    let files = fs::read_dir(&folder).unwrap().count();
                    assert_eq!(files, 1 + usize::from(state == Damaged), "{case}");

                    // The folder is free again, and the second editor can now see the first's work.
                    save(&folder, "Second").unwrap_or_else(|err| panic!("{case}: {err}"));
                    assert_eq!(name(&folder), "Second", "{case}");
                    tried += 1;
                }
            }
        }
        assert_eq!(tried, 32);
    }

    /// The new file and any staged one stay out of a folder that was moved away during the save.
    #[test]
    fn a_folder_moved_during_a_save_gets_nothing() {
        for state in [Holds::NoFile, Holds::Whole] {
            let dir = TestDir::new();
            let (folder, moved) = (dir.0.join("project"), dir.0.join("moved"));
            fs::create_dir(&folder).unwrap();
            let path = folder.join("project.json");
            let mut files = 0;
            if state == Holds::Whole {
                fs::write(&path, b"old").unwrap();
                files = 1;
            }
            let old = (files == 1).then(|| {
                Baseline::read(&folder, || Ok((File::open(&path)?, fs::read(&path)?))).unwrap()
            });
            let refused = replace(&folder, old.as_ref(), |_| {
                fs::rename(&folder, &moved)?;
                Ok(b"new".into())
            });
            assert!(matches!(refused, Err(SaveError::Changed)), "{state:?}");
            assert!(!folder.exists(), "{state:?}");
            assert_eq!(fs::read_dir(&moved).unwrap().count(), files, "{state:?}");
            if state == Holds::Whole {
                assert_eq!(fs::read(moved.join("project.json")).unwrap(), b"old");
            }
        }
    }

    /// A copy that a save keeps stays in the folder it locked, even if another program moves that
    /// folder away and back in the meantime.
    #[test]
    fn a_kept_copy_stays_in_the_locked_folder() {
        let dir = TestDir::new();
        let [folder, moved, other] = ["project", "moved", "other"].map(|name| dir.0.join(name));
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("project.json"), b"{").unwrap();
        let found = Found::look(&folder).unwrap();
        binding::hooks::before_prepare({
            let (folder, moved) = (folder.clone(), moved.clone());
            move || {
                fs::rename(&folder, &moved).unwrap();
                fs::create_dir(&folder).unwrap();
            }
        });
        // The first folder to be synced is the copy's, once the copy is in it.
        binding::hooks::on_sync({
            let (folder, other) = (folder.clone(), other.clone());
            move |file| {
                if file.metadata()?.is_dir() && moved.exists() {
                    fs::rename(&folder, &other)?;
                    fs::rename(&moved, &folder)?;
                }
                Ok(())
            }
        });
        let (_, report) = project("New").save_as(&folder, found).unwrap();
        assert_eq!(fs::read_dir(&other).unwrap().count(), 0);
        assert_eq!(fs::read(report.kept.unwrap()).unwrap(), b"{");
        assert_eq!(name(&folder), "New");
    }
}
