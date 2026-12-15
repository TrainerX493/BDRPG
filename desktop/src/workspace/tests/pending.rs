use super::*;
use bdrpg::{dungeon::NodeId, spatial::Cell};

fn map_pixel(h: &Harness<'_, Editor>, at: egui::Pos2) -> Color32 {
    h.output()
        .shapes
        .iter()
        .find_map(|s| {
            let egui::Shape::Mesh(mesh) = &s.shape else {
                return None;
            };
            mesh.vertices.as_chunks::<4>().0.iter().rev().find_map(|q| {
                egui::Rect::from_two_pos(q[0].pos, q[3].pos)
                    .contains(at)
                    .then_some(q[0].color)
            })
        })
        .expect("map mesh")
}

fn caption(h: &Harness<'_, Editor>, label: &str) -> bool {
    h.output().shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(text)
        if text.galley.text().contains(label) && s.clip_rect.contains_rect(text.visual_bounding_rect())))
}

#[test]
fn fill_previews_the_same_occupied_or_empty_seed_as_enter() {
    for scale in [1., 1.5] {
        for colored in [false, true] {
            for hole in [false, true] {
                let mut sample = None;
                for enter in [false, true] {
                    let root = tempfile::tempdir().unwrap();
                    let mut h = elevation_harness(root.path(), scale);
                    h.set_size(vec2(1280., 720.) / scale);
                    let target = Cell {
                        x: 0,
                        z: 0,
                        level: "-11.7".parse().unwrap(),
                    };
                    h.state_mut().canvas.color_elevations = colored;
                    let s = &mut h.state_mut().session;
                    s.elevation = target.level;
                    for z in -1..=1 {
                        for x in -1..=1 {
                            if !hole || (x, z) != (0, 0) {
                                s.begin_stroke((x as f32 + 0.5, z as f32 + 0.5));
                                assert!(s.finish_stroke().unwrap());
                            }
                        }
                    }
                    s.elevation = Elevation::from_level(0);
                    s.tool = Tool::Fill;
                    let original = s.map().dungeon().clone();
                    let revision = s.revision();
                    h.run();
                    let at = tile_center(&h, 0, 0);
                    let empty = map_pixel(&h, tile_center(&h, 2, 0));
                    begin_elevation_input(&mut h, "−1.17");
                    h.run();
                    if enter {
                        h.key_press(Key::Enter);
                        h.run();
                    }
                    h.hover_at(at);
                    h.run();
                    let floor = map_pixel(&h, tile_center(&h, 1, 0));
                    let seed = map_pixel(&h, at);
                    let s = &h.state().session;
                    assert_eq!(s.elevation.tenths(), if enter { -117 } else { 0 });
                    assert_eq!(s.revision(), revision);
                    assert_eq!(s.map().dungeon(), &original);
                    assert_ne!(
                        floor, empty,
                        "scale {scale}, colored {colored}, enter {enter}"
                    );
                    assert_eq!(seed, if hole { empty } else { floor });
                    assert_eq!(*sample.get_or_insert((floor, seed)), (floor, seed));
                    h.get_by_label("Band -1.2");
                    assert!(caption(
                        &h,
                        if hole {
                            "Empty at -1.17"
                        } else {
                            "Tile Space #5 at -1.17 · Fill erases"
                        }
                    ));
                    elevation_button(&mut h, at, true);
                    h.run();
                    assert_eq!(h.state().session.revision(), revision + 1);
                    elevation_button(&mut h, at, false);
                    h.run();
                    let s = &mut h.state_mut().session;
                    let changed = s.map().dungeon().clone();
                    assert_eq!(s.elevation, target.level);
                    assert_eq!(s.revision(), revision + 1);
                    if hole {
                        assert_eq!(changed.at(target), Some(NodeId(9)));
                        assert_eq!(changed.floors().len(), 9);
                    } else {
                        assert!(changed.floors().is_empty());
                    }
                    assert!(s.undo());
                    assert_eq!(s.map().dungeon().floors(), original.floors());
                    assert_eq!(s.map().dungeon().next_node_id(), changed.next_node_id());
                    assert_eq!(s.revision(), revision);
                    assert!(s.redo());
                    assert_eq!(s.map().dungeon(), &changed);
                }
            }
        }
    }
}

