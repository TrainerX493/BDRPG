use super::*;
use bdrpg::{
    dungeon::NodeId,
    spatial::{Cell, Side},
};

fn physical_key(h: &mut Harness<'_, Editor>, key: Key, pressed: bool) {
    h.input_mut().events.push(egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
}

#[test]
fn native_map_press_uses_the_owned_tab_prefix_or_refuses_the_edit() {
    for scale in [1., 1.5] {
        for (initial, suffix, up, replace, want) in [
            ("0.1", "", true, false, Some(20)),
            ("0.31", "", true, false, Some(40)),
            ("-0.1", "5", true, false, Some(-10)),
            ("0.31", "9", false, false, None),
            ("0.31", "99", false, true, None),
        ] {
            for (pointer_first, bundled_release) in [(true, false), (true, true), (false, false)] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), scale);
                begin_elevation_input(&mut h, initial);
                h.run();
                let at = tile_center(&h, 0, 0);
                h.hover_at(at);
                h.run();
                let put_pointer = |h: &mut Harness<'_, Editor>| {
                    elevation_button(h, at, true);
                    if bundled_release {
                        elevation_button(h, at, false);
                    }
                };
                if pointer_first {
                    put_pointer(&mut h);
                }
                if replace {
                    elevation_select_all(&mut h);
                }
                let mut keys = Vec::new();
                for ch in suffix.chars() {
                    let key = if ch == '5' { Key::Num5 } else { Key::Num9 };
                    h.input_mut().events.push(egui::Event::Text(ch.to_string()));
                    physical_key(&mut h, key, true);
                    if keys.contains(&key) {
                        physical_key(&mut h, key, false);
                    } else {
                        keys.push(key);
                    }
                }
                if up {
                    physical_key(&mut h, Key::ArrowUp, true);
                    keys.push(Key::ArrowUp);
                }
                physical_key(&mut h, Key::Tab, true);
                keys.push(Key::Tab);
                if !pointer_first {
                    put_pointer(&mut h);
                }
                h.run();
                if !bundled_release {
                    elevation_button(&mut h, at, false);
                }
                for key in keys {
                    physical_key(&mut h, key, false);
                }
                h.run_steps(3);
                let case = format!("{scale}× {initial}+{suffix} up={up} pointer_first={pointer_first} bundled_release={bundled_release}");
                let state = h.state();
                let placed = state.session.map().dungeon().floors().get(&NodeId(1));
                assert_eq!(placed.map(|cell| cell.level.tenths()), want, "{case}");
                assert_eq!(
                    state.session.revision(),
                    u64::from(want.is_some()),
                    "{case}"
                );
                if let Some(placed) = placed {
                    assert_eq!((placed.x, placed.z), (0, 0), "{case}");
                    assert_eq!(state.session.elevation, placed.level);
                } else {
                    assert!(
                        state
                            .message
                            .as_deref()
                            .is_some_and(|hint| hint.contains("Enter an elevation")),
                        "{case}"
                    );
                    assert!(
                        !state.session.unsaved() && !state.session.can_undo(),
                        "{case}"
                    );
                }
                assert!(!h.get_by_role(Role::SpinButton).is_focused(), "{case}");
            }
        }
    }
}

#[test]
fn native_fill_uses_the_tab_prefix_on_press_and_commits_only_once() {
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut h = elevation_harness(root.path(), scale);
        let target = Elevation::from_tenths(40).unwrap();
        let s = &mut h.state_mut().session;
        s.elevation = target;
        for point in [(-0.5, 0.5), (1.5, 0.5), (0.5, -0.5), (0.5, 1.5)] {
            s.begin_stroke(point);
            assert!(s.finish_stroke().unwrap());
        }
        s.elevation = Elevation::from_level(0);
        s.tool = Tool::Fill;
        h.run();
        begin_elevation_input(&mut h, "0.31");
        h.run();
        let at = tile_center(&h, 0, 0);
        h.hover_at(at);
        h.run();
        elevation_button(&mut h, at, true);
        physical_key(&mut h, Key::ArrowUp, true);
        physical_key(&mut h, Key::Tab, true);
        h.run();
        let cell = Cell {
            x: 0,
            z: 0,
            level: target,
        };
        assert_eq!(h.state().session.map().dungeon().at(cell), Some(NodeId(5)));
        assert_eq!(h.state().session.revision(), 5);
        elevation_button(&mut h, at, false);
        physical_key(&mut h, Key::ArrowUp, false);
        physical_key(&mut h, Key::Tab, false);
        h.run_steps(3);
        assert_eq!(h.state().session.revision(), 5);
        let s = &mut h.state_mut().session;
        assert!(s.undo());
        assert!(!s.map().dungeon().floors().contains_key(&NodeId(5)));
    }
}

