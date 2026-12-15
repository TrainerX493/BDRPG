// Supplemental UI-F1 checks injected only into the disposable synthetic harness.
#[test]
fn r1f_elevation_keyboard_boundaries() {
    use bdrpg::spatial::Cell;
    for scale in [1.0, 1.5] {
        for adapter in [false, true] {
            for split in [false, true] {
                for (seq, ticks, activate, fill) in [
                    ("Sp T", 31, false, false),
                    ("Enter T", 31, false, false),
                    ("U Enter T", 32, false, false),
                    ("U Enter T", 32, false, true),
                    ("A 6 Enter T", 60, false, false),
                    ("A - 0 . 6 Enter T", -6, false, true),
                    ("U T T", 32, false, false),
                    ("A 6 T T", 60, false, false),
                    ("A - 0 . 6 T T", -6, false, true),
                    ("U Enter ST", 32, false, false),
                    ("U Enter ST", 32, false, true),
                    ("A 6 Enter ST", 60, false, false),
                    ("A - 0 . 6 Enter ST", -6, false, true),
                    ("U ST ST", 32, false, false),
                    ("A 6 ST ST", 60, false, false),
                    ("Sp ST", 31, false, false),
                    ("U Sp ST", 32, false, false),
                    ("U Sp T", 32, false, false),
                    ("A 6 Sp T", 60, false, false),
                    ("A Sp T", 0, false, false),
                    ("A - Enter T", 0, false, false),
                    ("A - Enter ST", 0, false, false),
                    ("A - T T", 0, false, false),
                    ("A x Enter T", 0, false, false),
                    ("T Sp", 31, true, false),
                    ("T Enter", 31, true, false),
                    ("U T Enter", 32, true, false),
                    ("U T Sp", 32, true, false),
                    ("Sp T Enter", 31, true, false),
                    ("Sp T Sp", 31, true, false),
                    ("T U", 31, false, false),
                    ("U Enter 6 T", 32, false, false),
                    ("U Enter 6 ST", 32, false, false),
                    ("A 6 Enter U T", 60, false, false),
                    ("A 6 Esc", 0, false, false),
                    ("A - Esc", 0, false, false),
                ] {
                    let root = tempfile::tempdir().unwrap();
                    let mut h = elevation_harness(root.path(), scale);
                    let target = Elevation::from_tenths(ticks).unwrap();
                    if fill {
                        let s = &mut h.state_mut().session;
                        s.elevation = target;
                        for z in -1..=1 {
                            for x in -1..=1 {
                                if (x, z) != (0, 0) {
                                    s.begin_stroke((x as f32 + 0.5, z as f32 + 0.5));
                                    assert!(s.finish_stroke().unwrap());
                                }
                            }
                        }
                        s.elevation = Elevation::from_level(0);
                        s.tool = Tool::Fill;
                        h.run();
                    }
                    let send = |h: &mut Harness<'_, Editor>, packet: &str| {
                        if adapter {
                            h.input_mut().events.extend(crate::input::raw_keys(packet));
                        } else {
                            for t in packet.split_whitespace() {
                                if t == "Sp" {
                                    h.input_mut().events.push(egui::Event::Text(" ".into()));
                                }
                                drive(h, t);
                            }
                        }
                        h.run();
                    };
                    h.get_by_role(Role::SpinButton).click();
                    h.run();
                    send(&mut h, "3 . 1");
                    assert_eq!(shown(&h), "3.1");
                    assert!(h.get_by_role(Role::SpinButton).is_focused());
                    let start = h.state().session.revision();
                    let walls = h.state().session.map().dungeon().exterior_walls();
                    let case = format!("{scale} adapter={adapter} split={split} fill={fill} [{seq}]");
                    if split {
                        for t in seq.split_whitespace() {
                            send(&mut h, t);
                        }
                    } else {
                        send(&mut h, seq);
                    }
                    let dest = h.get_by_label("Exterior walls").is_focused();
                    assert!(!h.get_by_role(Role::SpinButton).is_focused(), "{case}");
                    if activate {
                        assert!(dest, "{case}");
                    }
                    let pos = tile_center(&h, 0, 0);
                    let s = &mut h.state_mut().session;
                    let editing = s.revision();
                    assert_eq!(s.elevation, target, "{case}");
                    assert_eq!(s.tool, if fill { Tool::Fill } else { Tool::Floor }, "{case}");
                    assert_eq!(s.map().dungeon().exterior_walls(), walls ^ activate, "{case}");
                    assert_eq!(editing, start + u64::from(activate), "{case}");
                    assert_eq!(s.map().dungeon().floors().len(), if fill { 8 } else { 0 }, "{case}");
                    if activate {
                        assert!(s.undo());
                        assert_eq!(s.revision(), start);
                        assert_eq!(s.map().dungeon().exterior_walls(), walls);
                        assert!(s.redo());
                        assert_eq!(s.revision(), editing);
                        assert_eq!(s.map().dungeon().exterior_walls(), !walls);
                    }
                    if ticks == 0 {
                        assert!(!s.can_undo() && !s.unsaved(), "{case}");
                        println!("F1 {case} dest={dest} unchanged; no later press");
                        continue;
                    }
                    elevation_button(&mut h, pos, true);
                    h.step();
                    elevation_button(&mut h, pos, false);
                    h.run();
                    let s = &mut h.state_mut().session;
                    let cell = Cell { x: 0, z: 0, level: target };
                    let id = s.map().dungeon().at(cell).expect(&case);
                    assert_eq!(id.0, if fill { 9 } else { 1 }, "{case}");
                    assert_eq!(s.revision(), editing + 1);
                    assert!(s.undo());
                    assert_eq!(s.revision(), editing);
                    assert!(s.map().dungeon().at(cell).is_none());
                    assert_eq!(s.map().dungeon().exterior_walls(), walls ^ activate);
                    assert!(s.redo());
                    assert_eq!(s.revision(), editing + 1);
                    assert_eq!(s.map().dungeon().at(cell), Some(id));
                    assert_eq!(s.map().dungeon().exterior_walls(), walls ^ activate);
                    println!("F1 {case} dest={dest} walls_changed={activate} height={ticks} id={} rev={start}>{editing}>{}>{editing}>{}", id.0, editing+1, editing+1);
                }
            }
        }
    }
}

