# r1d117_cancel_owner.rs

R1d input. SHA-256: `c346734dcb12a8565f69cc825990275d21e0bfcc55e37f9fc285912d2688e609`. Read the [replay instructions](README.md).

```rust
// #117 R1d independent replay. Append in a disposable export including fixtures/
// to desktop/src/workspace/tests/pending.rs. R117_RAW_BASE=1 only when building b80ad6d1.
// cargo test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- r1d117_cancel_owner --test-threads=1 --nocapture
// Diagnostics, not expected-failure assertions: compare tools and actual post-click revisions.
#[test]
fn r1d117_cancel_owner() {
    let raw = option_env!("R117_RAW_BASE").is_some();
    let key = |h: &mut Harness<'_, Editor>, k: Key, down: bool| {
        if down && k != Key::Escape {
            h.input_mut().events.push(egui::Event::Text(
                match k {
                    Key::Num1 => "1",
                    Key::W => "w",
                    Key::B => "b",
                    _ => unreachable!(),
                }
                .into(),
            ));
        }
        h.input_mut().events.push(egui::Event::Key {
            key: k,
            physical_key: Some(k),
            pressed: down,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
    };
    for scale in [1., 1.5] {
        for mode in [
            "before-release",
            "plain",
            "move",
            "repress",
            "repress-held",
            "default-plain",
            "default-repress",
            "reclick",
            "repress-delay",
            "canvas",
            "canvas-delay",
            "canvas-no-cancel",
            "release-w",
            "release-w-later",
            "focused-w",
        ] {
            let t = tempfile::tempdir().unwrap();
            let config = t.path().join("config/bdrpg");
            std::fs::create_dir_all(&config).unwrap();
            let w = mode.contains("-w");
            let digit = if mode.starts_with("default-") {
                Key::B
            } else {
                Key::Num1
            };
            if !w && digit == Key::Num1 {
                std::fs::write(config.join("shortcuts.conf"), "Fill=1\n").unwrap();
            }
            let mut editor = crate::shortcuts::tests::editor(t.path());
            editor
                .canvas
                .set_view(crate::canvas::View::new(vec2(0.5, 0.5), 40.));
            let s = &mut editor.session;
            s.elevation = Elevation::from_tenths(if raw { 4 } else { 40 }).unwrap();
            for x in [-0.5, 0.5, 1.5] {
                s.begin_stroke((x, 0.5));
                assert!(s.finish_stroke().unwrap());
            }
            let rev = s.revision();
            let initial = s.map().dungeon().floors().clone();
            assert_eq!(initial.len(), 3);
            let mut h = Harness::builder()
                .with_step_dt(1. / 60.)
                .with_size(vec2(1366., 768.) / scale)
                .with_pixels_per_point(scale)
                .build_ui_state(
                    |ui, editor| {
                        crate::shortcuts::route(ui.ctx(), editor);
                        show(ui, editor);
                    },
                    editor,
                );
            h.run();
            let p = h.get_by_role(Role::SpinButton).rect().center();
            h.hover_at(p);
            h.run();
            elevation_button(&mut h, p, true);
            h.run_steps(3);
            if mode == "before-release" {
                key(&mut h, Key::Num1, true);
                key(&mut h, Key::Num1, false);
                h.step();
            }
            elevation_button(&mut h, p, false);
            if !mode.starts_with("release") {
                h.run_steps(25);
                assert!(h.get_by_role(Role::SpinButton).is_focused());
            }
            let target = if mode.starts_with("canvas") {
                tile_center(&h, 0, 0)
            } else {
                p
            };
            if mode.starts_with("canvas") {
                h.hover_at(target);
                h.run();
            }
            let press = mode.starts_with("canvas")
                || mode.starts_with("rep")
                || mode == "reclick"
                || mode == "default-repress";
            if mode == "move" {
                h.input_mut()
                    .events
                    .push(egui::Event::PointerMoved(p + vec2(1., 0.)));
            }
            if press {
                elevation_button(&mut h, target, true);
            }
            if mode == "reclick" {
                elevation_button(&mut h, target, false);
            }
            if mode == "repress-held" {
                h.run_steps(2);
            }
            let escape = mode != "canvas-no-cancel";
            if !w && mode != "before-release" {
                key(&mut h, digit, true);
                if mode.ends_with("-delay") {
                    h.step();
                }
            }
            if escape {
                key(&mut h, Key::Escape, true);
            }
            if w {
                if mode.ends_with("-later") {
                    h.step();
                }
                key(&mut h, Key::W, true);
            }
            h.step();
            if press && mode != "reclick" {
                elevation_button(&mut h, target, false);
            }
            if !w && mode != "before-release" {
                key(&mut h, digit, false);
            }
            if escape {
                key(&mut h, Key::Escape, false);
            }
            if w {
                key(&mut h, Key::W, false);
            }
            h.run_steps(3);
            let s = &h.state().session;
            let before = format!(
                "tool={:?} ticks={} delta={} focus={}",
                s.tool,
                s.elevation.tenths(),
                s.revision() - rev,
                h.get_by_role(Role::SpinButton).is_focused()
            );
            if !w && escape {
                let at = tile_center(&h, 0, 0);
                h.hover_at(at);
                h.run();
                elevation_button(&mut h, at, true);
                h.step();
                elevation_button(&mut h, at, false);
                h.run_steps(3);
            }
            let s = &mut h.state_mut().session;
            let count = s.map().dungeon().floors().len();
            let delta = s.revision() - rev;
            let restored = delta == 1
                && s.undo()
                && s.revision() == rev
                && *s.map().dungeon().floors() == initial;
            println!("\nowner {scale} {mode} {before} final_len={count} final_delta={delta} restored={restored}");
        }
    }
}
```
