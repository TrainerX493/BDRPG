//! Finish-only Floor uses the existing input ownership and exact elevation path.
use super::*;
use bdrpg::dungeon::{Dungeon, Edit, Finish, NodeId};
use bdrpg::spatial::{Cell, Side};

fn cell(x: i32, z: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z,
        level: Elevation::from_tenths(ticks).unwrap(),
    }
}

fn fixture() -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), cell(0, 0, 13)),
            Edit::Paint(NodeId(2), cell(-1, 0, 43)),
            Edit::Paint(NodeId(3), cell(1, 0, 53)),
            Edit::SetFinish(NodeId(1), NodeId(2), Finish::Step),
            Edit::SetFinish(NodeId(1), NodeId(3), Finish::Ramp),
            Edit::SetStart(Some(NodeId(1))),
        ])
        .unwrap()
}

fn finish_harness(
    root: &std::path::Path,
    scale: f32,
    initial: i32,
) -> (Harness<'static, Editor>, Dungeon) {
    let map = fixture();
    let mut editor = crate::shortcuts::tests::editor(root);
    let path = root.join("finish-fixture");
    std::fs::create_dir(&path).unwrap();
    editor.session = crate::authored_fixture::open(&path, &map);
    editor.session.elevation = Elevation::from_tenths(initial).unwrap();
    (paint_height_harness_for_editor(editor, scale), map)
}

fn world(h: &Harness<'_, Editor>, x: f32, z: f32) -> egui::Pos2 {
    let (frame, view) = h.state().canvas.drawn.unwrap();
    let point = view.to_screen(frame, egui::pos2(x, z));
    assert!(frame.contains(point));
    point
}

fn changed(map: &Dungeon) -> Dungeon {
    map.edited(&[Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp)])
        .unwrap()
}

#[test]
fn finish_only_checkbox_keeps_wrapped_toolbar_height_tab_order_and_tool_scope() {
    for scale in [1., 1.5] {
        for size in [vec2(1280., 720.), vec2(1366., 768.)] {
            let root = tempfile::tempdir().unwrap();
            let (mut h, before) = finish_harness(root.path(), scale, 13);
            h.set_size(size / scale);
            h.run();
            let frame = map_frame(&h);
            let checkbox = h.get_by_label("Finish only");
            let bounds = checkbox.rect();
            assert_eq!(checkbox.accesskit_node().toggled(), Some(Toggled::False));
            assert!(bounds.left() >= frame.left() && bounds.right() <= frame.right());
            assert!(bounds.bottom() <= frame.top());
            assert!(!bounds.intersects(h.get_by_label("Steps").rect()));
            assert!(h.output().shapes.iter().any(|shape| matches!(&shape.shape,
                egui::Shape::Text(text) if text.galley.text() == "Finish only"
                    && !text.galley.elided && shape.clip_rect.expand(1.).contains_rect(text.visual_bounding_rect())
            )));
            begin_elevation_input(&mut h, "0.13");
            h.run();
            for label in ["Auto Wall", "Steps", "Finish only"] {
                h.key_press(Key::Tab);
                h.run();
                assert!(
                    h.get_by_label(label).is_focused(),
                    "{scale}× {size:?}: {label}"
                );
            }
            h.key_press(Key::Space);
            h.run();
            assert_eq!(
                h.get_by_label("Finish only").accesskit_node().toggled(),
                Some(Toggled::True)
            );
            assert!(h.state().session.finish_only());
            assert_eq!(map_frame(&h), frame);
            for tool in ["Fill", "Erase", "Floor"] {
                brush(&h, tool).click();
                h.run();
                assert_eq!(h.query_by_label("Finish only").is_some(), tool == "Floor");
                assert!(h.state().session.finish_only());
                assert_eq!(map_frame(&h), frame);
            }
            let s = &h.state().session;
            assert_eq!(s.map().dungeon(), &before);
            assert_eq!(s.revision(), 0);
            assert!(!s.unsaved() && !s.can_undo());
        }
    }
}

