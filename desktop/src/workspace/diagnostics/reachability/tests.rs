use super::super::tests::{app, App};
use super::*;
use crate::canvas::MapMode;
use crate::preview::Command;
use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, Transition, TransitionId, TransitionKind,
};
use bdrpg::layout::SurfaceRef;
use bdrpg::navigation::Obstruction;
use bdrpg::spatial::{Cell, Elevation, Side};
use editor_model::{CellRect, Filter, Levels, Selection, Tool};
use egui::accesskit::Role;
use egui::{pos2, vec2, Event, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use std::sync::mpsc;
use std::time::Instant;

const START: NodeId = NodeId(1);
const LOWER: NodeId = NodeId(3);
const UPPER: NodeId = NodeId(4);
const BLOCKED: NodeId = NodeId(5);

// The same horizontal position belongs to two distinct Tile Spaces. The portal
// reaches only its exact upper destination; an adjacent room is blocked by a wall.
fn rooms() -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::Paint(START, Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(2), Cell::new(1, 0, 0)),
            Edit::Paint(
                LOWER,
                Cell {
                    x: 5,
                    z: -1,
                    level: Elevation::from_tenths(-3).unwrap(),
                },
            ),
            Edit::Paint(
                UPPER,
                Cell {
                    x: 5,
                    z: -1,
                    level: Elevation::from_tenths(81).unwrap(),
                },
            ),
            Edit::Paint(BLOCKED, Cell::new(0, 1, 0)),
            Edit::SetBoundary(
                START,
                Side::South,
                Boundary {
                    id: BoundaryId(1),
                    kind: BoundaryKind::Wall,
                },
            ),
            Edit::SetStart(Some(START)),
            Edit::AddTransition(Transition {
                id: TransitionId(1),
                from: START,
                to: UPPER,
                kind: TransitionKind::Portal,
            }),
        ])
        .unwrap()
}

fn report(h: &App) -> &Rows {
    match &h.state().reachability.outcome {
        Some(Outcome::Report(rows)) => rows,
        other => panic!("expected a completed report, got {other:?}"),
    }
}

fn wait_for_idle(h: &mut App) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !h.state().reachability.ready() {
        assert!(
            Instant::now() < deadline,
            "reachability worker did not finish"
        );
        h.step();
        thread::sleep(Duration::from_millis(1));
    }
    h.run();
}

fn request(h: &mut App) {
    h.run();
    assert!(!h
        .get_by_role_and_label(Role::Button, "Analyze reachability")
        .accesskit_node()
        .is_disabled());
    h.get_by_role_and_label(Role::Button, "Analyze reachability")
        .click();
    h.step();
    wait_for_idle(h);
}

fn reveal(h: &mut App, label: &str) {
    // The result uses virtual rows. Exercise the actual scrolling entrypoint
    // at short dock heights rather than calling select on an off-screen ID.
    for direction in [-1., 1.] {
        for _ in 0..8 {
            if let Some(node) = h.query_by_label(label) {
                node.scroll_to_me();
                h.run_steps(5);
                return;
            }
            let panel = egui::containers::panel::PanelState::load(&h.ctx, "right".into())
                .unwrap()
                .outer_rect;
            h.input_mut().events.extend([
                Event::PointerMoved(panel.center_bottom() - vec2(0., 12.)),
                Event::MouseWheel {
                    phase: egui::TouchPhase::Move,
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0., 84. * direction),
                    modifiers: Modifiers::NONE,
                },
            ]);
            h.run_steps(12);
        }
    }
    panic!("reachability label {label:?} was not reachable");
}

fn check_problem_set(h: &App) {
    let rows = report(h);
    assert_eq!(rows.start, START);
    assert_eq!(rows.reachable, 3);
    assert_eq!(rows.unreachable, vec![LOWER, BLOCKED]);
    assert_eq!(rows.no_way_back, vec![UPPER]);
}

