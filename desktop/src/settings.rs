//! Per-user editor files must not live inside an authored project.
use std::{
    env, io,
    path::{Path, PathBuf},
};

pub(crate) fn path(filename: &str) -> Result<PathBuf, String> {
    let absolute = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    absolute("XDG_CONFIG_HOME")
        .or_else(|| absolute("HOME").map(|home| home.join(".config")))
        .map(|root| root.join("bdrpg").join(filename))
        .ok_or_else(|| "Set XDG_CONFIG_HOME or HOME to an absolute path.".to_owned())
}

pub(crate) fn check_directory(directory: &Path, project: &Path) -> io::Result<()> {
    if directory
        .components()
        .any(|part| part == std::path::Component::ParentDir)
    {
        return Err(io::Error::other("Use a config path without .. components"));
    }
    let existing = directory
        .ancestors()
        .find(|path| path.exists())
        .ok_or_else(|| io::Error::other("Cannot locate the config folder"))?;
    if existing
        .canonicalize()?
        .starts_with(project.canonicalize()?)
    {
        return Err(io::Error::other(
            "Choose a config folder outside the project",
        ));
    }
    Ok(())
}
