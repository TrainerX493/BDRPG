//! Atomic publication of native projects and project files.
pub(crate) mod binding;

use crate::project::UnreadableManifest;
use std::ffi::OsStr;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(all(feature = "save-step-test-hooks", target_os = "linux"))]
#[doc(hidden)]
pub use binding::steps as save_steps;

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

type Link = fn(&Path, &Path) -> io::Result<()>;

/// Why a save replaced nothing.
#[derive(Debug)]
pub enum SaveError {
    BeforeReplace(io::Error),
    /// The folder no longer holds what the save was to replace.
    Changed,
    Unreadable(UnreadableManifest),
}

/// What a save that replaced the file still has to tell.
#[derive(Debug, Default)]
pub struct SaveReport {
    /// Where an unreadable manifest's bytes were kept.
    pub kept: Option<PathBuf>,
    /// The new file is visible, but the disk may not hold its directory entry yet.
    pub unsynced: Option<io::Error>,
}

impl SaveError {
    /// Another program was saving in the folder, so this save didn't start.
    pub fn busy(&self) -> bool {
        matches!(self, Self::BeforeReplace(err) if err.kind() == io::ErrorKind::WouldBlock)
    }
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BeforeReplace(err) => write!(f, "could not save project: {err}"),
            Self::Changed => f.write_str("the project folder or file changed before the save"),
            Self::Unreadable(err) => write!(f, "could not save project over {err}"),
        }
    }
}

impl std::error::Error for SaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::BeforeReplace(err) => Some(err),
            Self::Changed => None,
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

/// Encode a new file in the destination directory and publish it with one rename. Returns the
/// error if the directory did not sync. Linux saves projects through [`binding::replace`] alone.
#[cfg(any(test, not(target_os = "linux")))]
pub(crate) fn save_atomic(
    path: &Path,
    encode: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> io::Result<Option<io::Error>> {
    publish(path, encode, None)
}

/// Publish a complete file only if its name is still unused.
pub(crate) fn create_snapshot(
    path: &Path,
    encode: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> io::Result<()> {
    publish(path, encode, Some(|from, to| fs::hard_link(from, to)))?.map_or(Ok(()), Err)
}

/// Run `save` on `directory`, first making the folder if only its parent exists. `fresh` refuses
/// a folder that exists. A folder made here goes again if the save fails, unless another program
/// is already saving there, and is synced into its parent if the save succeeds.
pub(crate) fn in_folder<T>(
    directory: &Path,
    fresh: bool,
    sync: fn(&Path) -> io::Result<()>,
    save: impl FnOnce() -> Result<(T, SaveReport), SaveError>,
) -> Result<(T, SaveReport), SaveError> {
    match fs::create_dir(directory) {
        Ok(()) => {}
        Err(err) if !fresh && err.kind() == io::ErrorKind::AlreadyExists && directory.is_dir() => {
            return save()
        }
        Err(err) => return Err(SaveError::BeforeReplace(err)),
    }
    let (saved, mut report) = save().inspect_err(|err| {
        if !err.busy() {
            // Only an empty folder is removed.
            let _ = fs::remove_dir(directory);
        }
    })?;
    if report.unsynced.is_none() {
        report.unsynced = sync(parent(directory)).err();
    }
    Ok((saved, report))
}

fn sync(file: &File) -> io::Result<()> {
    #[cfg(all(test, target_os = "linux"))]
    binding::hooks::syncing(file)?;
    file.sync_all()
}

pub(crate) fn sync_folder(directory: &Path) -> io::Result<()> {
    #[cfg(unix)]
    sync(&File::open(directory)?)?;
    #[cfg(not(unix))]
    let _ = directory;
    Ok(())
}

fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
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
) -> io::Result<Option<io::Error>> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing filename"))?;
    let parent = parent(path);
    #[cfg(unix)]
    let directory = File::open(parent)?;

    let (mut pending, mut file) = create_pending(parent, name)?;
    encode(&mut file)?;
    file.flush()?;
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => {
            #[cfg(unix)]
            file.set_permissions(meta.permissions())?;
        }
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "select a regular project file as the save destination",
            ))
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }
    sync(&file)?;
    drop(file);
    if let Some(link) = create_only {
        publish_new(&mut pending, path, link)?;
        drop(pending);
    } else {
        fs::rename(&pending.path, path)?;
        pending.published = true;
    }
    #[cfg(unix)]
    let unsynced = sync(&directory).err();
    #[cfg(not(unix))]
    let unsynced = None;
    Ok(unsynced)
}

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

#[cfg(test)]
mod tests;