#[test]
fn routed_report_lists_exact_stacked_and_blocked_tiles_and_frames_without_authoring() {
    for size in [vec2(1280., 720.), vec2(1366., 768.)] {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = app(&root, rooms(), size, scale);
            let e = h.state_mut();
            // Nonempty Undo and Redo make accidental edits, history clears, or
            // resetting the current route distinguishable from a clean no-op.
            assert!(e.session.set_start_facing(START, Side::East).unwrap());
            assert!(e.session.set_start_facing(START, Side::West).unwrap());
            assert!(e.session.undo());
            e.session.elevation = Elevation::from_level(0);
            assert!(e.session.copy(&Selection {
                area: CellRect::spanning((0, 0), (1, 0)),
                levels: Levels::Active,
                filter: Filter::default(),
            }));
            assert!(e.session.rotate_clipboard());
            e.session.elevation = Elevation::from_tenths(13).unwrap();
            e.session.tool = Tool::Door;
            e.canvas.diagnostics.show_links = true;
            e.canvas.diagnostics.show_markers = false;
            let before = e.session.map().dungeon().clone();
            let compiled = e.session.compiled().clone();
            let revision = e.session.revision();
            let depth = e.session.map().retained_undo_depth();
            let copy = e.session.clipboard().unwrap().clone();
            let orientation = e.session.orientation();
            let saved = std::fs::read(root.path().join("project.json")).unwrap();
            e.play.run(&e.session, None, Command::Play);
            e.play.run(&e.session, None, Command::Pause);
            h.run();

            let actor = format!("Tile Space #1 · East · r{revision}");
            h.get_by_label(&actor);
            assert!(h.state().reachability.outcome.is_none());
            assert!(h.state().reachability.ready());
            let check_read_only = |h: &App| {
                let e = h.state();
                assert_eq!(e.session.map().dungeon(), &before);
                assert_eq!(e.session.compiled(), &compiled);
                assert_eq!(e.session.revision(), revision);
                assert_eq!(e.session.map().retained_undo_depth(), depth);
                assert!(e.session.unsaved() && e.session.can_undo() && e.session.can_redo());
                assert_eq!(e.session.clipboard(), Some(&copy));
                assert_eq!(e.session.orientation(), orientation);
                assert_eq!(e.session.tool, Tool::Door);
                assert_eq!(e.session.elevation, Elevation::from_tenths(13).unwrap());
                assert_eq!(e.canvas.mode(), MapMode::Pencil);
                assert!(e.play.active() && !e.play.running(&e.session));
                assert!(e.canvas.diagnostics.show_links && !e.canvas.diagnostics.show_markers);
                assert!(e.session.stroke().is_none());
                h.get_by_label(&actor);
                assert_eq!(
                    std::fs::read(root.path().join("project.json")).unwrap(),
                    saved
                );
            };

            request(&mut h);
            check_problem_set(&h);
            check_read_only(&h);
            for label in ["Reachable: 3 of 5", "Unreachable: 2", "No way back: 1"] {
                reveal(&mut h, label);
            }
            for (label, id, xz) in [
                (
                    "Unreachable: Tile Space #3 · (5, -1) · elev. -0.03",
                    LOWER,
                    vec2(5.5, -0.5),
                ),
                (
                    "Unreachable: Tile Space #5 · (0, 1) · elev. 0",
                    BLOCKED,
                    vec2(0.5, 1.5),
                ),
                (
                    "No way back: Tile Space #4 · (5, -1) · elev. 0.81",
                    UPPER,
                    vec2(5.5, -0.5),
                ),
            ] {
                reveal(&mut h, label);
                h.get_by_role_and_label(Role::Button, label).click();
                h.run();
                let e = h.state();
                assert!(e.inventory.is_some(), "{size:?}, {scale}×, {label}");
                assert_eq!(
                    e.canvas.inspection.current(&e.session),
                    Some(Target::Tile(id))
                );
                assert_eq!(e.canvas.drawn.unwrap().1.center, xz);
                check_read_only(&h);
            }
            // The usual Problems pane and overlays are still reachable.
            h.get_by_role_and_label(Role::Button, "Problems").click();
            h.run();
            assert!(!h.state().reachability.visible());
            h.get_by_role(Role::ComboBox);
            h.get_by_label("Overlays");
            check_read_only(&h);
        }
    }
}

