use super::{Control, Playback, Player, Walk};
use crate::inspect::Target;
use crate::Editor;
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::project::Project;
use bdrpg::spatial::Cell;
use bevy_egui::egui::{self, Key};
use editor_model::Session;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use std::path::Path;

fn corridor(root: &Path, start: Option<NodeId>) -> Editor {
    let dungeon = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(8), Cell::new(3, 2, 0)),
            Edit::Paint(NodeId(10), Cell::new(3, 1, 0)),
            Edit::SetStart(start),
        ])
        .unwrap();
    editor(root, dungeon)
}

fn editor(root: &Path, dungeon: Dungeon) -> Editor {
    let mut project = Project::default();
    project.add_map("Abbey".into(), dungeon.clone()).unwrap();
    project.add_map("Annex".into(), dungeon).unwrap();
    project.save(root).unwrap();
    Editor::new(
        Session::open(root, None).unwrap(),
        crate::shortcuts::Keymap::for_capture(),
        None,
        None,
    )
}

fn harness(editor: Editor) -> Harness<'static, Editor> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1366., 768.) / 1.5)
        .with_pixels_per_point(1.5)
        .with_step_dt(1. / 30.)
        .with_max_steps(50)
        .build_ui_state(
            |ui, editor| {
                crate::shortcuts::route(ui.ctx(), editor);
                crate::workspace::show(ui, editor);
            },
            editor,
        );
    h.run();
    h
}

#[test]
fn play_walk_pause_resume_and_stop_leave_the_map_alone() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    let manifest = root.path().join("project.json");
    let before = std::fs::read(&manifest).unwrap();
    h.get_by_label("Play").click();
    h.run();
    assert!(h.query_by_label("Pause").is_some());
    h.key_press(Key::ArrowUp);
    h.run();
    assert!(h.query_by_label("Tile Space #10 · North · r0").is_some());
    h.get_by_label("Pause").click();
    h.run();
    h.key_press(Key::ArrowLeft);
    h.run();
    assert!(h.query_by_label("Tile Space #10 · North · r0").is_some());
    h.get_by_label("Resume").click();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    assert!(h.query_by_label("Tile Space #8 · East · r0").is_some());
    h.key_press(Key::ArrowUp);
    h.run();
    assert!(h.query_by_label("Tile Space #8 · East · r0").is_some());
    h.get_by_label("Stop").click();
    h.run();
    assert!(h.query_by_label("Play").is_some());
    let s = &mut h.state_mut().session;
    assert!(!s.unsaved() && !s.can_undo() && !s.can_redo());
    assert_eq!(s.map().dungeon().start(), Some(NodeId(8)));
    s.save().unwrap();
    assert_eq!(std::fs::read(&manifest).unwrap(), before);
}

#[test]
fn only_the_inspected_tile_can_launch_without_a_start() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), None));
    assert!(h.get_by_label("Play").accesskit_node().is_disabled());
    assert!(h.get_by_label("Play here").accesskit_node().is_disabled());
    h.get_by_label("Outliner").click();
    h.run();
    h.get_by_label("Tile Space #10   (3, 1)").click();
    h.run();
    h.get_by_label("Play here").click();
    h.run();
    assert!(h.query_by_label("Tile Space #10 · North · r0").is_some());
    h.get_by_label("Start not set");
    h.get_by_label("Stop").click();
    h.run();
    let e = h.state();
    assert_eq!(
        e.canvas.inspection.current(&e.session),
        Some(Target::Tile(NodeId(10)))
    );
    assert_eq!(e.session.map().dungeon().start(), None);
    assert!(!e.session.unsaved() && !e.session.can_undo());
    h.get_by_label("Map List").click();
    h.run();
    assert!(h.get_by_label("Play here").accesskit_node().is_disabled());
}

