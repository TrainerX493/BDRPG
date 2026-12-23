//! Limits on looking up and down, and when the view faces forward again (#133).
use super::super::super::look_preferences::{LookMode, LookSettings, Return};
use super::super::{editor, Side, Target};
use super::*;
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::spatial::Cell;
use egui::{vec2, Event::PointerMoved};

/// Tile Space #1 with a neighbor on each of these sides, walls around them, playing and facing
/// North. The neighbors are #2 to the North, then #3, #4 and #5 clockwise.
fn crossing(sides: &[Side], settings: LookSettings) -> (tempfile::TempDir, Preview) {
    let root = tempfile::tempdir().unwrap();
    let mut edits = vec![Edit::Paint(NodeId(1), Cell::new(1, 1, 0))];
    for (id, side, x, z) in [
        (2, Side::North, 1, 0),
        (3, Side::East, 2, 1),
        (4, Side::South, 1, 2),
        (5, Side::West, 0, 1),
    ] {
        if sides.contains(&side) {
            edits.push(Edit::Paint(NodeId(id), Cell::new(x, z, 0)));
        }
    }
    edits.extend([
        Edit::SetExteriorWalls(true),
        Edit::SetStart(Some(NodeId(1))),
    ]);
    let e = editor(root.path(), Dungeon::default().edited(&edits).unwrap());
    (root, with(e, settings))
}

fn with(mut e: Editor, settings: LookSettings) -> Preview {
    e.play = playing(
        &e.session,
        Player::launch(e.session.compiled(), None).unwrap(),
    );
    e.play.look_preferences.settings = settings;
    let mut p = Preview::new(e);
    p.tick = 0.02;
    p.step([]);
    p
}

fn returning(returns: Return) -> LookSettings {
    LookSettings {
        mode: LookMode::Full,
        returns,
        ..LookSettings::default()
    }
}

impl Preview {
    /// Drag by fractions of the picture and let go.
    fn drag(&mut self, x: f32, y: f32) {
        let at = self.image().center();
        let to = at + self.image().size() * vec2(x, y);
        self.pointer([PointerMoved(at), primary(at, true)]);
        self.pointer([PointerMoved(to)]);
        self.pointer([primary(to, false)]);
    }

    /// Degrees from the heading, right and up.
    fn look(&self) -> (f64, f64) {
        let yaw = (self.rendered().yaw - self.unturned().yaw).to_degrees();
        (yaw.round(), self.pitch().round())
    }

    fn tap_key(&mut self, code: KeyCode, key: Key) {
        self.step([self.key(code, key.clone(), Pressed)]);
        self.step([self.key(code, key, Released)]);
    }

    fn forward(&mut self) {
        self.tap_key(KeyCode::ArrowUp, Key::ArrowUp);
    }

    fn face_forward(&mut self) {
        self.tap_key(KeyCode::KeyV, Key::Character("v".into()));
    }

    /// The drawn yaw and pitch in degrees.
    fn view(&self) -> [f64; 2] {
        [self.rendered().yaw.to_degrees(), self.pitch()]
    }

    /// Update until the step, turn and nudge are over. Returns every view drawn.
    fn settle(&mut self) -> Vec<[f64; 2]> {
        let mut views = vec![self.view()];
        for _ in 0..60 {
            self.step([]);
            views.push(self.view());
        }
        assert!(self.walk().motion.is_none() && self.walk().bump.is_none());
        views
    }

    fn set(&mut self, settings: LookSettings) {
        let mut e = self.app.world_mut().resource_mut::<Editor>();
        e.play.set_look(settings);
    }
}

/// Straight from the first view to this level heading: no jump, and no doubling back.
fn assert_eases(views: &[[f64; 2]], heading: f64) {
    for pair in views.windows(2) {
        for (axis, end) in [(0, heading), (1, 0.)] {
            let (from, a, b) = (views[0][axis], pair[0][axis], pair[1][axis]);
            let way = (b - from).abs() + (end - b).abs() - (end - from).abs();
            assert!(way.abs() < 1e-3, "axis {axis}: {pair:?}");
            assert!(
                (b - a).abs() < 25. && (b - end).abs() <= (a - end).abs() + 1e-9,
                "axis {axis}: {pair:?}"
            );
        }
    }
    let last = views[views.len() - 1];
    assert!(
        (last[0] - heading).abs() < 1e-9 && last[1] == 0.,
        "{last:?}"
    );
}

