// Test-only include in desktop/src/preview/panel/tests.rs, alongside the R1 Feed.
mod i106_r1b_extra {
    use super::*;
    use crate::input::i106_input::Feed;
    use crate::shortcuts::{Action, Keymap};
    use bdrpg::spatial::Side::{East, North, South, West};
    use bevy::input::{
        keyboard::{Key as K, KeyCode as C, NativeKey},
        ButtonState::{self, Pressed as P, Released as R},
    };

    type Input = (C, K, ButtonState, bool);
    const SHIFT: Input = (C::ShiftRight, K::Shift, P, false);
    const UP: Input = (C::ArrowUp, K::ArrowUp, P, false);
    const RP: Input = (C::ArrowUp, K::ArrowUp, P, true);
    const UP_END: Input = (C::ArrowUp, K::ArrowUp, R, false);
    const UNKNOWN: K = K::Unidentified(NativeKey::Unidentified);

    fn launch(mut e: Editor) -> Feed {
        e.play = playing(
            &e.session,
            Player::launch(e.session.compiled(), None).unwrap(),
        );
        let mut f = Feed::new(e);
        f.frame(0., &[]);
        f
    }
    fn e(f: &Feed) -> &Editor {
        f.app.world().resource::<Editor>()
    }
    fn w(f: &Feed) -> &Walk {
        e(f).play.walk.as_ref().unwrap()
    }
    fn clean(f: &Feed) {
        let s = &e(f).session;
        assert_eq!(s.revision(), 0);
        assert!(!s.unsaved() && !s.can_undo() && !s.can_redo());
    }

    #[test]
    fn interruption_before_and_after_arrival_requires_a_new_press() {
        for (code, logical) in [
            (C::SuperRight, K::Meta),
            (C::SuperRight, UNKNOWN),
            (C::CapsLock, K::Super),
            (C::AltRight, K::AltGraph),
            (C::ControlRight, UNKNOWN),
            (C::KeyJ, K::Character("J".into())),
        ] {
            for interrupt in [0.11, 0.24] {
                let root = tempfile::tempdir().unwrap();
                let mut f = launch(run_hall(root.path()));
                f.frame(0.1, &[SHIFT, UP]);
                if interrupt > 0.23 {
                    f.frame(0.23, &[]);
                    assert!(w(&f).motion.is_none());
                }
                f.frame(
                    interrupt,
                    &[
                        (code, logical.clone(), P, false),
                        RP,
                        (code, logical.clone(), R, false),
                    ],
                );
                f.frame(0.51, &[RP]);
                f.frame(0.8, &[]);
                assert_eq!(w(&f).player.node, NodeId(2), "{code:?}/{interrupt}");
                assert!(!w(&f).run_held && w(&f).motion.is_none());
                f.frame(0.81, &[UP_END, UP]);
                assert_eq!(w(&f).player.node, NodeId(3));
                assert!(w(&f).run_held);
                f.frame(1., &[RP]);
                f.frame(1.1, &[]);
                assert_eq!(w(&f).player.node, NodeId(4));
                clean(&f);
            }
        }
    }

