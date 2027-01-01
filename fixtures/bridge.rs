// Culvert Crossing: a walled culvert runs east from the entrance hall, under a footbridge.
// A ramp at its east end climbs to a gallery whose bridge crosses back over the culvert.
// The bridge deck and the culvert floor beneath it are separate Tile Spaces in one column.
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::spatial::{Cell, Side};

/// Culvert floors.
pub const LOWER: [&[u8; 9]; 6] = [
    b"         ",
    b"         ",
    b"..       ",
    b".........",
    b"..       ",
    b"         ",
];

/// Gallery, bridge and south balcony, one wall height (3000 mm) above the culvert.
pub const UPPER: [&[u8; 9]; 6] = [
    b"         ",
    b"    .....",
    b"    .    ",
    b"    .    ",
    b"   ...   ",
    b"   ...   ",
];

/// With 250 mm elevation steps, level 12 puts the deck exactly on top of the culvert walls.
pub const DECK_LEVEL: i16 = 12;

pub const START: NodeId = NodeId(31);
pub const RAMP_FOOT: NodeId = NodeId(39);
pub const RAMP_HEAD: NodeId = NodeId(119);

/// Lower Tile Spaces are numbered 1–60 by row, and the upper ones 101–160 above them.
pub fn node(upper: bool, x: usize, z: usize) -> NodeId {
    NodeId(u64::from(upper) * 100 + (z * 10 + x + 1) as u64)
}

/// Raw plan with both levels and explicit openings, before a fixture authors its perimeter and ramp.
pub fn plan() -> Dungeon {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    for (upper, plan, level) in [(false, LOWER, 0), (true, UPPER, DECK_LEVEL)] {
        for (z, row) in plan.iter().enumerate() {
            for (x, &tile) in row.iter().enumerate() {
                if tile == b'.' {
                    edits.push(Edit::Paint(
                        node(upper, x, z),
                        Cell::new(x as i32, z as i32, level),
                    ));
                }
            }
        }
    }
    edits.push(Edit::SetStart(Some(START)));
    // The ramp runs north through the empty cell (8, 2), so only its two ends are opened.
    for (id, floor, side) in [(1, RAMP_FOOT, Side::North), (2, RAMP_HEAD, Side::South)] {
        let id = BoundaryId(id);
        let kind = BoundaryKind::Opening;
        edits.push(Edit::SetBoundary(floor, side, Boundary { id, kind }));
    }
    Dungeon::default()
        .edited(&edits)
        .expect("valid culvert crossing")
}