const ALL: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];

#[test]
fn walking_turns_to_the_side_in_view_and_the_view_faces_forward_again() {
    for (x, side, node, heading) in [
        (0., Side::North, 2, 0.),
        (0.12, Side::North, 2, 0.),
        (0.13, Side::East, 3, 90.),
        (0.25, Side::East, 3, 90.),
        (0.45, Side::South, 4, 180.),
        (-0.45, Side::South, 4, -180.),
        (-0.3, Side::West, 5, -90.),
    ] {
        let (_root, mut p) = crossing(&ALL, returning(Return::Move));
        p.drag(x, -0.25);
        let from = p.view();
        assert!((from[0] - f64::from(x) * 360.).abs() < 1e-3);
        assert_eq!(p.look().1, 33.);
        assert_eq!(
            p.walk().player.facing,
            Side::North,
            "looking alone turns nothing"
        );
        p.forward();
        assert_eq!((p.node(), p.walk().player.facing), (node, side), "{x}");
        assert!(p.walk().blocked.is_none());
        let mut views = vec![from];
        views.extend(p.settle());
        assert_eases(&views, heading);
        assert_eq!(p.look(), (0., 0.));
        assert_eq!(p.rendered(), p.unturned());
    }
}

#[test]
fn running_toward_the_view_works_in_limited_too_and_its_cone_reaches_a_side() {
    let settings = LookSettings {
        returns: Return::Move,
        ..LookSettings::default()
    };
    let (_root, mut p) = crossing(&ALL, settings);
    p.drag(-2., 0.);
    assert_eq!(p.look().0, -60.);
    p.step([p.shift(Pressed)]);
    p.step([p.up(Pressed)]);
    p.step([p.up(Released)]);
    p.step([p.shift(Released)]);
    assert_eq!((p.node(), p.walk().player.facing), (5, Side::West));
}

#[test]
fn a_wall_in_view_gets_the_turn_then_the_nudge_until_the_key_is_let_go() {
    for (x, side, sign) in [(0.25, Side::East, 1.), (-0.25, Side::West, -1.)] {
        let (_root, mut p) = crossing(&[Side::North], returning(Return::Move));
        p.drag(x, 0.25);
        let mut views = vec![p.view()];
        p.step([p.up(Pressed)]);
        assert_eq!((p.node(), p.walk().player.facing), (1, side));
        let reason = format!("{side:?}: exterior wall");
        assert_eq!(p.walk().blocked.as_deref(), Some(reason.as_str()));
        let eye = p.unturned().eye;
        let mut nudges = 0;
        let mut leaning = false;
        for _ in 0..60 {
            p.step([p.repeat(KeyCode::ArrowUp, Key::ArrowUp)]);
            let lean = (p.rendered().eye[0] - eye[0]) * sign;
            assert!(lean >= 0. && (p.rendered().eye[2] - eye[2]).abs() < 1e-9);
            if p.walk().motion.is_some() {
                assert_eq!(lean, 0., "turn first");
            }
            views.push(p.view());
            nudges += usize::from(lean > 0. && !leaning);
            leaning = lean > 0.;
        }
        assert!(nudges >= 3, "{nudges}");
        assert_eases(&views, 90. * sign);
        assert_eq!(p.look(), (0., 0.));
        p.step([p.up(Released)]);
        p.settle();
        assert_eq!((p.node(), p.walk().player.facing), (1, side));
        // The open way ahead was never taken instead. Turning back to it still works.
        p.drag(-x, 0.);
        p.forward();
        assert_eq!((p.node(), p.walk().player.facing), (2, Side::North));
    }
}

#[test]
fn back_and_turns_follow_the_heading_and_also_bring_the_view_back() {
    for (code, key, node, facing) in [
        (KeyCode::ArrowDown, Key::ArrowDown, 4, Side::North),
        (KeyCode::ArrowLeft, Key::ArrowLeft, 1, Side::West),
        (KeyCode::ArrowRight, Key::ArrowRight, 1, Side::East),
    ] {
        let (_root, mut p) = crossing(&ALL, returning(Return::Move));
        p.drag(0.25, 0.25);
        p.tap_key(code, key);
        assert_eq!((p.node(), p.walk().player.facing), (node, facing));
        p.settle();
        assert_eq!(p.look(), (0., 0.));
    }
    // Backing into a wall brings it back as well.
    let (_root, mut p) = crossing(&[Side::North], returning(Return::Move));
    p.drag(0.25, 0.25);
    p.tap_key(KeyCode::ArrowDown, Key::ArrowDown);
    assert_eq!((p.node(), p.walk().player.facing), (1, Side::North));
    p.settle();
    assert_eq!(p.look(), (0., 0.));
}

