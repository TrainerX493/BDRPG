//! V1 directory projects publish their cardinal maps together in project.json.
mod graded;
mod start_facing;

use crate::dungeon::{Dungeon, Edit, EditError, EditOutcome, UndoLog};
use crate::records::MapRecords;
use crate::spatial::Side;
pub use crate::storage::copy::{CopySaveError, SavedCopy};
use crate::storage::{create_project, create_snapshot, save_atomic, CreateError, SaveError};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::collections::{btree_map::Entry, BTreeMap};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const MANIFEST: &str = "project.json";
const FORMAT: &str = "bendy-dungeon-project";
const PROJECT_VERSION: u32 = 1;
const CARDINAL_VERSION: u32 = 2;
const GRADED_VERSION: u32 = 3;
const COPY_MARKER_V1: &str = "1";

// An optional payload is opaque to the editor. Preserve even numbers outside Rust's numeric range.
type Metadata = Box<RawValue>;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct MapId(pub u64);

/// Map edits, undo and redo go through [`Project`], so every change reaches its history.
///
/// ```compile_fail
/// # use bdrpg::project::Project;
/// # let mut project = Project::default();
/// # let id = project.add_map("A".into(), Default::default()).unwrap();
/// let mut map = project.remove_map(id).unwrap();
/// map.dungeon = Default::default();
/// ```
#[derive(Debug)]
pub struct ProjectMap {
    pub name: String,
    dungeon: Dungeon,
    history: UndoLog,
    metadata: start_facing::MapMetadata,
}

impl ProjectMap {
    pub fn dungeon(&self) -> &Dungeon {
        &self.dungeon
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// Number of past snapshots retained by this map's Undo history.
    pub fn retained_undo_depth(&self) -> usize {
        self.history.retained_undo_depth()
    }

    /// The iterators yield Undo snapshots oldest first and Redo snapshots in replay order.
    #[cfg(feature = "retained-history-test-observer")]
    #[doc(hidden)]
    pub fn retained_snapshots_for_test(
        &self,
    ) -> (
        impl ExactSizeIterator<Item = &Dungeon> + '_,
        impl ExactSizeIterator<Item = &Dungeon> + '_,
    ) {
        self.history.retained_snapshots_for_test()
    }

    pub fn start_facing_editable(&self) -> bool {
        self.metadata.start_facing_editable()
    }

    fn metadata_for_save(&self) -> serde_json::Result<Metadata> {
        self.metadata
            .encoded(self.dungeon.start().zip(self.dungeon.start_facing()))
    }
}

#[derive(Default, Debug)]
pub struct Project {
    maps: BTreeMap<MapId, ProjectMap>,
    last_map_id: u64,
    metadata: Metadata,
    copy_owner: Arc<()>,
}

#[derive(Serialize)]
struct Manifest<R> {
    format: String,
    project_version: u32,
    last_map_id: u64,
    maps: Vec<CardinalMap<R>>,
    metadata: Metadata,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CardinalMap<R> {
    id: MapId,
    name: String,
    cardinal_version: u32,
    records: R,
    #[serde(default)]
    metadata: Metadata,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CopyManifest<R> {
    format: String,
    project_version: u32,
    last_map_id: u64,
    maps: Vec<CardinalMap<R>>,
    #[serde(default)]
    metadata: Metadata,
    #[serde(default, deserialize_with = "present_marker")]
    created_copy: Option<Metadata>,
}

fn present_marker<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Metadata>, D::Error> {
    Metadata::deserialize(d).map(Some)
}

#[derive(Serialize)]
#[serde(untagged)]
enum Canonical {
    Whole(MapRecords),
    Graded(graded::Records),
}

impl Canonical {
    fn new(dungeon: &Dungeon) -> Self {
        if dungeon.requires_v3() {
            Self::Graded(graded::Records(dungeon.records()))
        } else {
            Self::Whole(dungeon.records())
        }
    }

    fn version(&self) -> u32 {
        match self {
            Self::Whole(_) => CARDINAL_VERSION,
            Self::Graded(_) => GRADED_VERSION,
        }
    }
}

/// Canonical authored records for stable fingerprints, independent of the project envelope.
pub fn canonical_records(dungeon: &Dungeon) -> impl Serialize {
    Canonical::new(dungeon)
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

/// Why [`Project::edit_map`] made no revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MapEditError {
    UnknownMap(MapId),
    StartFacingUnavailable,
    Edit(EditError),
}

impl fmt::Display for MapEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownMap(id) => write!(f, "the project has no map {}", id.0),
            Self::StartFacingUnavailable => {
                f.write_str("this map's existing metadata cannot store Start facing")
            }
            Self::Edit(EditError::IdExhausted) => {
                f.write_str("the map has no free IDs left (IdExhausted)")
            }
            Self::Edit(EditError::Occupied(cell)) => write!(
                f,
                "cell ({}, {}) at elevation {} already has a floor (Occupied)",
                cell.x, cell.z, cell.level
            ),
            Self::Edit(EditError::AmbiguousFloorReplacement(cell)) => write!(
                f,
                "multiple nearby editable floors match cell ({}, {}); choose an exact height instead (AmbiguousFloorReplacement)",
                cell.x, cell.z
            ),
            Self::Edit(EditError::EdgeOccupied(edge)) => {
                let [[ax, az], [bx, bz]] = edge.endpoints();
                write!(
                    f,
                    "the side from ({ax}, {az}) to ({bx}, {bz}) at elevation {} already has a \
                     boundary (EdgeOccupied)",
                    edge.level()
                )
            }
            Self::Edit(err) => write!(f, "{err:?}"),
        }
    }
}

