use super::{egui, CameraHeight, Playback, Pose};
use crate::preview::scene;
use crate::shortcuts::Keymap;
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::CompiledMap;
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Elevation, Side};
use editor_model::Session;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

const START: NodeId = NodeId(1);
const AHEAD: NodeId = NodeId(2);

fn floor(next: bool) -> Dungeon {
    let mut edits = vec![
        Edit::SetExteriorWalls(false),
        Edit::Paint(START, Cell::new(0, 0, 0)),
        Edit::SetStart(Some(START)),
    ];
    if next {
        edits.push(Edit::Paint(AHEAD, Cell::new(0, -1, 0)));
    }
    Dungeon::default().edited(&edits).unwrap()
}

/// Two Tile Spaces at elevation 0.50 with a wall at the far end, as #335 asks.
fn facing_a_wall() -> Dungeon {
    let wall = Boundary {
        id: BoundaryId(1),
        kind: BoundaryKind::Wall,
    };
    Dungeon::default()
        .edited(&[
            Edit::SetExteriorWalls(false),
            Edit::Paint(START, Cell::new(0, 0, 5)),
            Edit::Paint(AHEAD, Cell::new(0, -1, 5)),
            Edit::SetBoundary(AHEAD, Side::North, wall),
            Edit::SetStart(Some(START)),
        ])
        .unwrap()
}

fn standing(map: &CompiledMap) -> Pose {
    Pose::between(map, START, START, None, 0, 0, 1.).unwrap()
}

#[test]
fn low_camera_shows_the_next_flat_tile_at_two_preview_widths() {
    let with_next = floor(true).compile();
    let without_next = floor(false).compile();
    let standing = standing(&with_next);
    let dimensions = with_next.dimensions();
    let high = CameraHeight::High.view(standing, dimensions);
    assert!((standing.eye[1] - 1.65).abs() < 1e-9);
    assert!((high.eye[1] - 1.25).abs() < 1e-9);
    let low = CameraHeight::Low.view(standing, dimensions);
    assert_eq!(low.eye[0], standing.eye[0]);
    assert_eq!(low.eye[2], standing.eye[2]);
    assert_eq!(low.yaw, standing.yaw);
    assert!((low.eye[1] - 0.75).abs() < 1e-9);

    let already_low = Pose {
        eye: [1., 0.6, 1.],
        ..standing
    };
    let already_low_dimensions = Dimensions {
        eye_mm: 600,
        ..dimensions
    };
    for preset in [CameraHeight::Low, CameraHeight::High] {
        assert_eq!(
            preset.view(already_low, already_low_dimensions),
            already_low
        );
    }

    for size in [[160, 90], [400, 225]] {
        let sample = (size[0] / 2, size[1] * 9 / 10);
        let pixel =
            |map, pose: Pose| scene::render_look(map, pose.eye, pose.yaw, 0., size, size)[sample];
        assert_eq!(pixel(&with_next, high), pixel(&without_next, high));
        assert_ne!(pixel(&with_next, low), pixel(&without_next, low));
    }
}

#[test]
fn a_height_is_kept_inside_the_body_on_any_map() {
    let usual = Dimensions::default();
    assert_eq!(CameraHeight::Custom(1.25).meters(usual), 1.25);
    assert_eq!(CameraHeight::Custom(-3.).meters(usual), 0.05);
    assert_eq!(CameraHeight::Custom(9.).meters(usual), 1.8);
    // High follows the elevation scale, and Low never ends up above it.
    let finer = Dimensions {
        elevation_mm: 100,
        ..usual
    };
    assert_eq!(CameraHeight::High.meters(finer), 0.5);
    assert_eq!(CameraHeight::Low.meters(finer), 0.5);
    // A height chosen on one map fits the next map's smaller body, even a tiny one.
    let small = Dimensions {
        body_height_mm: 30,
        eye_mm: 20,
        ..usual
    };
    for height in [
        CameraHeight::Low,
        CameraHeight::High,
        CameraHeight::Custom(0.01),
        CameraHeight::Custom(1.25),
    ] {
        assert!((0.02..=0.03).contains(&height.meters(small)), "{height:?}");
    }
}

