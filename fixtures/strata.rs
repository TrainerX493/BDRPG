// Strata: two floors of one building authored as separate maps, for comparison overlays.
// B2F Cistern starts at level -8 and its ramp climbs to a landing at level 4. B1F Gallery
// starts at level 0, so a height offset of +4 levels puts its floor on that landing. The
// landings line up at the shared origin; B1F's east room was drawn one cell east of the hall
// it should sit over. Survey Annex has 3 m cells and can't be drawn over either.
#[path = "explicit_perimeter.rs"]
mod explicit_perimeter;

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::DEFAULT_ORDINARY_STEP_TICKS;
use bdrpg::spatial::{Cell, Side};

/// B2F: `.` at [`B2F_BASE`], `^` at [`B2F_LANDING`].
pub const B2F: [&[u8; 20]; 13] = [
    b"                    ",
    b" ......             ",
    b" ......   .......   ",
    b" ......   .......   ",
    b" ................   ",
    b" ......   .......   ",
    b" ......   .......   ",
    b"   .      .......   ",
    b"   .         .      ",
    b"  ...               ",
    b"  ...       ^^^     ",
    b"  ...       ^^^     ",
    b"                    ",
];

/// B1F, all at level 0. Its east room (x 11 to 17) should sit over B2F's hall (x 10 to 16).
pub const B1F: [&[u8; 20]; 13] = [
    b"                    ",
    b"   ....             ",
    b"   ....    .......  ",
    b"   ....    .......  ",
    b"   ...............  ",
    b"   ....    .......  ",
    b"           .......  ",
    b"             .      ",
    b"             .      ",
    b"             .      ",
    b"            ...     ",
    b"            ...     ",
    b"                    ",
];

pub const B2F_BASE: i16 = -8;
/// With 250 mm steps, 12 levels up: one 3000 mm wall height above B2F's floor.
pub const B2F_LANDING: i16 = 4;

pub const RAMP_FOOT: (i32, i32) = (13, 8);
/// Halfway up: two 1.5 m rises, each within the ordinary neighbor allowance.
pub const RAMP_MIDDLE: (i32, i32) = (13, 9);
pub const RAMP_HEAD: (i32, i32) = (13, 10);

/// Floors numbered by map, row and column: map 1 from 1, map 2 from 1001.
fn node(base: u64, x: i32, z: i32) -> NodeId {
    NodeId(base + (z * 20 + x) as u64 + 1)
}

fn floors(plan: &[&[u8; 20]], base: u64, low: i16, high: i16) -> Vec<Edit> {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    for (z, row) in plan.iter().enumerate() {
        for (x, &tile) in row.iter().enumerate() {
            let level = match tile {
                b'.' => low,
                b'^' => high,
                _ => continue,
            };
            let (x, z) = (x as i32, z as i32);
            edits.push(Edit::Paint(node(base, x, z), Cell::new(x, z, level)));
        }
    }
    edits
}

fn boundary(base: u64, id: u64, (x, z): (i32, i32), side: Side, kind: BoundaryKind) -> Edit {
    let id = BoundaryId(base + id);
    Edit::SetBoundary(node(base, x, z), side, Boundary { id, kind })
}

pub fn b2f() -> Dungeon {
    let mut edits = floors(&B2F, 0, B2F_BASE, B2F_LANDING);
    use BoundaryKind::{Door, Opening, Wall};
    edits.extend([
        boundary(0, 1, (6, 4), Side::East, Door),
        boundary(0, 2, (10, 4), Side::West, Door),
        boundary(0, 3, (3, 6), Side::South, Opening),
        boundary(0, 4, (13, 2), Side::West, Wall),
        boundary(0, 5, (13, 3), Side::West, Wall),
        boundary(0, 6, RAMP_FOOT, Side::South, Opening),
        boundary(0, 7, RAMP_HEAD, Side::North, Opening),
    ]);
    let middle = NodeId(236);
    edits.extend([
        Edit::Paint(middle, Cell::new(RAMP_MIDDLE.0, RAMP_MIDDLE.1, -2)),
        Edit::SetSmoothUphill(node(0, RAMP_FOOT.0, RAMP_FOOT.1), true),
        Edit::SetSmoothUphill(middle, true),
    ]);
    edits.push(Edit::SetStart(Some(node(0, 3, 4))));
    explicit_perimeter::with_perimeter(
        &Dungeon::default().edited(&edits).expect("valid B2F"),
        DEFAULT_ORDINARY_STEP_TICKS,
    )
}

pub fn b1f() -> Dungeon {
    let mut edits = floors(&B1F, 1000, 0, 0);
    use BoundaryKind::{Door, Opening, Wall};
    edits.extend([
        boundary(1000, 1, (6, 4), Side::East, Door),
        boundary(1000, 2, (11, 4), Side::West, Door),
        boundary(1000, 3, (13, 6), Side::South, Opening),
        boundary(1000, 4, (14, 2), Side::West, Wall),
        boundary(1000, 5, (13, 9), Side::South, Opening),
    ]);
    edits.push(Edit::SetStart(Some(node(1000, 4, 2))));
    explicit_perimeter::with_perimeter(
        &Dungeon::default().edited(&edits).expect("valid B1F"),
        DEFAULT_ORDINARY_STEP_TICKS,
    )
}

/// A small room surveyed on 3 m cells.
pub fn annex() -> Dungeon {
    let mut edits = vec![Edit::SetDimensions(Dimensions {
        cell_mm: 3000,
        ..Dimensions::default()
    })];
    for z in 1..4 {
        for x in 1..5 {
            edits.push(Edit::Paint(node(2000, x, z), Cell::new(x, z, 0)));
        }
    }
    Dungeon::default().edited(&edits).expect("valid annex")
}