#[test]
fn with_a_key_the_view_stays_turned_until_v_and_steps_keep_the_heading() {
    let (_root, mut p) = crossing(&ALL, returning(Return::Key));
    p.drag(0.25, -0.25);
    assert_eq!(p.look(), (90., 33.));
    let hint = |p: &Preview, text: &str| {
        p.shapes
            .iter()
            .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text().starts_with(text)))
    };
    assert!(hint(&p, "V faces forward"));
    p.forward();
    p.settle();
    assert_eq!((p.node(), p.walk().player.facing), (2, Side::North));
    assert_eq!(p.look(), (90., 33.));
    p.tap_key(KeyCode::ArrowLeft, Key::ArrowLeft);
    p.settle();
    assert_eq!(p.walk().player.facing, Side::West);
    assert_eq!(p.look(), (90., 33.));
    // The next drag goes on from there.
    p.drag(0.05, 0.125);
    assert_eq!(p.look(), (108., 16.));
    p.face_forward();
    assert_eq!(p.look(), (0., 0.));
    assert!(!hint(&p, "V faces"));
    assert_eq!((p.node(), p.walk().player.facing), (2, Side::West));
    p.face_forward();
    assert_eq!((p.node(), p.walk().player.facing), (2, Side::West));
}

#[test]
fn a_view_that_stays_survives_pause_focus_loss_the_window_edge_and_reload() {
    for returns in [Return::Key, Return::Move] {
        let (_root, mut p) = crossing(&ALL, returning(returns));
        p.drag(0.25, 0.25);
        let turned = p.rendered();
        let look = p.look();
        assert_eq!(look, (90., -23.));
        for paused in [true, false] {
            p.tap_key(KeyCode::Space, Key::Space);
            assert_eq!((p.walk().paused, p.rendered()), (paused, turned));
        }
        // A press the window loses: the view stays where the drag had it.
        let at = p.image().center();
        p.pointer([PointerMoved(at), primary(at, true)]);
        p.pointer([PointerMoved(at + p.image().size() * vec2(0.125, 0.))]);
        assert_eq!(p.look(), (135., -23.));
        p.step([p.focus(false)]);
        p.step([p.focus(true)]);
        p.pointer([PointerMoved(at)]);
        assert_eq!(p.look(), (135., -23.));
        p.pointer([primary(at, false)]);
        p.app
            .world_mut()
            .resource_mut::<Editor>()
            .play
            .release_look();
        p.step([]);
        assert_eq!(p.look(), (135., -23.));
        edit_start(&mut p, 2);
        p.step([]);
        p.tap_key(KeyCode::Slash, Key::Character("/".into()));
        assert_eq!(p.walk().revision, 1);
        p.step([]);
        assert_eq!(p.look(), (135., -23.));
        // A new choice starts again from straight ahead. A new limit moves the view.
        p.set(LookSettings {
            down: 90,
            ..returning(returns)
        });
        p.step([]);
        assert_eq!(p.look(), (135., -45.));
        p.set(returning(Return::Release));
        p.step([]);
        assert_eq!(p.look(), (0., 0.));
    }
}

#[test]
fn teleporting_faces_forward() {
    let (_root, mut p) = crossing(&ALL, returning(Return::Key));
    p.drag(0.25, 0.25);
    p.tap_key(KeyCode::Space, Key::Space);
    let mut e = p.app.world_mut().resource_mut::<Editor>();
    let e = &mut *e;
    let selection = Some(Target::Tile(NodeId(3)));
    let command = super::super::super::Command::Teleport;
    assert!(e.play.run(&e.session, selection, command).is_none());
    p.step([]);
    assert_eq!(p.node(), 3);
    assert_eq!(p.look(), (0., 0.));
}

