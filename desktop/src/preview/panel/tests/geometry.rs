//! Exercise the actual workspace dock, not just the projection utility.
use super::*;
use crate::preview::scene::{enclosed_fixture, OrthographicView};
use bdrpg::project::MapId;
use editor_model::Tool;
use egui::{containers::panel::PanelState, Event, TextureId};

mod custom_highlight;

fn direction(h: &Harness<'_, Editor>, view: OrthographicView) {
    let e = h.state();
    assert_eq!(e.play.geometry_direction(), Some(view.label()));
    assert_eq!(e.play.geometry.as_ref().unwrap().direction, view);
    assert!(!e.play.active());
    assert!(e.play.walk.is_none());
    assert!(h.query_by_label("Play").is_none());
}

fn image(h: &Harness<'_, Editor>) -> (crate::preview::panel::geometry::ImageKey, TextureId) {
    let (key, texture) = h
        .state()
        .play
        .geometry
        .as_ref()
        .unwrap()
        .image
        .as_ref()
        .unwrap();
    (*key, texture.as_ref().unwrap().id())
}

// Record the actual full texture deltas submitted by the dock. A new handle
// with a new key but stale pixels must not satisfy the refresh regression.
type UploadedTextures = std::collections::BTreeMap<TextureId, std::sync::Arc<egui::ColorImage>>;
#[derive(Clone, Default)]
struct TextureRecorder(std::rc::Rc<std::cell::RefCell<UploadedTextures>>);

impl egui_kittest::TestRenderer for TextureRecorder {
    fn handle_delta(&mut self, delta: &mut egui::TexturesDelta) {
        let mut images = self.0.borrow_mut();
        for (id, changes) in delta.set.drain() {
            // Geometry emits whole color images, not partial font-atlas changes.
            for change in changes {
                if change.pos.is_none() {
                    let egui::ImageData::Color(image) = change.image;
                    images.insert(id, image);
                }
            }
        }
        for id in delta.free.drain() {
            images.remove(&id);
        }
    }
}

impl TextureRecorder {
    fn pixels(&self, h: &Harness<'_, Editor>) -> std::sync::Arc<egui::ColorImage> {
        let (key, id) = image(h);
        let pixels = self.0.borrow()[&id].clone();
        assert_eq!(pixels.size, key.raster);
        pixels
    }
}

fn batch(h: &mut Harness<'_, Editor>, events: Vec<Event>) {
    h.input_mut().events.extend(events);
    h.step();
}

fn click(h: &mut Harness<'_, Editor>, label: &str) {
    h.get_by_label(label).click();
    h.run();
}

#[test]
fn geometry_cycles_in_the_stopped_dock_without_authoring_or_playing() {
    use OrthographicView::{Front, Side, Top};
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut e = corridor(root.path(), Some(NodeId(8)));
        let map = e.session.map_id();
        let manifest = root.path().join("project.json");
        let saved = std::fs::read(&manifest).unwrap();
        let original = e.session.map().dungeon().clone();
        let height = original.dimensions().wall_height_mm;
        assert!(e.session.set_wall_height(map, height + 100).unwrap());
        assert!(e
            .session
            .set_exterior_walls(!original.exterior_walls())
            .unwrap());
        let future = e.session.map().dungeon().clone();
        let future_revision = e.session.revision();
        assert!(e.session.undo());
        let model = e.session.map().dungeon().clone();
        let revision = e.session.revision();
        let elevation = e.session.elevation;
        e.session.tool = Tool::Select;
        e.canvas.selecting.begin_marquee(map, (3, 1));
        e.canvas.selecting.extend_marquee((3, 2));
        let _ = e.canvas.selecting.finish_marquee(&e.session);
        let selected = e.canvas.selecting.selection(map).unwrap();
        assert!(e.session.copy(&selected));
        assert!(e.session.rotate_clipboard());
        let copy = e.session.clipboard().unwrap().clone();
        let orientation = e.session.orientation();
        let tile = Target::Tile(NodeId(8));
        e.canvas.inspection.select(map, tile);
        e.canvas.inspection.set_picking(true);
        e.inventory = Some(Default::default());

        let mut h = harness_at(e, scale);
        assert!(h.state().play.geometry.is_none());
        assert!(h.query_by_label("Play").is_some());
        h.get_by_label("Geometry").focus();
        h.run();
        assert!(h.get_by_label("Geometry").is_focused());
        // Space is also the regular Play shortcut. The focused Geometry button owns it.
        h.key_press(Key::Space);
        h.run();
        direction(&h, Front);
        let (front_key, front_texture) = image(&h);
        assert_eq!((front_key.map, front_key.revision), (map, revision));
        assert_eq!(front_key.direction, Front);
        assert!(front_key
            .raster
            .into_iter()
            .all(|n| (16..=768).contains(&n)));
        h.run_steps(2);
        assert_eq!(image(&h), (front_key, front_texture));

        // Not just a relabeled playable Preview: movement and Play do nothing in this mode.
        h.key_press(Key::Space);
        h.run();
        direction(&h, Front);
        h.key_press(Key::ArrowUp);
        h.run();
        direction(&h, Front);
        click(&mut h, "Front");
        direction(&h, Side);
        assert_eq!(image(&h).0.direction, Side);
        assert_ne!(image(&h).1, front_texture);
        h.get_by_label("Side").focus();
        h.run();
        assert!(h.get_by_label("Side").is_focused());
        h.key_press(Key::Enter);
        h.run();
        direction(&h, Top);
        assert_eq!(image(&h).0.direction, Top);
        h.get_by_label("Top").focus();
        h.run();
        h.key_press(Key::Space);
        h.run();
        direction(&h, Front);

        // Real clicks and drags of the drawn texture are purely display input.
        let id = image(&h).1;
        let rect = h
            .output()
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                // Pinned egui paints an unrotated Image as a textured RectShape.
                egui::Shape::Rect(rect)
                    if rect
                        .brush
                        .as_ref()
                        .is_some_and(|brush| brush.fill_texture_id == id) =>
                {
                    Some(rect.rect.intersect(shape.clip_rect))
                }
                _ => None,
            })
            .expect("Geometry texture is actually drawn");
        assert!(rect.width() > 20. && rect.height() > 12.);
        let at = rect.center();
        batch(
            &mut h,
            vec![Event::PointerMoved(at), native::primary(at, true)],
        );
        let moved = at + egui::vec2(10., 6.);
        assert!(rect.contains(moved));
        batch(
            &mut h,
            vec![Event::PointerMoved(moved), native::primary(moved, false)],
        );
        h.run();
        direction(&h, Front);
        click(&mut h, "Preview");
        assert!(h.state().play.geometry.is_none());
        assert!(h.query_by_label("Play").is_some());
        let e = h.state();
        assert_eq!(e.session.map().dungeon(), &model);
        assert_eq!(e.session.revision(), revision);
        assert_eq!(
            (e.session.tool, e.session.elevation),
            (Tool::Select, elevation)
        );
        assert_eq!(e.session.clipboard(), Some(&copy));
        assert_eq!(e.session.orientation(), orientation);
        assert_eq!(e.canvas.selecting.selection(map), Some(selected));
        assert_eq!(e.inspected(), Some(tile));
        assert!(e.canvas.inspection.picking());
        assert!(e.play.walk.is_none());
        assert!(e.session.unsaved() && e.session.can_undo() && e.session.can_redo());
        assert_eq!(std::fs::read(&manifest).unwrap(), saved);

        // Both history branches are exact, not merely present.
        let s = &mut h.state_mut().session;
        assert!(s.undo());
        assert_eq!(s.map().dungeon(), &original);
        assert!(s.redo());
        assert_eq!(s.map().dungeon(), &model);
        assert!(s.redo());
        assert_eq!(s.map().dungeon(), &future);
        assert_eq!(s.revision(), future_revision);
        assert!(!s.can_redo());
        assert_eq!(std::fs::read(&manifest).unwrap(), saved);

        h.run();
        click(&mut h, "Geometry");
        direction(&h, Front);
        click(&mut h, "Preview");
        click(&mut h, "Play");
        assert!(h.state().play.running(&h.state().session));
        assert!(h.state().play.geometry.is_none());
        assert!(h.query_by_label("Geometry").is_none());
        h.key_press(Key::ArrowUp);
        h.run();
        assert_eq!(
            h.state().play.walk.as_ref().unwrap().player.node,
            NodeId(10)
        );
        click(&mut h, "Pause");
        assert!(h.query_by_label("Geometry").is_none());
        click(&mut h, "Stop");
        assert!(h.query_by_label("Geometry").is_some());
    }
}

