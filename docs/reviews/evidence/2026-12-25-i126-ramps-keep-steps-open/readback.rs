//! readback create NEW_DIR | readback read DIR
//!
//! `create` makes the project. `read` compiles each map, prints every way that touches a
//! ramp, or would, with its verdict and route, and then walks it in Preview.
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
use bdrpg::navigation::{LinkId, Traversal};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Elevation};
use std::path::Path;

fn cell(x: i32, z: i32, ticks: i32) -> Cell {
    let level = Elevation::from_tenths(ticks).unwrap();
    Cell { x, z, level }
}

fn row(ramps: &[u64], extra: &[Edit]) -> Dungeon {
    // 0.0, 0.1 and 0.5 on the Elevation toolbar, going north.
    let mut edits = vec![
        Edit::Paint(NodeId(1), cell(0, 2, 0)),
        Edit::Paint(NodeId(2), cell(0, 1, 10)),
        Edit::Paint(NodeId(3), cell(0, 0, 50)),
        Edit::SetStart(Some(NodeId(1))),
    ];
    edits.extend(ramps.iter().map(|&id| Edit::SetSmoothUphill(NodeId(id), true)));
    edits.extend_from_slice(extra);
    Dungeon::default().edited(&edits).unwrap()
}

fn create(dir: &Path) {
    // Beside the ramp from 0.1 up to 0.2: a floor at 0.0.
    let side = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), cell(1, 1, 0)),
            Edit::Paint(NodeId(2), cell(0, 1, 10)),
            Edit::Paint(NodeId(3), cell(0, 0, 20)),
            Edit::SetSmoothUphill(NodeId(2), true),
            Edit::SetStart(Some(NodeId(1))),
        ])
        .unwrap();
    // A thin slab at 1.0 over the last 0.5 m before the step: real contact.
    let slab = Surface {
        min: [0, 4],
        max: [4, 5],
        level: Elevation::from_tenths(100).unwrap(),
    };
    let mut project = Project::default();
    for (name, map) in [
        ("Plain 0, 0.1, 0.5", row(&[], &[])),
        ("Ramp from 0 to 0.1, then 0.5", row(&[1], &[])),
        ("Side step to a ramp's foot", side),
        (
            "The same ramp, slab over the step",
            row(&[1], &[Edit::Layout(LayoutEdit::AddSurface(SurfaceId(1), slab))]),
        ),
    ] {
        project.add_map(name.into(), map).unwrap();
    }
    project.create_new(dir).unwrap();
}

fn read(dir: &Path) {
    for (id, map) in Project::open(dir).unwrap().maps() {
        let map = map.dungeon().compile();
        let ramps: Vec<_> = map.ramps().values().map(|r| (r.from.0, r.to.0)).collect();
        println!("map {}: ramps {ramps:?}", id.0);
        for (from, to) in [(1, 2), (2, 3), (3, 2), (2, 1)] {
            let link = LinkId::Neighbor(NodeId(from), NodeId(to));
            let verdict = match map.traversal(link) {
                Some(Traversal::Walk) => "open".to_string(),
                other => format!("{other:?}"),
            };
            let route = map.walk_route(link).unwrap();
            println!("  {from} -> {to} {verdict}, feet along {:?}", route.points());
        }
        let mut player = map.preview().unwrap();
        print!("  Preview: {}", player.current().0);
        for to in [2, 3, 2, 1] {
            let link = LinkId::Neighbor(player.current(), NodeId(to));
            match player.try_follow(link, |_| true) {
                Ok(()) => print!(" -> {}", player.current().0),
                Err(why) => {
                    print!(", stops at {}: {why:?}", player.current().0);
                    break;
                }
            }
        }
        println!();
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["create", dir] => create(Path::new(dir)),
        ["read", dir] => read(Path::new(dir)),
        _ => panic!("readback create NEW_DIR | readback read DIR"),
    }
}