#[test]
fn first_elevation_click_keeps_the_sign_through_key_release_and_paint() {
    for scale in [1., 1.5] {
        for (split_press, split_typing) in [(false, false), (true, false), (true, true)] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            h.state_mut().session.elevation = Elevation::from_level(4);
            h.run();
            let field = h.get_by_role(Role::SpinButton).rect().center();
            h.hover_at(field);
            h.run();
            elevation_button(&mut h, field, true);
            if split_press {
                h.run();
            }
            elevation_button(&mut h, field, false);
            if split_typing {
                h.run();
            }
            h.input_mut().events.push(egui::Event::Text("-".into()));
            physical_key(&mut h, Key::Minus, true);
            h.run();
            physical_key(&mut h, Key::Minus, false);
            h.run_steps(3);
            for (text, key) in [("0", Key::Num0), (".", Key::Period), ("1", Key::Num1)] {
                h.input_mut().events.push(egui::Event::Text(text.into()));
                physical_key(&mut h, key, true);
                h.run();
                physical_key(&mut h, key, false);
                h.run();
            }
            let case = format!("{scale}× split_press={split_press} split_typing={split_typing}");
            let spinner = h.get_by_role(Role::SpinButton);
            assert!(spinner.is_focused(), "{case}");
            assert_eq!(
                spinner.accesskit_node().value().unwrap().replace('−', "-"),
                "-0.1",
                "{case}"
            );
            assert_eq!(
                h.state().session.elevation,
                Elevation::from_level(4),
                "{case}"
            );
            assert_eq!(h.state().session.revision(), 0, "{case}");
            let at = tile_center(&h, 0, 0);
            elevation_button(&mut h, at, true);
            elevation_button(&mut h, at, false);
            h.run_steps(3);
            let s = &h.state().session;
            assert_eq!(
                s.map().dungeon().at(Cell::new(0, 0, -1)),
                Some(NodeId(1)),
                "{case}"
            );
            assert_eq!(s.revision(), 1, "{case}");
        }
    }
}

#[test]
fn the_spinner_owns_a_rebound_digit_from_its_press() {
    for scale in [1., 1.5] {
        for typing_before_release in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let config = root.path().join("config/bdrpg");
            std::fs::create_dir_all(&config).unwrap();
            std::fs::write(config.join("shortcuts.conf"), "Fill=1\n").unwrap();
            let mut h = elevation_harness(root.path(), scale);
            h.state_mut().keymap.plain_brush_letters();
            let digit = |h: &mut Harness<'_, Editor>| {
                h.input_mut().events.push(egui::Event::Text("1".into()));
                physical_key(h, Key::Num1, true);
            };
            digit(&mut h);
            h.run();
            physical_key(&mut h, Key::Num1, false);
            h.run();
            assert_eq!(h.state().session.tool, Tool::Fill);
            physical_key(&mut h, Key::F, true);
            h.run();
            physical_key(&mut h, Key::F, false);
            h.run();
            assert_eq!(h.state().session.tool, Tool::Floor);

            let field = h.get_by_role(Role::SpinButton).rect().center();
            h.hover_at(field);
            h.run();
            elevation_button(&mut h, field, true);
            h.run();
            if typing_before_release {
                digit(&mut h);
            }
            elevation_button(&mut h, field, false);
            if !typing_before_release {
                digit(&mut h);
            }
            h.run();
            physical_key(&mut h, Key::Num1, false);
            h.run_steps(3);
            let case = format!("{scale}×, typed before release {typing_before_release}");
            assert_eq!(h.state().session.tool, Tool::Floor, "{case}");
            let at = tile_center(&h, 0, 0);
            elevation_button(&mut h, at, true);
            elevation_button(&mut h, at, false);
            h.run();
            assert_eq!(
                h.state().session.map().dungeon().at(Cell::new(0, 0, 10)),
                Some(NodeId(1)),
                "{case}"
            );
            digit(&mut h);
            h.run();
            physical_key(&mut h, Key::Num1, false);
            h.run();
            assert_eq!(h.state().session.tool, Tool::Fill, "{case}");
        }
    }
}

#[test]
fn a_spinner_drag_without_a_click_leaves_external_shortcuts_alone() {
    let root = tempfile::tempdir().unwrap();
    let mut h = elevation_harness(root.path(), 1.5);
    h.state_mut().keymap.plain_brush_letters();
    let field = h.get_by_role(Role::SpinButton).rect().center();
    h.hover_at(field);
    h.run();
    elevation_button(&mut h, field, true);
    h.run();
    let end = field + vec2(17., 0.);
    h.input_mut().events.push(egui::Event::PointerMoved(end));
    h.run();
    elevation_button(&mut h, end, false);
    h.input_mut().events.push(egui::Event::Text("b".into()));
    physical_key(&mut h, Key::B, true);
    h.run();
    physical_key(&mut h, Key::B, false);
    h.run();
    assert!(!h.get_by_role(Role::SpinButton).is_focused());
    assert_eq!(h.state().session.tool, Tool::Fill);
    assert_eq!(h.state().session.revision(), 0);
}

#[test]
fn a_resized_toolbar_uses_the_spinner_that_was_visible_when_clicked() {
    for scale in [1., 1.5] {
        for click_old in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            h.state_mut().keymap.plain_brush_letters();
            let compact = vec2(1024., 768.) / scale;
            h.state_mut().left_open = false;
            h.set_size(compact);
            h.run();
            let next = h.get_by_role(Role::SpinButton).rect().center();
            h.state_mut().left_open = true;
            h.set_size(vec2(1366., 768.) / scale);
            h.run();
            let shown = h.get_by_role(Role::SpinButton).rect();
            assert!(!shown.contains(next));

            // The native hit snapshot precedes the resized layout for this pass.
            let at = if click_old { shown.center() } else { next };
            h.hover_at(at);
            h.run();
            h.state_mut().left_open = false;
            h.set_size(compact);
            elevation_button(&mut h, at, true);
            elevation_button(&mut h, at, false);
            h.input_mut().events.push(egui::Event::Text("b".into()));
            physical_key(&mut h, Key::B, true);
            h.run();
            physical_key(&mut h, Key::B, false);
            h.run();
            let case = format!("{scale}× click_old={click_old}");
            let spin = h.get_by_role(Role::SpinButton);
            assert!(spin.rect().contains(next), "{case}");
            assert_eq!(spin.is_focused(), click_old, "{case}");
            assert_eq!(
                h.state().session.tool,
                if click_old { Tool::Floor } else { Tool::Fill },
                "{case}"
            );
            assert_eq!(h.state().session.revision(), 0, "{case}");
        }
    }
}