#[test]
fn geometry_refreshes_exact_active_map_and_revision_and_resets_with_project() {
    use OrthographicView::{Front, Side};
    let root = tempfile::tempdir().unwrap();
    let mut project = Project::default();
    let first = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(8), Cell::new(3, 2, 0)),
            Edit::Paint(NodeId(10), Cell::new(3, 1, 0)),
            Edit::SetStart(Some(NodeId(8))),
        ])
        .unwrap();
    // Same typed IDs but a visibly different long, stacked side silhouette.
    let second = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(8), Cell::new(-2, -3, 0)),
            Edit::Paint(NodeId(10), Cell::new(-2, 2, 4)),
            Edit::Paint(NodeId(12), Cell::new(0, 5, -2)),
            Edit::SetStart(Some(NodeId(8))),
        ])
        .unwrap();
    let custom_geometry = custom_map();
    project
        .add_map("Abbey".into(), enclosed_fixture(first))
        .unwrap();
    project
        .add_map("Annex".into(), enclosed_fixture(second))
        .unwrap();
    let custom = project.add_map("Custom".into(), custom_geometry).unwrap();
    project.save(root.path()).unwrap();
    let e = Editor::new(
        Session::open(root.path(), None).unwrap(),
        crate::shortcuts::Keymap::for_capture(),
        None,
        None,
    );
    let images = TextureRecorder::default();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1366., 768.) / 1.5)
        .with_pixels_per_point(1.5)
        .with_step_dt(1. / 30.)
        .with_max_steps(50)
        .renderer(images.clone())
        .build_ui_state(
            |ui, editor| {
                crate::shortcuts::route(ui.ctx(), editor);
                crate::workspace::show(ui, editor);
            },
            e,
        );
    h.run();
    click(&mut h, "Geometry");
    click(&mut h, "Front");
    direction(&h, Side);
    let (initial, initial_texture) = image(&h);
    let initial_pixels = images.pixels(&h);
    assert_eq!((initial.map, initial.revision), (MapId(1), 0));

    let base = h.state().session.map().dungeon().clone();
    let height = base.dimensions().wall_height_mm;
    assert!(h
        .state_mut()
        .session
        .set_wall_height(MapId(1), height + 200)
        .unwrap());
    h.run();
    let (edit, edit_texture) = image(&h);
    assert_eq!(
        (edit.map, edit.revision, edit.direction),
        (MapId(1), 1, Side)
    );
    assert_ne!(edit_texture, initial_texture);
    assert_eq!(edit.raster, initial.raster);
    let edit_pixels = images.pixels(&h);
    assert_ne!(edit_pixels, initial_pixels);
    assert!(h.state_mut().session.undo());
    h.run();
    let (undo, undo_texture) = image(&h);
    assert_eq!(undo, initial);
    assert_ne!(undo_texture, edit_texture);
    assert_eq!(images.pixels(&h), initial_pixels);
    assert!(h.state_mut().session.redo());
    h.run();
    let (redo, redo_texture) = image(&h);
    assert_eq!(redo, edit);
    assert_ne!(redo_texture, undo_texture);
    assert_eq!(images.pixels(&h), edit_pixels);

    assert!(h.state_mut().session.open_map(MapId(2)));
    h.run();
    let (other, other_texture) = image(&h);
    assert_eq!(
        (other.map, other.revision, other.direction),
        (MapId(2), 0, Side)
    );
    assert_ne!(other_texture, redo_texture);
    assert_eq!(other.raster, edit.raster);
    let other_pixels = images.pixels(&h);
    assert_ne!(other_pixels, edit_pixels);
    assert_ne!(other_pixels, initial_pixels);
    assert!(h.state_mut().session.open_map(MapId(1)));
    h.run();
    assert_eq!(image(&h).0, edit);
    assert_ne!(image(&h).1, other_texture);
    assert_eq!(images.pixels(&h), edit_pixels);

    // A custom map must render its own texture, not retain the previous
    // ordinary map picture. Switching from it back to ordinary starts fitted.
    assert!(h.state_mut().session.open_map(custom));
    h.run();
    direction(&h, Side);
    let custom_key = image(&h).0;
    assert_eq!(
        (custom_key.map, custom_key.revision, custom_key.camera),
        (custom, 0, None)
    );
    let custom_pixels = images.pixels(&h);
    assert_ne!(custom_pixels, other_pixels);
    assert!(custom_pixels
        .pixels
        .contains(&egui::Color32::from_rgb(193, 161, 255)));
    assert!(h.state_mut().session.open_map(MapId(2)));
    h.run();
    assert_eq!(images.pixels(&h), other_pixels);
    let blank = h.state_mut().session.add_map("Empty").unwrap();
    assert!(h.state_mut().session.open_map(blank));
    h.run();
    direction(&h, Side);
    assert!(h.query_by_label("No geometry to show.").is_some());
    assert!(h.state().play.geometry.as_ref().unwrap().image.is_none());
    assert!(h.state_mut().session.open_map(MapId(2)));
    h.run();
    assert_eq!(image(&h).0.map, MapId(2));
    assert_eq!(images.pixels(&h), other_pixels);

    let next = tempfile::tempdir().unwrap();
    let fresh = corridor(next.path(), Some(NodeId(10))).session;
    h.state_mut().replace_session(fresh);
    h.run();
    assert!(h.state().play.geometry.is_none());
    click(&mut h, "Geometry");
    direction(&h, Front);
    assert_eq!(image(&h).0.map, MapId(1));
}

fn custom_map() -> Dungeon {
    use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
    use bdrpg::spatial::Elevation;
    Dungeon::default()
        .edited(&[
            Edit::SetExteriorWalls(false),
            Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
            Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(1),
                Surface {
                    min: [3, 1],
                    max: [5, 3],
                    level: Elevation::from_level(7),
                },
            )),
        ])
        .unwrap()
}

#[test]
fn custom_only_and_mixed_geometry_upload_real_pixels_without_enabling_preview() {
    use crate::preview::scene::render_orthographic;
    use OrthographicView::{Front, Isometric, Side, Top};
    let purple = egui::Color32::from_rgb(193, 161, 255);
    let void = egui::Color32::from_rgb(28, 33, 43);
    for scale in [1., 1.5] {
        for deck in [
            custom_map(),
            custom_map().edited(&[Edit::Erase(NodeId(1))]).unwrap(),
        ] {
            let custom_only = deck.floors().is_empty();
            let root = tempfile::tempdir().unwrap();
            let saved = root.path().join("project.json");
            let e = editor(root.path(), deck.clone());
            let saved_bytes = std::fs::read(&saved).unwrap();
            let expected_tool = e.session.tool;
            let expected_elevation = e.session.elevation;
            let (mut h, images) = navigation_harness(e, scale);
            click(&mut h, "Geometry");
            let mut prior = None;
            for view in [Front, Side, Top, Isometric] {
                match view {
                    Front => {}
                    Side => click(&mut h, "Front"),
                    Top => click(&mut h, "Side"),
                    Isometric => click(&mut h, "Isometric view"),
                }
                direction(&h, view);
                let key = image(&h).0;
                let fitted = images.pixels(&h);
                let case = format!("scale {scale}, custom-only {custom_only}, {view:?}");
                assert!(fitted.pixels.contains(&purple), "fit: {case}");
                // Front and Side of a single flat rectangle can have the
                // same normalized fitted silhouette. Top and Iso are not
                // edge-on; their image changes are independently meaningful.
                if matches!(view, Top | Isometric) {
                    assert_ne!(&fitted, prior.as_ref().unwrap(), "projection: {case}");
                }
                prior = Some(fitted.clone());
                // Zoom out to 70% of the fitted scale. Fit uses at most 88%
                // of each picture axis, so the silhouette has ample room to
                // pan without either clipping it away or filling the entire
                // picture with one material (which can legitimately leave a
                // pan visually unchanged).
                let rect = navigation_rect(&h);
                let at = rect.center();
                hover(&mut h, at);
                let rate = h.ctx.options(|o| o.input_options.scroll_zoom_speed);
                batch(&mut h, vec![wheel(0.7_f32.ln() / rate)]);
                h.run();
                let zoom_camera = image(&h).0.camera.unwrap();
                let zoomed = images.pixels(&h);
                assert_ne!(zoomed, fitted, "wheel: {case}");
                assert!(zoomed.pixels.contains(&purple), "zoomed surface: {case}");
                assert!(zoomed.pixels.contains(&void), "zoomed margin: {case}");

                let end = at + rect.size() * egui::vec2(0.10, 0.08);
                let delta = [
                    f64::from(end.x - at.x) / f64::from(rect.width()) * key.raster[0] as f64,
                    f64::from(end.y - at.y) / f64::from(rect.height()) * key.raster[1] as f64,
                ];
                let mut expected = zoom_camera;
                assert!(expected.pan(key.raster, delta), "pan delta: {case}");
                batch(&mut h, vec![middle(at, true)]);
                batch(&mut h, vec![Event::PointerMoved(end)]);
                batch(&mut h, vec![middle(end, false)]);
                h.run();
                assert_eq!(image(&h).0.camera, Some(expected), "pan camera: {case}");
                let panned = images.pixels(&h);
                assert!(panned.pixels.contains(&purple), "panned surface: {case}");
                assert!(panned.pixels.contains(&void), "panned margin: {case}");
                assert_ne!(panned, zoomed, "pan pixels: {case}");
                let session = &h.state().session;
                let projected = render_orthographic(
                    session.compiled(),
                    session.map().dungeon().layout(),
                    view,
                    key.raster,
                    Some(expected),
                )
                .unwrap()
                .0;
                assert_eq!(panned.as_ref(), &projected, "pan projection: {case}");
                click(&mut h, "Fit");
                direction(&h, view);
                assert_eq!(image(&h).0, key, "fit key: {case}");
                assert_eq!(images.pixels(&h), fitted, "fit pixels: {case}");
            }
            click(&mut h, "Preview");
            assert!(h.state().play.geometry.is_none());
            assert!(h
                .query_by_label("Preview needs a map without custom surfaces.")
                .is_some());
            let e = h.state();
            assert!(!e.play.active());
            assert!(e.play.walk.is_none());
            assert_eq!(e.session.map().dungeon(), &deck);
            assert_eq!(e.session.revision(), 0);
            assert!(!e.session.can_undo());
            assert_eq!(e.session.tool, expected_tool);
            assert_eq!(e.session.elevation, expected_elevation);
            assert_eq!(std::fs::read(&saved).unwrap(), saved_bytes);
        }
    }
}

#[test]
fn custom_geometry_preserves_manual_view_when_ordinary_floor_is_erased_and_restored() {
    let root = tempfile::tempdir().unwrap();
    let deck = custom_map();
    let (mut h, images) = navigation_harness(editor(root.path(), deck.clone()), 1.5);
    click(&mut h, "Geometry");
    click(&mut h, "Front");
    click(&mut h, "Side");
    direction(&h, OrthographicView::Top);
    let at = navigation_rect(&h).center();
    hover(&mut h, at);
    batch(&mut h, vec![wheel(-40.)]);
    h.run();
    let before = image(&h).0;
    assert!(before.camera.is_some());
    let before_pixels = images.pixels(&h);
    {
        let s = &mut h.state_mut().session;
        s.tool = Tool::Erase;
        s.begin_stroke((0.5, 0.5));
        assert!(s.finish_stroke().unwrap());
        assert!(s.map().dungeon().floors().is_empty());
        assert_eq!(
            s.map().dungeon().layout().custom_surfaces(),
            deck.layout().custom_surfaces()
        );
    }
    h.run();
    let erased = image(&h).0;
    assert_eq!(erased.camera, before.camera);
    assert_ne!(erased.revision, before.revision);
    let erased_pixels = images.pixels(&h);
    assert_ne!(erased_pixels, before_pixels);
    assert!(erased_pixels
        .pixels
        .contains(&egui::Color32::from_rgb(193, 161, 255)));
    assert!(h.state_mut().session.undo());
    h.run();
    assert_eq!(image(&h).0, before);
    assert_eq!(images.pixels(&h), before_pixels);
    assert_eq!(h.state().session.map().dungeon(), &deck);
    assert!(h.state_mut().session.redo());
    h.run();
    assert_eq!(image(&h).0, erased);
    assert_eq!(images.pixels(&h), erased_pixels);
    assert!(h.state().session.map().dungeon().floors().is_empty());
    assert_eq!(
        h.state().session.map().dungeon().layout().custom_surfaces(),
        deck.layout().custom_surfaces()
    );
    direction(&h, OrthographicView::Top);
}

