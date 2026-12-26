use bdrpg::{
    dungeon::{
        Dungeon, Edit,
        Finish::{Ramp, Step},
        NodeId as N, Transition, TransitionId, TransitionKind,
    },
    metrics::Dimensions,
    navigation::{LinkId::Neighbor, Traversal},
    project::Project,
    spatial::{Cell, Elevation, Side},
};
use editor_model::{CellRect, Levels, Selection, Session};
use std::{fs, path::PathBuf};
fn h(t: i32) -> Elevation {
    Elevation::from_tenths(t).unwrap()
}
fn main() {
    let w = PathBuf::from(std::env::var_os("W").unwrap());
    let a = N(8);
    let arms = [N(7), N(u64::MAX), N(0), N(1 << 63)];
    let mut tested = 0;
    for &(x, z) in &[
        (0, 0),
        (i32::MAX - 1, i32::MIN + 1),
        (i32::MIN + 1, i32::MAX - 1),
    ] {
        for width in [1, 501, 2028] {
            for sign in [-1, 1] {
                let dims = Dimensions {
                    cell_mm: 2029,
                    elevation_mm: 273,
                    body_width_mm: width,
                    step_mm: 1,
                    ..Default::default()
                };
                let c = Cell::new(x, z, 0);
                let mut e = vec![Edit::SetDimensions(dims), Edit::Paint(a, c)];
                let heights = [70, -69, 35, 8].map(|t| t * sign);
                for (i, b) in arms.into_iter().enumerate() {
                    e.push(Edit::Paint(
                        b,
                        Cell {
                            level: h(heights[i]),
                            ..c.neighbor(Side::ALL[i]).unwrap()
                        },
                    ));
                }
                let base = Dungeon::default().edited(&e).unwrap();
                for mask in 0u32..16 {
                    let mut p = vec![Edit::PaintFinish(a, Step)];
                    for (i, b) in arms.into_iter().enumerate() {
                        if mask & (1 << i) != 0 {
                            p.push(Edit::PaintFinish(b, Ramp));
                        }
                    }
                    let d = base.edited(&p).unwrap();
                    assert_eq!(d.finishes().count(), 4);
                    assert_eq!(Dungeon::from_records(&d.records()).unwrap(), d);
                    let m = d.compile();
                    assert_eq!(m.ramps().len(), mask.count_ones() as usize);
                    let highest = (0..4)
                        .filter(|i| mask & (1 << i) != 0)
                        .map(|i| heights[i])
                        .max()
                        .unwrap_or(0)
                        .max(0);
                    let want = f64::from(highest) * 273. * f64::from(width) / (2029. * 20000.);
                    assert!((m.standing_center(a).unwrap()[1] - want).abs() < 1e-12);
                    for b in arms {
                        for id in [Neighbor(a, b), Neighbor(b, a)] {
                            assert_eq!(
                                m.traversal(id),
                                Some(&Traversal::Walk),
                                "{x} {z} {mask} {width} {id:?}"
                            );
                            tested += 1;
                        }
                        let route = m.walk_route(Neighbor(a, b)).unwrap();
                        assert_eq!(route.points().first(), m.standing_center(a).as_ref());
                        assert_eq!(route.points().last(), m.standing_center(b).as_ref());
                        assert!(route.points().iter().eq(m
                            .walk_route(Neighbor(b, a))
                            .unwrap()
                            .points()
                            .iter()
                            .rev()));
                    }
                    let moved = d
                        .edited(&[Edit::Move(a, Cell::new(x - 1, z + 1, 3))])
                        .unwrap();
                    assert_eq!(moved.finishes().count(), 0);
                }
            }
        }
    }
    println!("{tested} directed walks, masks, extreme coordinates and IDs, highest standing, reversals and removal OK");
    let room = Dungeon::default()
        .edited(&[
            Edit::Paint(N(8), Cell::new(0, 0, 0)),
            Edit::Paint(N(7), Cell::new(0, 0, 9)),
            Edit::Paint(N(9), Cell::new(1, 0, 1)),
            Edit::Paint(N(31), Cell::new(1, 0, 10)),
            Edit::Paint(N(34), Cell::new(2, 0, 10)),
            Edit::SetFinish(N(9), N(8), Ramp),
            Edit::SetFinish(N(31), N(7), Step),
            Edit::SetFinish(N(34), N(31), Ramp),
            Edit::AddTransition(Transition {
                id: TransitionId(7),
                from: N(31),
                to: N(8),
                kind: TransitionKind::Portal,
            }),
        ])
        .unwrap();
    let mut proj = Project::default();
    proj.add_map("Room".into(), room.clone()).unwrap();
    let root = w.join("cut");
    proj.create_new(&root).unwrap();
    let mut s = Session::open(&root, None).unwrap();
    s.elevation = h(0);
    let sel = Selection {
        area: CellRect::spanning((0, 0), (1, 0)),
        levels: Levels::Range(h(100), h(0)),
        filter: Default::default(),
    };
    let rem = s.removal(&sel).unwrap();
    assert!(s.cut(&sel, &rem).unwrap());
    assert!(s.map().dungeon().finishes().next().is_none());
    assert!(s.rotate_clipboard());
    assert!(s.mirror_clipboard());
    assert!(s.paste((3, 0)).unwrap());
    let after = s.map().dungeon().clone();
    assert_eq!(after.finishes().count(), 2);
    for (i, j, f) in after.finishes() {
        assert!(i.0 > 34 && j.0 > 34);
        let l = after.floors()[&i].level.min(after.floors()[&j].level);
        assert_eq!(f, if l == h(0) { Ramp } else { Step });
    }
    let t = after.transitions().values().next().unwrap();
    assert!(t.id.0 > 7);
    assert_eq!(after.floors()[&t.from].level, h(100));
    assert_eq!(after.floors()[&t.to].level, h(0));
    assert!(s.undo() && s.undo());
    assert!(s.map().dungeon().finishes().eq(room.finishes()));
    assert!(s.redo() && s.redo());
    s.save().unwrap();
    assert_eq!(Session::open(&root, None).unwrap().map().dungeon(), &after);
    println!("stacked Cut, turn, mirror, directed Portal, excluded endpoint, ID retirement, Undo/Redo and reopen OK");
    for bad in [
        "duplicate",
        "reversed-pair",
        "self",
        "missing",
        "invalid",
        "diagonal",
        "unknown",
        "null",
        "extra",
        "v1",
    ] {
        let dir = w.join("inputs").join(bad);
        let path = dir.join("project.json");
        let bytes = fs::read(&path).unwrap();
        assert!(Project::open(&dir).is_err(), "{bad}");
        assert_eq!(bytes, fs::read(path).unwrap());
    }
    println!("10 malformed or unsupported files rejected with bytes unchanged");
}
