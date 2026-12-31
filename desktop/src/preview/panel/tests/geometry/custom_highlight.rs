use super::*;
use crate::preview::scene::{render_orthographic, render_orthographic_highlighted};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
use bdrpg::spatial::Elevation;

const AMBER: egui::Color32 = egui::Color32::from_rgb(250, 222, 120);

fn fixture() -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(7), Cell::new(0, 0, 0)),
            Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(7),
                Surface {
                    min: [8, -4],
                    max: [12, 0],
                    level: Elevation::from_tenths(7).unwrap(),
                },
            )),
            Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(9),
                Surface {
                    min: [16, 0],
                    max: [20, 4],
                    level: Elevation::from_tenths(7).unwrap(),
                },
            )),
        ])
        .unwrap()
}

fn surface(id: u64) -> Target {
    Target::CustomSurface(SurfaceId(id))
}

fn expected(h: &Harness<'_, Editor>, highlighted: Option<SurfaceId>) -> egui::ColorImage {
    let key = image(h).0;
    let session = &h.state().session;
    if let Some(id) = highlighted {
        render_orthographic_highlighted(
            session.compiled(),
            session.map().dungeon().layout(),
            key.direction,
            key.raster,
            key.camera,
            Some(id),
        )
    } else {
        render_orthographic(
            session.compiled(),
            session.map().dungeon().layout(),
            key.direction,
            key.raster,
            key.camera,
        )
    }
    .unwrap()
    .0
}

fn assert_picture(h: &Harness<'_, Editor>, images: &TextureRecorder, id: Option<u64>) {
    let actual = images.pixels(h);
    assert_eq!(actual.as_ref(), &expected(h, id.map(SurfaceId)));
    // These particular fixtures remain visible at the tested cameras.
    assert_eq!(actual.pixels.contains(&AMBER), id.is_some());
}

fn reveal(h: &mut Harness<'_, Editor>, target: Target) {
    let map = h.state().session.map_id();
    h.state_mut().canvas.inspection.reveal_target(map, target);
    h.run();
}

#[test]
fn geometry_custom_highlight_refreshes_the_actual_texture_without_changing_camera_or_wheel_owner() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut e = editor(root.path(), fixture());
        let map = e.session.map_id();
        let saved = std::fs::read(root.path().join("project.json")).unwrap();
        let wall = e.session.map().dungeon().dimensions().wall_height_mm;
        assert!(e.session.set_wall_height(map, wall + 100).unwrap());
        assert!(e.session.set_wall_height(map, wall + 200).unwrap());
        assert!(e.session.undo());
        let model = e.session.map().dungeon().clone();
        let revision = e.session.revision();
        e.session.tool = Tool::Door;
        e.canvas.selecting.begin_marquee(map, (0, 0));
        let _ = e.canvas.selecting.finish_marquee(&e.session);
        let selected = e.canvas.selecting.selection(map).unwrap();
        assert!(e.session.copy(&selected));
        assert!(e.session.rotate_clipboard());
        let copy = e.session.clipboard().unwrap().clone();
        let orientation = e.session.orientation();
        e.session.elevation = Elevation::from_tenths(3).unwrap();
        let elevation = e.session.elevation;
        e.inventory = Some(Default::default());
        let (mut h, images) = navigation_harness(e, scale);
        click(&mut h, "Geometry");
        click(&mut h, "Front");
        click(&mut h, "Side");
        direction(&h, OrthographicView::Top);

        // A manual camera is deliberately different from Fit. Zoom out so
        // that both authored rectangles remain entirely in view.
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(-45.)]);
        h.run();
        let (key, ordinary_texture) = image(&h);
        assert!(key.camera.is_some());
        let ordinary = images.pixels(&h);
        assert_picture(&h, &images, None);
        let map_view = map_camera(&h);

        // Actual Outliner inspection entry point; later between-pass
        // changes use the existing inspection route to isolate cache and
        // gesture ownership from the input that selected the object.
        let row = "Custom surface #7 · Elev. 0.07";
        h.get_by_role_and_label(egui::accesskit::Role::Button, row)
            .scroll_to_me();
        h.run();
        h.get_by_role_and_label(egui::accesskit::Role::Button, row)
            .click();
        h.run();
        assert_eq!(h.state().inspected(), Some(surface(7)));
        let (first_key, first_texture) = image(&h);
        assert_eq!(first_key, key);
        assert_ne!(first_texture, ordinary_texture);
        assert_picture(&h, &images, Some(7));
        let first = images.pixels(&h);
        reveal(&mut h, surface(9));
        assert_eq!(image(&h).0, key);
        assert_ne!(image(&h).1, first_texture);
        assert_picture(&h, &images, Some(9));
        assert_ne!(images.pixels(&h), first);
        let second = image(&h);
        h.run_steps(2);
        assert_eq!(image(&h), second);

        // Change the inspected object before the next input pass, while the
        // preceding camera owns the wheel. A pigment refresh must not
        // cancel that accurately targeted wheel or change its anchor.
        let rect = navigation_rect(&h);
        let at = rect.min + rect.size() * egui::vec2(0.4, 0.6);
        hover(&mut h, at);
        let mut camera = key.camera.unwrap();
        let anchor = [
            f64::from(at.x - rect.min.x) / f64::from(rect.width()) * key.raster[0] as f64,
            f64::from(at.y - rect.min.y) / f64::from(rect.height()) * key.raster[1] as f64,
        ];
        let points = 15.;
        let rate = h.ctx.options(|o| o.input_options.scroll_zoom_speed);
        assert!(camera.zoom_about(key.raster, anchor, (points * f64::from(rate)).exp()));
        h.state_mut()
            .canvas
            .inspection
            .reveal_target(map, surface(7));
        batch(&mut h, vec![wheel(points as f32)]);
        h.run();
        assert_eq!(image(&h).0.camera, Some(camera));
        assert_picture(&h, &images, Some(7));

        // A middle drag that already owns the image also survives a
        // selection-only refresh; use the actual previous image rectangle.
        let rect = navigation_rect(&h);
        let at = rect.center();
        let end = at + egui::vec2(7., 5.);
        hover(&mut h, at);
        batch(&mut h, vec![middle(at, true)]);
        h.state_mut()
            .canvas
            .inspection
            .reveal_target(map, surface(9));
        batch(&mut h, vec![Event::PointerMoved(end)]);
        let delta = [
            f64::from(end.x - at.x) / f64::from(rect.width()) * key.raster[0] as f64,
            f64::from(end.y - at.y) / f64::from(rect.height()) * key.raster[1] as f64,
        ];
        assert!(camera.pan(key.raster, delta));
        batch(&mut h, vec![middle(end, false)]);
        h.run();
        assert_eq!(image(&h).0.camera, Some(camera));
        assert_picture(&h, &images, Some(9));

        // A same-numbered ordinary target and a stale surface never borrow
        // the highlighted ID. Neither changes the current camera.
        let key = image(&h).0;
        reveal(&mut h, Target::Tile(NodeId(7)));
        assert_eq!(image(&h).0, key);
        assert_picture(&h, &images, None);
        let normal = image(&h);
        reveal(&mut h, surface(700));
        assert_eq!(image(&h), normal);
        assert_picture(&h, &images, None);
        reveal(&mut h, surface(7));
        assert_picture(&h, &images, Some(7));
        h.state_mut().canvas.inspection.select_map(map);
        h.run();
        assert_eq!(image(&h).0, key);
        assert_picture(&h, &images, None);

        // Fit retains its normal whole-map behavior, then confirm read-only
        // highlighting never authored a change.
        click(&mut h, "Fit");
        assert!(image(&h).0.camera.is_none());
        assert_picture(&h, &images, None);
        assert_ne!(images.pixels(&h), ordinary);
        let e = h.state();
        assert_eq!(map_camera(&h), map_view);
        assert_eq!(e.session.map_id(), map);
        assert_eq!(e.session.map().dungeon(), &model);
        assert_eq!(e.session.revision(), revision);
        assert!(e.session.unsaved() && e.session.can_undo() && e.session.can_redo());
        assert_eq!(e.session.elevation, elevation);
        assert_eq!(e.session.tool, Tool::Door);
        assert_eq!(e.session.clipboard(), Some(&copy));
        assert_eq!(e.session.orientation(), orientation);
        assert_eq!(e.canvas.selecting.selection(map), Some(selected));
        assert_eq!(
            std::fs::read(root.path().join("project.json")).unwrap(),
            saved
        );
        assert!(!e.play.active() && e.play.walk.is_none());
    }
}

