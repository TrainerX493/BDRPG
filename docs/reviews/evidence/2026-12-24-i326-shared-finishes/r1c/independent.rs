use bdrpg::{
    dungeon::{
        Boundary, BoundaryId, BoundaryKind, Dungeon, Edit,
        Finish::{Ramp, Step},
        NodeId as N,
    },
    metrics::Dimensions,
    navigation::{FollowError, LinkId::Neighbor, Traversal},
    project::Project,
    spatial::{Cell, Elevation, Side},
};
use editor_model::{
    BrushShape::{Freehand, Line, Rectangle},
    Point, Session,
};
use std::{fs, path::PathBuf};
fn scratch() -> PathBuf {
    PathBuf::from(std::env::var("D").unwrap()).join("own")
}
fn cell(x: i32, z: i32, y: i32) -> Cell {
    Cell {
        x,
        z,
        level: Elevation::from_tenths(y).unwrap(),
    }
}
fn make(name: &str, m: Dungeon) -> Session {
    let mut p = Project::default();
    p.add_map("Probe".into(), m).unwrap();
    let d = scratch().join(name);
    p.create_new(&d).unwrap();
    Session::open(&d, None).unwrap()
}
fn click(s: &mut Session, p: Point, want: bool) {
    let rev = s.revision();
    assert_eq!(s.would_change(p), want);
    assert_eq!(!s.preview_stroke(p).unwrap().cells().is_empty(), want);
    s.begin_stroke(p);
    assert_eq!(s.finish_stroke().unwrap(), want);
    assert_eq!(s.revision() != rev, want);
}
fn check_stacks() {
    let a = N(1);
    let b = N(2);
    let c = N(3);
    let d = N(4);
    for dir in Side::ALL {
        for reverse in [true, false] {
            let here = cell(0, 0, 0);
            let there = here.neighbor(dir).unwrap();
            let hidden = if reverse {
                cell(0, 0, -60)
            } else {
                cell(there.x, there.z, -70)
            };
            let side = if reverse { dir } else { dir.opposite() };
            for extra in [false, true] {
                let mut edits = vec![
                    Edit::Paint(a, here),
                    Edit::Paint(b, cell(there.x, there.z, 10)),
                    Edit::Paint(c, hidden),
                    Edit::SetDimensions(Dimensions {
                        wall_height_mm: 1600,
                        door_height_mm: 1300,
                        ..Default::default()
                    }),
                    Edit::SetBoundary(
                        c,
                        side,
                        Boundary {
                            id: BoundaryId(1),
                            kind: BoundaryKind::Wall,
                        },
                    ),
                ];
                if extra {
                    edits.push(Edit::Paint(d, cell(-there.x, -there.z, 20)))
                }
                let m = Dungeon::default().edited(&edits).unwrap();
                assert_eq!(m.finish_neighbor(a, dir), None);
                assert_eq!(m.finish_neighbor(b, dir.opposite()), None);
                assert_eq!(m.edited(&[Edit::PaintFinish(b, Ramp)]).unwrap(), m);
                let mut s = make(&format!("stack-{dir:?}-{reverse}-{extra}"), m.clone());
                let saved = s.directory().join("project.json");
                let orig = fs::read(&saved).unwrap();
                assert_eq!(s.set_smooth_uphill(a, true).unwrap(), extra);
                let done = s.map().dungeon().clone();
                assert!(!done.smooth_uphill(a));
                assert_eq!(done.finish(a, b), None);
                assert_eq!(done.finish(a, d), extra.then_some(Ramp));
                assert_eq!(s.compiled().ramps().len(), usize::from(extra));
                assert_eq!(s.undo(), extra);
                assert_eq!(s.map().dungeon(), &m);
                assert_eq!(s.redo(), extra);
                s.save().unwrap();
                if !extra {
                    assert_eq!(fs::read(&saved).unwrap(), orig);
                }
                let s = Session::open(s.directory(), None).unwrap();
                assert_eq!(s.map().dungeon(), &done);
                if !extra {
                    let old = m.edited(&[Edit::SetSmoothUphill(a, true)]).unwrap();
                    let mut legacy = make(&format!("old-{dir:?}-{reverse}"), old.clone());
                    assert!(legacy.compiled().ramps().contains_key(&(a, b)));
                    assert!(!legacy.set_smooth_uphill(a, false).unwrap());
                    legacy.save().unwrap();
                    let again = Session::open(legacy.directory(), None).unwrap();
                    assert_eq!(again.map().dungeon(), &old);
                    assert!(again.compiled().ramps().contains_key(&(a, b)));
                    for edge in [Neighbor(a, b), Neighbor(b, a)] {
                        assert_eq!(again.compiled().traversal(edge), Some(&Traversal::Walk));
                    }
                }
            }
        }
    }
    println!(
        "16 rotated stack edits, 8 legacy round trips, hidden candidates on either face passed"
    );
}
fn check_shapes() {
    let a = N(1);
    let b = N(2);
    let c = N(3);
    let d = N(4);
    let p = (0.5, 0.5);
    for shape in [Freehand, Line, Rectangle] {
        for (case, more) in [
            ("isolated", vec![]),
            (
                "ambiguous",
                vec![
                    Edit::Paint(b, cell(1, 0, 20)),
                    Edit::Paint(c, cell(1, 0, -60)),
                ],
            ),
            (
                "reverse",
                vec![
                    Edit::Paint(b, cell(1, 0, 20)),
                    Edit::Paint(c, cell(0, 0, 80)),
                ],
            ),
            ("distant", vec![Edit::Paint(b, cell(1, 0, 71))]),
        ] {
            let m = Dungeon::default()
                .edited(&[Edit::Paint(a, cell(0, 0, 0))])
                .unwrap()
                .edited(&more)
                .unwrap();
            let mut s = make(&format!("{shape:?}-{case}"), m.clone());
            s.brush_shape = shape;
            for enable in [true, false] {
                s.set_smooth_paint_default(enable);
                click(&mut s, p, false);
            }
            assert_eq!(s.map().dungeon(), &m);
            assert!(!s.can_undo());
        }
        for reverse in [true, false] {
            let group = Dungeon::default()
                .edited(&[
                    Edit::Paint(a, cell(0, 0, 0)),
                    Edit::Paint(b, cell(1, 0, 30)),
                    Edit::Paint(c, cell(0, 0, 80)),
                    Edit::Paint(d, cell(2, 0, 30)),
                    Edit::SetFinish(b, d, Step),
                ])
                .unwrap();
            let mut s = make(&format!("group-{shape:?}-{reverse}"), group.clone());
            s.brush_shape = shape;
            s.set_smooth_paint_default(true);
            let (start, end) = if reverse {
                ((2.5, 0.5), p)
            } else {
                (p, (2.5, 0.5))
            };
            for cancel in [true, false] {
                s.begin_stroke(start);
                s.set_smooth_paint_default(false);
                s.extend_stroke(end);
                let stroke = s.stroke().unwrap();
                if shape == Rectangle {
                    assert_eq!(stroke.cell_rectangle(), Some([(0, 0), (2, 0)]));
                } else {
                    let mut cells = stroke.cells().to_vec();
                    cells.sort();
                    assert_eq!(cells, [(0, 0), (1, 0), (2, 0)]);
                }
                if cancel {
                    s.cancel_stroke();
                    assert_eq!(s.map().dungeon(), &group);
                    s.set_smooth_paint_default(true);
                } else {
                    assert!(s.finish_stroke().unwrap());
                }
            }
            assert_eq!(s.revision(), 1);
            assert_eq!(
                s.map().dungeon().finishes().collect::<Vec<_>>(),
                [(a, b, Ramp), (b, d, Ramp)]
            );
            assert_eq!(s.map().dungeon().at(cell(1, 0, 0)), Some(b));
            assert_eq!(s.map().dungeon().at(cell(2, 0, 0)), Some(d));
            s.set_smooth_paint_default(true);
            click(&mut s, p, false);
            assert!(s.undo());
            assert_eq!(s.map().dungeon(), &group);
            click(&mut s, p, false);
            assert!(s.redo());
        }
        for (west, east) in [(b, c), (c, b)] {
            let m = Dungeon::default()
                .edited(&[
                    Edit::Paint(a, cell(0, 0, 0)),
                    Edit::Paint(west, cell(-1, 0, 30)),
                    Edit::Paint(east, cell(1, 0, 30)),
                    Edit::Paint(d, cell(2, 0, 20)),
                    Edit::SetFinish(a, east, Ramp),
                    Edit::SetFinish(east, d, Step),
                ])
                .unwrap();
            let mut s = make(&format!("row-{shape:?}-{west:?}"), m.clone());
            s.brush_shape = shape;
            assert_eq!(s.compiled().standing_center(a).unwrap()[1], 0.09375);
            assert!(s.set_smooth_uphill(a, true).unwrap());
            assert_eq!(s.compiled().ramps().len(), 2);
            assert!(s.undo());
            assert_eq!(&m, s.map().dungeon());
            s.elevation = cell(0, 0, 30).level;
            let high = (-0.5, 0.5);
            s.set_smooth_paint_default(false);
            click(&mut s, high, true);
            click(&mut s, high, false);
            s.set_smooth_paint_default(true);
            click(&mut s, high, true);
            click(&mut s, high, false);
            assert_eq!(s.map().dungeon().finish(a, west), Some(Ramp));
            assert_eq!(s.map().dungeon().finish(east, d), Some(Step));
            assert_eq!(s.compiled().ramps().len(), 2);
            s.save().unwrap();
            let reopened = Session::open(s.directory(), None).unwrap();
            assert_eq!(reopened.map().dungeon(), s.map().dungeon());
            assert!(!reopened.smooth_paint_default());
        }
    }
    println!("all three shapes: no-ops, grouped moves both orders, latched selection, cancellation, history and mixed rows passed");
}
fn check_cross() {
    let a = N(10);
    let here = cell(0, 0, 0);
    for rot in 0..4 {
        for sign in [-1, 1] {
            for (width, cell_mm, elevation_mm) in [
                (500, 2000, 250),
                (1999, 2000, 250),
                (1357, 2203, 267),
                (1, 2203, 267),
            ] {
                let dims = Dimensions {
                    body_width_mm: width,
                    cell_mm,
                    elevation_mm,
                    step_mm: 1,
                    ..Default::default()
                };
                let mut edits = vec![Edit::Paint(a, here), Edit::SetDimensions(dims)];
                for (i, dir) in Side::ALL.into_iter().enumerate() {
                    let loc = here.neighbor(dir).unwrap();
                    edits.push(Edit::Paint(
                        N(i as u64 + 1),
                        cell(loc.x, loc.z, sign * [30, -10, 60, 20][(i + rot) % 4]),
                    ));
                }
                let m = Dungeon::default().edited(&edits).unwrap();
                let painted = m.edited(&[Edit::PaintFinish(a, Ramp)]).unwrap();
                let map = painted.compile();
                assert_eq!(map.links(), m.compile().links());
                assert_eq!(map.ramps().len(), 4);
                for i in 1..=4 {
                    let b = N(i);
                    let mut player = map.try_preview_at(a).unwrap();
                    assert_eq!(
                        player.try_follow(Neighbor(a, b), |_| false),
                        Err(FollowError::Denied)
                    );
                    assert_eq!(player.current(), a);
                    for edge in [Neighbor(a, b), Neighbor(b, a)] {
                        assert!(player.follow(edge));
                    }
                    assert_eq!(player.current(), a);
                    let mut changed = painted.edited(&[Edit::PaintFinish(b, Step)]).unwrap();
                    assert_eq!(changed.compile().ramps().len(), 3);
                    changed = changed.edited(&[Edit::PaintFinish(b, Ramp)]).unwrap();
                    assert_eq!(changed, painted);
                }
            }
        }
    }
    println!("32 unequal junctions: 256 directed moves, denial, local replacement and restoration passed");
}
fn main() {
    fs::create_dir_all(scratch()).unwrap();
    check_stacks();
    check_shapes();
    check_cross();
}
