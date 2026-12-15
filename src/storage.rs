//! Atomic publication of native projects and project files.
pub(crate) mod copy;
mod create;

pub use create::{create_project, CreateError};

use crate::project::UnreadableManifest;
use std::ffi::OsStr;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

type Link = fn(&Path, &Path) -> io::Result<()>;

#[derive(Debug)]
pub enum SaveError {
    BeforeReplace(io::Error),
    /// The new file is visible. Persistence of the directory entry is uncertain.
    AfterReplace(io::Error),
    /// Nothing was replaced.
    Unreadable(UnreadableManifest),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BeforeReplace(err) => write!(f, "could not save project: {err}"),
            Self::AfterReplace(err) => write!(f, "project replaced, directory sync failed: {err}"),
            Self::Unreadable(err) => write!(f, "could not save project over {err}"),
        }
    }
}

impl std::error::Error for SaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::BeforeReplace(err) | Self::AfterReplace(err) => Some(err),
            Self::Unreadable(err) => Some(err),
        }
    }
}

struct PendingFile {
    path: PathBuf,
    published: bool,
}

impl Drop for PendingFile {
    fn drop(&mut self) {
        if !self.published {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn create_pending(parent: &Path, destination: &OsStr) -> io::Result<(PendingFile, File)> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    loop {
        let serial = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let name = format!(".bdrpg-save-{}-{serial}.tmp", std::process::id());
        if OsStr::new(&name) == destination {
            continue;
        }
        let path = parent.join(name);
        match options.open(&path) {
            Ok(file) => {
                return Ok((
                    PendingFile {
                        path,
                        published: false,
                    },
                    file,
                ))
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }
}

/// Encode a new file in the destination directory and publish it with one rename.
/// Concurrent saves publish whole revisions in rename order.
pub fn save_atomic(
    path: &Path,
    encode: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> Result<(), SaveError> {
    publish(path, encode, None)
}

/// Publish a complete file only if its name is still unused.
pub(crate) fn create_snapshot(
    path: &Path,
    encode: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> io::Result<()> {
    match publish(path, encode, Some(|from, to| fs::hard_link(from, to))) {
        Ok(()) => Ok(()),
        Err(SaveError::BeforeReplace(err) | SaveError::AfterReplace(err)) => Err(err),
        Err(SaveError::Unreadable(err)) => Err(io::Error::new(io::ErrorKind::InvalidData, err)),
    }
}

/// On Linux, filesystems without hard links, such as FAT, get the staged file
/// renamed onto the name instead. Local filesystems refuse that rename if the name
/// exists; SMB may not check against another client's concurrent create.
fn publish_new(pending: &mut PendingFile, path: &Path, link: Link) -> io::Result<()> {
    match link(&pending.path, path) {
        #[cfg(target_os = "linux")]
        Err(err) if err.kind() != io::ErrorKind::AlreadyExists => {
            // Only an existing name is worth reporting over the original link error.
            rename_noreplace(&pending.path, path).map_err(|rename| {
                if rename.kind() == io::ErrorKind::AlreadyExists {
                    rename
                } else {
                    err
                }
            })?;
            pending.published = true;
            Ok(())
        }
        result => result,
    }
}

#[cfg(target_os = "linux")]
fn rename_noreplace(from: &Path, to: &Path) -> io::Result<()> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let from = CString::new(from.as_os_str().as_bytes())?;
    let to = CString::new(to.as_os_str().as_bytes())?;
    // SAFETY: both pointers are NUL-terminated strings that outlive the call.
    let status = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            from.as_ptr(),
            libc::AT_FDCWD,
            to.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if status == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

fn publish(
    path: &Path,
    encode: impl FnOnce(&mut dyn Write) -> io::Result<()>,
    create_only: Option<Link>,
) -> Result<(), SaveError> {
    let name = path.file_name().ok_or_else(|| {
        SaveError::BeforeReplace(io::Error::new(
            io::ErrorKind::InvalidInput,
            "missing filename",
        ))
    })?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    #[cfg(unix)]
    let directory = File::open(parent).map_err(SaveError::BeforeReplace)?;

    let (mut pending, mut file) = create_pending(parent, name).map_err(SaveError::BeforeReplace)?;
    encode(&mut file).map_err(SaveError::BeforeReplace)?;
    file.flush().map_err(SaveError::BeforeReplace)?;
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => {
            #[cfg(unix)]
            file.set_permissions(meta.permissions())
                .map_err(SaveError::BeforeReplace)?;
        }
        Ok(_) => {
            return Err(SaveError::BeforeReplace(io::Error::new(
                io::ErrorKind::InvalidInput,
                "select a regular project file as the save destination",
            )))
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(SaveError::BeforeReplace(err)),
    }
    file.sync_all().map_err(SaveError::BeforeReplace)?;
    drop(file);
    if let Some(link) = create_only {
        publish_new(&mut pending, path, link).map_err(SaveError::BeforeReplace)?;
        drop(pending);
    } else {
        fs::rename(&pending.path, path).map_err(SaveError::BeforeReplace)?;
        pending.published = true;
    }
    #[cfg(unix)]
    directory.sync_all().map_err(SaveError::AfterReplace)?;
    Ok(())
}

#[cfg(all(test, target_os = "linux"))]
#[path = "../tests/common/mod.rs"]
mod common;

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::common::TestDir;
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
        let path = dir.0.join("project.pre-v2.json");
        publish(&path, |out| out.write_all(b"original"), Some(no_hard_links)).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"original");
        assert_eq!(names(&dir.0), ["project.pre-v2.json"]);
    }

    #[test]
    fn a_failed_fallback_reports_the_link_error() {
        fn link_fails_after_losing_the_staged_file(from: &Path, _: &Path) -> io::Result<()> {
            fs::remove_file(from)?;
            no_hard_links(from, from)
        }
        let dir = TestDir::new();
        let path = dir.0.join("project.pre-v2.json");
        let result = publish(
            &path,
            |out| out.write_all(b"original"),
            Some(link_fails_after_losing_the_staged_file),
        );
        let Err(SaveError::BeforeReplace(err)) = result else {
            panic!("save did not fail: {result:?}");
        };
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
        assert!(names(&dir.0).is_empty());
    }

    #[test]
    fn snapshot_without_hard_links_never_replaces_an_existing_backup() {
        for existing in [&b"original"[..], b"other"] {
            let dir = TestDir::new();
            let path = dir.0.join("project.pre-v2.json");
            fs::write(&path, existing).unwrap();
            let result = publish(&path, |out| out.write_all(b"original"), Some(no_hard_links));
            let Err(SaveError::BeforeReplace(err)) = result else {
                panic!("existing backup was not refused: {result:?}");
            };
            assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
            assert_eq!(fs::read(&path).unwrap(), existing);
            assert_eq!(names(&dir.0), ["project.pre-v2.json"]);
        }
    }
}
