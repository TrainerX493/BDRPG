// Insert in workspace::tests before open_row_menu in a disposable source copy.
// cargo test --manifest-path desktop/Cargo.toml --locked --offline -- i49_r1_ --test-threads=1 --nocapture
fn r1_name(h: &mut Harness<'static, Editor>, map: u64, name: &str) {
    open_row_menu(h, map);
    h.get_by_role_and_label(Role::Button, "Rename").click();
    h.run();
    let f = h.get_by_role(Role::TextInput);
    assert!(f.is_focused());
    f.type_text(name);
    h.run();
}

#[test]
fn i49_r1_button_identity_and_clock() {
    for scale in [1., 1.5] {
        for fast in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut h = tab_workspace(root.path(), scale);
            let row_id = h.get_by_label("2  Court").accesskit_node().id();
            r1_name(&mut h, 1, "Å 水");
            let name_id = h.get_by_role(Role::TextInput).accesskit_node().id();
            let row = h.get_by_label("2  Court");
            assert_ne!(row_id, name_id);
            let on_row = row.rect().center();
            println!(
                "scale={scale} before={row_id:?} field={name_id:?} during={:?}",
                row.accesskit_node().id()
            );
            assert_eq!(row.accesskit_node().id(), row_id);
            queue_map_list_click(&mut h, on_row);
            h.step();
            let first = h.ctx.input(|i| i.time);
            assert_eq!(
                (h.state().session.map_id(), h.state().selected),
                (MapId(1), MapId(2))
            );
            assert_eq!(h.state().session.project().maps()[&MapId(1)].name, "Å 水");
            h.step();
            let after = h.get_by_label("2  Court");
            assert_eq!(after.accesskit_node().id(), row_id);
            assert!(after.rect().contains(on_row));
            assert_ne!(h.get_by_label("1  Å 水").accesskit_node().id(), name_id);
            let limit = h.ctx.options(|o| o.input_options.max_double_click_delay);
            h.input_mut().time = Some(first + limit + if fast { -0.010 } else { 0.010 });
            queue_map_list_click(&mut h, on_row);
            h.step();
            let elapsed = h.ctx.input(|i| i.time) - first;
            println!("elapsed={elapsed} limit={limit}");
            assert_eq!(elapsed < limit, fast);
            assert_eq!(h.state().session.map_id(), MapId(if fast { 2 } else { 1 }));
        }
    }
}

