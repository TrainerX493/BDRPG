use crate::{auto_walls, editable_elevation, RejectionTarget, Session};
use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, Finish, NodeId,
};
use bdrpg::navigation::DEFAULT_ORDINARY_STEP_TICKS;
use bdrpg::spatial::{Cell, Edge, Elevation, Side};
use std::collections::{BTreeSet, HashSet};

/// Read-only ordinary Floor Paint classification for one cell. This is not a
/// verdict on the eventual whole stroke (authored side conflicts remain atomic).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FloorPaintTarget {
    Exact,
    New,
    Replace(NodeId),
    Ambiguous,
}

pub fn floor_paint_target(map: &Dungeon, cell: Cell) -> Option<FloorPaintTarget> {
    if !editable_elevation(cell.level) {
        return None;
    }
    if map.at(cell).is_some() {
        return Some(FloorPaintTarget::Exact);
    }
    // Exact-height occupancy wins before replacement. All choices examine the
    // original map, never the order of the cells visited; read-only floors stay.
    let mut candidates = floors_paint_could_move(map, cell);
    Some(match (candidates.next(), candidates.next()) {
        (Some((_, id)), None) => FloorPaintTarget::Replace(id),
        (Some(_), Some(_)) => FloorPaintTarget::Ambiguous,
        _ => FloorPaintTarget::New,
    })
}

/// The editable floors near enough for Floor Paint at `cell` to move, lowest first.
pub fn floors_paint_could_move(
    map: &Dungeon,
    cell: Cell,
) -> impl Iterator<Item = (Cell, NodeId)> + '_ {
    map.floors_within_ticks(cell, DEFAULT_ORDINARY_STEP_TICKS)
        .filter(|(other, _)| editable_elevation(other.level))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tool {
    Floor,
    Erase,
    Wall,
    Door,
    Opening,
    Clear,
    Fill,
    /// Drag a rectangle to select architecture. It never edits by itself.
    Select,
}

