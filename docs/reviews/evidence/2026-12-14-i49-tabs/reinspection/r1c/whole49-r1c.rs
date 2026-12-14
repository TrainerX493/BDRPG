// Append to desktop/src/workspace.rs on a disposable copy only.
// cargo test --manifest-path desktop/Cargo.toml --release --locked --offline -- whole49_r1c --test-threads=1 --nocapture
#[cfg(test)]
mod whole49_r1c {
    use super::*;
    use crate::{diagnoses, Keymap};
    use bdrpg::project::Project;
    use egui::{accesskit::Role, Event, Modifiers, PointerButton, Pos2};
    use egui_kittest::{kittest::Queryable, Harness};
    type App = Harness<'static, Editor>;

    fn app(root: &tempfile::TempDir, scale: f32, problems: bool) -> App {
        let mut p = Project::default();
        for name in ["One", "Two", "Three"] {
            p.add_map(
                name.into(),
                if problems {
                    diagnoses::fixture()
                } else {
                    Default::default()
                },
            )
            .unwrap();
        }
        p.save(root.path()).unwrap();
        let e = Editor::new(
            Session::open(root.path(), None).unwrap(),
            Keymap::for_capture(),
            None,
            None,
        );
        let mut h = Harness::builder()
            .with_size(vec2(1280., 720.) / scale)
            .with_pixels_per_point(scale)
            .with_step_dt(1. / 60.)
            .with_max_steps(64)
            .build_ui_state(
                |ui, e| {
                    crate::shortcuts::route(ui.ctx(), e);
                    super::show(ui, e);
                },
                e,
            );
        h.run();
        h
    }
    fn position(h: &App, label: &str) -> Pos2 {
        h.get_by_role_and_label(Role::Button, label).rect().center()
    }
    fn edge(h: &mut App, pos: Pos2, pressed: bool) {
        h.input_mut().events.push(Event::PointerMoved(pos));
        h.input_mut().events.push(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.run_steps(2);
    }
    fn click(h: &mut App, pos: Pos2) {
        edge(h, pos, true);
        edge(h, pos, false);
    }
    fn button(h: &mut App, label: &str) {
        h.get_by_role_and_label(Role::Button, label).click();
        h.run();
    }
    fn ids(h: &App) -> (u64, u64) {
        (h.state().session.map_id().0, h.state().selected.0)
    }
    #[test]
    fn map_row_realistic_clicks() {
        for scale in [1., 1.5] {
            for mode in [
                "small-jitter",
                "escape",
                "drag-away",
                "different-position",
                "long-press",
            ] {
                let root = tempfile::tempdir().unwrap();
                let mut h = app(&root, scale, false);
                let a = position(&h, "2  Two");
                let b = a + vec2(2., 1.);
                edge(&mut h, a, true);
                match mode {
                    "drag-away" => {
                        h.hover_at(a + vec2(20., 2.));
                        h.step();
                    }
                    "long-press" => h.run_steps(60),
                    _ => {}
                }
                edge(&mut h, a, false);
                assert_eq!(ids(&h).0, 1);
                if mode == "escape" {
                    h.key_press(Key::Escape);
                    h.step();
                }
                let dest = if mode == "different-position" {
                    a + vec2(-35., 1.)
                } else {
                    b
                };
                click(&mut h, dest);
                h.run();
                let expected = if mode == "small-jitter" { 2 } else { 1 };
                println!(
                    "row scale={scale} mode={mode} active_inspected={:?}",
                    ids(&h)
                );
                assert_eq!(ids(&h), (expected, 2));
                if expected == 1 {
                    click(&mut h, dest);
                    h.run();
                    assert_eq!(ids(&h), (2, 2));
                }
                assert!(!h.state().session.unsaved());
            }
        }
    }
    #[test]
    fn after_naming_a_new_map() {
        for scale in [1., 1.5] {
            for commit in [true, false] {
                let root = tempfile::tempdir().unwrap();
                let mut h = app(&root, scale, false);
                button(&mut h, "+");
                h.get_by_role(Role::TextInput).type_text("New garden");
                h.run();
                if commit {
                    h.key_press(Key::Enter);
                    h.run();
                }
                let row = position(&h, "2  Two");
                click(&mut h, row);
                let after_one = ids(&h);
                click(&mut h, row);
                h.run();
                println!(
                    "rename scale={scale} enter={commit} after_one={after_one:?} after_two={:?}",
                    ids(&h)
                );
                assert!(h.state().renaming.is_none());
                assert_eq!(
                    &h.state().session.project().maps()[&MapId(4)].name,
                    "New garden"
                );
                if commit {
                    assert_eq!(after_one, (4, 2));
                    assert_eq!(ids(&h), (2, 2));
                }
            }
        }
    }
    fn filter(h: &mut App, kind: &str) {
        h.get_by_role(Role::ComboBox).click();
        h.run();
        h.get_by_label(kind).click();
        h.run();
    }
    fn selected(h: &App) -> Option<&str> {
        h.state()
            .canvas
            .diagnostics
            .selected()
            .map(|r| r.label.as_str())
    }
    #[test]
    fn two_choices_on_the_same_tile_survive_a_filtered_switch() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = app(&root, scale, true);
            let p = position(&h, "2  Two");
            click(&mut h, p);
            click(&mut h, p);
            h.run();
            assert_eq!(ids(&h), (2, 2));
            let start = "Start blocked · #11";
            let floor = "No room to stand · #11";
            h.get_by_role_and_label(Role::Button, start)
                .click_secondary();
            h.run();
            button(&mut h, "Inspect Tile Space #11");
            assert_eq!(selected(&h), Some(start));
            filter(&mut h, "No room to stand");
            assert_eq!(selected(&h), Some(floor));
            button(&mut h, "1 · One");
            button(&mut h, floor);
            assert_eq!(selected(&h), Some(floor));
            button(&mut h, "2 · Two");
            assert_eq!(selected(&h), Some(floor));
            filter(&mut h, "All kinds");
            assert_eq!(selected(&h), Some(start));
            button(&mut h, "1 · One");
            assert_eq!(selected(&h), Some(floor));
            button(&mut h, "2 · Two");
            assert_eq!(selected(&h), Some(start));
            filter(&mut h, "No room to stand");
            button(&mut h, floor);
            filter(&mut h, "All kinds");
            assert_eq!(selected(&h), Some(floor));
            assert!(!h.state().session.unsaved());
            println!("diagnostics scale={scale} filtered_switch=true latest_explicit_choice=true");
        }
    }
}
