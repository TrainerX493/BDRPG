
#[test]
fn i105_r1_open_menu_arrow_ownership() {
    use bdrpg::spatial::Side;
    for key in [Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight] {
        let root = tempfile::tempdir().unwrap();
        let mut h = harness(corridor(root.path(), Some(NodeId(8))));
        h.get_by_label("Play").click();
        h.run();
        h.get_by_label("View").click();
        h.run();
        h.get_by_label_contains("Preview movement speed").hover();
        h.run();
        h.get_by_label("1.5×");
        assert!(egui::Popup::is_any_open(&h.ctx));
        h.key_press(key);
        h.run();
        let w = h.state().play.walk.as_ref().unwrap();
        assert_eq!(w.player.node, NodeId(8), "{key:?}");
        assert_eq!(w.player.facing, Side::North, "{key:?}");
        assert!(w.blocked.is_none() && w.motion.is_none() && w.bump.is_none(), "{key:?}");
        assert_eq!(h.state().session.revision(), 0);
        assert!(!h.state().session.unsaved());
        println!("{key:?}: no movement, turn or refusal with speed submenu open");
    }
}

#[test]
fn i105_r1_rate_while_stopped_paused_playing_and_across_maps() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    let file = root.path().join("project.json");
    let content = std::fs::read(&file).unwrap();
    let choose = |h: &mut Harness<'_, Editor>, speed: f64| {
        h.get_by_label("View").click();
        h.run();
        h.get_by_label_contains("Preview movement speed").hover();
        h.run();
        h.get_by_label(&format!("{speed}×")).click();
        h.run();
        assert_eq!(h.state().play.speed, speed);
        assert!(!egui::Popup::is_any_open(&h.ctx));
    };
    choose(&mut h, 0.5);
    assert!(!h.state().play.active());
    h.key_press(Key::ArrowRight);
    h.run();
    assert!(!h.state().play.active());
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run_steps(5);
    let w = h.state().play.walk.as_ref().unwrap();
    assert_eq!(w.player.node, NodeId(10));
    assert_eq!(w.motion.as_ref().unwrap().duration, 0.48);
    h.get_by_label("Pause").click();
    h.run();
    let midway = h.state().play.walk.as_ref().unwrap().pose;
    choose(&mut h, 1.5);
    h.key_press(Key::ArrowDown);
    h.run();
    let w = h.state().play.walk.as_ref().unwrap();
    assert_eq!(w.pose, midway);
    assert_eq!(w.player.node, NodeId(10));
    assert_eq!(w.motion.as_ref().unwrap().duration, 0.48);
    h.get_by_label("Resume").click();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run_steps(2);
    let w = h.state().play.walk.as_ref().unwrap();
    assert_eq!(w.player.node, NodeId(8));
    assert_eq!(w.motion.as_ref().unwrap().duration, 0.16);
    h.run();
    choose(&mut h, 1.5);
    h.key_press(Key::ArrowUp);
    h.run();
    assert_eq!(h.state().play.walk.as_ref().unwrap().player.node, NodeId(10));
    h.get_by_label("Stop").click();
    h.run();
    assert!(!h.state().play.active());
    assert_eq!(h.state().play.speed, 1.5);
    h.get_by_label("Play").click();
    h.run();
    assert_eq!(h.state().play.speed, 1.5);
    assert_eq!(h.state().play.walk.as_ref().unwrap().player.node, NodeId(8));
    assert!(h.state_mut().session.open_map(bdrpg::project::MapId(2)));
    h.run();
    assert!(!h.state().play.active());
    assert_eq!(h.state().play.speed, 1.5);
    let s = &mut h.state_mut().session;
    assert_eq!(s.map().dungeon().start(), Some(NodeId(8)));
    assert_eq!(s.revision(), 0);
    assert!(!s.can_undo() && !s.can_redo() && !s.unsaved());
    s.save().unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), content);
    let fresh = tempfile::tempdir().unwrap();
    h.state_mut().replace_session(corridor(fresh.path(), Some(NodeId(10))).session);
    h.run();
    assert_eq!(h.state().play.speed, 1.);
    println!("idle, paused mid-step, resume, re-choose, Stop/Play, map switch, save/reload boundary OK");
}

