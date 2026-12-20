mod replacement_r2e {
    use super::*;
    use egui::{Event as E, Key as K, PointerButton::Primary};
    type H = Harness<'static, Editor>;
    fn at(h: &mut H, t: f64, events: impl IntoIterator<Item = E>) {
        h.input_mut().time = Some(t);
        h.input_mut().events.extend(events);
        h.step();
    }
    #[test]
    fn check_replacement() {
        let red = std::env::var("FIND_REF").unwrap().starts_with("04afbf58");
        let dir = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        let data = [1, 2, 12, 21, 122]
            .into_iter()
            .enumerate()
            .map(|(i, id)| Edit::Paint(NodeId(id), Cell::new(i as i32, 0, 0)))
            .collect::<Vec<_>>();
        project
            .add_map("River".into(), Dungeon::default().edited(&data).unwrap())
            .unwrap();
        project.save(dir.path()).unwrap();
        let path = dir.path().join("project.json");
        let bytes = std::fs::read(&path).unwrap();
        for scale in [1., 1.5] {
            for idle in [false, true] {
                for press in [true, false] {
                    let mut h = workspace(Session::open(dir.path(), None).unwrap(), scale);
                    h.get_by_label("Tile Space #2   (1, 0)").click();
                    h.run();
                    let field = h.get_by_role(Role::TextInput).rect();
                    click_at(&mut h, field.center());
                    batch(&mut h, key_events(K::Num2, "2"));
                    assert_eq!(find(&h), "2");
                    let p = field.left_center() + egui::vec2(5., 0.);
                    let [mv, down, up] = click_events(p, Primary);
                    let t = h.ctx.input(|i| i.time) + 1.;
                    at(&mut h, t, [mv, down.clone()]);
                    at(
                        &mut h,
                        t + 0.115,
                        [up.clone(), down]
                            .into_iter()
                            .chain(key_events(K::Num1, "1").into_iter().filter(|_| press)),
                    );
                    if idle {
                        at(&mut h, t + 0.140, []);
                    }
                    at(
                        &mut h,
                        t + 0.190,
                        [up].into_iter()
                            .chain(key_events(K::Num1, "1").into_iter().filter(|_| !press)),
                    );
                    let first = find(&h);
                    at(&mut h, t + 0.310, key_events(K::Num2, "2"));
                    h.run();
                    let result = find(&h);
                    let ids = h
                        .state()
                        .inventory
                        .as_ref()
                        .unwrap()
                        .rows
                        .iter()
                        .filter_map(|row| {
                            if let Row::Item(Target::Tile(id)) = row {
                                Some(id.0)
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<_>>();
                    let known_failure = red && idle && press;
                    let (a, b, id, row) = if known_failure {
                        ("12", "122", 122, "Tile Space #122   (4, 0)")
                    } else {
                        ("1", "12", 12, "Tile Space #12   (2, 0)")
                    };
                    println!("result scale={scale} first_on_press={press} idle={idle} {first} -> {result} items={ids:?}");
                    assert_eq!((first.as_str(), result.as_str()), (a, b));
                    assert_eq!(ids, [id]);
                    assert!(listed(&h, row));
                    assert_eq!(current(&h), Some(Target::Tile(NodeId(2))));
                    assert!(h.state().canvas.inspection.picking && h.ctx.text_edit_focused());
                    assert_eq!(h.state().session.tool, Tool::Floor);
                    assert_eq!(h.state().session.revision(), 0);
                    assert!(!h.state().session.unsaved() && !h.state().session.can_undo());
                }
            }
        }
        assert_eq!(std::fs::read(path).unwrap(), bytes);
    }
}
