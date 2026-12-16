# r1c117_layout.rs

R1c input. SHA-256: `1695a0e38422fec04c8e09819959d8213bd75341d975c3704a028a5e9c3ab45e`. Read the [replay instructions](README.md).

```rust
// #117 R1c. Append only THIS source to desktop/src/workspace/tests/pending.rs
// in a disposable candidate export incl. fixtures/. Run r1c117_layout with
// --test-threads=1 --nocapture. External scheduling experiment, not production:
// The app widgets and routing are unchanged. Ask the outer kittest harness for
// one extra layout precisely on release. Budget 1 forces this request to fail.
#[test]
fn r1c117_layout() {
    let key = |key, pressed, reverse| egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers: if reverse {
            egui::Modifiers::SHIFT
        } else {
            egui::Modifiers::NONE
        },
    };
    for scale in [1., 1.5] {
        for (budget, extra) in [(2, false), (2, true), (1, true)] {
            for mode in ["FF", "FR", "RR", "RF", "drag"] {
                let tmp = tempfile::tempdir().unwrap();
                let mut editor = crate::shortcuts::tests::editor(tmp.path());
                editor
                    .canvas
                    .set_view(crate::canvas::View::new(vec2(0.5, 0.5), 40.0));
                editor.session.elevation = Elevation::from_tenths(7).unwrap();
                let flag = std::rc::Rc::new(std::cell::Cell::new(false));
                let latch = flag.clone();
                let mut h = Harness::builder()
                    .with_size(vec2(1280., 720.) / scale)
                    .with_step_dt(1.0 / 60.)
                    .with_pixels_per_point(scale)
                    .build_ui_state(
                        move |ui, editor| {
                            crate::shortcuts::route(ui.ctx(), editor);
                            show(ui, editor);
                            if latch.replace(false) {
                                ui.ctx().request_discard("test extra layout");
                            }
                        },
                        editor,
                    );
                h.ctx
                    .options_mut(|o| o.max_passes = budget.try_into().unwrap());
                h.run();
                let at = h.get_by_role(Role::SpinButton).rect().center();
                h.hover_at(at);
                h.run();
                let before = h.state().session.map().dungeon().exterior_walls();
                elevation_button(&mut h, at, true);
                h.run_steps(3);
                if mode == "drag" {
                    for dx in [13., 23.] {
                        h.input_mut()
                            .events
                            .push(egui::Event::PointerMoved(at + vec2(dx, 0.)));
                        h.step();
                    }
                    let post = h.state().session.elevation.tenths();
                    elevation_button(&mut h, at + vec2(23., 0.), false);
                    h.input_mut().events.extend([
                        egui::Event::Text("b".into()),
                        key(Key::B, true, false),
                        key(Key::B, false, false),
                    ]);
                    h.run_steps(4);
                    assert_ne!(post, 7);
                    assert_eq!(post, h.state().session.elevation.tenths());
                    assert_eq!(h.state().session.tool, Tool::Fill);
                    assert_eq!(h.state().session.revision(), 0);
                    assert!(!h.get_by_role(Role::SpinButton).is_focused());
                    println!("\nlayout {scale} {budget} {extra} {mode} 7→{post}");
                    continue;
                }
                elevation_button(&mut h, at, false);
                let r = mode.starts_with('R');
                let reverse = mode.ends_with('R');
                h.input_mut().events.extend([
                    egui::Event::Text("1".into()),
                    key(Key::Num1, true, false),
                    key(Key::Num1, false, false),
                    key(Key::Tab, true, r),
                ]);
                flag.set(extra);
                h.step();
                h.input_mut().events.extend([
                    key(Key::Tab, false, r),
                    key(Key::Tab, true, reverse),
                    key(Key::Tab, false, reverse),
                ]);
                h.run_steps(4);
                let focus = if h.get_by_role(Role::SpinButton).is_focused() {
                    "height".into()
                } else if h.get_by_label("Smooth for new floors").is_focused() {
                    "smooth".into()
                } else if h.get_by_label("Exterior walls").is_focused() {
                    "exterior".into()
                } else {
                    format!("{:?}", h.ctx.memory(|m| m.focused()))
                };
                if mode == "FF" {
                    h.input_mut().events.extend([
                        egui::Event::Text(" ".into()),
                        key(Key::Space, true, false),
                        key(Key::Space, false, false),
                    ]);
                    h.run_steps(3);
                }
                let s = &h.state().session;
                println!("\nlayout {scale} {budget} {extra} {mode} {focus} ticks={} wall_changed={} smooth={} delta={}",s.elevation.tenths(),s.map().dungeon().exterior_walls()!=before,s.smooth_paint_default(),s.revision());
            }
        }
    }
}
```
