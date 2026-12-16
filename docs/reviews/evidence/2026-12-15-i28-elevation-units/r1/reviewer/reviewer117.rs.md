# reviewer117.rs

R1 input. SHA-256: `ea7250dc6566d6ce06bc480450899ca3848ebbfa39babe777fc47ebe1ae8845a`. Read the [replay instructions](README.md).

```rust

// A diagnostic replay, not green regression assertions. Output: (revision, floor ticks, hint present).
// Run unchanged on candidate and base, setting R117_RAW_BASE=1 when compiling the base.
// Tick conversion per 0.1: ten (candidate), one (base). For sign, expect -0.1 in all cases.
// Up with Tab should have the same numerical result as Up alone. Invalid grouped input should not paint.
// Disabled field should remain at zero. The exact-hundredths case applies only to the candidate.
// Append only to desktop/src/workspace/tests/pending.rs in a disposable unpacked tree.
// cargo test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- reviewer117_ --test-threads=1 --nocapture
fn reviewer117_char(h: &mut Harness<'_, Editor>, c: char) {
    h.input_mut().events.push(egui::Event::Text(c.to_string()));
    let key = match c {
        '-' => Key::Minus,
        '.' => Key::Period,
        '1' => Key::Num1,
        '0' => Key::Num0,
        '9' => Key::Num9,
        _ => unreachable!(),
    };
    elevation_keys(h, &[key]);
}

fn reviewer117_result(h: &Harness<'_, Editor>) -> (u64, Option<i32>, bool) {
    let s = &h.state().session;
    let floor = s.map().dungeon().floors().get(&NodeId(1)).map(|c| c.level.tenths());
    (s.revision(), floor, h.state().message.is_some())
}

#[test]
fn reviewer117_focus_sign() {
    for scale in [1., 1.5] {
        for split in [0, 1, 2, 3] {
            let dir = tempfile::tempdir().unwrap();
            let mut h = elevation_harness(dir.path(), scale);
            let p = h.get_by_role(Role::SpinButton).rect().center();
            h.hover_at(p);
            h.run();
            elevation_button(&mut h, p, true);
            if split > 0 { h.run(); }
            elevation_button(&mut h, p, false);
            if split == 2 { h.run(); }
            for c in "-0.1".chars() {
                if split == 3 && c == '-' {
                    // Release the physical key separately from the initial focus click.
                    h.input_mut().events.push(egui::Event::Text("-".into()));
                    for pressed in [true, false] {
                        h.input_mut().events.push(egui::Event::Key {
                            key: Key::Minus, physical_key: Some(Key::Minus), pressed, repeat: false, modifiers: egui::Modifiers::NONE,
                        });
                        h.run();
                    }
                } else {
                    reviewer117_char(&mut h, c);
                    h.run();
                }
            }
            let spin = h.get_by_role(Role::SpinButton);
            assert!(spin.is_focused());
            let shown = spin.accesskit_node().value().unwrap().to_owned();
            let p = tile_center(&h, 0, 0);
            elevation_button(&mut h, p, true);
            h.run();
            elevation_button(&mut h, p, false);
            h.run();
            println!("sign {scale} split {split} draft {shown} result {:?}", reviewer117_result(&h));
        }
    }
}

#[test]
fn reviewer117_pointer_tab() {
    for scale in [1., 1.5] {
        for method in ["invalid", "arrow", "arrow-no-tab"] {
            for order in ["pointer-first", "keys-first", "prior-frame"] {
                let dir = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(dir.path(), scale);
                begin_elevation_input(&mut h, "0.1");
                h.run();
                let p = tile_center(&h, 0, 0);
                h.hover_at(p);
                h.run();
                assert!(h.get_by_role(Role::SpinButton).is_focused());
                if order == "pointer-first" { elevation_button(&mut h, p, true); }
                if method == "invalid" {
                    elevation_select_all(&mut h);
                    for c in "99".chars() { reviewer117_char(&mut h, c); }
                } else {
                    elevation_keys(&mut h, &[Key::ArrowUp]);
                }
                if method != "arrow-no-tab" { elevation_keys(&mut h, &[Key::Tab]); }
                if order == "prior-frame" { h.run(); }
                if order != "pointer-first" { elevation_button(&mut h, p, true); }
                h.run();
                elevation_button(&mut h, p, false);
                h.run();
                println!("tab {scale} {method} {order} result {:?}", reviewer117_result(&h));
            }
        }
    }
}

#[test]
fn reviewer117_disabled() {
    use egui::accesskit::{Action, ActionData, ActionRequest, TreeId};
    for enabled in [true, false] {
        let mut h = Harness::builder().build_ui_state(|ui, (id, level, msg, enabled)| {
            if !*enabled { ui.disable(); }
            *id = ui.next_auto_id();
            elevation::field(ui, level, msg, false);
        }, (egui::Id::NULL, Elevation::from_level(0), None, true));
        h.run();
        let target_node = h.state().0.accesskit_id();
        h.state_mut().3 = enabled;
        h.run();
        let spin = h.get_by_role(Role::SpinButton);
        assert_eq!(spin.accesskit_node().is_disabled(), !enabled);
        for (action, data) in [
            (Action::Decrement, None),
            (Action::SetValue, Some(ActionData::NumericValue(0.5))),
        ] {
            h.input_mut().events.push(egui::Event::AccessKitActionRequest(ActionRequest {
                action, target_node, target_tree: TreeId::ROOT, data,
            }));
            h.run();
            println!("enabled {enabled} {action:?} ticks {}", h.state().1.tenths());
        }
    }
}

#[test]
fn reviewer117_exact_draft() {
    if option_env!("R117_RAW_BASE").is_some() { return; }
    for scale in [1., 1.5] {
        for key in [Key::Num9, Key::ArrowUp] {
            for first in [true, false] {
                let dir = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(dir.path(), scale);
                begin_elevation_input(&mut h, "0.31");
                h.run();
                let p = tile_center(&h, 0, 0);
                h.hover_at(p);
                h.run();
                assert!(h.get_by_role(Role::SpinButton).is_focused());
                if first { elevation_button(&mut h, p, true); }
                if key == Key::Num9 { h.input_mut().events.push(egui::Event::Text("9".into())); }
                for key in [key, Key::Tab] {
                    h.input_mut().events.push(egui::Event::Key {
                        key, physical_key: Some(key), pressed: true, repeat: false, modifiers: egui::Modifiers::NONE,
                    });
                }
                if !first { elevation_button(&mut h, p, true); }
                h.run();
                for key in [key, Key::Tab] {
                    h.input_mut().events.push(egui::Event::Key {
                        key, physical_key: Some(key), pressed: false, repeat: false, modifiers: egui::Modifiers::NONE,
                    });
                }
                elevation_button(&mut h, p, false);
                h.run();
                println!("exact {scale} {key:?} pointer-first {first} result {:?}", reviewer117_result(&h));
            }
        }
    }
}

```
