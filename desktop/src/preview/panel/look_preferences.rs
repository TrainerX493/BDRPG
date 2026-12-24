//! How free-look behaves: a per-user preference, separate from the authored project and capture
//! settings.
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

/// When a view turned by a drag faces forward again.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Return {
    #[default]
    Release,
    Move,
    Key,
}

impl Return {
    pub(super) const ALL: [Self; 3] = [Self::Release, Self::Move, Self::Key];

    fn value(self) -> &'static str {
        match self {
            Self::Release => "release",
            Self::Move => "move",
            Self::Key => "key",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct LookSettings {
    pub(super) mode: LookMode,
    /// The furthest the view tilts up and down from level, in whole degrees.
    pub(super) up: u8,
    pub(super) down: u8,
    pub(super) returns: Return,
}

impl Default for LookSettings {
    fn default() -> Self {
        Self {
            mode: LookMode::default(),
            up: 65,
            down: 45,
            returns: Return::default(),
        }
    }
}

impl LookSettings {
    /// Straight up or down.
    pub(super) const STEEPEST: u8 = 90;

    /// The mode's word, as before limits existed, then one line for each setting that isn't the
    /// default. An earlier editor still reads a file with only the mode.
    fn text(self) -> String {
        let usual = Self::default();
        let mut text = format!("{}\n", self.mode.value());
        for (name, degrees, usual) in [("up", self.up, usual.up), ("down", self.down, usual.down)] {
            if degrees != usual {
                text += &format!("{name} {degrees}\n");
            }
        }
        if self.returns != usual.returns {
            text += &format!("return {}\n", self.returns.value());
        }
        text
    }

    fn parse(text: &str) -> Option<Self> {
        let mut lines = text.trim().lines();
        let word = lines.next()?.trim();
        let mut settings = Self {
            mode: LookMode::ALL.into_iter().find(|m| m.value() == word)?,
            ..Self::default()
        };
        let degrees = |value: &str| value.parse().ok().filter(|&d| d <= Self::STEEPEST);
        for line in lines {
            let (name, value) = line.trim().split_once(' ')?;
            match name {
                "up" => settings.up = degrees(value)?,
                "down" => settings.down = degrees(value)?,
                "return" => {
                    settings.returns = Return::ALL.into_iter().find(|r| r.value() == value)?;
                }
                _ => return None,
            }
        }
        Some(settings)
    }
}

#[derive(Default)]
pub(super) struct LookPreferences {
    pub(super) settings: LookSettings,
    /// What the file holds, or was last asked to hold.
    kept: LookSettings,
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
        let settings = read(&path)?;
        Ok(Self {
            settings,
            kept: settings,
            path: Some(path),
        })
    }

    /// Keep a change on disk. It already applies, even if it can't be kept, and a failure is
    /// reported once.
    pub(super) fn save(&mut self, project: &Path) -> io::Result<()> {
        if self.settings == self.kept {
            return Ok(());
        }
        self.kept = self.settings;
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
        file.write_all(self.settings.text().as_bytes())?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(())
    }
}

fn parent(path: &Path) -> io::Result<&Path> {
    path.parent()
        .ok_or_else(|| io::Error::other("Expected an editor settings folder"))
}

fn read(path: &Path) -> io::Result<LookSettings> {
    match fs::symlink_metadata(path) {
        Ok(meta) if !meta.is_file() => {
            return Err(io::Error::other("Expected a regular Preview settings file"));
        }
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(LookSettings::default()),
        Err(e) => return Err(e),
    }
    let mut text = String::new();
    fs::File::open(path)?.take(257).read_to_string(&mut text)?;
    (text.len() <= 256)
        .then(|| LookSettings::parse(&text))
        .flatten()
        .ok_or_else(|| io::Error::other("Invalid Preview free-look preference"))
}

#[cfg(test)]
mod tests {
    use super::*;

    impl From<LookMode> for LookSettings {
        fn from(mode: LookMode) -> Self {
            Self {
                mode,
                ..Self::default()
            }
        }
    }

    #[test]
    fn preview_look_preference_is_per_user_and_does_not_touch_projects() {
        let root = tempfile::tempdir().unwrap();
        let config = root.path().join("config/bdrpg/preview-look.conf");
        let project = root.path().join("first");
        let other = root.path().join("other");
        fs::create_dir(&project).unwrap();
        fs::create_dir(&other).unwrap();
        let mut pref = LookPreferences::from_path(config.clone(), &project).unwrap();
        assert_eq!(pref.settings, LookSettings::default());
        pref.save(&project).unwrap();
        assert!(!config.exists(), "nothing changed yet");
        let usual = LookSettings::default();
        for (settings, text) in [
            (LookMode::Full.into(), "full\n"),
            (LookMode::Off.into(), "off\n"),
            (LookSettings { up: 90, ..usual }, "limited\nup 90\n"),
            (
                LookSettings {
                    mode: LookMode::Full,
                    up: 0,
                    down: 7,
                    returns: Return::Move,
                },
                "full\nup 0\ndown 7\nreturn move\n",
            ),
            (
                LookSettings {
                    returns: Return::Key,
                    ..usual
                },
                "limited\nreturn key\n",
            ),
            (usual, "limited\n"),
        ] {
            pref.settings = settings;
            pref.save(&project).unwrap();
            assert_eq!(fs::read_to_string(&config).unwrap(), text);
            let read = LookPreferences::from_path(config.clone(), &other).unwrap();
            assert_eq!(read.settings, settings);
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
        pref.settings = LookMode::Off.into();
        assert!(pref.save(&project).is_err());
        assert_eq!(pref.settings, LookMode::Off.into());
        assert!(pref.save(&project).is_ok(), "one change fails once");
        assert!(!destination.parent().unwrap().exists());
        let invalid = root.path().join("preview-look.conf");
        let mut pref = LookPreferences::from_path(invalid.clone(), &project).unwrap();
        fs::write(&invalid, b"something new").unwrap();
        assert!(LookPreferences::from_path(invalid.clone(), &project).is_err());
        pref.settings = LookMode::Full.into();
        assert!(pref.save(&project).is_err());
        assert_eq!(pref.settings, LookMode::Full.into());
        assert_eq!(fs::read(invalid).unwrap(), b"something new");
    }

    #[test]
    fn a_preference_with_anything_unknown_is_refused_whole() {
        let ok = |text: &str| LookSettings::parse(text);
        assert_eq!(ok("full"), Some(LookMode::Full.into()));
        assert_eq!(ok("off\r\nup 5\r\n").map(|s| s.up), Some(5));
        for text in [
            "",
            "wide",
            "up 5",
            "full\nup",
            "full\nup 91",
            "full\ndown -1",
            "full\nup 4.5",
            "full\nleft 5",
            "full\nreturn later",
        ] {
            assert_eq!(ok(text), None, "{text:?}");
        }
    }
}
