use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::spatial::{Cell, Edge, Elevation, Side};
use std::collections::{BTreeSet, HashSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tool {
    Floor,
    Erase,
    Wall,
    Door,
    Opening,
    Clear,
}

impl Tool {
    pub fn paints_boundaries(self) -> bool {
        !matches!(self, Self::Floor | Self::Erase)
    }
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

fn corner((px, pz): Point) -> (i32, i32) {
    (px.round() as i32, pz.round() as i32)
}

fn cell((px, pz): Point) -> (i32, i32) {
    (px.floor() as i32, pz.floor() as i32)
}

/// The corners at either end of a cell side.
fn side_corners((x, z): (i32, i32), side: Side) -> Option<[(i32, i32); 2]> {
    let (x1, z1) = (x.checked_add(1)?, z.checked_add(1)?);
    Some(match side {
        Side::North => [(x, z), (x1, z)],
        Side::East => [(x1, z), (x1, z1)],
        Side::South => [(x, z1), (x1, z1)],
        Side::West => [(x, z), (x, z1)],
    })
}

/// The edits of one pointer drag, built against the map as it stood when the drag began.
///
/// Floor tools visit the cells under the pointer. Boundary tools paint the side nearest the
/// press, then walk the grid lines from its nearer end to the corner nearest the pointer.
#[derive(Debug)]
pub struct Stroke {
    tool: Tool,
    level: Elevation,
    /// The last cell or corner visited; `None` until a boundary drag leaves its first side.
    last: Option<(i32, i32)>,
    first_side: [(i32, i32); 2],
    visited_cells: HashSet<(i32, i32)>,
    visited_edges: BTreeSet<Edge>,
    cells: Vec<(i32, i32)>,
    edges: Vec<Edge>,
    edits: Vec<Edit>,
    next_node: Option<u64>,
    next_boundary: Option<u64>,
    out_of_ids: bool,
}

impl Stroke {
    pub(crate) fn new(tool: Tool, level: Elevation, map: &Dungeon, at: Point) -> Self {
        let mut stroke = Self {
            tool,
            level,
            last: None,
            first_side: [(0, 0); 2],
            visited_cells: HashSet::new(),
            visited_edges: BTreeSet::new(),
            cells: Vec::new(),
            edges: Vec::new(),
            edits: Vec::new(),
            next_node: map.next_node_id().map(|id| id.0),
            next_boundary: map.next_boundary_id().map(|id| id.0),
            out_of_ids: false,
        };
        if tool.paints_boundaries() {
            let (cell, side) = nearest_side(at);
            match side_corners(cell, side) {
                Some(corners) => {
                    stroke.first_side = corners;
                    stroke.visit_side(map, corners);
                }
                None => stroke.last = Some(corner(at)),
            }
        } else {
            let at = cell(at);
            stroke.last = Some(at);
            stroke.visit_cell(map, at);
        }
        stroke
    }

    pub fn tool(&self) -> Tool {
        self.tool
    }

    /// Whether a cell or side went unpainted because the map has no fresh IDs.
    pub fn out_of_ids(&self) -> bool {
        self.out_of_ids
    }

    /// The cells this stroke changes, in the order the pointer reached them.
    pub fn cells(&self) -> &[(i32, i32)] {
        &self.cells
    }

    /// The edges this stroke changes, in the order the pointer reached them.
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    pub(crate) fn edits(&self) -> &[Edit] {
        &self.edits
    }

    pub(crate) fn extend(&mut self, map: &Dungeon, to: Point) {
        if !self.tool.paints_boundaries() {
            self.walk(map, cell(to));
            return;
        }
        let to = corner(to);
        if self.last.is_none() {
            let [a, b] = self.first_side;
            if to == a || to == b {
                return;
            }
            let distance = |(x, z): (i32, i32)| {
                (i64::from(x) - i64::from(to.0)).pow(2) + (i64::from(z) - i64::from(to.1)).pow(2)
            };
            self.last = Some(if distance(b) < distance(a) { b } else { a });
        }
        self.walk(map, to);
    }

    /// Step along a 4-connected path from the previous cell or corner, so a fast drag leaves no
    /// gaps and a diagonal drag paints floors that join along their sides.
    fn walk(&mut self, map: &Dungeon, to: (i32, i32)) {
        let Some((from_x, from_z)) = self.last else {
            return;
        };
        let (dx, dz) = (
            i64::from(to.0) - i64::from(from_x),
            i64::from(to.1) - i64::from(from_z),
        );
        let (nx, nz) = (dx.abs(), dz.abs());
        let (mut x, mut z) = (from_x, from_z);
        let (mut ix, mut iz) = (0, 0);
        while ix < nx || iz < nz {
            let previous = (x, z);
            // Step along x while (ix + 0.5) / nx < (iz + 0.5) / nz, in integers.
            if iz == nz || (ix < nx && (2 * ix + 1) * nz < (2 * iz + 1) * nx) {
                x += dx.signum() as i32;
                ix += 1;
            } else {
                z += dz.signum() as i32;
                iz += 1;
            }
            if self.tool.paints_boundaries() {
                self.visit_side(map, [previous, (x, z)]);
            } else {
                self.visit_cell(map, (x, z));
            }
        }
        self.last = Some(to);
    }

    fn visit_cell(&mut self, map: &Dungeon, (x, z): (i32, i32)) {
        if !self.visited_cells.insert((x, z)) {
            return;
        }
        let cell = Cell {
            x,
            z,
            level: self.level,
        };
        let edit = match (self.tool, map.at(cell)) {
            (Tool::Floor, None) => {
                let Some(id) = self.next_node else {
                    self.out_of_ids = true;
                    return;
                };
                self.next_node = id.checked_add(1);
                Edit::Paint(NodeId(id), cell)
            }
            (Tool::Erase, Some(id)) => Edit::Erase(id),
            _ => return,
        };
        self.edits.push(edit);
        self.cells.push((x, z));
    }

    /// Paint the grid line between two adjacent corners, if a floor at the stroke's elevation
    /// lies on either side of it.
    fn visit_side(&mut self, map: &Dungeon, [a, b]: [(i32, i32); 2]) {
        let (x, z) = (a.0.min(b.0), a.1.min(b.1));
        let at = |x, z| Cell {
            x,
            z,
            level: self.level,
        };
        // The cell south or east of the line names its edge; the cell north or west may not exist.
        let (inner, side, outer) = if a.1 == b.1 {
            (at(x, z), Side::North, z.checked_sub(1).map(|z| at(x, z)))
        } else {
            (at(x, z), Side::West, x.checked_sub(1).map(|x| at(x, z)))
        };
        let edge = inner.edge(side);
        if !self.visited_edges.insert(edge) {
            return;
        }
        let Some((node, side)) = map.at(inner).map(|id| (id, side)).or_else(|| {
            outer
                .and_then(|cell| map.at(cell))
                .map(|id| (id, side.opposite()))
        }) else {
            return;
        };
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
            Tool::Floor | Tool::Erase => return,
        };
        let edit = match existing {
            Some(boundary) if boundary.kind == kind => return,
            _ if kind == BoundaryKind::Opening => Edit::Open(node, side),
            Some(boundary) => Edit::SetBoundary(node, side, Boundary { kind, ..*boundary }),
            None => {
                let Some(id) = self.next_boundary else {
                    self.out_of_ids = true;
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
