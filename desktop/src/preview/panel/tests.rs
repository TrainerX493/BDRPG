use super::{Control, Playback, Player, Walk, RECOVERY};
use crate::inspect::Target;
use crate::Editor;
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Side};
use bevy_egui::egui::{self, Key};
use editor_model::Session;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use std::path::Path;

fn corridor_map(start: Option<NodeId>) -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(8), Cell::new(3, 2, 0)),
            Edit::Paint(NodeId(10), Cell::new(3, 1, 0)),
            Edit::SetStart(start),
        ])
        .unwrap()
}

fn corridor(root: &Path, start: Option<NodeId>) -> Editor {
    editor(root, corridor_map(start))
}

fn enclosed_corridor(root: &Path, start: Option<NodeId>) -> Editor {
    editor(
        root,
        crate::preview::scene::enclosed_fixture(corridor_map(start)),
    )
}

/// Resolve the actual persistent Wall on the tested face, including walls
/// placed by Auto Wall. A missing wall is not a wall refusal.
fn wall_reason(session: &Session, node: NodeId, side: Side) -> String {
    let map = session.map().dungeon();
    let boundary = map.boundaries()[&map.floors()[&node].edge(side)];
    assert_eq!(boundary.kind, bdrpg::dungeon::BoundaryKind::Wall);
    format!("{side:?}: blocked by Wall #{}", boundary.id.0)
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
    harness_at(editor, 1.5)
}

fn harness_at(editor: Editor, scale: f32) -> Harness<'static, Editor> {
    let physical = if scale == 1. {
        egui::vec2(1280., 720.)
    } else {
        egui::vec2(1366., 768.)
    };
    let mut h = Harness::builder()
        .with_size(physical / scale)
        .with_pixels_per_point(scale)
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
fn teleport_needs_a_clear_inspected_tile_and_never_moves_start() {
    let root = tempfile::tempdir().unwrap();
    let dungeon = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(8), Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(10), Cell::new(3, 1, 0)),
            Edit::Paint(NodeId(11), Cell::new(3, 1, 4)),
            Edit::Paint(NodeId(12), Cell::new(4, 1, 4)),
            // Keep the stacked lower floor beyond this upper route's
            // ordinary limit, so this case still isolates a clear next move.
            Edit::Paint(NodeId(13), Cell::new(4, 1, -4)),
            Edit::SetStart(Some(NodeId(8))),
        ])
        .unwrap();
    let mut e = editor(
        root.path(),
        crate::preview::scene::enclosed_fixture(dungeon),
    );
    e.play.speed = 0.5;
    e.session.set_exterior_walls(true).unwrap();
    let blocked_east = wall_reason(&e.session, NodeId(8), Side::East);
    e.session.set_start(NodeId(11)).unwrap();
    assert!(e.session.undo());
    e.session.save().unwrap();
    let manifest = root.path().join("project.json");
    let before = std::fs::read(&manifest).unwrap();
    let mut h = harness(e);
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    h.get_by_label(&blocked_east);
    assert!(h.query_by_label("Teleport").is_none());
    h.get_by_label("Pause").click();
    h.run();
    assert!(h.get_by_label("Teleport").accesskit_node().is_disabled());
    h.get_by_label("Outliner").click();
    h.run();
    h.get_by_label("Tile Space #10   (3, 1)").click();
    h.run();
    h.get_by_label("#10: No room to stand");
    assert!(h.get_by_label("Teleport").accesskit_node().is_disabled());
    h.get_by_label("Teleport").click();
    h.run();
    let find = egui::accesskit::Role::TextInput;
    h.get_by_role(find).click();
    h.run();
    h.get_by_role(find).type_text("11");
    h.run();
    h.get_by_label("#10: No room to stand");
    h.get_by_label("Tile Space #11   (3, 1)").click();
    h.run();
    h.get_by_label("Map List").click();
    h.run();
    assert!(h.get_by_label("Teleport").accesskit_node().is_disabled());
    h.get_by_label("Outliner").click();
    h.run();
    h.get_by_label("Tile Space #8 · East · r1");
    h.get_by_label("Target #11 · Paused");
    h.get_by_label("Teleport").click();
    h.run();
    h.get_by_label("Tile Space #11 · East · r1");
    h.get_by_label("Resume").click();
    h.run();
    assert!(h.query_by_label(&blocked_east).is_none());
    h.key_press(Key::ArrowUp);
    h.run();
    h.get_by_label("Tile Space #12 · East · r1");
    h.get_by_label("Stop").click();
    h.run();
    h.get_by_label("Play").click();
    h.run();
    h.get_by_label("Tile Space #8 · North · r1");
    let e = h.state_mut();
    assert_eq!(e.play.speed, 0.5);
    let s = &mut e.session;
    assert_eq!(
        e.canvas.inspection.current(s),
        Some(Target::Tile(NodeId(11)))
    );
    assert_eq!(s.map().dungeon().start(), Some(NodeId(8)));
    assert!(!s.unsaved() && s.can_undo() && s.can_redo());
    s.save().unwrap();
    assert_eq!(std::fs::read(manifest).unwrap(), before);
    assert!(s.redo());
    assert_eq!(s.map().dungeon().start(), Some(NodeId(11)));
}

#[test]
fn only_a_different_map_or_project_ends_play() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    let launch = |h: &mut Harness<'_, Editor>| {
        h.get_by_label("Play").click();
        h.run();
        assert!(h.state().play.running(&h.state().session));
    };
    let walking = |h: &Harness<'_, Editor>, reload: bool| {
        assert!(h.state().play.running(&h.state().session));
        assert!(h.query_by_label("Tile Space #8 · North · r0").is_some());
        assert_eq!(h.query_by_label("Reload").is_some(), reload);
        assert_eq!(
            h.query_by_label("Map edited · showing r0").is_some(),
            reload
        );
    };
    launch(&mut h);
    let s = &mut h.state_mut().session;
    assert!(!s.set_start(NodeId(8)).unwrap());
    assert!(s.set_start(NodeId(300)).is_err());
    h.run();
    walking(&h, false);

    // An edit, its undo and its redo each keep the walk on its own revision.
    assert!(h.state_mut().session.set_start(NodeId(10)).unwrap());
    h.run();
    walking(&h, true);
    assert!(h.state_mut().session.undo());
    h.run();
    walking(&h, false);
    assert!(h.state_mut().session.redo());
    h.run();
    walking(&h, true);

    assert!(h.state_mut().session.undo());
    h.run();
    assert!(h.state_mut().session.open_map(bdrpg::project::MapId(2)));
    assert!(!h.state().play.running(&h.state().session));
    h.run();
    assert!(!h.state().play.active());
    launch(&mut h);
    let second = tempfile::tempdir().unwrap();
    let mut fresh = corridor(second.path(), Some(NodeId(10))).session;
    assert!(fresh.open_map(h.state().session.map_id()));
    assert_eq!(fresh.revision(), h.state().session.revision());
    h.state_mut().play.camera_height = super::CameraHeight::Custom(1.);
    h.state_mut().replace_session(fresh);
    assert!(!h.state().play.active());
    let height = h.state().play.camera_height;
    assert_eq!(
        height,
        super::CameraHeight::High,
        "back to the default view"
    );
}

#[test]
fn the_click_that_closes_the_camera_menu_still_switches_tabs() {
    let root = tempfile::tempdir().unwrap();
    let mut e = corridor(root.path(), Some(NodeId(8)));
    let [first, second] = [1, 2].map(bdrpg::project::MapId);
    e.open_from_list(second);
    e.open_from_list(first);
    let mut h = harness_at(e, 1.); // Wide enough that the menu leaves the tab in view.
    h.get_by_label("Play").click();
    h.run();
    h.get_by_label("Preview").click();
    h.run();
    h.get_by_label("Camera height above the floor");
    h.get_by_label("2 · Annex").click();
    h.run();
    assert!(h.query_by_label("Camera height above the floor").is_none());
    assert_eq!(h.state().session.map_id(), second);
}

#[test]
fn camera_menu_hints_leave_its_numbers_in_view_at_a_large_ui_scale() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness_at(corridor(root.path(), Some(NodeId(8))), 1.5);
    h.get_by_label("Play").click();
    h.run();
    h.get_by_label("Preview").click();
    h.run();
    let title = "Camera height above the floor";
    let (low, high) = ("Low · 0.30 (0.75 m)", "High · 0.50 (1.25 m)");
    for (hovered, hint) in [
        (title, "On the same scale as wall marks"),
        (low, "Show more floor directly ahead."),
        (high, "Level with the 1.00 mark"),
    ] {
        h.get_by_label(hovered).hover();
        h.run_steps(20);
        let hint = h.get_by_label_contains(hint).rect();
        for other in [title, low, high, "1.25 m"] {
            assert!(!hint.intersects(h.get_by_label(other).rect()), "{hovered}");
        }
    }
}

fn stroke(session: &mut Session, tool: editor_model::Tool, cell: (i64, i64)) {
    session.tool = tool;
    session.begin_stroke((cell.0 as f32 + 0.5, cell.1 as f32 + 0.5));
    assert!(session.finish_stroke().unwrap());
}

#[test]
fn reload_carries_the_walk_to_the_edited_map_without_touching_the_project() {
    use editor_model::Tool;
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    h.get_by_label("Tile Space #10 · North · r0");

    // Painting a floor ahead doesn't move or restart the walk.
    let s = &mut h.state_mut().session;
    let map = s.map_id();
    stroke(s, Tool::Floor, (3, 0));
    let edited = s.revision();
    let ahead = s.map().dungeon().at(Cell::new(3, 0, 0)).unwrap();
    h.state_mut()
        .canvas
        .inspection
        .select(map, Target::Tile(NodeId(8)));
    h.run();
    h.get_by_label("Tile Space #10 · North · r0");
    h.key_press(Key::ArrowUp);
    h.run();
    h.get_by_label("Tile Space #10 · North · r0");
    assert!(h.state().play.running(&h.state().session));

    h.get_by_label("Reload").click();
    h.run();
    h.get_by_label(&format!("Tile Space #10 · North · r{edited}"));
    assert!(h.query_by_label("Reload").is_none());
    assert!(h.state().play.running(&h.state().session));
    h.key_press(Key::ArrowUp);
    h.run();
    h.get_by_label(&format!("Tile Space #{} · North · r{edited}", ahead.0));

    // Reload plays a paused walk again, facing the same way.
    h.key_press(Key::ArrowRight);
    h.run();
    h.get_by_label("Pause").click();
    h.run();
    stroke(&mut h.state_mut().session, Tool::Floor, (4, 0));
    h.run();
    h.get_by_label("Reload").click();
    h.run();
    h.get_by_label("Pause");
    let e = h.state();
    assert!(e.play.running(&e.session));
    let open = e.session.revision();
    assert_eq!(e.play.walk.as_ref().unwrap().revision, open);
    h.get_by_label(&format!("Tile Space #{} · East · r{open}", ahead.0));

    // Walking and reloading leave the edits, history and selection alone.
    assert_eq!(
        e.canvas.inspection.current(&e.session),
        Some(Target::Tile(NodeId(8)))
    );
    let s = &mut h.state_mut().session;
    assert!(s.can_undo() && !s.can_redo());
    assert!(s.undo() && s.undo() && !s.can_undo());
    assert_eq!(s.revision(), 0);
}

