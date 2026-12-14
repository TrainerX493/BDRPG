// Test-only include in desktop/src/preview/panel/tests.rs.
mod i106_r1 {
    use super::*;
    use crate::input::i106_input::Feed;
    use bevy::input::{
        keyboard::{Key as K, KeyCode as C},
        ButtonState::{self, Pressed as P, Released as R},
    };

    type Input = (C, K, ButtonState, bool);
    const SHIFT: Input = (C::ShiftLeft, K::Shift, P, false);
    const UP: Input = (C::ArrowUp, K::ArrowUp, P, false);
    const UP_REPEAT: Input = (C::ArrowUp, K::ArrowUp, P, true);
    const RELEASE_UP: Input = (C::ArrowUp, K::ArrowUp, R, false);
    const RELEASE_SHIFT: Input = (C::ShiftLeft, K::Shift, R, false);
    const SUPER: Input = (C::SuperLeft, K::Super, P, false);
    const RELEASE_SUPER: Input = (C::SuperLeft, K::Super, R, false);

    fn feed(editor: Editor) -> Feed {
        let mut e = editor;
        e.play = playing(
            &e.session,
            Player::launch(e.session.compiled(), None).unwrap(),
        );
        let mut f = Feed::new(e);
        f.frame(0., &[]);
        f.frame(0.1, &[]);
        f
    }

    fn walk(feed: &Feed) -> &Walk {
        feed.app
            .world()
            .resource::<Editor>()
            .play
            .walk
            .as_ref()
            .unwrap()
    }
    fn node(feed: &Feed) -> u64 {
        walk(feed).player.node.0
    }

    #[test]
    fn linux_super_cancels_a_run() {
        let mut errors = Vec::new();
        for (name, events) in [
            ("Shift off/on", vec![RELEASE_SHIFT, SHIFT]),
            ("Ctrl", vec![(C::ControlLeft, K::Control, P, false)]),
            ("Alt", vec![(C::AltLeft, K::Alt, P, false)]),
            ("Release Up", vec![RELEASE_UP]),
            ("Super held", vec![SUPER]),
            ("Super tap", vec![SUPER, RELEASE_SUPER]),
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut f = feed(run_hall(root.path()));
            f.frame(0.2, &[SHIFT, UP]);
            assert_eq!(node(&f), 2);
            assert!(walk(&f).run_held);
            f.frame(0.35, &[]);
            assert!(walk(&f).motion.is_none());
            let out = f.frame(0.36, &events);
            let immediate = node(&f);
            f.frame(0.55, &[UP_REPEAT]);
            f.frame(0.60, &[]);
            println!(
                "{name}: events={out:?}; arrival 2, interruption {immediate}, next {}",
                node(&f)
            );
            if node(&f) != 2 || walk(&f).run_held {
                errors.push(name);
            }
        }
        assert!(errors.is_empty(), "continued through {errors:?}");
    }

    #[test]
    fn modifiers_overlap_versus_gap() {
        const SR: Input = (C::ShiftRight, K::Shift, P, false);
        let mut errors = Vec::new();
        for (name, start, edges, target) in [
            (
                "overlap same batch",
                vec![SHIFT, UP],
                vec![SR, RELEASE_SHIFT],
                4,
            ),
            (
                "overlap across batches",
                vec![SHIFT, UP, SR],
                vec![RELEASE_SHIFT],
                4,
            ),
            ("actual gap", vec![SHIFT, UP], vec![RELEASE_SHIFT, SR], 2),
            ("no change", vec![SHIFT, UP], vec![], 4),
            (
                "unidentified physical Shift",
                vec![
                    (
                        C::ShiftLeft,
                        K::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
                        P,
                        false,
                    ),
                    UP,
                ],
                vec![],
                4,
            ),
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut f = feed(run_hall(root.path()));
            f.frame(0.2, &start);
            assert_eq!(node(&f), 2);
            assert!(walk(&f).run_held);
            let out = f.frame(0.24, &edges);
            f.frame(0.35, &[UP_REPEAT]);
            f.frame(0.36, &[]);
            f.frame(0.55, &[]);
            f.frame(0.60, &[]);
            println!("{name}: events={out:?}; entered {}", node(&f));
            if node(&f) != target {
                errors.push(name);
            }
        }
        assert!(errors.is_empty(), "premature or missed release: {errors:?}");
    }