#[test]
fn missing_or_blocked_start_is_not_a_valid_empty_problem_list() {
    let clear = Dungeon::default()
        .edited(&[
            Edit::Paint(START, Cell::new(0, 0, 0)),
            Edit::SetStart(Some(START)),
        ])
        .unwrap();
    let covered = clear
        .edited(&[Edit::Paint(NodeId(9), Cell::new(0, 0, 7))])
        .unwrap();
    let missing = clear.edited(&[Edit::SetStart(None)]).unwrap();
    for (map, error, label) in [
        (
            missing,
            FollowError::MissingStart,
            "Cannot analyze: missing Start.",
        ),
        (
            covered,
            FollowError::Blocked(Obstruction::Surface(SurfaceRef::Floor(NodeId(9)))),
            "Cannot analyze: Start blocked by Tile Space #9.",
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut h = app(&root, map, vec2(1366., 768.), 1.);
        request(&mut h);
        assert!(matches!(
            h.state().reachability.outcome,
            Some(Outcome::InvalidStart(actual)) if actual == error
        ));
        reveal(&mut h, label);
        assert!(h.state().reachability.ready());
        assert_eq!(h.state().session.revision(), 0);
    }
    let root = tempfile::tempdir().unwrap();
    let mut h = app(&root, clear, vec2(1366., 768.), 1.);
    request(&mut h);
    let rows = report(&h);
    assert_eq!(rows.start, START);
    assert_eq!(rows.reachable, 1);
    assert!(rows.unreachable.is_empty() && rows.no_way_back.is_empty());
    for label in ["Reachable: 1 of 1", "Unreachable: 0", "No way back: 0"] {
        reveal(&mut h, label);
    }
}

fn absent(h: &App) {
    let state = &h.state().reachability;
    assert!(state.source.is_none());
    assert!(state.outcome.is_none());
    assert!(state.ready());
}

#[test]
fn edits_undo_redo_and_map_switch_invalidate_even_when_the_revision_number_returns() {
    let root = tempfile::tempdir().unwrap();
    let mut h = app(&root, rooms(), vec2(1366., 768.), 1.5);
    request(&mut h);
    check_problem_set(&h);
    assert!(h.state_mut().session.set_start(NodeId(2)).unwrap());
    // Stale rows cannot drive inspection between refreshes either: the
    // former result still exists until the next workspace pass.
    let ctx = h.ctx.clone();
    assert!(matches!(
        h.state().reachability.outcome,
        Some(Outcome::Report(_))
    ));
    assert!(!h
        .state()
        .reachability
        .contains_problem(&h.state().session, UPPER));
    select(&ctx, h.state_mut(), UPPER);
    assert!(h
        .state()
        .canvas
        .inspection
        .current(&h.state().session)
        .is_none());
    h.run();
    absent(&h);
    request(&mut h);
    assert_eq!(report(&h).start, NodeId(2));
    assert!(h.state_mut().session.undo());
    h.run();
    absent(&h);
    assert_eq!(h.state().session.revision(), 0);
    request(&mut h);
    check_problem_set(&h);
    assert!(h.state_mut().session.redo());
    h.run();
    absent(&h);
    request(&mut h);
    assert_eq!(report(&h).start, NodeId(2));
    assert!(h.state_mut().session.undo());
    h.run();
    request(&mut h);
    check_problem_set(&h);

    // Switch away and back while the right dock is hidden. No automatic rerun,
    // and no cached report even though the active map comes back at revision 0.
    h.state_mut().right_open = false;
    h.state_mut().open_from_list(MapId(2));
    h.run();
    absent(&h);
    h.state_mut().open_from_list(MapId(1));
    h.run();
    absent(&h);
    h.state_mut().right_open = true;
    h.run();
    absent(&h);
    request(&mut h);
    check_problem_set(&h);
}

#[test]
fn cancelled_worker_is_retained_and_a_replaced_same_id_project_discards_its_completion() {
    let root = tempfile::tempdir().unwrap();
    let replacement = tempfile::tempdir().unwrap();
    let mut h = app(&root, rooms(), vec2(1366., 768.), 1.);
    let old = source(&h.state().session);
    // An intentionally late successful worker, held by a channel rather than
    // relying on timing of a large map. This exercises the actual join/discard
    // path even if cancellation arrives after the analysis has finished.
    let (release, blocked) = mpsc::channel::<()>();
    let cancel = Arc::new(AtomicBool::new(false));
    let thread = thread::spawn(move || {
        blocked.recv().ok()?;
        Some(Outcome::Report(Rows {
            start: START,
            reachable: 3,
            unreachable: vec![LOWER, BLOCKED],
            no_way_back: vec![UPPER],
        }))
    });
    h.state_mut().reachability = Reachability {
        visible: true,
        observed: Some(old),
        source: Some(old),
        serial: 1,
        outcome: None,
        job: Some(Job {
            cancel: Arc::clone(&cancel),
            thread,
        }),
    };
    h.step();
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.step();
    assert!(cancel.load(Ordering::Relaxed));
    assert!(!h.state().reachability.running());
    assert!(!h.state().reachability.ready());
    let ctx = h.ctx.clone();
    let e = h.state_mut();
    e.reachability.start(&ctx, &e.session);
    assert!(e.reachability.source.is_none());
    assert!(Arc::ptr_eq(
        &e.reachability.job.as_ref().unwrap().cancel,
        &cancel
    ));

    let new_map = Dungeon::default()
        .edited(&[
            Edit::Paint(START, Cell::new(8, 8, 0)),
            Edit::SetStart(Some(START)),
        ])
        .unwrap();
    let session = crate::authored_fixture::open(replacement.path(), &new_map);
    assert_eq!(source(&session), old);
    h.state_mut().replace_session(session);
    h.step();
    let state = &h.state().reachability;
    assert!(!state.visible());
    assert!(state.source.is_none() && state.outcome.is_none());
    assert!(Arc::ptr_eq(&state.job.as_ref().unwrap().cancel, &cancel));
    release.send(()).unwrap();
    wait_for_idle(&mut h);
    absent(&h);
    assert_eq!(h.state().session.map().dungeon(), &new_map);
    request(&mut h);
    let rows = report(&h);
    assert_eq!(rows.start, START);
    assert_eq!(rows.reachable, 1);
    assert!(rows.unreachable.is_empty() && rows.no_way_back.is_empty());

    // A completed report with a matching numeric source is stale as well.
    let restored = tempfile::tempdir().unwrap();
    let session = crate::authored_fixture::open(restored.path(), &rooms());
    assert_eq!(source(&session), old);
    h.state_mut().replace_session(session);
    h.run();
    absent(&h);
    assert!(!h.state().reachability.visible());
    request(&mut h);
    check_problem_set(&h);
}

fn primary(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        pressed,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
    }
}

