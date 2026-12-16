# r1c117_nav.rs

R1c input. SHA-256: `8f1c23bc58b51336720147734a588ec41bca9af04d0bf0d75221c13efe638100`. Read the [replay instructions](README.md).

```rust
// #117 R1c. On b80ad6d1, 1fc4fc0c and 150b4381 export Cargo.toml, Cargo.lock,
// rust-toolchain.toml, src, crates/editor-model, desktop and fixtures to a fresh
// disposable directory outside git. Append only THIS file to desktop/src/workspace/tests/pending.rs.
// cargo test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- r1c117_nav --nocapture --test-threads=1
// R117_RAW_BASE=1 only on b80ad6d1. Compare the output, not just the exit code.
#[test]
fn r1c117_nav() {
    let raw = option_env!("R117_RAW_BASE").is_some();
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
    let focus = |h: &Harness<'_, Editor>| {
        if h.get_by_role(Role::SpinButton).is_focused() {
            "height".into()
        } else if h.get_by_label("Exterior walls").is_focused() {
            "exterior".into()
        } else if h.get_by_label("Smooth for new floors").is_focused() {
            "smooth".into()
        } else {
            format!("{:?}", h.ctx.memory(|m| m.focused()))
        }
    };
    for scale in [1., 1.5] {
        for (seq, rev_a, rev_b) in [
            ("FF", false, false),
            ("FR", false, true),
            ("RF", true, false),
            ("RR", true, true),
            ("F", false, false),
            ("FF-empty", false, false),
        ] {
            for time in ["split", "batched", "rested"] {
                let tmp = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(tmp.path(), scale);
                h.state_mut().session.elevation =
                    Elevation::from_tenths(if raw { 4 } else { 40 }).unwrap();
                h.run();
                let first = h.state().session.map().dungeon().exterior_walls();
                let p = h.get_by_role(Role::SpinButton).rect().center();
                h.hover_at(p);
                h.run();
                elevation_button(&mut h, p, true);
                h.run_steps(3);
                elevation_button(&mut h, p, false);
                if time == "split" {
                    h.step();
                }
                if seq != "FF-empty" {
                    h.input_mut().events.extend([
                        egui::Event::Text("1".into()),
                        key(Key::Num1, true, false),
                        key(Key::Num1, false, false),
                    ]);
                }
                h.input_mut().events.push(key(Key::Tab, true, rev_a));
                h.step();
                let a = focus(&h);
                h.input_mut().events.push(key(Key::Tab, false, rev_a));
                if time == "rested" {
                    h.run_steps(3);
                }
                if seq != "F" {
                    h.input_mut()
                        .events
                        .extend([key(Key::Tab, true, rev_b), key(Key::Tab, false, rev_b)]);
                }
                h.step();
                let b = focus(&h);
                h.run_steps(3);
                let c = focus(&h);
                if seq.starts_with("FF") || seq == "F" {
                    h.input_mut().events.extend([
                        egui::Event::Text(" ".into()),
                        key(Key::Space, true, false),
                        key(Key::Space, false, false),
                    ]);
                    h.run_steps(3);
                }
                let s = &h.state().session;
                let walls = s.map().dungeon().exterior_walls() != first;
                let smooth = s.smooth_paint_default();
                let ticks = s.elevation.tenths();
                let delta = s.revision();
                let undo = delta == 1
                    && h.state_mut().session.undo()
                    && h.state().session.revision() == 0
                    && h.state().session.map().dungeon().exterior_walls() == first;
                println!("\nnav {scale} {seq} {time} {a}→{b}→{c} ticks={ticks} exterior_changed={walls} smooth={smooth} delta={delta} undo={undo}");
            }
        }
    }
}
```