#[test]
fn first_elevation_text_undoes_locally_and_an_interruption_discards_the_draft() {
    let root = tempfile::tempdir().unwrap();
    let mut h = elevation_harness(root.path(), 1.);
    let s = &mut h.state_mut().session;
    s.elevation = Elevation::from_level(4);
    s.begin_stroke((1.5, 0.5));
    assert!(s.finish_stroke().unwrap());
    h.run();
    let field = h.get_by_role(Role::SpinButton).rect().center();
    h.hover_at(field);
    h.run();
    elevation_button(&mut h, field, true);
    elevation_button(&mut h, field, false);
    h.input_mut().events.push(egui::Event::Text("0.15".into()));
    h.run();
    let value = |h: &Harness<'_, Editor>| h.get_by_role(Role::SpinButton).accesskit_node().value();
    assert_eq!(value(&h).as_deref(), Some("0.15"));
    elevation_modified_key(&mut h, Key::Z, egui::Modifiers::COMMAND);
    h.run();
    assert_eq!(value(&h).as_deref(), Some("0.4"));
    assert_eq!(h.state().session.revision(), 1);
    assert!(h.state().session.can_undo());

    elevation_select_all(&mut h);
    h.input_mut().events.push(egui::Event::Text("0.31".into()));
    h.run();
    assert_eq!(value(&h).as_deref(), Some("0.31"));
    let at = tile_center(&h, 0, 0);
    h.input_mut().events.push(egui::Event::WindowFocused(false));
    elevation_button(&mut h, at, true);
    elevation_button(&mut h, at, false);
    h.run_steps(3);
    assert_eq!(value(&h).as_deref(), Some("0.4"));
    assert_eq!(h.state().session.elevation.tenths(), 40);
    assert_eq!(h.state().session.revision(), 1);
}

fn assert_first_elevation_stroke(h: &mut Harness<'_, Editor>, ticks: i32, case: &str) {
    let s = &h.state().session;
    let before = s.revision();
    let original = s.map().dungeon().floors().clone();
    let at = tile_center(h, 0, 0);
    elevation_button(h, at, true);
    h.step();
    elevation_button(h, at, false);
    h.run_steps(3);
    let s = &mut h.state_mut().session;
    let cell = Cell {
        x: 0,
        z: 0,
        level: Elevation::from_tenths(ticks).unwrap(),
    };
    assert!(s.map().dungeon().at(cell).is_some(), "{case}: {cell:?}");
    assert_eq!(s.revision(), before + 1, "{case}");
    assert!(s.undo(), "{case}");
    assert_eq!(s.revision(), before, "{case}");
    assert_eq!(*s.map().dungeon().floors(), original, "{case}");
}

#[test]
fn spinner_release_transfers_from_exterior_or_find_before_editing_the_sign() {
    for scale in [1., 1.5] {
        for from_find in [false, true] {
            for split_typing in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(root.path(), scale);
                let s = &mut h.state_mut().session;
                s.elevation = Elevation::from_level(4);
                if from_find {
                    s.begin_stroke((1.5, 0.5));
                    assert!(s.finish_stroke().unwrap());
                }
                h.run();
                if from_find {
                    h.get_by_label("Outliner").click();
                    h.run();
                    h.get_by_role(Role::TextInput).click();
                    h.run();
                    h.input_mut().events.push(egui::Event::Text("1".into()));
                    physical_key(&mut h, Key::Num1, true);
                    h.step();
                    physical_key(&mut h, Key::Num1, false);
                } else {
                    h.get_by_role(Role::SpinButton).click();
                    h.run();
                    physical_key(&mut h, Key::Tab, true);
                    h.run();
                    physical_key(&mut h, Key::Tab, false);
                }
                h.run();
                let expected_prior = if from_find {
                    h.get_by_role(Role::TextInput)
                } else {
                    h.get_by_label("Auto Wall")
                };
                assert!(expected_prior.is_focused());
                let owner = h.ctx.memory(|mem| mem.focused());
                let at = h.get_by_role(Role::SpinButton).rect().center();
                h.hover_at(at);
                h.run();
                elevation_button(&mut h, at, true);
                h.run_steps(3);
                assert_eq!(h.ctx.memory(|mem| mem.focused()), owner);
                elevation_button(&mut h, at, false);
                if split_typing {
                    h.step();
                }
                h.input_mut().events.push(egui::Event::Text("-".into()));
                physical_key(&mut h, Key::Minus, true);
                h.step();
                physical_key(&mut h, Key::Minus, false);
                h.run_steps(3);
                for (text, key) in [("0", Key::Num0), (".", Key::Period), ("1", Key::Num1)] {
                    h.input_mut().events.push(egui::Event::Text(text.into()));
                    physical_key(&mut h, key, true);
                    h.step();
                    physical_key(&mut h, key, false);
                    h.step();
                }
                let case = format!("{scale}× from_find={from_find} split_typing={split_typing}");
                if from_find {
                    assert_eq!(
                        h.get_by_role(Role::TextInput)
                            .accesskit_node()
                            .value()
                            .as_deref(),
                        Some("1"),
                        "{case}"
                    );
                }
                let spinner = h.get_by_role(Role::SpinButton);
                assert!(spinner.is_focused(), "{case}");
                assert_eq!(
                    spinner.accesskit_node().value().unwrap().replace('−', "-"),
                    "-0.1",
                    "{case}"
                );
                assert_eq!(h.state().session.elevation.tenths(), 40, "{case}");
                if from_find {
                    brush(&h, "Floor").click();
                    h.run();
                }
                assert_first_elevation_stroke(&mut h, -10, &case);
            }
        }
    }
}

