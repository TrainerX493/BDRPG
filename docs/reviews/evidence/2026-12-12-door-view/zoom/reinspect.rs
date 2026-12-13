mod production {
    include!(env!("PROBE_CANVAS"));
    use bdrpg::{
        dungeon::{Dungeon, Edit, NodeId},
        project::Project,
        spatial::{Cell, Side},
    };
    use egui::{
        Context, Event as E, Modifiers as M, MouseWheelUnit as U, PointerButton as P, RawInput,
        TouchPhase as T,
    };
    use std::{fs, path::Path};
    fn button(pos: Pos2, button: P, pressed: bool) -> E {
        E::PointerButton {
            pos,
            button,
            pressed,
            modifiers: M::NONE,
        }
    }
    fn press(p: Pos2) -> E {
        button(p, P::Primary, true)
    }
    fn lift(p: Pos2) -> E {
        button(p, P::Primary, false)
    }
    fn wheel() -> E {
        E::MouseWheel {
            unit: U::Line,
            delta: vec2(0., 1.),
            phase: T::Move,
            modifiers: M::NONE,
        }
    }
    fn screen() -> Rect {
        Rect::from_min_size(Pos2::ZERO, vec2(840., 600.))
    }
    fn frame(c: &mut Canvas, ctx: &Context, s: &mut Session, events: Vec<E>) -> View {
        let raw = RawInput {
            screen_rect: Some(screen()),
            events,
            predicted_dt: 1. / 60.,
            ..Default::default()
        };
        ctx.run_ui(raw, |ui| c.show(ui, s, &mut None))
            .drop_without_applying_deltas();
        let Camera::Manual(v) = c.camera else {
            panic!("missing view")
        };
        v
    }
    fn make(p: &Path, end: i32) {
        let mut proj = Project::default();
        let d = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(end, 0, 0)),
            ])
            .unwrap();
        proj.add_map("Sparse".into(), d).unwrap();
        fs::create_dir(p).unwrap();
        proj.save(p).unwrap();
    }
    fn idle(s: &Session, c: &Canvas, redo: bool) {
        assert!(!c.drawing && s.stroke().is_none());
        assert_eq!(
            (s.revision(), s.unsaved(), s.can_undo(), s.can_redo()),
            (0, redo, false, redo)
        );
        assert_eq!(s.map().dungeon().floors().len(), 2);
        assert!(s.map().dungeon().boundaries().is_empty());
    }
    pub fn run(root: &Path, old: bool) {
        let mut sparse = 0;
        let mut doors = 0;
        let mut canceled = 0;
        for notch in [false, true] {
            let p = root.join(if notch { "wheel" } else { "pinch" });
            make(&p, if notch { 414 } else { 600 });
            let a = if notch {
                screen().center()
            } else {
                pos2(210., 310.)
            };
            let b = pos2(620., 325.);
            for redo in [false, true] {
                for split in [false, true] {
                    for order in 0..3 {
                        let mut s = Session::open(&p, None).unwrap();
                        let mut c = Canvas::new(None);
                        c.frame_map();
                        let ctx = Context::default();
                        let iv = frame(&mut c, &ctx, &mut s, vec![E::PointerMoved(a)]);
                        assert!(iv.zoom < 2.);
                        if redo {
                            let big = frame(&mut c, &ctx, &mut s, vec![E::Zoom(2.)]);
                            assert!(big.zoom >= 2.);
                            frame(&mut c, &ctx, &mut s, vec![press(a), lift(a)]);
                            assert_eq!(s.revision(), 1);
                            assert!(s.undo());
                            let back = frame(&mut c, &ctx, &mut s, vec![E::Zoom(0.5)]);
                            assert!((back.zoom - iv.zoom).abs() < 0.0001);
                            assert!((back.center - iv.center).length() < 0.001);
                        }
                        idle(&s, &c, redo);
                        let mut batch = vec![press(a)];
                        if !split {
                            batch.push(lift(a))
                        };
                        if !notch {
                            batch.push(E::PointerMoved(b))
                        };
                        let at = if order == 0 { batch.len() } else { order - 1 };
                        batch.insert(at, if notch { wheel() } else { E::Zoom(2.) });
                        let mut after = frame(&mut c, &ctx, &mut s, batch);
                        if old {
                            println!(
                                "old notch {notch}: revision {}, dirty {}, undo {}, floors {:?}",
                                s.revision(),
                                s.unsaved(),
                                s.can_undo(),
                                s.map().dungeon().floors()
                            );
                            assert!(s.can_undo() && s.unsaved() && s.revision() == 1);
                            break;
                        }
                        idle(&s, &c, redo);
                        if split {
                            after = frame(&mut c, &ctx, &mut s, vec![E::PointerMoved(b), lift(b)]);
                            idle(&s, &c, redo);
                        }
                        if after.zoom < 2. {
                            after =
                                frame(&mut c, &ctx, &mut s, vec![E::PointerMoved(a), E::Zoom(2.)]);
                        }
                        assert!(after.zoom >= 2.);
                        idle(&s, &c, redo);
                        if redo {
                            assert!(s.redo());
                            assert_eq!(s.revision(), 1);
                            assert!(s.undo());
                            idle(&s, &c, redo);
                        }
                        let pt = after.to_world(screen(), a);
                        let target = Cell::new(pt.x.floor() as i32, pt.y.floor() as i32, 0);
                        frame(
                            &mut c,
                            &ctx,
                            &mut s,
                            vec![E::PointerMoved(a), press(a), lift(a)],
                        );
                        assert!(s.map().dungeon().at(target).is_some());
                        assert_eq!(s.map().dungeon().floors().len(), 3);
                        assert!(s.can_undo() && !s.can_redo() && s.unsaved());
                        assert!(s.undo());
                        idle(&s, &c, true);
                        sparse += 1;
                    }
                    if old {
                        break;
                    }
                }
                if old {
                    break;
                }
            }
        }
        let abbey = root.join("abbey");
        let a = pos2(324., 373.);
        let b = pos2(516., 373.);
        let edge = Cell::new(8, 8, 0).edge(Side::South);
        let initial = View::new(vec2(11.5, 6.5), 32.);
        for shape in [
            BrushShape::Freehand,
            BrushShape::Rectangle,
            BrushShape::Line,
        ] {
            for size in [BrushSize::One, BrushSize::Two, BrushSize::Three] {
                for zoom in [E::Zoom(2.), wheel(), E::Zoom(0.20)] {
                    for i in 0..4 {
                        let mut s = Session::open(&abbey, None).unwrap();
                        let orig = s.map().dungeon().boundaries().clone();
                        assert_eq!(orig.len(), 12);
                        assert!(!orig.contains_key(&edge));
                        s.tool = Tool::Door;
                        s.brush_shape = shape;
                        s.brush_size = size;
                        let mut c = Canvas::new(Some(initial));
                        let ctx = Context::default();
                        frame(&mut c, &ctx, &mut s, vec![E::PointerMoved(a)]);
                        let mut batch = vec![press(a), E::PointerMoved(b), lift(b)];
                        batch.insert(3 - i, zoom.clone());
                        let held = frame(&mut c, &ctx, &mut s, batch);
                        let map = s.map().dungeon().boundaries();
                        if old {
                            println!(
                                "old door: zoom after {}, original edge present {}, boundaries {}",
                                held.zoom,
                                map.contains_key(&edge),
                                map.len()
                            );
                            assert!(!map.contains_key(&edge));
                            return;
                        }
                        assert_eq!((held.center, held.zoom), (initial.center, initial.zoom));
                        assert_eq!(map.len(), 13);
                        assert_eq!(map[&edge].kind, BoundaryKind::Door);
                        for (k, v) in orig.iter() {
                            assert_eq!(&map[k], v)
                        }
                        assert_eq!(s.revision(), 1);
                        assert!(s.unsaved());
                        assert!(s.undo());
                        assert_eq!(s.map().dungeon().boundaries(), &orig);
                        assert!(!s.can_undo() && s.can_redo() && s.unsaved());
                        let later = frame(
                            &mut c,
                            &ctx,
                            &mut s,
                            vec![E::PointerMoved(b), E::Zoom(1.25)],
                        );
                        assert!(later.zoom > initial.zoom);
                        assert!(
                            later
                                .to_world(screen(), b)
                                .distance(initial.to_world(screen(), b))
                                < 0.001
                        );
                        doors += 1;
                    }
                }
                for via_undo in [false, true] {
                    let mut s = Session::open(&abbey, None).unwrap();
                    s.tool = Tool::Door;
                    s.brush_shape = shape;
                    s.brush_size = size;
                    let mut c = Canvas::new(Some(initial));
                    let ctx = Context::default();
                    frame(&mut c, &ctx, &mut s, vec![E::PointerMoved(a)]);
                    frame(
                        &mut c,
                        &ctx,
                        &mut s,
                        vec![press(a), E::PointerMoved(b), E::Zoom(2.)],
                    );
                    assert_eq!(s.stroke().unwrap().edges(), &[edge]);
                    let held = frame(
                        &mut c,
                        &ctx,
                        &mut s,
                        vec![E::PointerMoved(pos2(500., 400.)), wheel()],
                    );
                    assert_eq!(s.stroke().unwrap().edges(), &[edge]);
                    assert_eq!(held.zoom, initial.zoom);
                    if via_undo {
                        assert!(!s.undo())
                    } else {
                        s.cancel_stroke()
                    }
                    frame(&mut c, &ctx, &mut s, vec![lift(b)]);
                    assert!(
                        s.stroke().is_none()
                            && !c.drawing
                            && !s.can_undo()
                            && !s.can_redo()
                            && !s.unsaved()
                            && s.revision() == 0
                    );
                    assert_eq!(s.map().dungeon().boundaries().len(), 12);
                    frame(
                        &mut c,
                        &ctx,
                        &mut s,
                        vec![E::PointerMoved(a), press(a), lift(a)],
                    );
                    assert_eq!(s.map().dungeon().boundaries().len(), 13);
                    canceled += 1;
                }
            }
        }
        println!("passed: {sparse} read-only including held presses/redo, {doors} mixed door, {canceled} cancels");
        let mut s = Session::open(&abbey, None).unwrap();
        let ctx = Context::default();
        let mut c = Canvas::new(Some(initial));
        s.tool = Tool::Door;
        frame(&mut c, &ctx, &mut s, vec![E::PointerMoved(a)]);
        frame(&mut c, &ctx, &mut s, vec![button(a, P::Middle, true)]);
        let mid = frame(
            &mut c,
            &ctx,
            &mut s,
            vec![E::PointerMoved(a + vec2(48., 32.))],
        );
        assert_eq!(mid.center, initial.center - vec2(1.5, 1.0));
        assert!(!s.unsaved());
        let shifted = a + vec2(48., 32.);
        let v = frame(
            &mut c,
            &ctx,
            &mut s,
            vec![press(shifted), E::PointerMoved(b), lift(b), E::Zoom(2.)],
        );
        assert_eq!(v.center, mid.center);
        assert_eq!(
            s.map().dungeon().boundaries()[&edge].kind,
            BoundaryKind::Door
        );
        frame(&mut c, &ctx, &mut s, vec![button(b, P::Middle, false)]);
        assert!(s.undo());
        let w = frame(&mut c, &ctx, &mut s, vec![E::PointerMoved(b), wheel()]);
        assert!(w.zoom > mid.zoom);
        assert!(w.to_world(screen(), b).distance(mid.to_world(screen(), b)) < 0.001);
        println!(
            "pan {initial:?} => {mid:?}, press under pan+zoom held, subsequent anchored wheel {:?}",
            w
        );
    }
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    production::run(std::path::Path::new(&a[1]), a[2] == "old");
}
