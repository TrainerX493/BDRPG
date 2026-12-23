use super::{SaveError, SaveReport};
use std::fmt;
use std::io;
use std::path::Path;
use std::sync::Arc;

/// Lets one open project save over exactly the file it was read from or last saved as.
pub struct Binding {
    owner: Arc<()>,
    inner: platform::Binding,
}

impl fmt::Debug for Binding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Binding").finish_non_exhaustive()
    }
}

impl Binding {
    /// Read `directory`'s manifest with `read` and bind to the bytes it returns.
    pub(crate) fn open(
        directory: &Path,
        owner: &Arc<()>,
        read: impl FnOnce() -> io::Result<(std::fs::File, Vec<u8>)>,
    ) -> io::Result<Self> {
        Ok(Self {
            owner: owner.clone(),
            inner: platform::Binding::open(directory, read)?,
        })
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        self.inner.bytes()
    }

    pub(crate) fn published(
        directory: &Path,
        owner: &Arc<()>,
        published: super::Published,
        bytes: Vec<u8>,
    ) -> Self {
        Self {
            owner: owner.clone(),
            inner: platform::Binding::published(directory, published, bytes),
        }
    }

    pub(crate) fn save(
        &mut self,
        owner: &Arc<()>,
        encode: impl FnOnce() -> io::Result<Vec<u8>>,
    ) -> Result<SaveReport, SaveError> {
        if !Arc::ptr_eq(&self.owner, owner) {
            return Err(SaveError::BeforeReplace(io::Error::new(
                io::ErrorKind::InvalidInput,
                "this file belongs to a different open project",
            )));
        }
        let unsynced = self.inner.save(encode)?;
        Ok(SaveReport {
            kept: None,
            unsynced,
        })
    }
}

#[cfg(not(target_os = "linux"))]
mod platform {
    use super::{io, Path, SaveError};
    use crate::storage::{save_atomic, Published};
    use std::fs::{self, File};
    use std::path::PathBuf;

    /// Compares only the bytes, once the new file is staged. Nothing stops another program
    /// between that and the rename.
    pub(super) struct Binding {
        manifest: PathBuf,
        bytes: Vec<u8>,
    }

    impl Binding {
        pub(super) fn open(
            directory: &Path,
            read: impl FnOnce() -> io::Result<(File, Vec<u8>)>,
        ) -> io::Result<Self> {
            Ok(Self::new(directory, read()?.1))
        }

        pub(super) fn published(directory: &Path, _: Published, bytes: Vec<u8>) -> Self {
            Self::new(directory, bytes)
        }

        fn new(directory: &Path, bytes: Vec<u8>) -> Self {
            Self {
                manifest: directory.join("project.json"),
                bytes,
            }
        }

        pub(super) fn bytes(&self) -> &[u8] {
            &self.bytes
        }

        pub(super) fn save(
            &mut self,
            encode: impl FnOnce() -> io::Result<Vec<u8>>,
        ) -> Result<Option<io::Error>, SaveError> {
            let bytes = encode().map_err(SaveError::BeforeReplace)?;
            let mut changed = false;
            let published = save_atomic(&self.manifest, |out| {
                out.write_all(&bytes)?;
                changed = fs::read(&self.manifest).ok().as_ref() != Some(&self.bytes);
                if changed {
                    return Err(io::Error::other("changed outside"));
                }
                Ok(())
            })
            .map_err(|err| match changed {
                true => SaveError::Changed,
                false => SaveError::BeforeReplace(err),
            })?;
            self.bytes = bytes;
            Ok(published.unsynced)
        }
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::{Path, SaveError};
    use crate::storage::{Published, NEXT_TEMP};
    use std::ffi::{CStr, CString};
    use std::fs::File;
    use std::io::{self, Read, Write};
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    use std::path::PathBuf;
    use std::sync::atomic::Ordering;

    const MANIFEST: &CStr = c"project.json";

    pub(super) struct Binding {
        path: PathBuf,
        directory: File,
        manifest: File,
        bytes: Vec<u8>,
    }

    impl Binding {
        /// Fails if the folder or file was replaced while it was being read.
        pub(super) fn open(
            path: &Path,
            read: impl FnOnce() -> io::Result<(File, Vec<u8>)>,
        ) -> io::Result<Self> {
            let directory = open_directory(path)?;
            let (manifest, bytes) = read()?;
            if !same_file(&manifest, &open_manifest(&directory)?)? {
                return Err(io::Error::other(
                    "the project file was replaced while it was being opened; open it again",
                ));
            }
            Ok(Self {
                path: path.into(),
                directory,
                manifest,
                bytes,
            })
        }

        pub(super) fn published(path: &Path, published: Published, bytes: Vec<u8>) -> Self {
            Self {
                path: path.into(),
                directory: published.directory,
                manifest: published.file,
                bytes,
            }
        }

