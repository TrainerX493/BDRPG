use std::io::{self, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

#[derive(Debug)]
pub(super) struct Output {
    png: PathBuf,
    json: PathBuf,
}

impl Output {
    pub(super) fn new(png: PathBuf) -> Result<Self, String> {
        if png.extension().is_none() || !png.as_os_str().as_encoded_bytes().ends_with(b".png") {
            return Err("--capture needs a filename ending in .png".into());
        }
        let png = std::path::absolute(png).map_err(|e| e.to_string())?;
        let parent = png.parent().unwrap();
        if !parent.is_dir() {
            return Err(format!(
                "Expected a capture directory: {}",
                parent.display()
            ));
        }
        let json = png.with_extension("json");
        check_unused(&png)?;
        check_unused(&json)?;
        Ok(Self { png, json })
    }

    pub(super) fn save(&self, png: &[u8], metadata: &[u8]) -> Result<(), String> {
        let image = stage(&self.png, png)?;
        let sidecar = stage(&self.json, metadata)?;
        check_unused(&self.json)?;
        image
            .persist_noclobber(&self.png)
            .map_err(|e| format!("Could not save {}: {e}", self.png.display()))?;
        // Rolling back by name could delete a file that replaced ours.
        sidecar.persist_noclobber(&self.json).map_err(|e| {
            format!(
                "Incomplete capture: saved {} but could not save {}: {e}",
                self.png.display(),
                self.json.display()
            )
        })?;
        Ok(())
    }
}

/// A complete trace is the last file published, never a promise about unsaved frames.
pub(super) fn complete_trace(dir: &Path, data: &[u8]) -> Result<(), String> {
    let path = dir.join("trace.jsonl");
    stage(&path, data)?
        .persist_noclobber(path)
        .map_err(|e| format!("Could not save the tour trace: {e}"))?;
    Ok(())
}

fn check_unused(path: &Path) -> Result<(), String> {
    match path.symlink_metadata() {
        Ok(_) => Err(format!("Refusing to overwrite {}", path.display())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Could not check {}: {e}", path.display())),
    }
}

fn stage(path: &Path, bytes: &[u8]) -> Result<NamedTempFile, String> {
    let write = || -> io::Result<_> {
        let mut file = NamedTempFile::new_in(path.parent().unwrap())?;
        file.write_all(bytes)?;
        file.as_file().sync_all()?;
        Ok(file)
    };
    write().map_err(|e| format!("Could not stage {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn writes_png_and_json_beside_each_other() {
        let root = tempfile::tempdir().unwrap();
        let png = root.path().join("wide.view.png");
        let capture = Output::new(png.clone()).unwrap();
        capture.save(b"image", b"{}").unwrap();
        assert_eq!(fs::read(png).unwrap(), b"image");
        assert_eq!(fs::read(root.path().join("wide.view.json")).unwrap(), b"{}");
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 2);
    }

    #[test]
    fn checks_the_destination_before_rendering() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path();
        assert!(Output::new(dir.join("shot.jpg")).is_err());
        assert!(Output::new(dir.join("shot.png/")).is_err());
        assert!(Output::new(dir.join("missing/shot.png")).is_err());
        fs::create_dir(dir.join("taken.png")).unwrap();
        assert!(Output::new(dir.join("taken.png")).is_err());
        fs::write(dir.join("project.json"), b"manifest").unwrap();
        assert!(Output::new(dir.join("project.png"))
            .unwrap_err()
            .contains("project.json"));
        assert_eq!(fs::read(dir.join("project.json")).unwrap(), b"manifest");
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("missing", dir.join("link.json")).unwrap();
            assert!(Output::new(dir.join("link.png")).is_err());
        }
    }

    #[test]
    fn completed_trace_is_never_replaced() {
        let root = tempfile::tempdir().unwrap();
        complete_trace(root.path(), b"first").unwrap();
        assert!(complete_trace(root.path(), b"second").is_err());
        assert_eq!(fs::read(root.path().join("trace.jsonl")).unwrap(), b"first");
    }

    #[test]
    fn refuses_names_taken_while_rendering() {
        for occupied in ["shot.png", "shot.json"] {
            let root = tempfile::tempdir().unwrap();
            let capture = Output::new(root.path().join("shot.png")).unwrap();
            let path = root.path().join(occupied);
            fs::write(&path, b"existing").unwrap();
            assert!(capture.save(b"new", b"{}").is_err());
            assert_eq!(fs::read(path).unwrap(), b"existing");
            assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
        }
    }
}