#[test]
fn same_band_hover_uses_the_exact_draft_without_an_edit() {
    for scale in [1., 1.5] {
        for tool in [Tool::Floor, Tool::Fill, Tool::Erase] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            let s = &mut h.state_mut().session;
            s.elevation = "1.4".parse().unwrap();
            s.begin_stroke((0.5, 0.5));
            assert!(s.finish_stroke().unwrap());
            s.tool = tool;
            s.elevation = "0.5".parse().unwrap();
            h.run();
            let at = tile_center(&h, 0, 0);
            h.hover_at(at);
            h.run();
            assert!(caption(&h, "Empty at 0.05"));
            begin_elevation_input(&mut h, "0.14");
            h.run();
            h.hover_at(at);
            h.run();
            assert_eq!(h.state().session.elevation.tenths(), 5);
            assert_eq!(h.state().session.revision(), 1);
            assert!(!caption(&h, "Empty at 0.05"));
            if tool == Tool::Fill {
                assert!(caption(&h, "Tile Space #1 at 0.14 · Fill erases"));
            }
            elevation_button(&mut h, at, true);
            elevation_button(&mut h, at, false);
            h.run();
            let s = &mut h.state_mut().session;
            assert_eq!(s.elevation.tenths(), 14);
            if tool != Tool::Floor {
                assert!(s.map().dungeon().floors().is_empty());
                assert!(s.undo());
            }
            assert_eq!(s.map().dungeon().floors()[&NodeId(1)].level, s.elevation);
        }
    }
}

#[test]
fn pending_band_colors_the_grid_but_only_committed_floors_frame_it() {
    for scale in [1., 1.5] {
        for enter in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            let s = &mut h.state_mut().session;
            s.begin_stroke((0.5, 0.5));
            assert!(s.finish_stroke().unwrap());
            s.elevation = "0.6".parse().unwrap();
            for x in [1.5, 21.5] {
                s.begin_stroke((x, 0.5));
                assert!(s.finish_stroke().unwrap());
            }
            s.elevation = Elevation::from_level(0);
            h.state_mut().canvas.switch_map(None);
            h.run();
            let active = map_pixel(&h, tile_center(&h, 0, 0));
            begin_elevation_input(&mut h, "0.06");
            h.run();
            h.set_size(vec2(1280., 720.) / scale);
            h.run();
            h.get_by_label("Band 0.1");
            let (frame, view) = h.state().canvas.drawn.unwrap();
            assert_eq!(view.center, vec2(0.5, 0.5));
            assert_eq!(map_pixel(&h, tile_center(&h, 1, 0)), active);
            let ghost = map_pixel(&h, frame.center());
            assert!(ghost.r() > ghost.b() && ghost.intensity() < active.intensity());
            if enter {
                h.key_press(Key::Enter);
                h.run();
                assert_eq!(h.state().canvas.drawn.unwrap().1.center, vec2(11.5, 0.5));
                assert_eq!(h.state().session.revision(), 3);
            } else {
                elevation_button(&mut h, frame.center(), true);
                h.run();
                elevation_button(&mut h, frame.center(), false);
                h.run();
                let s = &h.state().session;
                assert_eq!(
                    s.map().dungeon().at(Cell {
                        x: 0,
                        z: 0,
                        level: "0.6".parse().unwrap()
                    }),
                    Some(NodeId(4))
                );
                let (new_frame, new_view) = h.state().canvas.drawn.unwrap();
                // A fractional-scale resize can round a pane edge on the next
                // pass. The world under the press must stay exactly fixed.
                assert_eq!(new_view.zoom, view.zoom);
                assert_eq!(
                    new_view.to_world(new_frame, frame.center()),
                    view.to_world(frame, frame.center())
                );
            }
        }
    }
}

