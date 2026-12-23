use super::{egui, CameraOptions, LookMode, Playback, Pose};
use crate::preview::scene;
use crate::shortcuts::Keymap;
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Side};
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

#[test]
fn lower_camera_shows_the_next_flat_tile_at_two_preview_widths() {
    let with_next = floor(true).compile();
    let without_next = floor(false).compile();
    let standing = Pose::between(&with_next, START, START, None, 0, 0, 1.).unwrap();
    let standard = CameraOptions {
        look_mode: LookMode::Limited,
        lower: false,
    };
    let lowered = CameraOptions {
        lower: true,
        ..standard
    };
    let dimensions = with_next.dimensions();
    assert_eq!(standard.render_pose(standing, dimensions), standing);
    let low = lowered.render_pose(standing, dimensions);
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
    assert_eq!(
        lowered.render_pose(already_low, already_low_dimensions),
        already_low
    );

    for size in [[160, 90], [400, 225]] {
        let sample = (size[0] / 2, size[1] * 9 / 10);
        let pixel =
            |map, pose: Pose| scene::render_look(map, pose.eye, pose.yaw, 0., size, size)[sample];
        assert_eq!(pixel(&with_next, standing), pixel(&without_next, standing));
        assert_ne!(pixel(&with_next, low), pixel(&without_next, low));
    }
}

#[test]
fn preview_starts_lower_and_its_menu_changes_only_the_view_until_a_new_project() {
    let mut project = Project::default();
    let id = project.add_map("Preview".into(), floor(true)).unwrap();
    let fixture = tempfile::tempdir().unwrap();
    project.save(fixture.path()).unwrap();
    let manifest = fixture.path().join("project.json");
    let before = std::fs::read(&manifest).unwrap();
    let session = Session::open(fixture.path(), Some(id)).unwrap();
    let keymap = Keymap::for_capture();
    let mut h = Harness::builder().build_ui_state(
        |ui, preview: &mut Playback| {
            preview.camera_menu(ui, &keymap);
            preview.show(ui, &session, None, &keymap, true);
        },
        Playback::default(),
    );
    h.run();
    h.get_by_label("Play").click();
    h.run();
    h.run();
    let readback = |preview: &Playback| {
        let walk = preview.walk.as_ref().unwrap();
        (
            walk.player,
            walk.pose,
            walk.view.image.as_ref().unwrap().0,
            walk.revision,
        )
    };
    let (player, standing, low, revision) = readback(h.state());
    assert_eq!(player.node, START);
    assert_eq!(player.facing, Side::North);
    // A new editor starts lower: 0.75 m above the floor instead of the walk's own 1.65 m.
    assert!(h.state().lower_camera);
    assert!((standing.eye[1] - 1.65).abs() < 1e-9);
    assert!((low.eye[1] - 0.75).abs() < 1e-9);
    assert_eq!(low.eye[0], standing.eye[0]);
    assert_eq!(low.eye[2], standing.eye[2]);
    assert_eq!(low.yaw, standing.yaw);
    assert_eq!(revision, session.revision());

    for (was_lower, now_lower) in [(true, false), (false, true)] {
        h.get_by_label("Preview").click();
        h.run();
        let option = h.get_by_label("Lower camera");
        assert_eq!(
            option.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::from(was_lower)),
        );
        option.click();
        h.run();
        h.run();
        let (active, logical_pose, shown, rev) = readback(h.state());
        assert_eq!(h.state().lower_camera, now_lower);
        assert_eq!(h.state().look_preferences.mode, LookMode::Limited);
        assert_eq!((active, logical_pose, rev), (player, standing, revision));
        assert_eq!(shown, if now_lower { low } else { standing });
    }
    h.get_by_label("Preview").click();
    h.run();
    h.get_by_label("Lower camera").click();
    h.run();
    h.get_by_label("Stop").click();
    h.run();
    assert!(!h.state().lower_camera);
    assert!(!h.state().active());
    h.get_by_label("Play").click();
    h.run();
    h.run();
    assert!(!h.state().lower_camera);
    assert_eq!(readback(h.state()).2, standing);
    h.state_mut().reset_for_project();
    assert!(h.state().lower_camera);
    h.run();
    h.get_by_label("Play").click();
    h.run();
    h.run();
    assert_eq!(readback(h.state()).2, low);
    assert!(!session.unsaved() && !session.can_undo() && !session.can_redo());
    assert_eq!(std::fs::read(manifest).unwrap(), before);
}