/// Establish that this exact enabled response acquired an actual primary
/// press before changing the displayed owner; release-only assertions are
/// insufficient when the old and new buttons share their screen slot.
fn press_button(h: &mut App, label: &str) -> (Pos2, egui::Id) {
    let button = h.get_by_role_and_label(Role::Button, label);
    assert!(!button.accesskit_node().is_disabled());
    let at = button.rect().center();
    let node = button.accesskit_node().locate().0;
    h.event(Event::PointerMoved(at));
    h.step();
    let id = h
        .ctx
        .interaction_snapshot(|s| {
            s.hovered
                .iter()
                .copied()
                .find(|id| id.accesskit_id() == node)
        })
        .expect("hovered exact action response");
    assert!(h.ctx.read_response(id).unwrap().hovered());
    h.event(primary(at, true));
    h.step();
    assert!(h.ctx.input(|i| i.pointer.primary_down()));
    assert!(h.ctx.read_response(id).unwrap().is_pointer_button_down_on());
    (at, id)
}

#[test]
fn cancel_press_cannot_restart_analysis_when_its_worker_completes_before_release() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = app(&root, rooms(), vec2(1366., 768.), scale);
        let old = source(&h.state().session);
        let (release, blocked) = mpsc::channel::<()>();
        let cancel = Arc::new(AtomicBool::new(false));
        let thread = thread::spawn(move || {
            blocked.recv().ok()?;
            Some(Outcome::Report(Rows {
                start: START,
                reachable: 3,
                unreachable: vec![LOWER, BLOCKED],
                no_way_back: vec![UPPER],
            }))
        });
        h.state_mut().reachability = Reachability {
            visible: true,
            observed: Some(old),
            source: Some(old),
            serial: 1,
            outcome: None,
            job: Some(Job {
                cancel: Arc::clone(&cancel),
                thread,
            }),
        };
        h.step();
        h.get_by_role_and_label(Role::Button, "Cancel").focus();
        h.step();
        assert!(h.get_by_role_and_label(Role::Button, "Cancel").is_focused());
        let (at, previous) = press_button(&mut h, "Cancel");
        assert!(h.state().reachability.running());

        // Seal the first result between these two real pointer frames,
        // without advancing the harness's logical clock while waiting.
        release.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        while !h
            .state()
            .reachability
            .job
            .as_ref()
            .unwrap()
            .thread
            .is_finished()
        {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(1));
        }
        h.step();
        assert!(h.state().reachability.ready());
        check_problem_set(&h);
        assert!(!cancel.load(Ordering::Relaxed));
        let serial = h.state().reachability.serial;
        let button = h.get_by_role_and_label(Role::Button, "Analyze reachability");
        assert!(
            button.rect().contains(at),
            "the old release lands inside Analyze"
        );
        assert!(!button.accesskit_node().is_disabled());
        let new_id = button.accesskit_node().locate().0;
        let new_focus = button.is_focused();
        assert!(h.ctx.input(|i| i.pointer.primary_down()));
        h.event(primary(at, false));
        h.step();

        // A stale release must neither cancel the finished report nor start
        // a second worker even if that worker could complete immediately.
        assert_eq!(h.state().reachability.serial, serial);
        assert!(h.state().reachability.ready());
        check_problem_set(&h);
        assert_ne!(new_id, previous.accesskit_id());
        assert!(!new_focus);
        h.run();
        request(&mut h);
        assert_ne!(h.state().reachability.serial, serial);
        check_problem_set(&h);
    }
}

