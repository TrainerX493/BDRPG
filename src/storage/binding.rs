use super::{SaveError, SaveReport};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(crate) use platform::replace;
pub use platform::Baseline;

impl fmt::Debug for Baseline {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Baseline").finish_non_exhaustive()
    }
}

/// Lets one open project save over exactly the file it was read from or last saved as.
pub struct Binding {
    owner: Arc<()>,
    directory: PathBuf,
    baseline: Baseline,
}

impl fmt::Debug for Binding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Binding").finish_non_exhaustive()
    }
}

impl Binding {
    pub(crate) fn new(directory: &Path, owner: &Arc<()>, baseline: Baseline) -> Self {
        Self {
            owner: owner.clone(),
            directory: directory.into(),
            baseline,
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
        let (baseline, unsynced) = replace(&self.directory, Some(&self.baseline), |_| encode())?;
        self.baseline = baseline;
        Ok(SaveReport {
            kept: None,
            unsynced,
        })
    }
}

/// Where tests, also those of other crates, step into a save on their own thread.
#[cfg(all(any(test, feature = "save-step-test-hooks"), target_os = "linux"))]
pub mod steps {
    use std::cell::RefCell;

    /// A save is about to take this step.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum SaveStep {
        /// The lock is held, and nothing was compared yet.
        Compare,
        /// Keep a copy of an unreadable file, and write the new one beside it.
        Stage,
        /// The new file is written.
        CompareAgain,
        Rename,
        /// The new file is in place, and the folder is still locked.
        Finish,
    }

    type Visit = Box<dyn FnMut(SaveStep)>;

    thread_local! {
        static BEFORE_STEP: RefCell<Option<Visit>> = const { RefCell::new(None) };
    }

    /// Run `visit` before each step of every later save on this thread, in place of any `visit`
    /// set before. Saves that `visit` makes itself run without it.
    pub fn before_steps(visit: impl FnMut(SaveStep) + 'static) {
        BEFORE_STEP.set(Some(Box::new(visit)));
    }

    pub(super) fn before(step: SaveStep) {
        if let Some(mut visit) = BEFORE_STEP.take() {
            visit(step);
            BEFORE_STEP.set(Some(visit));
        }
    }
}

/// What the unit tests also do to the saves on their own thread.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod hooks {
    use super::steps::{before_steps, SaveStep};
    use std::cell::{Cell, RefCell};
    use std::fs::File;
    use std::io;

    type Watch = Box<dyn FnMut(&File) -> io::Result<()>>;

    type Act = Box<dyn FnOnce()>;

    thread_local! {
        static CREATE_ERROR: Cell<Option<i32>> = const { Cell::new(None) };
        static ON_SYNC: RefCell<Option<Watch>> = const { RefCell::new(None) };
        static BETWEEN_LOOKS: RefCell<Option<Act>> = const { RefCell::new(None) };
    }

    fn once(step: SaveStep, act: impl FnOnce() + 'static) {
        let mut act = Some(act);
        before_steps(move |now| {
            if now == step {
                if let Some(act) = act.take() {
                    act();
                }
            }
        });
    }

    /// Run `act` once in the next save, after its first check and before it writes anything.
    pub(crate) fn before_prepare(act: impl FnOnce() + 'static) {
        once(SaveStep::Stage, act);
    }

    /// Run `act` once in the next save, after its last check and before its rename.
    pub(crate) fn before_rename(act: impl FnOnce() + 'static) {
        once(SaveStep::Rename, act);
    }

    /// Run `act` once in the next check that no file is there, after it looked at the path and
    /// before it looks in the locked folder.
    pub(crate) fn before_look_in_folder(act: impl FnOnce() + 'static) {
        BETWEEN_LOOKS.set(Some(Box::new(act)));
    }

    pub(super) fn between_looks() {
        if let Some(act) = BETWEEN_LOOKS.take() {
            act();
        }
    }

    /// Fail every rename that refuses an existing file, as file systems that can't do it do.
    /// `None` ends that.
    pub(crate) fn fail_create(errno: Option<i32>) {
        CREATE_ERROR.set(errno);
    }

    pub(super) fn create_error() -> io::Result<()> {
        CREATE_ERROR
            .get()
            .map_or(Ok(()), |errno| Err(io::Error::from_raw_os_error(errno)))
    }

    /// Run `watch` right before every file or folder sync of a save. Its error fails that sync.
    pub(crate) fn on_sync(watch: impl FnMut(&File) -> io::Result<()> + 'static) {
        ON_SYNC.set(Some(Box::new(watch)));
    }

    pub(crate) fn syncing(file: &File) -> io::Result<()> {
        ON_SYNC.with_borrow_mut(|watch| watch.as_mut().map_or(Ok(()), |watch| watch(file)))
    }
}

#[cfg(not(target_os = "linux"))]
mod platform {
    use super::{io, Path, SaveError};
    use crate::storage::save_atomic;
    use std::fs::{self, File};