impl std::error::Error for MapEditError {}

/// Why a save refuses to replace an existing manifest whose bytes [`Project::open`] rejects.
#[derive(Debug)]
pub enum ManifestProblem {
    /// The file ends before its JSON value does.
    Truncated,
    /// Bad syntax, or JSON that does not have the shape of a manifest.
    InvalidJson(serde_json::Error),
    UnsupportedFormat(String),
    UnsupportedProjectVersion(u32),
    UnsupportedCardinalVersion(u32),
    /// Supported versions that [`Project::open`] still rejects, such as a broken record.
    InvalidProject(io::Error),
}

impl fmt::Display for ManifestProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => f.write_str("the file is truncated"),
            Self::InvalidJson(err) => write!(f, "invalid JSON: {err}"),
            Self::UnsupportedFormat(format) => write!(f, "unsupported format {format:?}"),
            Self::UnsupportedProjectVersion(version) => write!(
                f,
                "project version {version} is not supported by this build, which reads version {PROJECT_VERSION}"
            ),
            Self::UnsupportedCardinalVersion(version) => {
                write!(f, "cardinal map version {version} is not supported by this build")
            }
            Self::InvalidProject(err) => write!(f, "invalid project: {err}"),
        }
    }
}

/// A manifest that a save refused to replace. [`Project::save_preserving_unreadable`]
/// keeps its bytes in a sidecar and then saves.
#[derive(Debug)]
pub struct UnreadableManifest {
    pub path: PathBuf,
    pub problem: ManifestProblem,
}

impl fmt::Display for UnreadableManifest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.problem)
    }
}

impl std::error::Error for UnreadableManifest {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.problem {
            ManifestProblem::InvalidJson(err) => Some(err),
            ManifestProblem::InvalidProject(err) => Some(err),
            _ => None,
        }
    }
}

enum Destination {
    Absent,
    Current,
    V1(Vec<u8>),
    Unreadable(Vec<u8>, ManifestProblem),
}

fn unsupported_cardinal_destination(
    versions: impl IntoIterator<Item = u32>,
) -> io::Result<Option<u32>> {
    let mut unsupported = None;
    for version in versions {
        match version {
            1 | CARDINAL_VERSION => {}
            GRADED_VERSION => {
                return Err(io::Error::other(
                    "this project uses the graded format; choose a separate new folder",
                ))
            }
            _ => {
                unsupported.get_or_insert(version);
            }
        }
    }
    Ok(unsupported)
}