#[test]
fn finish_only_first_map_press_uses_pending_exact_height_and_refuses_invalid_draft() {
    for scale in [1., 1.5] {
        for from_upper in [false, true] {
            // Same-band nonexact height, so a bad elevation target must not merely
            // pick the nearest floor rendered under the cursor.
            for split in [false, true] {
                let (x, input, anchor, side) = if from_upper {
                    (-0.08, "0.43", cell(-1, 0, 43), Side::East)
                } else {
                    (0.08, "0.13", cell(0, 0, 13), Side::West)
                };
                let root = tempfile::tempdir().unwrap();
                let (mut h, before) = finish_harness(root.path(), scale, anchor.level.tenths());
                h.get_by_label("Finish only").click();
                h.run();
                h.get_by_label("Steps").click();
                h.run();
                assert!(h.state().session.smooth_paint_default());
                let expected = changed(&before);
                // The committed height would change this edge, so falling back
                // to it after typing an invalid draft must not start a stroke.
                let at = world(&h, x, 0.5);
                assert!(h.state().session.would_change((x, 0.5)));
                begin_elevation_input(&mut h, "0.123");
                if split {
                    h.run();
                }
                elevation_button(&mut h, at, true);
                h.step();
                let s = &h.state().session;
                assert_eq!(s.elevation, anchor.level);
                assert!(s.stroke().is_none());
                assert_eq!(s.map().dungeon(), &before);
                assert_eq!(s.revision(), 0);
                elevation_button(&mut h, at, false);
                h.run();
                let s = &h.state().session;
                assert!(s.stroke().is_none());
                assert_eq!(s.map().dungeon(), &before);
                assert_eq!(s.revision(), 0);

                // A valid but nonexact height in the same band is allowed
                // to commit as a cursor setting, but yields no edge edits.
                begin_elevation_input(&mut h, "0.05");
                if split {
                    h.run();
                }
                let at = world(&h, x, 0.5);
                elevation_button(&mut h, at, true);
                h.step();
                let s = &h.state().session;
                assert_eq!(s.elevation.tenths(), 5);
                assert!(s.stroke().unwrap().edges().is_empty());
                assert_eq!(s.map().dungeon(), &before);
                assert_eq!(s.revision(), 0);
                elevation_button(&mut h, at, false);
                h.run();
                assert!(h.state().session.stroke().is_none());
                assert_eq!(h.state().session.map().dungeon(), &before);
                assert_eq!(h.state().session.revision(), 0);
                begin_elevation_input(&mut h, input);
                if split {
                    h.run();
                }
                let at = world(&h, x, 0.5);
                elevation_button(&mut h, at, true);
                h.step();
                let s = &h.state().session;
                assert_eq!(s.elevation, anchor.level);
                assert_eq!(s.stroke().unwrap().edges(), [anchor.edge(side)]);
                assert!(s.stroke().unwrap().cells().is_empty());
                assert_eq!(s.map().dungeon(), &before);
                assert_eq!(s.revision(), 0);
                elevation_button(&mut h, at, false);
                h.run();
                let s = &mut h.state_mut().session;
                assert_eq!(s.map().dungeon(), &expected);
                assert_eq!(s.revision(), 1);
                assert!(s.undo());
                assert_eq!(s.map().dungeon(), &before);
                assert!(!s.can_undo());
                assert!(s.redo());
                assert_eq!(s.map().dungeon(), &expected);
            }
        }
    }
}

#[test]
fn finish_only_hover_follows_the_exact_pending_height_and_highlights_just_one_edge() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, before) = finish_harness(root.path(), scale, 5);
        h.get_by_label("Finish only").click();
        h.run();
        h.get_by_label("Steps").click();
        h.run();
        let (frame, view) = h.state().canvas.drawn.unwrap();
        let at = world(&h, 0.08, 0.5);
        h.hover_at(at);
        h.run();
        assert!(h.output().shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Text(text) if text.galley.text() == "Finish only · No change at 0.05 · No exact editable endpoint on hovered edge · Visible Tile Space #1 at 0.13"
        )));
        begin_elevation_input(&mut h, "0.13");
        h.run();
        h.hover_at(at);
        h.run();
        let (next_frame, next_view) = h.state().canvas.drawn.unwrap();
        assert_eq!(next_frame, frame);
        assert_eq!((next_view.center, next_view.zoom), (view.center, view.zoom));
        assert!(!h.output().shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Text(text) if text.galley.text().contains("Move Tile Space") || text.galley.text().contains("Finish only · No change")
        )));
        assert!(h.output().shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Text(text) if text.galley.text() == "Finish only · Tile Space #1 at 0.13 · West: Step to #2 at 0.43"
                && shape.clip_rect.contains_rect(text.visual_bounding_rect())
        )));
        // Inspect the actual hover draw command at the projected west edge.
        let a = next_view.to_screen(next_frame, egui::pos2(0., 0.));
        let b = next_view.to_screen(next_frame, egui::pos2(0., 1.));
        let highlight = egui::Color32::from_rgb(250, 222, 120);
        let edges: Vec<_> = h
            .output()
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect)
                    if rect.stroke.color == highlight && next_frame.contains_rect(rect.rect) =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect();
        assert_eq!(edges.len(), 1, "{scale}×: {edges:?}");
        assert!((edges[0].center() - a.lerp(b, 0.5)).length() < 1.);
        assert!(edges[0].height() > next_view.zoom && edges[0].width() < next_view.zoom * 0.5);
        let s = &h.state().session;
        assert_eq!(s.elevation.tenths(), 5, "draft is preview only");
        assert_eq!(s.map().dungeon(), &before);
        assert_eq!(s.revision(), 0);
    }
}