    #[test]
    fn aliases_taps_repeats_and_ordinary_arrows() {
        let pad = (C::Numpad8, K::ArrowUp, P, false);
        let pad_up = (C::Numpad8, K::ArrowUp, R, false);
        let pad_repeat = (C::Numpad8, K::ArrowUp, P, true);
        for (name, initial, middle, repeat, target) in [
            ("ordinary", vec![UP], vec![], UP_REPEAT, 2),
            (
                "only Shift after arrow",
                vec![UP],
                vec![SHIFT],
                UP_REPEAT,
                2,
            ),
            (
                "tap",
                vec![SHIFT, UP, RELEASE_UP, RELEASE_SHIFT],
                vec![],
                UP_REPEAT,
                2,
            ),
            (
                "alias release",
                vec![SHIFT, UP, pad.clone()],
                vec![pad_up],
                UP_REPEAT,
                2,
            ),
            (
                "reverse alias release",
                vec![SHIFT, pad, UP],
                vec![RELEASE_UP],
                pad_repeat,
                2,
            ),
            (
                "Super first",
                vec![SUPER, SHIFT, UP],
                vec![RELEASE_SUPER],
                UP_REPEAT,
                1,
            ),
            ("held", vec![SHIFT, UP], vec![UP_REPEAT], UP_REPEAT, 4),
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut f = feed(run_hall(root.path()));
            f.frame(0.2, &initial);
            let before = node(&f);
            assert_eq!(before, if target == 1 { 1 } else { 2 }, "{name}");
            f.frame(0.22, &middle);
            for i in 1..8 {
                f.frame(0.22 + i as f64 * 0.25, &[repeat.clone()]);
            }
            println!("{name}: {before} -> {}", node(&f));
            assert_eq!(node(&f), target, "{name}");
            assert!(!walk(&f).run_held);
            assert_eq!(
                walk(&f).blocked.as_deref(),
                (target == 4).then_some("North: exterior wall")
            );
            let e = f.app.world().resource::<Editor>();
            assert!(!e.session.can_undo() && !e.session.can_redo() && !e.session.unsaved());
        }
    }

    #[test]
    fn remaps_and_legacy_shift_up() {
        use crate::shortcuts::{Action, Keymap};
        let ctrl = (C::ControlLeft, K::Control, P, false);
        let j = (C::KeyJ, K::Character("j".into()), P, false);
        let j_repeat = (C::KeyJ, K::Character("j".into()), P, true);
        for (config, hint, initial, repeat, target) in [
            (
                "Preview forward=Shift+Up",
                "Ctrl+Up",
                vec![SHIFT, UP],
                UP_REPEAT,
                2,
            ),
            (
                "Preview forward=Shift+Up",
                "Ctrl+Up",
                vec![ctrl, UP],
                UP_REPEAT,
                4,
            ),
            ("Preview run=J", "J", vec![j], j_repeat, 4),
        ] {
            let root = tempfile::tempdir().unwrap();
            let cfg = tempfile::tempdir().unwrap();
            let path = cfg.path().join("keys.conf");
            std::fs::write(&path, config).unwrap();
            let mut e = run_hall(root.path());
            e.keymap = Keymap::from_path(Ok(path.clone()), root.path());
            assert_eq!(e.keymap.hint(Action::Preview(Control::Run)), hint);
            let mut f = feed(e);
            f.frame(0.2, &initial);
            for i in 1..8 {
                f.frame(0.2 + i as f64 * 0.25, &[repeat.clone()]);
            }
            assert_eq!(node(&f), target);
            assert_eq!(std::fs::read_to_string(path).unwrap(), config);
        }
    }

    #[test]
    fn focus_switch_map_and_replace_with_same_ids() {
        for how in ["blur", "blur_regain", "map", "project", "hide"] {
            let root = tempfile::tempdir().unwrap();
            let other = tempfile::tempdir().unwrap();
            let mut f = feed(run_hall(root.path()));
            f.frame(0.2, &[SHIFT, UP]);
            assert_eq!(node(&f), 2);
            assert!(walk(&f).run_held);
            match how {
                "blur" | "blur_regain" => {
                    f.focus(false);
                    if how == "blur_regain" {
                        f.focus(true);
                    }
                }
                "hide" => f.app.world_mut().resource_mut::<Editor>().right_open = false,
                "map" => assert!(f
                    .app
                    .world_mut()
                    .resource_mut::<Editor>()
                    .session
                    .open_map(bdrpg::project::MapId(2))),
                _ => {
                    let fresh = run_hall(other.path()).session;
                    let mut e = f.app.world_mut().resource_mut::<Editor>();
                    assert_eq!(fresh.map_id(), e.session.map_id());
                    assert_eq!(fresh.revision(), e.session.revision());
                    e.replace_session(fresh);
                }
            }
            f.frame(0.3, &[]);
            if how == "blur" {
                f.focus(true);
            }
            let mut e = f.app.world_mut().resource_mut::<Editor>();
            let end = how == "map" || how == "project";
            if end {
                assert!(!e.play.active());
                e.play = playing(
                    &e.session,
                    Player::launch(e.session.compiled(), None).unwrap(),
                );
            } else {
                e.right_open = true;
                let w = e.play.walk.as_mut().unwrap();
                assert!(w.paused && !w.run_held, "{how}");
                assert_eq!(w.player.node, NodeId(2));
                w.set_paused(false);
            }
            for time in [0.4, 0.7, 0.8, 0.9] {
                f.frame(time, &[UP_REPEAT]);
            }
            assert!(!walk(&f).run_held);
            assert_eq!(node(&f), if end { 1 } else { 2 }, "{how}");
        }
    }

