//! Directory projects publish their cardinal maps together in project.json.
use crate::dungeon::{Dungeon, Edit, EditError, EditOutcome, UndoLog};
use crate::records::MapRecords;
use crate::storage::binding::replace;
pub use crate::storage::binding::{Baseline, Binding};
use crate::storage::{create_snapshot, in_folder, sync_folder, SaveError, SaveReport};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::collections::{btree_map::Entry, BTreeMap};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const MANIFEST: &str = "project.json";
const FORMAT: &str = "bendy-dungeon-project";
// Version 3 makes the boundary records authoritative even when Auto Wall is on.
// A missing record in version 2 could have implied a derived wall; relabeling it
// would silently change the map. Earlier projects are refused, not migrated.
const PROJECT_VERSION: u32 = 3;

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
    metadata: Metadata,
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
}

#[derive(Default, Debug)]
pub struct Project {
    maps: BTreeMap<MapId, ProjectMap>,
    last_map_id: u64,
    metadata: Metadata,
    owner: Arc<()>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: String,
    project_version: u32,
    last_map_id: u64,
    maps: Vec<MapEntry>,
    #[serde(default)]
    metadata: Metadata,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MapEntry {
    id: MapId,
    name: String,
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

fn read_manifest(path: &Path) -> io::Result<(File, Vec<u8>)> {
    let mut file = open_manifest(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok((file, bytes))
}

/// Why [`Project::edit_map`] made no revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MapEditError {
    UnknownMap(MapId),
    Edit(EditError),
}

impl fmt::Display for MapEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownMap(id) => write!(f, "the project has no map {}", id.0),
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
                "more than one floor in cell ({}, {}) could move to elevation {} (AmbiguousFloorReplacement)",
                cell.x, cell.z, cell.level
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

/// Why [`Project::open`] rejects a manifest, and why a save refuses to replace one.
#[derive(Debug)]
pub enum ManifestProblem {
    /// The file ends before its JSON value does.
    Truncated,
    /// Bad syntax, or JSON that does not have the shape of a manifest.
    InvalidJson(serde_json::Error),
    UnsupportedFormat(String),
    UnsupportedProjectVersion(u32),
    /// A supported version that breaks a rule of the format, such as a broken record.
    InvalidProject(io::Error),
}

impl fmt::Display for ManifestProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => f.write_str("the file is truncated"),
            Self::InvalidJson(err) => write!(f, "invalid JSON: {err}"),
            Self::UnsupportedFormat(format) => write!(f, "unsupported format {format:?}"),
            Self::UnsupportedProjectVersion(version) if *version < PROJECT_VERSION => write!(
                f,
                "an earlier version of BDRPG saved this project (version {version}); this build opens only version {PROJECT_VERSION}"
            ),
            Self::UnsupportedProjectVersion(version) => write!(
                f,
                "project version {version} is not supported by this build, which reads version {PROJECT_VERSION}"
            ),
            Self::InvalidProject(err) => write!(f, "invalid project: {err}"),
        }
    }
}

impl std::error::Error for ManifestProblem {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidJson(err) => Some(err),
            Self::InvalidProject(err) => Some(err),
            _ => None,
        }
    }
}

impl From<ManifestProblem> for io::Error {
    fn from(problem: ManifestProblem) -> Self {
        Self::new(io::ErrorKind::InvalidData, problem)
    }
}

/// A manifest that this build can't read. [`Project::save_as`] can keep its bytes in a sidecar
/// and then save.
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
        self.problem.source()
    }
}

/// What a folder holds where [`Project::save_as`] would write. Giving it to the save agrees to
/// replace exactly this and nothing else, so ask the user first about anything but `Nothing`.
#[derive(Debug)]
pub enum Found {
    /// No `project.json`, and maybe no folder either.
    Nothing,
    /// A project that opens.
    Project(Baseline),
    /// A file this build can't read. The save keeps a copy of it.
    Unreadable(Baseline, UnreadableManifest),
}

impl Found {
    /// Fails on what no save may replace: a project from an earlier version, and a
    /// `project.json` that is not a regular file or can't be opened.
    pub fn look(directory: &Path) -> Result<Self, SaveError> {
        let path = directory.join(MANIFEST);
        let baseline = match Baseline::read(directory, || read_manifest(&path)) {
            Ok(baseline) => baseline,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Self::Nothing),
            Err(err) => return Err(SaveError::BeforeReplace(err)),
        };
        match Project::decode(baseline.bytes()) {
            Ok(_) => Ok(Self::Project(baseline)),
            Err(ManifestProblem::UnsupportedProjectVersion(version))
                if version < PROJECT_VERSION =>
            {
                Err(SaveError::BeforeReplace(io::Error::other(
                    "this folder holds a project saved by an earlier version of BDRPG; choose another folder",
                )))
            }
            Err(problem) => Ok(Self::Unreadable(
                baseline,
                UnreadableManifest { path, problem },
            )),
        }
    }
}