#[test]
fn geometry_controls_fit_the_narrow_short_dock_and_resize_the_texture() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = harness_at(corridor(root.path(), Some(NodeId(8))), scale);
        let right = egui::Id::new("right");
        let mut column = PanelState::load(&h.ctx, right).unwrap();
        column.outer_rect.min.x = column.outer_rect.max.x - 170.;
        h.ctx.data_mut(|d| d.insert_persisted(right, column));
        h.run();
        assert!(visible(&h, "Geometry"));
        click(&mut h, "Geometry");
        let id = egui::Id::new("preview_geometry");
        let (large, large_texture) = image(&h);
        let mut dock = PanelState::load(&h.ctx, id).unwrap();
        dock.outer_rect.max.y = dock.outer_rect.min.y + 150.;
        h.ctx.data_mut(|d| d.insert_persisted(id, dock));
        h.run();
        let rect = PanelState::load(&h.ctx, id).unwrap().outer_rect;
        assert!(rect.width() <= 171.);
        assert!(rect.height() <= 151., "short dock {rect:?} at {scale}×");
        for (label, caption) in [
            ("Preview", "Preview"),
            ("Front", "Front"),
            ("Fit", "Fit"),
            ("Frame selected", "Frame"),
            ("Isometric view", "Iso"),
        ] {
            assert!(rect.contains_rect(h.get_by_label(label).rect()));
            assert!(visible(&h, caption), "{caption} at scale {scale}");
        }
        assert!(image(&h).0.raster[1] < large.raster[1]);
        assert_ne!(image(&h).1, large_texture);
        let before = image(&h).1;
        click(&mut h, "Front");
        direction(&h, OrthographicView::Side);
        assert_ne!(image(&h).1, before);
        click(&mut h, "Side");
        direction(&h, OrthographicView::Top);
        assert!(visible(&h, "Top"));
        click(&mut h, "Isometric view");
        direction(&h, OrthographicView::Isometric);
        let rect = PanelState::load(&h.ctx, id).unwrap().outer_rect;
        assert!(rect.width() <= 171. && rect.height() <= 151.);
        for (label, caption) in [
            ("Preview", "Preview"),
            ("Isometric", "Isometric"),
            ("Fit", "Fit"),
            ("Frame selected", "Frame"),
            ("Isometric view", "Iso"),
        ] {
            assert!(rect.contains_rect(h.get_by_label(label).rect()));
            assert!(visible(&h, caption), "{caption} at scale {scale}");
        }
        assert!(image(&h).0.raster.into_iter().all(|n| n >= 16));
        click(&mut h, "Isometric");
        direction(&h, OrthographicView::Front);
        click(&mut h, "Preview");
        assert!(h.query_by_label("Play").is_some());
    }
}

#[test]
fn geometry_rejects_interrupted_and_misdirected_pointer_owners() {
    use Event::PointerMoved;
    use OrthographicView::{Front, Side};
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = harness_at(corridor(root.path(), Some(NodeId(8))), scale);
        let entry = h.get_by_label("Geometry").rect().center();
        let (frame, view) = h.state().canvas.drawn.unwrap();
        let map_at = view.to_screen(frame, egui::pos2(3.5, 2.5));
        assert!(frame.contains(map_at));
        h.state_mut().session.tool = Tool::Select;
        // Neither a batch beginning in the map nor an old press retargets Geometry.
        batch(
            &mut h,
            vec![
                PointerMoved(map_at),
                native::primary(map_at, true),
                native::primary(map_at, false),
                PointerMoved(entry),
                native::primary(entry, true),
                native::primary(entry, false),
            ],
        );
        h.run();
        assert!(h.state().play.geometry.is_none());
        batch(
            &mut h,
            vec![PointerMoved(entry), native::primary(entry, true)],
        );
        h.key_press(Key::Escape);
        h.step();
        batch(&mut h, vec![native::primary(entry, false)]);
        h.run();
        assert!(h.state().play.geometry.is_none());
        assert!(h.state().play.walk.is_none());

        click(&mut h, "Geometry");
        direction(&h, Front);
        let at = h.get_by_label("Front").rect().center();
        let back = h.get_by_label("Preview").rect().center();
        for (start, end) in [(at, back), (back, at)] {
            batch(
                &mut h,
                vec![
                    PointerMoved(start),
                    native::primary(start, true),
                    native::primary(start, false),
                    PointerMoved(end),
                ],
            );
            direction(&h, Front);
        }
        batch(&mut h, vec![PointerMoved(at), native::primary(at, true)]);
        batch(
            &mut h,
            vec![PointerMoved(back), native::primary(back, false)],
        );
        direction(&h, Front);
        for key in [Key::Escape, Key::Tab] {
            batch(&mut h, vec![PointerMoved(at), native::primary(at, true)]);
            h.key_press(key);
            h.step();
            batch(&mut h, vec![native::primary(at, false)]);
            direction(&h, Front);
        }
        batch(&mut h, vec![PointerMoved(at), native::primary(at, true)]);
        h.input_mut().focused = false;
        batch(&mut h, vec![Event::WindowFocused(false)]);
        h.input_mut().focused = true;
        batch(
            &mut h,
            vec![Event::WindowFocused(true), native::primary(at, false)],
        );
        direction(&h, Front);

        // An edit plus undo returns to the same revision, not to the old click token.
        batch(&mut h, vec![PointerMoved(at), native::primary(at, true)]);
        let s = &mut h.state_mut().session;
        assert!(s
            .set_exterior_walls(!s.map().dungeon().exterior_walls())
            .unwrap());
        h.step();
        assert!(h.state_mut().session.undo());
        h.step();
        batch(&mut h, vec![native::primary(at, false)]);
        direction(&h, Front);
        assert!(h.state().session.can_redo());

        // Switching away from and back to the same-ID map also drops a press.
        batch(&mut h, vec![PointerMoved(at), native::primary(at, true)]);
        assert!(h.state_mut().session.open_map(MapId(2)));
        h.step();
        assert!(h.state_mut().session.open_map(MapId(1)));
        h.step();
        batch(&mut h, vec![native::primary(at, false)]);
        direction(&h, Front);

        // Collapsing the dock drops its input, not the selected presentation mode.
        batch(&mut h, vec![PointerMoved(at), native::primary(at, true)]);
        h.state_mut().right_open = false;
        h.step();
        h.state_mut().right_open = true;
        h.step();
        batch(&mut h, vec![native::primary(at, false)]);
        h.run();
        direction(&h, Front);
        click(&mut h, "Front");
        direction(&h, Side);

        let iso = h.get_by_label("Isometric view").rect().center();
        let fit = h.get_by_label("Fit").rect().center();
        // The new button uses the same raw press/release ownership as the
        // standard cycle. An old Fit press cannot be released onto Iso.
        batch(&mut h, vec![PointerMoved(fit), native::primary(fit, true)]);
        batch(&mut h, vec![PointerMoved(iso), native::primary(iso, false)]);
        direction(&h, Side);
        batch(&mut h, vec![PointerMoved(iso), native::primary(iso, true)]);
        h.key_press(Key::Escape);
        h.step();
        batch(&mut h, vec![native::primary(iso, false)]);
        h.run();
        direction(&h, Side);
        batch(&mut h, vec![PointerMoved(iso), native::primary(iso, true)]);
        assert!(h.state_mut().session.open_map(MapId(2)));
        h.step();
        assert!(h.state_mut().session.open_map(MapId(1)));
        h.step();
        batch(&mut h, vec![native::primary(iso, false)]);
        h.run();
        direction(&h, Side);
        click(&mut h, "Isometric view");
        direction(&h, OrthographicView::Isometric);
        assert_eq!(h.state().session.revision(), 0);
        assert!(h.state().session.can_redo());
    }
}