#[test]
fn analyze_press_cannot_cross_map_or_same_numeric_source_project_replacement() {
    for replace_project in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let replacement = tempfile::tempdir().unwrap();
        let mut h = app(&root, rooms(), vec2(1366., 768.), 1.5);
        let old = source(&h.state().session);
        let (at, previous) = press_button(&mut h, "Analyze reachability");
        assert!(h.state().reachability.outcome.is_none());
        assert!(h.state().reachability.ready());
        if replace_project {
            let new_map = Dungeon::default()
                .edited(&[
                    Edit::Paint(START, Cell::new(8, 8, 0)),
                    Edit::SetStart(Some(START)),
                ])
                .unwrap();
            let session = crate::authored_fixture::open(replacement.path(), &new_map);
            assert_eq!(source(&session), old);
            h.state_mut().replace_session(session);
            h.step();
        } else {
            h.state_mut().open_from_list(MapId(2));
            h.step();
            assert_ne!(source(&h.state().session), old);
        }
        let serial = h.state().reachability.serial;
        let button = h.get_by_role_and_label(Role::Button, "Analyze reachability");
        assert!(
            button.rect().contains(at),
            "the old release lands inside the new action"
        );
        assert!(!button.accesskit_node().is_disabled());
        let new_id = button.accesskit_node().locate().0;
        assert!(h.ctx.input(|i| i.pointer.primary_down()));
        h.event(primary(at, false));
        h.step();
        assert_eq!(h.state().reachability.serial, serial);
        absent(&h);
        assert!(!h.state().reachability.visible());
        assert_ne!(new_id, previous.accesskit_id());
        request(&mut h);
        assert_ne!(h.state().reachability.serial, serial);
        if replace_project {
            let rows = report(&h);
            assert_eq!(rows.start, START);
            assert_eq!(rows.reachable, 1);
            assert!(rows.unreachable.is_empty() && rows.no_way_back.is_empty());
        } else {
            assert!(matches!(
                h.state().reachability.outcome,
                Some(Outcome::InvalidStart(FollowError::MissingStart))
            ));
        }
    }
}

