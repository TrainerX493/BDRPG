#![cfg(not(target_family = "wasm"))]

use bdrpg::storage::{save_atomic, SaveError};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Barrier;
use std::thread;

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("bdrpg-storage-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => panic!("cannot create test directory: {err}"),
            }
        }
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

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
    assert!(matches!(failed, Err(SaveError::BeforeReplace(_))));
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
    let error = save_atomic(&path, |out| out.write_all(b"project")).unwrap_err();
    assert!(matches!(error, SaveError::BeforeReplace(_)));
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
    assert!(matches!(result, Err(SaveError::BeforeReplace(_))));
    assert_eq!(fs::read_link(&alias).unwrap(), original);
    assert_eq!(fs::read(&original).unwrap(), b"prior revision");
}