/// The row of the strong mark at elevation 1.00 on the wall ahead: the darkest one that is
/// darker than both of its neighbours, away from the wall's top and foot.
fn mark_row(map: &CompiledMap, pose: Pose, size: [usize; 2]) -> f64 {
    let image = scene::render_look(map, pose.eye, pose.yaw, 0., size, size);
    let light = |row: usize| {
        let c = image[(size[0] / 2, row)];
        u32::from(c.r()) + u32::from(c.g()) + u32::from(c.b())
    };
    let focal = 0.5 * size[0] as f64 / 40_f64.to_radians().tan();
    // The wall's near face is half its thickness inside the far side of the second cell.
    let distance = 3. - 0.1;
    let row = |height: f64| size[1] as f64 / 2. - (height - pose.eye[1]) / distance * focal;
    let [top, foot] = [row(1.1 * 2.5), row(0.9 * 2.5)].map(|r| r.round() as usize);
    let darkest = (top..=foot).map(light).min().unwrap();
    let rows: Vec<_> = (top..=foot).filter(|&r| light(r) == darkest).collect();
    // Rows count from their centres.
    rows.iter().sum::<usize>() as f64 / rows.len() as f64 + 0.5
}

#[test]
fn the_mark_at_eye_elevation_crosses_the_middle_of_a_level_picture() {
    let map = facing_a_wall().compile();
    let dimensions = map.dimensions();
    let standing = standing(&map);
    assert!((standing.eye[1] - (1.25 + 1.65)).abs() < 1e-9);
    let size = [768, 432];
    let middle = size[1] as f64 / 2.;
    let at = |height: CameraHeight| mark_row(&map, height.view(standing, dimensions), size);

    // High, 0.50 above a floor at 0.50, looks straight at 1.00.
    let level = at(CameraHeight::High);
    assert!((level - middle).abs() <= 1., "{level}");
    // Low looks up at the same mark and the map's own eye height looks down at it.
    assert!(at(CameraHeight::Low) < middle - 40.);
    assert!(at(CameraHeight::Custom(1.65)) > middle + 40.);
    assert_eq!(dimensions.height(Elevation::from_level(10)), 2.5);
}

fn open(root: &std::path::Path, map: Dungeon) -> Session {
    let mut project = Project::default();
    let id = project.add_map("Preview".into(), map).unwrap();
    project.save(root).unwrap();
    Session::open(root, Some(id)).unwrap()
}

fn harness(session: &Session) -> Harness<'_, Playback> {
    let keymap = Keymap::for_capture();
    let mut h = Harness::builder().build_ui_state(
        move |ui, preview: &mut Playback| {
            let mut number_fields = Vec::new();
            preview.camera_menu(ui, session, &keymap, &mut number_fields);
            let _ = preview.show(ui, session, None, &keymap, true, true);
            // The shortcut router needs the field's ID to give it the keys typed with its click.
            for id in &number_fields {
                assert!(ui.ctx().read_response(*id).is_some());
            }
        },
        Playback::default(),
    );
    h.run();
    h
}

fn click(h: &mut Harness<'_, Playback>, label: &str) {
    h.get_by_label(label).click();
    h.run();
    h.run();
}