#[test]
fn a_refused_reload_keeps_the_walk_playing_and_teleport_recovers() {
    use editor_model::Tool;
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    stroke(&mut h.state_mut().session, Tool::Erase, (3, 1));
    let erased = h.state().session.revision();
    h.run();
    h.get_by_label("Reload").click();
    h.run();
    // The walk stays where it stood, still playing, on its own revision.
    h.get_by_label("Tile Space #10 · North · r0");
    h.get_by_label("Pause");
    let refusal = "Tile Space #10 Removed.";
    h.get_by_label("Kept r0");
    // The reason sits in the window's status bar, after the start verdict, and its hover
    // says how to recover.
    let reason = h.get_by_label(refusal).rect();
    let revision = h.get_by_label(&format!("Revision {erased}")).rect();
    assert!(
        (reason.center().y - revision.center().y).abs() <= 1.,
        "{reason:?}"
    );
    assert!(reason.left() > revision.right());
    assert!(reason.top() >= h.get_by_label("Diagnostics").rect().bottom());
    assert!(h.query_by_label("Map edited · showing r0").is_none());
    h.get_by_label(refusal).hover();
    h.run_steps(30);
    h.get_by_label(RECOVERY);

    // Undo hides the offer; redo brings back the same explanation.
    assert!(h.state_mut().session.undo());
    h.run();
    assert!(h.query_by_label("Reload").is_none());
    assert!(h.state_mut().session.redo());
    h.run();
    h.get_by_label("Kept r0");
    h.get_by_label(refusal);

    // A paused walk is refused the same way and stays paused.
    h.get_by_label("Pause").click();
    h.run();
    h.get_by_label("Reload").click();
    h.run();
    h.get_by_label(refusal);
    h.get_by_label("Resume").click();
    h.run();

    // Keep walking the walk's own revision. The reason stays while it holds.
    h.get_by_label("Pause");
    h.get_by_label(refusal);
    h.key_press(Key::ArrowDown);
    h.run();
    h.get_by_label("Tile Space #8 · North · r0");
    // The reason was about #10; from #8 the plain offer returns.
    assert!(h.query_by_label("Kept r0").is_none());
    assert!(h.query_by_label(refusal).is_none());
    h.get_by_label("Map edited · showing r0");
    h.get_by_label("Pause").click();
    h.run();
    // A further edit replaces the explanation with the plain offer.
    stroke(&mut h.state_mut().session, Tool::Floor, (5, 5));
    h.run();
    assert!(h.query_by_label("Kept r0").is_none());
    assert!(h.query_by_label(refusal).is_none());
    h.get_by_label("Map edited · showing r0");

    h.get_by_label("Outliner").click();
    h.run();
    h.get_by_label("Tile Space #8   (3, 2)").click();
    h.run();
    let texture = |h: &Harness<'_, Editor>| {
        let walk = h.state().play.walk.as_ref().unwrap();
        walk.view.image.as_ref().unwrap().1.id()
    };
    let old_image = texture(&h);
    h.get_by_label("Teleport").click();
    h.run();
    // The same pose on another revision is a new picture.
    assert_ne!(texture(&h), old_image);
    let open = h.state().session.revision();
    assert!(open > erased);
    h.get_by_label(&format!("Tile Space #8 · North · r{open}"));
    assert!(h.query_by_label("Reload").is_none());
}

/// The painted first row of a status-bar text, after checking it lies inside its clip and the
/// window, with its colour.
fn painted(h: &Harness<'_, Editor>, label: &str) -> (String, egui::Color32) {
    let width = h.ctx.content_rect().width();
    for shape in &h.output().shapes {
        let egui::Shape::Text(text) = &shape.shape else {
            continue;
        };
        if text.galley.text() == label {
            let rect = text.visual_bounding_rect();
            assert!(shape.clip_rect.contains_rect(rect), "{label}: {rect:?}");
            assert!(rect.right() <= width, "{label}: {rect:?}");
            let color = text.galley.job.sections[0].format.color;
            return (text.galley.rows[0].text(), color);
        }
    }
    panic!("Not painted: {label}");
}

#[test]
fn a_refused_reload_leaves_the_message_and_verdict_their_room() {
    use editor_model::Tool;
    let message = "Stopped comparing with map 2, which was deleted";
    let refusal = "Tile Space #10 Removed.";
    let sizes = [
        (1366., 1.),
        (1280., 1.5),
        (1000., 1.5),
        (900., 1.5),
        (800., 1.5),
    ];
    // For each size: the message's painted text and width, and the verdict's painted text.
    let mut rows = Vec::new();
    for refuse in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut h = harness(corridor(root.path(), Some(NodeId(8))));
        h.get_by_label("Play").click();
        h.run();
        h.key_press(Key::ArrowUp);
        h.run();
        stroke(&mut h.state_mut().session, Tool::Erase, (3, 1));
        h.run();
        if refuse {
            h.get_by_label("Reload").click();
            h.run();
        }
        h.state_mut().message = Some(message.into());
        let mut row = Vec::new();
        for (width, scale) in sizes {
            h.set_pixels_per_point(scale);
            h.set_size(egui::vec2(width, 600.) / scale);
            h.run();
            assert_eq!(
                h.query_by_label(refusal).is_some(),
                refuse,
                "{width} at {scale}"
            );
            let verdict = ["Playable from the start", "Start not set"]
                .into_iter()
                .find(|label| h.query_by_label(label).is_some())
                .unwrap();
            row.push((
                painted(&h, message).0,
                h.get_by_label(message).rect().width().round(),
                painted(&h, verdict).0,
            ));
        }
        rows.push(row);
    }
    for (i, (width, scale)) in sizes.into_iter().enumerate() {
        let (alone, refused) = (&rows[0][i], &rows[1][i]);
        // The message keeps exactly the room it had without a refusal.
        assert_eq!(
            (&alone.0, alone.1),
            (&refused.0, refused.1),
            "{width} at {scale}"
        );
        // Where the bar has room for the whole reason, the verdict keeps its room too.
        if width == 1366. || width == 1280. {
            assert_eq!(alone.2, refused.2, "{width} at {scale}");
        }
    }
}

#[test]
fn a_refused_reload_gives_way_in_a_crowded_status_bar() {
    use bdrpg::spatial::Elevation;
    use editor_model::Tool;
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    stroke(&mut h.state_mut().session, Tool::Erase, (3, 1));
    h.run();
    h.get_by_label("Reload").click();
    h.run();
    let refusal = "Tile Space #10 Removed.";
    let warn = h.ctx.global_style().visuals.warn_fg_color;
    let verdict = |h: &Harness<'_, Editor>| {
        ["Playable from the start", "Start not set"]
            .into_iter()
            .find_map(|label| h.query_by_label(label))
            .unwrap()
            .rect()
    };
    // Alone, the reason is whole, in the warning colour, after the start verdict.
    assert_eq!(painted(&h, refusal), (refusal.to_owned(), warn));

    // With a read-only elevation and an editor message as well, the reason gives way first.
    let message = "Could not save: the folder is read-only. No project was replaced, and your \
                   edits are still open";
    let warning = "Elevation -3276.8 is read-only (edit -1.2 to 1.2)";
    h.state_mut().session.elevation = Elevation::from_level(i16::MIN);
    h.state_mut().message = Some(message.into());
    for (width, scale) in [
        (1366., 1.),
        (1280., 1.5),
        (900., 1.5),
        (800., 1.),
        (800., 1.5),
    ] {
        h.set_pixels_per_point(scale);
        h.set_size(egui::vec2(width, 600.) / scale);
        h.run();
        let at = format!("{width} at {scale}");
        assert_eq!(painted(&h, warning).0, warning, "{at}");
        assert!(!painted(&h, message).0.is_empty(), "{at}");
        let (row, color) = painted(&h, refusal);
        assert_eq!(color, warn, "{at}");
        if width == 1366. {
            assert_eq!(row, refusal, "{at}");
        }
        assert!(
            h.get_by_label(refusal).rect().left() > verdict(&h).right(),
            "{at}"
        );
        assert!(
            h.get_by_label(refusal).rect().right() <= h.get_by_label(warning).rect().left(),
            "{at}"
        );
    }
    // In the narrowest bar the reason is cut short; hovering it shows it whole with the way out.
    assert_ne!(painted(&h, refusal).0, refusal);
    h.get_by_label(refusal).hover();
    h.run_steps(30);
    assert!(visible(&h, refusal));
    h.get_by_label(RECOVERY);
}

#[test]
fn reload_finishes_a_step_whose_route_was_erased() {
    use editor_model::Tool;
    let root = tempfile::tempdir().unwrap();
    let mut e = corridor(root.path(), Some(NodeId(8)));
    let mut play = playing(
        &e.session,
        Player::launch(e.session.compiled(), None).unwrap(),
    );
    play.command(&e.session, Control::Forward);
    let walk = play.walk.as_mut().unwrap();
    walk.advance(0.);
    walk.advance(0.1);
    assert!(walk.motion.is_some());
    // Erase the step's origin: the old route no longer exists.
    stroke(&mut e.session, Tool::Erase, (3, 2));
    play.sync(&e.session);
    let walk = play.walk.as_mut().unwrap();
    assert!(walk.motion.is_some());
    // The edit alone leaves the step running on the walk's own revision.
    walk.advance(0.2);
    assert!(walk.motion.is_some());
    walk.reload(&e.session);
    assert!(walk.motion.is_none());
    assert_eq!(walk.revision, e.session.revision());
    assert_eq!(walk.player.node, NodeId(10));
    let landed = super::standing_pose(e.session.compiled(), walk.player).unwrap();
    assert_eq!(walk.pose, landed);
    walk.advance(1.);
    assert_eq!(walk.pose, landed);
}

// The corridor already has one unadorned adjacent tile. A normal typed paste
// makes an exact additional ceiling in one revision, without using Floor
// Paint (which now relocates the unique nearby floor in that column).
fn add_low_ceiling(session: &mut Session) {
    use bdrpg::spatial::Elevation;
    use editor_model::{CellRect, Filter, Levels, Selection};
    session.elevation = Elevation::from_level(0);
    assert!(session.copy(&Selection {
        area: CellRect::spanning((3, 1), (3, 1)),
        levels: Levels::Active,
        filter: Filter {
            floors: true,
            boundaries: false
        },
    }));
    session.elevation = Elevation::from_level(4);
    assert!(session.paste((3, 2)).unwrap());
    assert_eq!(
        session.map().dungeon().at(Cell::new(3, 2, 0)),
        Some(NodeId(8))
    );
    assert_eq!(
        session.map().dungeon().at(Cell::new(3, 2, 4)),
        Some(NodeId(11))
    );
}

#[test]
fn reload_refuses_a_tile_with_no_room_to_stand() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    h.get_by_label("Play").click();
    h.run();
    // A floor four levels up over the walked tile leaves no headroom on it.
    add_low_ceiling(&mut h.state_mut().session);
    h.run();
    h.get_by_label("Reload").click();
    h.run();
    h.get_by_label("Tile Space #8 · North · r0");
    h.get_by_label("Kept r0");
    h.get_by_label("No room to stand on Tile Space #8.");
    h.get_by_label("Pause");
}

#[test]
fn a_refused_reload_leaves_a_step_in_flight_playing_or_paused() {
    use editor_model::Tool;
    for paused in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut e = corridor(root.path(), Some(NodeId(8)));
        let mut play = playing(
            &e.session,
            Player::launch(e.session.compiled(), None).unwrap(),
        );
        play.command(&e.session, Control::Forward);
        let walk = play.walk.as_mut().unwrap();
        walk.advance(0.);
        walk.advance(0.1);
        let mid = walk.pose;
        if paused {
            walk.set_paused(true);
        }
        // Erase the step's destination, #10, mid-step.
        stroke(&mut e.session, Tool::Erase, (3, 1));
        play.sync(&e.session);
        let walk = play.walk.as_mut().unwrap();
        walk.reload(&e.session);
        assert_eq!(walk.refusal(&e.session), Some("Tile Space #10 Removed."));
        assert_eq!(walk.paused, paused);
        assert!(walk.motion.is_some(), "a refused Reload keeps the step");
        assert_eq!((walk.pose, walk.revision), (mid, 0));
        if paused {
            walk.advance(5.);
            assert_eq!(walk.pose, mid, "paused");
            walk.set_paused(false);
            walk.advance(6.);
        }
        // The step finishes on the walk's own revision.
        walk.advance(7.);
        assert!(walk.motion.is_none());
        assert_eq!(walk.player.node, NodeId(10));
        assert_eq!(
            walk.pose,
            super::standing_pose(&walk.compiled, walk.player).unwrap()
        );
    }
}