    /// The exact `project.json` that a save may replace, known only by its bytes.
    pub struct Baseline {
        bytes: Vec<u8>,
    }

    impl Baseline {
        pub(crate) fn read(
            _: &Path,
            read: impl FnOnce() -> io::Result<(File, Vec<u8>)>,
        ) -> io::Result<Self> {
            Ok(Self { bytes: read()?.1 })
        }

        pub(crate) fn bytes(&self) -> &[u8] {
            &self.bytes
        }
    }

    /// As on Linux, but with no lock, and comparing only the bytes. Nothing stops another
    /// program between the second comparison and the rename.
    pub(crate) fn replace(
        directory: &Path,
        expected: Option<&Baseline>,
        prepare: impl FnOnce(&Path) -> io::Result<Vec<u8>>,
    ) -> Result<(Baseline, Option<io::Error>), SaveError> {
        let manifest = directory.join("project.json");
        let check = || match (fs::read(&manifest), expected) {
            (Ok(bytes), Some(old)) if bytes == old.bytes => Ok(()),
            (Err(err), None) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            (Err(err), None) => Err(SaveError::BeforeReplace(err)),
            _ => Err(SaveError::Changed),
        };
        check()?;
        let bytes = prepare(directory).map_err(SaveError::BeforeReplace)?;
        let mut refused = None;
        let unsynced = save_atomic(&manifest, |out| {
            out.write_all(&bytes)?;
            refused = check().err();
            match refused {
                Some(_) => Err(io::Error::other("changed outside")),
                None => Ok(()),
            }
        })
        .map_err(|err| refused.unwrap_or(SaveError::BeforeReplace(err)))?;
        Ok((Baseline { bytes }, unsynced))
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::{Path, PathBuf, SaveError};
    use crate::storage::{sync, NEXT_TEMP};
    use std::ffi::{CStr, CString};
    use std::fs::{self, File, TryLockError};
    use std::io::{self, Read, Write};
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    use std::sync::atomic::Ordering;

    const MANIFEST: &CStr = c"project.json";

    /// The exact `project.json` that a save may replace: its folder, the file and its bytes.
    /// The open handles keep both identities from being reused.
    pub struct Baseline {
        directory: File,
        manifest: File,
        bytes: Vec<u8>,
    }

    impl Baseline {
        /// Read the manifest in `directory` with `read`. Fails if the folder or file was replaced
        /// while it was being read.
        pub(crate) fn read(
            directory: &Path,
            read: impl FnOnce() -> io::Result<(File, Vec<u8>)>,
        ) -> io::Result<Self> {
            let directory = open_directory(directory)?;
            let (manifest, bytes) = read()?;
            if !same_file(&manifest, &open_manifest(&directory)?)? {
                return Err(io::Error::other(
                    "the project file was replaced while it was being read; try again",
                ));
            }
            Ok(Self {
                directory,
                manifest,
                bytes,
            })
        }

        pub(crate) fn bytes(&self) -> &[u8] {
            &self.bytes
        }

        /// Whether `directory` is this folder and holds exactly this file.
        fn is_in(&self, directory: &File) -> io::Result<bool> {
            if !same_file(directory, &self.directory)? {
                return Ok(false);
            }
            let mut file = open_manifest(directory)?;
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
                && same_file(&self.manifest, &open_manifest(directory)?)?)
        }
    }

    /// Every write of `project.json` goes through here. It writes only if the folder at `path`
    /// holds exactly `expected`, or no manifest when that is `None`:
    ///
    /// 1. Open the folder and lock it. A busy folder is refused.
    /// 2. Compare it with `expected`.
    /// 3. Run `prepare`, which can add files to the folder it is given, and stage the bytes it
    ///    returns in a new, synced file beside the manifest.
    /// 4. Compare again.
    /// 5. Rename the new file into place, sync the folder and unlock it.
    ///
    /// The lock is held from before the first comparison until after the rename, so another save
    /// can't come between them. It is advisory: what a program that ignores it does between the
    /// second comparison and the rename goes unnoticed, except that a new manifest never replaces
    /// one. The rename checks that itself where the file system can.
    pub(crate) fn replace(
        path: &Path,
        expected: Option<&Baseline>,
        prepare: impl FnOnce(&Path) -> io::Result<Vec<u8>>,
    ) -> Result<(Baseline, Option<io::Error>), SaveError> {
        let directory = open_directory(path).map_err(|err| match expected {
            Some(_) => SaveError::Changed,
            None => SaveError::BeforeReplace(err),
        })?;
        directory.try_lock().map_err(|err| {
            SaveError::BeforeReplace(match err {
                TryLockError::Error(err) => err,
                TryLockError::WouldBlock => io::Error::new(
                    io::ErrorKind::WouldBlock,
                    "another program is saving in this folder",
                ),
            })
        })?;
        let saved = replace_locked(path, &directory, expected, prepare);
        // Closing the folder wouldn't do: a process being started can briefly share the handle,
        // and the baseline keeps it.
        let _ = directory.unlock();
        let (manifest, bytes, unsynced) = saved?;
        let baseline = Baseline {
            directory,
            manifest,
            bytes,
        };
        Ok((baseline, unsynced))
    }