fn selected(h: &Harness<'_, Playback>) -> Vec<bool> {
    ["Low · 0.30 (0.75 m)", "High · 0.50 (1.25 m)"]
        .map(|label| {
            h.get_by_label(label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
        })
        .to_vec()
}

const LOW: &str = "Low · 0.30 (0.75 m)";
const HIGH: &str = "High · 0.50 (1.25 m)";

#[test]
fn preview_starts_high_and_its_menu_changes_only_the_view_until_a_new_project() {
    let fixture = tempfile::tempdir().unwrap();
    let session = open(fixture.path(), floor(true));
    let manifest = fixture.path().join("project.json");
    let before = std::fs::read(&manifest).unwrap();
    let mut h = harness(&session);
    click(&mut h, "Play");
    let readback = |preview: &Playback| {
        let walk = preview.walk.as_ref().unwrap();
        (
            walk.player,
            walk.pose,
            walk.view.image.as_ref().unwrap().0,
            walk.revision,
        )
    };
    let (player, standing, high, revision) = readback(h.state());
    assert_eq!(player.node, START);
    assert_eq!(player.facing, Side::North);
    // A new editor starts High: 1.25 m above the floor instead of the walk's own 1.65 m.
    assert_eq!(h.state().camera_height, CameraHeight::High);
    assert!((standing.eye[1] - 1.65).abs() < 1e-9);
    assert!((high.eye[1] - 1.25).abs() < 1e-9);
    assert_eq!(revision, session.revision());
    h.get_by_label("Eye 0.50");

    // The menu stays open, so both presets can be compared from one pose.
    click(&mut h, "Preview");
    assert_eq!(selected(&h), [false, true]);
    for (label, height, eye) in [
        (LOW, CameraHeight::Low, "Eye 0.30"),
        (HIGH, CameraHeight::High, "Eye 0.50"),
        (LOW, CameraHeight::Low, "Eye 0.30"),
    ] {
        click(&mut h, label);
        let (active, logical_pose, shown, rev) = readback(h.state());
        assert_eq!(h.state().camera_height, height);
        assert_eq!(
            selected(&h),
            [height == CameraHeight::Low, height == CameraHeight::High]
        );
        assert_eq!((active, logical_pose, rev), (player, standing, revision));
        let mut expected = high;
        if label == LOW {
            expected.eye[1] = 0.75;
        }
        assert!((shown.eye[1] - expected.eye[1]).abs() < 1e-9);
        assert_eq!((shown.eye[0], shown.eye[2]), (high.eye[0], high.eye[2]));
        assert_eq!(shown.yaw, high.yaw);
        h.get_by_label(eye);
    }
    click(&mut h, "Preview"); // Close it.
    assert!(h.query_by_label(LOW).is_none());
    click(&mut h, "Stop");
    assert!(!h.state().active());
    click(&mut h, "Play");
    assert_eq!(h.state().camera_height, CameraHeight::Low);
    assert!((readback(h.state()).2.eye[1] - 0.75).abs() < 1e-9);
    h.state_mut().reset_for_project();
    h.run();
    click(&mut h, "Play");
    assert_eq!(h.state().camera_height, CameraHeight::High);
    assert_eq!(readback(h.state()).2, high);
    assert!(!session.unsaved() && !session.can_undo() && !session.can_redo());
    assert_eq!(std::fs::read(manifest).unwrap(), before);
}

#[test]
fn a_typed_or_nudged_height_reads_back_in_elevation_and_meters() {
    let fixture = tempfile::tempdir().unwrap();
    let session = open(fixture.path(), facing_a_wall());
    let mut h = harness(&session);
    click(&mut h, "Play");
    let player = h.state().walk.as_ref().unwrap().player;
    let pose = h.state().walk.as_ref().unwrap().pose;
    // The floor is at 0.50, so the presets land on 1.00 and 0.80.
    h.get_by_label("Eye 1.00");
    click(&mut h, "Preview");
    click(&mut h, LOW);
    h.get_by_label("Eye 0.80");

    fn field<'a>(h: &'a Harness<'_, Playback>) -> egui_kittest::Node<'a> {
        h.get_by_role_and_label(egui::accesskit::Role::SpinButton, "Height")
    }
    let retype = |h: &mut Harness<'_, Playback>, text: &str| {
        if !field(h).is_focused() {
            field(h).click();
            h.run();
        }
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.run();
        // One character per frame: a clamped or rounded value must not replace the text.
        for c in text.chars() {
            h.input_mut().events.push(egui::Event::Text(c.into()));
            h.run();
        }
    };
    retype(&mut h, "0.4");
    assert_eq!(h.state().camera_height, CameraHeight::Custom(1.));
    h.get_by_label("Eye 0.90");
    h.get_by_label("1.00 m");
    assert_eq!(selected(&h), [false, false]);
    for (key, eye, meters) in [
        (egui::Key::ArrowUp, "Eye 0.91", "1.025 m"),
        (egui::Key::ArrowDown, "Eye 0.90", "1.00 m"),
        (egui::Key::ArrowDown, "Eye 0.89", "0.975 m"),
    ] {
        h.key_press(key);
        h.run();
        h.get_by_label(eye);
        h.get_by_label(meters);
    }
    // Only hundredths count, and the camera stays inside the body.
    for (text, eye, meters) in [
        ("0.404", "Eye 0.90", "1.00 m"),
        ("7", "Eye 1.22", "1.80 m"),
        ("-1", "Eye 0.52", "0.05 m"),
        ("nan", "Eye 0.52", "0.05 m"),
        ("inf", "Eye 0.52", "0.05 m"),
        ("0.3", "Eye 0.80", "0.75 m"),
    ] {
        retype(&mut h, text);
        h.get_by_label(eye);
        h.get_by_label(meters);
    }
    // A number that matches a preset shows it as chosen.
    assert_eq!(selected(&h), [true, false]);
    retype(&mut h, "0.66"); // The map's own eye height, where High was before #335.
    h.get_by_label("Eye 1.16");
    assert_eq!(selected(&h), [false, false]);
    retype(&mut h, "0.5");
    h.get_by_label("Eye 1.00");
    assert_eq!(selected(&h), [false, true]);
    for ticks in (2..=72).step_by(7) {
        retype(&mut h, &format!("0.{ticks:02}"));
        h.get_by_label(&format!("Eye {:.2}", f64::from(50 + ticks) / 100.));
    }
    let walk = h.state().walk.as_ref().unwrap();
    assert_eq!((walk.player, walk.pose), (player, pose));
    assert!(!session.unsaved() && !session.can_undo());
}

