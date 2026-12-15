//! Executable-local Linux fault controls for one disposable, new project at a time.
use bdrpg::dungeon::Dungeon;
use bdrpg::project::{CopySaveError, MapId, Project};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;

static SYNC_FAILURE: AtomicUsize = AtomicUsize::new(0);
static SYNCS: AtomicUsize = AtomicUsize::new(0);
static WRITE_FAILURE: AtomicUsize = AtomicUsize::new(0);
static RENAME_FAILURE: AtomicUsize = AtomicUsize::new(0);
static LATE_EDIT: Mutex<Option<PathBuf>> = Mutex::new(None);

extern "C" {
    fn __errno_location() -> *mut i32;
    fn __real_fsync(fd: i32) -> i32;
    fn __real_write(fd: i32, ptr: *const u8, count: usize) -> isize;
    fn __real_renameat(a: i32, b: *const i8, c: i32, d: *const i8) -> i32;
}

#[no_mangle]
unsafe extern "C" fn __wrap_fsync(fd: i32) -> i32 {
    if let Some(path) = LATE_EDIT.lock().unwrap().take() {
        fs::write(path, b"changed by a separate writer").unwrap();
    }
    if SYNCS.fetch_add(1, SeqCst) + 1 == SYNC_FAILURE.load(SeqCst) {
        *__errno_location() = 5; // EIO
        return -1;
    }
    __real_fsync(fd)
}

#[no_mangle]
unsafe extern "C" fn __wrap_write(fd: i32, ptr: *const u8, count: usize) -> isize {
    if WRITE_FAILURE.swap(0, SeqCst) != 0 {
        *__errno_location() = 28; // ENOSPC
        return -1;
    }
    __real_write(fd, ptr, count)
}

#[no_mangle]
unsafe extern "C" fn __wrap_renameat(a: i32, b: *const i8, c: i32, d: *const i8) -> i32 {
    if RENAME_FAILURE.swap(0, SeqCst) != 0 {
        *__errno_location() = 5;
        return -1;
    }
    __real_renameat(a, b, c, d)
}

fn project() -> Project {
    let mut project = Project::default();
    project
        .add_map("Before".into(), Dungeon::default())
        .unwrap();
    project
}

fn main() {
    let arg = std::env::args_os().nth(1).unwrap();
    let root = Path::new(&arg);
    fs::create_dir(root).unwrap();

    let dir = root.join("new-copy-with-warning");
    SYNCS.store(0, SeqCst);
    SYNC_FAILURE.store(3, SeqCst);
    let mut initial = project();
    let (mut binding, warning) = initial.create_graded_copy(&dir).unwrap();
    assert_eq!(warning.unwrap().raw_os_error(), Some(5));
    SYNC_FAILURE.store(0, SeqCst);
    initial.rename_map(MapId(1), "Visible copy".into());
    initial.save_inside_copy(&mut binding).unwrap();
    assert_eq!(
        Project::open(&dir).unwrap().maps()[&MapId(1)].name,
        "Visible copy"
    );
    println!("initial parent sync failure: complete copy reported with usable binding");

    for case in [
        "write",
        "file-sync",
        "publish",
        "late-writer",
        "directory-sync",
    ] {
        let dir = root.join(case);
        let mut project = project();
        let (mut bound, warning) = project.create_graded_copy(&dir).unwrap();
        assert!(warning.is_none());
        let path = dir.join("project.json");
        let before = fs::read(&path).unwrap();
        project.rename_map(MapId(1), "Revised".into());
        SYNCS.store(0, SeqCst);
        match case {
            "write" => WRITE_FAILURE.store(1, SeqCst),
            "file-sync" => SYNC_FAILURE.store(1, SeqCst),
            "publish" => RENAME_FAILURE.store(1, SeqCst),
            "late-writer" => *LATE_EDIT.lock().unwrap() = Some(path.clone()),
            "directory-sync" => SYNC_FAILURE.store(2, SeqCst),
            _ => unreachable!(),
        };
        let outcome = project.save_inside_copy(&mut bound);
        SYNC_FAILURE.store(0, SeqCst);
        assert_eq!(WRITE_FAILURE.load(SeqCst), 0);
        assert_eq!(RENAME_FAILURE.load(SeqCst), 0);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        match case {
            "late-writer" => {
                assert!(matches!(outcome, Err(CopySaveError::Changed)));
                assert_eq!(fs::read(&path).unwrap(), b"changed by a separate writer");
            }
            "directory-sync" => {
                assert_eq!(outcome.unwrap().unwrap().raw_os_error(), Some(5));
                assert_eq!(
                    Project::open(&dir).unwrap().maps()[&MapId(1)].name,
                    "Revised"
                );
                project.rename_map(MapId(1), "Next revision".into());
                assert!(project.save_inside_copy(&mut bound).unwrap().is_none());
                assert_eq!(
                    Project::open(&dir).unwrap().maps()[&MapId(1)].name,
                    "Next revision"
                );
            }
            _ => {
                assert!(matches!(outcome, Err(CopySaveError::NotSaved(e))
                  if e.raw_os_error() == Some(if case == "write" {28} else {5})));
                assert_eq!(fs::read(&path).unwrap(), before);
            }
        }
        println!("{case}: expected status, bytes and staging cleanup");
    }
}