/// Inspect the destination on save so Save As also protects an existing project.
fn inspect_destination(path: &Path) -> io::Result<Destination> {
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
    // A later named manifest may change every other field.
    #[derive(Deserialize)]
    struct Header {
        format: String,
        project_version: u32,
    }
    let mut bytes = Vec::new();
    match open_manifest(path) {
        Ok(mut file) => file.read_to_end(&mut bytes)?,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Destination::Absent),
        Err(err) => return Err(err),
    };
    let (format, project_version, maps) = match serde_json::from_slice::<Versions>(&bytes) {
        Ok(v) => (v.format, v.project_version, v.maps),
        Err(err) if err.is_eof() => {
            return Ok(Destination::Unreadable(bytes, ManifestProblem::Truncated))
        }
        Err(err) => match serde_json::from_slice::<Header>(&bytes) {
            Ok(h) if h.format != FORMAT || h.project_version != PROJECT_VERSION => {
                (h.format, h.project_version, Vec::new())
            }
            _ => {
                return Ok(Destination::Unreadable(
                    bytes,
                    ManifestProblem::InvalidJson(err),
                ))
            }
        },
    };
    let problem = if format != FORMAT {
        ManifestProblem::UnsupportedFormat(format)
    } else if project_version != PROJECT_VERSION {
        ManifestProblem::UnsupportedProjectVersion(project_version)
    } else if let Some(version) =
        unsupported_cardinal_destination(maps.iter().map(|map| map.cardinal_version))?
    {
        ManifestProblem::UnsupportedCardinalVersion(version)
    } else if let Err(err) = Project::decode(&bytes) {
        ManifestProblem::InvalidProject(err)
    } else if maps.iter().all(|m| m.cardinal_version == CARDINAL_VERSION) {
        return Ok(Destination::Current);
    } else {
        return Ok(Destination::V1(bytes));
    };
    Ok(Destination::Unreadable(bytes, problem))
}

fn backup_before_migration(directory: &Path, original: &[u8]) -> io::Result<()> {
    let backup = directory.join("project.pre-v2.json");
    match create_snapshot(&backup, |out| out.write_all(original)) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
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
        result => result,
    }
}

/// Claim the first free `project.unreadable-N.json`. The create-only publish
/// fails on an existing name, so concurrent recoveries never share a sidecar.
fn preserve_unreadable(directory: &Path, original: &[u8]) -> io::Result<PathBuf> {
    for n in 1u64.. {
        let sidecar = directory.join(format!("project.unreadable-{n}.json"));
        match create_snapshot(&sidecar, |out| out.write_all(original)) {
            Ok(()) => return Ok(sidecar),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err),
        }
    }
    unreachable!("sidecar numbers exhausted")
}

impl Project {
    /// Describes the current maps, not the version of a file on disk.
    pub fn requires_v3(&self) -> bool {
        self.maps.values().any(|map| map.dungeon.requires_v3())
    }

    /// Publish a complete project in a new directory without touching any existing project.
    pub fn create_new(&self, directory: &Path) -> Result<(), CreateError> {
        create_project(directory, |out| {
            let file = Manifest {
                format: FORMAT.into(),
                project_version: PROJECT_VERSION,
                last_map_id: self.last_map_id,
                metadata: self.metadata.clone(),
                maps: self
                    .maps
                    .iter()
                    .map(|(&id, map)| {
                        let records = Canonical::new(&map.dungeon);
                        Ok(CardinalMap {
                            id,
                            name: map.name.clone(),
                            cardinal_version: records.version(),
                            records,
                            metadata: map.metadata_for_save()?,
                        })
                    })
                    .collect::<serde_json::Result<_>>()?,
            };
            let mut writer = BufWriter::new(out);
            serde_json::to_writer_pretty(&mut writer, &file)?;
            writer.write_all(b"\n")?;
            writer.flush()
        })
    }

    /// Publish an editable v3 copy only at a fresh directory. A warning means it exists.
    pub fn create_graded_copy(
        &self,
        directory: &Path,
    ) -> io::Result<(SavedCopy, Option<io::Error>)> {
        SavedCopy::create(directory, self.marked_bytes()?, &self.copy_owner)
    }

    /// Save only to the marked copy the caller opened or created. A warning means it was saved.
    pub fn save_inside_copy(
        &self,
        copy: &mut SavedCopy,
    ) -> Result<Option<io::Error>, CopySaveError> {
        copy.save(&self.copy_owner, || self.marked_bytes())
    }