#[test]
fn only_a_different_map_project_or_revision_ends_play() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    let launch = |h: &mut Harness<'_, Editor>| {
        h.get_by_label("Play").click();
        h.run();
        assert!(h.state().play.running(&h.state().session));
    };
    launch(&mut h);
    let s = &mut h.state_mut().session;
    assert!(!s.set_start(NodeId(8)).unwrap());
    assert!(s.set_start(NodeId(300)).is_err());
    h.run();
    assert!(h.state().play.running(&h.state().session));

    assert!(h.state_mut().session.set_start(NodeId(10)).unwrap());
    assert!(!h.state().play.running(&h.state().session));
    h.run();
    assert!(!h.state().play.active());
    launch(&mut h);
    assert!(h.state_mut().session.undo());
    h.run();
    assert!(!h.state().play.active());
    launch(&mut h);
    assert!(h.state_mut().session.redo());
    h.run();
    assert!(!h.state().play.active());

    assert!(h.state_mut().session.undo());
    h.run();
    launch(&mut h);
    assert!(h.state_mut().session.open_map(bdrpg::project::MapId(2)));
    assert!(!h.state().play.running(&h.state().session));
    h.run();
    assert!(!h.state().play.active());
    launch(&mut h);
    let second = tempfile::tempdir().unwrap();
    let mut fresh = corridor(second.path(), Some(NodeId(10))).session;
    assert!(fresh.open_map(h.state().session.map_id()));
    assert_eq!(fresh.revision(), h.state().session.revision());
    h.state_mut().replace_session(fresh);
    assert!(!h.state().play.active());
}

fn playing(session: &Session, player: Player) -> Playback {
    Playback {
        walk: Some(Walk::start(session, player)),
        ..Playback::default()
    }
}

#[test]
fn view_selects_one_preview_speed_without_stealing_movement_keys() {
    use egui::accesskit::{Role, Toggled};
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    h.get_by_label("Play").click();
    h.run();
    for (current, next, key, at) in [
        (1., 0.5, Key::ArrowUp, 10),
        (0.5, 1.5, Key::ArrowDown, 8),
        (1.5, 1., Key::ArrowUp, 10),
    ] {
        h.get_by_label("View").click();
        h.run();
        h.get_by_label_contains(&format!("Preview movement speed · {current}×"))
            .hover();
        h.run();
        for speed in [0.5, 1., 1.5] {
            let label = format!("{speed}×");
            let choice = h.get_by_role_and_label(Role::RadioButton, &label);
            let checked = Toggled::from(speed == current);
            assert_eq!(choice.accesskit_node().toggled(), Some(checked));
        }
        h.get_by_label(&format!("{next}×")).click();
        h.run();
        assert_eq!(h.state().play.speed, next);
        h.key_press(key);
        h.run();
        h.get_by_label(&format!("Tile Space #{at} · North · r0"));
    }
    let s = &h.state().session;
    assert!(!s.unsaved() && !s.can_undo() && !s.can_redo());
}

#[test]
fn preview_speed_scales_steps_and_stairs_but_not_turns_or_motion_in_progress() {
    use super::{LinkId, Pose};
    use bdrpg::dungeon::{Transition, TransitionId, TransitionKind};
    let root = tempfile::tempdir().unwrap();
    let (start, foot, landing) = (NodeId(1), NodeId(2), NodeId(3));
    let stair = TransitionId(7);
    let dungeon = Dungeon::default()
        .edited(&[
            Edit::Paint(start, Cell::new(0, 1, 0)),
            Edit::Paint(foot, Cell::new(0, 0, 0)),
            Edit::Paint(landing, Cell::new(0, -2, 4)),
            Edit::AddTransition(Transition {
                id: stair,
                from: foot,
                to: landing,
                kind: TransitionKind::Stair,
            }),
            Edit::SetStairRun(stair, true),
            Edit::SetStart(Some(start)),
        ])
        .unwrap();
    let s = editor(root.path(), dungeon).session;
    let map = s.compiled();
    for (move_key, speed, step, climb) in [
        (Control::Forward, 0.5, 0.48, 0.88),
        (Control::Forward, 1., 0.24, 0.44),
        (Control::Forward, 1.5, 0.16, 0.44 / 1.5),
        (Control::Run, 0.5, 0.24, 0.44),
        (Control::Run, 1., 0.12, 0.22),
        (Control::Run, 1.5, 0.08, 0.22 / 1.5),
    ] {
        let mut play = playing(&s, Player::launch(map, None).unwrap());
        for (control, to, link, turn, seconds) in [
            (move_key, foot, Some(LinkId::Neighbor(start, foot)), 0, step),
            (move_key, landing, Some(LinkId::Transition(stair)), 0, climb),
            (Control::Right, landing, None, 1, 0.16),
        ] {
            let from = play.walk.as_ref().unwrap().player.node;
            play.speed = speed;
            play.command(&s, control);
            let walk = play.walk.as_mut().unwrap();
            assert_eq!(walk.player.node, to);
            walk.advance(map, 0.);
            walk.advance(map, seconds / 2.);
            assert_eq!(
                walk.pose,
                Pose::between(map, from, to, link, 0, turn, 0.5).unwrap()
            );
            play.speed = 1.;
            walk.advance(map, seconds - 0.001);
            assert!(walk.motion.is_some());
            walk.advance(map, seconds + 0.001);
            assert!(walk.motion.is_none());
        }
    }
}