        pub(super) fn bytes(&self) -> &[u8] {
            &self.bytes
        }

        fn visible_directory(&self) -> Result<File, SaveError> {
            let dir = open_directory(&self.path).map_err(|_| SaveError::Changed)?;
            if same_file(&dir, &self.directory).map_err(|_| SaveError::Changed)? {
                Ok(dir)
            } else {
                Err(SaveError::Changed)
            }
        }

        fn current(&self, dir: &File) -> io::Result<bool> {
            let mut file = open_manifest(dir)?;
            if !same_file(&file, &self.manifest)? {
                return Ok(false);
            }
            let mut buffer = [0; 8192];
            for expected in self.bytes.chunks(buffer.len()) {
                let read = &mut buffer[..expected.len()];
                file.read_exact(read)?;
                if read != expected {
                    return Ok(false);
                }
            }
            Ok(file.read(&mut buffer[..1])? == 0
                && same_file(&self.manifest, &open_manifest(dir)?)?)
        }

        pub(super) fn save(
            &mut self,
            encode: impl FnOnce() -> io::Result<Vec<u8>>,
        ) -> Result<Option<io::Error>, SaveError> {
            let dir = self.visible_directory()?;
            // SAFETY: dir remains open and keeps its advisory lock until this call returns.
            if unsafe { libc::flock(dir.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
                return Err(SaveError::BeforeReplace(io::Error::last_os_error()));
            }
            if !self.current(&dir).map_err(|_| SaveError::Changed)? {
                return Err(SaveError::Changed);
            }

            let bytes = encode().map_err(SaveError::BeforeReplace)?;
            let (staging, mut file) = Pending::create(&dir).map_err(SaveError::BeforeReplace)?;
            file.write_all(&bytes).map_err(SaveError::BeforeReplace)?;
            self.manifest
                .metadata()
                .and_then(|meta| file.set_permissions(meta.permissions()))
                .map_err(SaveError::BeforeReplace)?;
            file.sync_all().map_err(SaveError::BeforeReplace)?;
            if !self.current(&dir).map_err(|_| SaveError::Changed)? {
                return Err(SaveError::Changed);
            }
            self.visible_directory()?;
            staging.publish().map_err(SaveError::BeforeReplace)?;
            self.manifest = file;
            self.bytes = bytes;
            Ok(dir.sync_all().err())
        }
    }

    pub(super) fn open_directory(path: &Path) -> io::Result<File> {
        File::options()
            .read(true)
            .custom_flags(libc::O_DIRECTORY)
            .open(path)
    }

    fn same_file(a: &File, b: &File) -> io::Result<bool> {
        let (a, b) = (a.metadata()?, b.metadata()?);
        Ok((a.dev(), a.ino()) == (b.dev(), b.ino()))
    }

    fn open_at(dir: &File, name: &CStr, flags: libc::c_int) -> io::Result<File> {
        // SAFETY: the directory FD and NUL-terminated name live through the call.
        let fd = unsafe {
            libc::openat(
                dir.as_raw_fd(),
                name.as_ptr(),
                flags | libc::O_CLOEXEC,
                0o600 as libc::mode_t,
            )
        };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: openat returned a fresh owned FD.
        Ok(unsafe { File::from_raw_fd(fd) })
    }

    fn open_manifest(dir: &File) -> io::Result<File> {
        let file = open_at(
            dir,
            MANIFEST,
            libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK,
        )?;
        if file.metadata()?.is_file() {
            Ok(file)
        } else {
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "project.json must be a regular file",
            ))
        }
    }

    struct Pending<'a> {
        dir: &'a File,
        name: CString,
        published: bool,
    }

    impl<'a> Pending<'a> {
        fn create(dir: &'a File) -> io::Result<(Self, File)> {
            loop {
                let nonce = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
                let name = CString::new(format!(".bdrpg-save-{}-{nonce}.tmp", std::process::id()))?;
                match open_at(
                    dir,
                    &name,
                    libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW,
                ) {
                    Ok(file) => {
                        return Ok((
                            Self {
                                dir,
                                name,
                                published: false,
                            },
                            file,
                        ))
                    }
                    Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(err) => return Err(err),
                }
            }
        }

        fn publish(mut self) -> io::Result<()> {
            let fd = self.dir.as_raw_fd();
            // SAFETY: both names and the directory FD live through the call.
            if unsafe { libc::renameat(fd, self.name.as_ptr(), fd, MANIFEST.as_ptr()) } != 0 {
                return Err(io::Error::last_os_error());
            }
            self.published = true;
            Ok(())
        }
    }

    impl Drop for Pending<'_> {
        fn drop(&mut self) {
            if !self.published {
                // SAFETY: the exclusively created name and borrowed directory FD are live.
                unsafe { libc::unlinkat(self.dir.as_raw_fd(), self.name.as_ptr(), 0) };
            }
        }
    }
}
