//! One desktop preference, separate from the authored project and capture settings.
use crate::settings;
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum LookMode {
    Off,
    #[default]
    Limited,
    Full,
}

impl LookMode {
    pub(super) const ALL: [Self; 3] = [Self::Off, Self::Limited, Self::Full];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Limited => "Limited ±60°",
            Self::Full => "Full 360°",
        }
    }

    fn value(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Limited => "limited",
            Self::Full => "full",
        }
    }
}

#[derive(Default)]
pub(super) struct LookPreferences {
    pub(super) mode: LookMode,
    path: Option<PathBuf>,
}

impl LookPreferences {
    pub(super) fn load(project: &Path) -> (Self, Option<String>) {
        match settings::path("preview-look.conf")
            .and_then(|path| Self::from_path(path, project).map_err(|error| error.to_string()))
        {
            Ok(prefs) => (prefs, None),
            Err(error) => (
                Self::default(),
                Some(format!("Using default Preview free-look. {error}")),
            ),
        }
    }

    pub(super) fn from_path(path: PathBuf, project: &Path) -> io::Result<Self> {
        settings::check_directory(parent(&path)?, project)?;
        Ok(Self {
            mode: read(&path)?,
            path: Some(path),
        })
    }

    /// Apply immediately, even if the preference cannot be kept on disk.
    pub(super) fn change(&mut self, mode: LookMode, project: &Path) -> io::Result<()> {
        self.mode = mode;
        let path = self
            .path
            .as_deref()
            .ok_or_else(|| io::Error::other("no usable settings file"))?;
        let directory = parent(path)?;
        // Recheck for the current project before creating any directory or replacing the file.
        settings::check_directory(directory, project)?;
        fs::create_dir_all(directory)?;
        settings::check_directory(directory, project)?;
        read(path)?; // Leave unsupported files and symlinks alone.
        let mut file = tempfile::NamedTempFile::new_in(directory)?;
        writeln!(file, "{}", mode.value())?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(())
    }
}

fn parent(path: &Path) -> io::Result<&Path> {
    path.parent()
        .ok_or_else(|| io::Error::other("Expected an editor settings folder"))
}

fn read(path: &Path) -> io::Result<LookMode> {
    match fs::symlink_metadata(path) {
        Ok(meta) if !meta.is_file() => {
            return Err(io::Error::other("Expected a regular Preview settings file"));
        }
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(LookMode::default()),
        Err(e) => return Err(e),
    }
    let mut value = String::new();
    fs::File::open(path)?.take(65).read_to_string(&mut value)?;
    if value.len() <= 64 {
        if let Some(mode) = LookMode::ALL
            .into_iter()
            .find(|mode| mode.value() == value.trim())
        {
            return Ok(mode);
        }
    }
    Err(io::Error::other("Invalid Preview free-look preference"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_look_preference_is_per_user_and_does_not_touch_projects() {
        let root = tempfile::tempdir().unwrap();
        let config = root.path().join("config/bdrpg/preview-look.conf");
        let project = root.path().join("first");
        let other = root.path().join("other");
        fs::create_dir(&project).unwrap();
        fs::create_dir(&other).unwrap();
        let mut pref = LookPreferences::from_path(config.clone(), &project).unwrap();
        assert_eq!(pref.mode, LookMode::Limited);
        assert!(!config.exists());
        for mode in [LookMode::Full, LookMode::Off, LookMode::Limited] {
            pref.change(mode, &project).unwrap();
            assert_eq!(
                LookPreferences::from_path(config.clone(), &other)
                    .unwrap()
                    .mode,
                mode
            );
        }
        assert_eq!(fs::read_dir(project).unwrap().count(), 0);
        assert_eq!(fs::read_dir(other).unwrap().count(), 0);
    }

    #[test]
    fn preview_look_preference_refuses_bad_values_and_a_current_project_destination() {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("project");
        let other = root.path().join("other");
        fs::create_dir(&project).unwrap();
        fs::create_dir(&other).unwrap();
        let destination = project.join("config/bdrpg/preview-look.conf");
        assert!(LookPreferences::from_path(destination.clone(), &project).is_err());
        let mut pref = LookPreferences::from_path(destination.clone(), &other).unwrap();
        assert!(pref.change(LookMode::Off, &project).is_err());
        assert_eq!(pref.mode, LookMode::Off);
        assert!(!destination.parent().unwrap().exists());
        let invalid = root.path().join("preview-look.conf");
        let mut pref = LookPreferences::from_path(invalid.clone(), &project).unwrap();
        fs::write(&invalid, b"something new").unwrap();
        assert!(LookPreferences::from_path(invalid.clone(), &project).is_err());
        assert!(pref.change(LookMode::Full, &project).is_err());
        assert_eq!(pref.mode, LookMode::Full);
        assert_eq!(fs::read(invalid).unwrap(), b"something new");
    }
}
