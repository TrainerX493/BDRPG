#![cfg(not(target_family = "wasm"))]

mod common;

use bdrpg::storage::{create_project, CreateError};
use common::TestDir;
use std::{fs, io};

#[cfg(target_os = "linux")]
#[test]
fn only_a_complete_project_appears_at_the_new_name() {
    let parent = TestDir::new();
    let project = parent.0.join("Garden");
    create_project(&project, |out| {
        out.write_all(br#"{"maps":["#)?;
        assert!(!project.try_exists()?);
        out.write_all(br#""Atrium"]}"#)
    })
    .unwrap();

    assert_eq!(
        fs::read(project.join("project.json")).unwrap(),
        br#"{"maps":["Atrium"]}"#
    );
    assert_eq!(fs::read_dir(&project).unwrap().count(), 1);
    assert_eq!(fs::read_dir(&parent.0).unwrap().count(), 1);
}

#[cfg(target_os = "linux")]
#[test]
fn refuses_paths_that_fit_the_folder_but_not_its_manifest() {
    let parent = TestDir::new();
    let name = "Garden";
    let short_len = parent.0.as_os_str().len() + name.len() + 1;
    let padding = "./".repeat((libc::PATH_MAX as usize - short_len - 2) / 2);
    let directory = parent.0.join(format!("{padding}{name}"));
    assert_eq!(
        fs::symlink_metadata(&directory).unwrap_err().kind(),
        io::ErrorKind::NotFound
    );
    assert_eq!(
        fs::symlink_metadata(directory.join("project.json"))
            .unwrap_err()
            .raw_os_error(),
        Some(libc::ENAMETOOLONG)
    );

    let result = create_project(&directory, |out| out.write_all(b"{}"));
    assert!(matches!(
        result,
        Err(CreateError::NotCreated(err)) if err.raw_os_error() == Some(libc::ENAMETOOLONG)
    ));
    assert_eq!(fs::read_dir(&parent.0).unwrap().count(), 0);
}

#[cfg(target_os = "linux")]
#[test]
fn refuses_occupied_names_before_encoding_even_for_dangling_links() {
    let parent = TestDir::new();
    let empty = parent.0.join("empty");
    let file = parent.0.join("file");
    let link = parent.0.join("link");
    fs::create_dir(&empty).unwrap();
    fs::File::create_new(&file).unwrap();
    std::os::unix::fs::symlink("absent", &link).unwrap();

    for path in [&empty, &file, &link] {
        let result = create_project(path, |_| panic!("destination was already occupied"));
        assert!(matches!(
            result,
            Err(CreateError::NotCreated(err)) if err.kind() == io::ErrorKind::AlreadyExists
        ));
    }
    assert_eq!(fs::read_dir(empty).unwrap().count(), 0);
    assert_eq!(fs::read(file).unwrap(), b"");
    assert_eq!(fs::read_link(link).unwrap(), std::path::Path::new("absent"));
    assert_eq!(fs::read_dir(&parent.0).unwrap().count(), 3);
}

#[cfg(target_os = "linux")]
#[test]
fn failed_encoding_leaves_no_project_or_staging_files() {
    let parent = TestDir::new();
    let result = create_project(&parent.0.join("Garden"), |out| {
        out.write_all(b"{")?;
        Err(io::Error::other("encoding stopped"))
    });
    assert!(matches!(
        result,
        Err(CreateError::NotCreated(err)) if err.to_string() == "encoding stopped"
    ));
    assert_eq!(fs::read_dir(&parent.0).unwrap().count(), 0);
}

#[cfg(target_os = "linux")]
#[test]
fn refuses_an_empty_folder_created_during_encoding() {
    let parent = TestDir::new();
    let project = parent.0.join("Garden");
    let result = create_project(&project, |out| {
        out.write_all(b"{}")?;
        fs::create_dir(&project)
    });
    assert!(matches!(
        result,
        Err(CreateError::NotCreated(err)) if err.kind() == io::ErrorKind::AlreadyExists
    ));
    assert_eq!(fs::read_dir(project).unwrap().count(), 0);
    assert_eq!(fs::read_dir(&parent.0).unwrap().count(), 1);
}

#[cfg(target_os = "linux")]
#[test]
fn the_first_published_project_wins() {
    let parent = TestDir::new();
    let project = parent.0.join("Garden");
    let result = create_project(&project, |out| {
        out.write_all(b"{")?;
        create_project(&project, |winner| winner.write_all(br#"{"maps":[]}"#)).unwrap();
        out.write_all(b"}")
    });
    assert!(matches!(
        result,
        Err(CreateError::NotCreated(err)) if err.kind() == io::ErrorKind::AlreadyExists
    ));
    assert_eq!(
        fs::read(project.join("project.json")).unwrap(),
        br#"{"maps":[]}"#
    );
    assert_eq!(fs::read_dir(&parent.0).unwrap().count(), 1);
}

#[cfg(not(target_os = "linux"))]
#[test]
fn unsupported_platforms_have_no_weaker_fallback() {
    let parent = TestDir::new();
    let result = create_project(&parent.0.join("Garden"), |_| panic!("cannot publish"));
    assert!(matches!(
        result,
        Err(CreateError::NotCreated(err)) if err.kind() == io::ErrorKind::Unsupported
    ));
    assert_eq!(fs::read_dir(&parent.0).unwrap().count(), 0);
}