#[test]
fn spinner_release_submits_text_before_native_enter_or_tab_navigation() {
    for scale in [1., 1.5] {
        for (key, mods) in [
            (Key::Enter, egui::Modifiers::NONE),
            (Key::Tab, egui::Modifiers::NONE),
            (Key::Tab, egui::Modifiers::SHIFT),
        ] {
            let mut expected_focus = None;
            for split_typing in [true, false] {
                let root = tempfile::tempdir().unwrap();
                let config = root.path().join("config/bdrpg");
                std::fs::create_dir_all(&config).unwrap();
                std::fs::write(config.join("shortcuts.conf"), "Fill=1\n").unwrap();
                let mut h = elevation_harness(root.path(), scale);
                h.state_mut().session.elevation = Elevation::from_level(4);
                h.run();
                assert!(!h.ctx.egui_wants_keyboard_input());
                let at = h.get_by_role(Role::SpinButton).rect().center();
                h.hover_at(at);
                h.run();
                elevation_button(&mut h, at, true);
                h.run_steps(3);
                elevation_button(&mut h, at, false);
                if split_typing {
                    h.step();
                }
                h.input_mut().events.push(egui::Event::Text("1".into()));
                physical_key(&mut h, Key::Num1, true);
                let boundary = |pressed| egui::Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed,
                    repeat: false,
                    modifiers: mods,
                };
                h.input_mut().events.push(boundary(true));
                h.step();
                physical_key(&mut h, Key::Num1, false);
                h.input_mut().events.push(boundary(false));
                h.run_steps(3);
                let case = format!("{scale}× {key:?} {mods:?} split_typing={split_typing}");
                assert_eq!(h.state().session.tool, Tool::Floor, "{case}");
                assert_eq!(h.state().session.elevation.tenths(), 100, "{case}");
                assert_eq!(h.state().session.revision(), 0, "{case}");
                assert!(!h.get_by_role(Role::SpinButton).is_focused(), "{case}");
                if key == Key::Enter {
                    assert!(!h.ctx.egui_wants_keyboard_input(), "{case}");
                } else if mods.is_none() {
                    assert!(h.get_by_label("Auto Wall").is_focused(), "{case}");
                }
                let focus = h.ctx.memory(|mem| mem.focused());
                if split_typing {
                    expected_focus = Some(focus);
                } else {
                    assert_eq!(Some(focus), expected_focus, "{case}");
                }
                assert_first_elevation_stroke(&mut h, 100, &case);
            }
        }
    }
}

#[test]
fn spinner_release_keeps_activation_on_the_correct_side_of_tab() {
    for scale in [1., 1.5] {
        for enter_after_tab in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(root.path(), scale);
            let walls = h.state().session.map().dungeon().exterior_walls();
            let at = h.get_by_role(Role::SpinButton).rect().center();
            h.hover_at(at);
            h.run();
            elevation_button(&mut h, at, true);
            elevation_button(&mut h, at, false);
            h.input_mut().events.push(egui::Event::Text("1".into()));
            physical_key(&mut h, Key::Num1, true);
            let keys = if enter_after_tab {
                [Key::Tab, Key::Enter]
            } else {
                [Key::Enter, Key::Tab]
            };
            for key in keys {
                physical_key(&mut h, key, true);
            }
            h.step();
            for key in [Key::Num1, Key::Tab, Key::Enter] {
                physical_key(&mut h, key, false);
            }
            h.run_steps(3);
            let case = format!("{scale}× enter_after_tab={enter_after_tab}");
            assert_eq!(h.state().session.elevation.tenths(), 100, "{case}");
            assert!(h.get_by_label("Auto Wall").is_focused(), "{case}");
            let s = &h.state().session;
            assert_eq!(
                s.map().dungeon().exterior_walls(),
                walls ^ enter_after_tab,
                "{case}"
            );
            assert_eq!(s.revision(), u64::from(enter_after_tab), "{case}");
        }
    }
}

fn tab_button(h: &mut Harness<'_, Editor>, reverse: bool, pressed: bool) {
    h.input_mut().events.push(egui::Event::Key {
        key: Key::Tab,
        physical_key: Some(Key::Tab),
        pressed,
        repeat: false,
        modifiers: if reverse {
            egui::Modifiers::SHIFT
        } else {
            egui::Modifiers::NONE
        },
    });
}

