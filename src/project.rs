//! V1 directory projects publish their cardinal maps together in project.json.
use crate::dungeon::{Dungeon, Edit, UndoLog};
use crate::records::MapRecords;
use crate::storage::{create_snapshot, save_atomic, SaveError};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::collections::{btree_map::Entry, BTreeMap};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, BufWriter, Read, Seek, Write};
use std::path::Path;

const MANIFEST: &str = "project.json";
const FORMAT: &str = "bendy-dungeon-project";
const PROJECT_VERSION: u32 = 1;
const CARDINAL_VERSION: u32 = 2;

// An optional payload is opaque to the editor. Preserve even numbers outside Rust's numeric range.
type Metadata = Box<RawValue>;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct MapId(pub u64);

#[derive(Debug)]
pub struct ProjectMap {
    pub name: String,
    pub dungeon: Dungeon,
    history: UndoLog,
    metadata: Metadata,
}

#[derive(Default, Debug)]
pub struct Project {
    maps: BTreeMap<MapId, ProjectMap>,
    last_map_id: u64,
    metadata: Metadata,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: String,
    project_version: u32,
    last_map_id: u64,
    maps: Vec<CardinalMap>,
    #[serde(default)]
    metadata: Metadata,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CardinalMap {
    id: MapId,
    name: String,
    cardinal_version: u32,
    records: MapRecords,
    #[serde(default)]
    metadata: Metadata,
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn open_manifest(path: &Path) -> io::Result<File> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(invalid("project.json must be a regular file"));
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // A racing replacement with a symlink or FIFO cannot redirect or block this open.
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(invalid("project.json must be a regular file"));
    }
    Ok(file)
}

/// Inspect the destination on save so Save As also protects an existing older project.
fn backup_before_migration(directory: &Path) -> io::Result<()> {
    // Mirror the field order of Manifest and CardinalMap so named and positional
    // manifests are both understood. Fields not needed here are skipped unparsed.
    #[derive(Deserialize)]
    #[allow(dead_code)]
    struct Versions {
        format: String,
        project_version: u32,
        last_map_id: IgnoredAny,
        maps: Vec<MapVersion>,
        #[serde(default)]
        metadata: Option<IgnoredAny>,
    }
    #[derive(Deserialize)]
    #[allow(dead_code)]
    struct MapVersion {
        id: IgnoredAny,
        name: IgnoredAny,
        cardinal_version: u32,
        records: IgnoredAny,
        #[serde(default)]
        metadata: Option<IgnoredAny>,
    }
    let mut source = match open_manifest(&directory.join(MANIFEST)) {
        Ok(file) => file,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err),
    };
    let versions: Versions = serde_json::from_reader(BufReader::new(&source))?;
    if versions.format != FORMAT
        || versions.project_version != PROJECT_VERSION
        || versions
            .maps
            .iter()
            .any(|m| !matches!(m.cardinal_version, 1 | CARDINAL_VERSION))
    {
        return Err(invalid(
            "cannot overwrite a project with an unsupported version",
        ));
    }
    if versions
        .maps
        .iter()
        .all(|m| m.cardinal_version == CARDINAL_VERSION)
    {
        return Ok(());
    }
    source.rewind()?;
    let mut original = Vec::new();
    source.read_to_end(&mut original)?;
    let backup = directory.join("project.pre-v2.json");
    match create_snapshot(&backup, |out| out.write_all(&original)) {
        Ok(()) => Ok(()),
        Err(SaveError::BeforeReplace(err)) if err.kind() == io::ErrorKind::AlreadyExists => {
            let mut previous = Vec::new();
            open_manifest(&backup)?.read_to_end(&mut previous)?;
            if previous != original {
                return Err(invalid(
                    "existing migration backup differs from project.json",
                ));
            }
            // A previous backup publication might have failed during directory sync.
            #[cfg(unix)]
            File::open(directory)?.sync_all()?;
            Ok(())
        }
        Err(SaveError::BeforeReplace(err) | SaveError::AfterReplace(err)) => Err(err),
    }
}

