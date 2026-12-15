use std::fmt;
use std::io::{self, Write};
use std::path::Path;

#[derive(Debug)]
pub enum CreateError {
    NotCreated(io::Error),
    /// The complete project is visible. Do not try to create it again.
    CreatedButUnsynced(io::Error),
}

impl fmt::Display for CreateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotCreated(err) => write!(f, "could not create project: {err}"),
            Self::CreatedButUnsynced(err) => {
                write!(
                    f,
                    "project created, but syncing the parent folder failed: {err}"
                )
            }
        }
    }
}

impl std::error::Error for CreateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NotCreated(err) | Self::CreatedButUnsynced(err) => Some(err),
        }
    }
}

/// Encode a complete project.json and publish its directory only at an unused name.
/// Requires a stable, trusted parent on a Linux filesystem with RENAME_NOREPLACE.
pub fn create_project(
    directory: &Path,
    encode: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> Result<(), CreateError> {
    #[cfg(target_os = "linux")]
    {
        linux::publish(directory, encode)
            .map_err(CreateError::NotCreated)?
            .parent
            .sync_all()
            .map_err(CreateError::CreatedButUnsynced)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (directory, encode);
        Err(CreateError::NotCreated(unsupported()))
    }
}

fn unsupported() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "this system cannot atomically publish a new project without replacing an existing folder",
    )
}

#[cfg(target_os = "linux")]
pub(super) mod linux {
    use super::super::{create_pending, rename_noreplace, NEXT_TEMP};
    use std::ffi::OsStr;
    use std::fs::{self, DirBuilder, File};
    use std::io::{self, Write};
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::Ordering;

    struct Staging {
        path: PathBuf,
        published: bool,
    }

    impl Drop for Staging {
        fn drop(&mut self) {
            if !self.published {
                let _ = fs::remove_dir(&self.path);
            }
        }
    }

    fn stage(parent: &Path, destination: &OsStr) -> io::Result<Staging> {
        loop {
            let serial = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
            let name = format!(".bdrpg-new-{}-{serial}.tmp", std::process::id());
            if destination.eq_ignore_ascii_case(&name) {
                continue;
            }
            let path = parent.join(name);
            match DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => {
                    return Ok(Staging {
                        path,
                        published: false,
                    })
                }
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(err),
            }
        }
    }

    fn publish_new(from: &Path, to: &Path) -> io::Result<()> {
        rename_noreplace(from, to).map_err(|err| match err.raw_os_error() {
            Some(libc::ENOSYS | libc::EINVAL | libc::EOPNOTSUPP) => super::unsupported(),
            _ => err,
        })
    }

    fn require_unused(path: &Path) -> io::Result<()> {
        match fs::symlink_metadata(path) {
            Ok(_) => Err(io::ErrorKind::AlreadyExists.into()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(err),
        }
    }

    pub(in crate::storage) struct Published {
        pub parent: File,
        pub directory: File,
        pub manifest: File,
    }

    pub(in crate::storage) fn publish(
        directory: &Path,
        encode: impl FnOnce(&mut dyn Write) -> io::Result<()>,
    ) -> io::Result<Published> {
        let name = directory.file_name().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a new project folder name",
            )
        })?;
        let parent = directory
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .canonicalize()?;
        let destination = parent.join(name);
        require_unused(&destination)?;
        let manifest = OsStr::new("project.json");
        // The caller uses the original spelling to reopen this project.
        require_unused(&directory.join(manifest))?;
        let parent_handle = File::options()
            .read(true)
            .custom_flags(libc::O_DIRECTORY)
            .open(&parent)?;
        let mut staging = stage(&parent, name)?;
        let (mut pending, mut out) = create_pending(&staging.path, manifest)?;
        encode(&mut out)?;
        out.sync_all()?;

        let path = staging.path.join(manifest);
        publish_new(&pending.path, &path)?;
        pending.path = path;
        let new_dir = File::open(&staging.path)?;
        new_dir.sync_all()?;
        publish_new(&staging.path, &destination)?;
        pending.published = true;
        staging.published = true;
        Ok(Published {
            parent: parent_handle,
            directory: new_dir,
            manifest: out,
        })
    }
}
