//! Editing decisions for the native editor, kept free of rendering and windowing.
#![cfg(not(target_family = "wasm"))]

mod auto_walls;
mod clipboard;
mod fill;
mod stroke;

#[cfg(test)]
mod bend_histories;
#[cfg(test)]
mod height_cursor_readback_probe;
#[cfg(test)]
mod map_local_tile_allocation;
#[cfg(test)]
mod shared_tile_id_history;
#[cfg(test)]
mod two_map_revision_order;

pub use clipboard::{
    CellRect, ClipBoundary, ClipFloor, Clipboard, Contents, Dependents, Filter, LeftOut, Levels,
    Orientation, Placement, Problem, Removal, Selection, SideState,
};
pub use fill::{FillError, FillMode};
pub use stroke::{
    floor_paint_target, floors_paint_could_move, nearest_edge, BrushShape, BrushSize,
    FloorPaintTarget, Point, Stroke, Tool,
};

use bdrpg::dungeon::{BoundaryId, Dungeon, Edit, EditError, EditOutcome, Finish, NodeId};
use bdrpg::navigation::{CompiledMap, FollowError, LinkId, Obstruction, Travel, Traversal};
use bdrpg::project::{Binding, Found, MapEditError, MapId, Project, ProjectMap};
use bdrpg::spatial::{Cell, Edge, Elevation, Side};
use bdrpg::storage::{SaveError, SaveReport};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Brushes edit only these levels for now (owner, 2026-12-11). Maps may hold floors outside
/// them, which the editor still shows.
pub const EDITABLE_ELEVATIONS: RangeInclusive<i16> = -12..=12;

pub fn editable_elevation(level: Elevation) -> bool {
    (Elevation::from_level(*EDITABLE_ELEVATIONS.start())
        ..=Elevation::from_level(*EDITABLE_ELEVATIONS.end()))
        .contains(&level)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rejection {
    pub error: MapEditError,
    pub target: RejectionTarget,
}

/// Only refer to IDs that exist on the displayed revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RejectionTarget {
    Map,
    Cell(Cell),
    Floor(NodeId),
    Side(NodeId, Side),
}