#[test]
fn a_further_edit_replaces_a_refusal_with_the_plain_offer() {
    use editor_model::Tool;
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    stroke(&mut h.state_mut().session, Tool::Erase, (3, 1));
    h.run();
    h.get_by_label("Reload").click();
    h.run();
    h.get_by_label("Kept r0");
    // Still on #10, the reason belongs to the map it was about, not the next one.
    stroke(&mut h.state_mut().session, Tool::Floor, (5, 5));
    h.run();
    h.get_by_label("Tile Space #10 · North · r0");
    assert!(h.query_by_label("Kept r0").is_none());
    h.get_by_label("Map edited · showing r0");
}

#[test]
fn the_recovery_advice_fits_a_tile_space_removed_by_undo() {
    use editor_model::Tool;
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    let s = &mut h.state_mut().session;
    stroke(s, Tool::Floor, (3, 0));
    let ahead = s.map().dungeon().at(Cell::new(3, 0, 0)).unwrap().0;
    h.run();
    h.get_by_label("Reload").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    h.get_by_label(&format!("Tile Space #{ahead} · North · r1"));
    // Undo, not an edit, removes the Tile Space; only Redo can bring it back.
    assert!(h.state_mut().session.undo());
    h.run();
    h.get_by_label("Reload").click();
    h.run();
    assert!(!h.state().session.can_undo() && h.state().session.can_redo());
    // The advice on hover still fits: only Redo brings it back.
    h.get_by_label(&format!("Tile Space #{ahead} Removed."))
        .hover();
    h.run_steps(30);
    h.get_by_label(RECOVERY);
    assert!(h.state_mut().session.redo());
    h.run();
    assert!(h.query_by_label("Reload").is_none());
    h.get_by_label(&format!("Tile Space #{ahead} · North · r1"));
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
fn preview_speed_scales_steps_but_not_turns_or_motion_in_progress() {
    use super::{LinkId, Pose};
    let root = tempfile::tempdir().unwrap();
    let (start, foot, landing) = (NodeId(1), NodeId(2), NodeId(3));
    let dungeon = Dungeon::default()
        .edited(&[
            Edit::Paint(start, Cell::new(0, 1, 0)),
            Edit::Paint(foot, Cell::new(0, 0, 0)),
            Edit::Paint(landing, Cell::new(0, -1, 1)),
            Edit::SetStart(Some(start)),
        ])
        .unwrap();
    let s = editor(root.path(), dungeon).session;
    let map = s.compiled();
    for (move_key, speed, step) in [
        (Control::Forward, 0.5, 0.48),
        (Control::Forward, 1., 0.24),
        (Control::Forward, 1.5, 0.16),
        (Control::Run, 0.5, 0.24),
        (Control::Run, 1., 0.12),
        (Control::Run, 1.5, 0.08),
    ] {
        let mut play = playing(&s, Player::launch(map, None).unwrap());
        for (control, to, link, turn, seconds) in [
            (move_key, foot, Some(LinkId::Neighbor(start, foot)), 0, step),
            (
                move_key,
                landing,
                Some(LinkId::Neighbor(foot, landing)),
                0,
                step,
            ),
            (Control::Right, landing, None, 1, 0.16),
        ] {
            let from = play.walk.as_ref().unwrap().player.node;
            play.speed = speed;
            play.command(&s, control);
            let walk = play.walk.as_mut().unwrap();
            assert_eq!(walk.player.node, to);
            walk.advance(0.);
            walk.advance(seconds / 2.);
            assert_eq!(
                walk.pose,
                Pose::between(map, from, to, link, 0, turn, 0.5).unwrap()
            );
            play.speed = 1.;
            walk.advance(seconds - 0.001);
            assert!(walk.motion.is_some());
            walk.advance(seconds + 0.001);
            assert!(walk.motion.is_none());
        }
    }
}

#[test]
fn plane_camera_cannot_launch_or_follow_at_old_center_headroom() {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind};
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
            // This upper tile is a ceiling for the grade, not a second rise.
            // Preserve its exact underside and close its connection to the crest.
            Edit::SetBoundary(
                NodeId(4),
                Side::North,
                Boundary {
                    id: BoundaryId(1),
                    kind: BoundaryKind::Wall,
                },
            ),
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

    #[cfg(target_os = "linux")]
    {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("graded-cue");
        let mut project = Project::default();
        project.add_map("Landing".into(), map).unwrap();
        project.create_new(&dir).unwrap();
        let session = Session::open(&dir, None).unwrap();
        assert_refusal_cue(
            &session,
            Control::Forward,
            Side::North,
            "North: no clearance",
            [0., 0., -1.],
            0.06,
        );
    }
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
    w.advance(0.);
    w.advance(0.08);
    check(w);
    let hold = w.pose;
    assert!(hold.eye[2] > -1. && hold.eye[2] < 1.);
    play.pause();
    play.command(session, Control::Forward);
    let w = play.walk.as_mut().unwrap();
    w.advance(4.);
    assert_eq!(w.player.node, NodeId(2));
    assert_eq!(w.pose, hold);
    w.set_paused(false);
    w.advance(6.);
    assert_eq!(w.pose, hold);
    w.advance(6.3);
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
            w.advance(time);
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
            w.advance(time);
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
    walk.advance(0.);
    walk.advance(0.12);
    let half = walk.pose;
    assert_eq!(walk.player.node, NodeId(10));
    assert!(walk.motion.is_some());
    play.pause();
    play.command(&s, Control::Back);
    let walk = play.walk.as_mut().unwrap();
    walk.advance(2.);
    assert_eq!(walk.pose, half);
    walk.set_paused(false);
    walk.advance(5.);
    assert_eq!(walk.pose, half);
    walk.advance(6.);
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
    add_low_ceiling(&mut e.session);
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
            Edit::SetStart(Some(NodeId(1))),
        ])
        .unwrap();
    editor(root, crate::preview::scene::enclosed_fixture(dungeon))
}

#[test]
fn teleport_snaps_a_frozen_run_or_turn_to_the_committed_heading() {
    use std::f64::consts::FRAC_PI_2;

    for (action, yaw) in [(Control::Run, 0.), (Control::Left, 3. * FRAC_PI_2)] {
        let root = tempfile::tempdir().unwrap();
        let mut e = run_hall(root.path());
        let s = &e.session;
        e.inventory = Some(Default::default());
        e.canvas
            .inspection
            .select(s.map_id(), Target::Tile(NodeId(4)));
        e.play = playing(s, Player::launch(s.compiled(), None).unwrap());
        e.play.command(s, action);
        let walk = e.play.walk.as_mut().unwrap();
        walk.advance(0.);
        walk.advance(0.06);
        let frozen = walk.pose;
        e.play.pause();
        let mut h = harness(e);
        h.get_by_label("Teleport").click_accesskit();
        let e = h.state_mut();
        e.canvas
            .inspection
            .select(e.session.map_id(), Target::Tile(NodeId(3)));
        h.run();
        assert_eq!(h.state().play.walk.as_ref().unwrap().pose, frozen);
        let expected = super::Pose {
            eye: [1., 1.65, 3.],
            yaw,
        };
        let shown = super::Pose {
            eye: [1., 1.25, 3.], // The default High camera.
            ..expected
        };
        for button in ["Teleport", "Resume"] {
            h.get_by_label(button).click();
            h.run();
            let walk = h.state().play.walk.as_ref().unwrap();
            assert_eq!(walk.paused, button == "Teleport");
            assert_eq!(walk.player.node, NodeId(3));
            assert_eq!(walk.pose, expected);
            assert_eq!(walk.view.image.as_ref().unwrap().0, shown);
            assert!(walk.motion.is_none() && walk.held.is_none());
        }
    }
}

#[test]
fn teleport_rejects_interrupted_and_misdirected_clicks_in_a_narrow_dock() {
    use egui::{containers::panel::PanelState, Event::PointerMoved};
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut e = run_hall(root.path());
        let s = &e.session;
        e.inventory = Some(Default::default());
        e.canvas
            .inspection
            .select(s.map_id(), Target::Tile(NodeId(3)));
        e.play = playing(s, Player::launch(s.compiled(), None).unwrap());
        e.play.pause();
        let mut h = harness_at(e, scale);
        let right = egui::Id::new("right");
        let mut column = PanelState::load(&h.ctx, right).unwrap();
        column.outer_rect.min.x = column.outer_rect.max.x - 170.;
        h.ctx.data_mut(|d| d.insert_persisted(right, column));
        h.run();
        let dock = PanelState::load(&h.ctx, "preview_playing".into())
            .unwrap()
            .outer_rect;
        assert!(dock.width() <= 171.);
        for label in ["Resume", "Stop", "Teleport", "Target #3 · Paused"] {
            assert!(
                dock.contains_rect(h.get_by_label(label).rect()),
                "{label} at {scale}"
            );
            assert!(visible(&h, label), "{label} at {scale}");
        }
        let at = h.get_by_label("Teleport").rect().center();
        let row = h.get_by_label("Tile Space #4   (0, 0)").rect().center();
        let batch = |h: &mut Harness<'_, Editor>, events: Vec<egui::Event>| {
            h.input_mut().events.extend(events);
            h.step();
        };
        let press = || vec![PointerMoved(at), native::primary(at, true)];
        let release = || vec![native::primary(at, false)];
        let check = |h: &Harness<'_, Editor>, id| {
            let walk = h.state().play.walk.as_ref().unwrap();
            assert!(walk.paused);
            assert_eq!(walk.player.node, NodeId(id));
        };
        // A move after release can't send the click to a different command.
        let resume = h.get_by_label("Resume").rect().center();
        let stop = h.get_by_label("Stop").rect().center();
        for (start, end) in [(row, at), (at, resume), (at, stop)] {
            batch(
                &mut h,
                vec![
                    PointerMoved(start),
                    native::primary(start, true),
                    native::primary(start, false),
                    PointerMoved(end),
                ],
            );
            check(&h, 1);
        }
        batch(&mut h, press());
        h.key_press(Key::Escape);
        h.step();
        batch(&mut h, release());
        check(&h, 1);
        batch(&mut h, press());
        let e = h.state_mut();
        e.canvas
            .inspection
            .select(e.session.map_id(), Target::Tile(NodeId(4)));
        batch(&mut h, release());
        check(&h, 1);
        batch(&mut h, [press(), release()].concat());
        check(&h, 4);
        h.get_by_label("Resume").click();
        h.run();
        assert!(h.state().play.running(&h.state().session));
        h.get_by_label("Pause").click();
        h.run();
        h.get_by_label("Stop").click();
        h.run();
        assert!(!h.state().play.active());
    }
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
fn inspector_starts_halfway_down_while_walking() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = harness_at(corridor(root.path(), Some(NodeId(8))), scale);
        let idle = h.get_by_label("Inspector").rect().top();
        h.get_by_label("Play").click();
        h.run();
        let half = h.ctx.content_rect().height() / 2.;
        let top = h.get_by_label("Inspector").rect().top();
        assert!((top - half).abs() <= 12., "{top} against {half} at {scale}");
        assert!(top > idle + 40., "{top} after {idle} at {scale}");
    }
}

fn visible(h: &Harness<'_, Editor>, label: &str) -> bool {
    h.output().shapes.iter().any(|s| {
        matches!(
            &s.shape,
            egui::Shape::Text(t) if t.galley.text() == label
                && !t.galley.elided && s.clip_rect.contains_rect(t.visual_bounding_rect())
        )
    })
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
    h.get_by_label("Play").click();
    h.run();
    assert!(visible(&h, "Hold Shift to run"));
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
    assert!(visible(&h, "W/S move · Q/E strafe · A/D turn"));
}