#[test]
fn plane_camera_cannot_launch_or_follow_at_old_center_headroom() {
    use bdrpg::navigation::LinkId;
    use bdrpg::spatial::Elevation;
    let middle = Cell {
        x: 0,
        z: -1,
        level: Elevation::from_tenths(6).unwrap(),
    };
    let roof = Cell {
        level: Elevation::from_tenths(78).unwrap(),
        ..middle
    };
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(2), middle),
            Edit::Paint(
                NodeId(3),
                Cell {
                    z: -2,
                    level: Elevation::from_tenths(12).unwrap(),
                    ..middle
                },
            ),
            Edit::Paint(NodeId(4), roof),
            Edit::SetStart(Some(NodeId(1))),
            Edit::SetSmoothUphill(NodeId(1), true),
            Edit::SetSmoothUphill(NodeId(2), true),
        ])
        .unwrap();
    let old = map
        .edited(&[
            Edit::SetSmoothUphill(NodeId(1), false),
            Edit::SetSmoothUphill(NodeId(2), false),
        ])
        .unwrap()
        .compile();
    assert!(Player::launch(&old, Some(NodeId(2))).is_ok());
    let mut stepped = Player::launch(&old, None).unwrap();
    assert_eq!(
        stepped.act(&old, Control::Forward, |_| true),
        Ok(Some(LinkId::Neighbor(NodeId(1), NodeId(2))))
    );

    let graded = map.compile();
    assert_eq!(
        Player::launch(&graded, Some(NodeId(2))),
        Err("No room to stand")
    );
    let mut player = Player::launch(&graded, None).unwrap();
    let original = player;
    let refusal = player
        .act(&graded, Control::Forward, |_| {
            panic!("blocked before permission")
        })
        .unwrap_err();
    assert_eq!(refusal.reason, "North: no clearance");
    assert_eq!(player, original);
}

