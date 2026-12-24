use bdrpg::dungeon::*;
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Elevation, Side};
fn at(x: i32, z: i32, t: i32) -> Cell { Cell { x, z, level: Elevation::from_tenths(t).unwrap() } }
fn b(n: u64, s: Side, id: u64, kind: BoundaryKind) -> Edit { Edit::SetBoundary(NodeId(n), s, Boundary { id: BoundaryId(id), kind }) }
fn lane(authored: bool, smooth: bool, heights: [i32; 6]) -> Vec<Edit> {
    // Up is north: two level tiles, two rises, two level tiles.
    let mut e = vec![Edit::SetExteriorWalls(!authored)];
    for (i, t) in heights.into_iter().enumerate() {
        let id = i as u64 + 1;
        e.push(Edit::Paint(NodeId(id), at(0, 3 - i as i32, t)));
        if authored {
            e.push(b(id, Side::West, 2 * id - 1, BoundaryKind::Wall));
            e.push(b(id, Side::East, 2 * id, BoundaryKind::Wall));
        }
    }
    if authored { e.push(b(1, Side::South, 13, BoundaryKind::Wall)); e.push(b(6, Side::North, 14, BoundaryKind::Wall)); }
    if smooth { e.push(Edit::SetSmoothUphill(NodeId(2), true)); e.push(Edit::SetSmoothUphill(NodeId(3), true)); }
    e.push(Edit::SetStart(Some(NodeId(1))));
    e
}
fn landing(e: &mut Vec<Edit>, kind: BoundaryKind) {
    // A level room beside the middle of the climb, sharing wall 6.
    e.push(b(3, Side::East, 6, kind));
    e.extend([Edit::Paint(NodeId(7), at(1, 1, 50)), Edit::Paint(NodeId(8), at(2, 1, 50))]);
    for (n, s, id) in [(7, Side::North, 21), (7, Side::South, 22), (8, Side::North, 23), (8, Side::South, 24), (8, Side::East, 25)] { e.push(b(n, s, id, BoundaryKind::Wall)); }
    e.push(Edit::SetStart(Some(NodeId(8))));
}
fn main() {
    let path = std::env::args().nth(1).unwrap();
    let h = [0, 0, 50, 100, 100, 100];
    let mut p = Project::default();
    #[allow(unused_mut)] let mut add = |name: &str, e: Vec<Edit>| {
        let d = Dungeon::default().edited(&e).unwrap_or_else(|x| panic!("{name}: {x:?}"));
        p.add_map(name.into(), d).unwrap();
    };
    add("Painted ramp walls", lane(true, true, h));
    let mut e = lane(true, true, h); e.retain(|x| !matches!(x, Edit::SetBoundary(NodeId(3), Side::East, _))); landing(&mut e, BoundaryKind::Wall);
    add("Ramp beside a landing", e);
    let mut e = lane(true, true, h); e.retain(|x| !matches!(x, Edit::SetBoundary(NodeId(3), Side::East, _))); landing(&mut e, BoundaryKind::Door);
    add("Door beside a ramp", e);
    let mut e = lane(false, true, h); e.push(Edit::Paint(NodeId(7), at(-1, -2, 100)));
    add("Auto Wall ramp", e);
    add("Painted Steps", lane(true, false, h));
    add("Edited rise", lane(true, true, [0, 0, 70, 100, 100, 100]));
    let mut e = lane(true, true, h); e.retain(|x| !matches!(x, Edit::SetBoundary(NodeId(3), Side::East, _))); landing(&mut e, BoundaryKind::Wall); e.push(Edit::SetStart(Some(NodeId(1))));
    add("Climb past a landing", e);
    let mut e = lane(true, true, h);
    for i in 0..4 { e.push(Edit::Paint(NodeId(7 + i), at(3 + i as i32, 1, 0))); }
    e.push(Edit::SetStart(Some(NodeId(10))));
    add("Ramp from outside", e);
    p.create_graded_copy(std::path::Path::new(&path)).unwrap();
}