// Real authored obstructions, not a reason string or a fabricated hit. The ceiling
// is higher than the ordinary step limit but low enough to block the tall body.
fn blocked_hall(root: &Path, kind: Option<bdrpg::dungeon::BoundaryKind>) -> (Editor, Target) {
    use bdrpg::{
        dungeon::{Boundary, BoundaryId},
        metrics::Dimensions,
    };
    let start = Cell::new(0, 0, 0);
    let mut edits = vec![
        Edit::Paint(NodeId(8), start),
        Edit::Paint(NodeId(10), Cell::new(0, -1, 0)),
        Edit::SetStart(Some(NodeId(8))),
    ];
    let target = if let Some(kind) = kind {
        edits.extend([
            Edit::SetBoundary(
                NodeId(8),
                Side::North,
                Boundary {
                    id: BoundaryId(7),
                    kind,
                },
            ),
            Edit::SetDimensions(Dimensions {
                door_height_mm: 1799,
                ..Dimensions::default()
            }),
        ]);
        Target::Boundary(start.edge(Side::North), BoundaryId(7))
    } else {
        edits.extend([
            Edit::Paint(NodeId(11), Cell::new(0, -1, 8)),
            Edit::SetDimensions(Dimensions {
                body_height_mm: 2100,
                ..Dimensions::default()
            }),
        ]);
        Target::Tile(NodeId(11))
    };
    let dungeon = Dungeon::default().edited(&edits).unwrap();
    (editor(root, dungeon), target)
}

fn block_and_pause(h: &mut Harness<'_, Editor>, label: &str) {
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    assert!(h.state().play.walk.as_ref().unwrap().blocked.is_some());
    assert!(h.query_by_label(label).is_none());
    h.get_by_label("Pause").click();
    h.run();
    assert!(h.state().play.walk.as_ref().unwrap().paused);
    h.get_by_label(label);
}

#[test]
fn show_authored_blockers_selects_and_frames_without_authoring_or_moving() {
    use bdrpg::dungeon::BoundaryKind;
    use editor_model::Tool;
    use egui::containers::panel::PanelState;

    for scale in [1., 1.5] {
        use crate::canvas::MapMode;
        for (kind, label, mode) in [
            (Some(BoundaryKind::Wall), "Show wall", MapMode::Pencil),
            (Some(BoundaryKind::Door), "Show door", MapMode::Pointer),
            (None, "Show tile", MapMode::Pencil),
            (Some(BoundaryKind::Wall), "Show wall", MapMode::Move),
        ] {
            let root = tempfile::tempdir().unwrap();
            let (mut e, target) = blocked_hall(root.path(), kind);
            let map = e.session.map_id();
            let manifest = root.path().join("project.json");
            let saved = std::fs::read(&manifest).unwrap();
            let original = e.session.map().dungeon().clone();
            // Pre-existing history must survive, not just remain absent.
            // Extending the wall height above the unchanged doorway/body
            // clearance and changing Auto Wall don't allocate any identities.
            // The second edit is undone before Play.
            let dimensions = original.dimensions();
            assert!(e
                .session
                .set_wall_height(map, dimensions.wall_height_mm + 100)
                .unwrap());
            assert!(e
                .session
                .set_exterior_walls(!original.exterior_walls())
                .unwrap());
            let next = e.session.map().dungeon().clone();
            let next_revision = e.session.revision();
            assert!(e.session.undo());
            assert!(e.session.unsaved() && e.session.can_undo() && e.session.can_redo());
            let dungeon = e.session.map().dungeon().clone();
            let revision = e.session.revision();
            let elevation = e.session.elevation;
            assert_ne!(dungeon, original);
            assert_ne!(dungeon, next);
            // Keep a rectangular selection, a rotated copy and the previous brush.
            e.session.tool = Tool::Select;
            e.canvas.selecting.begin_marquee(map, (0, 0));
            e.canvas.selecting.extend_marquee((0, -1));
            let _ = e.canvas.selecting.finish_marquee(&e.session);
            let selected = e.canvas.selecting.selection(map).unwrap();
            assert!(e.session.copy(&selected));
            assert!(e.session.rotate_clipboard());
            let copied = e.session.clipboard().unwrap().clone();
            let orientation = e.session.orientation();
            e.canvas.inspection.select(map, Target::Tile(NodeId(8)));
            e.canvas.inspection.set_mode(mode);
            if mode == MapMode::Pointer {
                e.inventory = Some(Default::default());
            }
            let mut h = harness_at(e, scale);
            block_and_pause(&mut h, label);
            // Check the separate Show row even in the narrowest dock.
            let right = egui::Id::new("right");
            let mut column = PanelState::load(&h.ctx, right).unwrap();
            column.outer_rect.min.x = column.outer_rect.max.x - 170.;
            h.ctx.data_mut(|d| d.insert_persisted(right, column));
            h.run();
            let dock = PanelState::load(&h.ctx, "preview_playing".into())
                .unwrap()
                .outer_rect;
            assert!(dock.width() <= 171.);
            for label in ["Resume", "Stop", "Teleport", label] {
                assert!(dock.contains_rect(h.get_by_label(label).rect()));
                assert!(visible(&h, label), "{label} at {scale}");
            }
            let walk = h.state().play.walk.as_ref().unwrap();
            let (player, pose) = (walk.player, walk.pose);
            assert_eq!(player.node, NodeId(8));
            assert_eq!(walk.blocking_target(&h.state().session), Ok(target));
            assert!(!h.get_by_label(label).accesskit_node().is_disabled());

            h.get_by_label(label).click();
            h.run();
            let e = h.state();
            let walk = e.play.walk.as_ref().unwrap();
            assert!(walk.paused);
            assert_eq!(
                (walk.player, walk.pose, walk.revision),
                (player, pose, revision)
            );
            assert!(walk.motion.is_none() && walk.bump.is_none());
            assert_eq!(walk.blocking_target(&e.session), Ok(target));
            assert!(e.inventory.is_some());
            assert_eq!(e.canvas.inspection.current(&e.session), Some(target));
            assert_eq!(e.canvas.mode(), mode);
            let bounds = target.bounds(e.session.map().dungeon()).unwrap();
            assert_eq!(e.canvas.drawn.unwrap().1.center, bounds.center().to_vec2());
            assert_eq!(e.canvas.selecting.selection(map), Some(selected));
            assert_eq!(e.session.clipboard(), Some(&copied));
            assert_eq!(e.session.orientation(), orientation);
            assert_eq!(
                (e.session.tool, e.session.elevation),
                (Tool::Select, elevation)
            );
            assert_eq!(e.session.map().dungeon(), &dungeon);
            assert_eq!(e.session.revision(), revision);
            assert!(e.session.unsaved() && e.session.can_undo() && e.session.can_redo());
            assert_eq!(std::fs::read(&manifest).unwrap(), saved);

            // Both original branches still contain their exact models.
            let s = &mut h.state_mut().session;
            assert!(s.undo());
            assert_eq!(s.map().dungeon(), &original);
            assert!(!s.unsaved() && !s.can_undo() && s.can_redo());
            assert!(s.redo());
            assert_eq!(s.revision(), revision);
            assert_eq!(s.map().dungeon(), &dungeon);
            assert!(s.redo());
            assert_eq!(s.revision(), next_revision);
            assert_eq!(s.map().dungeon(), &next);
            assert!(!s.can_redo());
            assert_eq!(std::fs::read(&manifest).unwrap(), saved);
        }
    }
}

#[test]
fn show_blocker_refuses_a_stale_revision_and_same_ids_in_another_map() {
    use bdrpg::{dungeon::BoundaryKind, project::MapId};
    use egui::Event::PointerMoved;
    let root = tempfile::tempdir().unwrap();
    let (e, expected) = blocked_hall(root.path(), Some(BoundaryKind::Wall));
    let mut h = harness(e);
    block_and_pause(&mut h, "Show wall");
    let at = h.get_by_label("Show wall").rect().center();
    h.input_mut()
        .events
        .extend([PointerMoved(at), native::primary(at, true)]);
    h.step();
    let current = h.state_mut();
    let s = &mut current.session;
    let exterior = s.map().dungeon().exterior_walls();
    assert!(s.set_exterior_walls(!exterior).unwrap());
    assert!(current.play.blocking_target(s).is_err());
    h.step();
    assert!(h.get_by_label("Show wall").accesskit_node().is_disabled());
    // Undo restores the walk's exact revision, but not its held button press.
    assert!(h.state_mut().session.undo());
    h.step();
    assert!(!h.get_by_label("Show wall").accesskit_node().is_disabled());
    h.input_mut().events.push(native::primary(at, false));
    h.run();
    let e = h.state();
    assert_eq!(e.canvas.inspection.current(&e.session), None);
    assert_eq!(e.play.blocking_target(&e.session), Ok(expected));
    h.get_by_label("Show wall").click();
    h.run();
    let e = h.state_mut();
    assert_eq!(e.canvas.inspection.current(&e.session), Some(expected));
    assert!(e.session.open_map(MapId(2)));
    // Annex has exactly the same typed IDs and geometry as Abbey; don't follow them.
    assert!(expected.bounds(e.session.map().dungeon()).is_some());
    assert!(e.play.blocking_target(&e.session).is_err());
    h.run();
    assert!(!h.state().play.active());
    assert!(h.query_by_label("Show wall").is_none());
}

#[test]
fn missing_routes_never_offer_a_wall_target_regardless_of_auto_wall_preference() {
    for exterior in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(8), Cell::new(0, 0, 0)),
                Edit::SetStart(Some(NodeId(8))),
                Edit::SetExteriorWalls(exterior),
            ])
            .unwrap();
        let mut h = harness(editor(root.path(), dungeon));
        block_and_pause(&mut h, "Show blocker");
        assert!(h
            .get_by_label("Show blocker")
            .accesskit_node()
            .is_disabled());
        h.get_by_label("Show blocker").click();
        h.run();
        let e = h.state();
        assert!(e.play.blocking_target(&e.session).is_err());
        assert_eq!(e.canvas.inspection.current(&e.session), None);
        assert!(e.inventory.is_none());
        assert_eq!(e.session.revision(), 0);
        h.get_by_label("Resume").click();
        h.run();
        h.key_press(Key::ArrowRight);
        h.run();
        h.get_by_label("Pause").click();
        h.run();
        assert!(h.query_by_label("Show blocker").is_none());
    }
}

#[test]
fn auto_wall_blocker_is_located_by_its_persistent_boundary_id() {
    use editor_model::Tool;
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(root.path(), Dungeon::default());
    assert!(e.session.set_exterior_walls(true).unwrap());
    e.session.tool = Tool::Floor;
    e.session.begin_stroke((0.5, 0.5));
    assert!(e.session.finish_stroke().unwrap());
    let map = e.session.map().dungeon();
    let node = map.at(Cell::new(0, 0, 0)).unwrap();
    let edge = map.floors()[&node].edge(Side::North);
    let boundary = map.boundaries()[&edge];
    assert_eq!(boundary.kind, bdrpg::dungeon::BoundaryKind::Wall);
    assert!(e.session.set_start(node).unwrap());
    let expected = Target::Boundary(edge, boundary.id);
    let original = e.session.map().dungeon().clone();
    let revision = e.session.revision();
    let mut h = harness(e);
    block_and_pause(&mut h, "Show wall");
    assert_eq!(
        h.state().play.blocking_target(&h.state().session),
        Ok(expected)
    );
    h.get_by_label("Show wall").click();
    h.run();
    let e = h.state();
    assert_eq!(e.canvas.inspection.current(&e.session), Some(expected));
    assert_eq!(e.session.map().dungeon(), &original);
    assert_eq!(e.session.revision(), revision);
}