#[test]
fn plane_camera_launches_stops_turns_and_resumes_on_the_shared_profile() {
    let root = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(root.path());
    let session = &mut editor.session;
    for (z, ticks) in [(0, 0), (-1, 6), (-2, 12)] {
        session.elevation = bdrpg::spatial::Elevation::from_tenths(ticks).unwrap();
        session.begin_stroke((0.5, z as f32 + 0.5));
        assert!(session.finish_stroke().unwrap());
    }
    session.set_smooth_uphill(NodeId(1), true).unwrap();
    session.set_smooth_uphill(NodeId(2), true).unwrap();
    session.set_start(NodeId(1)).unwrap();
    let before = session.map().dungeon().clone();
    let revision = session.revision();
    let map = session.compiled();
    let check = |walk: &Walk| {
        let [x, y, z] = walk.pose.eye;
        assert_eq!(x, 1.);
        assert!(
            (y - (1.65 + (0.075 * (1.25 - z)).clamp(0., 0.30))).abs() < 1e-12,
            "eye {:?}",
            walk.pose.eye
        );
    };
    check(&Walk::start(
        session,
        Player::launch(map, Some(NodeId(2))).unwrap(),
    ));
    let mut play = playing(session, Player::launch(map, None).unwrap());
    check(play.walk.as_ref().unwrap());
    play.command(session, Control::Forward);
    let w = play.walk.as_mut().unwrap();
    assert_eq!(w.player.node, NodeId(2));
    w.advance(map, 0.);
    w.advance(map, 0.08);
    check(w);
    let hold = w.pose;
    assert!(hold.eye[2] > -1. && hold.eye[2] < 1.);
    play.pause();
    play.command(session, Control::Forward);
    let w = play.walk.as_mut().unwrap();
    w.advance(map, 4.);
    assert_eq!(w.player.node, NodeId(2));
    assert_eq!(w.pose, hold);
    w.set_paused(false);
    w.advance(map, 6.);
    assert_eq!(w.pose, hold);
    w.advance(map, 6.3);
    check(w);
    assert!(w.motion.is_none());
    let middle = w.pose.eye;
    assert_eq!(middle[2], -1.);
    for (control, facing) in [
        (Control::Left, bdrpg::spatial::Side::West),
        (Control::Right, bdrpg::spatial::Side::North),
    ] {
        play.command(session, control);
        let w = play.walk.as_mut().unwrap();
        assert_eq!(w.player.node, NodeId(2));
        assert_eq!(w.player.facing, facing);
        for time in [0., 0.08, 0.2] {
            w.advance(map, time);
            assert_eq!(w.pose.eye, middle);
        }
        assert!(w.motion.is_none());
    }
    for (control, node, z) in [
        (Control::Forward, NodeId(3), -3.),
        (Control::Back, NodeId(2), -1.),
        (Control::Back, NodeId(1), 1.),
    ] {
        play.command(session, control);
        let w = play.walk.as_mut().unwrap();
        assert_eq!(w.player.node, node);
        for time in [0., 0.12, 0.24, 0.4] {
            w.advance(map, time);
            check(w);
        }
        assert_eq!(w.pose.eye[2], z);
        assert!(w.motion.is_none());
    }
    assert_eq!(session.map().dungeon(), &before);
    assert_eq!(session.revision(), revision);
}

#[test]
fn pause_freezes_the_in_flight_camera_without_queueing_a_step() {
    let root = tempfile::tempdir().unwrap();
    let s = corridor(root.path(), Some(NodeId(8))).session;
    let map = s.compiled();
    let mut play = playing(&s, Player::launch(map, None).unwrap());
    play.command(&s, Control::Forward);
    let walk = play.walk.as_mut().unwrap();
    walk.advance(map, 0.);
    walk.advance(map, 0.12);
    let half = walk.pose;
    assert_eq!(walk.player.node, NodeId(10));
    assert!(walk.motion.is_some());
    play.pause();
    play.command(&s, Control::Back);
    let walk = play.walk.as_mut().unwrap();
    walk.advance(map, 2.);
    assert_eq!(walk.pose, half);
    walk.set_paused(false);
    walk.advance(map, 5.);
    assert_eq!(walk.pose, half);
    walk.advance(map, 6.);
    assert_ne!(walk.pose, half);
    assert_eq!(walk.player.node, NodeId(10));
    assert!(walk.motion.is_none());
}

#[test]
fn collapsing_the_dock_pauses_instead_of_moving_offscreen() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    h.get_by_label("Play").click();
    h.run();
    h.state_mut().right_open = false;
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    h.state_mut().right_open = true;
    h.run();
    assert!(h.query_by_label("Resume").is_some());
    assert!(h.query_by_label("Tile Space #8 · North · r0").is_some());
}