fn assert_start_blocked(h: &mut App) {
    assert!(h
        .get_by_role_and_label(Role::Button, "Analyze reachability")
        .accesskit_node()
        .is_disabled());
    h.get_by_role_and_label(Role::Button, "Analyze reachability")
        .click_accesskit();
    h.step();
    absent(h);
    assert!(!h.state().reachability.visible());
}

#[test]
fn held_map_paste_and_numeric_owners_block_analysis_and_report_actions() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = app(&root, rooms(), vec2(1366., 768.), scale);
        let original = h.state().session.map().dungeon().clone();
        let (frame, view) = h.state().canvas.drawn.unwrap();
        let at = view.to_screen(frame, pos2(0.5, 0.5));
        assert!(frame.contains(at));
        h.state_mut().session.tool = Tool::Erase;
        h.event(Event::PointerMoved(at));
        h.event(primary(at, true));
        h.step();
        assert!(h.state().session.stroke().is_some());
        h.step();
        assert_start_blocked(&mut h);
        assert!(h.state().session.stroke().is_some());
        assert_eq!(h.state().session.map().dungeon(), &original);
        h.event(primary(at, false));
        h.run();
        assert_eq!(h.state().session.revision(), 1);
        assert!(h.state_mut().session.undo());
        h.run();

        // Active paste owns input without discarding the retained clipboard.
        let e = h.state_mut();
        assert!(e.session.copy(&Selection {
            area: CellRect::spanning((0, 0), (1, 0)),
            levels: Levels::Active,
            filter: Filter::default(),
        }));
        let copy = e.session.clipboard().unwrap().clone();
        e.canvas.selecting.start_pasting();
        h.run();
        assert_start_blocked(&mut h);
        assert!(h.state().canvas.selecting.pasting());
        assert_eq!(h.state().session.clipboard(), Some(&copy));
        h.state_mut().canvas.selecting.stop_pasting();
        h.run();

        // The numeric field takes its normal opening click; an addressed
        // analysis activation cannot consume there or discard its focus.
        h.get_by_role(Role::SpinButton).click();
        h.run();
        assert!(h.ctx.text_edit_focused());
        assert_start_blocked(&mut h);
        assert!(h.ctx.text_edit_focused());
        h.key_press(egui::Key::Escape);
        h.run();
        assert!(!h.ctx.text_edit_focused());

        request(&mut h);
        check_problem_set(&h);
        let label = "No way back: Tile Space #4 · (5, -1) · elev. 0.81";
        reveal(&mut h, label);
        let before = h.state().canvas.drawn.unwrap().1;
        h.state_mut().canvas.selecting.start_pasting();
        h.run();
        assert!(h
            .get_by_role_and_label(Role::Button, label)
            .accesskit_node()
            .is_disabled());
        h.get_by_role_and_label(Role::Button, label)
            .click_accesskit();
        h.step();
        assert!(h.state().canvas.selecting.pasting());
        assert!(h
            .state()
            .canvas
            .inspection
            .current(&h.state().session)
            .is_none());
        let after = h.state().canvas.drawn.unwrap().1;
        assert_eq!((after.center, after.zoom), (before.center, before.zoom));
        h.state_mut().canvas.selecting.stop_pasting();
        h.run();
        h.get_by_role_and_label(Role::Button, label).click();
        h.run();
        let e = h.state();
        assert_eq!(
            e.canvas.inspection.current(&e.session),
            Some(Target::Tile(UPPER))
        );
        assert_eq!(e.session.map().dungeon(), &original);
        assert_eq!(e.session.revision(), 0);
        assert!(e.session.can_redo());
        assert_eq!(e.session.clipboard(), Some(&copy));
    }
}

