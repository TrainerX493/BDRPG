//! Atomic replacement for native project files.
use std::ffi::OsStr;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub enum SaveError {
    BeforeReplace(io::Error),
    /// The new file is visible. Persistence of the directory entry is uncertain.
    AfterReplace(io::Error),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BeforeReplace(err) => write!(f, "could not save project: {err}"),
            Self::AfterReplace(err) => write!(f, "project replaced, directory sync failed: {err}"),
        }
    }
}

impl std::error::Error for SaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::BeforeReplace(err) | Self::AfterReplace(err) => Some(err),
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
    publish(path, encode, false)
}

/// Publish a complete migration backup only if its name is still unused.
pub(crate) fn create_snapshot(
    path: &Path,
    encode: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> Result<(), SaveError> {
    publish(path, encode, true)
}

fn publish(
    path: &Path,
    encode: impl FnOnce(&mut dyn Write) -> io::Result<()>,
    create_only: bool,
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
    if create_only {
        fs::hard_link(&pending.path, path).map_err(SaveError::BeforeReplace)?;
        drop(pending);
    } else {
        fs::rename(&pending.path, path).map_err(SaveError::BeforeReplace)?;
        pending.published = true;
    }
    #[cfg(unix)]
    directory.sync_all().map_err(SaveError::AfterReplace)?;
    Ok(())
}