#[test]
fn finish_only_mode_activation_cancels_either_held_stroke_and_blocks_batched_replacement() {
    for scale in [1., 1.5] {
        for start_finish_only in [false, true] {
            for (batch_release, new_press) in [(false, false), (true, false), (true, true)] {
                let root = tempfile::tempdir().unwrap();
                let (mut h, before) = finish_harness(root.path(), scale, 13);
                if start_finish_only {
                    h.get_by_label("Finish only").click();
                    h.run();
                }
                h.get_by_label("Steps").click();
                h.run();
                begin_elevation_input(&mut h, "0.13");
                h.run();
                for label in ["Auto Wall", "Ramps", "Finish only"] {
                    h.key_press(Key::Tab);
                    h.run();
                    assert!(h.get_by_label(label).is_focused());
                }
                let case = format!("{scale}× finish={start_finish_only} batch_release={batch_release} new_press={new_press}");
                let (at, end) = if start_finish_only {
                    // Drag along the shared edge, crossing a grid corner but
                    // retaining that same supported edge in the preview.
                    (world(&h, 0.04, 0.15), world(&h, 0.04, 0.92))
                } else {
                    (world(&h, 0.5, 0.5), world(&h, 0.5, 1.5))
                };
                let next = world(&h, 0.5, -0.5);
                elevation_button(&mut h, at, true);
                h.step();
                assert!(h.get_by_label("Finish only").is_focused(), "{case}");
                h.input_mut().events.push(egui::Event::PointerMoved(end));
                h.step();
                assert!(h.get_by_label("Finish only").is_focused(), "{case}");
                // A genuine moved drag, not a click whose release would
                // surrender the checkbox's focus through normal egui input.
                assert!(
                    h.ctx
                        .input(|i| i.pointer.primary_down() && i.pointer.is_decidedly_dragging()),
                    "{case}"
                );
                let s = &h.state().session;
                let stroke = s.stroke().unwrap();
                if start_finish_only {
                    assert_eq!(stroke.edges(), [cell(0, 0, 13).edge(Side::West)], "{case}");
                } else {
                    assert_eq!(stroke.cells().len(), 2, "{case}");
                    assert!(
                        stroke.cells().contains(&(0, 0)) && stroke.cells().contains(&(0, 1)),
                        "{case}"
                    );
                }
                assert_eq!(s.map().dungeon(), &before, "{case}");
                h.input_mut().events.push(egui::Event::Text(" ".into()));
                elevation_keys(&mut h, &[Key::Space]);
                if batch_release {
                    elevation_button(&mut h, end, false);
                }
                if new_press {
                    elevation_button(&mut h, next, true);
                }
                h.step();
                let s = &h.state().session;
                assert_eq!(s.finish_only(), !start_finish_only, "{case}");
                assert!(s.stroke().is_none(), "{case}");
                assert_eq!(s.map().dungeon(), &before, "{case}");
                assert_eq!(s.revision(), 0, "{case}");
                if !batch_release || new_press {
                    elevation_button(&mut h, if new_press { next } else { end }, false);
                }
                h.run();
                let s = &h.state().session;
                assert!(s.stroke().is_none(), "{case}");
                assert_eq!(s.map().dungeon(), &before, "{case}");
                assert!(!s.can_undo() && !s.unsaved(), "{case}");
                let (fresh, expected) = if start_finish_only {
                    // Switching off restores ordinary Floor, including new allocations.
                    let id = before.next_node_id().unwrap();
                    (
                        world(&h, 0.5, 1.5),
                        before
                            .edited(&[
                                Edit::Paint(id, cell(0, 1, 13)),
                                Edit::PaintFinish(id, Finish::Ramp),
                            ])
                            .unwrap(),
                    )
                } else {
                    (world(&h, 0.08, 0.5), changed(&before))
                };
                elevation_button(&mut h, fresh, true);
                elevation_button(&mut h, fresh, false);
                h.run();
                let s = &h.state().session;
                assert_eq!(s.map().dungeon(), &expected, "{case}");
                assert_eq!(s.revision(), 1, "{case}");
                assert_eq!(s.map().retained_undo_depth(), 1, "{case}");
            }
        }
    }
}