#[test]
fn show_blocker_rejects_interrupted_and_misdirected_primary_clicks() {
    use bdrpg::dungeon::BoundaryKind;
    use egui::Event::{PointerMoved, WindowFocused};

    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let (e, expected) = blocked_hall(root.path(), Some(BoundaryKind::Door));
        let mut h = harness_at(e, scale);
        block_and_pause(&mut h, "Show door");
        let at = h.get_by_label("Show door").rect().center();
        let resume = h.get_by_label("Resume").rect().center();
        let batch = |h: &mut Harness<'_, Editor>, events: Vec<egui::Event>| {
            h.input_mut().events.extend(events);
            h.step();
        };
        let press = || vec![PointerMoved(at), native::primary(at, true)];
        let release = || vec![native::primary(at, false)];
        let check = |h: &Harness<'_, Editor>| {
            let e = h.state();
            assert!(e.play.walk.as_ref().unwrap().paused);
            assert_eq!(e.canvas.inspection.current(&e.session), None);
            assert_eq!(e.session.revision(), 0);
        };
        for (start, end) in [(resume, at), (at, resume)] {
            batch(
                &mut h,
                vec![
                    PointerMoved(start),
                    native::primary(start, true),
                    native::primary(start, false),
                    PointerMoved(end),
                ],
            );
            check(&h);
        }
        // Split press/release on different controls is not a Show or Resume.
        batch(&mut h, press());
        batch(
            &mut h,
            vec![PointerMoved(resume), native::primary(resume, false)],
        );
        check(&h);

        for key in [Key::Escape, Key::Tab] {
            batch(&mut h, press());
            h.key_press(key);
            h.step();
            batch(&mut h, release());
            check(&h);
        }

        batch(&mut h, press());
        h.input_mut().focused = false;
        batch(&mut h, vec![WindowFocused(false)]);
        h.input_mut().focused = true;
        batch(&mut h, [vec![WindowFocused(true)], release()].concat());
        check(&h);

        // A separate primary press on the map must not be combined with Show.
        // Use Select so an otherwise valid map click cannot author architecture.
        h.state_mut().session.tool = editor_model::Tool::Select;
        let (frame, view) = h.state().canvas.drawn.unwrap();
        let map_at = view.to_screen(frame, egui::pos2(0.5, 0.5));
        assert!(frame.contains(map_at));
        batch(
            &mut h,
            vec![
                PointerMoved(map_at),
                native::primary(map_at, true),
                native::primary(map_at, false),
                PointerMoved(at),
                native::primary(at, true),
                native::primary(at, false),
            ],
        );
        check(&h);

        // Paste owns the map even when its next click would be outside the canvas.
        let e = h.state_mut();
        e.canvas.selecting.begin_marquee(e.session.map_id(), (0, 0));
        let _ = e.canvas.selecting.finish_marquee(&e.session);
        let selection = e.canvas.selecting.selection(e.session.map_id()).unwrap();
        assert!(e.session.copy(&selection));
        e.canvas.selecting.start_pasting();
        h.run();
        assert!(h.get_by_label("Show door").accesskit_node().is_disabled());
        h.get_by_label("Show door").click();
        h.run();
        check(&h);
        assert!(h.state().canvas.selecting.pasting());
        h.state_mut().canvas.selecting.stop_pasting();
        h.run();
        h.get_by_label("Show door").click();
        h.run();
        let e = h.state();
        assert_eq!(e.canvas.inspection.current(&e.session), Some(expected));
        assert!(e.play.walk.as_ref().unwrap().paused);
        assert_eq!(e.session.revision(), 0);
    }
}

#[test]
fn show_blocker_waits_for_held_map_gestures_and_the_view_menu() {
    use crate::canvas::MapMode;
    use bdrpg::dungeon::BoundaryKind;
    use editor_model::Tool;
    use egui::Event::PointerMoved;

    for (scale, mode_label, mode) in [
        (1., "Pointer", MapMode::Pointer),
        (1.5, "Pointer", MapMode::Pointer),
        (1., "Move", MapMode::Move),
        (1.5, "Move", MapMode::Move),
    ] {
        let root = tempfile::tempdir().unwrap();
        let (e, expected) = blocked_hall(root.path(), Some(BoundaryKind::Door));
        let mut h = harness_at(e, scale);
        block_and_pause(&mut h, "Show door");
        let before = h.state().session.map().dungeon().clone();
        let check = |h: &Harness<'_, Editor>| {
            let e = h.state();
            assert!(e.play.walk.as_ref().unwrap().paused);
            assert_eq!(e.canvas.inspection.current(&e.session), None);
            assert_eq!(e.session.revision(), 0);
            assert_eq!(e.session.map().dungeon(), &before);
        };
        let batch = |h: &mut Harness<'_, Editor>, events: Vec<egui::Event>| {
            h.input_mut().events.extend(events);
            h.step();
        };

        // An actual held Erase stroke already owns the primary button. An
        // accessibility activation does not release it or give Show that input.
        // Erasing an existing floor has no new allocations, so Undo restores
        // the entire original dungeon including its allocation cursors.
        h.state_mut().session.tool = Tool::Erase;
        let (frame, view) = h.state().canvas.drawn.unwrap();
        let floor_at = view.to_screen(frame, egui::pos2(0.5, -0.5));
        assert!(frame.contains(floor_at));
        batch(
            &mut h,
            vec![PointerMoved(floor_at), native::primary(floor_at, true)],
        );
        assert!(h.state().session.stroke().is_some());
        h.step();
        assert!(h.get_by_label("Show door").accesskit_node().is_disabled());
        h.get_by_label("Show door").click_accesskit();
        h.step();
        check(&h);
        assert!(h.state().session.stroke().is_some());
        batch(&mut h, vec![native::primary(floor_at, false)]);
        h.run();
        assert!(h.state().session.stroke().is_none());
        assert_eq!(
            h.state().session.map().dungeon().floors().len(),
            before.floors().len() - 1
        );
        assert!(!h
            .state()
            .session
            .map()
            .dungeon()
            .floors()
            .contains_key(&NodeId(10)));
        assert_eq!(h.state().session.revision(), 1);
        assert!(h.state_mut().session.undo());
        h.run();
        check(&h);

        // A real held selection marquee likewise finishes in its own tool.
        h.state_mut().session.tool = Tool::Select;
        let (frame, view) = h.state().canvas.drawn.unwrap();
        let start_at = view.to_screen(frame, egui::pos2(0.5, 0.5));
        assert!(frame.contains(start_at));
        batch(
            &mut h,
            vec![PointerMoved(start_at), native::primary(start_at, true)],
        );
        assert!(h.state().canvas.selecting.marquee_active());
        h.step();
        assert!(h.get_by_label("Show door").accesskit_node().is_disabled());
        h.get_by_label("Show door").click_accesskit();
        h.step();
        check(&h);
        assert!(h.state().canvas.selecting.marquee_active());
        batch(&mut h, vec![native::primary(start_at, false)]);
        h.run();
        let e = h.state();
        assert!(!e.canvas.selecting.marquee_active());
        let selected = e.canvas.selecting.selection(e.session.map_id()).unwrap();
        assert_eq!(e.session.selected(&selected).floors, vec![NodeId(8)]);
        check(&h);

        // Both non-authoring modes own genuine held primary gestures, even
        // though neither creates an editor-model stroke. Show may not retarget them.
        h.get_by_label(mode_label).click();
        h.run();
        assert_eq!(h.state().canvas.mode(), mode);
        let (frame, view) = h.state().canvas.drawn.unwrap();
        let start_at = view.to_screen(frame, egui::pos2(0.5, 0.5));
        assert!(frame.contains(start_at));
        batch(
            &mut h,
            vec![PointerMoved(start_at), native::primary(start_at, true)],
        );
        assert!(h.state().canvas.non_pencil_primary_active());
        h.step();
        assert!(h.get_by_label("Show door").accesskit_node().is_disabled());
        h.get_by_label("Show door").click_accesskit();
        h.step();
        check(&h);
        assert!(h.state().canvas.non_pencil_primary_active());
        // Deliberate motion makes the release a drag, not a Pointer pick.
        let end = start_at + egui::vec2(25., 12.);
        batch(&mut h, vec![PointerMoved(end), native::primary(end, false)]);
        h.run();
        check(&h);
        assert!(!h.state().canvas.non_pencil_primary_active());
        let after = h.state().canvas.drawn.unwrap().1;
        let expected_center = if mode == MapMode::Move {
            view.center - (end - start_at) / view.zoom
        } else {
            view.center
        };
        assert!((after.center - expected_center).length() < 0.002);
        assert_eq!(after.zoom, view.zoom);
        assert_eq!(h.state().canvas.mode(), mode);

        // The popup owns its input; a click to dismiss it cannot also Show.
        h.get_by_label("View").click();
        h.run();
        assert!(egui::Popup::is_any_open(&h.ctx));
        assert!(h.get_by_label("Show door").accesskit_node().is_disabled());
        h.get_by_label("Show door").click();
        h.run();
        check(&h);
        if egui::Popup::is_any_open(&h.ctx) {
            h.key_press(Key::Escape);
            h.run();
        }
        assert!(!egui::Popup::is_any_open(&h.ctx));
        assert!(!h.get_by_label("Show door").accesskit_node().is_disabled());

        // A deliberate keyboard action on the actual focused Show button works.
        h.get_by_label("Show door").focus();
        h.run();
        assert!(h.get_by_label("Show door").is_focused());
        h.key_press(Key::Space);
        h.run();
        let e = h.state();
        assert_eq!(e.canvas.inspection.current(&e.session), Some(expected));
        assert_eq!(e.canvas.mode(), mode);
        assert_eq!(
            e.canvas.selecting.selection(e.session.map_id()),
            Some(selected)
        );
        assert!(e.play.walk.as_ref().unwrap().paused);
        assert_eq!(e.session.revision(), 0);
        assert_eq!(e.session.map().dungeon(), &before);
    }
}

#[test]
fn wall_contact_nudges_only_the_camera_then_returns_exactly() {
    let root = tempfile::tempdir().unwrap();
    let s = enclosed_corridor(root.path(), Some(NodeId(8))).session;
    let map = s.compiled();
    for (at, control, speed, sign, side) in [
        (10, Control::Forward, 0.5, -1., Side::North),
        (8, Control::Back, 1.5, 1., Side::South),
    ] {
        let reason = wall_reason(&s, NodeId(at), side);
        let player = Player::launch(map, Some(NodeId(at))).unwrap();
        let mut play = playing(&s, player);
        play.speed = speed;
        play.command(&s, control);
        let walk = play.walk.as_mut().unwrap();
        let anchor = walk.pose;
        assert_eq!(walk.camera(0.), anchor);
        // Leans for 0.18 s, or for the whole step when that is shorter.
        let length = (0.24 / speed).min(0.18);
        let peak = walk.camera(length / 3.);
        assert_eq!(
            (peak.yaw, peak.eye[0], peak.eye[1]),
            (anchor.yaw, anchor.eye[0], anchor.eye[1])
        );
        assert!((peak.eye[2] - anchor.eye[2] - sign * 0.09).abs() < 1e-9);
        assert_eq!(walk.pose, anchor);
        let returning = walk.camera(length * 2. / 3.);
        assert!((returning.eye[2] - anchor.eye[2] - sign * 0.045).abs() < 1e-9);
        assert_eq!(walk.camera(length), anchor);
        assert_eq!(walk.camera(0.48), anchor);
        assert!(walk.bump.is_none());
        assert_eq!(walk.blocked_reason(), Some(reason.as_str()));
        assert_eq!(walk.player, player);
    }
}

#[test]
fn wall_feedback_waits_for_arrival_and_cancels_on_pause_or_a_new_step() {
    let root = tempfile::tempdir().unwrap();
    let s = enclosed_corridor(root.path(), Some(NodeId(8))).session;
    let map = s.compiled();
    let reason = wall_reason(&s, NodeId(10), Side::North);
    let mut play = playing(&s, Player::launch(map, None).unwrap());
    play.command(&s, Control::Forward);
    play.walk.as_mut().unwrap().advance(0.);
    play.command(&s, Control::Forward);
    let walk = play.walk.as_mut().unwrap();
    walk.advance(0.12);
    assert_eq!(walk.camera(0.12), walk.pose);
    walk.advance(0.24);
    let landed = walk.pose;
    assert!(walk.bump.is_none() && walk.held.is_none());
    play.command(&s, Control::Forward);
    let walk = play.walk.as_mut().unwrap();
    assert_eq!(walk.camera(0.24), landed);
    assert!(walk.camera(0.30).eye[2] < landed.eye[2]);
    play.pause();
    play.command(&s, Control::Back);
    let walk = play.walk.as_mut().unwrap();
    assert_eq!(walk.blocked_reason(), Some(reason.as_str()));
    assert_eq!(walk.camera(0.31), landed);
    walk.set_paused(false);
    assert_eq!(walk.camera(0.32), landed);
    play.command(&s, Control::Forward);
    assert!(play.walk.as_ref().unwrap().bump.is_some());
    play.command(&s, Control::Back);
    let walk = play.walk.as_mut().unwrap();
    assert_eq!(walk.player.node, NodeId(8));
    assert!(walk.bump.is_none() && walk.blocked.is_none());
}