#[test]
fn geometry_waits_for_paste_stroke_marquee_menu_and_text_owners() {
    use crate::canvas::MapMode;
    use Event::PointerMoved;
    use OrthographicView::{Front, Side};
    for (scale, mode_label, mode) in [
        (1., "Pointer", MapMode::Pointer),
        (1.5, "Pointer", MapMode::Pointer),
        (1., "Move", MapMode::Move),
        (1.5, "Move", MapMode::Move),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut e = corridor(root.path(), Some(NodeId(8)));
        e.session.tool = Tool::Select;
        let map = e.session.map_id();
        e.canvas.selecting.begin_marquee(map, (3, 1));
        let _ = e.canvas.selecting.finish_marquee(&e.session);
        assert!(e.session.copy(&e.canvas.selecting.selection(map).unwrap()));
        let copy = e.session.clipboard().unwrap().clone();
        e.canvas.selecting.start_pasting();
        let (mut h, images) = navigation_harness(e, scale);
        assert!(h.get_by_label("Geometry").accesskit_node().is_disabled());
        h.get_by_label("Geometry").click_accesskit();
        h.run();
        assert!(h.state().play.geometry.is_none());
        assert!(h.state().canvas.selecting.pasting());
        h.state_mut().canvas.selecting.stop_pasting();
        h.run();
        click(&mut h, "Geometry");
        direction(&h, Front);
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(-40.)]);
        h.run();
        assert!(image(&h).0.camera.is_some());

        h.state_mut().canvas.selecting.start_pasting();
        h.run();
        assert!(h.get_by_label("Front").accesskit_node().is_disabled());
        assert!(h.get_by_label("Preview").accesskit_node().is_disabled());
        blocked_navigation(&mut h, &images);
        assert!(h.state().canvas.selecting.pasting());
        click(&mut h, "Front");
        direction(&h, Front);
        assert!(h.state().canvas.selecting.pasting());
        assert_eq!(h.state().session.clipboard(), Some(&copy));
        h.state_mut().canvas.selecting.stop_pasting();
        h.run();

        let before = h.state().session.map().dungeon().clone();
        h.state_mut().session.tool = Tool::Erase;
        let (frame, view) = h.state().canvas.drawn.unwrap();
        let at = view.to_screen(frame, egui::pos2(3.5, 2.5));
        assert!(frame.contains(at));
        batch(&mut h, vec![PointerMoved(at), native::primary(at, true)]);
        assert!(h.state().session.stroke().is_some());
        h.step();
        assert!(h.get_by_label("Front").accesskit_node().is_disabled());
        blocked_navigation(&mut h, &images);
        assert!(h.state().session.stroke().is_some());
        h.get_by_label("Front").click_accesskit();
        h.step();
        direction(&h, Front);
        assert!(h.state().session.stroke().is_some());
        assert_eq!(h.state().session.map().dungeon(), &before);
        batch(&mut h, vec![native::primary(at, false)]);
        h.run();
        assert!(!h
            .state()
            .session
            .map()
            .dungeon()
            .floors()
            .contains_key(&NodeId(8)));
        assert!(h.state_mut().session.undo());
        h.run();
        assert_eq!(h.state().session.map().dungeon(), &before);

        h.state_mut().session.tool = Tool::Select;
        batch(&mut h, vec![PointerMoved(at), native::primary(at, true)]);
        assert!(h.state().canvas.selecting.marquee_active());
        h.step();
        blocked_navigation(&mut h, &images);
        assert!(h.state().canvas.selecting.marquee_active());
        h.get_by_label("Front").click_accesskit();
        h.step();
        direction(&h, Front);
        assert!(h.state().canvas.selecting.marquee_active());
        batch(&mut h, vec![native::primary(at, false)]);
        h.run();
        assert!(!h.state().canvas.selecting.marquee_active());

        // Both non-authoring modes retain their held primary owner. Geometry
        // controls, wheel and middle input cannot move the picture behind it.
        click(&mut h, mode_label);
        assert_eq!(h.state().canvas.mode(), mode);
        let (frame, view) = h.state().canvas.drawn.unwrap();
        let at = view.to_screen(frame, egui::pos2(3.5, 2.5));
        assert!(frame.contains(at));
        batch(&mut h, vec![PointerMoved(at), native::primary(at, true)]);
        assert!(h.state().canvas.non_pencil_primary_active());
        h.step();
        assert!(h.get_by_label("Front").accesskit_node().is_disabled());
        blocked_navigation_with_map_motion(&mut h, &images, (mode == MapMode::Move).then_some(at));
        assert!(h.state().canvas.non_pencil_primary_active());
        h.get_by_label("Front").click_accesskit();
        h.step();
        direction(&h, Front);
        let end = navigation_rect(&h).center();
        batch(&mut h, vec![PointerMoved(end), native::primary(end, false)]);
        h.run();
        assert!(!h.state().canvas.non_pencil_primary_active());
        let expected_center = if mode == MapMode::Move {
            view.center - (end - at) / view.zoom
        } else {
            view.center
        };
        let (center, zoom) = map_camera(&h);
        assert!((center - expected_center).length() < 0.002);
        assert_eq!(zoom, view.zoom);
        assert_eq!(h.state().canvas.mode(), mode);
        assert!(!h.get_by_label("Front").accesskit_node().is_disabled());

        click(&mut h, "View");
        assert!(egui::Popup::is_any_open(&h.ctx));
        assert!(h.get_by_label("Front").accesskit_node().is_disabled());
        blocked_navigation(&mut h, &images);
        // A foreign pointer gesture may dismiss the popup under the existing
        // egui policy. Re-establish it before checking a different control.
        if !egui::Popup::is_any_open(&h.ctx) {
            click(&mut h, "View");
        }
        assert!(egui::Popup::is_any_open(&h.ctx));
        click(&mut h, "Front");
        direction(&h, Front);
        if egui::Popup::is_any_open(&h.ctx) {
            h.key_press(Key::Escape);
            h.run();
        }
        // A focused numeric field gets its keys, not a read-only presentation action.
        h.get_by_role(egui::accesskit::Role::SpinButton).click();
        h.run();
        assert!(h
            .get_by_role(egui::accesskit::Role::SpinButton)
            .is_focused());
        assert!(h.ctx.text_edit_focused());
        assert!(h.get_by_label("Front").accesskit_node().is_disabled());
        blocked_navigation(&mut h, &images);
        if !h.ctx.text_edit_focused() {
            h.get_by_role(egui::accesskit::Role::SpinButton).click();
            h.run();
        }
        assert!(h.ctx.text_edit_focused());
        h.get_by_label("Front").click_accesskit();
        h.step();
        direction(&h, Front);
        h.key_press(Key::Escape);
        h.run();
        let camera = image(&h).0.camera;
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(60.)]);
        h.run();
        assert_ne!(image(&h).0.camera, camera);
        click(&mut h, "Front");
        direction(&h, Side);
        assert_eq!(h.state().canvas.mode(), mode);
        assert_eq!(h.state().session.map().dungeon(), &before);
        assert_eq!(h.state().session.revision(), 0);
        assert_eq!(h.state().session.clipboard(), Some(&copy));
        assert!(h.state().session.can_redo());
    }
}

// Use the draw command for the actual uploaded texture, not a guessed dock rectangle.
fn navigation_rect(h: &Harness<'_, Editor>) -> egui::Rect {
    let id = image(h).1;
    h.output()
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect)
                if rect
                    .brush
                    .as_ref()
                    .is_some_and(|brush| brush.fill_texture_id == id) =>
            {
                assert!(shape.clip_rect.contains(rect.rect.center()));
                Some(rect.rect)
            }
            _ => None,
        })
        .expect("actual Geometry image")
}

fn navigation_harness(editor: Editor, scale: f32) -> (Harness<'static, Editor>, TextureRecorder) {
    let physical = if scale == 1. {
        egui::vec2(1280., 720.)
    } else {
        egui::vec2(1366., 768.)
    };
    let images = TextureRecorder::default();
    let mut h = Harness::builder()
        .with_size(physical / scale)
        .with_pixels_per_point(scale)
        .with_step_dt(1. / 30.)
        .with_max_steps(50)
        .renderer(images.clone())
        .build_ui_state(
            |ui, editor| {
                crate::shortcuts::route(ui.ctx(), editor);
                crate::workspace::show(ui, editor);
            },
            editor,
        );
    h.run();
    (h, images)
}

fn middle(pos: egui::Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Middle,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn wheel(points: f32) -> Event {
    Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0., points),
        modifiers: egui::Modifiers::NONE,
        phase: egui::TouchPhase::Move,
    }
}

fn hover(h: &mut Harness<'_, Editor>, pos: egui::Pos2) {
    batch(h, vec![Event::PointerMoved(pos)]);
    h.run();
}

fn blocked_navigation(h: &mut Harness<'_, Editor>, images: &TextureRecorder) {
    blocked_navigation_with_map_motion(h, images, None);
}

fn blocked_navigation_with_map_motion(
    h: &mut Harness<'_, Editor>,
    images: &TextureRecorder,
    primary_start: Option<egui::Pos2>,
) {
    let key = image(h).0;
    assert!(key.camera.is_some()); // Fit would otherwise be a no-op.
    let pixels = images.pixels(h);
    let model = h.state().session.map().dungeon().clone();
    let revision = h.state().session.revision();
    let tool = h.state().session.tool;
    let copy = h.state().session.clipboard().cloned();
    let map_view = map_camera(h);
    for label in ["Fit", "Isometric view"] {
        assert!(h.get_by_label(label).accesskit_node().is_disabled());
        h.get_by_label(label).click_accesskit();
        h.step();
        assert_eq!(image(h).0, key);
        assert_eq!(images.pixels(h), pixels);
    }
    // Actual previous rendered rectangle; settle hover before the wheel so
    // a refused mixed-pane batch alone cannot satisfy the wheel witness.
    let at = navigation_rect(h).center();
    hover(h, at);
    batch(h, vec![wheel(70.)]);
    h.run();
    assert_eq!(image(h).0, key);
    assert_eq!(images.pixels(h), pixels);
    assert!(h.get_by_label("Fit").accesskit_node().is_disabled());
    let end = at + egui::vec2(26., 12.);
    batch(
        h,
        vec![
            middle(at, true),
            Event::PointerMoved(end),
            middle(end, false),
        ],
    );
    h.run();
    assert_eq!(image(h).0, key);
    assert_eq!(images.pixels(h), pixels);
    assert_eq!(h.state().session.map().dungeon(), &model);
    assert_eq!(h.state().session.revision(), revision);
    assert_eq!(h.state().session.tool, tool);
    assert_eq!(h.state().session.clipboard(), copy.as_ref());
    let (center, zoom) = map_camera(h);
    assert_eq!(zoom, map_view.1);
    if let Some(start) = primary_start {
        // The accepted Move primary follows the actual ordered cursor across
        // panes while the Geometry camera remains exactly unchanged.
        assert!((center - (map_view.0 - (end - start) / zoom)).length() < 0.002);
    } else {
        assert_eq!(center, map_view.0);
    }
}

fn map_camera(h: &Harness<'_, Editor>) -> (egui::Vec2, f32) {
    let view = h.state().canvas.drawn.unwrap().1;
    (view.center, view.zoom)
}

