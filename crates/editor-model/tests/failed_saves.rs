//! Saves in which one step fails: the disk is full, the new file can't be synced or renamed, or the
//! lock can't be had (#163). The system itself refuses each step, so the code needs no hook for it.
#![cfg(target_os = "linux")]

#[path = "../../../tests/common/mod.rs"]
mod common;

use bdrpg::project::Found;
use common::TestDir;
use editor_model::Session;
use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs, io, thread};

type Save<'a> = &'a mut (dyn FnMut() + Send);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Save,
    /// Save As over another project, or over a damaged file, after a Yes.
    Replace,
    ReplaceDamaged,
    /// Save As into a folder that isn't there yet.
    SaveAs,
    New,
}

/// Every file under `root` and what it holds, and every folder.
fn tree(root: &Path) -> BTreeMap<PathBuf, Option<String>> {
    let mut all = BTreeMap::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            all.extend(tree(&path));
            all.insert(path, None);
        } else {
            let held = fs::read_to_string(&path).unwrap();
            all.insert(path, Some(held));
        }
    }
    all
}

/// Saves in every way while `failing` has a step fail with `error`. The save must say so, change
/// nothing and leave the editor as it was, and then the same save must work. `copied` says whether
/// that step comes after the copy of a damaged file, which stays.
fn a_failed_save_changes_nothing(error: i32, copied: bool, failing: impl Fn(Save)) {
    let error = io::Error::from_raw_os_error(error).to_string();
    for way in [
        Way::Save,
        Way::Replace,
        Way::ReplaceDamaged,
        Way::SaveAs,
        Way::New,
    ] {
        let dir = TestDir::new();
        let [own, other] = ["own", "other"].map(|name| dir.0.join(name));
        let mut session = Session::create(&own).unwrap();
        assert!(session.rename_map(session.map_id(), "work"));
        match way {
            Way::Replace => drop(Session::create(&other).unwrap()),
            Way::ReplaceDamaged => {
                fs::create_dir(&other).unwrap();
                fs::write(other.join("project.json"), "{").unwrap();
            }
            Way::Save | Way::SaveAs | Way::New => {}
        }
        let mut before = tree(&dir.0);

        let save = |session: &mut Session, found| -> Result<(), Box<dyn Error + Send + Sync>> {
            match way {
                Way::Save => drop(session.save()?),
                Way::New => drop(Session::create(&other)?),
                _ => drop(session.save_as(&other, found)?),
            }
            Ok(())
        };
        let mut found = Some(Found::look(&other).unwrap());
        let mut said = None;
        failing(&mut || said = Some(save(&mut session, found.take().unwrap())));
        let Err(said) = said.unwrap() else {
            panic!("{way:?} says that it worked");
        };
        assert!(said.to_string().ends_with(&error), "{way:?}: {said}");
        if copied && way == Way::ReplaceDamaged {
            before.insert(other.join("project.unreadable-1.json"), Some("{".into()));
        }
        assert_eq!(tree(&dir.0), before, "{way:?}");
        assert!(session.unsaved(), "{way:?}");
        assert_eq!(session.directory(), own, "{way:?}");

        save(&mut session, Found::look(&other).unwrap()).unwrap();
        let (at, name) = match way {
            Way::Save => (&own, "work"),
            Way::New => (&other, "Map 1"),
            _ => (&other, "work"),
        };
        assert_eq!(Session::open(at, None).unwrap().map().name, name);
        assert_eq!(session.unsaved(), way == Way::New, "{way:?}");
    }
}

/// Runs `save` in a thread of its own, for which the system refuses all of these `calls`.
fn refusing(calls: &[libc::c_long], error: i32, save: Save) {
    let refuse = || {
        let [load, jump, answer] = [
            libc::BPF_LD | libc::BPF_W | libc::BPF_ABS,
            libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K,
            libc::BPF_RET | libc::BPF_K,
        ]
        .map(|code| code as u16);
        // SAFETY: these only make a filter. It holds for this thread alone, and the kernel copies
        // it before `prctl` returns.
        unsafe {
            // The first thing that a filter is given is the number of the call.
            let mut filter = vec![libc::BPF_STMT(load, 0)];
            for &call in calls {
                filter.push(libc::BPF_JUMP(jump, call as u32, 0, 1));
                filter.push(libc::BPF_STMT(
                    answer,
                    libc::SECCOMP_RET_ERRNO | error as u32,
                ));
            }
            filter.push(libc::BPF_STMT(answer, libc::SECCOMP_RET_ALLOW));
            let filter = libc::sock_fprog {
                len: filter.len() as u16,
                filter: filter.as_mut_ptr(),
            };
            // `prctl` reads every number after the first as this type.
            let [no, yes, by_filter]: [libc::c_ulong; 3] = [0, 1, libc::SECCOMP_MODE_FILTER.into()];
            // Without this, only root may set a filter.
            let set = libc::prctl(libc::PR_SET_NO_NEW_PRIVS, yes, no, no, no);
            assert_eq!(set, 0, "{}", io::Error::last_os_error());
            let set = libc::prctl(libc::PR_SET_SECCOMP, by_filter, &filter);
            assert_eq!(set, 0, "{}", io::Error::last_os_error());
        }
        save();
    };
    thread::scope(|scope| scope.spawn(refuse).join()).unwrap();
}

#[test]
fn a_full_disk_changes_nothing() {
    // A limit on the size of new files stands in for the disk: the first bytes fit, and the rest
    // doesn't. It holds for a whole process, so this test runs once more in one of its own.
    const ALONE: &str = "BDRPG_FULL_DISK_TEST";
    if env::var_os(ALONE).is_none() {
        let run = Command::new(env::current_exe().unwrap())
            .args(["--exact", "a_full_disk_changes_nothing"])
            .env(ALONE, "")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&run.stdout);
        let passed = run.status.success() && said.contains("1 passed");
        assert!(passed, "{}: {said}", run.status);
        return;
    }
    a_failed_save_changes_nothing(libc::EFBIG, true, |save| {
        let mut limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: plain calls with valid pointers. Without the first one, the limit would end the
        // process and not only fail the write.
        unsafe {
            libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
            assert_eq!(libc::getrlimit(libc::RLIMIT_FSIZE, &mut limit), 0);
            let full = libc::rlimit {
                rlim_cur: 64,
                ..limit
            };
            assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &full), 0);
            save();
            assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &limit), 0);
        }
    });
}

#[test]
fn a_disk_with_no_room_at_all_changes_nothing() {
    a_failed_save_changes_nothing(libc::ENOSPC, false, |save| {
        refusing(&[libc::SYS_write], libc::ENOSPC, save)
    });
}

#[test]
fn a_new_file_that_does_not_sync_changes_nothing() {
    a_failed_save_changes_nothing(libc::EIO, false, |save| {
        refusing(&[libc::SYS_fsync], libc::EIO, save)
    });
}

#[test]
fn a_rename_that_fails_changes_nothing() {
    a_failed_save_changes_nothing(libc::EIO, true, |save| {
        // The C library makes the older call where that will do.
        refusing(&[libc::SYS_renameat, libc::SYS_renameat2], libc::EIO, save)
    });
}

#[test]
fn a_lock_that_the_system_cannot_give_changes_nothing() {
    // The second is what a file system without locks says.
    for error in [libc::ENOLCK, libc::EOPNOTSUPP] {
        a_failed_save_changes_nothing(error, false, |save| {
            refusing(&[libc::SYS_flock], error, save)
        });
    }
}