#[test]
fn i49_r1_rebound_and_cancel() {
    for scale in [1., 1.5] {
        for mode in ["commit", "cancel", "away", "blank", "gone"] {
            let root = tempfile::tempdir().unwrap();
            let mut h = tab_workspace(root.path(), scale);
            let keys = root.path().join("bindings");
            std::fs::write(&keys, "Wall=J\n").unwrap();
            h.state_mut().keymap =
                crate::Keymap::from_path(Ok(keys), h.state().session.directory());
            assert_eq!(h.state().keymap.hint(Action::Brush(Tool::Wall)), "J");
            r1_name(&mut h, 1, if mode == "blank" { "   " } else { "Pond" });
            let row = h.get_by_label("2  Court").rect().center();
            let away = h.get_by_label("Map List").rect().center();
            let point = if mode == "away" { away } else { row };
            h.hover_at(point);
            h.step();
            queue_map_list_button(&mut h, point, true);
            h.step();
            if mode == "cancel" {
                h.input_mut().events.push(egui::Event::Key {
                    key: Key::Escape,
                    physical_key: Some(Key::Escape),
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            if mode == "gone" {
                h.input_mut().events.push(egui::Event::PointerGone);
                h.input_mut().events.push(egui::Event::PointerMoved(point));
            }
            queue_map_list_button(&mut h, point, false);
            if mode != "blank" {
                h.input_mut().events.push(egui::Event::Text("j".into()));
                for pressed in [true, false] {
                    h.input_mut().events.push(egui::Event::Key {
                        key: Key::J,
                        physical_key: Some(Key::J),
                        pressed,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
            }
            h.step();
            let e = h.state();
            assert_eq!(e.session.tool, Tool::Floor);
            assert_eq!(e.session.map_id(), MapId(1));
            assert_eq!(
                e.selected,
                MapId(if mode == "commit" { 2 } else { 1 }),
                "{mode}"
            );
            assert_eq!(
                e.session.project().maps()[&MapId(1)].name,
                if matches!(mode, "cancel" | "blank") {
                    "Map 1"
                } else {
                    "Pondj"
                },
                "{mode}"
            );
            queue_map_list_click(&mut h, row);
            h.run();
            assert_eq!(
                h.state().session.map_id(),
                MapId(if mode == "commit" { 2 } else { 1 }),
                "{mode}"
            );
            assert_eq!(h.state().selected, MapId(2));
            h.key_press(Key::J);
            h.run();
            assert_eq!(h.state().session.tool, Tool::Wall, "{mode}");
        }
    }
}

#[test]
fn i49_r1_tab_project_and_replaced_row() {
    for scale in [1., 1.5] {
        for switch in ["tab", "project", "delete", "unmatched"] {
            let root = tempfile::tempdir().unwrap();
            let mut h = tab_workspace(root.path(), scale);
            h.state_mut().open_from_list(MapId(3));
            h.run();
            h.state_mut().open_from_list(MapId(1));
            h.run();
            r1_name(&mut h, 1, "Rise");
            let row = h.get_by_label("2  Court").rect().center();
            queue_map_list_click(&mut h, row);
            h.step();
            assert_eq!(
                (h.state().session.map_id(), h.state().selected),
                (MapId(1), MapId(2))
            );
            match switch {
                "tab" => {
                    h.get_by_label("3 · Walk").click();
                    h.step();
                    assert_eq!(h.state().session.map_id(), MapId(3));
                }
                "project" => {
                    let mut fresh = Session::create(&root.path().join("second")).unwrap();
                    fresh.add_map("Court").unwrap();
                    fresh.save().unwrap();
                    h.state_mut().replace_session(fresh);
                }
                "delete" => assert!(h.state_mut().session.delete_map(MapId(2))),
                _ => {
                    queue_map_list_button(&mut h, row, false);
                    h.step();
                }
            }
            h.run_steps(2);
            let want = if switch == "delete" { 3 } else { 2 };
            let pos = h
                .get_by_label(if want == 3 { "3  Walk" } else { "2  Court" })
                .rect()
                .center();
            assert!(row.distance(pos) < 5.);
            queue_map_list_click(&mut h, pos);
            h.step();
            assert_eq!(
                h.state().session.map_id(),
                MapId(if switch == "tab" { 3 } else { 1 }),
                "{switch}"
            );
            assert_eq!(h.state().selected, MapId(want));
            queue_map_list_click(&mut h, pos);
            h.run();
            assert_eq!(h.state().session.map_id(), MapId(want));
        }
    }
}

#[test]
#[cfg(target_os = "linux")]
fn i49_r1_save_after_pair() {
    use bdrpg::{
        dungeon::{Dungeon, Edit, NodeId},
        project::Project,
        spatial::Cell,
    };
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = tab_workspace(root.path(), scale);
        let folder = root.path().join("pair");
        let file = folder.join("project.json");
        let mut proj = Project::default();
        let levels = [
            Elevation::from_level(-4),
            Elevation::from_tenths(7).unwrap(),
        ];
        let records = levels.map(|level| {
            Dungeon::default()
                .edited(&[
                    Edit::Paint(NodeId(9), Cell { x: 0, z: 0, level }),
                    Edit::SetStart(Some(NodeId(9))),
                ])
                .unwrap()
        });
        let original = records.each_ref().map(Dungeon::records);
        for (name, map) in ["Arch", "Steps"].into_iter().zip(records) {
            proj.add_map(name.into(), map).unwrap();
        }
        proj.create_new(&folder).unwrap();
        let bytes = std::fs::read(&file).unwrap();
        h.state_mut()
            .replace_session(Session::open(&folder, None).unwrap());
        h.run();
        r1_name(&mut h, 2, "Stairs");
        let plus = h.get_by_label("Map List").rect().center();
        queue_map_list_click(&mut h, plus);
        h.run();
        assert_eq!(h.state().session.project().maps()[&MapId(2)].name, "Stairs");
        r1_name(&mut h, 1, "Gate");
        let target = h.get_by_label("2  Stairs").rect().center();
        queue_map_list_click(&mut h, target);
        queue_map_list_click(&mut h, target);
        h.run();
        let e = h.state();
        assert_eq!(e.session.map_id(), MapId(2));
        assert_eq!(e.session.elevation, levels[1]);
        assert_eq!(e.session.revision(), 0);
        assert!(e.session.unsaved());
        assert_eq!(std::fs::read(&file).unwrap(), bytes);
        h.key_press_modifiers(egui::Modifiers::CTRL | egui::Modifiers::COMMAND, Key::S);
        h.run();
        assert!(matches!(h.state().dialog, Some(Dialog::CreateCopy(_))));
        assert!(h.state().session.unsaved());
        assert_eq!(std::fs::read(&file).unwrap(), bytes);
        let bound = root.path().join("bound");
        h.state_mut().session.create_copy(&bound).unwrap();
        h.state_mut().dialog = None;
        h.run();
        assert!(h.state().session.has_bound_copy());
        r1_name(&mut h, 1, "Port");
        let row = h.get_by_label("2  Stairs").rect().center();
        queue_map_list_click(&mut h, row);
        h.run();
        assert!(h.state().session.unsaved());
        h.key_press_modifiers(egui::Modifiers::CTRL | egui::Modifiers::COMMAND, Key::S);
        h.run();
        assert_eq!(std::fs::read(&file).unwrap(), bytes);
        assert!(!h.state().session.unsaved());
        for (i, name) in ["Port", "Stairs"].into_iter().enumerate() {
            let id = MapId(i as u64 + 1);
            let reloaded = Session::open(&bound, Some(id)).unwrap();
            assert_eq!(reloaded.elevation, levels[i]);
            let map = &reloaded.project().maps()[&id];
            assert_eq!(map.name, name);
            assert_eq!(map.dungeon().records(), original[i]);
            assert!(!reloaded.can_undo());
        }
    }
}