#[test]
fn finish_only_stationary_click_release_with_space_keeps_stock_focus_and_original_stroke() {
    for scale in [1., 1.5] {
        for start_finish_only in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let (mut h, before) = finish_harness(root.path(), scale, 13);
            if start_finish_only {
                h.get_by_label("Finish only").click();
                h.run();
            }
            h.get_by_label("Steps").click();
            h.run();
            begin_elevation_input(&mut h, "0.13");
            h.run();
            for label in ["Auto Wall", "Ramps", "Finish only"] {
                h.key_press(Key::Tab);
                h.run();
                assert!(h.get_by_label(label).is_focused());
            }
            assert_eq!(
                h.ctx
                    .options(|options| options.input_options.surrender_focus_on),
                egui::SurrenderFocusOn::Clicks
            );
            let at = if start_finish_only {
                world(&h, 0.08, 0.5)
            } else {
                world(&h, 0.5, 0.5)
            };
            elevation_button(&mut h, at, true);
            h.step();
            assert!(h.get_by_label("Finish only").is_focused());
            assert!(h
                .ctx
                .input(|input| input.pointer.could_any_button_be_click()));
            assert!(h.state().session.stroke().is_some());
            assert_eq!(h.state().session.map().dungeon(), &before);
            // Distinguish this from a real drag. Egui 0.36.2 defaults to
            // surrender on clicks. Checkbox::ui reads its previous response
            // for styling before allocating the real checkbox; on this
            // release outside, that read relinquishes focus, so the batched
            // Space isn't an accepted checkbox activation.
            h.input_mut().events.push(egui::Event::Text(" ".into()));
            elevation_keys(&mut h, &[Key::Space]);
            elevation_button(&mut h, at, false);
            h.step();
            assert!(h.ctx.input(|input| input.pointer.any_click()));
            assert!(!h.get_by_label("Finish only").is_focused());
            let s = &mut h.state_mut().session;
            let posted = changed(&before);
            assert_eq!(s.finish_only(), start_finish_only);
            assert!(s.stroke().is_none());
            assert_eq!(s.map().dungeon(), &posted);
            assert_eq!(s.revision(), 1);
            assert_eq!(s.map().retained_undo_depth(), 1);
            assert!(s.undo());
            assert_eq!(s.map().dungeon(), &before);
            assert!(!s.can_undo());
            assert!(s.redo());
            assert_eq!(s.map().dungeon(), &posted);
            h.run();
            // An actual fresh activation still works, without changing the
            // model until the fresh stroke in the newly selected mode.
            h.get_by_label("Finish only").click();
            h.run();
            assert_eq!(h.state().session.finish_only(), !start_finish_only);
            assert_eq!(h.state().session.revision(), 1);
            let (fresh, expected) = if start_finish_only {
                let id = posted.next_node_id().unwrap();
                (
                    world(&h, 0.5, 1.5),
                    posted
                        .edited(&[
                            Edit::Paint(id, cell(0, 1, 13)),
                            Edit::PaintFinish(id, Finish::Ramp),
                        ])
                        .unwrap(),
                )
            } else {
                h.get_by_label("Ramps").click();
                h.run();
                (world(&h, 0.08, 0.5), before)
            };
            elevation_button(&mut h, fresh, true);
            elevation_button(&mut h, fresh, false);
            h.run();
            assert_eq!(h.state().session.map().dungeon(), &expected);
            assert_eq!(h.state().session.revision(), 2);
        }
    }
}