#[test]
fn opening_tab_and_next_update_tab_take_both_native_focus_steps() {
    for scale in [1., 1.5] {
        for budget in [2, 1] {
            for (first_reverse, second_reverse) in
                [(false, false), (false, true), (true, false), (true, true)]
            {
                for digit in [true, false] {
                    let mut delayed_focus = None;
                    for delayed in [true, false] {
                        let root = tempfile::tempdir().unwrap();
                        let mut h = elevation_harness(root.path(), scale);
                        let policy = if budget == 1 {
                            egui::SurrenderFocusOn::Presses
                        } else {
                            egui::SurrenderFocusOn::Clicks
                        };
                        h.ctx.options_mut(|opts| {
                            opts.max_passes = budget.try_into().unwrap();
                            opts.input_options.surrender_focus_on = policy;
                        });
                        h.state_mut().session.elevation = Elevation::from_level(4);
                        h.run();
                        let walls = h.state().session.map().dungeon().exterior_walls();
                        let field = h.get_by_role(Role::SpinButton).rect().center();
                        h.hover_at(field);
                        h.run();
                        elevation_button(&mut h, field, true);
                        h.run_steps(3);
                        elevation_button(&mut h, field, false);
                        if delayed {
                            h.step();
                        }
                        if digit {
                            h.input_mut().events.push(egui::Event::Text("1".into()));
                            physical_key(&mut h, Key::Num1, true);
                            physical_key(&mut h, Key::Num1, false);
                        }
                        tab_button(&mut h, first_reverse, true);
                        h.step();
                        assert_eq!(
                            h.ctx.options(|opts| opts.input_options.surrender_focus_on),
                            policy
                        );
                        // A different physical press, not a repeated event or a repaint.
                        tab_button(&mut h, first_reverse, false);
                        tab_button(&mut h, second_reverse, true);
                        tab_button(&mut h, second_reverse, false);
                        h.step();
                        if first_reverse || second_reverse {
                            h.run_steps(3);
                        }
                        let case = format!("{scale}× pass budget {budget}, reverse=({first_reverse},{second_reverse}), digit={digit}, delayed={delayed}");
                        let actual_focus = h.ctx.memory(|m| m.focused());
                        if delayed {
                            delayed_focus = Some(actual_focus);
                        } else {
                            assert_eq!(Some(actual_focus), delayed_focus, "{case}");
                        }
                        assert_eq!(
                            h.state().session.elevation.tenths(),
                            if digit { 100 } else { 40 },
                            "{case}"
                        );
                        assert_eq!(h.state().session.revision(), 0, "{case}");
                        if !first_reverse && !second_reverse {
                            assert!(h.get_by_label("Steps").is_focused(), "{case}");
                            let key = if digit { Key::Enter } else { Key::Space };
                            if key == Key::Space {
                                h.input_mut().events.push(egui::Event::Text(" ".into()));
                            }
                            physical_key(&mut h, key, true);
                            physical_key(&mut h, key, false);
                            h.run_steps(3);
                            assert!(h.state().session.smooth_paint_default(), "{case}");
                            assert_eq!(
                                h.state().session.map().dungeon().exterior_walls(),
                                walls,
                                "{case}"
                            );
                            assert_eq!(h.state().session.revision(), 0, "{case}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn escape_does_not_release_the_spinner_digit_to_a_rebound_shortcut() {
    for scale in [1., 1.5] {
        for mode in [
            "already focused",
            "opening release",
            "outside",
            "escape only",
            "digit in prior update",
            "digit before release",
        ] {
            let root = tempfile::tempdir().unwrap();
            let config = root.path().join("config/bdrpg");
            std::fs::create_dir_all(&config).unwrap();
            std::fs::write(config.join("shortcuts.conf"), "Fill=1\n").unwrap();
            let mut h = elevation_harness(root.path(), scale);
            h.state_mut().session.elevation = Elevation::from_level(4);
            h.run();
            let type_digit = |h: &mut Harness<'_, Editor>| {
                h.input_mut().events.push(egui::Event::Text("1".into()));
                physical_key(h, Key::Num1, true);
                physical_key(h, Key::Num1, false);
            };
            if mode != "outside" {
                let field = h.get_by_role(Role::SpinButton).rect().center();
                h.hover_at(field);
                h.run();
                elevation_button(&mut h, field, true);
                h.run_steps(3);
                if mode == "digit before release" {
                    type_digit(&mut h);
                    h.step();
                    assert_eq!(h.state().session.tool, Tool::Floor);
                }
                elevation_button(&mut h, field, false);
                if matches!(mode, "already focused" | "digit in prior update") {
                    h.step();
                    assert!(h.get_by_role(Role::SpinButton).is_focused());
                }
            }
            if !matches!(mode, "escape only" | "digit before release") {
                type_digit(&mut h);
                if mode == "digit in prior update" {
                    h.step();
                    assert!(h.get_by_role(Role::SpinButton).is_focused());
                }
            }
            physical_key(&mut h, Key::Escape, true);
            physical_key(&mut h, Key::Escape, false);
            h.step();
            h.run_steps(3);
            let case = format!("{scale}× {mode}");
            let genuine = mode == "outside";
            assert_eq!(
                h.state().session.tool,
                if genuine { Tool::Fill } else { Tool::Floor },
                "{case}"
            );
            assert_eq!(h.state().session.elevation.tenths(), 40, "{case}");
            assert_eq!(h.state().session.revision(), 0, "{case}");
            assert!(!h.get_by_role(Role::SpinButton).is_focused(), "{case}");
            if !genuine {
                assert_first_elevation_stroke(&mut h, 40, &case);
                type_digit(&mut h);
                h.step();
                assert_eq!(h.state().session.tool, Tool::Fill, "{case}");
            }
        }
    }
}

fn elevation_text_key(h: &mut Harness<'_, Editor>, key: Key, text: &str) {
    h.input_mut().events.push(egui::Event::Text(text.into()));
    physical_key(h, key, true);
    physical_key(h, key, false);
}

#[test]
fn escape_cancels_owned_elevation_text_without_arming_fill() {
    for scale in [1., 1.5] {
        for (gesture, draft) in [
            ("canvas", "0.31"),
            ("spinner down", "0.409"),
            ("spinner held", "0.31"),
            ("spinner click", "0.409"),
            ("foreign click", "0.31"),
        ] {
            for (key, text) in [(Key::B, "b"), (Key::Num1, "1")] {
                let root = tempfile::tempdir().unwrap();
                if key == Key::Num1 {
                    let config = root.path().join("config/bdrpg");
                    std::fs::create_dir_all(&config).unwrap();
                    std::fs::write(config.join("shortcuts.conf"), "Fill=1\n").unwrap();
                }
                let mut h = elevation_harness(root.path(), scale);
                h.state_mut().keymap.plain_brush_letters();
                let s = &mut h.state_mut().session;
                s.elevation = Elevation::from_level(4);
                for x in [-0.5, 0.5, 1.5] {
                    s.begin_stroke((x, 0.5));
                    assert!(s.finish_stroke().unwrap());
                }
                let initial = s.map().dungeon().floors().clone();
                let revision = s.revision();
                assert_eq!(initial.len(), 3);
                h.run();
                begin_elevation_input(&mut h, draft);
                h.run();
                let field = h.get_by_role(Role::SpinButton);
                assert!(field.is_focused());
                let foreign = gesture == "foreign click";
                let target = if gesture == "canvas" {
                    tile_center(&h, 0, 1)
                } else if foreign {
                    h.get_by_label("Steps").rect().center()
                } else {
                    field.rect().center()
                };
                h.hover_at(target);
                h.run();
                elevation_button(&mut h, target, true);
                if gesture == "spinner held" {
                    h.run_steps(2);
                }
                let completed = gesture.ends_with("click");
                if completed {
                    elevation_button(&mut h, target, false);
                }
                elevation_text_key(&mut h, key, text);
                physical_key(&mut h, Key::Escape, true);
                physical_key(&mut h, Key::Escape, false);
                h.step();
                if !completed {
                    elevation_button(&mut h, target, false);
                }
                h.run_steps(3);

                let case = format!("{scale}× {gesture} {key:?}");
                let s = &h.state().session;
                assert_eq!(s.revision(), revision, "{case}");
                assert_eq!(s.elevation.tenths(), 40, "{case}");
                if foreign {
                    assert_eq!(s.tool, Tool::Fill, "{case}: genuine diversion");
                    continue;
                }
                // Clicking a Floor already at this height must not erase its
                // connected neighbors. The next new Floor is one undo step.
                let seed = tile_center(&h, 0, 0);
                h.hover_at(seed);
                h.run();
                elevation_button(&mut h, seed, true);
                h.step();
                elevation_button(&mut h, seed, false);
                h.run_steps(3);
                let s = &h.state().session;
                assert_eq!(
                    s.map().dungeon().floors(),
                    &initial,
                    "{case}: the next click must not erase the three connected floors"
                );
                assert_eq!(s.tool, Tool::Floor, "{case}");
                assert_eq!(s.revision(), revision, "{case}");
                let empty = tile_center(&h, 0, 1);
                elevation_button(&mut h, empty, true);
                h.step();
                elevation_button(&mut h, empty, false);
                h.run_steps(3);
                let s = &mut h.state_mut().session;
                assert_eq!(s.map().dungeon().floors().len(), 4, "{case}");
                assert_eq!(s.revision(), revision + 1, "{case}");
                assert!(
                    s.map()
                        .dungeon()
                        .floors()
                        .values()
                        .any(|cell| { (cell.x, cell.z, cell.level.tenths()) == (0, 1, 40) }),
                    "{case}: new Floor uses the unchanged exact height"
                );
                assert!(s.undo(), "{case}");
                assert_eq!(s.revision(), revision, "{case}");
                assert_eq!(s.map().dungeon().floors(), &initial, "{case}");
            }
        }
    }
}

#[test]
fn escape_releases_only_the_post_cancel_shortcut_on_spinner_opening() {
    for scale in [1., 1.5] {
        for (draft, later, wall_press) in [
            ("", false, true),
            ("1", false, true),
            ("1", true, true),
            ("1", false, false),
        ] {
            let root = tempfile::tempdir().unwrap();
            let config = root.path().join("config/bdrpg");
            std::fs::create_dir_all(&config).unwrap();
            std::fs::write(config.join("shortcuts.conf"), "Fill=1\n").unwrap();
            let mut h = elevation_harness(root.path(), scale);
            h.state_mut().keymap.plain_brush_letters();
            h.state_mut().session.elevation = Elevation::from_level(4);
            h.run();
            let field = h.get_by_role(Role::SpinButton).rect().center();
            h.hover_at(field);
            h.run();
            elevation_button(&mut h, field, true);
            h.run_steps(3);
            elevation_button(&mut h, field, false);
            if !draft.is_empty() {
                elevation_text_key(&mut h, Key::Num1, draft);
            }
            physical_key(&mut h, Key::Escape, true);
            physical_key(&mut h, Key::Escape, false);
            if later {
                h.step();
            }
            if wall_press {
                elevation_text_key(&mut h, Key::W, "w");
            } else {
                physical_key(&mut h, Key::W, false);
            }
            h.run_steps(3);
            let case = format!("{scale}× draft={draft:?} later={later} wall_press={wall_press}");
            let s = &h.state().session;
            assert_eq!(
                s.tool,
                if wall_press { Tool::Wall } else { Tool::Floor },
                "{case}"
            );
            assert_eq!(s.elevation.tenths(), 40, "{case}");
            assert_eq!(s.revision(), 0, "{case}");
            assert!(!h.get_by_role(Role::SpinButton).is_focused(), "{case}");
        }
    }
}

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
                    h.get_by_label("Band -1");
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
fn a_stroke_that_could_move_two_floors_is_refused_from_hover_to_release() {
    use bdrpg::dungeon::{Dungeon, Edit};

    let root = tempfile::tempdir().unwrap();
    let stack = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), Cell::new(0, 0, 2)),
            Edit::Paint(NodeId(2), Cell::new(0, 0, 9)),
        ])
        .unwrap();
    let path = root.path().join("stack");
    std::fs::create_dir(&path).unwrap();
    let mut editor = crate::shortcuts::tests::editor(root.path());
    editor.session = crate::authored_fixture::open(&path, &stack);
    editor.session.elevation = Elevation::from_level(5);
    let mut h = paint_height_harness_for_editor(editor, 1.0);
    let (start, stacked) = (tile_center(&h, 1, 0), tile_center(&h, 0, 0));
    h.hover_at(stacked);
    h.run();
    assert!(caption(
        &h,
        "Tile Spaces at 0.2 and 0.9 could move · Paint refused here"
    ));
    assert!(caption(&h, "Brush 0.5 · Visible Tile Space #1 at 0.2"));
    let warning = "Paint refused · several nearby Tile Spaces could move; erase one in (0, 0)";
    elevation_button(&mut h, start, true);
    h.run();
    assert!(!caption(&h, warning));
    for at in [stacked, start] {
        h.input_mut().events.push(egui::Event::PointerMoved(at));
        h.run();
        assert!(caption(&h, warning), "the drag stays refused");
    }
    elevation_button(&mut h, start, false);
    h.run();
    assert_eq!(
        h.state().message.as_deref(),
        Some("Stroke rejected: several nearby Tile Spaces could move; erase one in (0, 0)")
    );
    assert_eq!(h.state().session.revision(), 0);
    assert_eq!(h.state().session.map().dungeon(), &stack);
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
            let draft_caption = if tool == Tool::Floor {
                "Move Tile Space #1 from 0.14 to 0.05"
            } else {
                "Empty at 0.05"
            };
            assert!(caption(&h, draft_caption));
            begin_elevation_input(&mut h, "0.14");
            h.run();
            h.hover_at(at);
            h.run();
            assert_eq!(h.state().session.elevation.tenths(), 5);
            assert_eq!(h.state().session.revision(), 1);
            assert!(!caption(&h, draft_caption));
            if tool == Tool::Floor {
                assert!(caption(&h, "Tile Space #1 at 0.14 ·"));
                assert!(caption(&h, "No connection"));
            } else if tool == Tool::Fill {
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
            s.elevation = "6.3".parse().unwrap();
            for x in [1.5, 21.5] {
                s.begin_stroke((x, 0.5));
                assert!(s.finish_stroke().unwrap());
            }
            s.elevation = Elevation::from_level(0);
            h.state_mut().canvas.switch_map(None);
            h.run();
            let active = map_pixel(&h, tile_center(&h, 0, 0));
            begin_elevation_input(&mut h, "0.63");
            h.run();
            h.set_size(vec2(1280., 720.) / scale);
            h.run();
            h.get_by_label("Band 1");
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
                        level: "6.3".parse().unwrap()
                    }),
                    Some(NodeId(1))
                );
                // The committed paint moves the nearby floor at the original
                // column; the viewport/position checks below remain unchanged.
                assert!(s.map().dungeon().at(Cell::new(0, 0, 0)).is_none());
                assert_eq!(s.map().dungeon().floors().len(), 3);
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
        let wall = s.map().dungeon().boundaries()[&Cell {
            x: 0,
            z: 0,
            level: s.elevation,
        }
        .edge(Side::North)];
        assert_eq!(wall.kind, bdrpg::dungeon::BoundaryKind::Wall);
        let revision = s.revision();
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
        assert_eq!(h.state().session.revision(), revision);
        assert_eq!(edge_color(&h), faint);
        assert!(!linked(&h));
        assert!(caption(
            &h,
            &format!("Wall #{} at 0.14 · Brush 0.05", wall.id.0)
        ));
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
        let lower = Elevation::from_tenths(51).unwrap();
        s.elevation = lower;
        s.begin_stroke((0.5, 0.5));
        assert!(s.finish_stroke().unwrap());
        crate::authored_fixture::add_exact_stack_floor(
            s,
            Cell {
                x: 0,
                z: 0,
                level: lower,
            },
            Elevation::from_tenths(63).unwrap(),
        );
        s.elevation = "5.1".parse().unwrap();
        h.run();
        h.get_by_role_and_label(Role::Button, "2  Loft").focus();
        h.run();
        h.key_press(Key::Enter);
        h.run();
        h.get_by_label("1 · Map 1").click();
        h.run();
        begin_elevation_input(&mut h, "−1.17");
        h.run();
        h.get_by_label("Band -1");
        h.get_by_label("2 · Loft").click();
        h.run();
        assert_eq!(h.state().session.map_id(), second);
        h.get_by_label("Band 0");
        h.get_by_label("1 · Map 1").click();
        h.run();
        h.get_by_label("Band 1");
        assert_eq!(h.state().session.elevation.tenths(), 51);
        h.get_by_label("Outliner").click();
        h.run();
        begin_elevation_input(&mut h, "0.63");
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
            assert_eq!(e.session.elevation.tenths(), 63);
            assert_eq!(e.session.revision(), 2);
        }
    }
}

