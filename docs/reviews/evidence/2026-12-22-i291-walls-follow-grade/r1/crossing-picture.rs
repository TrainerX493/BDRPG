
#[cfg(test)]
mod r1pic {
    use super::*;
    use bdrpg::dungeon::{Boundary, BoundaryId, Dungeon, Edit, NodeId};
    use bdrpg::spatial::{Cell, Elevation, Side};
    #[test]
    fn r1pic() {
        let at = |x, z, t| Cell { x, z, level: Elevation::from_tenths(t).unwrap() };
        let bnd = |id, s, b| Edit::SetBoundary(NodeId(id), s, Boundary { id: BoundaryId(b), kind: BoundaryKind::Wall });
        let map = Dungeon::default().edited(&[Edit::SetExteriorWalls(false),
            Edit::Paint(NodeId(1), at(0, 0, 0)), Edit::Paint(NodeId(2), at(0, -1, 70)), Edit::Paint(NodeId(5), at(0, 1, 0)),
            Edit::SetSmoothUphill(NodeId(1), true), bnd(1, Side::East, 1), bnd(2, Side::East, 2),
            Edit::Paint(NodeId(3), at(0, 0, 160)), Edit::Paint(NodeId(4), at(1, 0, 90)), Edit::Paint(NodeId(6), at(-1, 0, 160)), Edit::Paint(NodeId(7), at(2, 0, 90)),
            Edit::SetSmoothUphill(NodeId(4), true)]).unwrap().compile();
        println!("{:?}", map.links().keys().map(|l| (*l, map.traversal(*l).cloned())).collect::<Vec<_>>());
        for (n, eye, yaw, pitch) in [("down", [-1., 5.65, 1.], 1.5708, -0.35), ("up", [5., 3.9, 1.], -1.5708, 0.), ("top", [1., 5.65, 1.], 1.5708, -0.5)] {
            let im = render_look(&map, eye, yaw, pitch, [640, 400], [640, 400]);
            let mut o = format!("P6 640 400 255\n").into_bytes(); for p in &im.pixels { o.extend([p.r(), p.g(), p.b()]); }
            std::fs::write(format!("{}/{}-{n}.ppm", std::env::var("R1OUT").unwrap(), std::env::var("R1TAG").unwrap()), o).unwrap();
        }
    }
}