impl Project {
    pub fn maps(&self) -> &BTreeMap<MapId, ProjectMap> {
        &self.maps
    }

    pub fn add_map(&mut self, name: String, dungeon: Dungeon) -> io::Result<MapId> {
        let id = MapId(
            self.last_map_id
                .checked_add(1)
                .ok_or_else(|| io::Error::other("map ID space exhausted"))?,
        );
        self.maps.insert(
            id,
            ProjectMap {
                name,
                dungeon,
                history: UndoLog::default(),
                metadata: Metadata::default(),
            },
        );
        self.last_map_id = id.0;
        Ok(id)
    }

    pub fn remove_map(&mut self, id: MapId) -> Option<ProjectMap> {
        self.maps.remove(&id)
    }

    pub fn edit_map(&mut self, id: MapId, edits: &[Edit]) -> io::Result<()> {
        let map = self.maps.get_mut(&id).ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, format!("unknown map {}", id.0))
        })?;
        map.history
            .commit(&mut map.dungeon, edits)
            .map_err(|err| invalid(format!("map {}: {err:?}", id.0)))
    }

    pub fn undo_map(&mut self, id: MapId) -> bool {
        self.maps
            .get_mut(&id)
            .is_some_and(|map| map.history.undo(&mut map.dungeon))
    }

    pub fn redo_map(&mut self, id: MapId) -> bool {
        self.maps
            .get_mut(&id)
            .is_some_and(|map| map.history.redo(&mut map.dungeon))
    }

    /// Validate all maps before publishing a project to the caller.
    pub fn open(directory: &Path) -> io::Result<Self> {
        let input = BufReader::new(open_manifest(&directory.join(MANIFEST))?);
        let file: Manifest = serde_json::from_reader(input)?;
        if file.format != FORMAT || file.project_version != PROJECT_VERSION {
            return Err(invalid(format!(
                "unsupported project format {:?} version {}",
                file.format, file.project_version
            )));
        }
        let mut project = Self {
            maps: BTreeMap::new(),
            last_map_id: file.last_map_id,
            metadata: file.metadata,
        };
        for map in file.maps {
            if !matches!(
                (map.cardinal_version, map.records.spatial.is_some()),
                (1, false) | (CARDINAL_VERSION, true)
            ) {
                return Err(invalid(format!(
                    "map {}: unsupported cardinal version {}",
                    map.id.0, map.cardinal_version
                )));
            }
            if map.id.0 == 0 || map.id.0 > project.last_map_id {
                return Err(invalid(format!(
                    "map ID {} outside allocated range",
                    map.id.0
                )));
            }
            let Entry::Vacant(slot) = project.maps.entry(map.id) else {
                return Err(invalid(format!("duplicate map ID {}", map.id.0)));
            };
            let dungeon = Dungeon::from_records(&map.records)
                .map_err(|err| invalid(format!("map {}: {err:?}", map.id.0)))?;
            slot.insert(ProjectMap {
                name: map.name,
                dungeon,
                history: UndoLog::default(),
                metadata: map.metadata,
            });
        }
        Ok(project)
    }

    /// Atomically replace the manifest inside an existing project directory.
    pub fn save(&self, directory: &Path) -> Result<(), SaveError> {
        backup_before_migration(directory).map_err(SaveError::BeforeReplace)?;
        save_atomic(&directory.join(MANIFEST), |out| {
            let file = Manifest {
                format: FORMAT.into(),
                project_version: PROJECT_VERSION,
                last_map_id: self.last_map_id,
                metadata: self.metadata.clone(),
                maps: self
                    .maps
                    .iter()
                    .map(|(&id, map)| CardinalMap {
                        id,
                        name: map.name.clone(),
                        cardinal_version: CARDINAL_VERSION,
                        records: map.dungeon.records(),
                        metadata: map.metadata.clone(),
                    })
                    .collect(),
            };
            let mut writer = BufWriter::new(out);
            serde_json::to_writer_pretty(&mut writer, &file)?;
            writer.write_all(b"\n")?;
            writer.flush()
        })
    }
}