#[test]
fn whole_band_switching_and_exact_paint_fill_erase_save_reopen() {
    use bdrpg::dungeon::{Dungeon, Edit};

    // A stepped row includes the upper-inclusive half boundaries on both
    // signs. Stack an editable brush target below a read-only floor, and
    // include a different cell where ordinary Floor paint must move its ID.
    let cells = [
        (-4, 0, -151),
        (-3, 0, -150),
        (-2, 0, -51),
        (-1, 0, -50),
        (0, 0, 50),
        (1, 0, 51),
        (2, 0, 60),
        (3, 0, 150),
        (4, 0, 151),
        (0, 2, 150),
        (2, 2, 60),
    ];
    for pixels in [vec2(1280., 720.), vec2(1366., 768.)] {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let edits: Vec<_> = cells
                .into_iter()
                .enumerate()
                .map(|(i, (x, z, ticks))| {
                    Edit::Paint(
                        NodeId(i as u64 + 1),
                        Cell {
                            x,
                            z,
                            level: Elevation::from_tenths(ticks).unwrap(),
                        },
                    )
                })
                .collect();
            let original = Dungeon::default().edited(&edits).unwrap();
            let path = root.path().join("whole-bands");
            std::fs::create_dir(&path).unwrap();
            let mut editor = crate::shortcuts::tests::editor(root.path());
            editor.session = crate::authored_fixture::open(&path, &original);
            let mut h = paint_height_harness_for_editor(editor, scale);
            h.set_size(pixels / scale);
            h.state_mut()
                .canvas
                .set_view(crate::canvas::View::new(vec2(0.5, 0.5), 16.));
            h.state_mut().canvas.show_grid = false;
            h.run();
            let view = h.state().canvas.drawn.unwrap().1;
            let revision = h.state().session.revision();
            let enter = |h: &mut Harness<'_, Editor>, text, ticks, band: &str| {
                begin_elevation_input(h, text);
                h.run();
                h.get_by_label(band);
                h.key_press(Key::Enter);
                h.run();
                assert_eq!(h.state().session.elevation.tenths(), ticks);
                h.get_by_label(band);
            };
            let pixel = |h: &Harness<'_, Editor>, x| {
                let at = tile_center(h, x, 0);
                assert!(h.state().canvas.drawn.unwrap().0.contains(at));
                map_pixel(h, at)
            };
            let empty = pixel(&h, 5);
            enter(&mut h, "0.50", 50, "Band 0");
            let full = pixel(&h, 0);
            let below = pixel(&h, -1);
            let above = pixel(&h, 1);
            assert_ne!(full, empty);
            assert_ne!(below, full);
            assert_ne!(above, full);
            assert_ne!(above, below);
            assert_eq!(pixel(&h, -3), empty);
            assert_eq!(pixel(&h, 4), empty);
            assert_eq!(pixel(&h, 2), above);
            assert_eq!(pixel(&h, 3), above);

            enter(&mut h, "0.51", 51, "Band 1");
            assert_eq!([pixel(&h, 1), pixel(&h, 2), pixel(&h, 3)], [full; 3]);
            assert_eq!(pixel(&h, 0), below);
            assert_eq!(pixel(&h, 4), above);
            assert_eq!(pixel(&h, -1), empty);
            h.state_mut().canvas.color_elevations = true;
            h.run();
            let colored = pixel(&h, 1);
            assert_eq!([pixel(&h, 2), pixel(&h, 3)], [colored; 2]);
            assert_ne!(pixel(&h, -4), empty);
            assert_ne!(pixel(&h, 4), colored);
            h.state_mut().canvas.color_elevations = false;
            h.run();

            enter(&mut h, "-0.50", -50, "Band -1");
            assert_eq!([pixel(&h, -2), pixel(&h, -1)], [full; 2]);
            assert_eq!(pixel(&h, -3), below);
            assert_eq!(pixel(&h, 0), above);
            assert_eq!(pixel(&h, 1), empty);
            enter(&mut h, "-0.49", -49, "Band 0");

            // The view also labels and groups stored read-only heights; they
            // cannot be authored by selecting their bands.
            for (ticks, band) in [
                (150, "Band 1"),
                (151, "Band 2"),
                (-150, "Band -2"),
                (-151, "Band -2"),
            ] {
                h.state_mut().session.elevation = Elevation::from_tenths(ticks).unwrap();
                h.run();
                h.get_by_label(band);
                assert!(!h.state().session.editable());
            }
            let s = &h.state().session;
            assert_eq!(s.map().dungeon(), &original);
            assert_eq!(s.revision(), revision);
            assert!(!s.can_undo() && !s.unsaved());
            let drawn = h.state().canvas.drawn.unwrap().1;
            assert_eq!((drawn.center, drawn.zoom), (view.center, view.zoom));

            // Compose an editable draft again and paint at the exact .63 on
            // the same visible band as a distant read-only floor.
            h.state_mut().session.elevation = Elevation::from_level(0);
            h.run();
            enter(&mut h, "0.63", 63, "Band 1");
            let exact = Cell {
                x: 0,
                z: 2,
                level: Elevation::from_tenths(63).unwrap(),
            };
            let readonly = Cell {
                level: Elevation::from_tenths(150).unwrap(),
                ..exact
            };
            let click = |h: &mut Harness<'_, Editor>, x, z| {
                let at = tile_center(h, x, z);
                for pressed in [true, false] {
                    elevation_button(h, at, pressed);
                    h.run();
                }
            };
            click(&mut h, 0, 2);
            let s = &h.state().session;
            let fresh = s.map().dungeon().at(exact).unwrap();
            assert_eq!(s.map().dungeon().at(readonly), Some(NodeId(10)));
            assert_ne!(fresh, NodeId(10));
            assert_eq!(s.revision(), revision + 1);
            let old = Cell {
                x: 2,
                z: 2,
                level: Elevation::from_tenths(60).unwrap(),
            };
            let moved = Cell {
                level: exact.level,
                ..old
            };
            click(&mut h, 2, 2);
            assert_eq!(
                h.state().session.map().dungeon().at(moved),
                Some(NodeId(11))
            );
            assert_eq!(h.state().session.map().dungeon().at(old), None);
            assert_eq!(h.state().session.revision(), revision + 2);
            let authored = h.state().session.map().dungeon().clone();

            // Edit operations remain exact-height, not whole-band erases.
            for tool in [Tool::Erase, Tool::Fill] {
                h.state_mut().session.tool = tool;
                h.run();
                click(&mut h, 0, 2);
                let s = &mut h.state_mut().session;
                assert_eq!(s.map().dungeon().at(exact), None);
                assert_eq!(s.map().dungeon().at(readonly), Some(NodeId(10)));
                assert_eq!(s.map().dungeon().at(moved), Some(NodeId(11)));
                assert!(s.undo());
                assert_eq!(s.map().dungeon(), &authored);
            }
            let s = &mut h.state_mut().session;
            s.save().unwrap();
            let reopened = Session::open(&path, None).unwrap();
            assert_eq!(reopened.map().dungeon().at(exact), Some(fresh));
            assert_eq!(reopened.map().dungeon().at(readonly), Some(NodeId(10)));
            assert_eq!(reopened.map().dungeon().at(moved), Some(NodeId(11)));
            assert_eq!(reopened.map().dungeon().records(), authored.records());
        }
    }
}
