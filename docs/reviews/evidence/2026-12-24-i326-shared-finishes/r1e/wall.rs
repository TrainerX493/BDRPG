pub(super) fn verify_wall() {
    use bdrpg::{
        dungeon::{Dungeon, Edit, Finish::Ramp, NodeId as N},
        metrics::Dimensions,
        spatial::{Cell, Elevation},
    };
    let mut count = 0;
    for side in Side::ALL {
        let axis = 2 - ascent_axis(side).0;
        for flank in grade_walls::flanks(2 - axis) {
            for near in [true, false] {
                for (stem, joint, other, arm, thickness, expected) in [
                    (70, 156, 166, 86, 200, 3.),
                    (70, 141, 171, 142, 200, 3.),
                    (70, 141, 171, 170, 200, 3.875),
                    (30, 110, 180, 180, 1200, 3.),
                    (30, 110, 180, 180, 200, 3.375),
                    (30, 110, 180, 180, 1000, 3.375),
                    (30, 110, 180, 180, 1001, 3.),
                ] {
                    let a = Cell::new(0, 0, 0);
                    let above = if near { a } else { a.neighbor(side).unwrap() };
                    let facing = if near { side } else { side.opposite() };
                    let tile = |at: Cell, t| Cell {
                        level: Elevation::from_tenths(t).unwrap(),
                        ..at
                    };
                    let d = Dungeon::default()
                        .edited(&[
                            Edit::SetDimensions(Dimensions {
                                wall_thickness_mm: thickness,
                                ..Default::default()
                            }),
                            Edit::SetExteriorWalls(true),
                            Edit::Paint(N(1), a),
                            Edit::Paint(N(2), tile(a.neighbor(flank).unwrap(), stem)),
                            Edit::Paint(N(3), tile(above, joint)),
                            Edit::Paint(N(4), tile(above.neighbor(facing).unwrap(), other)),
                            Edit::Paint(N(5), tile(above.neighbor(flank).unwrap(), arm)),
                            Edit::SetFinish(N(1), N(2), Ramp),
                            Edit::SetFinish(N(3), N(4), Ramp),
                            Edit::SetFinish(N(3), N(5), Ramp),
                        ])
                        .unwrap();
                    let m = d.compile();
                    assert_eq!(m.ramps().len(), 3, "{side:?} {near} {joint} {arm}");
                    let edge = a.edge(side);
                    let b = m.generated_walls()[&edge];
                    assert_eq!(b.max[1], 3.);
                    let slopes = grade_walls::slopes(&m, [1., 1., 1.], 10.);
                    let x = if ascent_axis(flank).1 { 2. } else { 0. };
                    let mut end = None;
                    grade_walls::draw(&m, &slopes, edge, &[b], |part, profile| {
                        if (part.min[axis]..=part.max[axis]).contains(&x) {
                            end = Some(match profile {
                                Some(Profile::Wall { crest, .. }) => crest.height_at(x),
                                _ => part.max[1],
                            });
                        }
                    });
                    assert_eq!(
                        end,
                        Some(expected),
                        "{side:?} {flank:?} near={near} t={thickness} arm={arm}"
                    );
                    assert_eq!(m.generated_walls()[&edge], b);
                    assert_eq!(m.traversals(), d.compile().traversals());
                    count += 1;
                }
            }
        }
    }
    println!("{count} rotated and reflected wall checks passed, both strips, edge, interior, diagonal, grazing, safe raise, unchanged blocks and routes");
}