fn assert_refusal_cue(
    session: &Session,
    control: Control,
    facing: Side,
    reason: &str,
    direction: [f64; 3],
    old_reach: f64,
) {
    let map = session.compiled();
    let mut player = Player::launch(map, None).unwrap();
    player.facing = facing;
    let mut play = playing(session, player);
    let anchor = play.walk.as_ref().unwrap().pose;
    play.command(session, control);
    let walk = play.walk.as_mut().unwrap();
    assert_eq!(walk.blocked_reason(), Some(reason));
    assert_eq!(walk.player, player);
    assert_eq!(walk.pose, anchor);
    assert!(walk.held == Some(control) && walk.motion.is_none());
    assert_eq!(walk.camera(0.), anchor);
    // Running shortens the nudge to fit its step.
    let peak = walk.camera(if control == Control::Run { 0.04 } else { 0.06 });
    assert_eq!(peak.yaw, anchor.yaw);
    for (axis, sign) in direction.into_iter().enumerate() {
        assert!((peak.eye[axis] - anchor.eye[axis] - sign * old_reach * 1.5).abs() < 1e-9);
    }
    // Holding on mid-nudge doesn't restart it.
    play.hold(session, Some(control));
    assert_ne!(play.walk.as_mut().unwrap().camera(0.1), anchor);
    let walk = play.walk.as_mut().unwrap();
    assert_eq!(walk.camera(0.24), anchor);
    assert!(walk.bump.is_none());
    assert_eq!(walk.pose, anchor);
    assert_eq!(walk.blocked_reason(), Some(reason));
    // Keep holding: the same nudge again, once per step's time.
    let interval = if control == Control::Run { 0.12 } else { 0.24 };
    for now in [1., 2.] {
        play.hold(session, Some(control));
        let walk = play.walk.as_mut().unwrap();
        assert_eq!(walk.held, Some(control));
        assert_eq!(walk.blocked_reason(), Some(reason));
        assert_eq!((walk.player, walk.pose), (player, anchor));
        assert!(walk.motion.is_none());
        assert_eq!(walk.bump.as_ref().unwrap().interval, interval);
        assert_eq!(walk.camera(now), anchor);
        let lean = walk.camera(now + 0.04).eye;
        for (axis, sign) in direction.into_iter().enumerate() {
            assert_eq!(
                (lean[axis] - anchor.eye[axis]) * sign > 0.01,
                sign != 0.,
                "{control:?} leans {direction:?}"
            );
        }
        assert_eq!(walk.camera(now + interval + 0.01), anchor);
        assert!(walk.bump.is_none());
    }
    play.hold(session, None);
    for _ in 0..4 {
        play.hold(session, Some(control));
    }
    let walk = play.walk.as_ref().unwrap();
    assert!(walk.held.is_none() && walk.bump.is_none());
    play.command(session, control);
    let walk = play.walk.as_ref().unwrap();
    assert!(
        walk.bump.is_some(),
        "a later deliberate press gets a fresh cue"
    );
    assert_eq!(walk.player, player);
    assert_eq!(walk.pose, anchor);
    assert!(!session.unsaved() && !session.can_undo() && !session.can_redo());
}

fn open_cue_corridor(root: &Path, start: NodeId) -> Editor {
    let dungeon = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(8), Cell::new(3, 2, 0)),
            Edit::Paint(NodeId(10), Cell::new(3, 1, 0)),
            Edit::SetStart(Some(start)),
            Edit::SetExteriorWalls(false),
        ])
        .unwrap();
    editor(root, dungeon)
}

#[test]
fn a_held_run_nudges_again_and_again_at_a_missing_route() {
    let root = tempfile::tempdir().unwrap();
    let e = open_cue_corridor(root.path(), NodeId(8));
    let session = &e.session;
    let map = session.compiled();
    let mut play = playing(session, Player::launch(map, None).unwrap());
    play.command(session, Control::Run);
    let walk = play.walk.as_mut().unwrap();
    assert_eq!(walk.player.node, NodeId(10));
    assert_eq!(walk.held, Some(Control::Run));
    walk.advance(0.);
    walk.advance(1.);
    let arrived = walk.pose;

    for now in [1., 2., 3.] {
        play.hold(session, Some(Control::Run));
        let walk = play.walk.as_mut().unwrap();
        assert_eq!(walk.blocked_reason(), Some("North: no path this way"));
        assert_eq!(walk.held, Some(Control::Run));
        assert_eq!(walk.camera(now), arrived);
        assert!(walk.camera(now + 0.04).eye[2] < arrived.eye[2]);
        assert_eq!(walk.camera(now + 0.13), arrived);
        assert!(walk.bump.is_none());
    }
    play.hold(session, None);
    play.hold(session, Some(Control::Run));
    let walk = play.walk.as_ref().unwrap();
    assert!(walk.bump.is_none() && walk.motion.is_none());
    assert_eq!(walk.player.node, NodeId(10));
    assert_eq!(walk.pose, arrived);
}

#[test]
fn back_never_takes_over_a_held_forward_or_the_other_way_round() {
    let root = tempfile::tempdir().unwrap();
    let e = open_cue_corridor(root.path(), NodeId(10));
    let session = &e.session;
    let player = Player::launch(session.compiled(), None).unwrap();
    for (control, facing, other) in [
        (Control::Forward, Side::North, Control::Back),
        (Control::Back, Side::South, Control::Forward),
    ] {
        let player = Player { facing, ..player };
        let mut play = playing(session, player);
        play.command(session, control);
        let walk = play.walk.as_mut().unwrap();
        assert_eq!(walk.held, Some(control));
        walk.bump = None;
        // The other control's step is clear, so taking over would move the player.
        play.hold(session, Some(other));
        let walk = play.walk.as_ref().unwrap();
        assert!(walk.held.is_none() && walk.motion.is_none());
        assert_eq!(walk.player, player);
    }
}

#[test]
fn the_only_open_stacked_route_uses_the_walks_own_revision_until_reload() {
    use bdrpg::navigation::{LinkId, Traversal};
    use bdrpg::spatial::Elevation;
    use editor_model::Tool;

    let root = tempfile::tempdir().unwrap();
    let origin = NodeId(1);
    let lower = NodeId(2);
    let upper = NodeId(3);
    let low = LinkId::Neighbor(origin, lower);
    let high = LinkId::Neighbor(origin, upper);
    let mut e = editor(
        root.path(),
        Dungeon::default()
            .edited(&[
                Edit::Paint(origin, Cell::new(0, 0, 0)),
                Edit::Paint(lower, Cell::new(0, -1, 0)),
                Edit::Paint(upper, Cell::new(0, -1, 1)),
                Edit::SetExteriorWalls(false),
                Edit::SetStart(Some(origin)),
            ])
            .unwrap(),
    );
    let s = &mut e.session;
    assert!(matches!(
        s.compiled().traversal(low),
        Some(Traversal::Blocked(_))
    ));
    assert_eq!(s.compiled().traversal(high), Some(&Traversal::Walk));
    let start = Player::launch(s.compiled(), None).unwrap();
    let mut old = playing(s, start);
    let mut fresh = playing(s, start);

    // On the new authored revision, only the lower floor remains and its path is clear.
    s.elevation = Elevation::from_level(1);
    stroke(s, Tool::Erase, (0, -1));
    assert!(s.map().dungeon().floors().contains_key(&lower));
    assert!(!s.map().dungeon().floors().contains_key(&upper));
    assert_eq!(s.compiled().traversal(low), Some(&Traversal::Walk));
    assert_eq!(s.compiled().traversal(high), None);
    let document = s.map().dungeon().clone();
    let revision = s.revision();
    let history = (s.can_undo(), s.can_redo(), s.unsaved());
    old.sync(s);
    fresh.sync(s);

    // No Reload: the already running Preview still uses the clear upper route of r0.
    old.command(s, Control::Forward);
    let walk = old.walk.as_ref().unwrap();
    assert_eq!(walk.revision, 0);
    assert_eq!(walk.player.node, upper);
    assert_eq!(walk.motion.as_ref().unwrap().link, Some(high));
    assert!(walk.blocked.is_none() && walk.bump.is_none());

    // Reload explicitly adopts the edited revision before the fresh step.
    fresh.walk.as_mut().unwrap().reload(s);
    fresh.command(s, Control::Forward);
    let walk = fresh.walk.as_ref().unwrap();
    assert_eq!(walk.revision, revision);
    assert_eq!(walk.player.node, lower);
    assert_eq!(walk.motion.as_ref().unwrap().link, Some(low));
    assert!(walk.blocked.is_none() && walk.bump.is_none());
    assert_eq!(s.map().dungeon(), &document);
    assert_eq!(s.revision(), revision);
    assert_eq!((s.can_undo(), s.can_redo(), s.unsaved()), history);
}

fn ambiguous_routes_room() -> Dungeon {
    use bdrpg::metrics::Dimensions;
    let origin = NodeId(1);
    Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                body_height_mm: 500,
                eye_mm: 400,
                ..Dimensions::default()
            }),
            Edit::Paint(origin, Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(100), Cell::new(0, -1, -4)),
            Edit::Paint(NodeId(2), Cell::new(0, -1, 4)),
            Edit::SetExteriorWalls(false),
            Edit::SetStart(Some(origin)),
        ])
        .unwrap()
}

#[test]
fn ambiguous_route_hint_stays_on_the_walk_revision_without_offering_a_target() {
    use bdrpg::spatial::Elevation;
    use editor_model::Tool;

    let root = tempfile::tempdir().unwrap();
    let origin = NodeId(1);
    let map = ambiguous_routes_room();
    let mut h = harness(editor(root.path(), map.clone()));
    let manifest = root.path().join("project.json");
    let saved = std::fs::read(&manifest).unwrap();
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    let high = "Tile Space #2 at Elevation 0.40: physically clear";
    let low = "Tile Space #100 at Elevation -0.40: physically clear";
    let label = "Routes (2) · North: multiple routes this way";
    h.get_by_label(label).focus();
    h.run();
    assert!(h.get_by_label(label).is_focused());
    h.key_press(Key::Space);
    h.run();
    assert!(visible(&h, high));
    assert!(visible(&h, low));
    assert!(h
        .query_by_label("Physical status on walking revision r0:")
        .is_some());
    assert_eq!(h.state().session.map().dungeon(), &map);
    assert_eq!(h.state().play.walk.as_ref().unwrap().player.node, origin);

    h.key_press(Key::Escape);
    h.run();
    h.get_by_label("Pause").click();
    h.run();
    assert!(h
        .get_by_label("Show blocker")
        .accesskit_node()
        .is_disabled());
    let paused_label = format!("{label} · Select a Tile Space in Outliner.");
    let right = egui::Id::new("right");
    let mut column = egui::containers::panel::PanelState::load(&h.ctx, right).unwrap();
    column.outer_rect.min.x = column.outer_rect.max.x - 170.;
    h.ctx.data_mut(|d| d.insert_persisted(right, column));
    h.run();
    let dock = egui::containers::panel::PanelState::load(&h.ctx, "preview_playing".into())
        .unwrap()
        .outer_rect;
    assert!(dock.contains_rect(h.get_by_label(&paused_label).rect()));
    h.get_by_label(&paused_label).click();
    h.run();
    assert!(visible(&h, high) && visible(&h, low));
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(
        h.state().canvas.inspection.current(&h.state().session),
        None
    );

    // Edit one candidate on the open map. The paused walk explains its own
    // unchanged revision, not a different set borrowed from the open map.
    let s = &mut h.state_mut().session;
    s.elevation = Elevation::from_level(4);
    stroke(s, Tool::Erase, (0, -1));
    assert!(!s.map().dungeon().floors().contains_key(&NodeId(2)));
    let updated = s.map().dungeon().clone();
    let revision = s.revision();
    let history = (s.can_undo(), s.can_redo(), s.unsaved());
    h.run();
    h.get_by_label(&paused_label);
    assert_eq!(h.state().play.walk.as_ref().unwrap().revision, 0);
    assert!(h
        .get_by_label("Show blocker")
        .accesskit_node()
        .is_disabled());
    h.get_by_label(&paused_label).click();
    h.run();
    assert!(visible(&h, high) && visible(&h, low));
    h.key_press(Key::Escape);
    h.run();

    // Reload drops the old refusal instead of attaching it to a new revision.
    h.get_by_label("Reload").click();
    h.run();
    assert!(h.query_by_label(label).is_none());
    assert!(h.query_by_label(&paused_label).is_none());
    assert!(h.state().play.walk.as_ref().unwrap().blocked.is_none());
    assert_eq!(h.state().play.walk.as_ref().unwrap().revision, revision);
    h.key_press(Key::ArrowUp);
    h.run();
    let e = h.state();
    assert_eq!(e.play.walk.as_ref().unwrap().player.node, NodeId(100));
    assert!(e.play.walk.as_ref().unwrap().blocked.is_none());
    assert_eq!(e.canvas.inspection.current(&e.session), None);
    assert_eq!(e.session.map().dungeon(), &updated);
    assert_eq!(e.session.revision(), revision);
    assert_eq!(
        (
            e.session.can_undo(),
            e.session.can_redo(),
            e.session.unsaved()
        ),
        history
    );
    assert_eq!(std::fs::read(&manifest).unwrap(), saved);
}