#[test]
fn geometry_navigation_updates_actual_texture_about_cursor_and_keyboard_fit() {
    use crate::preview::scene::render_orthographic;
    use OrthographicView::{Front, Isometric, Side, Top};
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut e = corridor(root.path(), Some(NodeId(8)));
        let saved = std::fs::read(root.path().join("project.json")).unwrap();
        let original = e.session.map().dungeon().clone();
        let height = original.dimensions().wall_height_mm;
        let map = e.session.map_id();
        assert!(e.session.set_wall_height(map, height + 200).unwrap());
        assert!(e
            .session
            .set_exterior_walls(!original.exterior_walls())
            .unwrap());
        let future = e.session.map().dungeon().clone();
        assert!(e.session.undo());
        let model = e.session.map().dungeon().clone();
        let revision = e.session.revision();
        e.session.tool = Tool::Select;
        e.canvas.selecting.begin_marquee(map, (3, 1));
        let _ = e.canvas.selecting.finish_marquee(&e.session);
        let selected = e.canvas.selecting.selection(map).unwrap();
        assert!(e.session.copy(&selected));
        assert!(e.session.rotate_clipboard());
        let copy = e.session.clipboard().unwrap().clone();
        let orientation = e.session.orientation();
        let target = Target::Tile(NodeId(8));
        e.inventory = Some(Default::default());
        e.canvas.inspection.select(map, target);
        assert_eq!(e.inspected(), Some(target));
        let elevation = e.session.elevation;
        let (mut h, images) = navigation_harness(e, scale);
        click(&mut h, "Geometry");
        let map_view = map_camera(&h);
        let front_baseline = images.pixels(&h);
        for (index, view) in [Front, Side, Top, Isometric].into_iter().enumerate() {
            if view == Isometric {
                direction(&h, Front);
                // Enter from a manually positioned Front view, not an already
                // fitted camera; changing projection must actually refit.
                let at = navigation_rect(&h).center();
                hover(&mut h, at);
                batch(&mut h, vec![wheel(40.)]);
                h.run();
                assert!(image(&h).0.camera.is_some());
                h.get_by_label("Isometric view").focus();
                h.run();
                assert!(h.get_by_label("Isometric view").is_focused());
                h.key_press(if scale == 1. { Key::Space } else { Key::Enter });
                h.run();
            }
            direction(&h, view);
            assert_eq!(
                h.get_by_label("Isometric view").accesskit_node().toggled(),
                Some(if view == Isometric {
                    egui::accesskit::Toggled::True
                } else {
                    egui::accesskit::Toggled::False
                })
            );
            let (key, _) = image(&h);
            assert!(key.camera.is_none());
            let baseline = images.pixels(&h);
            let (fit_pixels, mut expected) = render_orthographic(
                h.state().session.compiled(),
                h.state().session.map().dungeon().layout(),
                view,
                key.raster,
                None,
            )
            .unwrap();
            assert_eq!(baseline.as_ref(), &fit_pixels);
            let rect = navigation_rect(&h);
            let at = rect.min + rect.size() * egui::vec2(0.28, 0.61);
            hover(&mut h, at);
            let points = 66.;
            let rate = h.ctx.options(|o| o.input_options.scroll_zoom_speed);
            // Known raster/display ratio; the renderer's independent math tests
            // establish what its camera operations mean.
            let anchor = [
                f64::from(at.x - rect.min.x) / f64::from(rect.width()) * key.raster[0] as f64,
                f64::from(at.y - rect.min.y) / f64::from(rect.height()) * key.raster[1] as f64,
            ];
            assert!(expected.zoom_about(key.raster, anchor, (points * f64::from(rate)).exp()));
            batch(&mut h, vec![wheel(points as f32)]);
            h.run();
            assert_eq!(image(&h).0.camera, Some(expected));
            let zoomed = images.pixels(&h);
            assert_ne!(zoomed, baseline);
            assert_eq!(
                zoomed.as_ref(),
                &render_orthographic(
                    h.state().session.compiled(),
                    h.state().session.map().dungeon().layout(),
                    view,
                    key.raster,
                    Some(expected)
                )
                .unwrap()
                .0
            );

            let at_end = at + egui::vec2(19., 11.);
            let delta = [
                f64::from(at_end.x - at.x) / f64::from(rect.width()) * key.raster[0] as f64,
                f64::from(at_end.y - at.y) / f64::from(rect.height()) * key.raster[1] as f64,
            ];
            assert!(expected.pan(key.raster, delta));
            if index == 1 {
                batch(
                    &mut h,
                    vec![
                        middle(at, true),
                        Event::PointerMoved(at_end),
                        middle(at_end, false),
                    ],
                );
            } else {
                batch(&mut h, vec![middle(at, true)]);
                batch(&mut h, vec![Event::PointerMoved(at_end)]);
                batch(&mut h, vec![middle(at_end, false)]);
            }
            h.run();
            assert_eq!(image(&h).0.camera, Some(expected));
            let panned = images.pixels(&h);
            assert_ne!(panned, zoomed);
            assert_eq!(
                panned.as_ref(),
                &render_orthographic(
                    h.state().session.compiled(),
                    h.state().session.map().dungeon().layout(),
                    view,
                    key.raster,
                    Some(expected)
                )
                .unwrap()
                .0
            );
            // A second off-center zoom uses the already manually panned camera,
            // not the fitted centre or the first wheel's anchor.
            let second = rect.min + rect.size() * egui::vec2(0.72, 0.32);
            hover(&mut h, second);
            let second_anchor = [
                f64::from(second.x - rect.min.x) / f64::from(rect.width()) * key.raster[0] as f64,
                f64::from(second.y - rect.min.y) / f64::from(rect.height()) * key.raster[1] as f64,
            ];
            assert!(expected.zoom_about(key.raster, second_anchor, (-45. * f64::from(rate)).exp()));
            batch(&mut h, vec![wheel(-45.)]);
            h.run();
            assert_eq!(image(&h).0.camera, Some(expected));
            let zoomed_again = images.pixels(&h);
            assert_ne!(zoomed_again, panned);
            assert_eq!(
                zoomed_again.as_ref(),
                &render_orthographic(
                    h.state().session.compiled(),
                    h.state().session.map().dungeon().layout(),
                    view,
                    key.raster,
                    Some(expected)
                )
                .unwrap()
                .0
            );
            assert_eq!(map_camera(&h), map_view);
            if view == Isometric {
                // Choosing the already-active mode never acts as a hidden Fit.
                let manual = image(&h).0;
                click(&mut h, "Isometric view");
                direction(&h, Isometric);
                assert_eq!(image(&h).0, manual);
                assert_eq!(images.pixels(&h), zoomed_again);
            }
            h.get_by_label("Fit").focus();
            h.run();
            assert!(h.get_by_label("Fit").is_focused());
            h.key_press(if index == 1 { Key::Enter } else { Key::Space });
            h.run();
            assert!(image(&h).0.camera.is_none());
            assert_eq!(images.pixels(&h), baseline);
            if view == Isometric {
                // The standard cycle must leave *manual* Iso for a freshly
                // fitted Front rather than inserting Iso into the cycle.
                let at = navigation_rect(&h).center();
                hover(&mut h, at);
                batch(&mut h, vec![wheel(-40.)]);
                h.run();
                assert!(image(&h).0.camera.is_some());
            }
            click(&mut h, view.label());
        }
        direction(&h, Front);
        assert!(image(&h).0.camera.is_none());
        assert_eq!(images.pixels(&h), front_baseline);
        let e = h.state();
        assert_eq!(e.session.map().dungeon(), &model);
        assert_eq!(e.session.revision(), revision);
        assert_eq!(
            (e.session.tool, e.session.elevation),
            (Tool::Select, elevation)
        );
        assert_eq!(e.session.clipboard(), Some(&copy));
        assert_eq!(e.session.orientation(), orientation);
        assert_eq!(e.canvas.selecting.selection(map), Some(selected));
        assert_eq!(e.inspected(), Some(target));
        assert!(e.play.walk.is_none());
        assert!(e.session.can_undo() && e.session.can_redo());
        assert_eq!(
            std::fs::read(root.path().join("project.json")).unwrap(),
            saved
        );
        let s = &mut h.state_mut().session;
        assert!(s.undo());
        assert_eq!(s.map().dungeon(), &original);
        assert!(s.redo());
        assert_eq!(s.map().dungeon(), &model);
        assert!(s.redo());
        assert_eq!(s.map().dungeon(), &future);
    }
}

#[test]
fn geometry_navigation_resets_on_owner_changes_but_refreshes_manual_camera() {
    use OrthographicView::{Front, Isometric, Side, Top};
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(8), Cell::new(3, 2, 0)),
                Edit::Paint(NodeId(10), Cell::new(3, 1, 0)),
                Edit::SetStart(Some(NodeId(8))),
            ])
            .unwrap();
        let (mut h, images) =
            navigation_harness(editor(root.path(), enclosed_fixture(dungeon)), scale);
        click(&mut h, "Geometry");
        click(&mut h, "Front");
        direction(&h, Side);
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(-40.)]);
        h.run();
        let before = image(&h).0;
        assert!(before.camera.is_some());
        let before_pixels = images.pixels(&h);
        let height = h
            .state()
            .session
            .map()
            .dungeon()
            .dimensions()
            .wall_height_mm;
        assert!(h
            .state_mut()
            .session
            .set_wall_height(MapId(1), height + 300)
            .unwrap());
        h.run();
        let edited = image(&h).0;
        assert_eq!(edited.camera, before.camera);
        assert_ne!(edited.revision, before.revision);
        let edited_pixels = images.pixels(&h);
        assert_ne!(edited_pixels, before_pixels);
        assert!(h.state_mut().session.undo());
        h.run();
        assert_eq!(image(&h).0, before);
        assert_eq!(images.pixels(&h), before_pixels);
        assert!(h.state_mut().session.redo());
        h.run();
        assert_eq!(image(&h).0, edited);
        assert_eq!(images.pixels(&h), edited_pixels);

        assert!(h.state_mut().session.open_map(MapId(2)));
        h.run();
        direction(&h, Side);
        assert!(image(&h).0.camera.is_none());
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(40.)]);
        h.run();
        assert!(image(&h).0.camera.is_some());
        click(&mut h, "Side");
        direction(&h, Top);
        assert!(image(&h).0.camera.is_none());
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(40.)]);
        h.run();
        assert!(image(&h).0.camera.is_some());
        // Empty the *current* map in a single supported erase transaction.
        let nonempty = h.state().session.map().dungeon().clone();
        {
            let s = &mut h.state_mut().session;
            s.tool = Tool::Erase;
            s.begin_stroke((3.5, 1.5));
            s.extend_stroke((3.5, 2.5));
            assert!(s.finish_stroke().unwrap());
            assert!(s.map().dungeon().floors().is_empty());
        }
        h.run();
        direction(&h, Top);
        assert!(h.query_by_label("No geometry to show.").is_some());
        assert!(h.state().play.geometry.as_ref().unwrap().image.is_none());
        assert!(h.state_mut().session.undo());
        h.run();
        assert_eq!(h.state().session.map().dungeon(), &nonempty);
        direction(&h, Top);
        let key = image(&h).0;
        assert!(key.camera.is_none());
        assert_eq!(
            images.pixels(&h).as_ref(),
            &crate::preview::scene::render_orthographic(
                h.state().session.compiled(),
                h.state().session.map().dungeon().layout(),
                Top,
                key.raster,
                None
            )
            .unwrap()
            .0
        );
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(40.)]);
        h.run();
        assert!(image(&h).0.camera.is_some());
        h.state_mut().right_open = false;
        h.run();
        h.state_mut().right_open = true;
        h.run();
        direction(&h, Top);
        assert!(image(&h).0.camera.is_none());
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(40.)]);
        h.run();
        assert!(image(&h).0.camera.is_some());
        click(&mut h, "Preview");
        click(&mut h, "Geometry");
        direction(&h, Front);
        assert!(image(&h).0.camera.is_none());
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(40.)]);
        h.run();
        assert!(image(&h).0.camera.is_some());
        let next = tempfile::tempdir().unwrap();
        let fresh = enclosed_corridor(next.path(), Some(NodeId(10))).session;
        h.state_mut().replace_session(fresh);
        h.run();
        assert!(h.state().play.geometry.is_none());
        click(&mut h, "Geometry");
        direction(&h, Front);
        assert!(image(&h).0.camera.is_none());

        // Fixed Iso is also a real projection of the active map; unlike
        // owner changes, same-map edits must preserve the manual camera.
        click(&mut h, "Isometric view");
        direction(&h, Isometric);
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(-40.)]);
        h.run();
        let before = image(&h).0;
        assert!(before.camera.is_some());
        let before_pixels = images.pixels(&h);
        let exterior = h.state().session.map().dungeon().exterior_walls();
        assert!(h.state_mut().session.set_exterior_walls(!exterior).unwrap());
        h.run();
        let preference = image(&h).0;
        assert_ne!(preference.revision, before.revision);
        assert_eq!(preference.camera, before.camera);
        assert_eq!(
            images.pixels(&h),
            before_pixels,
            "Auto Wall is not retroactive"
        );
        let s = &mut h.state_mut().session;
        let map = s.map_id();
        let height = s.map().dungeon().dimensions().wall_height_mm;
        assert!(s.set_wall_height(map, height + 300).unwrap());
        h.run();
        let edited = image(&h).0;
        assert_eq!(edited.direction, Isometric);
        assert_eq!(edited.camera, before.camera);
        assert_ne!(edited.revision, preference.revision);
        let edited_pixels = images.pixels(&h);
        assert_ne!(edited_pixels, before_pixels);
        assert!(h.state_mut().session.undo());
        h.run();
        assert_eq!(image(&h).0, preference);
        assert_eq!(images.pixels(&h), before_pixels);
        assert!(h.state_mut().session.undo());
        h.run();
        assert_eq!(image(&h).0, before);
        assert_eq!(images.pixels(&h), before_pixels);
        assert!(h.state_mut().session.redo());
        assert!(h.state_mut().session.redo());
        h.run();
        assert_eq!(image(&h).0, edited);
        assert_eq!(images.pixels(&h), edited_pixels);
        assert!(h.state_mut().session.open_map(MapId(2)));
        h.run();
        direction(&h, Isometric);
        let key = image(&h).0;
        assert_eq!((key.map, key.revision, key.camera), (MapId(2), 0, None));
        assert_eq!(
            images.pixels(&h).as_ref(),
            &crate::preview::scene::render_orthographic(
                h.state().session.compiled(),
                h.state().session.map().dungeon().layout(),
                Isometric,
                key.raster,
                None
            )
            .unwrap()
            .0
        );
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(40.)]);
        h.run();
        assert!(image(&h).0.camera.is_some());
        h.state_mut().right_open = false;
        h.run();
        h.state_mut().right_open = true;
        h.run();
        direction(&h, Isometric);
        assert!(image(&h).0.camera.is_none());
        let at = navigation_rect(&h).center();
        hover(&mut h, at);
        batch(&mut h, vec![wheel(40.)]);
        h.run();
        assert!(image(&h).0.camera.is_some());
        click(&mut h, "Preview");
        click(&mut h, "Geometry");
        direction(&h, Front);
        assert!(image(&h).0.camera.is_none());
    }
}

