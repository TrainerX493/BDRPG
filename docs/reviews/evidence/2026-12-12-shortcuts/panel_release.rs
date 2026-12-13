#[test]
fn panel_release_orders() {
    use bevy_egui::egui::{self, pos2, vec2, Event, Modifiers, PointerButton};
    use editor_model::{Session, Tool};
    let mut bad = Vec::new();
    for (start, name, target, map) in [
        (Tool::Erase, "Floor", Tool::Floor, pos2(673., 400.)),
        (Tool::Floor, "Erase", Tool::Erase, pos2(753., 400.)),
    ] {
        for case in [
            "map",
            "hover/map",
            "hover-map",
            "panel/map",
            "map-panel",
            "panel-map",
            "panel-map-held",
            "split-release",
            "split-release-held",
        ] {
            let dir = tempfile::tempdir().unwrap();
            let session = Session::create(&dir.path().join("project")).unwrap();
            let keys = Keymap::from_path(Ok(dir.path().join("keys")), session.directory());
            let mut e = Editor::new(session, keys, None, None);
            e.session.begin_stroke((0.5, 0.5));
            assert!(e.session.finish_stroke().unwrap());
            e.session.save().unwrap();
            let saved = e.session.map().dungeon().clone();
            e.session.tool = start;
            e.canvas
                .set_view(crate::canvas::View::new(vec2(0.5, 0.5), 80.));
            let ctx = egui::Context::default();
            let draw = |e: &mut Editor, events| {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(1366., 768.),
                    )),
                    events,
                    ..Default::default()
                };
                ctx.run_ui(raw, |ui| {
                    route(ui.ctx(), e);
                    crate::workspace::show(ui, e);
                })
            };
            draw(&mut e, vec![]).drop_without_applying_deltas();
            let out = draw(&mut e, vec![]);
            let panel = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.rows.first()?.text() == name => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap();
            out.drop_without_applying_deltas();
            let button = |pos, pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            let hover = || vec![Event::PointerMoved(panel)];
            let down = |p| vec![Event::PointerMoved(p), button(p, true)];
            let up = |p| vec![button(p, false)];
            let click = |p| [down(p), up(p)].concat();
            // Split the brush down from its release; deliver that release with the next map press.
            let batches = match case {
                "map" => vec![click(map)],
                "hover/map" => vec![hover(), click(map)],
                "hover-map" => vec![[hover(), click(map)].concat()],
                "panel/map" => vec![click(panel), click(map)],
                "map-panel" => vec![[click(map), click(panel)].concat()],
                "panel-map" => vec![[click(panel), click(map)].concat()],
                "panel-map-held" => vec![[click(panel), down(map)].concat(), vec![], up(map)],
                "split-release" => vec![down(panel), [up(panel), click(map)].concat()],
                "split-release-held" => vec![
                    down(panel),
                    [up(panel), down(map)].concat(),
                    vec![],
                    up(map),
                ],
                _ => unreachable!(),
            };
            let mut armed = false;
            for events in batches {
                draw(&mut e, events).drop_without_applying_deltas();
                armed |= e.session.stroke().is_some();
            }
            let s = &e.session;
            let floors = s.map().dungeon().floors().len();
            let ok = s.stroke().is_none()
                && match case {
                    "map" | "hover/map" | "hover-map" => {
                        s.tool == start
                            && s.revision() == 2
                            && s.unsaved()
                            && floors == if start == Tool::Erase { 0 } else { 2 }
                    }
                    _ => {
                        s.revision() == 1
                            && !s.unsaved()
                            && s.map().dungeon() == &saved
                            && (!matches!(case, "panel/map" | "map-panel") || s.tool == target)
                            && (!case.ends_with("-held") || !armed)
                    }
                };
            println!("{start:?}->{name} {case}: tool={:?} rev={} dirty={} floors={floors} armed={armed} ok={ok}",
                s.tool, s.revision(), s.unsaved());
            if !ok {
                bad.push((start, case));
            }
        }
    }
    assert!(bad.is_empty(), "panel order failures: {bad:?}");
}