#[test]
fn side_preview_and_links_use_the_draft_and_revert_on_escape() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), scale);
        let s = &mut h.state_mut().session;
        s.elevation = "1.4".parse().unwrap();
        s.begin_stroke((0.5, 0.5));
        s.extend_stroke((1.5, 0.5));
        assert!(s.finish_stroke().unwrap());
        s.tool = Tool::Wall;
        s.begin_stroke((0.5, 0.05));
        assert!(s.finish_stroke().unwrap());
        s.elevation = "0.5".parse().unwrap();
        s.tool = Tool::Clear;
        h.state_mut().canvas.diagnostics.show_links = true;
        h.run();
        let center = tile_center(&h, 0, 0);
        let at = center - vec2(0., 18.);
        let edge_color = |h: &Harness<'_, Editor>| {
            h.output()
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Rect(rect)
                        if rect.rect.contains(at)
                            && rect.stroke.width == 1.5
                            && rect.rect.width() < 60. =>
                    {
                        Some(rect.stroke.color)
                    }
                    _ => None,
                })
                .expect("side outline")
        };
        let linked = |h: &Harness<'_, Editor>| {
            h.output().shapes.iter().any(|s|matches!(
            &s.shape,egui::Shape::LineSegment{points,..} if *points==[center,tile_center(h,1,0)]
        ))
        };
        h.hover_at(at);
        h.run();
        let faint = edge_color(&h);
        assert!(!linked(&h));
        begin_elevation_input(&mut h, "0.14");
        h.run();
        h.hover_at(at);
        h.run();
        assert!(linked(&h));
        assert!(edge_color(&h).a() > faint.a());
        assert!(!caption(&h, "Brush 0.05"));
        h.key_press(Key::Escape);
        h.run();
        assert_eq!(h.state().session.elevation.tenths(), 5);
        assert_eq!(h.state().session.revision(), 2);
        assert_eq!(edge_color(&h), faint);
        assert!(!linked(&h));
        assert!(caption(&h, "Wall #1 at 0.14 · Brush 0.05"));
    }
}

#[test]
fn invalid_drafts_cannot_advertise_or_apply_an_old_fill() {
    for text in ["−1.", "−1.177", "−1.21"] {
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), 1.5);
        let s = &mut h.state_mut().session;
        s.begin_stroke((0.5, 0.5));
        assert!(s.finish_stroke().unwrap());
        s.tool = Tool::Fill;
        h.run();
        let at = tile_center(&h, 0, 0);
        h.hover_at(at);
        h.run();
        assert!(caption(&h, "Fill erases"));
        begin_elevation_input(&mut h, text);
        h.run();
        h.hover_at(at);
        h.run();
        assert!(!caption(&h, "Fill erases"));
        elevation_button(&mut h, at, true);
        elevation_button(&mut h, at, false);
        h.run();
        assert_eq!(h.state().session.revision(), 1);
        assert_eq!(
            h.state().session.map().dungeon().at(Cell::new(0, 0, 0)),
            Some(NodeId(1))
        );
    }
}

#[test]
fn first_stack_pick_uses_the_visible_draft_and_tabs_only_restore_committed_heights() {
    use crate::inspect::Target;
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), scale);
        let s = &mut h.state_mut().session;
        let second = s.add_map("Loft").unwrap();
        for ticks in [5, 14] {
            s.elevation = Elevation::from_tenths(ticks).unwrap();
            s.begin_stroke((0.5, 0.5));
            assert!(s.finish_stroke().unwrap());
        }
        s.elevation = "0.5".parse().unwrap();
        h.run();
        h.get_by_role_and_label(Role::Button, "2  Loft").focus();
        h.run();
        h.key_press(Key::Enter);
        h.run();
        h.get_by_label("1 · Map 1").click();
        h.run();
        begin_elevation_input(&mut h, "−1.17");
        h.run();
        h.get_by_label("Band -1.2");
        h.get_by_label("2 · Loft").click();
        h.run();
        assert_eq!(h.state().session.map_id(), second);
        h.get_by_label("Band 0");
        h.get_by_label("1 · Map 1").click();
        h.run();
        h.get_by_label("Band 0.1");
        assert_eq!(h.state().session.elevation.tenths(), 5);
        h.get_by_label("Outliner").click();
        h.run();
        begin_elevation_input(&mut h, "0.14");
        h.run();
        let at = tile_center(&h, 0, 0);
        for id in [2, 1] {
            elevation_button(&mut h, at, true);
            h.run();
            elevation_button(&mut h, at, false);
            h.run();
            let e = h.state();
            assert_eq!(
                e.canvas.inspection.current(&e.session),
                Some(Target::Tile(NodeId(id)))
            );
            assert_eq!(e.session.elevation.tenths(), 14);
            assert_eq!(e.session.revision(), 2);
        }
    }
}