#[test]
fn routes_popup_owns_split_and_batched_map_dismissal_and_recovers() {
    use editor_model::Tool;
    use egui::Event::{PointerMoved, WindowFocused};

    let root = tempfile::tempdir().unwrap();
    let dungeon = ambiguous_routes_room();
    let mut e = editor(root.path(), dungeon.clone());
    e.canvas.selecting.begin_marquee(e.session.map_id(), (0, 0));
    let _ = e.canvas.selecting.finish_marquee(&e.session);
    let selection = e.canvas.selecting.selection(e.session.map_id()).unwrap();
    assert!(e.session.copy(&selection));
    e.session.tool = Tool::Floor;
    let before = e.session.clipboard().cloned();
    let mut h = harness_at(e, 1.);
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    let label = "Routes (2) · North: multiple routes this way";
    let open = |h: &mut Harness<'_, Editor>| {
        h.get_by_label(label).click();
        h.run();
        assert!(super::Playback::routes_menu_open(&h.ctx));
    };
    let unchanged = |h: &Harness<'_, Editor>| {
        let e = h.state();
        assert_eq!(e.session.map().dungeon(), &dungeon);
        assert_eq!(e.session.revision(), 0);
        assert_eq!(e.session.clipboard(), before.as_ref());
        assert_eq!(
            e.canvas.selecting.selection(e.session.map_id()),
            Some(selection)
        );
        assert!(!e.session.can_undo() && !e.session.can_redo() && !e.session.unsaved());
        assert!(e.session.stroke().is_none());
        assert_eq!(e.play.walk.as_ref().unwrap().player.node, NodeId(1));
    };
    let (frame, view) = h.state().canvas.drawn.unwrap();
    let map_at = view.to_screen(frame, egui::pos2(0.5, 1.5));
    assert!(frame.contains(map_at));
    for split in [true, false] {
        open(&mut h);
        let area = h.ctx.read_response(super::routes_popup()).unwrap().rect;
        assert!(!area.contains(map_at));
        let events = [
            PointerMoved(map_at),
            native::primary(map_at, true),
            native::primary(map_at, false),
        ];
        if split {
            h.input_mut().events.extend_from_slice(&events[..2]);
            h.run();
            unchanged(&h);
            h.input_mut().events.push(events[2].clone());
        } else {
            h.input_mut().events.extend(events);
        }
        h.run();
        assert!(!super::Playback::routes_menu_open(&h.ctx));
        unchanged(&h);
        h.run(); // Retire the old popup area before the next deliberate action.
    }

    // A Routes press followed by a release over the map in one aggregate
    // pass is not an activation or an authoring gesture.
    let button_at = h.get_by_label(label).rect().center();
    h.input_mut().events.extend([
        PointerMoved(button_at),
        native::primary(button_at, true),
        PointerMoved(map_at),
        native::primary(map_at, false),
    ]);
    h.run();
    assert!(!super::Playback::routes_menu_open(&h.ctx));
    unchanged(&h);

    // Conversely, a press on an unrelated status label followed by a
    // release or final pointer position on Routes is not its own click.
    let status = h.get_by_label("Tile Space #1 · North · r0").rect().center();
    assert_ne!(status, button_at);
    for release_at in [button_at, status] {
        h.input_mut().events.extend([
            PointerMoved(status),
            native::primary(status, true),
            PointerMoved(release_at),
            native::primary(release_at, false),
            PointerMoved(button_at),
        ]);
        h.run();
        assert!(!super::Playback::routes_menu_open(&h.ctx));
        unchanged(&h);
    }

    open(&mut h);
    h.input_mut().focused = false;
    h.input_mut().events.push(WindowFocused(false));
    h.run();
    assert!(!super::Playback::routes_menu_open(&h.ctx));
    h.input_mut().focused = true;
    h.input_mut().events.push(WindowFocused(true));
    h.run();
    unchanged(&h);

    // A deliberate non-Preview shortcut can ask for another modal. The
    // read-only Routes popup must retire before the picker owns input.
    open(&mut h);
    h.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, Key::S);
    h.run();
    assert!(matches!(
        h.state().dialog,
        Some(crate::dialogs::Dialog::ChooseFolder(
            crate::dialogs::Purpose::SaveAs
        ))
    ));
    assert!(!super::Playback::routes_menu_open(&h.ctx));
    unchanged(&h);
    h.state_mut().dialog = None;
    h.run();

    // A fresh valid map click after dismissal really can author one floor.
    h.input_mut().events.extend([
        PointerMoved(map_at),
        native::primary(map_at, true),
        native::primary(map_at, false),
    ]);
    h.run();
    let e = h.state();
    assert_eq!(e.session.revision(), 1);
    assert!(e.session.can_undo());
    assert_eq!(
        e.session.map().dungeon().floors().len(),
        dungeon.floors().len() + 1
    );
    assert_eq!(e.session.clipboard(), before.as_ref());
    // The popup is still tied to the old walking snapshot until an actual
    // map or project transition (even if IDs and revisions are reused).
    open(&mut h);
    assert!(h.state_mut().session.open_map(bdrpg::project::MapId(2)));
    h.run();
    assert!(!h.state().play.active());
    assert!(!super::Playback::routes_menu_open(&h.ctx));
    assert!(h.query_by_label(label).is_none());
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    open(&mut h);
    let replacement = tempfile::tempdir().unwrap();
    let e = editor(replacement.path(), dungeon);
    h.state_mut().replace_session(e.session);
    h.run();
    assert!(!h.state().play.active());
    assert!(!super::Playback::routes_menu_open(&h.ctx));
    assert!(h.query_by_label(label).is_none());
}

#[test]
fn routes_popup_displays_mixed_contacts_and_keyboard_scrolls_all_blocked_candidates() {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind};
    use bdrpg::layout::SurfaceRef;
    use bdrpg::metrics::Dimensions;
    use bdrpg::navigation::{LinkId, Obstruction, Traversal};
    use bdrpg::spatial::Elevation;

    let root = tempfile::tempdir().unwrap();
    let map = ambiguous_routes_room()
        .edited(&[Edit::Paint(NodeId(101), Cell::new(0, -1, -3))])
        .unwrap();
    let mut h = harness(editor(root.path(), map.clone()));
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    h.get_by_label("Routes (3) · North: multiple routes this way")
        .click();
    h.run();
    for row in [
        "Tile Space #2 at Elevation 0.40: physically clear",
        "Tile Space #100 at Elevation -0.40: blocked by Tile Space #101",
        "Tile Space #101 at Elevation -0.30: physically clear",
    ] {
        assert!(visible(&h, row), "{row}");
    }
    assert_eq!(h.state().session.map().dungeon(), &map);
    assert_eq!(h.state().session.revision(), 0);

    // All 25 exact ordinary Neighbor routes are blocked by the actual
    // compiled contacts; this list cannot fit in a tooltip or narrow dock.
    let origin = NodeId(1);
    let mut edits = vec![
        Edit::SetDimensions(Dimensions {
            // The highest destination is 1.525 m, giving a 1.925 m lintel.
            // A level head clears it, but taller lifts still meet the door;
            // lower routes instead enter the densely stacked floor slabs.
            door_height_mm: 400,
            ..Dimensions::default()
        }),
        Edit::Paint(origin, Cell::new(0, 0, 0)),
    ];
    // No shared base-level floor: a higher nearby floor across the door
    // is a step destination, not a cap. Keep 25 ordered destinations.
    for (i, level) in (-59..=61).step_by(5).enumerate() {
        edits.push(Edit::Paint(
            NodeId(i as u64 + 2),
            Cell {
                x: 0,
                z: -1,
                level: Elevation::from_tenths(level).unwrap(),
            },
        ));
    }
    edits.extend([
        Edit::SetStart(Some(origin)),
        Edit::SetBoundary(
            origin,
            Side::North,
            Boundary {
                id: BoundaryId(1),
                kind: BoundaryKind::Door,
            },
        ),
    ]);
    let map = Dungeon::default().edited(&edits).unwrap();
    let compiled = map.compile();
    let expected: Vec<_> = (-59..=61)
        .step_by(5)
        .enumerate()
        .map(|(i, level)| {
            let id = i as u64 + 2;
            let status = match compiled.traversal(LinkId::Neighbor(origin, NodeId(id))) {
                Some(Traversal::Blocked(Obstruction::AuthoredBoundary(edge, boundary))) => {
                    assert_eq!(*edge, Cell::new(0, 0, 0).edge(Side::North));
                    assert_eq!(*boundary, BoundaryId(1));
                    "Door #1".into()
                }
                Some(Traversal::Blocked(Obstruction::Surface(SurfaceRef::Floor(blocker)))) => {
                    format!("Tile Space #{}", blocker.0)
                }
                other => panic!("candidate {id} must have a known compiled blocker, got {other:?}"),
            };
            format!(
                "Tile Space #{id} at Elevation {:.2}: blocked by {status}",
                f64::from(level) / 100.,
            )
        })
        .collect();
    assert!(
        expected
            .iter()
            .any(|row| row.ends_with("blocked by Door #1")),
        "a real door contact must remain in the long list"
    );
    assert!(
        expected
            .iter()
            .any(|row| row.contains("blocked by Tile Space #")),
        "a real floor contact must remain in the long list"
    );
    let dir = tempfile::tempdir().unwrap();
    let mut h = harness(editor(dir.path(), map.clone()));
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    let label = "Routes (25) · North: multiple routes this way";
    let rows = {
        let walk = h.state().play.walk.as_ref().unwrap();
        walk.blocked
            .as_ref()
            .unwrap()
            .route_details(&walk.compiled)
            .unwrap()
    };
    assert_eq!(rows.len(), 25);
    assert_eq!(rows, expected);
    h.get_by_label(label).focus();
    h.run();
    assert!(h.get_by_label(label).is_focused());
    h.key_press(Key::Enter);
    h.run();
    assert!(visible(&h, &rows[0]));
    assert!(!visible(&h, &rows[24]));
    let scroll_state = |h: &Harness<'_, Editor>| {
        h.ctx
            .data(|d| {
                d.get_temp::<(f32, f32, egui::Rect, egui::Rect)>(
                    super::routes_popup().with("scroll-observation"),
                )
            })
            .expect("actual Routes scroll area")
    };
    let row_shapes = |h: &Harness<'_, Editor>, row: &str| {
        h.output()
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == row => {
                    Some((t.galley.elided, s.clip_rect, t.visual_bounding_rect()))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let mut seen = std::collections::BTreeSet::new();
    let mut history = vec![scroll_state(&h)];
    for _ in 0..20 {
        seen.extend((0..rows.len()).filter(|&i| visible(&h, &rows[i])));
        if visible(&h, &rows[24]) {
            break;
        }
        let before = scroll_state(&h);
        h.key_press(Key::PageDown);
        h.run();
        assert!(super::Playback::routes_menu_open(&h.ctx));
        let next = scroll_state(&h);
        history.push(next);
        assert!(
            next.0 > before.0 || visible(&h, &rows[24]),
            "Page Down did not expose more routes: before {before:?}, after {next:?}; visible {seen:?}; states {history:?}; last row {:?}",
            row_shapes(&h, &rows[24])
        );
    }
    seen.extend((0..rows.len()).filter(|&i| visible(&h, &rows[i])));
    assert!(
        visible(&h, &rows[24]),
        "last route clipped: visible {seen:?}; states {history:?}; last row {:?}",
        row_shapes(&h, &rows[24])
    );
    assert_eq!(
        seen,
        (0..rows.len()).collect::<std::collections::BTreeSet<_>>()
    );
    assert!(!visible(&h, &rows[0]));
    for _ in 0..20 {
        if visible(&h, &rows[0]) {
            break;
        }
        let before = scroll_state(&h);
        h.key_press(Key::PageUp);
        h.run();
        let next = scroll_state(&h);
        assert!(
            next.0 < before.0 || visible(&h, &rows[0]),
            "Page Up did not expose earlier routes: before {before:?}, after {next:?}"
        );
    }
    assert!(visible(&h, &rows[0]));
    let at = h.get_by_label(&rows[0]).rect().center();
    for _ in 0..20 {
        if visible(&h, &rows[24]) {
            break;
        }
        h.input_mut().events.extend([
            egui::Event::PointerMoved(at),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0., -120.),
                modifiers: egui::Modifiers::NONE,
                phase: egui::TouchPhase::Move,
            },
        ]);
        h.run();
    }
    assert!(visible(&h, &rows[24]));
    h.key_press(Key::Escape);
    h.run();
    assert!(!super::Playback::routes_menu_open(&h.ctx));
    h.run(); // Retire the closing pass's old Area before a fresh click.
    h.get_by_label(label).click();
    h.run();
    assert!(
        visible(&h, &rows[0]),
        "a fresh disclosure starts at its first row"
    );
    // A quick page followed immediately by Escape does not carry any
    // previous offset into the fresh disclosure. Advance only one frame.
    h.key_press(Key::PageDown);
    h.step();
    h.key_press(Key::Escape);
    h.step();
    assert!(!super::Playback::routes_menu_open(&h.ctx));
    h.step();
    h.get_by_label(label).click();
    h.run();
    assert!(visible(&h, &rows[0]));
    assert!(!visible(&h, &rows[24]));
    h.key_press(Key::Escape);
    h.run();
    assert!(!super::Playback::routes_menu_open(&h.ctx));
    h.key_press(Key::ArrowRight);
    h.run();
    let e = h.state();
    assert_eq!(e.play.walk.as_ref().unwrap().player.facing, Side::East);
    assert!(e.play.walk.as_ref().unwrap().blocked.is_none());
    assert!(h.query_by_label(label).is_none());
    assert_eq!(e.session.map().dungeon(), &map);
    assert_eq!(e.session.revision(), 0);
    assert!(!e.session.can_undo() && !e.session.can_redo() && !e.session.unsaved());
}