    fn replace_locked(
        path: &Path,
        directory: &File,
        expected: Option<&Baseline>,
        prepare: impl FnOnce(&Path) -> io::Result<Vec<u8>>,
    ) -> Result<(File, Vec<u8>, Option<io::Error>), SaveError> {
        #[cfg(any(test, feature = "save-step-test-hooks"))]
        super::steps::before(super::steps::SaveStep::Compare);
        check(path, directory, expected)?;
        // By its handle, so that a copy stays with the file even if the folder is moved now.
        let folder = PathBuf::from(format!("/proc/self/fd/{}", directory.as_raw_fd()));
        #[cfg(any(test, feature = "save-step-test-hooks"))]
        super::steps::before(super::steps::SaveStep::Stage);
        let bytes = prepare(&folder).map_err(SaveError::BeforeReplace)?;
        let (staging, mut file) = Pending::create(directory).map_err(SaveError::BeforeReplace)?;
        file.write_all(&bytes).map_err(SaveError::BeforeReplace)?;
        if let Some(old) = expected {
            old.manifest
                .metadata()
                .and_then(|meta| file.set_permissions(meta.permissions()))
                .map_err(SaveError::BeforeReplace)?;
        }
        sync(&file).map_err(SaveError::BeforeReplace)?;
        #[cfg(any(test, feature = "save-step-test-hooks"))]
        super::steps::before(super::steps::SaveStep::CompareAgain);
        check(path, directory, expected)?;
        #[cfg(any(test, feature = "save-step-test-hooks"))]
        super::steps::before(super::steps::SaveStep::Rename);
        staging
            .publish(expected.is_none())
            .map_err(|err| match err.kind() {
                io::ErrorKind::AlreadyExists => SaveError::Changed,
                _ => SaveError::BeforeReplace(err),
            })?;
        #[cfg(any(test, feature = "save-step-test-hooks"))]
        super::steps::before(super::steps::SaveStep::Finish);
        Ok((file, bytes, sync(directory).err()))
    }

    /// Refuses unless the locked `directory` holds exactly `expected` and is still at `path`.
    fn check(path: &Path, directory: &File, expected: Option<&Baseline>) -> Result<(), SaveError> {
        let unchanged = match expected {
            Some(old) => old.is_in(directory).unwrap_or(false),
            None => is_free(path, directory).map_err(SaveError::BeforeReplace)?,
        } && open_directory(path)
            .and_then(|now| same_file(directory, &now))
            .unwrap_or(false);
        if unchanged {
            Ok(())
        } else {
            Err(SaveError::Changed)
        }
    }

    /// Whether there is no `project.json`, not even a dead link, at `path` or in the locked
    /// `directory`. Another folder can be at `path` during the first look, so only the second one
    /// says what the save would replace. The first finds a full path that is too long to open,
    /// though the folder's isn't.
    fn is_free(path: &Path, directory: &File) -> io::Result<bool> {
        let is_missing = |look: io::Result<()>| match look {
            Ok(()) => Ok(false),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(true),
            Err(err) => Err(err),
        };
        if !is_missing(fs::symlink_metadata(path.join("project.json")).map(drop))? {
            return Ok(false);
        }
        #[cfg(test)]
        super::hooks::between_looks();
        is_missing(open_at(directory, MANIFEST, libc::O_PATH | libc::O_NOFOLLOW).map(drop))
    }

    fn open_directory(path: &Path) -> io::Result<File> {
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

        /// Rename the staged file onto the manifest. `create` fails if there is one by now, but
        /// file systems that can't check that in the rename, such as NFS, get a plain one.
        fn publish(mut self, create: bool) -> io::Result<()> {
            use io::ErrorKind::{InvalidInput, Unsupported};
            match self.rename(create) {
                Err(err) if matches!(err.kind(), InvalidInput | Unsupported) => {
                    self.rename(false)?
                }
                renamed => renamed?,
            }
            self.published = true;
            Ok(())
        }

        fn rename(&self, create: bool) -> io::Result<()> {
            let flags = if create {
                #[cfg(test)]
                super::hooks::create_error()?;
                libc::RENAME_NOREPLACE
            } else {
                0
            };
            let (fd, from) = (self.dir.as_raw_fd(), self.name.as_ptr());
            // SAFETY: both names and the directory FD live through the call.
            if unsafe { libc::renameat2(fd, from, fd, MANIFEST.as_ptr(), flags) } != 0 {
                return Err(io::Error::last_os_error());
            }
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
