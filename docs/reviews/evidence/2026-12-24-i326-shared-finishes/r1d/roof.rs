mod scene;
use bdrpg::{
    dungeon::{Dungeon, Edit, Finish::Ramp, NodeId as N},
    spatial::{Cell, Elevation, Side},
};
fn main() {
    let tile = |x, z, ticks| Cell { x, z, level: Elevation::from_tenths(ticks).unwrap() };
    for dx in [1, -1] {
        let a = tile(0, 0, 0);
        let m = Dungeon::default().edited(&[
            Edit::SetExteriorWalls(true),
            Edit::Paint(N(1), a),
            Edit::Paint(N(2), tile(dx, 0, 70)),
            Edit::Paint(N(3), tile(0, 0, 156)),
            Edit::Paint(N(4), tile(0, -1, 166)),
            Edit::Paint(N(5), tile(dx, 0, 86)),
            Edit::SetFinish(N(1), N(2), Ramp),
            Edit::SetFinish(N(3), N(4), Ramp),
            Edit::SetFinish(N(3), N(5), Ramp),
        ]).unwrap().compile();
        let edge = a.edge(Side::North);
        assert_eq!(m.ramps().len(), 3);
        assert!(m.generated_walls().contains_key(&edge));
        println!("x={dx} roof={:?} wall={:?}", m.floor_facets().iter().filter(|f|f.floor==N(3) && f.points[1][2]==0.).map(|f|f.points[2]).collect::<Vec<_>>(), m.generated_walls()[&edge]);
        let eye = [1.0, 5.6, 1.];
        let pic = scene::render_look(&m, eye, 0., -60f64.to_radians(), [640, 360], [640, 360]);
        let mut ppm = b"P6\n640 360\n255\n".to_vec();
        for p in pic.pixels {ppm.extend_from_slice(&p.to_array()[..3]);}
        std::fs::write(format!("roof-{dx}.ppm"),ppm).unwrap();
    }
}