#[test]
fn play_here_uses_the_clear_upper_tile_when_start_is_blocked() {
    let root = tempfile::tempdir().unwrap();
    let mut e = corridor(root.path(), Some(NodeId(8)));
    e.session.elevation = bdrpg::spatial::Elevation::from_level(4);
    e.session.begin_stroke((3.5, 2.5));
    assert!(e.session.finish_stroke().unwrap());
    let map = e.session.map().dungeon();
    let upper = map.at(Cell::new(3, 2, 4)).unwrap();
    assert!(e.session.playable().is_err());
    e.inventory = Some(Default::default());
    e.canvas
        .inspection
        .select(e.session.map_id(), Target::Tile(upper));
    let mut h = harness(e);
    assert!(h.get_by_label("Play").accesskit_node().is_disabled());
    h.get_by_label("Play here").click();
    h.run();
    h.get_by_label(&format!("Start blocked by Tile Space #{}", upper.0));
    let e = h.state();
    assert_eq!(e.play.walk.as_ref().unwrap().player.node, upper);
    assert_eq!(e.session.map().dungeon().start(), Some(NodeId(8)));
    assert!(e.session.can_undo() && e.session.unsaved());
    assert_eq!(e.session.revision(), 1);
}

fn run_hall(root: &Path) -> Editor {
    let dungeon = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), Cell::new(0, 3, 0)),
            Edit::Paint(NodeId(2), Cell::new(0, 2, 0)),
            Edit::Paint(NodeId(3), Cell::new(0, 1, 0)),
            Edit::Paint(NodeId(4), Cell::new(0, 0, 0)),
            Edit::SetExteriorWalls(true),
            Edit::SetStart(Some(NodeId(1))),
        ])
        .unwrap();
    editor(root, dungeon)
}

#[test]
fn remapped_movement_uses_only_fresh_keys_during_play() {
    let root = tempfile::tempdir().unwrap();
    let mut e = corridor(root.path(), Some(NodeId(8)));
    let config = tempfile::tempdir().unwrap();
    let path = config.path().join("bindings.conf");
    std::fs::write(&path, "Preview forward=Shift+J\n").unwrap();
    e.keymap = crate::shortcuts::Keymap::from_path(Ok(path), e.session.directory());
    let mut h = harness(e);
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    let actor = |h: &Harness<'_, Editor>| h.state().play.walk.as_ref().unwrap().player.node;
    assert_eq!(actor(&h), NodeId(8));
    h.key_press_modifiers(egui::Modifiers::SHIFT, Key::J);
    h.run();
    assert_eq!(actor(&h), NodeId(10));
    for (pressed, repeat) in [(true, false), (true, true), (false, false)] {
        h.event(egui::Event::Key {
            key: Key::ArrowRight,
            physical_key: Some(Key::ArrowRight),
            pressed,
            repeat,
            modifiers: egui::Modifiers::NONE,
        });
        h.run();
        assert_eq!(
            h.state().play.walk.as_ref().unwrap().player.facing,
            bdrpg::spatial::Side::East
        );
    }
}

#[test]
fn live_dock_does_not_shrink_each_time_the_camera_moves() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    h.get_by_label("Play").click();
    h.run();
    let dock = |h: &Harness<'_, Editor>| {
        egui::containers::panel::PanelState::load(&h.ctx, "preview_playing".into())
            .unwrap()
            .outer_rect
    };
    let first = dock(&h);
    assert!(first.height() > 190., "{first:?}");
    for _ in 0..4 {
        h.key_press(Key::ArrowRight);
        h.run();
        assert_eq!(dock(&h), first);
    }
}