#[test]
fn blocked_ambiguous_and_out_of_range_steps_repeat_their_nudge() {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind};
    use bdrpg::metrics::Dimensions;
    use bdrpg::navigation::{LinkId, Traversal};

    let root = tempfile::tempdir().unwrap();
    let north = |id, level| Edit::Paint(NodeId(id), Cell::new(0, -1, level));
    for (edits, reason) in [
        (
            vec![
                // Both are nearby destinations but neither shares the
                // origin's base, so neither caps this short doorway.
                north(2, 1),
                north(3, 2),
                Edit::SetDimensions(Dimensions {
                    door_height_mm: 100,
                    ..Dimensions::default()
                }),
                Edit::SetBoundary(
                    NodeId(1),
                    Side::North,
                    Boundary {
                        id: BoundaryId(1),
                        kind: BoundaryKind::Door,
                    },
                ),
            ],
            "multiple routes this way",
        ),
        (vec![north(2, 8)], "elevation difference exceeds step limit"),
    ] {
        let mut all = vec![
            Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
            Edit::SetStart(Some(NodeId(1))),
            Edit::SetExteriorWalls(false),
        ];
        all.extend(edits);
        let dir = tempfile::tempdir_in(root.path()).unwrap();
        let e = editor(dir.path(), Dungeon::default().edited(&all).unwrap());
        if reason == "multiple routes this way" {
            for target in [NodeId(2), NodeId(3)] {
                assert!(matches!(
                    e.session
                        .compiled()
                        .traversal(LinkId::Neighbor(NodeId(1), target)),
                    Some(Traversal::Blocked(_))
                ));
            }
        }
        for (control, facing) in [
            (Control::Forward, Side::North),
            (Control::Run, Side::North),
            (Control::Back, Side::South),
        ] {
            assert_refusal_cue(
                &e.session,
                control,
                facing,
                &format!("North: {reason}"),
                [0., 0., -1.],
                0.06,
            );
        }
    }
}

#[test]
fn holding_into_a_confirmed_wall_repeats_at_walk_or_run_cadence() {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind};

    let root = tempfile::tempdir().unwrap();
    for interior in [true, false] {
        let start = if interior { NodeId(8) } else { NodeId(10) };
        let edits = [
            Edit::Paint(NodeId(8), Cell::new(3, 2, 0)),
            Edit::Paint(NodeId(10), Cell::new(3, 1, 0)),
            Edit::SetExteriorWalls(!interior),
            Edit::SetStart(Some(start)),
            Edit::SetBoundary(
                start,
                Side::North,
                Boundary {
                    id: BoundaryId(7),
                    kind: BoundaryKind::Wall,
                },
            ),
        ];
        let dir = tempfile::tempdir_in(root.path()).unwrap();
        let map = Dungeon::default().edited(&edits).unwrap();
        let map = if interior {
            map
        } else {
            crate::preview::scene::enclosed_fixture(map)
        };
        let e = editor(dir.path(), map);
        let session = &e.session;
        let player = Player::launch(session.compiled(), None).unwrap();
        let reason = "North: blocked by Wall #7";
        for (control, interval) in [(Control::Forward, 0.24), (Control::Run, 0.12)] {
            let mut play = playing(session, player);
            let anchor = play.walk.as_ref().unwrap().pose;
            play.command(session, control);
            for now in [0., 1., 2.] {
                play.hold(session, Some(control));
                let walk = play.walk.as_mut().unwrap();
                assert_eq!(walk.held, Some(control));
                assert_eq!(walk.blocked_reason(), Some(reason));
                assert_eq!(walk.bump.as_ref().unwrap().interval, interval);
                assert_eq!(walk.player, player);
                assert!(walk.motion.is_none());
                assert_eq!(walk.camera(now), anchor);
                assert!(walk.camera(now + 0.04).eye[2] < anchor.eye[2]);
                assert_eq!(walk.camera(now + interval + 0.01), anchor);
                assert!(walk.bump.is_none());
            }
            play.hold(session, None);
            play.hold(session, Some(control));
            let walk = play.walk.as_ref().unwrap();
            assert!(walk.held.is_none() && walk.bump.is_none());
            assert_eq!(walk.player, player);
            assert_eq!(walk.pose, anchor);
            assert!(!session.unsaved() && !session.can_undo() && !session.can_redo());
        }
    }
}

#[test]
fn blocked_steps_pulse_toward_the_attempt_in_each_cardinal_direction() {
    use bdrpg::metrics::Dimensions;
    let root = tempfile::tempdir().unwrap();
    let defaults = Dimensions::default();
    for (dims, old_reach) in [
        (defaults, 0.06),
        (
            Dimensions {
                cell_mm: 3000,
                ..defaults
            },
            0.06,
        ),
        (
            Dimensions {
                cell_mm: 1000,
                door_width_mm: 600,
                ..defaults
            },
            0.03,
        ),
        (
            Dimensions {
                body_width_mm: 100,
                ..defaults
            },
            0.025,
        ),
    ] {
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::SetStart(Some(NodeId(1))),
                Edit::SetExteriorWalls(false),
                Edit::SetDimensions(dims),
            ])
            .unwrap();
        let dir = tempfile::tempdir_in(root.path()).unwrap();
        let e = editor(dir.path(), dungeon);
        for (attempt, opposite, direction) in [
            (Side::North, Side::South, [0., 0., -1.]),
            (Side::South, Side::North, [0., 0., 1.]),
            (Side::East, Side::West, [1., 0., 0.]),
            (Side::West, Side::East, [-1., 0., 0.]),
        ] {
            let reason = format!("{attempt:?}: no path this way");
            for (control, facing) in [
                (Control::Forward, attempt),
                (Control::Run, attempt),
                (Control::Back, opposite),
            ] {
                assert_refusal_cue(&e.session, control, facing, &reason, direction, old_reach);
            }
        }
    }
}

#[test]
fn forward_door_refusal_keeps_its_identity_and_pulses() {
    use bdrpg::{
        dungeon::{Boundary, BoundaryId, BoundaryKind},
        metrics::Dimensions,
    };
    let root = tempfile::tempdir().unwrap();
    let first = NodeId(1);
    let dungeon = Dungeon::default()
        .edited(&[
            Edit::Paint(first, Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(2), Cell::new(0, -1, 0)),
            Edit::SetBoundary(
                first,
                Side::North,
                Boundary {
                    id: BoundaryId(7),
                    kind: BoundaryKind::Door,
                },
            ),
            Edit::SetStart(Some(first)),
            Edit::SetDimensions(Dimensions {
                door_height_mm: 1799,
                ..Dimensions::default()
            }),
        ])
        .unwrap();
    let e = editor(root.path(), dungeon);
    assert_refusal_cue(
        &e.session,
        Control::Forward,
        Side::North,
        "North: blocked by Door #7",
        [0., 0., -1.],
        0.06,
    );
    assert_refusal_cue(
        &e.session,
        Control::Back,
        Side::South,
        "North: blocked by Door #7",
        [0., 0., -1.],
        0.06,
    );
}

#[test]
fn a_turn_clears_blocked_feedback_and_paused_input_does_not_cue() {
    let root = tempfile::tempdir().unwrap();
    let e = open_cue_corridor(root.path(), NodeId(8));
    let session = &e.session;
    let player = Player::launch(session.compiled(), None).unwrap();
    let mut play = playing(session, player);
    play.command(session, Control::Back);
    let walk = play.walk.as_ref().unwrap();
    assert_eq!(walk.blocked_reason(), Some("South: no path this way"));
    assert!(walk.bump.is_some());
    play.command(session, Control::Right);
    let walk = play.walk.as_ref().unwrap();
    assert!(walk.bump.is_none() && walk.blocked.is_none());
    let turned = walk.player;
    assert_eq!(turned.node, player.node);
    assert_eq!(turned.facing, Side::East);
    play.pause();
    play.command(session, Control::Run);
    let walk = play.walk.as_ref().unwrap();
    assert_eq!(walk.player, turned);
    assert!(walk.blocked.is_none());
    assert!(walk.bump.is_none());
}

#[test]
fn stale_preview_anchor_does_not_pulse() {
    let root = tempfile::tempdir().unwrap();
    let e = open_cue_corridor(root.path(), NodeId(10));
    let session = &e.session;
    for control in [Control::Forward, Control::Run, Control::Back] {
        let mut play = playing(session, Player::launch(session.compiled(), None).unwrap());
        let walk = play.walk.as_mut().unwrap();
        let anchor = walk.pose;
        walk.player.node = NodeId(999);
        walk.held = Some(control);
        for _ in 0..3 {
            play.hold(session, Some(control));
            let walk = play.walk.as_ref().unwrap();
            assert_eq!(walk.blocked_reason(), Some("Restart Preview"));
            assert!(walk.bump.is_none() && walk.held.is_none());
            assert_eq!(walk.pose, anchor);
        }
    }
}

mod commands;
mod geometry;
mod native;
