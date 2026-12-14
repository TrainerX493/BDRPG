// Append to desktop/src/workspace.rs in disposable copies of master and #49.
// Run cargo test --manifest-path desktop/Cargo.toml --release --locked --offline -- whole49_controls --nocapture --test-threads=1
#[cfg(test)]
mod whole49_controls {
    use super::*;
    use crate::{inspect::Target, Keymap};
    use bdrpg::{
        dungeon::{Dungeon, NodeId},
        project::Project,
    };
    use egui::{accesskit::Role, pos2, Modifiers, PointerButton, Pos2};
    use egui_kittest::{kittest::Queryable, Harness};
    type App = Harness<'static, Editor>;
    fn build(e: Editor, scale: f32) -> App {
        let mut h = Harness::builder()
            .with_size(vec2(1366., 768.) / scale)
            .with_pixels_per_point(scale)
            .with_step_dt(1. / 60.)
            .with_max_steps(64)
            .build_ui_state(
                |ui, e| {
                    crate::shortcuts::route(ui.ctx(), e);
                    crate::workspace::show(ui, e);
                },
                e,
            );
        h.run();
        h
    }
    fn simple(root: &tempfile::TempDir, scale: f32) -> App {
        let mut e = crate::shortcuts::tests::editor(root.path());
        e.session.add_map("Near").unwrap();
        e.session.add_map("Far").unwrap();
        e.session.save().unwrap();
        build(e, scale)
    }
    fn click(h: &mut App, pos: Pos2) {
        h.hover_at(pos);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            });
        }
        h.run_steps(3);
    }
    fn dbl(h: &mut App, label: &str) {
        h.run_steps(45);
        let p = h.get_by_role_and_label(Role::Button, label).rect().center();
        click(h, p);
        click(h, p);
        h.run();
    }
    fn key_open(h: &mut App, label: &str) {
        for _ in 0..80 {
            if h.get_by_role_and_label(Role::Button, label).is_focused() {
                h.key_press(Key::Enter);
                h.run();
                return;
            }
            h.key_press(Key::Tab);
            h.run();
        }
        panic!("tab traversal failed {label}");
    }
    fn shortcut(h: &mut App, key: Key) {
        h.key_press_modifiers(Modifiers::COMMAND | Modifiers::CTRL, key);
        h.run();
    }
    #[test]
    fn classify_clicks() {
        for scale in [1., 1.5] {
            for scenario in [
                "same",
                "different-centres",
                "different-edges",
                "different-edges-slow",
            ] {
                let root = tempfile::tempdir().unwrap();
                let mut h = simple(&root, scale);
                let a = h.get_by_role_and_label(Role::Button, "2  Near").rect();
                let b = h.get_by_role_and_label(Role::Button, "3  Far").rect();
                let (first, second) = match scenario {
                    "same" => (a.center(), a.center()),
                    "different-centres" => (a.center(), b.center()),
                    _ => (
                        pos2(a.center().x, a.bottom() - 0.5),
                        pos2(b.center().x, b.top() + 0.5),
                    ),
                };
                click(&mut h, first);
                assert_eq!(h.state().session.map_id(), MapId(1));
                assert_eq!(h.state().selected, MapId(2));
                if scenario.ends_with("slow") {
                    h.run_steps(45);
                }
                click(&mut h, second);
                println!("classification scale={scale} case={scenario} distance={} active={} inspected={}",
                   first.distance(second),h.state().session.map_id().0,h.state().selected.0);
                if scenario == "same" {
                    assert_eq!(h.state().session.map_id(), MapId(2));
                } else if scenario != "different-edges" {
                    assert_eq!(h.state().session.map_id(), MapId(1));
                    assert_eq!(h.state().selected, MapId(3));
                }
            }
        }
    }
    #[test]
    fn keyboard() {
        for scale in [1., 1.5] {
            for action in ["mouse-list", "key-list", "key-tab"] {
                let root = tempfile::tempdir().unwrap();
                let mut h = simple(&root, scale);
                let center = h.state().canvas.drawn.unwrap().0.center();
                click(&mut h, center);
                dbl(&mut h, "2  Near");
                assert_eq!(h.state().session.map_id(), MapId(2));
                if action == "key-tab"
                    && h.query_by_role_and_label(Role::Button, "1 · Map 1")
                        .is_none()
                {
                    continue;
                }
                match action {
                    "mouse-list" => dbl(&mut h, "1  Map 1"),
                    "key-list" => key_open(&mut h, "1  Map 1"),
                    _ => key_open(&mut h, "1 · Map 1"),
                }
                assert_eq!(h.state().session.map_id(), MapId(1));
                assert!(h.state().session.can_undo() && h.state().session.unsaved());
                assert_eq!(h.state().session.revision(), 1);
                let focused = h.ctx.egui_wants_keyboard_input();
                let editing = h.ctx.text_edit_focused();
                shortcut(&mut h, Key::S);
                let saved = !h.state().session.unsaved();
                shortcut(&mut h, Key::Z);
                let undone = h.state().session.revision() == 0;
                h.key_press(Key::Escape);
                h.run();
                if !undone {
                    shortcut(&mut h, Key::Z);
                }
                println!("keyboard scale={scale} action={action} focused={focused} text={editing} saved={saved} undone={undone} after_esc={}",h.state().session.revision());
                assert_eq!(h.state().session.revision(), 0);
                assert!(h.state().session.can_redo());
                if action == "mouse-list" {
                    assert!(saved && undone);
                }
            }
        }
    }
    #[test]
    fn related() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut p = Project::default();
            p.add_map("Abbey".into(), crate::diagnoses::fixture())
                .unwrap();
            p.add_map("Empty".into(), Dungeon::default()).unwrap();
            p.save(root.path()).unwrap();
            let e = Editor::new(
                Session::open(root.path(), None).unwrap(),
                Keymap::for_capture(),
                None,
                None,
            );
            let mut h = build(e, scale);
            let forward = "Blocked #21 to #22";
            h.get_by_role_and_label(Role::Button, forward)
                .click_secondary();
            h.run();
            h.get_by_label("Inspect Tile Space #22").click();
            h.run();
            let target = Some(Target::Tile(NodeId(22)));
            assert_eq!(
                h.state().canvas.inspection.current(&h.state().session),
                target
            );
            assert_eq!(
                h.state().canvas.diagnostics.selected().unwrap().label,
                forward
            );
            h.get_by_label("Map List").click();
            h.run();
            h.get_by_label("Outliner").click();
            h.run();
            assert_eq!(
                h.state().canvas.inspection.current(&h.state().session),
                target
            );
            let after = h
                .state()
                .canvas
                .diagnostics
                .selected()
                .map(|r| r.label.as_str());
            println!(
                "panel-only scale={scale} before={forward:?} after={after:?} target={target:?}"
            );
            assert!(!h.state().session.unsaved());
        }
    }
}