#[test]
fn geometry_navigation_wheel_and_middle_have_one_pane_owner() {
    use Event::PointerMoved;
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = harness_at(corridor(root.path(), Some(NodeId(8))), scale);
        let model = h.state().session.map().dungeon().clone();
        click(&mut h, "Geometry");
        let geo = navigation_rect(&h).center();
        let map = h.state().canvas.drawn.unwrap().0.center();

        hover(&mut h, map);
        let initial_map = map_camera(&h);
        batch(&mut h, vec![wheel(40.)]);
        h.run();
        assert_ne!(map_camera(&h), initial_map);
        assert!(image(&h).0.camera.is_none());

        let map_view = map_camera(&h);
        for events in [
            vec![wheel(40.), PointerMoved(geo)],
            vec![PointerMoved(map), wheel(40.)],
            vec![PointerMoved(geo), wheel(40.)],
            vec![wheel(40.), PointerMoved(map)],
        ] {
            batch(&mut h, events);
            h.run();
            assert!(image(&h).0.camera.is_none());
            assert_eq!(map_camera(&h), map_view);
        }
        hover(&mut h, geo);
        batch(&mut h, vec![wheel(40.)]);
        h.run();
        assert!(image(&h).0.camera.is_some()); // Fresh settled gesture recovers.
        click(&mut h, "Fit");

        // Geometry stays hover-only for other buttons: an actual map marquee
        // whose press and first motion share a batch still belongs to Map View.
        h.state_mut().session.tool = Tool::Select;
        hover(&mut h, map);
        batch(&mut h, vec![native::primary(map, true), PointerMoved(geo)]);
        assert!(h.state().canvas.selecting.marquee_active());
        assert!(image(&h).0.camera.is_none());
        batch(&mut h, vec![native::primary(geo, false)]);
        h.run();
        assert!(!h.state().canvas.selecting.marquee_active());
        assert!(image(&h).0.camera.is_none());

        // A split Map View-owned drag never becomes an image drag.
        hover(&mut h, map);
        batch(&mut h, vec![middle(map, true)]);
        batch(&mut h, vec![PointerMoved(geo)]);
        batch(&mut h, vec![middle(geo, false)]);
        h.run();
        assert!(image(&h).0.camera.is_none());
        let map_view = map_camera(&h);

        // Both split and fully batched image-owned drags end outside the image.
        // The other pane may not acquire either the middle drag or wheel tail.
        for batched in [false, true] {
            hover(&mut h, geo);
            if batched {
                batch(
                    &mut h,
                    vec![
                        middle(geo, true),
                        PointerMoved(map),
                        wheel(40.),
                        middle(map, false),
                    ],
                );
            } else {
                batch(&mut h, vec![middle(geo, true)]);
                batch(&mut h, vec![PointerMoved(map), wheel(40.)]);
                batch(&mut h, vec![wheel(40.)]); // owner stays Geometry even while entirely outside.
                batch(&mut h, vec![middle(map, false)]);
            }
            h.run();
            assert!(image(&h).0.camera.is_some());
            assert_eq!(map_camera(&h), map_view);
            assert!(h.ctx.dragged_id().is_none());
            click(&mut h, "Fit");
        }

        // A press interrupted by focus loss or Escape cannot be revived by a
        // later move/release; neither cancels the already panned presentation.
        for lose_focus in [false, true] {
            hover(&mut h, geo);
            batch(
                &mut h,
                vec![middle(geo, true), PointerMoved(geo + egui::vec2(6., 3.))],
            );
            h.run();
            let camera = image(&h).0.camera;
            assert!(camera.is_some());
            if lose_focus {
                h.input_mut().focused = false;
                batch(&mut h, vec![Event::WindowFocused(false)]);
                h.input_mut().focused = true;
                batch(&mut h, vec![Event::WindowFocused(true)]);
            } else {
                h.key_press(Key::Escape);
                h.step();
            }
            batch(
                &mut h,
                vec![PointerMoved(geo + egui::vec2(40., 10.)), middle(geo, false)],
            );
            h.run();
            assert_eq!(image(&h).0.camera, camera);
            assert!(h.ctx.dragged_id().is_none());
            click(&mut h, "Fit");
        }

        hover(&mut h, geo);
        batch(&mut h, vec![middle(geo, true)]);
        h.state_mut().right_open = false;
        h.step();
        assert!(h.ctx.dragged_id().is_none());
        h.state_mut().right_open = true;
        h.run();
        batch(
            &mut h,
            vec![PointerMoved(geo + egui::vec2(40., 10.)), middle(geo, false)],
        );
        h.run();
        assert!(image(&h).0.camera.is_none());

        hover(&mut h, geo);
        batch(&mut h, vec![middle(geo, true)]);
        assert!(h.state_mut().session.open_map(MapId(2)));
        h.step();
        batch(
            &mut h,
            vec![PointerMoved(geo + egui::vec2(40., 10.)), middle(geo, false)],
        );
        h.run();
        assert!(image(&h).0.camera.is_none());
        hover(&mut h, geo);
        batch(
            &mut h,
            vec![
                middle(geo, true),
                PointerMoved(geo + egui::vec2(20., 10.)),
                middle(geo, false),
            ],
        );
        h.run();
        assert!(image(&h).0.camera.is_some());
        assert_eq!(h.state().session.map().dungeon(), &model);
        assert_eq!(h.state().session.revision(), 0);
        assert!(h.state().play.walk.is_none());
    }
}