#[test]
fn the_last_movement_counts_when_the_release_comes_with_it() {
    let (_root, mut p) = crossing(&ALL, returning(Return::Key));
    let at = p.image().center();
    let to = |p: &Preview, x: f32| at + p.image().size() * vec2(x, 0.);
    // A press, then the whole drag and its release in one update.
    let end = to(&p, 0.25);
    p.pointer([PointerMoved(at), primary(at, true)]);
    p.pointer([PointerMoved(end), primary(end, false)]);
    assert_eq!(p.look(), (90., 0.));
    p.face_forward();
    let (half, end) = (to(&p, 0.125), to(&p, 0.25));
    p.pointer([PointerMoved(at), primary(at, true)]);
    p.pointer([PointerMoved(half)]);
    p.pointer([PointerMoved(end), primary(end, false)]);
    assert_eq!(p.look(), (90., 0.));
    p.face_forward();
    // A click, even a slightly unsteady one, turns nothing.
    let near = at + vec2(3., 0.);
    p.pointer([PointerMoved(at), primary(at, true)]);
    p.pointer([PointerMoved(near), primary(near, false)]);
    assert_eq!(p.look(), (0., 0.));
}

#[test]
fn the_menu_sets_limits_with_the_picture_in_view_and_keeps_them_when_the_drag_ends() {
    let (root, mut p) = crossing(&ALL, returning(Return::Key));
    let config = tempfile::tempdir().unwrap();
    let file = config.path().join("bdrpg/preview-look.conf");
    {
        let mut e = p.app.world_mut().resource_mut::<Editor>();
        let project = root.path().canonicalize().unwrap();
        e.play.look_preferences =
            super::super::super::LookPreferences::from_path(file.clone(), &project).unwrap();
        e.play.set_look(returning(Return::Key));
    }
    p.step([]);
    let read = || std::fs::read_to_string(&file).unwrap();
    assert_eq!(read(), "full\nreturn key\n");
    p.drag(0., -0.5);
    assert_eq!(p.look(), (0., 65.));
    p.click("View");
    let title = p.position("Preview free-look · Full 360°");
    p.pointer([PointerMoved(title)]);
    p.step([]);
    p.pointer([PointerMoved(p.position("Full 360°"))]);
    p.step([]);
    let field = p.position("65");
    p.pointer([PointerMoved(field), primary(field, true)]);
    for by in [4., 8., 12.] {
        p.pointer([PointerMoved(field + vec2(by, 0.))]);
    }
    let live = p.look().1;
    assert!(live > 65., "{live}");
    assert_eq!(read(), "full\nreturn key\n", "not while dragging");
    p.pointer([primary(field + vec2(12., 0.), false)]);
    p.step([]);
    assert_eq!(read(), format!("full\nup {live}\nreturn key\n"));
    // Still open: type the other limit. Its keys run nothing else.
    p.click("45");
    for key in ["1", "0"] {
        p.pointer([egui::Event::Text(key.into())]);
    }
    p.tap_key(KeyCode::Enter, Key::Enter);
    p.step([]);
    assert_eq!(read(), format!("full\nup {live}\ndown 10\nreturn key\n"));
    p.click("When you walk or turn");
    p.step([]);
    assert_eq!(read(), format!("full\nup {live}\ndown 10\nreturn move\n"));
    assert_eq!(p.look(), (0., 0.));
    assert_eq!(p.node(), 1);
}

#[test]
fn a_step_toward_the_view_climbs_stairs_and_smooth_rises() {
    use bdrpg::dungeon::{Transition, TransitionId, TransitionKind};
    for stairs in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let start = NodeId(1);
        let mut edits = vec![Edit::Paint(start, Cell::new(0, 0, 0))];
        if stairs {
            let flight = TransitionId(7);
            edits.extend([
                Edit::Paint(NodeId(2), Cell::new(2, 0, 4)),
                Edit::AddTransition(Transition {
                    id: flight,
                    from: start,
                    to: NodeId(2),
                    kind: TransitionKind::Stair,
                }),
                Edit::SetStairRun(flight, true),
            ]);
        } else {
            edits.push(Edit::Paint(NodeId(2), Cell::new(1, 0, 1)));
        }
        edits.push(Edit::SetStart(Some(start)));
        let mut e = editor(root.path(), Dungeon::default().edited(&edits).unwrap());
        if !stairs {
            e.session.set_smooth_uphill(start, true).unwrap();
        }
        let mut p = with(e, returning(Return::Move));
        let low = p.rendered().eye;
        p.drag(0.25, -0.25);
        p.forward();
        assert_eq!((p.node(), p.walk().player.facing), (2, Side::East));
        p.settle();
        let high = p.rendered().eye;
        assert!(high[0] > low[0] && high[1] > low[1] && high[2] == low[2]);
        assert_eq!(p.look(), (0., 0.));
    }
}
