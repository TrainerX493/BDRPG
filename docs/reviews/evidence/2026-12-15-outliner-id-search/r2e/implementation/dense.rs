
    #[test]
    fn extra_r2e_compact_dense_clear_remains_virtual() {
        use egui::{Event, PointerButton::Primary};
        let root = tempfile::tempdir().unwrap();
        let edits: Vec<_> = (0..16_384)
            .map(|i| Edit::Paint(NodeId(i as u64 + 1), Cell::new(i % 128, i / 128, 0)))
            .collect();
        let map = Dungeon::default().edited(&edits).unwrap();
        let mut project = Project::default();
        project.add_map("Dense".into(), map).unwrap();
        project.save(root.path()).unwrap();
        let file = root.path().join("project.json");
        let saved = std::fs::read(&file).unwrap();
        let project_panel = |h: &FindHarness| egui::containers::panel::PanelState::load(
            &h.ctx, "project".into()
        ).unwrap().outer_rect;
        for scale in [1., 1.5] {
            let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
            let start = project_panel(&h).center_bottom();
            let end = start - egui::vec2(0., 120.);
            h.hover_at(start);
            h.drag_at(start);
            h.hover_at(end);
            h.drop_at(end);
            h.run();
            let p = project_panel(&h);
            assert!(p.height() <= 92.);
            let brush = h.get_by_label("Brushes").rect();
            let field = h.get_by_role(Role::TextInput).rect().center();
            batch(&mut h, click_events(field, Primary).into_iter().chain([Event::Paste("16384".into())]));
            assert_eq!(find(&h), "16384");
            h.input_mut().events.extend([
                Event::PointerMoved(p.center_bottom() - egui::vec2(0., 10.)),
                Event::MouseWheel {
                    phase: egui::TouchPhase::Move,
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0., -200.),
                    modifiers: egui::Modifiers::NONE,
                },
            ]);
            h.run_steps(10);
            let label = "Tile Space #16384   (127, 127)";
            let row = h.get_by_role_and_label(Role::Button, label).rect();
            assert!(p.contains_rect(row));
            batch(&mut h, click_events(row.center(), Primary));
            assert_eq!(current(&h), Some(Target::Tile(NodeId(16384))));
            let clear = h.get_by_role_and_label(Role::Button, "×").rect().center();
            batch(&mut h, click_events(clear, Primary));
            assert_eq!(find(&h), "");
            assert_eq!(current(&h), Some(Target::Tile(NodeId(16384))));
            assert!(h.output().shapes.iter().any(|s| {
                matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == label
                    && s.clip_rect.expand(0.8).contains_rect(t.visual_bounding_rect()))
            }), "selected far row not fully visible after Clear {scale}×");
            let buttons = h.get_all_by_role(Role::Button).count();
            assert!(buttons < 128);
            assert_eq!(project_panel(&h), p);
            assert_eq!(h.get_by_label("Brushes").rect(), brush);
            assert_eq!(h.state().session.revision(), 0);
            println!("dense compact {scale}×: 16384 tiles, {buttons} button widgets, last row visible and selected after Clear");
        }
        assert_eq!(std::fs::read(file).unwrap(), saved);
    }