    fn marked_bytes(&self) -> io::Result<Vec<u8>> {
        if self.maps.is_empty() {
            return Err(invalid("a graded copy must contain at least one map"));
        }
        let manifest = CopyManifest {
            format: FORMAT.into(),
            project_version: PROJECT_VERSION,
            last_map_id: self.last_map_id,
            maps: self
                .maps
                .iter()
                .map(|(&id, map)| {
                    Ok(CardinalMap {
                        id,
                        name: map.name.clone(),
                        cardinal_version: GRADED_VERSION,
                        records: graded::Records(map.dungeon.records()),
                        metadata: map.metadata_for_save()?,
                    })
                })
                .collect::<serde_json::Result<_>>()?,
            metadata: self.metadata.clone(),
            created_copy: Some(RawValue::from_string(COPY_MARKER_V1.into())?),
        };
        let mut bytes = serde_json::to_vec_pretty(&manifest)?;
        bytes.push(b'\n');
        Ok(bytes)
    }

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
                metadata: start_facing::MapMetadata::new(Metadata::default(), dungeon.start()),
                dungeon,
                history: UndoLog::default(),
            },
        );
        self.last_map_id = id.0;
        Ok(id)
    }

    pub fn remove_map(&mut self, id: MapId) -> Option<ProjectMap> {
        self.maps.remove(&id)
    }

    /// Like adding and removing maps, renaming stays outside map history.
    pub fn rename_map(&mut self, id: MapId, name: String) -> bool {
        self.maps.get_mut(&id).map(|map| map.name = name).is_some()
    }

    pub fn edit_map(&mut self, id: MapId, edits: &[Edit]) -> Result<(), MapEditError> {
        self.edit_map_with_outcome(id, edits).map(|_| ())
    }

    /// Apply a validated edit batch and report whether it committed a new undo step.
    /// An unchanged batch leaves the map and its undo and redo history intact.
    pub fn edit_map_with_outcome(
        &mut self,
        id: MapId,
        edits: &[Edit],
    ) -> Result<EditOutcome, MapEditError> {
        let map = self.maps.get_mut(&id).ok_or(MapEditError::UnknownMap(id))?;
        if edits
            .iter()
            .any(|edit| matches!(edit, Edit::SetStartFacing(_, _)))
            && !map.start_facing_editable()
        {
            return Err(MapEditError::StartFacingUnavailable);
        }
        map.history
            .commit(&mut map.dungeon, edits)
            .map_err(MapEditError::Edit)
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
        Self::open_with_source(directory).map(|(project, _)| project)
    }

    /// Also report whether this manifest contained a cardinal v3 map.
    pub fn open_with_source(directory: &Path) -> io::Result<(Self, bool)> {
        let mut bytes = Vec::new();
        open_manifest(&directory.join(MANIFEST))?.read_to_end(&mut bytes)?;
        Self::decode(&bytes)
    }

    /// Open a validated project and bind saving only if its manifest is a marked v3 copy.
    pub fn open_with_copy(directory: &Path) -> io::Result<(Self, bool, Option<SavedCopy>)> {
        let directory_fd = SavedCopy::read_directory(directory);
        let mut file = open_manifest(&directory.join(MANIFEST))?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let (project, has_v3, marked) = Self::decode_with_marker(&bytes)?;
        let copy = if marked {
            directory_fd
                .and_then(|d| SavedCopy::bind(directory, d, file, bytes, &project.copy_owner))
        } else {
            None
        };
        Ok((project, has_v3, copy))
    }

    fn decode(bytes: &[u8]) -> io::Result<(Self, bool)> {
        Self::decode_with_marker(bytes).map(|(project, has_v3, _)| (project, has_v3))
    }

    fn decode_with_marker(bytes: &[u8]) -> io::Result<(Self, bool, bool)> {
        let file: CopyManifest<&RawValue> = serde_json::from_slice(bytes)?;
        if file.format != FORMAT || file.project_version != PROJECT_VERSION {
            return Err(invalid(format!(
                "unsupported project format {:?} version {}",
                file.format, file.project_version
            )));
        }
        let source_has_v3 = file
            .maps
            .iter()
            .any(|m| m.cardinal_version == GRADED_VERSION);
        if file.created_copy.is_some() {
            if !source_has_v3 {
                return Err(invalid("created_copy requires cardinal v3 maps"));
            }
            if bytes.iter().find(|byte| !byte.is_ascii_whitespace()) != Some(&b'{') {
                return Err(invalid("created_copy must be a named project field"));
            }
        }
        let marked = source_has_v3
            && file
                .maps
                .iter()
                .all(|m| m.cardinal_version == GRADED_VERSION)
            && file
                .created_copy
                .as_ref()
                .is_some_and(|m| m.get() == COPY_MARKER_V1);
        let mut project = Self {
            maps: BTreeMap::new(),
            last_map_id: file.last_map_id,
            metadata: file.metadata,
            copy_owner: Arc::new(()),
        };
        for map in file.maps {
            let records = match map.cardinal_version {
                GRADED_VERSION => serde_json::from_str::<graded::Records>(map.records.get())?.0,
                1 | CARDINAL_VERSION => serde_json::from_str::<MapRecords>(map.records.get())?,
                version => {
                    return Err(invalid(format!(
                        "map {}: unsupported cardinal version {version}",
                        map.id.0
                    )))
                }
            };
            let problem = match (map.cardinal_version, records.spatial.is_some()) {
                (CARDINAL_VERSION, false) => Some(format!(
                    "cardinal version {CARDINAL_VERSION} is missing its `spatial` records"
                )),
                (1, true) => Some("cardinal version 1 does not allow `spatial` records".into()),
                _ => None,
            };
            if let Some(problem) = problem {
                return Err(invalid(format!("map {}: {problem}", map.id.0)));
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
            let mut dungeon = Dungeon::from_records(&records)
                .map_err(|err| invalid(format!("map {}: {err:?}", map.id.0)))?;
            let metadata = start_facing::MapMetadata::new(map.metadata, dungeon.start());
            if let Some(start) = dungeon.start() {
                let facing = metadata.facing(start);
                if facing != Side::North {
                    dungeon = dungeon
                        .edited(&[Edit::SetStartFacing(start, facing)])
                        .map_err(|err| invalid(format!("map {}: {err:?}", map.id.0)))?;
                }
            }
            slot.insert(ProjectMap {
                name: map.name,
                dungeon,
                history: UndoLog::default(),
                metadata,
            });
        }
        Ok((project, source_has_v3, marked))
    }

    /// Atomically replace the manifest inside an existing project directory.
    /// A manifest this build cannot read is left in place and reported as
    /// [`SaveError::Unreadable`].
    pub fn save(&self, directory: &Path) -> Result<(), SaveError> {
        self.save_to(directory, false).map(drop)
    }

    /// Save, first publishing an unreadable manifest's bytes unchanged to the first
    /// free `project.unreadable-N.json` and returning that path. If the sidecar
    /// cannot be published and synced, nothing is replaced. The sidecar stays if the
    /// save that follows fails, so a retry adds another. A readable manifest is saved
    /// over normally and returns `None`.
    pub fn save_preserving_unreadable(
        &self,
        directory: &Path,
    ) -> Result<Option<PathBuf>, SaveError> {
        self.save_to(directory, true)
    }

    fn save_to(&self, directory: &Path, preserve: bool) -> Result<Option<PathBuf>, SaveError> {
        let path = directory.join(MANIFEST);
        let sidecar = match inspect_destination(&path).map_err(SaveError::BeforeReplace)? {
            Destination::Absent | Destination::Current => None,
            Destination::V1(original) => {
                backup_before_migration(directory, &original).map_err(SaveError::BeforeReplace)?;
                None
            }
            Destination::Unreadable(original, _) if preserve => {
                Some(preserve_unreadable(directory, &original).map_err(SaveError::BeforeReplace)?)
            }
            Destination::Unreadable(_, problem) => {
                return Err(SaveError::Unreadable(UnreadableManifest { path, problem }))
            }
        };
        save_atomic(&path, |out| {
            let file = Manifest {
                format: FORMAT.into(),
                project_version: PROJECT_VERSION,
                last_map_id: self.last_map_id,
                metadata: self.metadata.clone(),
                maps: self
                    .maps
                    .iter()
                    .map(|(&id, map)| {
                        Ok(CardinalMap {
                            id,
                            name: map.name.clone(),
                            cardinal_version: CARDINAL_VERSION,
                            records: map.dungeon.records(),
                            metadata: map.metadata_for_save()?,
                        })
                    })
                    .collect::<serde_json::Result<_>>()?,
            };
            let mut writer = BufWriter::new(out);
            serde_json::to_writer_pretty(&mut writer, &file)?;
            writer.write_all(b"\n")?;
            writer.flush()
        })?;
        Ok(sidecar)
    }
}

#[cfg(test)]
mod destination_version_tests {
    use super::unsupported_cardinal_destination;

    #[test]
    fn graded_versions_require_a_separate_new_folder() {
        for versions in [&[3][..], &[2, 3], &[3, 2], &[1, 3], &[4, 3]] {
            let error = unsupported_cardinal_destination(versions.iter().copied()).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::Other);
            assert!(
                error.to_string().contains("choose a separate new folder"),
                "{versions:?}: {error}"
            );
        }
    }

    #[test]
    fn known_older_and_unknown_versions_keep_their_classification() {
        assert_eq!(unsupported_cardinal_destination([1, 2]).unwrap(), None);
        assert_eq!(
            unsupported_cardinal_destination([2, 4, 5]).unwrap(),
            Some(4)
        );
    }
}