#[test]
fn r1f_invalid_submit_and_first_press() {
    for scale in [1.0, 1.5] {
        for seq in ["A - Enter T", "A - Enter ST", "A x T T", "A x ST ST", "A - Esc"] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            begin_elevation_input(&mut h, "3.1");
            h.run();
            let pos = tile_center(&h, 0, 0);
            h.input_mut().events.extend(crate::input::raw_keys(seq));
            elevation_button(&mut h, pos, true);
            elevation_button(&mut h, pos, false);
            h.run();
            let s = &h.state().session;
            assert_eq!(s.elevation.tenths(), 0, "{seq}");
            assert_eq!(s.revision(), 0, "{seq}");
            assert!(s.map().dungeon().floors().is_empty(), "{seq}");
            assert!(!s.can_undo() && !s.unsaved(), "{seq}");
            println!("INVALID {scale} [{seq}] key packet then map press/release in same synthetic update; no edit");
        }
    }
}

#[test]
fn r1f_outgoing_text_stops_at_submit() {
    for scale in [1.0, 1.5] {
        for tab in ["T", "ST", "T T", "ST ST"] {
            let mut h = Harness::builder().with_pixels_per_point(scale).build_ui_state(
                |ui, (left, height, hint, right, after)| {
                    ui.text_edit_singleline(left);
                    super::elevation::field(ui, height, hint, false);
                    *after = ui.input(|input| input.events.clone());
                    let next = ui.next_auto_id();
                    ui.memory_mut(|mem| mem.interested_in_focus(next, ui.layer_id()));
                    ui.add(egui::TextEdit::singleline(right).id(next));
                },
                ("left".to_owned(), Elevation::from_level(0), None, "right".to_owned(), Vec::new()),
            );
            h.get_by_role(Role::SpinButton).click();
            h.run();
            h.input_mut().events.extend(crate::input::raw_keys("3 . 1"));
            h.run();
            let seq = format!("A 6 Enter 1 {tab} 3");
            h.input_mut().events.extend(crate::input::raw_keys(&seq));
            h.step();
            assert_eq!(h.state().1.tenths(), 60);
            let remaining: Vec<_> = h.state().4.iter().filter_map(|e| match e {
                egui::Event::Text(text) => Some(text.as_str()),
                _ => None,
            }).collect();
            assert_eq!(remaining, ["3"]);
            let reverse = tab.starts_with("ST");
            assert_eq!(h.state().3, if reverse { "right" } else { "right3" });
            h.run();
            if reverse {
                h.input_mut().events.extend(crate::input::raw_keys("3"));
                h.step();
                assert_eq!(h.state().0, "left3");
            }
            println!("SUFFIX {scale} [{seq}] height=60 suffix=3 destination={}", if reverse { "left (next update)" } else { "right" });
        }
    }
}
