# r1c117_cancel.rs

R1c input. SHA-256: `8aed73d861862b3cf3f9eedff04165381d8ca1fd9594c97bbe290832ba9fbd1f`. Read the [replay instructions](README.md).

```rust
// #117 R1c. Append to desktop/src/workspace/tests/pending.rs in a disposable
// source export with fixtures/. cargo test --manifest-path desktop/Cargo.toml
// --locked --offline --bin bdrpg-editor -- r1c117_cancel --nocapture --test-threads=1
// Set R117_RAW_BASE=1 only for b80ad6d1. Diagnostics; compare rows.
#[test]
fn r1c117_cancel() {
    let raw = option_env!("R117_RAW_BASE").is_some();
    let key = |key, pressed| egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    for scale in [1., 1.5] {
        for mode in [
            "group",
            "split",
            "before-escape",
            "before-release",
            "escape-only",
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let config = tmp.path().join("config/bdrpg");
            std::fs::create_dir_all(&config).unwrap();
            std::fs::write(config.join("shortcuts.conf"), "Fill=1\n").unwrap();
            let mut h = elevation_harness(tmp.path(), scale);
            h.state_mut().session.elevation =
                Elevation::from_tenths(if raw { 4 } else { 40 }).unwrap();
            h.run();
            let p = h.get_by_role(Role::SpinButton).rect().center();
            h.hover_at(p);
            h.run();
            elevation_button(&mut h, p, true);
            h.run_steps(3);
            if mode != "before-release" {
                elevation_button(&mut h, p, false);
            }
            if mode == "split" {
                h.run_steps(3);
            }
            if mode != "escape-only" {
                h.input_mut().events.extend([
                    egui::Event::Text("1".into()),
                    key(Key::Num1, true),
                    key(Key::Num1, false),
                ]);
            }
            if mode == "before-escape" || mode == "before-release" {
                h.step();
            }
            if mode == "before-release" {
                elevation_button(&mut h, p, false);
                h.step();
            }
            h.input_mut()
                .events
                .extend([key(Key::Escape, true), key(Key::Escape, false)]);
            h.run_steps(4);
            let s = &h.state().session;
            println!(
                "\ncancel {scale} {mode} focused={} fill={} ticks={} revision={}",
                h.get_by_role(Role::SpinButton).is_focused(),
                s.tool == Tool::Fill,
                s.elevation.tenths(),
                s.revision()
            );
        }
    }
}
```