    fn abbey() -> Session {
        Session::open(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../abbey"),
            None,
        )
        .unwrap()
    }

    #[test]
    fn every_abbey_direction_and_permission() {
        use bdrpg::spatial::Side::*;
        let s = abbey();
        let map = s.compiled();
        let mut count = 0;
        let mut consultations = 0;
        for &origin in map.floors().keys() {
            for facing in [North, South, East, West] {
                for allow in [true, false] {
                    let at = Player {
                        node: origin,
                        facing,
                    };
                    let attempt = |command| {
                        let mut player = at;
                        let mut asked = Vec::new();
                        let result = player.act(map, command, |link| {
                            asked.push(*link);
                            allow
                        });
                        if result.is_err() {
                            assert_eq!(player, at);
                        }
                        (player, result, asked)
                    };
                    let ordinary = attempt(Control::Forward);
                    let running = attempt(Control::Run);
                    assert_eq!(ordinary, running);
                    count += 1;
                    consultations += running.2.len();
                    if !allow {
                        assert_eq!(running.0, at);
                    }
                }
            }
        }
        assert_eq!(count, 158 * 4 * 2);
        println!("{count} direction/permission pairs; {consultations} runtime checks per control");
    }

    #[test]
    fn abbey_all_speeds_and_script() {
        use bdrpg::spatial::Side::{North, South};
        let s = abbey();
        let map = s.compiled();
        let file = s.directory().join("project.json");
        let before = std::fs::read(&file).unwrap();
        let mut initial_trace = None;
        for speed in [0.5, 1.0, 1.5] {
            for (start, facing, destinations) in [
                (288, North, [265, 242, 219, 196, 173, 150, 127]),
                (127, South, [150, 173, 196, 219, 242, 265, 288]),
            ] {
                let at = Player {
                    node: NodeId(start),
                    facing,
                };
                let mut fast = playing(&s, at);
                let mut normal = playing(&s, at);
                fast.speed = speed;
                normal.speed = speed;
                fast.command(&s, Control::Run);
                for dest in destinations {
                    normal.command(&s, Control::Forward);
                    let fw = fast.walk.as_mut().unwrap();
                    let nw = normal.walk.as_mut().unwrap();
                    assert_eq!(fw.player, nw.player);
                    assert_eq!(
                        fw.player,
                        Player {
                            node: NodeId(dest),
                            facing
                        }
                    );
                    let ordinary = if matches!((facing, dest), (North, 173) | (South, 196)) {
                        0.44
                    } else {
                        0.24
                    } / speed;
                    let fm = fw.motion.as_ref().unwrap();
                    let nm = nw.motion.as_ref().unwrap();
                    assert_eq!(fm.link, nm.link);
                    assert_eq!(ordinary, nm.duration);
                    assert_eq!(fm.duration, ordinary / 2.);
                    for t in [0., 0.25, 0.5, 0.75, 0.999, 1.] {
                        fw.advance(map, t * ordinary / 2.);
                        nw.advance(map, t * ordinary);
                        assert_eq!(fw.pose, nw.pose);
                        assert_eq!(fw.motion.is_some(), t < 1.);
                    }
                    fast.hold_run(&s, true);
                }
                normal.command(&s, Control::Forward);
                let f = fast.walk.as_mut().unwrap();
                let n = normal.walk.as_mut().unwrap();
                assert_eq!(f.blocked, n.blocked);
                assert_eq!(f.player, n.player);
                assert!(!f.run_held);
                assert!(f.bump.is_some());
                let origin = f.pose;
                for t in [0., 0.06, 0.16, 0.19] {
                    let eye = f.camera(map, t);
                    assert_eq!(eye, n.camera(map, t));
                    assert_eq!(origin, f.pose);
                    if t == 0.06 {
                        assert_ne!(eye, origin);
                    }
                }
                assert!(f.bump.is_none());
                for _ in 0..8 {
                    fast.hold_run(&s, true);
                }
                assert!(fast.walk.as_ref().unwrap().bump.is_none());
                fast.command(&s, Control::Left);
                assert_eq!(
                    fast.walk
                        .as_ref()
                        .unwrap()
                        .motion
                        .as_ref()
                        .unwrap()
                        .duration,
                    0.16
                );
            }
            let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/abbey-tour.json");
            let tour = crate::preview::Tour::load(&script, &s).unwrap();
            let mut trace = Vec::new();
            tour.write_trace(&mut trace).unwrap();
            assert_eq!(std::str::from_utf8(&trace).unwrap().lines().count(), 82);
            assert_eq!(initial_trace.get_or_insert_with(|| trace.clone()), &trace);
            assert_eq!(s.map().dungeon().start(), Some(NodeId(288)));
            assert_eq!(s.revision(), 0);
            assert!(!s.unsaved() && !s.can_undo() && !s.can_redo());
            assert_eq!(std::fs::read(&file).unwrap(), before);
        }
        std::fs::write(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../r1-trace.jsonl"),
            initial_trace.unwrap(),
        )
        .unwrap();
    }
}
