use std::fmt;
use std::fs::File;
use std::io;
use std::path::Path;
use std::sync::Arc;

/// Authority for the document that opened or published this marked copy.
pub struct SavedCopy {
    owner: Arc<()>,
    #[cfg(target_os = "linux")]
    inner: linux::Binding,
    #[cfg(not(target_os = "linux"))]
    _unavailable: std::convert::Infallible,
}

impl fmt::Debug for SavedCopy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SavedCopy").finish_non_exhaustive()
    }
}

#[derive(Debug)]
pub enum CopySaveError {
    Changed,
    NotSaved(io::Error),
}

impl fmt::Display for CopySaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Changed => f.write_str(
                "the project folder or file changed outside the editor; reopen it or save a new copy",
            ),
            Self::NotSaved(err) => write!(f, "could not save the copy: {err}"),
        }
    }
}

impl std::error::Error for CopySaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Changed => None,
            Self::NotSaved(err) => Some(err),
        }
    }
}

impl SavedCopy {
    pub(crate) fn create(
        path: &Path,
        bytes: Vec<u8>,
        owner: &Arc<()>,
    ) -> io::Result<(Self, Option<io::Error>)> {
        #[cfg(target_os = "linux")]
        {
            use super::create::linux::publish;
            let new = publish(path, |out| out.write_all(&bytes))?;
            let warning = new.parent.sync_all().err();
            Ok((
                Self {
                    owner: owner.clone(),
                    inner: linux::Binding::new(path, new.directory, new.manifest, bytes),
                },
                warning,
            ))
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (path, bytes, owner);
            Err(unsupported())
        }
    }

    pub(crate) fn read_directory(path: &Path) -> Option<File> {
        #[cfg(target_os = "linux")]
        {
            linux::open_directory(path).ok()
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = path;
            None
        }
    }

    pub(crate) fn bind(
        path: &Path,
        directory: File,
        manifest: File,
        bytes: Vec<u8>,
        owner: &Arc<()>,
    ) -> Option<Self> {
        #[cfg(target_os = "linux")]
        {
            let inner = linux::Binding::new(path, directory, manifest, bytes);
            inner.check_open_identity().ok()?;
            Some(Self {
                owner: owner.clone(),
                inner,
            })
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (path, directory, manifest, bytes, owner);
            None
        }
    }

    pub(crate) fn save(
        &mut self,
        owner: &Arc<()>,
        encode: impl FnOnce() -> io::Result<Vec<u8>>,
    ) -> Result<Option<io::Error>, CopySaveError> {
        if !Arc::ptr_eq(&self.owner, owner) {
            return Err(CopySaveError::NotSaved(io::Error::new(
                io::ErrorKind::InvalidInput,
                "this copy belongs to a different open project",
            )));
        }
        #[cfg(target_os = "linux")]
        {
            self.inner.save(encode)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = encode;
            Err(CopySaveError::NotSaved(unsupported()))
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn unsupported() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "this system cannot safely save this project copy",
    )
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{CopySaveError, File};
    use crate::storage::NEXT_TEMP;
    use std::ffi::{CStr, CString};
    use std::io::{self, Read, Write};
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::Ordering;

    const MANIFEST: &CStr = c"project.json";

    pub(super) struct Binding {
        path: PathBuf,
        directory: File,
        manifest: File,
        bytes: Vec<u8>,
    }

    impl Binding {
        pub(super) fn new(path: &Path, directory: File, manifest: File, bytes: Vec<u8>) -> Self {
            Self {
                path: path.into(),
                directory,
                manifest,
                bytes,
            }
        }

        fn visible_directory(&self) -> Result<File, CopySaveError> {
            let dir = open_directory(&self.path).map_err(|_| CopySaveError::Changed)?;
            if same_file(&dir, &self.directory).map_err(|_| CopySaveError::Changed)? {
                Ok(dir)
            } else {
                Err(CopySaveError::Changed)
            }
        }

        pub(super) fn check_open_identity(&self) -> io::Result<()> {
            if same_file(&self.manifest, &open_manifest(&self.directory)?)? {
                Ok(())
            } else {
                Err(io::Error::other("the opened manifest is no longer current"))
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
        ) -> Result<Option<io::Error>, CopySaveError> {
            let dir = self.visible_directory()?;
            // SAFETY: dir remains open and keeps its advisory lock until this call returns.
            if unsafe { libc::flock(dir.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
                return Err(CopySaveError::NotSaved(io::Error::last_os_error()));
            }
            if !self.current(&dir).map_err(|_| CopySaveError::Changed)? {
                return Err(CopySaveError::Changed);
            }

            let bytes = encode().map_err(CopySaveError::NotSaved)?;
            let (staging, mut file) = Pending::create(&dir).map_err(CopySaveError::NotSaved)?;
            file.write_all(&bytes).map_err(CopySaveError::NotSaved)?;
            file.sync_all().map_err(CopySaveError::NotSaved)?;
            if !self.current(&dir).map_err(|_| CopySaveError::Changed)? {
                return Err(CopySaveError::Changed);
            }
            self.visible_directory()?;
            staging.publish().map_err(CopySaveError::NotSaved)?;
            self.manifest = file;
            self.bytes = bytes;
            Ok(dir.sync_all().err())
        }
    }

    pub(super) fn open_directory(path: &Path) -> io::Result<File> {
        File::options()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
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
                let name = CString::new(format!(".bdrpg-copy-{}-{nonce}.tmp", std::process::id()))?;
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
