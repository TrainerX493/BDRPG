
    #[test]
    fn extra_r2e_keys_keep_their_order_on_pointer_and_map_changes() {
        use egui::{Event, Key, Modifiers, PointerButton::Primary};
        let root = find_fixture();
        let saved = std::fs::read(root.path().join("project.json")).unwrap();
        for scale in [1., 1.5] {
            // A key actually preceding a click is still edited at the old caret.
            let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
            find_selected(&mut h, "28");
            let t = h.ctx.input(|i| i.time) + 1.;
            let start = find_caret(&h, "28", 0);
            find_frame(&mut h, t, key_events(Key::Num8, "8").into_iter().chain(click_events(start, Primary)));
            batch(&mut h, key_events(Key::Num1, "1"));
            assert_eq!(find(&h), "1288");

            let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
            find_selected(&mut h, "98765");
            let t = h.ctx.input(|i| i.time) + 1.;
            let [moved, down, up] = click_events(find_caret(&h, "98765", 2), Primary);
            find_frame(&mut h, t, [moved, down.clone()]);
            find_frame(
                &mut h,
                t + 0.115,
                [up.clone(), down].into_iter().chain(key_events(Key::Num1, "1")),
            );
            let home = [true, false].map(|pressed| Event::Key {
                key: Key::Home,
                physical_key: Some(Key::Home),
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            });
            find_frame(&mut h, t + 0.140, home.into_iter().chain(key_events(Key::Num2, "2")));
            find_frame(&mut h, t + 0.190, [up]);
            assert_eq!(find(&h), "21");
            batch(&mut h, key_events(Key::Num8, "8"));
            assert_eq!(find(&h), "281");
            assert_eq!(h.state().session.revision(), 0);

            let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
            find_selected(&mut h, "28");
            let t = h.ctx.input(|i| i.time) + 1.;
            let [moved, down, up] = click_events(find_caret(&h, "28", 0), Primary);
            find_frame(&mut h, t, [moved, down].into_iter().chain(key_events(Key::Num1, "1")));
            h.input_mut().focused = false;
            find_frame(&mut h, t + 0.140, [Event::WindowFocused(false)]);
            assert_eq!(find(&h), "128");
            h.input_mut().focused = true;
            find_frame(&mut h, t + 1., [up]);
            let caption = h.get_by_label("Open map 1 · Archive").rect().center();
            batch(&mut h, click_events(caption, Primary));
            assert!(!h.ctx.egui_wants_keyboard_input());
            batch(&mut h, key_events(Key::W, "w"));
            assert_eq!(find(&h), "128");
            assert_eq!(h.state().session.tool, Tool::Wall);

            let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
            h.state_mut().open_from_list(MapId(2));
            h.state_mut().open_from_list(MapId(1));
            h.run();
            find_selected(&mut h, "28");
            let t = h.ctx.input(|i| i.time) + 1.;
            let [moved, down, up] = click_events(find_caret(&h, "28", 0), Primary);
            find_frame(&mut h, t, [moved, down].into_iter().chain(key_events(Key::W, "w")));
            let tab = h.get_by_label("2 · Garden").rect().center();
            h.ctx.options_mut(|o| o.max_passes = 1.try_into().unwrap());
            find_frame(&mut h, t + 0.140, [up]);
            find_frame(&mut h, t + 0.185, click_events(tab, Primary));
            h.run();
            assert_eq!(h.state().session.map_id(), MapId(2));
            assert_eq!(find(&h), "");
            assert_eq!(h.state().session.tool, Tool::Floor);
            assert_eq!(h.state().session.revision(), 0);
            assert!(!h.state().session.unsaved());
            println!("context {scale}× prior key, held Home, blur/click, map tab all preserved");
        }
        assert_eq!(std::fs::read(root.path().join("project.json")).unwrap(), saved);
    }

    #[test]
    fn extra_r2e_compact_wrap_clear_and_map_list() {
        use egui::{Event, PointerButton::Primary};
        let root = tempfile::tempdir().unwrap();
        let title = "Archive of the intentionally long map caption used to exercise truncation";
        let map = Dungeon::default().edited(&[
            Edit::Paint(NodeId(2), Cell::new(1, 0, 0)),
            Edit::Paint(NodeId(12), Cell::new(3, 0, 0)),
        ]).unwrap();
        let mut project = Project::default();
        project.add_map(title.into(), map).unwrap();
        project.save(root.path()).unwrap();
        let file = root.path().join("project.json");
        let saved = std::fs::read(&file).unwrap();
        let panel = |h: &FindHarness, name: &str| egui::containers::panel::PanelState::load(
            &h.ctx, egui::Id::new(name)
        ).unwrap().outer_rect;
        let scroll = |h: &mut FindHarness, amount| {
            let pos = panel(h, "project").center_bottom() - egui::vec2(0., 8.);
            h.input_mut().events.extend([
                Event::PointerMoved(pos),
                Event::MouseWheel {
                    phase: egui::TouchPhase::Move,
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0., amount),
                    modifiers: egui::Modifiers::NONE,
                }
            ]);
            h.run_steps(10);
        };
        for scale in [1., 1.5] {
            let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
            h.get_by_label("Tile Space #2   (1, 0)").click();
            h.run();
            let mut left = panel(&h, "left");
            left.max.x = left.min.x + 155.;
            h.ctx.data_mut(|data| {
                data.insert_persisted(
                    egui::Id::new("left"),
                    egui::containers::panel::PanelState { outer_rect: left },
                );
            });
            h.run();
            let start = panel(&h, "project").center_bottom();
            let end = start - egui::vec2(0., 120.);
            h.hover_at(start);
            h.drag_at(start);
            h.hover_at(end);
            h.drop_at(end);
            h.run();
            let compact = panel(&h, "project");
            let brushes = h.get_by_label("Brushes").rect();
            let outliner_field = h.get_by_role(Role::TextInput).rect();
            assert!(compact.contains_rect(outliner_field));
            println!("wrap {scale}× pane={compact:?} left={:?} field={outliner_field:?}", panel(&h, "left"));
            assert!(panel(&h, "left").width() <= 156. && compact.height() <= 92.);
            let miss = "18446744073709551616";
            let note = format!("No object on this map has ID {miss}. Tile Space #2 stays selected but is hidden.");
            batch(&mut h, click_events(outliner_field.center(), Primary).into_iter().chain([Event::Paste(miss.into())]));
            assert_eq!(find(&h), miss);
            assert!(h.state().inventory.as_ref().unwrap().rows.is_empty());
            let mut first = false;
            let mut last = false;
            for _ in 0..21 {
                for shape in &h.output().shapes {
                    if let egui::Shape::Text(t) = &shape.shape {
                        if t.galley.text() == note {
                            let b = t.visual_bounding_rect();
                            let clip = shape.clip_rect.intersect(compact).expand(1.);
                            assert!(b.height() >= 2. * 9.);
                            assert!(shape.clip_rect.bottom() <= brushes.top() + 1.);
                            first |= clip.contains(b.left_top());
                            last |= clip.contains(b.left_bottom());
                        }
                    }
                }
                if first && last { break; }
                scroll(&mut h, -10.);
            }
            assert!(first && last, "wrapped miss {scale}× first={first} last={last}");
            assert_eq!(current(&h), Some(Target::Tile(NodeId(2))));
            assert_eq!(panel(&h, "project"), compact);
            assert_eq!(h.get_by_label("Brushes").rect(), brushes);
            let clear = h.get_by_role_and_label(Role::Button, "×").rect();
            assert!(compact.contains_rect(clear));
            batch(&mut h, click_events(clear.center(), Primary));
            assert_eq!(find(&h), "");
            assert!(h.output().shapes.iter().any(|s| {
                matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == "Tile Space #2   (1, 0)"
                    && s.clip_rect.expand(0.8).contains_rect(t.visual_bounding_rect()))
            }), "clear should reveal old selected row {scale}×");
            let maps = h.get_by_label("Map List").rect().center();
            batch(&mut h, click_events(maps, Primary));
            assert!(h.state().inventory.is_none());
            assert_eq!(h.state().session.map_id(), MapId(1));
            assert_eq!(h.state().session.revision(), 0);
            // Map List has its own existing scroll minimum; compare that
            // view against the same direct Map List layout, not Outliner's.
            let mut control = workspace(Session::open(root.path(), None).unwrap(), scale);
            control.get_by_label("Map List").click();
            control.run();
            control.ctx.data_mut(|data| {
                for (id, rect) in [("left", left), ("project", compact)] {
                    data.insert_persisted(
                        egui::Id::new(id),
                        egui::containers::panel::PanelState { outer_rect: rect },
                    );
                }
            });
            control.run();
            assert_eq!(panel(&h, "project"), panel(&control, "project"));
            assert_eq!(h.get_by_label("Brushes").rect(), control.get_by_label("Brushes").rect());
            println!("compact controls {scale}×: long label, all wrapped miss lines, clear/reveal, Map List and brushes");
        }
        assert_eq!(std::fs::read(file).unwrap(), saved);
    }