    #[test]
    fn transferred_modifiers_and_aliases_with_a_changed_logical_key() {
        for (binding, right, left, key) in [
            ("Shift+Up", SHIFT, (C::CapsLock, K::Shift, P, false), UP),
            (
                "Shift+Up",
                (C::ShiftRight, UNKNOWN, P, false),
                (C::ShiftLeft, UNKNOWN, P, false),
                UP,
            ),
            (
                "Ctrl+F6",
                (C::ControlRight, K::Control, P, false),
                (C::CapsLock, K::Control, P, false),
                (C::F6, K::F6, P, false),
            ),
            (
                "Alt+Up",
                (C::AltRight, K::AltGraph, P, false),
                (C::AltLeft, K::Alt, P, false),
                UP,
            ),
        ] {
            for gap in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let mut editor = run_hall(root.path());
                let cfg = tempfile::tempdir().unwrap();
                let p = cfg.path().join("keys.conf");
                std::fs::write(&p, format!("Preview run={binding}\n")).unwrap();
                editor.keymap = Keymap::from_path(Ok(p), root.path());
                assert_eq!(editor.keymap.hint(Action::Preview(Control::Run)), binding);
                let mut f = launch(editor);
                f.frame(0.1, &[right.clone(), key.clone()]);
                let mut order = [left.clone(), (right.0, UNKNOWN, R, false)];
                if gap {
                    order.reverse();
                }
                f.frame(0.11, &order);
                f.frame(0.24, &[(key.0, key.1.clone(), P, true)]);
                f.frame(0.25, &[]);
                assert_eq!(
                    w(&f).player.node.0,
                    if gap { 2 } else { 3 },
                    "{binding}/{gap}"
                );
                f.frame(0.26, &[(left.0, UNKNOWN, R, false)]);
                f.frame(0.53, &[]);
                f.frame(0.91, &[]);
                assert_eq!(w(&f).player.node.0, if gap { 2 } else { 3 });
                assert!(!w(&f).run_held);
                clean(&f);
            }
        }
        for reverse in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut f = launch(run_hall(root.path()));
            let pad = (C::Numpad8, K::ArrowUp, P, false);
            let mut inputs = [UP, pad];
            if reverse {
                inputs.reverse();
            }
            f.frame(0.1, &[SHIFT, inputs[0].clone()]);
            f.frame(0.11, &[inputs[1].clone()]);
            f.frame(0.17, &[(C::Numpad8, K::Character("8".into()), P, true)]);
            f.frame(0.23, &[]);
            f.frame(0.24, &[(C::Numpad8, K::Character("8".into()), R, false)]);
            f.frame(0.44, &[RP]);
            f.frame(0.65, &[RP]);
            assert_eq!(w(&f).player.node, NodeId(2));
            assert!(!w(&f).run_held);
            f.frame(0.7, &[UP_END, UP]);
            assert_eq!(w(&f).player.node, NodeId(3));
            clean(&f);
        }
    }

    #[test]
    fn held_run_leaves_each_arrival_visible_even_after_long_frame_delays() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../abbey");
        let file = root.join("project.json");
        let before = std::fs::read(&file).unwrap();
        let route = [288, 265, 242, 219, 196, 173, 150, 127];
        for speed in [0.5, 1.0, 1.5] {
            for reverse in [false, true] {
                let mut seq = route;
                if reverse {
                    seq.reverse();
                }
                let mut editor = Editor::new(
                    Session::open(&root, None).unwrap(),
                    Keymap::for_capture(),
                    None,
                    None,
                );
                let side = if reverse { South } else { North };
                let mut reference = Player {
                    node: NodeId(seq[0]),
                    facing: side,
                };
                editor.play = playing(&editor.session, reference);
                editor.play.speed = speed;
                let mut f = Feed::new(editor);
                f.frame(0., &[]);
                let mut time = 1.;
                for (i, &next) in seq[1..].iter().enumerate() {
                    let expected = reference
                        .act(e(&f).session.compiled(), Control::Forward, |_| true)
                        .unwrap();
                    assert_eq!(reference.node, NodeId(next));
                    if i == 0 {
                        f.frame(time, &[SHIFT, UP]);
                    } else {
                        f.frame(time, &[RP]);
                    }
                    let step = w(&f).motion.as_ref().unwrap();
                    assert_eq!(step.link, expected);
                    assert_eq!(w(&f).player, reference);
                    let dt = if (reverse && next == 196) || (!reverse && next == 173) {
                        0.22
                    } else {
                        0.12
                    } / speed;
                    assert_eq!(step.duration, dt);
                    f.frame(time + dt - 0.0001, &[RP]);
                    assert!(w(&f).motion.is_some());
                    f.frame(time + 1.5, &[]);
                    assert!(w(&f).motion.is_none() && w(&f).run_held);
                    assert_eq!(w(&f).player, reference);
                    let map = e(&f).session.compiled();
                    let mut center = map.dimensions().center(map.floors()[&NodeId(next)]);
                    center[1] += f64::from(map.dimensions().eye_mm) / 1000.;
                    assert_eq!(w(&f).pose.eye, center);
                    time += 2.;
                }
                f.frame(time, &[RP]);
                assert_eq!(w(&f).blocked, Some(format!("{side:?}: exterior wall")));
                assert!(!w(&f).run_held && w(&f).bump.is_some());
                for delta in [0.06, 0.19, 0.27, 2.] {
                    f.frame(time + delta, &[RP]);
                }
                assert!(w(&f).bump.is_none());
                assert_eq!(w(&f).player, reference);
                assert_eq!(e(&f).session.map().dungeon().start(), Some(NodeId(288)));
                clean(&f);
                assert_eq!(std::fs::read(&file).unwrap(), before);
            }
        }
    }

    #[test]
    fn turns_after_release_do_not_queue_or_repeat_a_step() {
        for (code, key, facing) in [
            (C::ArrowLeft, K::ArrowLeft, West),
            (C::ArrowRight, K::ArrowRight, East),
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut f = launch(run_hall(root.path()));
            f.frame(0.1, &[SHIFT, UP]);
            f.frame(0.24, &[]);
            f.frame(
                0.25,
                &[
                    (C::ShiftRight, K::Shift, R, false),
                    (code, key.clone(), P, false),
                ],
            );
            assert_eq!(w(&f).motion.as_ref().unwrap().duration, 0.16);
            for t in [0.5, 0.6, 0.7, 0.8] {
                f.frame(t, &[RP, (code, key.clone(), P, true)]);
            }
            assert_eq!(
                w(&f).player,
                Player {
                    node: NodeId(2),
                    facing
                }
            );
            assert!(!w(&f).run_held);
            clean(&f);
        }
    }

    #[test]
    fn automatic_run_stops_at_a_low_door_before_runtime_permission() {
        use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind};
        use bdrpg::metrics::Dimensions;
        let root = tempfile::tempdir().unwrap();
        let d = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 2, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, 1, 0)),
                Edit::Paint(NodeId(3), Cell::new(0, 0, 0)),
                Edit::SetBoundary(
                    NodeId(2),
                    North,
                    Boundary {
                        id: BoundaryId(81),
                        kind: BoundaryKind::Door,
                    },
                ),
                Edit::SetDimensions(Dimensions {
                    door_height_mm: 1799,
                    ..Dimensions::default()
                }),
                Edit::SetStart(Some(NodeId(1))),
            ])
            .unwrap();
        let mut f = launch(editor(root.path(), d));
        f.frame(0.1, &[SHIFT, UP]);
        f.frame(0.35, &[]);
        let before = w(&f).player;
        assert_eq!(before.node, NodeId(2));
        for control in [Control::Run, Control::Forward] {
            let mut actor = before;
            let fail = actor
                .act(e(&f).session.compiled(), control, |_| {
                    panic!("permission on blocked route")
                })
                .unwrap_err();
            assert_eq!(fail.reason, "North: blocked by Door #81");
            assert_eq!(actor, before);
        }
        for time in [0.4, 0.5, 0.7, 0.9, 1.5] {
            f.frame(time, &[RP]);
            assert!(!w(&f).run_held && w(&f).bump.is_none());
            assert_eq!(w(&f).player, before);
            assert_eq!(w(&f).blocked.as_deref(), Some("North: blocked by Door #81"));
        }
        clean(&f);
    }
}