#[test]
fn geometry_middle_press_cannot_resize_previous_or_final_hover_dividers() {
    use Event::PointerMoved;
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut e = corridor(root.path(), Some(NodeId(8)));
        e.session.tool = Tool::Select;
        let map = e.session.map_id();
        e.canvas.selecting.begin_marquee(map, (3, 1));
        let _ = e.canvas.selecting.finish_marquee(&e.session);
        assert!(e.session.copy(&e.canvas.selecting.selection(map).unwrap()));
        let copy = e.session.clipboard().unwrap().clone();
        let (mut h, images) = navigation_harness(e, scale);
        click(&mut h, "Geometry");
        for (panel, offset, drag) in [
            ("right", egui::vec2(2., 0.), egui::vec2(23., 0.)),
            (
                "preview_geometry",
                egui::vec2(0., -2.),
                egui::vec2(0., -23.),
            ),
        ] {
            let view = map_camera(&h);
            let id = egui::Id::new(panel);
            // The pinned egui Panel registers its real handle at this ID.
            let handle = id.with("__resize");
            let before = PanelState::load(&h.ctx, id).unwrap().size();
            let geo = navigation_rect(&h).center();
            let handle_rect = h.ctx.read_response(handle).unwrap().interact_rect;
            let at = if panel == "right" {
                egui::pos2(handle_rect.center().x, geo.y) + offset
            } else {
                egui::pos2(geo.x, handle_rect.center().y) + offset
            };
            assert!(handle_rect.contains(at));
            hover(&mut h, geo);
            // A held press and its motion to the divider arrive together.
            // Without the early correction the pinned final-hover drag is a
            // divider drag; changing it later would resize on drag_stopped.
            batch(&mut h, vec![middle(geo, true), PointerMoved(at)]);
            assert!(image(&h).0.camera.is_some());
            assert_eq!(PanelState::load(&h.ctx, id).unwrap().size(), before);
            assert_ne!(h.ctx.dragged_id(), Some(handle));
            assert_ne!(h.ctx.drag_stopped_id(), Some(handle));
            batch(&mut h, vec![middle(at, false)]);
            h.run();
            assert_eq!(PanelState::load(&h.ctx, id).unwrap().size(), before);
            assert_eq!(map_camera(&h), view);
            assert!(h.ctx.dragged_id().is_none());
            click(&mut h, "Fit");

            // The image is still visible while a paste owns input, so the
            // same misassigned divider drag must be neutralized without
            // navigating an already manual Geometry camera.
            let geo = navigation_rect(&h).center();
            hover(&mut h, geo);
            batch(&mut h, vec![wheel(40.)]);
            h.run();
            let manual = image(&h).0;
            assert!(manual.camera.is_some());
            let pixels = images.pixels(&h);
            h.state_mut().canvas.selecting.start_pasting();
            h.run();
            assert!(h.get_by_label("Fit").accesskit_node().is_disabled());
            hover(&mut h, geo);
            batch(&mut h, vec![middle(geo, true), PointerMoved(at)]);
            assert_eq!(image(&h).0, manual);
            assert_eq!(images.pixels(&h), pixels);
            assert_eq!(PanelState::load(&h.ctx, id).unwrap().size(), before);
            assert_ne!(h.ctx.drag_stopped_id(), Some(handle));
            assert!(h.ctx.dragged_id().is_none());
            // Keep the middle button held through a second frame of motion.
            // The pinned egui divider can acquire this drag only on that
            // later pass; immediate release alone did not exercise it.
            batch(&mut h, vec![PointerMoved(at + drag)]);
            assert_ne!(h.ctx.dragged_id(), Some(handle));
            assert_ne!(h.ctx.drag_stopped_id(), Some(handle));
            assert_eq!(image(&h).0, manual);
            assert_eq!(images.pixels(&h), pixels);
            assert_eq!(PanelState::load(&h.ctx, id).unwrap().size(), before);
            batch(&mut h, vec![middle(at + drag, false)]);
            h.run();
            assert_eq!(image(&h).0, manual);
            assert_eq!(images.pixels(&h), pixels);
            assert_eq!(PanelState::load(&h.ctx, id).unwrap().size(), before);
            assert_eq!(map_camera(&h), view);
            assert!(h.state().canvas.selecting.pasting());
            assert_eq!(h.state().session.clipboard(), Some(&copy));
            assert_eq!(h.state().session.revision(), 0);

            // A complete denied press/move/release batch is spent too.
            hover(&mut h, geo);
            batch(
                &mut h,
                vec![middle(geo, true), PointerMoved(at), middle(at, false)],
            );
            assert_eq!(image(&h).0, manual);
            assert_eq!(images.pixels(&h), pixels);
            assert_eq!(PanelState::load(&h.ctx, id).unwrap().size(), before);
            assert!(h.state().canvas.selecting.pasting());
            h.state_mut().canvas.selecting.stop_pasting();
            h.run();

            // The model revision can advance before the workspace is drawn:
            // draw a known edited revision, then Undo directly at the same
            // boundary as the pre-layout shortcut, with the old visible
            // Geometry rectangle/texture still present.
            let model = h.state().session.map().dungeon().clone();
            let height = model.dimensions().wall_height_mm;
            assert!(h
                .state_mut()
                .session
                .set_wall_height(map, height + 100)
                .unwrap());
            h.run();
            let edited = image(&h).0;
            assert_eq!(edited.camera, manual.camera);
            assert_ne!(edited.revision, manual.revision);
            let geo = navigation_rect(&h).center();
            hover(&mut h, geo);
            assert!(h.state_mut().session.undo());
            // Prior image key remains stale until the next actual workspace sync.
            assert_eq!(image(&h).0, edited);
            batch(&mut h, vec![middle(geo, true), PointerMoved(at)]);
            assert_eq!(image(&h).0, manual);
            assert_eq!(images.pixels(&h), pixels);
            assert_eq!(PanelState::load(&h.ctx, id).unwrap().size(), before);
            assert_ne!(h.ctx.drag_stopped_id(), Some(handle));
            assert!(h.ctx.dragged_id().is_none());
            assert_eq!(h.state().session.map().dungeon(), &model);
            assert!(h.state().session.can_redo());
            assert_eq!(h.state().session.clipboard(), Some(&copy));
            // The stale-image refusal must spend the held gesture too, even
            // after workspace sync refreshes the currently visible revision.
            batch(&mut h, vec![PointerMoved(at + drag)]);
            assert_ne!(h.ctx.dragged_id(), Some(handle));
            assert_ne!(h.ctx.drag_stopped_id(), Some(handle));
            assert_eq!(image(&h).0, manual);
            assert_eq!(images.pixels(&h), pixels);
            assert_eq!(PanelState::load(&h.ctx, id).unwrap().size(), before);
            assert_eq!(h.state().session.map().dungeon(), &model);
            assert!(h.state().session.can_redo());
            assert_eq!(h.state().session.clipboard(), Some(&copy));
            batch(&mut h, vec![middle(at + drag, false)]);
            h.run();
            assert_eq!(image(&h).0, manual);
            assert_eq!(images.pixels(&h), pixels);
            assert_eq!(PanelState::load(&h.ctx, id).unwrap().size(), before);
            assert_eq!(map_camera(&h), view);
            click(&mut h, "Fit");

            // A legitimate primary divider gesture still gets its registered
            // handle, and the corresponding persisted size actually changes.
            let handle_rect = h.ctx.read_response(handle).unwrap().interact_rect;
            // The entire right handle is tall: its geometric centre can
            // coincide with the perpendicular Preview/Inspector divider.
            // Use the same cross-axis coordinate as the protected image
            // witness, slightly on the panel's side of its own edge.
            let geo = navigation_rect(&h).center();
            let at = if panel == "right" {
                egui::pos2(handle_rect.center().x, geo.y) + offset
            } else {
                egui::pos2(geo.x, handle_rect.center().y) + offset
            };
            let axis = if panel == "right" { 0 } else { 1 };
            let minimum = if panel == "right" { 170. } else { 150. };
            assert!(
                before[axis] > minimum + 30.,
                "scale {scale}, {panel}: unclamped resize"
            );
            assert!(
                handle_rect.contains(at),
                "scale {scale}, {panel}: actual handle"
            );
            hover(&mut h, at);
            assert!(
                h.ctx.read_response(handle).unwrap().hovered(),
                "scale {scale}, {panel}: actual handle must receive hover at {at:?}"
            );
            batch(&mut h, vec![native::primary(at, true)]);
            batch(&mut h, vec![PointerMoved(at + drag)]);
            assert_eq!(
                h.ctx.dragged_id(),
                Some(handle),
                "scale {scale}, {panel}: primary resize owns actual handle"
            );
            batch(&mut h, vec![native::primary(at + drag, false)]);
            h.run();
            let after = PanelState::load(&h.ctx, id).unwrap().size();
            assert!(
                after[axis] < before[axis] - 10.,
                "scale {scale}, {panel}: actual primary resize must shrink {before:?} to {after:?}"
            );
            assert!(image(&h).0.camera.is_none());
        }
    }
}

#[test]
fn geometry_wheel_does_not_scroll_foreign_map_list_or_leave_smoothed_tail() {
    use Event::PointerMoved;
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut e = corridor(root.path(), Some(NodeId(8)));
        // A real overflowing Map List, not a stub or the input state's delta.
        for index in 3..=40 {
            e.session.add_map(&format!("Wheel-{index:02}")).unwrap();
        }
        let (mut h, images) = navigation_harness(e, scale);
        click(&mut h, "Geometry");
        let geo = navigation_rect(&h).center();
        let label = "3  Wheel-03";
        let left = h.get_by_label(label).rect().center();
        let panel = PanelState::load(&h.ctx, egui::Id::new("project"))
            .unwrap()
            .outer_rect;
        assert!(panel.contains(left));
        let row_y = |h: &Harness<'_, Editor>| h.get_by_label(label).rect().min.y;
        let original_y = row_y(&h);
        hover(&mut h, geo);

        // Native bevy_egui routes wheel after pointer moves, and the raw
        // order can otherwise be indistinguishable from a map-list wheel.
        batch(&mut h, vec![PointerMoved(left), wheel(-100.)]);
        assert_eq!(row_y(&h), original_y);
        h.run();
        assert_eq!(row_y(&h), original_y);
        assert!(image(&h).0.camera.is_none());

        batch(&mut h, vec![PointerMoved(geo), wheel(-100.)]);
        h.run();
        assert_eq!(row_y(&h), original_y);
        assert!(image(&h).0.camera.is_none());

        let baseline = images.pixels(&h);
        // No run() between captured wheel and moving foreign: an old smooth
        // delta would still be live in exactly the following frame.
        batch(&mut h, vec![wheel(-90.)]);
        assert!(image(&h).0.camera.is_some());
        assert_ne!(images.pixels(&h), baseline);
        let camera = image(&h).0.camera;
        batch(&mut h, vec![PointerMoved(left)]);
        for _ in 0..8 {
            assert_eq!(row_y(&h), original_y);
            assert_eq!(image(&h).0.camera, camera);
            h.step();
        }

        // Fresh pure foreign wheel uses the ordinary scrolling path.
        batch(&mut h, vec![wheel(-32.)]);
        h.run();
        assert!(row_y(&h) < original_y);
        assert_eq!(image(&h).0.camera, camera);
    }
}

fn selected_frame_fixture() -> Dungeon {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind};
    use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
    use bdrpg::spatial::Elevation;
    Dungeon::default()
        .edited(&[
            Edit::SetExteriorWalls(false),
            Edit::Paint(NodeId(7), Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(8), Cell::new(18, 9, 0)),
            Edit::SetStart(Some(NodeId(7))),
            Edit::SetBoundary(
                NodeId(7),
                Side::North,
                Boundary {
                    id: BoundaryId(7),
                    kind: BoundaryKind::Wall,
                },
            ),
            Edit::SetBoundary(
                NodeId(7),
                Side::East,
                Boundary {
                    id: BoundaryId(8),
                    kind: BoundaryKind::Door,
                },
            ),
            Edit::SetBoundary(
                NodeId(7),
                Side::West,
                Boundary {
                    id: BoundaryId(9),
                    kind: BoundaryKind::Opening,
                },
            ),
            Edit::Layout(LayoutEdit::SetSubdivisions(6)),
            Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(7),
                Surface {
                    min: [33, -14],
                    max: [45, -2],
                    level: Elevation::from_tenths(7).unwrap(),
                },
            )),
        ])
        .unwrap()
}