#[test]
fn i105_r1_downhill_step_reverse_flight_pause_and_refusal() {
    use bdrpg::dungeon::{Transition, TransitionId, TransitionKind};
    use bdrpg::spatial::Side;
    let root = tempfile::tempdir().unwrap();
    let high = NodeId(1);
    let edge = NodeId(2);
    let low = NodeId(3);
    let id = TransitionId(1);
    let dungeon = Dungeon::default().edited(&[
        Edit::Paint(high, Cell::new(0, -1, 5)),
        Edit::Paint(edge, Cell::new(0, 0, 4)),
        Edit::Paint(low, Cell::new(0, 2, 0)),
        Edit::AddTransition(Transition { id, from: edge, to: low, kind: TransitionKind::Stair }),
        Edit::SetStairRun(id, true), Edit::SetStart(Some(high)),
    ]).unwrap();
    let s = editor(root.path(), dungeon).session;
    let map = s.compiled();
    let reference = crate::preview::route::run(map, r#"{"seed":1,"steps":[2,3,2,"left"]}"#).unwrap();
    assert_eq!(reference.len(), 37);
    assert_eq!(reference[9].data["collision"], "walk");
    assert_eq!(reference[18].data["collision"], "stair");
    assert_eq!(reference[27].data["verdict"], "missing");
    for speed in [0.5, 1., 1.5] {
        let mut p = playing(&s, Player::launch(map, None).unwrap());
        for (to, at, duration) in [(edge, 0, 0.24 / speed), (low, 9, 0.44 / speed)] {
            p.speed = speed;
            p.command(&s, Control::Back);
            let w = p.walk.as_mut().unwrap();
            assert_eq!(w.player.node, to);
            assert_eq!(w.player.facing, Side::North);
            w.advance(map, 0.);
            assert_eq!(w.pose, reference[at].pose);
            for i in 1..9 {
                let t = duration * i as f64 / 9.;
                if i == 4 {
                    w.set_paused(true);
                    p.speed = if speed == 1.5 {0.5} else {1.5};
                    let paused = w.pose;
                    w.advance(map, 99.);
                    w.set_paused(false);
                    w.advance(map, 100. + duration/3.);
                    assert_eq!(w.pose, paused);
                }
                w.advance(map, if i < 4 { t } else { 100. + t });
                for (a,b) in w.pose.eye.into_iter().zip(reference[at+i].pose.eye) {
                    assert!((a-b).abs() < 1e-10, "at {speed}× {at}+{i}: {a} vs {b}");
                }
            }
            w.advance(map, 100. + duration - 0.00001);
            assert!(w.motion.is_some());
            w.advance(map, 100. + duration + 0.00001);
            assert!(w.motion.is_none());
            assert_eq!(w.pose, reference[at+9].pose);
        }
        p.speed = speed;
        p.command(&s, Control::Forward);
        let w = p.walk.as_ref().unwrap();
        assert_eq!(w.player.node, low);
        assert_eq!(w.blocked.as_deref(), Some("North: no path this way"));
        assert!(w.motion.is_none() && w.bump.is_none());
        p.command(&s, Control::Left);
        let w = p.walk.as_mut().unwrap();
        w.advance(map, 0.);
        w.advance(map, 0.15999);
        assert!(w.motion.is_some());
        w.advance(map, 0.16001);
        assert!(w.motion.is_none());
        assert_eq!(w.pose, reference[36].pose);
        assert_eq!(w.player.facing, Side::West);
        println!("{speed}× matches route at 9 samples x 2: automatic step and descending flight; no reverse route, fixed left turn");
    }
}
