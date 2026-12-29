//! Exercise the actual workspace dock, not just the projection utility.
use super::*;
use crate::preview::scene::OrthographicView;
use bdrpg::project::MapId;
use editor_model::Tool;
use egui::{containers::panel::PanelState, Event, TextureId};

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
        assert!(e.canvas.inspection.picking);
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
            Edit::SetExteriorWalls(true),
            Edit::Paint(NodeId(8), Cell::new(3, 2, 0)),
            Edit::Paint(NodeId(10), Cell::new(3, 1, 0)),
            Edit::SetStart(Some(NodeId(8))),
        ])
        .unwrap();
    // Same typed IDs but a visibly different long, stacked side silhouette.
    let second = Dungeon::default()
        .edited(&[
            Edit::SetExteriorWalls(true),
            Edit::Paint(NodeId(8), Cell::new(-2, -3, 0)),
            Edit::Paint(NodeId(10), Cell::new(-2, 2, 4)),
            Edit::Paint(NodeId(12), Cell::new(0, 5, -2)),
            Edit::SetStart(Some(NodeId(8))),
        ])
        .unwrap();
    let unsupported = custom_map();
    project.add_map("Abbey".into(), first).unwrap();
    project.add_map("Annex".into(), second).unwrap();
    let custom = project.add_map("Custom".into(), unsupported).unwrap();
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

    // Empty and custom maps must not retain the previous map's picture.
    assert!(h.state_mut().session.open_map(custom));
    h.run();
    direction(&h, Side);
    assert!(h
        .query_by_label("Geometry needs a map without custom surfaces.")
        .is_some());
    assert!(h.state().play.geometry.as_ref().unwrap().image.is_none());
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
fn unsupported_geometry_is_explicit_and_return_to_preview_remains_available() {
    let root = tempfile::tempdir().unwrap();
    let deck = custom_map();
    let mut h = harness(editor(root.path(), deck.clone()));
    click(&mut h, "Geometry");
    direction(&h, OrthographicView::Front);
    assert!(h
        .query_by_label("Geometry needs a map without custom surfaces.")
        .is_some());
    assert!(h.state().play.geometry.as_ref().unwrap().image.is_none());
    click(&mut h, "Front");
    direction(&h, OrthographicView::Side);
    assert!(h.state().play.geometry.as_ref().unwrap().image.is_none());
    click(&mut h, "Preview");
    assert!(h.state().play.geometry.is_none());
    assert!(h
        .query_by_label("Preview needs a map without custom surfaces.")
        .is_some());
    assert_eq!(h.state().session.map().dungeon(), &deck);
    assert_eq!(h.state().session.revision(), 0);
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
        assert!(rect.height() <= 151.);
        for label in ["Preview", "Front"] {
            assert!(rect.contains_rect(h.get_by_label(label).rect()));
            assert!(visible(&h, label), "{label} at scale {scale}");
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
        assert_eq!(h.state().session.revision(), 0);
        assert!(h.state().session.can_redo());
    }
}

#[test]
fn geometry_waits_for_paste_stroke_marquee_menu_and_text_owners() {
    use Event::PointerMoved;
    use OrthographicView::{Front, Side};
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut e = corridor(root.path(), Some(NodeId(8)));
        e.session.tool = Tool::Select;
        let map = e.session.map_id();
        e.canvas.selecting.begin_marquee(map, (3, 1));
        let _ = e.canvas.selecting.finish_marquee(&e.session);
        assert!(e.session.copy(&e.canvas.selecting.selection(map).unwrap()));
        let copy = e.session.clipboard().unwrap().clone();
        e.canvas.selecting.start_pasting();
        let mut h = harness_at(e, scale);
        assert!(h.get_by_label("Geometry").accesskit_node().is_disabled());
        h.get_by_label("Geometry").click_accesskit();
        h.run();
        assert!(h.state().play.geometry.is_none());
        assert!(h.state().canvas.selecting.pasting());
        h.state_mut().canvas.selecting.stop_pasting();
        h.run();
        click(&mut h, "Geometry");
        direction(&h, Front);

        h.state_mut().canvas.selecting.start_pasting();
        h.run();
        assert!(h.get_by_label("Front").accesskit_node().is_disabled());
        assert!(h.get_by_label("Preview").accesskit_node().is_disabled());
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
        h.get_by_label("Front").click_accesskit();
        h.step();
        direction(&h, Front);
        assert!(h.state().canvas.selecting.marquee_active());
        batch(&mut h, vec![native::primary(at, false)]);
        h.run();
        assert!(!h.state().canvas.selecting.marquee_active());

        click(&mut h, "View");
        assert!(egui::Popup::is_any_open(&h.ctx));
        assert!(h.get_by_label("Front").accesskit_node().is_disabled());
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
        h.get_by_label("Front").click_accesskit();
        h.step();
        direction(&h, Front);
        h.key_press(Key::Escape);
        h.run();
        click(&mut h, "Front");
        direction(&h, Side);
        assert_eq!(h.state().session.map().dungeon(), &before);
        assert_eq!(h.state().session.revision(), 0);
        assert_eq!(h.state().session.clipboard(), Some(&copy));
        assert!(h.state().session.can_redo());
    }
}
