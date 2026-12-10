//! Editing decisions for the native editor, kept free of rendering and windowing.
#![cfg(not(target_family = "wasm"))]

mod stroke;

pub use stroke::{nearest_edge, Point, Stroke, Tool};

use bdrpg::dungeon::{Dungeon, Edit, EditError};
use bdrpg::navigation::{CompiledMap, FollowError};
use bdrpg::project::{MapEditError, MapId, Project, ProjectMap};
use bdrpg::spatial::Elevation;
use bdrpg::storage::SaveError;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

/// One open project, edited one map at a time.
pub struct Session {
    project: Project,
    directory: PathBuf,
    map: MapId,
    pub tool: Tool,
    pub elevation: Elevation,
    saved: BTreeMap<MapId, Dungeon>,
    unsaved: BTreeSet<MapId>,
    compiled: CompiledMap,
    playable: Result<(), FollowError>,
    revision: u64,
    last_revision: u64,
    undone: Vec<u64>,
    redone: Vec<u64>,
    stroke: Option<Stroke>,
}

impl Session {
    pub fn open(directory: &Path, map: Option<MapId>) -> io::Result<Self> {
        let project = Project::open(directory)
            .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", directory.display())))?;
        Self::new(project, directory.into(), map)
    }

    /// Start on `map`, or on the first map. The elevation starts at the map's start floor.
    fn new(project: Project, directory: PathBuf, map: Option<MapId>) -> io::Result<Self> {
        let map = match map {
            Some(id) if project.maps().contains_key(&id) => id,
            Some(id) => {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("the project has no map {}", id.0),
                ))
            }
            None => *project.maps().keys().next().ok_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, "the project has no maps")
            })?,
        };
        let dungeon = project.maps()[&map].dungeon();
        let elevation = dungeon
            .start()
            .or_else(|| dungeon.floors().keys().next().copied())
            .map_or(Elevation(0), |id| dungeon.floors()[&id].level);
        let compiled = dungeon.compile();
        let saved = project
            .maps()
            .iter()
            .map(|(&id, map)| (id, map.dungeon().clone()))
            .collect();
        let mut session = Self {
            project,
            directory,
            map,
            tool: Tool::Floor,
            elevation,
            saved,
            unsaved: BTreeSet::new(),
            playable: Ok(()),
            compiled,
            revision: 0,
            last_revision: 0,
            undone: Vec::new(),
            redone: Vec::new(),
            stroke: None,
        };
        session.playable = playability(&session.compiled);
        Ok(session)
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn map_id(&self) -> MapId {
        self.map
    }

    pub fn map(&self) -> &ProjectMap {
        &self.project.maps()[&self.map]
    }

    pub fn compiled(&self) -> &CompiledMap {
        &self.compiled
    }

    /// Whether a preview can start from the map's start floor.
    pub fn playable(&self) -> Result<(), FollowError> {
        self.playable
    }

    /// Identifies the displayed revision of the active map. Undo and redo return to earlier
    /// numbers; each commit takes a new one.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Whether saving would change any map in the project file.
    pub fn unsaved(&self) -> bool {
        !self.unsaved.is_empty()
    }

    /// Whether a press at `at` with the current tool would change the map.
    pub fn would_change(&self, at: Point) -> bool {
        !Stroke::new(self.tool, self.elevation, self.map().dungeon(), at)
            .edits()
            .is_empty()
    }

    pub fn stroke(&self) -> Option<&Stroke> {
        self.stroke.as_ref()
    }

    pub fn begin_stroke(&mut self, at: Point) {
        let map = self.project.maps()[&self.map].dungeon();
        self.stroke = Some(Stroke::new(self.tool, self.elevation, map, at));
    }

    pub fn extend_stroke(&mut self, to: Point) {
        if let Some(stroke) = &mut self.stroke {
            stroke.extend(self.project.maps()[&self.map].dungeon(), to);
        }
    }

    pub fn cancel_stroke(&mut self) {
        self.stroke = None;
    }

    /// Commit the stroke as one transaction. Returns whether it made a new revision.
    pub fn finish_stroke(&mut self) -> Result<bool, MapEditError> {
        let Some(stroke) = self.stroke.take() else {
            return Ok(false);
        };
        if stroke.out_of_ids() {
            return Err(MapEditError::Edit(EditError::IdExhausted));
        }
        self.commit(stroke.edits())
    }

    /// Turn the map's generated exterior walls on or off. Returns whether it made a new revision.
    pub fn set_exterior_walls(&mut self, enabled: bool) -> Result<bool, MapEditError> {
        if self.map().dungeon().exterior_walls() == enabled {
            return Ok(false);
        }
        self.commit(&[Edit::SetExteriorWalls(enabled)])
    }

    /// Every edit must change the map, so that a commit always adds one undo step.
    fn commit(&mut self, edits: &[Edit]) -> Result<bool, MapEditError> {
        if edits.is_empty() {
            return Ok(false);
        }
        self.project.edit_map(self.map, edits)?;
        self.redone.clear();
        self.undone.push(self.revision);
        self.last_revision += 1;
        self.revision = self.last_revision;
        self.refresh();
        Ok(true)
    }

    pub fn can_undo(&self) -> bool {
        self.map().can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.map().can_redo()
    }

    /// During a stroke, undo cancels the stroke instead.
    pub fn undo(&mut self) -> bool {
        if self.stroke.take().is_some() || !self.project.undo_map(self.map) {
            return false;
        }
        self.redone.push(self.revision);
        self.revision = self.undone.pop().expect("undo follows a commit");
        self.refresh();
        true
    }

    pub fn redo(&mut self) -> bool {
        if self.stroke.take().is_some() || !self.project.redo_map(self.map) {
            return false;
        }
        self.undone.push(self.revision);
        self.revision = self.redone.pop().expect("redo follows an undo");
        self.refresh();
        true
    }

    /// Save every map. After [`SaveError::AfterReplace`] the new file is visible, so it counts
    /// as saved.
    pub fn save(&mut self) -> Result<(), SaveError> {
        let result = self.project.save(&self.directory);
        if matches!(result, Ok(()) | Err(SaveError::AfterReplace(_))) {
            self.saved = self
                .project
                .maps()
                .iter()
                .map(|(&id, map)| (id, map.dungeon().clone()))
                .collect();
            self.unsaved.clear();
        }
        result
    }

    fn refresh(&mut self) {
        let dungeon = self.project.maps()[&self.map].dungeon();
        if self.saved.get(&self.map) == Some(dungeon) {
            self.unsaved.remove(&self.map);
        } else {
            self.unsaved.insert(self.map);
        }
        self.compiled = dungeon.compile();
        self.playable = playability(&self.compiled);
    }
}

fn playability(compiled: &CompiledMap) -> Result<(), FollowError> {
    compiled.try_preview().map(drop)
}