#[test]
fn geometry_custom_highlight_is_map_local_and_refreshes_on_revision_reopen_and_project_replacement()
{
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut e = editor(root.path(), fixture());
        let map = e.session.map_id();
        let wall = e.session.map().dungeon().dimensions().wall_height_mm;
        let before_revision = e.session.revision();
        assert!(e.session.set_wall_height(map, wall + 100).unwrap());
        let redo_revision = e.session.revision();
        assert_ne!(redo_revision, before_revision);
        assert!(e.session.undo());
        e.inventory = Some(Default::default());
        let (mut h, images) = navigation_harness(e, scale);
        click(&mut h, "Geometry");
        reveal(&mut h, surface(7));
        assert_picture(&h, &images, Some(7));
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(-45.)]);
        h.run();
        let old = image(&h).0;
        assert_eq!(old.revision, before_revision);
        assert!(old.camera.is_some());

        for (redo, revision) in [(true, redo_revision), (false, before_revision)] {
            let previous = image(&h);
            let session = &mut h.state_mut().session;
            assert!(if redo { session.redo() } else { session.undo() });
            h.run();
            assert_eq!(image(&h).0.revision, revision);
            assert_ne!(image(&h).0.revision, previous.0.revision);
            assert_ne!(image(&h).1, previous.1);
            assert_eq!(image(&h).0.camera, old.camera);
            assert_picture(&h, &images, Some(7));
        }

        // Both maps contain both exact numeric IDs. The previous map's
        // inspection is not transferred to the new one.
        assert!(h.state_mut().session.open_map(MapId(2)));
        h.run();
        assert!(image(&h).0.camera.is_none());
        assert_picture(&h, &images, None);
        reveal(&mut h, surface(9));
        assert_picture(&h, &images, Some(9));
        assert!(h.state_mut().session.open_map(map));
        h.run();
        assert_picture(&h, &images, Some(7));

        click(&mut h, "Preview");
        assert!(h.state().play.geometry.is_none());
        click(&mut h, "Geometry");
        direction(&h, OrthographicView::Front);
        assert!(image(&h).0.camera.is_none());
        assert_picture(&h, &images, Some(7));

        // A different project reuses the same map and surface numbers.
        // It does not inherit any old selection or geometry texture.
        let other = tempfile::tempdir().unwrap();
        let fresh = editor(other.path(), fixture());
        h.state_mut().replace_session(fresh.session);
        h.state_mut().inventory = Some(Default::default());
        h.run();
        assert!(h.state().play.geometry.is_none());
        click(&mut h, "Geometry");
        assert_picture(&h, &images, None);
        assert_eq!(
            h.state().canvas.inspection.current(&h.state().session),
            None
        );
        assert_eq!(h.state().session.map().dungeon(), &fixture());
        assert_eq!(h.state().session.revision(), 0);
        assert!(!h.state().play.active());
    }
}
