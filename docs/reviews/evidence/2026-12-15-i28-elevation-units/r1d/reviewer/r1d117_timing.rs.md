# r1d117_timing.rs

R1d input. SHA-256: `09975be8c580ca258051b2ca68fcb8d4c07eb61c9d4d093ffb7326427fb7cb6a`. Read the [replay instructions](README.md).

```rust
// #117 R1d: append only to desktop/src/workspace/tests/pending.rs in a fresh
// unmodified candidate source export including fixtures/. Use no feature flags.
// cargo test --manifest-path desktop/Cargo.toml --offline --locked --bin bdrpg-editor -- r1d117_timing --test-threads=1 --nocapture
#[test]
fn r1d117_timing() {
    let key = |h: &mut Harness<'_, Editor>, k: Key| {
        let ev = &mut h.input_mut().events;
        match k {
            Key::Num1 => ev.push(egui::Event::Text("1".into())),
            Key::Space => ev.push(egui::Event::Text(" ".into())),
            _ => {}
        }
        for pressed in [true, false] {
            ev.push(egui::Event::Key {
                key: k,
                physical_key: Some(k),
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        }
    };
    for scale in [1., 1.5] {
        for (budget, policy) in [
            (2, egui::SurrenderFocusOn::Clicks),
            (1, egui::SurrenderFocusOn::Never),
        ] {
            for mode in [
                "floor",
                "fill",
                "bad",
                "bad-tab",
                "find",
                "prior-wall",
                "prior-smooth",
                "one-tab",
                "two-tab",
                "two-tab+enter",
                "two-tab+space",
                "invalid-nudge-tab",
            ] {
                for delay in [false, true] {
                    let t = tempfile::tempdir().unwrap();
                    let config = t.path().join("config/bdrpg");
                    std::fs::create_dir_all(&config).unwrap();
                    std::fs::write(config.join("shortcuts.conf"), "Fill=1\n").unwrap();
                    let mut h = elevation_harness(t.path(), scale);
                    h.set_size(vec2(1280., 720.) / scale);
                    h.ctx.options_mut(|o| {
                        o.max_passes = budget.try_into().unwrap();
                        o.input_options.surrender_focus_on = policy;
                    });
                    let s = &mut h.state_mut().session;
                    if mode == "fill" {
                        s.elevation = Elevation::from_tenths(-5).unwrap();
                        for z in -1..=1 {
                            for x in -1..=1 {
                                if x != 0 || z != 0 {
                                    s.begin_stroke((x as f32 + 0.5, z as f32 + 0.5));
                                    assert!(s.finish_stroke().unwrap());
                                }
                            }
                        }
                        s.tool = Tool::Fill;
                    }
                    if mode == "find" {
                        s.begin_stroke((1.5, 0.5));
                        assert!(s.finish_stroke().unwrap());
                    }
                    s.elevation = Elevation::from_tenths(40).unwrap();
                    h.run();
                    if mode.starts_with("prior-") {
                        h.get_by_role(Role::SpinButton).click();
                        h.run();
                        key(&mut h, Key::Tab);
                        h.run();
                        if mode == "prior-smooth" {
                            key(&mut h, Key::Tab);
                            h.run();
                        }
                        assert!(h
                            .get_by_label(if mode == "prior-wall" {
                                "Exterior walls"
                            } else {
                                "Smooth for new floors"
                            })
                            .is_focused());
                    }
                    if mode == "find" {
                        h.get_by_label("Outliner").click();
                        h.run();
                        h.get_by_role(Role::TextInput).click();
                        h.run();
                        key(&mut h, Key::Num1);
                        h.run();
                    }
                    let old = h.state().session.map().dungeon().floors().clone();
                    let rev = h.state().session.revision();
                    let wall = h.state().session.map().dungeon().exterior_walls();
                    let p = h.get_by_role(Role::SpinButton).rect().center();
                    h.hover_at(p);
                    h.run();
                    elevation_button(&mut h, p, true);
                    h.run_steps(3);
                    elevation_button(&mut h, p, false);
                    if delay {
                        h.step();
                    }
                    if mode.starts_with("prior-") || mode.contains("two-tab") || mode == "one-tab" {
                        key(&mut h, Key::Num1);
                        key(&mut h, Key::Tab);
                        h.step();
                        assert_eq!(
                            h.ctx.options(|o| o.input_options.surrender_focus_on),
                            policy
                        );
                        if mode != "one-tab" {
                            key(&mut h, Key::Tab);
                            if !mode.contains('+') {
                                h.step();
                            }
                        }
                        key(
                            &mut h,
                            if mode.ends_with("+space") || mode == "prior-smooth" {
                                Key::Space
                            } else {
                                Key::Enter
                            },
                        );
                        h.run_steps(3);
                    } else {
                        let bad = mode.contains("bad") || mode == "invalid-nudge-tab";
                        h.input_mut().events.push(egui::Event::Text(
                            if bad { "-0.159" } else { "-0.15" }.into(),
                        ));
                        if !bad || mode == "invalid-nudge-tab" {
                            key(&mut h, Key::ArrowUp);
                        }
                        if mode.ends_with("tab") {
                            key(&mut h, Key::Tab);
                        }
                        h.step();
                        let at = tile_center(&h, 0, 0);
                        elevation_button(&mut h, at, true);
                        h.step();
                        elevation_button(&mut h, at, false);
                        h.run_steps(3);
                    }
                    assert_eq!(
                        h.ctx.options(|o| o.input_options.surrender_focus_on),
                        policy
                    );
                    let find = h
                        .query_by_role(Role::TextInput)
                        .and_then(|n| n.accesskit_node().value())
                        .map(|s| s.to_string());
                    let owner = if h.get_by_role(Role::SpinButton).is_focused() {
                        "field"
                    } else if h
                        .query_by_label("Exterior walls")
                        .is_some_and(|n| n.is_focused())
                    {
                        "wall"
                    } else if h
                        .query_by_label("Smooth for new floors")
                        .is_some_and(|n| n.is_focused())
                    {
                        "smooth"
                    } else {
                        "other"
                    };
                    let hint = h.state().message.is_some();
                    let s = &mut h.state_mut().session;
                    let cells = s
                        .map()
                        .dungeon()
                        .floors()
                        .values()
                        .filter(|c| c.x == 0 && c.z == 0)
                        .map(|c| c.level.tenths())
                        .collect::<Vec<_>>();
                    let delta = s.revision() - rev;
                    println!("\ntiming {scale} {budget} {mode} {delay} {owner} {:?} ticks={} painted={cells:?} find={find:?} hint={hint} wall_changed={} smooth={} delta={delta}",s.tool,s.elevation.tenths(),s.map().dungeon().exterior_walls()!=wall,s.smooth_paint_default());
                    if delta == 1 {
                        assert!(s.undo());
                        assert_eq!(s.revision(), rev);
                        assert_eq!(*s.map().dungeon().floors(), old);
                        assert_eq!(s.map().dungeon().exterior_walls(), wall);
                    }
                }
            }
        }
    }
}
```