#[test]
fn a_long_wall_id_and_the_controls_are_readable_on_hover() {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind};
    use bdrpg::spatial::Side;
    let root = tempfile::tempdir().unwrap();
    let wall = |id| Boundary {
        id: BoundaryId(id),
        kind: BoundaryKind::Wall,
    };
    let dungeon = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
            Edit::SetBoundary(NodeId(1), Side::North, wall(12345)),
            Edit::SetBoundary(NodeId(1), Side::South, wall(u64::MAX)),
            Edit::SetStart(Some(NodeId(1))),
        ])
        .unwrap();
    let mut h = harness(editor(root.path(), dungeon));
    let visible = |h: &Harness<'_, Editor>, label: &str| {
        h.output().shapes.iter().any(|s| {
            matches!(
                &s.shape,
                egui::Shape::Text(t) if t.galley.text() == label
                    && !t.galley.elided && s.clip_rect.contains_rect(t.visual_bounding_rect())
            )
        })
    };
    h.get_by_label("Play").click();
    h.run();
    assert!(visible(&h, "Hold Shift+Up to run"));
    h.key_press(Key::ArrowUp);
    h.run();
    let short = "North: blocked by Wall #12345";
    assert!(visible(&h, short));
    let height = h.get_by_label(short).rect().height();
    h.key_press(Key::ArrowDown);
    h.run();
    let long = "South: blocked by Wall #18446744073709551615";
    assert_eq!(h.get_by_label(long).rect().height(), height);
    assert!(!visible(&h, long));
    h.get_by_label(long).hover();
    h.run_steps(20);
    assert!(visible(&h, long));
    assert!(visible(&h, "Up/Down move · Left/Right turn"));
}

#[test]
fn wall_contact_nudges_only_the_camera_then_returns_exactly() {
    let root = tempfile::tempdir().unwrap();
    let mut s = corridor(root.path(), Some(NodeId(8))).session;
    s.set_exterior_walls(true).unwrap();
    let map = s.compiled();
    for (at, control, speed, sign, reason) in [
        (10, Control::Forward, 0.5, -1., "North: exterior wall"),
        (8, Control::Back, 1.5, 1., "South: exterior wall"),
    ] {
        let player = Player::launch(map, Some(NodeId(at))).unwrap();
        let mut play = playing(&s, player);
        play.speed = speed;
        play.command(&s, control);
        let walk = play.walk.as_mut().unwrap();
        let anchor = walk.pose;
        assert_eq!(walk.camera(map, 0.), anchor);
        let peak = walk.camera(map, 0.06);
        assert_eq!(
            (peak.yaw, peak.eye[0], peak.eye[1]),
            (anchor.yaw, anchor.eye[0], anchor.eye[1])
        );
        assert!((peak.eye[2] - anchor.eye[2] - sign * 0.06).abs() < 1e-9);
        assert_eq!(walk.pose, anchor);
        let returning = walk.camera(map, 0.12);
        assert!((returning.eye[2] - anchor.eye[2] - sign * 0.03).abs() < 1e-9);
        assert_eq!(walk.camera(map, 0.18), anchor);
        assert!(walk.bump.is_none());
        assert_eq!(walk.blocked.as_deref(), Some(reason));
        assert_eq!(walk.player, player);
    }
}

#[test]
fn wall_feedback_waits_for_arrival_and_cancels_on_pause_or_a_new_step() {
    let root = tempfile::tempdir().unwrap();
    let mut s = corridor(root.path(), Some(NodeId(8))).session;
    s.set_exterior_walls(true).unwrap();
    let map = s.compiled();
    let mut play = playing(&s, Player::launch(map, None).unwrap());
    play.command(&s, Control::Forward);
    play.walk.as_mut().unwrap().advance(map, 0.);
    play.command(&s, Control::Forward);
    let walk = play.walk.as_mut().unwrap();
    walk.advance(map, 0.12);
    assert_eq!(walk.camera(map, 0.12), walk.pose);
    walk.advance(map, 0.24);
    let landed = walk.pose;
    assert_eq!(walk.camera(map, 0.24), landed);
    assert!(walk.camera(map, 0.30).eye[2] < landed.eye[2]);
    play.pause();
    play.command(&s, Control::Back);
    let walk = play.walk.as_mut().unwrap();
    assert_eq!(walk.blocked.as_deref(), Some("North: exterior wall"));
    assert_eq!(walk.camera(map, 0.31), landed);
    walk.set_paused(false);
    assert_eq!(walk.camera(map, 0.32), landed);
    play.command(&s, Control::Forward);
    assert!(play.walk.as_ref().unwrap().bump.is_some());
    play.command(&s, Control::Back);
    let walk = play.walk.as_mut().unwrap();
    assert_eq!(walk.player.node, NodeId(8));
    assert!(walk.bump.is_none() && walk.blocked.is_none());
}

mod native;
