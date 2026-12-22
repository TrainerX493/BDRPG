//! Finite typed observations of read-only custom-surface inspection.
use super::{
    bounds, frame_request, related_menu_items, selected_bounds, Action, Diagnostics, FrameRequest,
};
use crate::canvas::{Inspection, View};
use crate::inspect::Target;
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
use bdrpg::navigation::LinkId;
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Elevation};
use bevy_egui::egui::{pos2, vec2, Rect};
use editor_model::Session;

#[test]
fn custom_cause_inspects_and_frames_its_own_map_local_surface_without_writes() {
    // Same numerical Floor and CustomSurface IDs must still identify different objects.
    let base = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(7), Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(8), Cell::new(1, 0, 0)),
            Edit::SetStart(Some(NodeId(7))),
        ])
        .unwrap();
    let lower = Surface {
        min: [3, 1],
        max: [5, 3],
        level: Elevation::from_level(7),
    };
    let upper = Surface {
        level: Elevation::from_level(20),
        ..lower
    };
    let roof = base
        .edited(&[
            Edit::Layout(LayoutEdit::AddSurface(SurfaceId(7), lower)),
            Edit::Layout(LayoutEdit::AddSurface(SurfaceId(8), upper)),
        ])
        .unwrap();
    let other_surface = Surface {
        min: [-7, -3],
        max: [-1, 5],
        level: Elevation::from_tenths(13).unwrap(),
    };
    let other = base
        .edited(&[
            Edit::Layout(LayoutEdit::SetSubdivisions(8)),
            Edit::Layout(LayoutEdit::AddSurface(SurfaceId(7), other_surface)),
        ])
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut project = Project::default();
    let roof_id = project.add_map("Roof".into(), roof.clone()).unwrap();
    let other_id = project
        .add_map("Different surface".into(), other.clone())
        .unwrap();
    let absent_id = project.add_map("No surface".into(), base.clone()).unwrap();
    // The fractional surface needs the canonical current encoding. Create the
    // complete fixture in a fresh directory, then leave that manifest untouched.
    let path = dir.path().join("project");
    assert!(project.requires_v3());
    assert!(!path.exists());
    project.create_new(&path).unwrap();
    let manifest = path.join("project.json");
    let original_file = std::fs::read(&manifest).unwrap();
    let mut session = Session::open(&path, Some(roof_id)).unwrap();
    let mut inspection = Inspection::default();
    let mut diagnostics = Diagnostics::default();
    let custom = Target::CustomSurface(SurfaceId(7));
    let other_custom = Target::CustomSurface(SurfaceId(8));
    let floor = Target::Tile(NodeId(7));

    diagnostics.refresh(&session, Some(&inspection));
    let index = diagnostics
        .rows
        .iter()
        .position(|r| {
            r.link == Some(LinkId::Neighbor(NodeId(7), NodeId(8))) && r.related.contains(&custom)
        })
        .expect("the independently authored lower roof blocks this route");
    let row = diagnostics.rows[index].clone();
    assert!(!row.related.contains(&other_custom));
    let initial_bounds = Rect::from_min_max(pos2(0.75, 0.25), pos2(1.25, 0.75));
    assert_eq!(
        selected_bounds(&row, Some(custom), session.map().dungeon()),
        Some(initial_bounds)
    );
    assert_ne!(bounds(&row, session.map().dungeon()), Some(initial_bounds));

    // Select the actual labeled menu item consumed by the presentation, and
    // take it through the same typed selection-and-frame handoff. Both corners
    // are initially visible: plain Inspect must not frame, and the explicit
    // Inspect-and-frame choice must request the custom rectangle anyway.
    let menu = related_menu_items(custom, session.map().dungeon()).collect::<Vec<_>>();
    assert_eq!(
        menu.iter()
            .map(|(label, _)| label.as_str())
            .collect::<Vec<_>>(),
        [
            "Inspect Custom surface #7",
            "Inspect and frame Custom surface #7"
        ]
    );
    let inspect = menu[0].1;
    let inspect_and_frame = menu[1].1;
    assert_eq!(
        related_menu_items(floor, session.map().dungeon())
            .map(|(label, _)| label)
            .collect::<Vec<_>>(),
        vec!["Inspect Tile Space #7".to_owned()]
    );
    let frame = Rect::from_min_max(pos2(0.0, 0.0), pos2(640.0, 480.0));
    let view = View::new(initial_bounds.center().to_vec2(), 40.0);
    for corner in [initial_bounds.min, initial_bounds.max] {
        assert!(frame.contains(view.to_screen(frame, corner)));
    }
    assert_eq!(
        diagnostics.select_and_frame(
            index,
            inspect,
            &session,
            &mut inspection,
            Some((frame, view))
        ),
        None
    );
    assert_eq!(inspection.current(&session), Some(custom));
    assert_eq!(
        diagnostics.select_and_frame(
            index,
            inspect_and_frame,
            &session,
            &mut inspection,
            Some((frame, view))
        ),
        Some(FrameRequest::Selection(initial_bounds))
    );
    assert_eq!(inspection.current(&session), Some(custom));
    // Ordinary offscreen Inspect still brings the actual surface into view.
    let distant = View::new(vec2(-100.0, -100.0), 40.0);
    assert!(!frame.contains(distant.to_screen(frame, initial_bounds.min)));
    assert_eq!(
        diagnostics.select_and_frame(
            index,
            inspect,
            &session,
            &mut inspection,
            Some((frame, distant))
        ),
        Some(FrameRequest::Selection(initial_bounds))
    );
    // Frame problem is still the diagnosed route, not its related surface.
    assert_eq!(
        frame_request(
            &row,
            Action::Frame,
            session.map().dungeon(),
            Some((frame, view))
        ),
        bounds(&row, session.map().dungeon()).map(FrameRequest::Selection)
    );
    assert_eq!(inspection.current(&session), Some(custom));
    assert_eq!(custom.level(session.map().dungeon()), Some(lower.level));
    assert_eq!(custom.name(session.map().dungeon()), "Custom surface #7");
    assert_ne!(inspection.current(&session), Some(floor));
    assert_eq!(
        other_custom.level(session.map().dungeon()),
        Some(upper.level)
    );

    // Each map stores an independent inspection, even when a numeric ID is reused.
    assert!(session.open_map(other_id));
    inspection.refresh(&session);
    assert_eq!(inspection.current(&session), None);
    inspection.select(other_id, custom);
    assert_eq!(inspection.current(&session), Some(custom));
    assert_eq!(
        custom.level(session.map().dungeon()),
        Some(other_surface.level)
    );
    let other_bounds = Rect::from_min_max(pos2(-0.875, -0.375), pos2(-0.125, 0.625));
    assert_eq!(custom.bounds(session.map().dungeon()), Some(other_bounds));

    assert!(session.open_map(absent_id));
    assert!(floor.bounds(session.map().dungeon()).is_some());
    // The pure framing helper has no floor/route fallback for an absent custom ID.
    // Both diagnosed Tile Spaces still exist, so ordinary problem bounds are available.
    assert!(bounds(&row, session.map().dungeon()).is_some());
    assert_eq!(
        selected_bounds(&row, Some(custom), session.map().dungeon()),
        None
    );
    assert_eq!(
        frame_request(
            &row,
            inspect_and_frame,
            session.map().dungeon(),
            Some((frame, view))
        ),
        None
    );
    inspection.select(absent_id, custom);
    assert_eq!(inspection.current(&session), None);
    inspection.refresh(&session);
    assert_eq!(inspection.current(&session), None);

    assert!(session.open_map(roof_id));
    inspection.refresh(&session);
    assert_eq!(inspection.current(&session), Some(custom));
    assert_eq!(
        selected_bounds(&row, Some(custom), session.map().dungeon()),
        Some(initial_bounds)
    );

    assert!(!session.unsaved());
    for (id, expected) in [(roof_id, &roof), (other_id, &other), (absent_id, &base)] {
        let map = &session.project().maps()[&id];
        assert_eq!(map.dungeon(), expected);
        assert_eq!(session.map_revision(id), 0);
        assert!(!map.can_undo());
        assert!(!map.can_redo());
    }
    assert_eq!(std::fs::read(manifest).unwrap(), original_file);
}
