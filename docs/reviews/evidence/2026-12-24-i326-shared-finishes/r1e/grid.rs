use bdrpg::{
    dungeon::{
        Boundary, BoundaryId, BoundaryKind, Dungeon, Edit,
        Finish::{Ramp, Step},
        NodeId as N,
    },
    layout::LayoutEdit,
    metrics::Dimensions,
    navigation::{FollowError, LinkId::Neighbor},
    project::Project,
    spatial::{Cell, Elevation, Side},
};
use editor_model::{CellRect, Levels, Selection, Session};
fn at(c: Cell, t: i32) -> Cell {
    Cell {
        level: Elevation::from_tenths(t).unwrap(),
        ..c
    }
}
fn main() {
    let mut count = 0;
    for cell_mm in [2000, 2001, 2029, 2100, 99999, 100000] {
        for density in [2, 18, 65534] {
            for x in [i32::MIN + 1, -8, 1, i32::MAX - 1] {
                for sign in [-1, 1] {
                    let d = Dimensions {
                        cell_mm,
                        elevation_mm: 263,
                        step_mm: 1,
                        ..Default::default()
                    };
                    let c = at(Cell::new(x, -x - 1, 0), -17 * sign);
                    let mut ops = vec![
                        Edit::SetDimensions(d),
                        Edit::Layout(LayoutEdit::SetSubdivisions(density)),
                        Edit::Paint(N(1), c),
                    ];
                    for (i, side) in Side::ALL.into_iter().enumerate() {
                        let id = N(2 + i as u64);
                        ops.push(Edit::Paint(id, at(c.neighbor(side).unwrap(), 52 * sign)));
                        ops.push(Edit::PaintFinish(id, Ramp));
                    }
                    let map = Dungeon::default().edited(&ops).unwrap();
                    let m = map.compile();
                    assert_eq!((m.floor_facets().len(), m.smooth_runs().len()), (8, 4));
                    for (i, side) in Side::ALL.into_iter().enumerate() {
                        let id = N(2 + i as u64);
                        let b = m.floors()[&id];
                        let axis = if c.x == b.x { 2 } else { 0 };
                        let northwest = b.x < c.x || b.z < c.z;
                        let face = (if axis == 0 {
                            i64::from(c.x.max(b.x))
                        } else {
                            i64::from(c.z.max(b.z))
                        } * i64::from(cell_mm)) as f64
                            / 1000.;
                        let level = f64::from(35 * sign * 263) / 20000.;
                        let r = m
                            .smooth_runs()
                            .iter()
                            .find(|r| r.to == id || r.from == id)
                            .unwrap();
                        let p = r.bounds;
                        assert_eq!(if northwest { p.max } else { p.min }[axis], face);
                        assert_eq!(if sign > 0 { p.min } else { p.max }[1], level);
                        let facets: Vec<_> = m
                            .floor_facets()
                            .iter()
                            .filter(|f| f.points[1][axis] == face)
                            .collect();
                        assert_eq!(facets.len(), 2);
                        for f in facets {
                            assert_eq!(f.points[1][1], level);
                            assert_eq!(f.points[2][1], level);
                            assert_eq!(f.points[2][axis], face);
                            let other = 2 - axis;
                            assert!([p.min[other], p.max[other]].contains(&f.points[2][other]));
                        }
                        for (a, b) in [(N(1), id), (id, N(1))] {
                            let mut actor = m.try_preview_at(a).unwrap();
                            assert_eq!(
                                actor.try_follow(Neighbor(a, b), |_| false),
                                Err(FollowError::Denied)
                            );
                            assert_eq!(actor.current(), a);
                            assert!(actor.follow(Neighbor(a, b)));
                            let replaced = map.edited(&[Edit::PaintFinish(a, Step)]).unwrap();
                            assert_eq!(replaced.finish(a, b), Some(Step));
                            assert_eq!(
                                replaced.compile().ramps().len(),
                                if a == id { 3 } else { 0 }
                            );
                        }
                        assert_eq!(map.finish_neighbor(N(1), side), Some(id));
                        count += 1;
                    }
                }
            }
        }
    }
    println!("{count} exact run/facet matches with permission denial and both-end replacements");
    for side in Side::ALL {
        for turn in [false, true] {
            let a = Cell::new(0, 0, 0);
            let b = at(a.neighbor(side).unwrap(), 10);
            let hidden = if turn { at(a, 80) } else { at(b, -70) };
            let face = if turn { side } else { side.opposite() };
            let d = Dungeon::default()
                .edited(&[
                    Edit::Paint(N(1), a),
                    Edit::Paint(N(2), b),
                    Edit::PaintFinish(N(1), Ramp),
                    Edit::Paint(N(3), hidden),
                    Edit::SetBoundary(
                        N(3),
                        face,
                        Boundary {
                            id: BoundaryId(4),
                            kind: BoundaryKind::Wall,
                        },
                    ),
                ])
                .unwrap();
            assert!(d.compile().ramps().is_empty());
            assert_eq!(d.finish_neighbor(N(1), side), None);
            assert_eq!(d.finish_neighbor(N(2), side.opposite()), None);
            let again = Dungeon::from_records(&d.records())
                .unwrap()
                .edited(&[
                    Edit::PaintFinish(N(1), Step),
                    Edit::PaintFinish(N(2), Step),
                    Edit::Erase(N(3)),
                ])
                .unwrap();
            assert_eq!(again.compile().ramps().len(), 1);
            let moved = again
                .edited(&[Edit::Move(N(1), at(b.neighbor(side).unwrap(), 0))])
                .unwrap();
            assert_eq!(moved.finish_neighbor(N(1), side.opposite()), Some(N(2)));
            assert_eq!(moved.finishes().count(), 0);
        }
    }
    println!("8 rotated wall-hidden stacks retained and reactivated, then dropped on relocation");
    for end in [1u64, 2] {
        for cut in [true, false] {
            let a = Cell::new(0, 0, 0);
            let b = Cell::new(1, 0, 3);
            let d = Dungeon::default()
                .edited(&[
                    Edit::Paint(N(1), a),
                    Edit::Paint(N(2), b),
                    Edit::Paint(N(3), Cell::new(6, 0, 1)),
                    Edit::Paint(N(4), Cell::new(7, 0, 0)),
                    Edit::PaintFinish(N(1), Ramp),
                    Edit::PaintFinish(N(4), Step),
                ])
                .unwrap();
            let mut p = Project::default();
            p.add_map("Pair".into(), d.clone()).unwrap();
            let dir = std::path::PathBuf::from(std::env::var_os("D").unwrap())
                .join(format!("pair-{end}-{cut}"));
            p.create_new(&dir).unwrap();
            let mut s = Session::open(&dir, None).unwrap();
            let c = d.floors()[&N(end)];
            s.elevation = c.level;
            let sel = Selection {
                area: CellRect::spanning((c.x, 0), (c.x, 0)),
                levels: Levels::Active,
                filter: Default::default(),
            };
            if cut {
                let rm = s.removal(&sel).unwrap();
                assert!(s.cut(&sel, &rm).unwrap());
            } else {
                assert!(s.copy(&sel));
            }
            assert!(s.paste((5, 0)).unwrap());
            let pasted = s.map().dungeon().clone();
            assert_eq!(pasted.at(Cell { x: 5, ..c }), Some(N(5)));
            assert_eq!(pasted.finish(N(5), N(3)), None);
            assert_eq!(pasted.finish(N(3), N(4)), Some(Step));
            assert_eq!(pasted.finish(N(1), N(2)), (!cut).then_some(Ramp));
            assert!(s.undo());
            if cut {
                assert!(s.undo())
            }
            let orig = s.map().dungeon();
            assert_eq!(orig.floors(), d.floors());
            assert!(orig.finishes().eq(d.finishes()));
            assert_eq!(orig.next_node_id(), Some(N(6)));
            assert!(s.redo());
            if cut {
                assert!(s.redo())
            }
            s.save().unwrap();
            assert_eq!(Session::open(&dir, None).unwrap().map().dungeon(), &pasted);
        }
    }
    println!("4 one-ended Copy/Cut cases, fresh IDs, Undo/Redo, retirement and reopen");
}