impl Tool {
    pub fn paints_boundaries(self) -> bool {
        matches!(self, Self::Wall | Self::Door | Self::Opening | Self::Clear)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BrushShape {
    #[default]
    Freehand,
    Line,
    Rectangle,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BrushSize {
    #[default]
    One = 1,
    Two = 2,
    Three = 3,
}

impl BrushSize {
    pub fn width(self) -> i32 {
        self as i32
    }

    pub fn offsets(self) -> std::ops::Range<i32> {
        let start = -(self.width() - 1) / 2;
        start..start + self.width()
    }
}

#[derive(Clone, Copy, Debug)]
enum AxisLock {
    Off,
    Pending,
    X,
    Z,
}

/// A point in cell units: x east, z south. Cell `(x, z)` spans `x..x + 1` and `z..z + 1`.
pub type Point = (f32, f32);

/// The cell side nearest `point`, as the edge at `level`.
pub fn nearest_edge(point: Point, level: Elevation) -> Edge {
    let ((x, z), side) = nearest_side(point);
    Cell { x, z, level }.edge(side)
}

fn nearest_side((px, pz): Point) -> ((i32, i32), Side) {
    let (x, z) = (px.floor(), pz.floor());
    let (fx, fz) = (px - x, pz - z);
    let side = [
        (fz, Side::North),
        (1.0 - fx, Side::East),
        (1.0 - fz, Side::South),
        (fx, Side::West),
    ]
    .into_iter()
    .min_by(|a, b| a.0.total_cmp(&b.0))
    .map(|(_, side)| side)
    .unwrap_or(Side::North);
    ((x as i32, z as i32), side)
}

/// How much closer, in cells, the pointer must be to the next corner before a drag steps to it.
/// The workshop's 0.025 lets a pointer wobbling near a cell's centre paint all four sides.
const STEP_MARGIN: f64 = 0.25;

type GridPoint = (i64, i64);

fn corner((px, pz): Point) -> GridPoint {
    let snap = |v: f32| (v.round() as i64).clamp(i64::from(i32::MIN), i64::from(i32::MAX) + 1);
    (snap(px), snap(pz))
}

pub(crate) fn cell((px, pz): Point) -> (i32, i32) {
    (px.floor() as i32, pz.floor() as i32)
}

fn grid_cell(at: Point) -> GridPoint {
    let (x, z) = cell(at);
    (i64::from(x), i64::from(z))
}

/// The edits of one pointer drag, built against the map as it stood when the drag began.
#[derive(Debug)]
pub struct Stroke {
    tool: Tool,
    finish_only: bool,
    level: Elevation,
    shape: BrushShape,
    size: BrushSize,
    origin: Point,
    axis: AxisLock,
    last: GridPoint,
    walked: bool,
    visited_cells: HashSet<(i32, i32)>,
    visited_edges: BTreeSet<Edge>,
    cells: Vec<(i32, i32)>,
    edges: Vec<Edge>,
    edits: Vec<Edit>,
    floor_moves: Vec<NodeId>,
    repainted: Vec<NodeId>,
    pub(crate) ambiguous_replacement: Option<Cell>,
    next_node: Option<u64>,
    next_boundary: Option<u64>,
    pub(crate) exhausted_at: Option<RejectionTarget>,
    pub(crate) finish: Finish,
}

impl Stroke {
    pub(crate) fn new(session: &Session, level: Elevation, lock_axis: bool, at: Point) -> Self {
        let map = session.map().dungeon();
        let tool = session.tool;
        let shape = session.brush_shape;
        let mut stroke = Self {
            tool,
            finish_only: tool == Tool::Floor && session.finish_only(),
            level,
            shape,
            size: session.brush_size,
            origin: at,
            axis: if lock_axis {
                AxisLock::Pending
            } else {
                AxisLock::Off
            },
            last: if session.paints_sides() && shape != BrushShape::Rectangle {
                corner(at)
            } else {
                grid_cell(at)
            },
            walked: false,
            visited_cells: HashSet::new(),
            visited_edges: BTreeSet::new(),
            cells: Vec::new(),
            edges: Vec::new(),
            edits: Vec::new(),
            floor_moves: Vec::new(),
            repainted: Vec::new(),
            ambiguous_replacement: None,
            next_node: map.next_node_id().map(|id| id.0),
            next_boundary: map.next_boundary_id().map(|id| id.0),
            exhausted_at: None,
            finish: session.paint_finish(),
        };
        stroke.press(map);
        stroke.preview_repaints(map);
        stroke
    }

    fn press(&mut self, map: &Dungeon) {
        let here = grid_cell(self.origin);
        if self.tool == Tool::Door {
            let ((x, z), side) = nearest_side(self.origin);
            self.visit_boundary(map, x, z, side);
        } else if self.shape == BrushShape::Rectangle {
            if self.paints_sides() {
                self.boundary_rectangle(map, here, here);
            }
        } else if self.paints_sides() {
            let [[x, z], [_, end_z]] = nearest_edge(self.origin, self.level).endpoints();
            self.stamp_sides(map, (x, z), z != end_z);
        } else {
            self.stamp_cells(map, here);
        }
    }

    pub fn tool(&self) -> Tool {
        self.tool
    }

    fn paints_sides(&self) -> bool {
        self.tool.paints_boundaries() || self.finish_only
    }

    /// Whether a cell or side went unpainted because the map has no fresh IDs.
    pub fn out_of_ids(&self) -> bool {
        self.exhausted_at.is_some()
    }

    pub fn cells(&self) -> &[(i32, i32)] {
        &self.cells
    }

    /// The inclusive cell corners of a floor or erase rectangle.
    pub fn cell_rectangle(&self) -> Option<[(i32, i32); 2]> {
        if self.shape != BrushShape::Rectangle || self.paints_sides() {
            return None;
        }
        let (x, z) = cell(self.origin);
        let (end_x, end_z) = (self.last.0 as i32, self.last.1 as i32);
        Some([(x.min(end_x), z.min(end_z)), (x.max(end_x), z.max(end_z))])
    }

    /// The first cell with several floors that could move, so the whole stroke will be refused.
    /// A rectangle can span far more cells than the map has floors, so this looks at the floors.
    pub(crate) fn ambiguous_cell(&self, map: &Dungeon) -> Option<Cell> {
        self.ambiguous_replacement.or_else(|| {
            let [(left, top), (right, bottom)] =
                self.cell_rectangle().filter(|_| self.tool == Tool::Floor)?;
            map.floors()
                .values()
                .filter(|floor| {
                    (left..=right).contains(&floor.x) && (top..=bottom).contains(&floor.z)
                })
                .map(|&floor| Cell {
                    level: self.level,
                    ..floor
                })
                .filter(|&cell| floor_paint_target(map, cell) == Some(FloorPaintTarget::Ambiguous))
                .min_by_key(|cell| (cell.z, cell.x))
        })
    }

    pub(crate) fn preview_repaints(&mut self, map: &Dungeon) {
        if self.repainted.is_empty() {
            return;
        }
        // Exact hits depend on the neighbors left by the entire stroke.
        let candidate;
        let map = if self.edits.is_empty() && self.floor_moves.is_empty() {
            map
        } else {
            let mut edits = std::borrow::Cow::Borrowed(self.edits.as_slice());
            if !self.floor_moves.is_empty() {
                edits.to_mut().push(Edit::MoveFloorElevations(
                    self.floor_moves.clone(),
                    self.level,
                ));
            }
            let Ok(normalized) = auto_walls::normalize_floor_moves(map, &edits) else {
                return;
            };
            let Ok(after) = map.edited(&normalized) else {
                return;
            };
            candidate = after;
            &candidate
        };
        for &id in &self.repainted {
            if Side::ALL
                .into_iter()
                .filter_map(|side| map.finish_neighbor(id, side))
                .any(|to| map.finish(id, to) != Some(self.finish))
            {
                let cell = map.floors()[&id];
                self.cells.push((cell.x, cell.z));
            }
        }
    }

    pub(crate) fn prepare_commit(&mut self, map: &Dungeon) {
        if let Some([(left, top), (right, bottom)]) = self.cell_rectangle() {
            for z in top..=bottom {
                for x in left..=right {
                    self.edit_cell(map, (x, z));
                }
            }
        }
        if !self.floor_moves.is_empty() {
            self.edits.push(Edit::MoveFloorElevations(
                std::mem::take(&mut self.floor_moves),
                self.level,
            ));
        }
    }

    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    pub(crate) fn edits(&self) -> &[Edit] {
        &self.edits
    }

    pub(crate) fn into_edits(self) -> (Vec<Edit>, Vec<NodeId>) {
        (self.edits, self.repainted)
    }

    pub(crate) fn extend(&mut self, map: &Dungeon, mut to: Point) {
        if self.tool == Tool::Door {
            return;
        }
        if matches!(self.axis, AxisLock::Pending) {
            let dx = (to.0 - self.origin.0).abs();
            let dz = (to.1 - self.origin.1).abs();
            if dx.max(dz) < 0.25 {
                return;
            }
            self.axis = if dx >= dz { AxisLock::X } else { AxisLock::Z };
        }
        match self.axis {
            AxisLock::X => to.1 = self.origin.1,
            AxisLock::Z => to.0 = self.origin.0,
            _ => {}
        }

        let boundaries = self.paints_sides();
        let end = if boundaries && self.shape != BrushShape::Rectangle {
            corner(to)
        } else {
            grid_cell(to)
        };
        if self.tool == Tool::Floor && !self.finish_only {
            if end == self.last {
                return;
            }
            // Only additions and moves stay in the preview as the drag changes.
            self.cells
                .truncate(self.edits.len() + self.floor_moves.len());
        }
        match self.shape {
            BrushShape::Freehand if boundaries => self.walk_corners(map, to),
            BrushShape::Freehand => {
                self.line(map, self.last, end);
                self.last = end;
            }
            _ if end == self.last => {}
            BrushShape::Rectangle => {
                if boundaries {
                    self.reset_edits(map);
                    self.boundary_rectangle(map, grid_cell(self.origin), end);
                }
                self.last = end;
            }
            BrushShape::Line => {
                self.reset_edits(map);
                let start = if boundaries {
                    corner(self.origin)
                } else {
                    grid_cell(self.origin)
                };
                if start == end {
                    self.press(map);
                } else {
                    self.line(map, start, end);
                }
                self.last = end;
            }
        }
        self.preview_repaints(map);
    }

    fn line(&mut self, map: &Dungeon, start: GridPoint, end: GridPoint) {
        let boundaries = self.paints_sides();
        if !boundaries {
            self.stamp_cells(map, start);
        }
        let (dx, dz) = (end.0 - start.0, end.1 - start.1);
        let (nx, nz) = (i128::from(dx.abs()), i128::from(dz.abs()));
        let (mut ix, mut iz) = (0, 0);
        let mut from = start;
        while ix < nx || iz < nz {
            let mut to = from;
            // Line mode keeps the same side joins when the endpoints swap.
            let x_first = (2 * ix + 1) * nz;
            let z_first = (2 * iz + 1) * nx;
            if iz == nz
                || (ix < nx
                    && (x_first < z_first
                        || (x_first == z_first && dx < 0 && self.shape == BrushShape::Line)))
            {
                to.0 += dx.signum();
                ix += 1;
            } else {
                to.1 += dz.signum();
                iz += 1;
            }
            if boundaries {
                self.stamp_sides(map, (from.0.min(to.0), from.1.min(to.1)), from.0 == to.0);
            } else {
                self.stamp_cells(map, to);
            }
            from = to;
        }
    }

    fn boundary_rectangle(&mut self, map: &Dungeon, (ax, az): GridPoint, (bx, bz): GridPoint) {
        let (left, right) = (ax.min(bx) as i32, ax.max(bx) as i32);
        let (top, bottom) = (az.min(bz) as i32, az.max(bz) as i32);
        for x in left..=right {
            self.visit_boundary(map, x, top, Side::North);
            self.visit_boundary(map, x, bottom, Side::South);
        }
        for z in top..=bottom {
            self.visit_boundary(map, left, z, Side::West);
            self.visit_boundary(map, right, z, Side::East);
        }
    }

    fn walk_corners(&mut self, map: &Dungeon, (mut px, mut pz): Point) {
        match self.axis {
            AxisLock::X => pz = corner(self.origin).1 as f32,
            AxisLock::Z => px = corner(self.origin).0 as f32,
            _ => {}
        }
        let clamp = |v: f32| f64::from(v).clamp(f64::from(i32::MIN), f64::from(i32::MAX) + 1.0);
        let (px, pz) = (clamp(px), clamp(pz));
        if !px.is_finite() || !pz.is_finite() {
            return;
        }
        let distance = |(x, z): GridPoint| (px - x as f64).hypot(pz - z as f64);
        loop {
            let from = self.last;
            let (dx, dz) = (px - from.0 as f64, pz - from.1 as f64);
            let to = if dx.abs() >= dz.abs() {
                (from.0 + dx.signum() as i64, from.1)
            } else {
                (from.0, from.1 + dz.signum() as i64)
            };
            if distance(from) - distance(to) < STEP_MARGIN {
                return;
            }
            if !self.walked {
                self.walked = true;
                self.reset_edits(map);
            }
            self.stamp_sides(map, (from.0.min(to.0), from.1.min(to.1)), from.0 == to.0);
            self.last = to;
        }
    }

    fn reset_edits(&mut self, map: &Dungeon) {
        self.visited_cells.clear();
        self.visited_edges.clear();
        self.cells.clear();
        self.edges.clear();
        self.edits.clear();
        self.floor_moves.clear();
        self.repainted.clear();
        self.ambiguous_replacement = None;
        self.next_node = map.next_node_id().map(|id| id.0);
        self.next_boundary = map.next_boundary_id().map(|id| id.0);
        self.exhausted_at = None;
    }

    fn stamp_cells(&mut self, map: &Dungeon, (x, z): GridPoint) {
        for dz in self.size.offsets() {
            for dx in self.size.offsets() {
                if let (Ok(x), Ok(z)) = (
                    i32::try_from(x + i64::from(dx)),
                    i32::try_from(z + i64::from(dz)),
                ) {
                    self.visit_cell(map, (x, z));
                }
            }
        }
    }

    fn stamp_sides(&mut self, map: &Dungeon, (x, z): GridPoint, vertical: bool) {
        for dz in self.size.offsets() {
            for dx in self.size.offsets() {
                let x = x + i64::from(dx);
                let z = z + i64::from(dz);
                let (x, z, side) = match (vertical, x, z) {
                    (true, x, z) if x == i64::from(i32::MAX) + 1 => (x - 1, z, Side::East),
                    (false, x, z) if z == i64::from(i32::MAX) + 1 => (x, z - 1, Side::South),
                    (true, x, z) => (x, z, Side::West),
                    (false, x, z) => (x, z, Side::North),
                };
                if let (Ok(x), Ok(z)) = (i32::try_from(x), i32::try_from(z)) {
                    self.visit_boundary(map, x, z, side);
                }
            }
        }
    }

    fn visit_cell(&mut self, map: &Dungeon, point: (i32, i32)) {
        if self.visited_cells.insert(point) {
            self.edit_cell(map, point);
        }
    }

    fn edit_cell(&mut self, map: &Dungeon, (x, z): (i32, i32)) {
        let cell = Cell {
            x,
            z,
            level: self.level,
        };
        let edit = match self.tool {
            Tool::Floor => match floor_paint_target(map, cell) {
                Some(FloorPaintTarget::Replace(id)) => {
                    self.floor_moves.push(id);
                    self.cells.push((x, z));
                    return;
                }
                Some(FloorPaintTarget::Ambiguous) => {
                    self.ambiguous_replacement.get_or_insert(cell);
                    return;
                }
                Some(FloorPaintTarget::New) => match paint(&mut self.next_node, cell) {
                    Ok(edit) => edit,
                    Err(_) => {
                        self.exhausted_at.get_or_insert(RejectionTarget::Cell(cell));
                        return;
                    }
                },
                Some(FloorPaintTarget::Exact) => {
                    self.repainted.push(map.at(cell).unwrap());
                    return;
                }
                None => return,
            },
            Tool::Erase => match map.at(cell) {
                Some(id) => Edit::Erase(id),
                None => return,
            },
            _ => return,
        };
        self.edits.push(edit);
        self.cells.push((x, z));
    }

    fn visit_boundary(&mut self, map: &Dungeon, x: i32, z: i32, side: Side) {
        let cell = Cell {
            x,
            z,
            level: self.level,
        };
        let edge = cell.edge(side);
        if !self.visited_edges.insert(edge) {
            return;
        }
        let Some((node, side)) = map.at(cell).map(|id| (id, side)).or_else(|| {
            cell.neighbor(side)
                .and_then(|cell| map.at(cell))
                .map(|id| (id, side.opposite()))
        }) else {
            return;
        };
        // The brush elevation locates an exact existing endpoint, never a floor
        // to replace or move. Use the same mutual-uniqueness rule as normal Floor
        // paint, before walls and clearance; the explicit pair keeps that intent.
        // The visited edge is canonical at this stroke's latched level, so either
        // face of the edge reaches the same pair and one command per stroke.
        if self.finish_only {
            if let Some(to) = map.finish_neighbor(node, side) {
                if map.finish(node, to) != Some(self.finish) {
                    self.edits.push(Edit::SetFinish(node, to, self.finish));
                    self.edges.push(edge);
                }
            }
            return;
        }
        let existing = map.boundaries().get(&edge);
        let kind = match self.tool {
            Tool::Wall => BoundaryKind::Wall,
            Tool::Door => BoundaryKind::Door,
            Tool::Opening => BoundaryKind::Opening,
            Tool::Clear => {
                if existing.is_some() {
                    self.edits.push(Edit::ClearBoundary(node, side));
                    self.edges.push(edge);
                }
                return;
            }
            Tool::Floor | Tool::Erase | Tool::Fill | Tool::Select => return,
        };
        let edit = match existing {
            Some(boundary) if boundary.kind == kind => return,
            _ if kind == BoundaryKind::Opening => Edit::Open(node, side),
            Some(boundary) => Edit::SetBoundary(node, side, Boundary { kind, ..*boundary }),
            None => {
                let Some(id) = self.next_boundary else {
                    self.exhausted_at
                        .get_or_insert(RejectionTarget::Side(node, side));
                    return;
                };
                self.next_boundary = id.checked_add(1);
                Edit::SetBoundary(
                    node,
                    side,
                    Boundary {
                        id: BoundaryId(id),
                        kind,
                    },
                )
            }
        };
        self.edits.push(edit);
        self.edges.push(edge);
    }
}

pub(crate) fn paint(next: &mut Option<u64>, cell: Cell) -> Result<Edit, EditError> {
    let id = next.ok_or(EditError::IdExhausted)?;
    *next = id.checked_add(1);
    Ok(Edit::Paint(NodeId(id), cell))
}
