mod audit {
    use super::*;
    use egui::{Event, Key, Modifiers, PointerButton::Primary};
    type H = Harness<'static, Editor>;
    const LABEL: &str = "Tile Space #12   (2, 0)";
    fn base() -> bool {
        std::env::var("FIND_REF").unwrap().starts_with("73e5bbe")
    }
    fn start(scale: f32, extra: bool) -> (tempfile::TempDir, H) {
        let p = tempfile::tempdir().unwrap();
        let edits: Vec<_> = [1, 2, 12, 21, 122]
            .into_iter()
            .take(if extra { 5 } else { 4 })
            .enumerate()
            .map(|(x, id)| Edit::Paint(NodeId(id), Cell::new(x as i32, 0, 0)))
            .collect();
        let mut project = Project::default();
        project
            .add_map("Trace".into(), Dungeon::default().edited(&edits).unwrap())
            .unwrap();
        project.save(p.path()).unwrap();
        let mut h = workspace(Session::open(p.path(), None).unwrap(), scale);
        h.get_by_label("Tile Space #2   (1, 0)").click();
        h.run();
        (p, h)
    }
    fn check(h: &H) {
        assert_eq!(current(h), Some(Target::Tile(NodeId(2))));
        assert_eq!(h.state().session.tool, Tool::Floor);
        assert!(h.state().canvas.inspection.picking);
        assert_eq!(h.state().session.revision(), 0);
        assert!(!h.state().session.unsaved() && !h.state().session.can_undo());
    }
    fn step(h: &mut H, t: f64, events: impl IntoIterator<Item = Event>) {
        h.input_mut().time = Some(t);
        h.input_mut().events.extend(events);
        h.step();
    }
    fn digit(n: u8) -> [Event; 3] {
        let key = if n == 1 { Key::Num1 } else { Key::Num2 };
        let emit = |pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        [Event::Text(n.to_string()), emit(true), emit(false)]
    }
    fn result(h: &H) -> String {
        let s = h.get_by_role(Role::TextInput).value().unwrap();
        let ids: Vec<_> = h
            .state()
            .inventory
            .as_ref()
            .unwrap()
            .rows
            .iter()
            .filter_map(|r| match r {
                Row::Item(Target::Tile(id)) => Some(id.0),
                _ => None,
            })
            .collect();
        assert!(ids.iter().all(|id| id.to_string() == s));
        format!("{s}:{ids:?}")
    }
    #[test]
    fn replace_nonempty() {
        if base() {
            return;
        }
        for scale in [1., 1.5] {
            for (press, idle, extra) in [
                (true, false, false),
                (true, true, false),
                (true, false, true),
                (true, true, true),
                (false, false, true),
                (false, true, true),
            ] {
                let (_p, mut h) = start(scale, extra);
                let rect = h.get_by_role(Role::TextInput).rect();
                click_at(&mut h, rect.center());
                h.input_mut().events.extend(digit(2));
                h.run();
                assert_eq!(result(&h), "2:[2]");
                let pos = rect.left_center() + egui::vec2(5., 0.);
                let button = |pressed| Event::PointerButton {
                    pos,
                    button: Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                };
                let t = h.ctx.input(|i| i.time) + 1.;
                step(&mut h, t, [Event::PointerMoved(pos), button(true)]);
                step(
                    &mut h,
                    t + 0.115,
                    [button(false), button(true)]
                        .into_iter()
                        .chain(digit(1).into_iter().filter(|_| press)),
                );
                if idle {
                    step(&mut h, t + 0.140, []);
                }
                step(
                    &mut h,
                    t + 0.190,
                    [button(false)]
                        .into_iter()
                        .chain(digit(1).into_iter().filter(|_| !press)),
                );
                let first = result(&h);
                step(&mut h, t + 0.310, digit(2));
                h.run();
                let last = result(&h);
                check(&h);
                assert!(h.ctx.text_edit_focused());
                let actual = h.query_by_role_and_label(Role::Button, LABEL).is_some();
                let other = h
                    .query_by_role_and_label(Role::Button, "Tile Space #122   (4, 0)")
                    .is_some();
                assert_eq!(actual, last == "12:[12]");
                assert_eq!(other, last == "122:[122]");
                println!(
                    "replace {scale}x first_on_press={press} idle={idle} extra_122={extra} {first} -> {last}"
                );
            }
        }
    }
    #[test]
    fn compact() {
        let panel = |h: &H| {
            egui::containers::panel::PanelState::load(&h.ctx, "project".into())
                .unwrap()
                .outer_rect
        };
        let drag = |h: &mut H, dy| {
            let p = panel(h).center_bottom();
            let q = p + egui::vec2(0., dy);
            h.hover_at(p);
            h.drag_at(p);
            h.hover_at(q);
            h.drop_at(q);
            h.run();
        };
        let visible = |h: &H| {
            let r = panel(h);
            let mut found = vec![];
            for s in &h.output().shapes {
                if let egui::Shape::Text(t) = &s.shape {
                    let bounds = t.visual_bounding_rect();
                    if r.contains_rect(bounds)
                        && s.clip_rect.expand(1.).contains_rect(bounds)
                        && t.galley.text().starts_with("Tile Space #")
                    {
                        found.push(t.galley.text().split_whitespace().nth(2).unwrap().to_owned());
                    }
                }
            }
            found
        };
        for scale in [1., 1.5] {
            for dy in [-120., -85., 0.] {
                let (_p, mut h) = start(scale, true);
                if dy != 0. {
                    drag(&mut h, dy);
                }
                let height = panel(&h).height();
                let prior = visible(&h);
                if !base() {
                    let pos = h.get_by_role(Role::TextInput).rect().center();
                    click_at(&mut h, pos);
                    for n in [1, 2] {
                        h.input_mut().events.extend(digit(n));
                        h.run();
                    }
                    assert_eq!(result(&h), "12:[12]");
                    h.get_by_label("1 row has ID 12. Tile Space #2 stays selected but is hidden.");
                }
                let r = panel(&h);
                let before = visible(&h);
                let aim = r.center_bottom() - egui::vec2(0., 10.);
                h.input_mut().events.extend([
                    Event::PointerMoved(aim),
                    Event::MouseWheel {
                        phase: egui::TouchPhase::Move,
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0., -200.),
                        modifiers: Modifiers::NONE,
                    },
                ]);
                h.run_steps(10);
                let scrolled = visible(&h);
                if dy != 0. {
                    drag(&mut h, -dy);
                }
                check(&h);
                let expanded = visible(&h);
                if !base() {
                    assert!(expanded.contains(&"#12".to_owned()));
                }
                println!("compact {scale}x dy={dy} heights={height}/{}/{} rows={prior:?} -> {before:?} scrolled={scrolled:?} expanded={expanded:?}",r.height(),panel(&h).height());
            }
        }
    }
}