/// Claim the first free `project.unreadable-N.json`, and return that name. The create-only publish
/// fails on an existing name, so concurrent recoveries never share a sidecar.
fn preserve_unreadable(directory: &Path, original: &[u8]) -> io::Result<String> {
    for n in 1u64.. {
        let sidecar = format!("project.unreadable-{n}.json");
        match create_snapshot(&directory.join(&sidecar), |out| out.write_all(original)) {
            Ok(()) => return Ok(sidecar),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err),
        }
    }
    unreachable!("sidecar numbers exhausted")
}

impl Project {
    /// Save to a new folder. Its parent must exist, and nothing may use its name.
    pub fn create_new(&self, directory: &Path) -> Result<SaveReport, SaveError> {
        in_folder(directory, true, sync_folder, || {
            self.publish(directory, &Found::Nothing)
        })
        .map(|(_, report)| report)
    }

    fn encode(&self) -> io::Result<Vec<u8>> {
        let manifest = Manifest {
            format: FORMAT.into(),
            project_version: PROJECT_VERSION,
            last_map_id: self.last_map_id,
            maps: self
                .maps
                .iter()
                .map(|(&id, map)| MapEntry {
                    id,
                    name: map.name.clone(),
                    records: map.dungeon.records(),
                    metadata: map.metadata.clone(),
                })
                .collect(),
            metadata: self.metadata.clone(),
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
                metadata: Metadata::default(),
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
        let (_, bytes) = read_manifest(&directory.join(MANIFEST))?;
        Ok(Self::decode(&bytes)?)
    }

    /// Open a project to edit, with what [`Project::save_bound`] needs to save over it.
    pub fn open_bound(directory: &Path) -> io::Result<(Self, Binding)> {
        let baseline = Baseline::read(directory, || read_manifest(&directory.join(MANIFEST)))?;
        let project = Self::decode(baseline.bytes())?;
        let binding = Binding::new(directory, &project.owner, baseline);
        Ok((project, binding))
    }

    fn decode(bytes: &[u8]) -> Result<Self, ManifestProblem> {
        // Another version may change every other field.
        #[derive(Deserialize)]
        struct Header {
            format: String,
            project_version: u32,
        }
        let header: Header = serde_json::from_slice(bytes).map_err(|err| {
            if err.is_eof() {
                ManifestProblem::Truncated
            } else {
                ManifestProblem::InvalidJson(err)
            }
        })?;
        if header.format != FORMAT {
            return Err(ManifestProblem::UnsupportedFormat(header.format));
        }
        if header.project_version != PROJECT_VERSION {
            return Err(ManifestProblem::UnsupportedProjectVersion(
                header.project_version,
            ));
        }
        serde_json::from_slice(bytes)
            .map_err(io::Error::from)
            .and_then(Self::from_manifest)
            .map_err(ManifestProblem::InvalidProject)
    }

    fn from_manifest(file: Manifest) -> io::Result<Self> {
        let mut project = Self {
            maps: BTreeMap::new(),
            last_map_id: file.last_map_id,
            metadata: file.metadata,
            owner: Arc::new(()),
        };
        for map in file.maps {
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

    /// Save in an existing folder over whatever project it holds, without asking. The editor
    /// never does this: use [`Project::save_as`] with what the user agreed to replace.
    /// A manifest this build cannot read is left in place and reported as
    /// [`SaveError::Unreadable`].
    pub fn save(&self, directory: &Path) -> Result<SaveReport, SaveError> {
        match Found::look(directory)? {
            Found::Unreadable(_, manifest) => Err(SaveError::Unreadable(manifest)),
            found => self.publish(directory, &found).map(|(_, report)| report),
        }
    }

    /// Save to `directory` in place of exactly what was `found` there, and bind to the new file.
    /// If the folder holds anything else by now, nothing is written ([`SaveError::Changed`]).
    /// With [`Found::Nothing`] the folder is made if its parent exists.
    ///
    /// An unreadable manifest's bytes are first published unchanged to the first free
    /// `project.unreadable-N.json`. If the sidecar cannot be published and synced, nothing is
    /// replaced. The sidecar stays if the save that follows fails, so a retry adds another.
    pub fn save_as(
        &self,
        directory: &Path,
        found: Found,
    ) -> Result<(Binding, SaveReport), SaveError> {
        match found {
            Found::Nothing => in_folder(directory, false, sync_folder, || {
                self.publish(directory, &found)
            }),
            _ => self.publish(directory, &found),
        }
    }

    fn publish(&self, directory: &Path, found: &Found) -> Result<(Binding, SaveReport), SaveError> {
        let expected = match found {
            Found::Nothing => None,
            Found::Project(baseline) | Found::Unreadable(baseline, _) => Some(baseline),
        };
        let mut kept = None;
        let (baseline, unsynced) = replace(directory, expected, |folder| {
            if let Found::Unreadable(old, _) = found {
                kept = Some(directory.join(preserve_unreadable(folder, old.bytes())?));
            }
            self.encode()
        })?;
        let binding = Binding::new(directory, &self.owner, baseline);
        Ok((binding, SaveReport { kept, unsynced }))
    }

    /// Save over the file this project was opened from or last saved as. If anything else
    /// changed that file or its folder, nothing is written ([`SaveError::Changed`]).
    pub fn save_bound(&self, binding: &mut Binding) -> Result<SaveReport, SaveError> {
        binding.save(&self.owner, || self.encode())
    }
}