#[test]
fn escape_returns_to_the_height_before_typing() {
    let fixture = tempfile::tempdir().unwrap();
    let session = open(fixture.path(), facing_a_wall());
    let mut h = harness(&session);
    click(&mut h, "Play");
    for (preset, height) in [(LOW, CameraHeight::Low), (HIGH, CameraHeight::High)] {
        click(&mut h, "Preview");
        click(&mut h, preset);
        h.get_by_role_and_label(egui::accesskit::Role::SpinButton, "Height")
            .click();
        h.run();
        for c in ["0", ".", "4"] {
            h.input_mut().events.push(egui::Event::Text(c.into()));
            h.run();
        }
        assert_ne!(h.state().camera_height, height);
        h.key_press(egui::Key::Escape);
        h.run();
        assert_eq!(h.state().camera_height, height);
        assert!(h.query_by_label(LOW).is_none(), "the menu closes too");
    }
}

#[test]
fn hints_give_both_units_and_leave_the_other_numbers_in_view() {
    let fixture = tempfile::tempdir().unwrap();
    let session = open(fixture.path(), facing_a_wall());
    let mut h = harness(&session);
    click(&mut h, "Play");
    h.get_by_label("Eye 1.00").hover();
    h.run_steps(8);
    h.get_by_label_contains("at elevation 1.00 on the map, 0.50 (1.25 m) above");
    click(&mut h, "Preview");
    let title = "Camera height above the floor";
    let scale = "On the same scale as wall marks and elevations. Only the view changes.";
    for (hovered, hint) in [
        (title, scale),
        (LOW, "Show more floor directly ahead."),
        (HIGH, "Level with the 1.00 mark from a floor at 0.50."),
    ] {
        h.get_by_label(hovered).hover();
        h.run_steps(8);
        let hint = h.get_by_label(hint).rect();
        for other in [title, LOW, HIGH, "1.25 m"] {
            assert!(!hint.intersects(h.get_by_label(other).rect()), "{hovered}");
        }
    }
}

#[test]
fn the_hint_for_high_says_when_a_map_keeps_it_lower() {
    let low_eye = Dimensions {
        eye_mm: 1000,
        ..Dimensions::default()
    };
    for (dimensions, high, hint) in [
        (
            Dimensions::default(),
            HIGH,
            "Level with the 1.00 mark from a floor at 0.50.",
        ),
        (low_eye, "High · 0.40 (1.00 m)", "The map's own eye height."),
    ] {
        let keymap = Keymap::for_capture();
        let mut h = Harness::builder().build_ui_state(
            |ui, height: &mut CameraHeight| {
                height.menu(ui, dimensions, &keymap, &mut Vec::new());
            },
            CameraHeight::default(),
        );
        h.get_by_label("Preview").click();
        h.run();
        h.get_by_label(high).hover();
        h.run_steps(8);
        h.get_by_label(hint);
    }
}
