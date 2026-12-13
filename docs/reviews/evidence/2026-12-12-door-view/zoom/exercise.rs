use bdrpg::{
    dungeon::{Boundary, BoundaryId, BoundaryKind as K, Dungeon, Edit, NodeId},
    navigation::{FollowError, Traversal},
    project::Project,
    spatial::{Cell, Elevation, Side::*},
};
use editor_model::{BrushShape as Shape, BrushSize as Size, Session, Tool};
use std::{
    collections::{BTreeMap, VecDeque},
    fs,
    path::Path,
};
mod canvas {
    include!(concat!(env!("REVIEW_ROOT"), "/desktop/src/canvas.rs"));
    use egui::{Context, Event as E, Modifiers, PointerButton, RawInput};
    pub fn fit_test() {
        let mut n = 0;
        for w in [400., 413.33334, 470.66666, 840., 926., 1480.] {
            let f = Rect::from_min_size(pos2(210., 54.), vec2(w, 398.));
            for span in [
                vec2(1., 1.),
                vec2(128., 128.),
                vec2(601., 1.),
                vec2(1., 601.),
                vec2(10001., 601.),
                vec2(10000001., 10000001.),
                vec2(4294967296., 1.),
            ] {
                let b = Rect::from_min_size(pos2(-27., -59.), span);
                let iv = initial_view(f, Some(b));
                assert!((w / iv.zoom - 32.).abs() < 0.0001);
                let v = fit(f, Some(b));
                assert!(f.contains_rect(v.rect_to_screen(f, b)));
                for a in [
                    f.center(),
                    f.min + vec2(7.7, 3.5),
                    f.max - vec2(8., 9.),
                    f.min + vec2(150., 74.),
                ] {
                    let mut q = v;
                    let world = q.to_world(f, a);
                    q.zoom_about(f, a, 1.14);
                    q.zoom_about(f, a, 1. / 1.14);
                    assert!((q.zoom / v.zoom - 1.).abs() < 0.00001);
                    assert!(q.to_screen(f, world).distance(a) < 0.002);
                    assert!(f.contains_rect(q.rect_to_screen(f, b)));
                    n += 1;
                }
            }
        }
        println!("fitted bounds, reciprocal zoom and anchoring: {n} checks");
    }
    fn frame(ctx: &Context, c: &mut Canvas, s: &mut Session, events: Vec<E>) {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(840., 600.))),
            events,
            ..Default::default()
        };
        ctx.run_ui(raw, |ui| c.show(ui, s, &mut None))
            .drop_without_applying_deltas();
    }
    fn btn(pos: Pos2, pressed: bool) -> E {
        E::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        }
    }
    pub fn sparse(s: &mut Session) {
        let ctx = Context::default();
        let mut c = Canvas::new(None);
        c.frame_map();
        let a = pos2(210., 310.);
        let b = pos2(620., 325.);
        frame(&ctx, &mut c, s, vec![E::PointerMoved(a)]);
        let Camera::Manual(v) = c.camera else {
            panic!()
        };
        assert!(v.zoom < 2.);
        for tool in [
            Tool::Floor,
            Tool::Erase,
            Tool::Fill,
            Tool::Door,
            Tool::Wall,
            Tool::Opening,
            Tool::Clear,
        ] {
            s.tool = tool;
            s.brush_shape = BrushShape::Rectangle;
            frame(
                &ctx,
                &mut c,
                s,
                vec![
                    E::PointerMoved(a),
                    btn(a, true),
                    E::PointerMoved(b),
                    btn(b, false),
                ],
            );
            assert_eq!(s.revision(), 0);
            assert!(s.stroke().is_none());
        }
        s.tool = Tool::Floor;
        s.brush_shape = BrushShape::Freehand;
        frame(&ctx, &mut c, s, vec![E::PointerMoved(a), E::Zoom(2.)]);
        let Camera::Manual(v2) = c.camera else {
            panic!()
        };
        assert!(v2.zoom > 2.);
        frame(&ctx, &mut c, s, vec![btn(a, true), btn(a, false)]);
        assert_eq!(s.revision(), 1);
        assert!(s.undo());
        frame(&ctx, &mut c, s, vec![E::PointerMoved(a), E::Zoom(0.5)]);
        let Camera::Manual(v3) = c.camera else {
            panic!()
        };
        assert!((v3.zoom - v.zoom).abs() < 0.0001);
        assert!((v3.center - v.center).length() < 0.001);
        println!("sparse no-ops on all seven tools; changed, undid, zoomed back: {v:?} -> {v2:?} -> {v3:?}");
        frame(
            &ctx,
            &mut c,
            s,
            vec![btn(a, true), btn(a, false), E::PointerMoved(b), E::Zoom(2.)],
        );
        println!(
            "mixed click while read-only + zoom event: revision={}, floors={:?}",
            s.revision(),
            s.map().dungeon().floors().values().collect::<Vec<_>>()
        );
    }
    pub fn gesture(s: &mut Session) {
        let ctx = Context::default();
        let mut c = Canvas::new(Some(View::new(vec2(11.5, 6.5), 32.)));
        let a = pos2(324., 373.);
        let b = pos2(516., 373.);
        s.tool = Tool::Door;
        let edge = bdrpg::spatial::Cell::new(8, 8, 0).edge(bdrpg::spatial::Side::South);
        let mut n = 0;
        for shape in [
            BrushShape::Freehand,
            BrushShape::Line,
            BrushShape::Rectangle,
        ] {
            for size in [BrushSize::One, BrushSize::Two, BrushSize::Three] {
                s.brush_shape = shape;
                s.brush_size = size;
                frame(&ctx, &mut c, s, vec![E::PointerMoved(a)]);
                frame(&ctx, &mut c, s, vec![btn(a, true), E::PointerMoved(b)]);
                assert_eq!(s.stroke().unwrap().edges(), &[edge]);
                s.cancel_stroke();
                frame(&ctx, &mut c, s, vec![btn(b, false)]);
                assert_eq!(s.revision(), 0);
                frame(
                    &ctx,
                    &mut c,
                    s,
                    vec![
                        E::PointerMoved(a),
                        btn(a, true),
                        E::PointerMoved(b),
                        btn(b, false),
                    ],
                );
                let d = s.map().dungeon();
                assert_eq!(d.boundaries().len(), 13);
                assert_eq!(d.boundaries()[&edge].kind, BoundaryKind::Door);
                assert!(s.undo());
                assert_eq!(s.map().dungeon().boundaries().len(), 12);
                n += 1;
            }
        }
        println!("canvas press / drag / cancel / release and same-frame door cases {n}");
    }
}
fn fixture(path: &Path, cells: &[Cell], extra: &[Edit]) -> Session {
    let mut p = Project::default();
    let mut edits: Vec<_> = cells
        .iter()
        .copied()
        .enumerate()
        .map(|(i, c)| Edit::Paint(NodeId(i as u64 + 1), c))
        .collect();
    edits.extend_from_slice(extra);
    p.add_map("R".into(), Dungeon::default().edited(&edits).unwrap())
        .unwrap();
    fs::create_dir_all(path).unwrap();
    p.save(path).unwrap();
    Session::open(path, None).unwrap()
}
fn main() {
    let temp = std::env::args().nth(1).unwrap();
    let dir = Path::new(&temp);
    let abbey = dir.join("abbey");
    let mut s = Session::open(&abbey, None).unwrap();
    let m = s.compiled();
    let start = m.try_preview().unwrap().current();
    let mut seen = BTreeMap::from([(start, vec![])]);
    let mut q = VecDeque::from([start]);
    let mut n = 0;
    let mut stairs = 0;
    while let Some(at) = q.pop_front() {
        for (&id, l) in m.links().iter().filter(|(_, l)| l.from == at) {
            let mut p = m.try_preview().unwrap();
            let mut path = seen[&at].clone();
            for &step in &path {
                assert!(p.follow(step))
            }
            assert_eq!(p.try_follow(id, |_| false), Err(FollowError::Denied));
            assert_eq!(p.current(), at);
            assert!(p.follow(id));
            assert_eq!(p.current(), l.to);
            n += 1;
            if m.traversal(id) == Some(&Traversal::Stair) {
                stairs += 1;
            }
            let (&back, _) = m
                .links()
                .iter()
                .find(|(_, k)| k.from == l.to && k.to == at)
                .unwrap();
            assert!(p.follow(back));
            assert_eq!(p.current(), at);
            if !seen.contains_key(&l.to) {
                path.push(id);
                seen.insert(l.to, path);
                q.push_back(l.to);
            }
        }
    }
    assert_eq!((seen.len(), n, stairs), (158, 440, 2));
    println!("Abbey nodes: {}, links: {n}, physical stair directions: {stairs}; denied and return checked for each",seen.len());
    canvas::gesture(&mut s);
    canvas::fit_test();
    let mut sparse = fixture(
        &dir.join("sparse"),
        &[Cell::new(0, 0, 0), Cell::new(600, 0, 0)],
        &[],
    );
    canvas::sparse(&mut sparse);
    let path = dir.join("brush");
    let mut count = 0;
    for lev in [-12, 0, 12] {
        let o = Cell::new(-12, -7, lev);
        for (side, (x, y), (u, v)) in [
            (North, (0.42, 0.01), (0.42, -0.01)),
            (West, (0.01, 0.38), (-0.01, 0.38)),
            (South, (0.56, 0.99), (0.56, 1.01)),
            (East, (0.99, 0.7), (1.01, 0.7)),
        ] {
            for old in [false, true] {
                let wall = Edit::SetBoundary(
                    NodeId(1),
                    side,
                    Boundary {
                        id: BoundaryId(51),
                        kind: K::Wall,
                    },
                );
                let extra = if old { vec![wall] } else { vec![] };
                let mut e = fixture(&path, &[o], &extra);
                e.elevation = Elevation(lev);
                e.tool = Tool::Door;
                for pos in [(x - 12., y - 7.), (u - 12., v - 7.)] {
                    for shape in [Shape::Freehand, Shape::Line, Shape::Rectangle] {
                        for size in [Size::One, Size::Two, Size::Three] {
                            for axis in [false, true] {
                                e.brush_shape = shape;
                                e.brush_size = size;
                                assert_eq!(e.preview_stroke(pos).unwrap().edges(), &[o.edge(side)]);
                                e.begin_stroke_with_axis(pos, axis);
                                e.extend_stroke((50., 199.));
                                e.cancel_stroke();
                                assert!(!e.finish_stroke().unwrap());
                                assert_eq!(e.revision(), 0);
                                e.begin_stroke_with_axis(pos, axis);
                                for t in [(2., 3.), (-100., 99999.), (-12.5, -6.5)] {
                                    e.extend_stroke(t);
                                    assert_eq!(e.stroke().unwrap().edges(), &[o.edge(side)]);
                                }
                                assert!(e.finish_stroke().unwrap());
                                let d = e.map().dungeon();
                                assert_eq!(d.boundaries().len(), 1);
                                let got = d.boundaries()[&o.edge(side)];
                                assert_eq!(got.kind, K::Door);
                                if old {
                                    assert_eq!(got.id, BoundaryId(51));
                                }
                                e.begin_stroke(pos);
                                e.extend_stroke((-1., -1.));
                                assert!(!e.finish_stroke().unwrap());
                                assert!(e.undo());
                                assert!(!e.can_undo());
                                assert_eq!(e.map().dungeon().boundaries().len(), old as usize);
                                assert!(e.redo());
                                assert_eq!(e.map().dungeon().boundaries()[&o.edge(side)], got);
                                if axis && shape == Shape::Rectangle && size == Size::Three {
                                    e.save().unwrap();
                                    let a = fs::read(path.join("project.json")).unwrap();
                                    let mut r = Session::open(&path, None).unwrap();
                                    assert_eq!(r.map().dungeon().boundaries()[&o.edge(side)], got);
                                    r.save().unwrap();
                                    assert_eq!(a, fs::read(path.join("project.json")).unwrap());
                                }
                                assert!(e.undo());
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    println!("door matrix: {count} passed ({} round trips)", count / 18);
    let cells: Vec<_> = (0..5)
        .flat_map(|x| (0..3).map(move |z| Cell::new(x, z, 0)))
        .collect();
    for shape in [Shape::Freehand, Shape::Line, Shape::Rectangle] {
        let mut e = fixture(&path, &cells, &[]);
        e.brush_shape = shape;
        e.brush_size = Size::Three;
        for tool in [Tool::Wall, Tool::Opening, Tool::Clear] {
            e.tool = tool;
            e.begin_stroke((0.1, 0.01));
            e.extend_stroke((4.8, 0.01));
            assert!(e.stroke().unwrap().edges().len() > 1);
            assert!(e.finish_stroke().unwrap());
            assert!(e.undo());
            assert!(e.redo());
        }
        assert!(e.map().dungeon().boundaries().is_empty());
    }
    println!("wall / opening / clear multi-edge controls passed")
}
