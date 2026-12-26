use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, Finish, NodeId};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Side};
use editor_model::Session;
fn main() {
    let (a, b, c) = (NodeId(1), NodeId(2), NodeId(3));
    let base = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(bdrpg::metrics::Dimensions {
                wall_height_mm: 1600,
                door_height_mm: 1300,
                ..Default::default()
            }),
            Edit::Paint(a, Cell::new(0, 0, 0)),
            Edit::Paint(b, Cell::new(1, 0, 1)),
            Edit::Paint(c, Cell::new(1, 0, -7)),
            Edit::SetBoundary(
                c,
                Side::West,
                Boundary {
                    id: BoundaryId(1),
                    kind: BoundaryKind::Wall,
                },
            ),
        ])
        .unwrap();
    assert_eq!(base.finish_neighbor(a, Side::East), None);
    assert_eq!(
        base.edited(&[Edit::PaintFinish(a, Finish::Ramp)]).unwrap(),
        base
    );
    let mut project = Project::default();
    project.add_map("Stack".into(), base).unwrap();
    let dir = std::path::PathBuf::from(std::env::var("R").unwrap()).join("short_stack");
    std::fs::create_dir(&dir).unwrap();
    project.save(&dir).unwrap();
    let mut s = Session::open(&dir, None).unwrap();
    println!(
        "before: {:?} {:?}",
        s.compiled().ramps(),
        s.compiled().traversals()
    );
    let changed = s.set_smooth_uphill(a, true).unwrap();
    println!(
        "Smooth uphill: changed={changed}, finish={:?}, ramps={:?}, status={:?}, links={:?}",
        s.map().dungeon().finish(a, b),
        s.compiled().ramps(),
        s.compiled().smooth_uphill_status(a),
        s.compiled().traversals()
    );
}
