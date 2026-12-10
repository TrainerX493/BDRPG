use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::spatial::{Cell, Elevation};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tool {
    Floor,
    Erase,
}

/// The edits of one pointer drag, built against the map as it stood when the drag began.
#[derive(Debug)]
pub struct Stroke {
    tool: Tool,
    level: Elevation,
    last: (i32, i32),
    visited: HashSet<(i32, i32)>,
    cells: Vec<(i32, i32)>,
    edits: Vec<Edit>,
    next_node: Option<u64>,
    out_of_ids: bool,
}

impl Stroke {
    pub(crate) fn new(tool: Tool, level: Elevation, map: &Dungeon, at: (i32, i32)) -> Self {
        let mut stroke = Self {
            tool,
            level,
            last: at,
            visited: HashSet::new(),
            cells: Vec::new(),
            edits: Vec::new(),
            next_node: map.next_node_id().map(|id| id.0),
            out_of_ids: false,
        };
        stroke.visit(map, at);
        stroke
    }

    pub fn tool(&self) -> Tool {
        self.tool
    }

    /// Whether a cell went unpainted because the map has no fresh floor IDs.
    pub fn out_of_ids(&self) -> bool {
        self.out_of_ids
    }

    /// The cells this stroke changes, in the order the pointer reached them.
    pub fn cells(&self) -> &[(i32, i32)] {
        &self.cells
    }

    pub(crate) fn edits(&self) -> &[Edit] {
        &self.edits
    }

    /// Visit every cell on a 4-connected path from the previous cell, so a fast drag leaves no
    /// gaps and a diagonal drag paints floors that join along their sides.
    pub(crate) fn extend(&mut self, map: &Dungeon, to: (i32, i32)) {
        let (from_x, from_z) = self.last;
        let (dx, dz) = (
            i64::from(to.0) - i64::from(from_x),
            i64::from(to.1) - i64::from(from_z),
        );
        let (nx, nz) = (dx.abs(), dz.abs());
        let (mut x, mut z) = (from_x, from_z);
        let (mut ix, mut iz) = (0, 0);
        while ix < nx || iz < nz {
            // Step along x while (ix + 0.5) / nx < (iz + 0.5) / nz, in integers.
            if iz == nz || (ix < nx && (2 * ix + 1) * nz < (2 * iz + 1) * nx) {
                x += dx.signum() as i32;
                ix += 1;
            } else {
                z += dz.signum() as i32;
                iz += 1;
            }
            self.visit(map, (x, z));
        }
        self.last = to;
    }

    fn visit(&mut self, map: &Dungeon, (x, z): (i32, i32)) {
        if !self.visited.insert((x, z)) {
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
}
