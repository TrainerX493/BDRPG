use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind::*, Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Elevation, Side::*};
use std::path::Path;

fn floor(id: u64, x: i32, z: i32, level: i16) -> Edit {
    Edit::Paint(NodeId(id), Cell::new(x, z, level))
}

fn wall(id: u64, side: bdrpg::spatial::Side, kind: bdrpg::dungeon::BoundaryKind, serial: u64) -> Edit {
    Edit::SetBoundary(NodeId(id), side, Boundary { id: BoundaryId(serial), kind })
}

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let mut project = Project::default();
    let hall = Dungeon::default().edited(&[
        Edit::SetExteriorWalls(true),
        floor(21, 0, -2, 0), floor(22, 0, -3, 0), floor(23, 0, -4, 0),
        Edit::SetStart(Some(NodeId(21))),
        floor(30, 0, 0, 0), floor(31, 1, 0, 2), floor(32, 2, 0, 4),
        Edit::SetSmoothUphill(NodeId(30), true), Edit::SetSmoothUphill(NodeId(31), true),
        floor(40, -2, 1, 3), floor(41, -2, 2, 0), wall(41, South, Opening, 101),
        floor(50, 4, 1, 0), wall(50, South, Door, 102), wall(50, North, Wall, 103),
        floor(60, -4, 3, 0), wall(60, West, Door, 104), wall(60, East, Wall, 105),
        floor(70, -4, -2, 0), floor(71, -4, -2, 16),
        floor(80, 3, -3, 0), floor(81, 4, -3, 0),
        wall(80, North, Wall, 106),
    ]).unwrap();
    let compiled = hall.compile();
    assert!(!compiled.smooth_runs().is_empty());
    assert!(!compiled.step_risers().is_empty());
    assert!(!compiled.generated_walls().is_empty());
    println!("runs {:?}\nrisers {:?}\n walls {:?}\n generated {:?}",compiled.smooth_runs(),compiled.step_risers(),compiled.boundaries(),compiled.generated_walls());
    project.add_map("Hall".into(), hall).unwrap();
    let loft = Dungeon::default().edited(&[
        Edit::SetExteriorWalls(true),
        floor(21, -1, -2, 0), floor(22, -1, -1, 0), floor(23, -1, 0, 0),
        floor(24, -1, 1, 0), floor(25, 0, 1, 0), floor(26, 1, 1, 0),
        floor(27, 2, 1, 0), floor(28, 2, 2, 1),
        Edit::SetStart(Some(NodeId(21))), wall(27, East, Door, 102),
    ]).unwrap();
    project.add_map("Loft".into(), loft).unwrap();
    project.add_map("Empty".into(), Dungeon::default()).unwrap();
    let custom = Dungeon::default().edited(&[
        floor(21, 0, 0, 0),
        Edit::Layout(LayoutEdit::AddSurface(SurfaceId(7), Surface {
            min: [5, 5], max: [8, 9], level: Elevation::from_level(2)
        })),
    ]).unwrap();
    project.add_map("Deck".into(), custom).unwrap();
    for n in 0..45 {
        project.add_map(format!("Wheel-{n:02}"), Dungeon::default()).unwrap();
    }
    project.save(Path::new(&path)).unwrap();
    let roundtrip=Project::open(Path::new(&path)).unwrap();
    for (id, map) in project.maps() {
        assert_eq!(map.dungeon(), roundtrip.maps()[id].dungeon());
        println!("{id:?} {} floors={}", map.name, map.dungeon().floors().len());
    }
}