#[test]
fn geometry_frame_selected_uses_exact_typed_target_and_keeps_global_fit() {
    use crate::preview::scene::{frame_selected_camera, render_orthographic_highlighted};
    use bdrpg::dungeon::BoundaryId;
    use bdrpg::layout::SurfaceId;
    use OrthographicView::{Front, Isometric, Side as SideView, Top};
    let fixture = selected_frame_fixture();
    let cell = fixture.floors()[&NodeId(7)];
    let tile = Target::Tile(NodeId(7));
    let surface = Target::CustomSurface(SurfaceId(7));
    let wall = Target::Boundary(cell.edge(Side::North), BoundaryId(7));
    let door = Target::Boundary(cell.edge(Side::East), BoundaryId(8));
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut e = editor(root.path(), fixture.clone());
        let map = e.session.map_id();
        let manifest = root.path().join("project.json");
        let saved = std::fs::read(&manifest).unwrap();
        let height = e.session.map().dungeon().dimensions().wall_height_mm;
        assert!(e.session.set_wall_height(map, height + 100).unwrap());
        assert!(e.session.set_exterior_walls(true).unwrap());
        let redo = e.session.map().dungeon().clone();
        assert!(e.session.undo());
        let model = e.session.map().dungeon().clone();
        let revision = e.session.revision();
        let height = e.session.elevation;
        e.session.tool = Tool::Door;
        e.canvas.selecting.begin_marquee(map, (0, 0));
        e.canvas.selecting.extend_marquee((0, 0));
        let _ = e.canvas.selecting.finish_marquee(&e.session);
        let selected = e.canvas.selecting.selection(map).unwrap();
        assert!(e.session.copy(&selected));
        assert!(e.session.rotate_clipboard());
        let copy = e.session.clipboard().unwrap().clone();
        let orientation = e.session.orientation();
        e.inventory = Some(Default::default());
        let (mut h, images) = navigation_harness(e, scale);
        click(&mut h, "Geometry");
        assert!(h
            .get_by_label("Frame selected")
            .accesskit_node()
            .is_disabled());
        let map_view = map_camera(&h);
        for (index, view) in [Front, SideView, Top, Isometric].into_iter().enumerate() {
            match view {
                Front => {}
                SideView => click(&mut h, "Front"),
                Top => click(&mut h, "Side"),
                Isometric => click(&mut h, "Isometric view"),
            }
            direction(&h, view);
            assert!(image(&h).0.camera.is_none());
            let global = images.pixels(&h);
            let mut prior = None;
            for (i, target) in [tile, surface, wall, door].into_iter().enumerate() {
                h.state_mut().canvas.inspection.reveal_target(map, target);
                h.run();
                assert!(!h
                    .get_by_label("Frame selected")
                    .accesskit_node()
                    .is_disabled());
                if i == 1 {
                    // Actual focused activation in the existing native shortcut router.
                    h.get_by_label("Frame selected").focus();
                    h.run();
                    assert!(h.get_by_label("Frame selected").is_focused());
                    h.key_press(if index % 2 == 0 {
                        Key::Enter
                    } else {
                        Key::Space
                    });
                    h.run();
                } else {
                    click(&mut h, "Frame selected");
                }
                let key = image(&h).0;
                let expected = frame_selected_camera(
                    h.state().session.compiled(),
                    h.state().session.map().dungeon().layout(),
                    target,
                    view,
                    key.raster,
                )
                .unwrap();
                assert_eq!(key.camera, Some(expected), "{scale}× {view:?} {target:?}");
                let actual = images.pixels(&h);
                assert_eq!(
                    actual.as_ref(),
                    &render_orthographic_highlighted(
                        h.state().session.compiled(),
                        h.state().session.map().dungeon().layout(),
                        view,
                        key.raster,
                        Some(expected),
                        match target {
                            Target::CustomSurface(id) => Some(id),
                            _ => None,
                        },
                    )
                    .unwrap()
                    .0
                );
                if matches!(target, Target::CustomSurface(_)) {
                    assert_ne!(actual, global);
                    assert_ne!(
                        key.camera, prior,
                        "same-numbered Floor and Surface must not alias"
                    );
                    assert!(actual
                        .pixels
                        .contains(&egui::Color32::from_rgb(250, 222, 120)));
                }
                if index == 0 && i == 1 {
                    // Frame is already the current camera; an image-owned
                    // wheel in the same raw batch as the focused Frame
                    // command must still be discarded rather than zoom it.
                    h.get_by_label("Frame selected").focus();
                    h.run();
                    let at = navigation_rect(&h).center();
                    hover(&mut h, at);
                    assert!(h.get_by_label("Frame selected").is_focused());
                    let enter = |pressed| Event::Key {
                        key: Key::Enter,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    };
                    batch(&mut h, vec![enter(true), enter(false), wheel(70.)]);
                    h.run();
                    assert!(!h.get_by_label("Frame selected").is_focused());
                    assert_eq!(image(&h).0.camera, key.camera);
                    assert_eq!(images.pixels(&h), actual);
                    hover(&mut h, at);
                    batch(&mut h, vec![wheel(70.)]);
                    h.run();
                    assert_ne!(image(&h).0.camera, key.camera);
                    click(&mut h, "Frame selected");
                    assert_eq!(image(&h).0.camera, key.camera);
                }
                prior = key.camera;
                assert_eq!(
                    h.state().canvas.inspection.current(&h.state().session),
                    Some(target)
                );
                assert_eq!(map_camera(&h), map_view);
                assert!(!h.state().play.active());
            }
            click(&mut h, "Fit");
            assert!(image(&h).0.camera.is_none());
            assert_eq!(images.pixels(&h), global);
        }
        let e = h.state();
        assert_eq!(e.session.map_id(), map);
        assert_eq!(e.session.map().dungeon(), &model);
        assert_eq!(e.session.revision(), revision);
        assert!(e.session.unsaved() && e.session.can_undo() && e.session.can_redo());
        assert_eq!(e.session.tool, Tool::Door);
        assert_eq!(e.session.elevation, height);
        assert_eq!(e.session.clipboard(), Some(&copy));
        assert_eq!(e.session.orientation(), orientation);
        assert_eq!(e.canvas.selecting.selection(map), Some(selected));
        assert_eq!(std::fs::read(&manifest).unwrap(), saved);
        assert!(h.state_mut().session.redo());
        h.run();
        assert_eq!(h.state().session.map().dungeon(), &redo);
        assert!(h.state_mut().session.undo());
        h.run();
        assert_eq!(h.state().session.map().dungeon(), &model);
    }
}

#[test]
fn geometry_frame_selected_refuses_stale_unsupported_and_held_target_changes() {
    use crate::preview::scene::render_orthographic;
    use bdrpg::dungeon::BoundaryId;
    use bdrpg::layout::SurfaceId;
    let fixture = selected_frame_fixture();
    let cell = fixture.floors()[&NodeId(7)];
    let tile = Target::Tile(NodeId(7));
    let surface = Target::CustomSurface(SurfaceId(7));
    let opening = Target::Boundary(cell.edge(Side::West), BoundaryId(9));
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut e = editor(root.path(), fixture.clone());
        let map = e.session.map_id();
        e.canvas.selecting.begin_marquee(map, (0, 0));
        e.canvas.selecting.extend_marquee((0, 0));
        let _ = e.canvas.selecting.finish_marquee(&e.session);
        assert!(e.session.copy(&e.canvas.selecting.selection(map).unwrap()));
        e.canvas.inspection.reveal_target(map, surface);
        e.inventory = Some(Default::default());
        let (mut h, images) = navigation_harness(e, scale);
        click(&mut h, "Geometry");
        click(&mut h, "Frame selected");
        let framed = image(&h).0;
        assert!(framed.camera.is_some());
        let pixels = images.pixels(&h);
        let ordinary = render_orthographic(
            h.state().session.compiled(),
            h.state().session.map().dungeon().layout(),
            framed.direction,
            framed.raster,
            framed.camera,
        )
        .unwrap()
        .0;
        assert_ne!(pixels.as_ref(), &ordinary);
        for target in [
            Target::Start(NodeId(7)),
            opening,
            Target::CustomSurface(SurfaceId(700)),
        ] {
            h.state_mut().canvas.inspection.reveal_target(map, target);
            h.run();
            assert!(h
                .get_by_label("Frame selected")
                .accesskit_node()
                .is_disabled());
            h.get_by_label("Frame selected").click_accesskit();
            h.run();
            assert_eq!(image(&h).0, framed);
            assert_eq!(images.pixels(&h).as_ref(), &ordinary);
        }
        h.state_mut().canvas.inspection.reveal_target(map, tile);
        h.run();
        assert!(!h
            .get_by_label("Frame selected")
            .accesskit_node()
            .is_disabled());
        // A live paste owns input, even though the tile is a valid target.
        h.state_mut().canvas.selecting.start_pasting();
        h.run();
        assert!(h
            .get_by_label("Frame selected")
            .accesskit_node()
            .is_disabled());
        h.get_by_label("Frame selected").click_accesskit();
        h.run();
        assert_eq!(image(&h).0, framed);
        assert_eq!(images.pixels(&h).as_ref(), &ordinary);
        assert!(h.state().canvas.selecting.pasting());
        h.state_mut().canvas.selecting.stop_pasting();
        h.run();
        click(&mut h, "Fit");
        let before = image(&h).0;
        let at = h.get_by_label("Frame selected").rect().center();
        hover(&mut h, at);
        batch(&mut h, vec![native::primary(at, true)]);
        h.run();
        // Same displayed number but a different typed target while the primary
        // button is still down. Its release must not invoke the new target.
        h.state_mut().canvas.inspection.reveal_target(map, surface);
        h.run();
        let at = h.get_by_label("Frame selected").rect().center();
        batch(
            &mut h,
            vec![Event::PointerMoved(at), native::primary(at, false)],
        );
        h.run();
        assert_eq!(image(&h).0, before);
        assert_eq!(
            h.state().canvas.inspection.current(&h.state().session),
            Some(surface)
        );
        click(&mut h, "Frame selected");
        assert_eq!(image(&h).0.camera, framed.camera);
        assert_eq!(h.state().session.map().dungeon(), &fixture);
        assert_eq!(h.state().session.revision(), 0);
        // Map switch clears the previous map-local identity and refits. A
        // correct same-number object on the new map cannot pick itself.
        assert!(h.state_mut().session.open_map(MapId(2)));
        h.run();
        assert_eq!(image(&h).0.camera, None);
        assert!(h
            .get_by_label("Frame selected")
            .accesskit_node()
            .is_disabled());
        assert!(h.state_mut().session.open_map(map));
        h.run();
        assert_eq!(image(&h).0.camera, None);
        assert_eq!(
            h.state().canvas.inspection.current(&h.state().session),
            Some(surface)
        );
        assert!(!h
            .get_by_label("Frame selected")
            .accesskit_node()
            .is_disabled());
        click(&mut h, "Frame selected");
        assert_eq!(image(&h).0.camera, framed.camera);
    }
}