#[test]
fn reachability_controls_and_exact_compact_rows_fit_the_minimum_width_dock() {
    use egui::containers::panel::PanelState;

    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = app(&root, rooms(), vec2(1366., 768.), scale);
        let right = egui::Id::new("right");
        let mut column = PanelState::load(&h.ctx, right).unwrap();
        column.outer_rect.min.x = column.outer_rect.max.x - 170.;
        h.ctx.data_mut(|d| d.insert_persisted(right, column));
        h.run();

        // AccessKit labels alone do not establish visible text. The exact
        // displayed caption must also have a non-elided, unclipped galley
        // within its corresponding widget.
        let visible_caption = |h: &App, label: &str, caption: &str| {
            let rect = h.get_by_label(label).rect();
            assert!(
                h.output().shapes.iter().any(|shape| {
                    matches!(&shape.shape, egui::Shape::Text(t)
                        if t.galley.text() == caption && !t.galley.elided
                        && shape.clip_rect.contains_rect(t.visual_bounding_rect())
                        && rect.expand(1. / scale).contains_rect(t.visual_bounding_rect()))
                }),
                "{label:?} caption {caption:?} clipped or elided at {scale}×"
            );
        };
        let header = |h: &App, second: &str| {
            let rect = PanelState::load(&h.ctx, right).unwrap().outer_rect;
            assert!((169. ..=171.).contains(&rect.width()), "{rect:?}");
            let controls = [
                ("Diagnostics", "Diag."),
                ("Analyze reachability", "Analyze"),
                (second, second),
            ];
            let mut bounds = Vec::new();
            for (label, caption) in controls {
                let widget = h.get_by_label(label).rect();
                assert!(rect.contains_rect(widget), "{label:?}: {widget:?}");
                assert!(bounds.iter().all(|other| !widget.intersects(*other)));
                bounds.push(widget);
                visible_caption(h, label, caption);
            }
        };
        header(&h, "Overlays");
        request(&mut h);
        check_problem_set(&h);
        header(&h, "Problems");
        let label = "No way back: Tile Space #4 · (5, -1) · elev. 0.81";
        reveal(&mut h, label);
        visible_caption(&h, label, "No way back · #4 · 0.81");
        let row = h.get_by_role_and_label(Role::Button, label).rect();
        assert!(PanelState::load(&h.ctx, right)
            .unwrap()
            .outer_rect
            .contains_rect(row));
        h.get_by_role_and_label(Role::Button, label).click();
        h.run();
        assert_eq!(
            h.state().canvas.inspection.current(&h.state().session),
            Some(Target::Tile(UPPER))
        );
        h.get_by_role_and_label(Role::Button, "Problems").click();
        h.run();
        header(&h, "Overlays");
        assert!(!h.state().reachability.visible());
        assert_eq!(h.state().session.map().dungeon(), &rooms());
        assert_eq!(h.state().session.revision(), 0);
    }
}