impl RejectionTarget {
    fn for_batch(map: &Dungeon, edits: &[Edit]) -> Self {
        match edits {
            [Edit::Paint(_, cell)] => map.at(*cell).map_or(Self::Cell(*cell), Self::Floor),
            [Edit::Erase(id)
            | Edit::SetStart(Some(id))
            | Edit::SetStartFacing(id, _)
            | Edit::SetSmoothUphill(id, _)]
                if map.floors().contains_key(id) =>
            {
                Self::Floor(*id)
            }
            [Edit::MoveFloorElevations(ids, _), Edit::PaintFinish(_, _)]
            | [Edit::MoveFloorElevations(ids, _)]
                if ids.len() == 1 && map.floors().contains_key(&ids[0]) =>
            {
                Self::Floor(ids[0])
            }
            [Edit::SetBoundary(id, side, _)
            | Edit::Open(id, side)
            | Edit::ClearBoundary(id, side)]
                if map.floors().contains_key(id) =>
            {
                Self::Side(*id, *side)
            }
            // A batch error doesn't say which command failed.
            _ => Self::Map,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PasteError {
    Empty,
    Blocked(Problem),
    Edit(MapEditError),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RemoveError {
    /// The map changed since the removal was planned.
    Stale,
    NotEditable,
    Edit(MapEditError),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Diagnostic {
    Rejected(Rejection),
    MissingStart,
    BlockedStart(NodeId, Obstruction),
    BlockedLink {
        id: LinkId,
        cause: Obstruction,
        via: Option<(Edge, BoundaryId)>,
    },
    ObstructedFloor(NodeId, Obstruction),
}

/// Exact request for editing one existing connection in the Inspector. The
/// view number changes on every active-map/revision change, including undo,
/// redo and a return to an earlier map. A fresh Session never shares it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConnectionFinishTarget {
    view: u64,
    map: MapId,
    revision: u64,
    active_elevation: Elevation,
    from: (NodeId, Cell),
    to: (NodeId, Cell),
    side: Side,
    stored: Option<Finish>,
}

impl ConnectionFinishTarget {
    pub fn view(self) -> u64 {
        self.view
    }

    pub fn from(self) -> NodeId {
        self.from.0
    }

    pub fn to(self) -> NodeId {
        self.to.0
    }

    pub fn stored(self) -> Option<Finish> {
        self.stored
    }
}

// Transient identity, not an authored allocation or a persisted revision.
// Exhaustion disables this action instead of allowing an old request to match.
fn next_connection_view() -> Option<u64> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .ok()
}

/// One open project, edited one map at a time.
pub struct Session {
    project: Project,
    directory: PathBuf,
    binding: Binding,
    map: MapId,
    pub tool: Tool,
    pub brush_shape: BrushShape,
    pub brush_size: BrushSize,
    pub fill_mode: FillMode,
    pub elevation: Elevation,
    smooth_paint_default: bool,
    finish_only: bool,
    saved: BTreeMap<MapId, Dungeon>,
    unsaved: BTreeSet<MapId>,
    /// A map was added, renamed or deleted since the last save.
    maps_changed: bool,
    compiled: CompiledMap,
    playable: Result<(), FollowError>,
    rejection: Option<Rejection>,
    revisions: BTreeMap<MapId, Revisions>,
    last_revision: u64,
    connection_view: Option<u64>,
    stroke: Option<Stroke>,
    /// Shared by every map in the project. Not saved, and not part of undo.
    clipboard: Option<(Clipboard, Orientation)>,
}

/// Revision numbers follow each map's own undo history.
#[derive(Default)]
struct Revisions {
    current: u64,
    undone: Vec<u64>,
    redone: Vec<u64>,
}

impl Session {
    pub fn open(directory: &Path, map: Option<MapId>) -> io::Result<Self> {
        let (project, binding) = Project::open_bound(directory)
            .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", directory.display())))?;
        Self::new(project, binding, directory.into(), map)
    }

    /// Make a project with one empty map in `directory`, which must not hold a project yet.
    /// The folder is created if its parent exists.
    pub fn create(directory: &Path) -> io::Result<Self> {
        let named =
            |err: io::Error| io::Error::new(err.kind(), format!("{}: {err}", directory.display()));
        let mut project = Project::default();
        project.add_map("Map 1".into(), empty_editor_map())?;
        let saved = project.save_as(directory, Found::Nothing);
        let (binding, report) = saved.map_err(|err| match err {
            SaveError::BeforeReplace(err) => named(err),
            SaveError::Changed => named(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "the folder already holds a project",
            )),
            err => named(io::Error::other(err)),
        })?;
        if let Some(err) = report.unsynced {
            return Err(named(io::Error::other(format!(
                "the project is there, but the system could not confirm it reached the disk: {err}"
            ))));
        }
        Self::new(project, binding, directory.into(), None)
    }

    /// Start on `map`, or on the first map. The elevation starts at the map's start floor.
    fn new(
        project: Project,
        binding: Binding,
        directory: PathBuf,
        map: Option<MapId>,
    ) -> io::Result<Self> {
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
        let elevation = start_elevation(dungeon);
        let compiled = dungeon.compile();
        let saved = project
            .maps()
            .iter()
            .map(|(&id, map)| (id, map.dungeon().clone()))
            .collect();
        let mut session = Self {
            project,
            directory,
            binding,
            map,
            tool: Tool::Floor,
            brush_shape: BrushShape::default(),
            brush_size: BrushSize::default(),
            fill_mode: FillMode::default(),
            elevation,
            smooth_paint_default: false,
            finish_only: false,
            saved,
            unsaved: BTreeSet::new(),
            maps_changed: false,
            playable: Ok(()),
            compiled,
            rejection: None,
            revisions: BTreeMap::new(),
            last_revision: 0,
            connection_view: next_connection_view(),
            stroke: None,
            clipboard: None,
        };
        session.playable = playability(&session.compiled);
        Ok(session)
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn directory(&self) -> &Path {
        &self.directory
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

    /// The latest rejected edit since the active map or revision changed.
    pub fn rejection(&self) -> Option<Rejection> {
        self.rejection
    }

    /// Problems on the displayed revision: rejected edit, start, then links and floors by ID.
    pub fn diagnostics(&self) -> impl Iterator<Item = Diagnostic> + '_ {
        use Diagnostic::*;

        let obstructed = self.compiled.obstructed_floors();
        let start = match self.map().dungeon().start() {
            None => Some(MissingStart),
            Some(id) => obstructed.get(&id).map(|&cause| BlockedStart(id, cause)),
        };
        let links = self
            .compiled
            .traversals()
            .iter()
            .filter_map(move |(&id, &verdict)| match verdict {
                Traversal::Walk | Traversal::Portal => None,
                Traversal::Blocked(cause) => Some(BlockedLink {
                    id,
                    cause,
                    via: self.other_gate(id, cause),
                }),
            });
        let floors = obstructed
            .iter()
            .map(|(&id, &cause)| ObstructedFloor(id, cause));
        self.rejection
            .map(Rejected)
            .into_iter()
            .chain(start)
            .chain(links)
            .chain(floors)
    }

    // A connection can go through one door but be blocked by a different object.
    fn other_gate(&self, id: LinkId, cause: Obstruction) -> Option<(Edge, BoundaryId)> {
        let link = self.compiled.links()[&id];
        let Travel::Door(gate) = link.travel else {
            return None;
        };
        if matches!(cause, Obstruction::AuthoredBoundary(_, id) if id == gate) {
            return None;
        }
        let map = self.map().dungeon();
        let edge = [link.from, link.to]
            .into_iter()
            .map(|id| map.floors()[&id])
            .flat_map(|cell| Side::ALL.map(|side| cell.edge(side)))
            .find(|edge| map.boundaries().get(edge).is_some_and(|b| b.id == gate))
            .expect("a door link names a gate on one of its endpoint floors");
        Some((edge, gate))
    }

    /// Identifies the displayed revision of the active map. Undo and redo return to earlier
    /// numbers; each commit takes a new one.
    pub fn revision(&self) -> u64 {
        self.revisions.get(&self.map).map_or(0, |r| r.current)
    }

    /// Read a map revision without opening that map or changing the session.
    pub fn map_revision(&self, id: MapId) -> u64 {
        self.revisions
            .get(&id)
            .map_or(0, |revisions| revisions.current)
    }

    /// Whether saving may change the project file, so closing the project should ask first.
    pub fn unsaved(&self) -> bool {
        self.maps_changed || !self.unsaved.is_empty()
    }

    /// Edit another map. The elevation moves to that map's start floor.
    pub fn open_map(&mut self, id: MapId) -> bool {
        let Some(map) = self.project.maps().get(&id) else {
            return false;
        };
        if id == self.map {
            return true;
        }
        self.stroke = None;
        self.elevation = start_elevation(map.dungeon());
        self.map = id;
        self.refresh();
        true
    }

    /// Add an empty map, outside undo. Its ID is never one a deleted map had.
    pub fn add_map(&mut self, name: &str) -> io::Result<MapId> {
        let id = self
            .project
            .add_map(name.trim().into(), empty_editor_map())?;
        self.maps_changed = true;
        Ok(id)
    }

    /// Rename a map, outside undo. Returns false for a blank or unchanged name.
    pub fn rename_map(&mut self, id: MapId, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty()
            || self
                .project
                .maps()
                .get(&id)
                .is_none_or(|map| map.name == name)
        {
            return false;
        }
        self.project.rename_map(id, name.into());
        self.maps_changed = true;
        true
    }

    /// Delete a map, outside undo. The project keeps at least one map. Deleting the open map
    /// opens the first remaining one.
    pub fn delete_map(&mut self, id: MapId) -> bool {
        if self.project.maps().len() < 2 || self.project.remove_map(id).is_none() {
            return false;
        }
        self.maps_changed = true;
        self.saved.remove(&id);
        self.unsaved.remove(&id);
        self.revisions.remove(&id);
        if self.map == id {
            let first = *self.project.maps().keys().next().expect("one map remains");
            self.open_map(first);
        }
        true
    }

    /// The session's shared finish for Floor and Fill, across every map and level.
    pub fn smooth_paint_default(&self) -> bool {
        self.smooth_paint_default
    }

    /// Affect only future gestures. The preference itself is not an authored edit.
    pub fn set_smooth_paint_default(&mut self, enabled: bool) {
        self.smooth_paint_default = enabled;
    }

    /// The Floor brush's session-only connection painting option (#334).
    pub fn finish_only(&self) -> bool {
        self.finish_only
    }

    /// Changing the kind of brush gesture abandons an unfinished stroke.
    pub fn set_finish_only(&mut self, enabled: bool) {
        if self.finish_only != enabled {
            self.cancel_stroke();
            self.finish_only = enabled;
        }
    }

    /// Finish-only Floor uses the same cardinal-side gestures as boundary brushes,
    /// while its commands affect only the selected shared finish.
    pub fn paints_sides(&self) -> bool {
        self.tool.paints_boundaries() || (self.tool == Tool::Floor && self.finish_only)
    }

    /// Whether brushes may edit the active elevation.
    pub fn editable(&self) -> bool {
        editable_elevation(self.elevation)
    }

    /// Whether a click at `at` would produce a stroke that changes the map.
    pub fn would_change(&self, at: Point) -> bool {
        self.would_change_at(at, self.elevation)
    }

    /// Test the stroke at a proposed height without changing the active brush.
    pub fn would_change_at(&self, at: Point, level: Elevation) -> bool {
        self.preview_stroke_at(at, level).is_some_and(|stroke| {
            (!stroke.edits().is_empty() || !stroke.cells().is_empty())
                && self.refusal(&stroke).is_none()
        })
    }

    /// Why a click at `at` would be refused as a whole. None if it would paint or do nothing.
    pub fn refusal_at(&self, at: Point, level: Elevation) -> Option<EditError> {
        self.refusal(&self.preview_stroke_at(at, level)?)
    }

    /// Why the stroke being drawn can't be painted, as far as it shows before release:
    /// a side that is already taken is found only then.
    pub fn stroke_refusal(&self) -> Option<EditError> {
        self.stroke
            .as_ref()?
            .ambiguous_cell(self.map().dungeon())
            .map(EditError::AmbiguousFloorReplacement)
    }

    fn refusal(&self, stroke: &Stroke) -> Option<EditError> {
        if let Some(cell) = stroke.ambiguous_replacement {
            return Some(EditError::AmbiguousFloorReplacement(cell));
        }
        if stroke.exhausted_at.is_some() {
            return Some(EditError::IdExhausted);
        }
        let map = self.map().dungeon();
        let edits = match auto_walls::normalize_floor_moves(map, stroke.edits()) {
            Ok(edits) => edits,
            Err(error) => return Some(error),
        };
        // A floor edit can also run out of automatic Wall IDs. Avoid staging
        // a map on ordinary hover when there are certainly enough free IDs.
        if auto_walls::may_exhaust(map, &edits) {
            return auto_walls::edits(map, &edits).err();
        }
        // Otherwise only a move can still be refused, by the side it would land on.
        let moves = |edit: &Edit| matches!(edit, Edit::MoveFloorElevations(..));
        if !edits.iter().any(moves) {
            return None;
        }
        map.edited(&edits).err()
    }

    pub fn preview_stroke(&self, at: Point) -> Option<Stroke> {
        self.preview_stroke_at(at, self.elevation)
    }

    /// Preview a typed height without moving the brush or starting a stroke.
    pub fn preview_stroke_at(&self, at: Point, level: Elevation) -> Option<Stroke> {
        let mut stroke = self.make_stroke(at, level, false)?;
        let map = self.map().dungeon();
        stroke.prepare_commit(map);
        if stroke.cell_rectangle().is_some() {
            stroke.preview_repaints(map);
        }
        Some(stroke)
    }

    pub fn stroke(&self) -> Option<&Stroke> {
        self.stroke.as_ref()
    }

    pub fn begin_stroke(&mut self, at: Point) {
        self.begin_stroke_with_axis(at, false);
    }

    pub fn begin_stroke_with_axis(&mut self, at: Point, lock_axis: bool) {
        self.stroke = self.make_stroke(at, self.elevation, lock_axis);
    }

    fn make_stroke(&self, at: Point, level: Elevation, lock_axis: bool) -> Option<Stroke> {
        (editable_elevation(level) && !matches!(self.tool, Tool::Fill | Tool::Select))
            .then(|| Stroke::new(self, level, lock_axis, at))
    }

    fn paint_finish(&self) -> Finish {
        if self.smooth_paint_default {
            Finish::Ramp
        } else {
            Finish::Step
        }
    }

    pub fn fill(&mut self, at: Point) -> Result<bool, FillError> {
        self.cancel_stroke();
        if !self.editable() {
            return Err(FillError::Elevation);
        }
        let (x, z) = stroke::cell(at);
        let seed = Cell {
            x,
            z,
            level: self.elevation,
        };
        let edits = fill::edits(self.map().dungeon(), seed, self.fill_mode).inspect_err(|err| {
            if let FillError::Edit(error) = err {
                self.rejection = Some(Rejection {
                    error: *error,
                    target: RejectionTarget::Cell(seed),
                });
            }
        })?;
        self.commit_brush_batch(edits, Vec::new(), self.paint_finish())
            .map_err(FillError::Edit)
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
        let Some(mut stroke) = self.stroke.take() else {
            return Ok(false);
        };
        stroke.prepare_commit(self.map().dungeon());
        if let Some(cell) = stroke.ambiguous_replacement {
            let error = MapEditError::Edit(EditError::AmbiguousFloorReplacement(cell));
            self.rejection = Some(Rejection {
                error,
                target: RejectionTarget::Cell(cell),
            });
            return Err(error);
        }
        if let Some(target) = stroke.exhausted_at {
            let error = MapEditError::Edit(EditError::IdExhausted);
            self.rejection = Some(Rejection { error, target });
            return Err(error);
        }
        let finish = stroke.finish;
        let (edits, repainted) = stroke.into_edits();
        self.commit_brush_batch(edits, repainted, finish)
    }

    fn commit_brush_batch(
        &mut self,
        mut edits: Vec<Edit>,
        mut painted: Vec<NodeId>,
        finish: Finish,
    ) -> Result<bool, MapEditError> {
        // Resolve both endpoints after all allocations and the grouped move.
        for edit in &edits {
            match edit {
                Edit::Paint(id, _) => painted.push(*id),
                Edit::MoveFloorElevations(ids, _) => painted.extend(ids),
                _ => {}
            }
        }
        edits.extend(painted.into_iter().map(|id| Edit::PaintFinish(id, finish)));
        let map = self.map().dungeon();
        let target = RejectionTarget::for_batch(map, &edits);
        let plan = auto_walls::normalize_floor_moves(map, &edits).and_then(|normalized| {
            let boundaries = auto_walls::edits(map, &normalized)?;
            Ok((normalized, boundaries))
        });
        match plan {
            Ok((Cow::Owned(normalized), boundaries)) => {
                edits = normalized;
                edits.extend(boundaries);
            }
            Ok((Cow::Borrowed(_), boundaries)) => edits.extend(boundaries),
            Err(error) => {
                let error = MapEditError::Edit(error);
                self.rejection = Some(Rejection { error, target });
                return Err(error);
            }
        }
        self.commit(&edits)
    }

    /// Set Auto Wall for future floor edits; existing boundaries do not change.
    pub fn set_exterior_walls(&mut self, enabled: bool) -> Result<bool, MapEditError> {
        if self.map().dungeon().exterior_walls() == enabled {
            return Ok(false);
        }
        self.commit(&[Edit::SetExteriorWalls(enabled)])
    }

    /// Change only the active map's wall height in one undoable edit.
    pub fn set_wall_height(&mut self, map: MapId, mm: u32) -> Result<bool, MapEditError> {
        if map != self.map_id() {
            return Ok(false);
        }
        let mut dims = self.map().dungeon().dimensions();
        if dims.wall_height_mm == mm {
            return Ok(false);
        }
        dims.wall_height_mm = mm;
        dims.validate()
            .map_err(|why| MapEditError::Edit(EditError::InvalidDimensions(why)))?;
        self.commit(&[Edit::SetDimensions(dims)])
    }

    pub fn set_smooth_uphill(&mut self, id: NodeId, enabled: bool) -> Result<bool, MapEditError> {
        let map = self.map().dungeon();
        if !self.editable()
            || map
                .floors()
                .get(&id)
                .is_some_and(|cell| !editable_elevation(cell.level))
        {
            return Ok(false);
        }
        let finish = if enabled { Finish::Ramp } else { Finish::Step };
        let mut edits = Vec::new();
        for side in Side::ALL {
            if let Some(to) = map.finish_neighbor(id, side) {
                if map.floors()[&id].level < map.floors()[&to].level {
                    edits.push(Edit::SetFinish(id, to, finish));
                }
            }
        }
        self.commit(&edits)
    }

    /// A mutually unique existing rise, from either face. Like Finish only,
    /// determine the pair before walls and clearance. The editable selected
    /// endpoint can refer to an existing neighbor beyond the brush limit.
    pub fn connection_finish_target(
        &self,
        from: NodeId,
        side: Side,
    ) -> Option<ConnectionFinishTarget> {
        let map = self.map().dungeon();
        let here = *map.floors().get(&from)?;
        if !self.editable() || !editable_elevation(here.level) {
            return None;
        }
        let to = map.finish_neighbor(from, side)?;
        let there = *map.floors().get(&to)?;
        if here.level == there.level || map.finish_neighbor(to, side.opposite()) != Some(from) {
            return None;
        }
        Some(ConnectionFinishTarget {
            view: self.connection_view?,
            map: self.map,
            revision: self.revision(),
            active_elevation: self.elevation,
            from: (from, here),
            to: (to, there),
            side,
            stored: map.finish(from, to),
        })
    }

    /// Author exactly the displayed pair, without touching the brush or
    /// cancelling another gesture. Return false for a stale or repeated choice.
    pub fn set_connection_finish(
        &mut self,
        target: ConnectionFinishTarget,
        finish: Finish,
    ) -> Result<bool, MapEditError> {
        if self.stroke.is_some()
            || self.connection_finish_target(target.from.0, target.side) != Some(target)
            || target.stored == Some(finish)
        {
            return Ok(false);
        }
        self.commit(&[Edit::SetFinish(target.from.0, target.to.0, finish)])
    }

    /// Set the active map's start floor. Returns whether it made a new revision.
    pub fn set_start(&mut self, id: NodeId) -> Result<bool, MapEditError> {
        if self.map().dungeon().start() == Some(id) {
            return Ok(false);
        }
        self.commit(&[Edit::SetStart(Some(id))])
    }

    pub fn set_start_facing(&mut self, id: NodeId, facing: Side) -> Result<bool, MapEditError> {
        let map = self.map().dungeon();
        if map.start() == Some(id) && map.start_facing() == Some(facing) {
            return Ok(false);
        }
        self.commit(&[Edit::SetStartFacing(id, facing)])
    }

    /// The architecture `selection` covers on the displayed revision.
    pub fn selected(&self, selection: &Selection) -> Contents {
        selection.contents(self.map().dungeon(), self.elevation)
    }

    /// Copy what `selection` covers. Returns false, and keeps the old clipboard, when it covers
    /// nothing. Copying never changes a map.
    pub fn copy(&mut self, selection: &Selection) -> bool {
        let copy = Clipboard::copy(self.map().dungeon(), selection, self.elevation);
        let copied = copy.is_some();
        if let Some(copy) = copy {
            self.clipboard = Some((copy, Orientation::default()));
        }
        copied
    }

    pub fn clipboard(&self) -> Option<&Clipboard> {
        self.clipboard.as_ref().map(|(copy, _)| copy)
    }

    /// How the clipboard was turned and reflected since it was copied.
    pub fn orientation(&self) -> Orientation {
        self.clipboard
            .as_ref()
            .map_or_else(Orientation::default, |&(_, o)| o)
    }

    /// Turn the clipboard a quarter clockwise. Returns false when it is empty.
    pub fn rotate_clipboard(&mut self) -> bool {
        self.clipboard.as_mut().is_some_and(|(copy, orientation)| {
            *copy = copy.rotated_clockwise();
            *orientation = orientation.rotated_clockwise();
            true
        })
    }

    /// Reflect the clipboard east to west. Returns false when it is empty.
    pub fn mirror_clipboard(&mut self) -> bool {
        self.clipboard.as_mut().is_some_and(|(copy, orientation)| {
            *copy = copy.mirrored();
            *orientation = orientation.mirrored();
            true
        })
    }

    /// Where the clipboard would land with its frame's north-west corner at `origin` and its
    /// lowest floor or side at the active elevation. Changes nothing.
    pub fn placement(&self, origin: (i64, i64)) -> Option<Placement> {
        let (copy, _) = self.clipboard.as_ref()?;
        Some(copy.place(self.map().dungeon(), origin, self.elevation))
    }

    /// Paste the clipboard as one transaction with fresh IDs. A placement with any problem
    /// changes nothing. Returns whether it made a new revision.
    pub fn paste(&mut self, origin: (i64, i64)) -> Result<bool, PasteError> {
        self.cancel_stroke();
        let placement = self.placement(origin).ok_or(PasteError::Empty)?;
        if let Some(&problem) = placement.problems.first() {
            return Err(PasteError::Blocked(problem));
        }
        self.commit(placement.edits()).map_err(PasteError::Edit)
    }

    /// Plan removing what `selection` covers on the displayed revision. None when it covers
    /// nothing.
    pub fn removal(&self, selection: &Selection) -> Option<Removal> {
        let map = self.map().dungeon();
        let contents = self.selected(selection);
        let editable = contents
            .floors
            .iter()
            .map(|id| map.floors()[id].level)
            .chain(contents.boundaries.iter().map(|edge| edge.level()))
            .all(editable_elevation);
        let mut removal = Removal::plan(map, &contents, selection.filter.floors)?;
        removal.at = Some((self.map, self.revision()));
        removal.editable = editable;
        Some(removal)
    }

    /// Remove a planned selection as one transaction. The plan must be for the displayed
    /// revision, so a confirmation can't remove something the person didn't see.
    pub fn remove(&mut self, removal: &Removal) -> Result<bool, RemoveError> {
        self.check_removal(removal)?;
        self.cancel_stroke();
        // Selection removal uses the same exposed-side rule as Erase. The
        // confirmation still describes the exact selected records and losses;
        // the additional walls are derived only on the confirmed revision.
        let mut edits = removal.edits().to_vec();
        match auto_walls::removal_edits(self.map().dungeon(), &edits) {
            Ok(boundaries) => edits.extend(boundaries),
            Err(error) => {
                let error = MapEditError::Edit(error);
                self.rejection = Some(Rejection {
                    error,
                    target: RejectionTarget::for_batch(self.map().dungeon(), &edits),
                });
                return Err(RemoveError::Edit(error));
            }
        }
        self.commit(&edits).map_err(RemoveError::Edit)
    }

    /// Copy the selection, then remove it as one transaction. Nothing is copied when the
    /// removal is refused.
    pub fn cut(&mut self, selection: &Selection, removal: &Removal) -> Result<bool, RemoveError> {
        self.check_removal(removal)?;
        if self
            .removal(selection)
            .is_none_or(|plan| plan.edits != removal.edits)
        {
            return Err(RemoveError::Stale);
        }
        // Copy before the floors go, but keep the old clipboard unless the removal commits.
        let copy = Clipboard::copy(self.map().dungeon(), selection, self.elevation);
        let removed = self.remove(removal)?;
        if let Some(copy) = copy {
            self.clipboard = Some((copy, Orientation::default()));
        }
        Ok(removed)
    }

    fn check_removal(&self, removal: &Removal) -> Result<(), RemoveError> {
        if removal.at != Some((self.map, self.revision())) {
            return Err(RemoveError::Stale);
        }
        if !removal.editable {
            return Err(RemoveError::NotEditable);
        }
        Ok(())
    }

    /// Advance the editor revision only when the project adds an undo step.
    fn commit(&mut self, edits: &[Edit]) -> Result<bool, MapEditError> {
        if edits.is_empty() {
            return Ok(false);
        }
        match self.project.edit_map_with_outcome(self.map, edits) {
            Ok(EditOutcome::Changed) => {}
            Ok(EditOutcome::Unchanged) => return Ok(false),
            Err(error) => {
                self.rejection = Some(Rejection {
                    error,
                    target: RejectionTarget::for_batch(self.map().dungeon(), edits),
                });
                return Err(error);
            }
        }
        self.last_revision += 1;
        let retained_depth = self.map().retained_undo_depth();
        let revisions = self.revisions.entry(self.map).or_default();
        revisions.redone.clear();
        revisions.undone.push(revisions.current);
        // Drop only the oldest labels whose kernel snapshots are no longer retained.
        let surplus = revisions.undone.len().saturating_sub(retained_depth);
        if surplus != 0 {
            drop(revisions.undone.drain(..surplus));
        }
        revisions.current = self.last_revision;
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
        let revisions = self.revisions.entry(self.map).or_default();
        revisions.redone.push(revisions.current);
        revisions.current = revisions.undone.pop().expect("undo follows a commit");
        self.refresh();
        true
    }

    pub fn redo(&mut self) -> bool {
        if self.stroke.take().is_some() || !self.project.redo_map(self.map) {
            return false;
        }
        let revisions = self.revisions.entry(self.map).or_default();
        revisions.undone.push(revisions.current);
        revisions.current = revisions.redone.pop().expect("redo follows an undo");
        self.refresh();
        true
    }

    /// Whether `directory` is the open project's own folder, where Save As is a normal save.
    pub fn is_open_directory(&self, directory: &Path) -> bool {
        match (
            fs::canonicalize(directory),
            fs::canonicalize(&self.directory),
        ) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }
    }

    /// Save the project over the file it was opened from or last saved as. If anything else
    /// changed that file or its folder, nothing is written and the edits stay open.
    pub fn save(&mut self) -> Result<SaveReport, SaveError> {
        let report = self.project.save_bound(&mut self.binding)?;
        self.mark_saved();
        Ok(report)
    }

    /// Save the project to `directory` in place of exactly what was `found` there, as
    /// [`Project::save_as`] does, and keep editing it there. A failed save leaves the project
    /// where it was. Saving to the open project's own folder is a normal [`Self::save`].
    pub fn save_as(&mut self, directory: &Path, found: Found) -> Result<SaveReport, SaveError> {
        if self.is_open_directory(directory) {
            return self.save();
        }
        let (binding, report) = self.project.save_as(directory, found)?;
        self.binding = binding;
        self.directory = directory.into();
        self.mark_saved();
        Ok(report)
    }

    fn mark_saved(&mut self) {
        self.saved = self
            .project
            .maps()
            .iter()
            .map(|(&id, map)| (id, map.dungeon().clone()))
            .collect();
        self.unsaved.clear();
        self.maps_changed = false;
    }

    fn refresh(&mut self) {
        self.connection_view = next_connection_view();
        self.rejection = None;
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

#[cfg(test)]
#[path = "../../../tests/common/mod.rs"]
mod common;

#[cfg(test)]
impl Session {
    /// Edit `project` without a folder of its own. Saving it fails.
    fn in_memory(project: Project, map: MapId) -> Self {
        let folder = common::TestDir::new();
        let (binding, _) = project.save_as(&folder.0, Found::Nothing).unwrap();
        Self::new(project, binding, PathBuf::new(), Some(map)).unwrap()
    }
}

fn empty_editor_map() -> Dungeon {
    Dungeon::default()
        .edited(&[Edit::SetExteriorWalls(true)])
        .expect("an empty map can have automatic walls")
}

fn start_elevation(dungeon: &Dungeon) -> Elevation {
    dungeon
        .start()
        .or_else(|| dungeon.floors().keys().next().copied())
        .map_or(Elevation::from_level(0), |id| dungeon.floors()[&id].level)
}

fn playability(compiled: &CompiledMap) -> Result<(), FollowError> {
    compiled.try_preview().map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validated_no_op_keeps_revision_observations_and_redo() {
        let mut project = Project::default();
        let map = project.add_map("Empty".into(), Dungeon::default()).unwrap();
        let mut session = Session::in_memory(project, map);
        let original = session.map().dungeon().clone();
        let original_revision = session.revision();
        let edited_exterior = !original.exterior_walls();

        assert_eq!(session.set_exterior_walls(edited_exterior), Ok(true));
        let edited_revision = session.revision();
        let last_revision = session.last_revision;
        assert_ne!(edited_revision, original_revision);
        assert!(session.unsaved());
        assert!(session.undo());
        assert!(session.can_redo());
        assert!(!session.unsaved());

        // A refused in-memory edit supplies a diagnostic that a no-op must not clear.
        let error = session.set_start(NodeId(1)).unwrap_err();
        let rejection = session.rejection().unwrap();
        assert_eq!(rejection.error, error);
        let compiled = session.compiled().clone();
        let playable = session.playable();

        // The public setter filters out the current setting. Send the equal batch
        // straight to the same commit seam to cover a validated nonempty no-op.
        let edits = [Edit::SetExteriorWalls(original.exterior_walls())];
        assert_eq!(session.commit(&edits), Ok(false));

        assert_eq!(session.map().dungeon(), &original);
        assert_eq!(session.revision(), original_revision);
        assert_eq!(session.last_revision, last_revision);
        assert!(!session.unsaved());
        assert!(!session.can_undo());
        assert!(session.can_redo());
        assert!(session.revisions[&map].undone.is_empty());
        assert_eq!(
            session.revisions[&map].redone.as_slice(),
            &[edited_revision]
        );
        assert_eq!(session.rejection(), Some(rejection));
        assert_eq!(session.compiled(), &compiled);
        assert_eq!(session.playable(), playable);

        assert!(session.redo());
        assert_eq!(session.map().dungeon().exterior_walls(), edited_exterior);
        assert_eq!(session.revision(), edited_revision);
        assert!(session.unsaved());
        assert!(!session.can_redo());
    }

    #[test]
    fn mixed_net_zero_batch_preserves_revision_saved_and_redo() {
        use bdrpg::metrics::Dimensions;

        let start = NodeId(13);
        let original = Dimensions {
            wall_height_mm: 3_000,
            door_height_mm: 2_200,
            ..Dimensions::default()
        };
        let transient = Dimensions {
            wall_height_mm: 3_375,
            ..original
        };
        let retained_height = 3_860;
        let seed = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(original),
                Edit::Paint(start, Cell::new(1, 2, 0)),
                Edit::SetStart(Some(start)),
            ])
            .unwrap();
        let mut future = seed.records();
        future.dimensions.wall_height_mm = retained_height;
        let mut project = Project::default();
        let map = project
            .add_map("Mixed atomic edit".into(), seed.clone())
            .unwrap();
        let mut session = Session::in_memory(project, map);

        // Return to the Saved baseline by separate commits, leaving real Undo entries.
        assert_eq!(
            session.set_wall_height(map, transient.wall_height_mm),
            Ok(true)
        );
        assert_eq!(
            session.set_wall_height(map, original.wall_height_mm),
            Ok(true)
        );
        assert_eq!(session.set_wall_height(map, retained_height), Ok(true));
        assert!(session.undo());

        let assert_saved_frame = |session: &Session| {
            assert_eq!(session.map().dungeon(), &seed);
            assert_eq!(session.map().dungeon().next_node_id(), Some(NodeId(14)));
            assert_eq!(session.revision(), 2);
            assert_eq!(session.last_revision, 3);
            assert_eq!(session.revisions[&map].undone.as_slice(), &[0, 1]);
            assert_eq!(session.revisions[&map].redone.as_slice(), &[3]);
            assert!(session.can_undo());
            assert!(session.can_redo());
            assert!(!session.unsaved());
        };
        assert_saved_frame(&session);

        assert_eq!(
            session.commit(&[
                Edit::SetDimensions(transient),
                Edit::SetStartFacing(start, Side::East),
                Edit::SetDimensions(original),
                Edit::SetStartFacing(start, Side::North),
            ]),
            Ok(false)
        );
        assert_saved_frame(&session);

        assert!(session.redo());
        assert_eq!(session.map().dungeon().records(), future);
        assert_eq!(session.map().dungeon().start_facing(), Some(Side::North));
        assert_eq!(session.revision(), 3);
        assert!(session.unsaved());
        assert!(!session.can_redo());
    }

    #[test]
    fn floor_history_retains_ids_across_no_op_rejection_and_branch() {
        #[track_caller]
        fn assert_prefix(
            session: &Session,
            floor: Option<(NodeId, Cell)>,
            next_id: u64,
            revision: u64,
            dirty: bool,
            history: (bool, bool),
        ) {
            let dungeon = session.map().dungeon();
            let floors: Vec<_> = dungeon
                .floors()
                .iter()
                .map(|(&id, &cell)| (id, cell))
                .collect();
            assert_eq!(floors.as_slice(), floor.as_slice());
            assert_eq!(dungeon.start(), None);
            assert_eq!(dungeon.next_node_id(), Some(NodeId(next_id)));
            assert_eq!(session.revision(), revision);
            assert_eq!(session.unsaved(), dirty);
            assert_eq!((session.can_undo(), session.can_redo()), history);
        }

        let mut project = Project::default();
        let map = project.add_map("Empty".into(), Dungeon::default()).unwrap();
        let mut session = Session::in_memory(project, map);
        let first_floor = Some((NodeId(1), Cell::new(0, 0, 0)));
        let branch_floor = Some((NodeId(2), Cell::new(2, 0, 0)));

        assert_prefix(&session, None, 1, 0, false, (false, false));
        session.begin_stroke((0.5, 0.5));
        assert_eq!(session.finish_stroke(), Ok(true));
        assert_prefix(&session, first_floor, 2, 1, true, (true, false));

        assert!(session.undo());
        // Revision zero is back, but the original floor ID is still retired.
        assert_prefix(&session, None, 2, 0, true, (false, true));
        let undone = session.map().dungeon().clone();

        // Use a nonempty transaction that validates without changing the empty Start.
        assert_eq!(session.commit(&[Edit::SetStart(None)]), Ok(false));
        assert_eq!(session.map().dungeon(), &undone);
        assert_prefix(&session, None, 2, 0, true, (false, true));
        assert_eq!(session.rejection(), None);

        let missing = NodeId(9);
        let error = MapEditError::Edit(EditError::MissingNode(missing));
        assert_eq!(session.set_start(missing), Err(error));
        assert_eq!(session.map().dungeon(), &undone);
        assert_prefix(&session, None, 2, 0, true, (false, true));
        assert_eq!(
            session.rejection(),
            Some(Rejection {
                error,
                target: RejectionTarget::Map,
            })
        );

        assert!(session.redo());
        assert_prefix(&session, first_floor, 2, 1, true, (true, false));
        assert_eq!(session.rejection(), None);

        assert!(session.undo());
        assert_prefix(&session, None, 2, 0, true, (false, true));
        session.begin_stroke((2.5, 0.5));
        assert_eq!(session.finish_stroke(), Ok(true));
        assert_prefix(&session, branch_floor, 3, 2, true, (true, false));
        assert!(!session.redo());
        assert_prefix(&session, branch_floor, 3, 2, true, (true, false));
    }

    #[test]
    fn wall_height_branch_clears_only_its_maps_redo() {
        use bdrpg::dungeon::{Boundary, BoundaryKind};
        use bdrpg::records::MapRecords;

        const A_OLD: u32 = 3375;
        const B_OLD: u32 = 3850;
        const A_NEW: u32 = 4225;

        let seed = |node, wall, x| {
            let floor = NodeId(node);
            Dungeon::default()
                .edited(&[
                    Edit::Paint(floor, Cell::new(x, 0, 0)),
                    Edit::SetBoundary(
                        floor,
                        Side::North,
                        Boundary {
                            id: BoundaryId(wall),
                            kind: BoundaryKind::Wall,
                        },
                    ),
                    Edit::SetStart(Some(floor)),
                ])
                .unwrap()
        };
        let a_seed = seed(7, 23, 0);
        let b_seed = seed(16, 31, 4);
        let same_height = a_seed.dimensions().wall_height_mm;
        let a_before = a_seed.records();
        let b_before = b_seed.records();

        // Predict the exact authored delta without using the setter or history.
        let at_height = |mut records: MapRecords, mm| {
            records.dimensions.wall_height_mm = mm;
            records
        };
        let a_past = at_height(a_before.clone(), A_OLD);
        let b_future = at_height(b_before.clone(), B_OLD);
        let a_branch = at_height(a_before.clone(), A_NEW);

        let mut project = Project::default();
        let a = project.add_map("A".into(), a_seed).unwrap();
        let b = project.add_map("B".into(), b_seed).unwrap();
        let mut session = Session::in_memory(project, a);
        #[track_caller]
        fn check_map(
            session: &Session,
            id: MapId,
            records: &MapRecords,
            history: (bool, bool),
            phase: &str,
        ) {
            let map = &session.project().maps()[&id];
            assert_eq!(&map.dungeon().records(), records, "{phase}: {id:?} records");
            assert_eq!(map.dungeon().start_facing(), Some(Side::North));
            assert_eq!(
                (map.can_undo(), map.can_redo()),
                history,
                "{phase}: {id:?} Undo/Redo"
            );
        }

        let a_initial = session.revision();
        assert_eq!(session.set_wall_height(a, A_OLD), Ok(true));
        let a_earlier = session.revision();
        assert_ne!(a_earlier, a_initial);
        check_map(&session, a, &a_past, (true, false), "A's first Apply");
        assert!(session.undo());

        assert!(session.open_map(b));
        let b_initial = session.revision();
        assert_eq!(session.set_wall_height(b, B_OLD), Ok(true));
        let b_earlier = session.revision();
        assert_ne!(b_earlier, b_initial);
        check_map(&session, b, &b_future, (true, false), "B's first Apply");
        assert!(session.undo());
        assert_eq!(session.revision(), b_initial);

        assert!(session.open_map(a));
        assert_eq!((session.map_id(), session.revision()), (a, a_initial));
        check_map(&session, a, &a_before, (false, true), "both futures ready");
        check_map(&session, b, &b_before, (false, true), "both futures ready");

        assert_eq!(session.set_wall_height(a, same_height), Ok(false));
        assert_eq!(session.revision(), a_initial);
        assert!(!session.unsaved());
        check_map(&session, a, &a_before, (false, true), "same height");
        check_map(&session, b, &b_before, (false, true), "same height");

        assert_eq!(session.set_wall_height(a, A_NEW), Ok(true));
        let a_new = session.revision();
        assert_ne!(a_new, a_initial);
        assert_ne!(a_new, a_earlier);
        assert!(session.unsaved());
        check_map(&session, a, &a_branch, (true, false), "A's new branch");
        check_map(
            &session,
            b,
            &b_before,
            (false, true),
            "A must retain B's Redo",
        );
        assert!(!session.redo());

        assert!(session.open_map(b));
        assert_eq!((session.map_id(), session.revision()), (b, b_initial));
        assert!(session.redo());
        assert_eq!(session.revision(), b_earlier);
        check_map(&session, b, &b_future, (true, false), "B Redo");
        assert!(session.open_map(a));
        assert_eq!((session.map_id(), session.revision()), (a, a_new));
        check_map(
            &session,
            a,
            &a_branch,
            (true, false),
            "B Redo leaves A alone",
        );
    }

    #[test]
    fn undo_cap_keeps_the_oldest_retained_revision_across_a_branch() {
        let mut project = Project::default();
        let map = project.add_map("Empty".into(), Dungeon::default()).unwrap();
        let mut session = Session::in_memory(project, map);

        // Enter at the authored transaction boundary: one independent flat floor, no gesture.
        let paint = |session: &mut Session, x| {
            let id = session.map().dungeon().next_node_id().unwrap();
            assert_eq!(
                session.commit(&[Edit::Paint(id, Cell::new(x, 0, 0))]),
                Ok(true)
            );
        };
        let observe = |session: &Session| {
            let dungeon = session.map().dungeon();
            let floors: Vec<_> = dungeon
                .floors()
                .iter()
                .map(|(&id, &cell)| (id, cell))
                .collect();
            (
                session.revision(),
                floors,
                dungeon.next_node_id(),
                session.unsaved(),
                (session.can_undo(), session.can_redo()),
            )
        };

        let assert_labels = |session: &Session, past: &[u64], future: &[u64]| {
            let revisions = &session.revisions[&map];
            assert_eq!(revisions.undone.as_slice(), past);
            assert_eq!(revisions.redone.as_slice(), future);
            assert_eq!(session.map().retained_undo_depth(), past.len());
        };

        for revision in 1..=51 {
            paint(&mut session, 2 * (revision as i32 - 1));
            assert_eq!(session.revision(), revision);
        }
        assert_eq!(session.map().dungeon().floors().len(), 51);
        let retained_past: Vec<u64> = (1..=50).collect();
        assert_labels(&session, &retained_past, &[]);
        for revision in (1..=50).rev() {
            assert!(session.undo(), "missing undo to revision {revision}");
            assert_eq!(session.revision(), revision);
        }

        let first = (NodeId(1), Cell::new(0, 0, 0));
        let second = (NodeId(2), Cell::new(2, 0, 0));
        let oldest = (1, vec![first], Some(NodeId(52)), true, (false, true));
        assert_eq!(observe(&session), oldest);
        let retained_future: Vec<u64> = (2..=51).rev().collect();
        assert_labels(&session, &[], &retained_future);
        assert!(!session.undo());
        assert_eq!(observe(&session), oldest);
        assert_labels(&session, &[], &retained_future);

        assert!(session.redo());
        assert_eq!(
            observe(&session),
            (2, vec![first, second], Some(NodeId(52)), true, (true, true))
        );
        assert_labels(
            &session,
            &[1],
            &retained_future[..retained_future.len() - 1],
        );
        assert!(session.undo());
        assert_eq!(observe(&session), oldest);

        paint(&mut session, 102);
        let fresh = (NodeId(52), Cell::new(102, 0, 0));
        let branch = (
            52,
            vec![first, fresh],
            Some(NodeId(53)),
            true,
            (true, false),
        );
        assert_eq!(observe(&session), branch);
        assert!(!session.redo());
        assert_eq!(observe(&session), branch);
        assert_labels(&session, &[1], &[]);

        assert!(session.undo());
        let oldest = (1, vec![first], Some(NodeId(53)), true, (false, true));
        assert_eq!(observe(&session), oldest);
        assert!(!session.undo());
        assert_eq!(observe(&session), oldest);
        assert_labels(&session, &[], &[52]);
        assert!(session.redo());
        assert_eq!(observe(&session), branch);
        assert_labels(&session, &[1], &[]);
    }
}
