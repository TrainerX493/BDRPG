// Append to workspace.rs in a disposable source copy.
// cargo test --manifest-path desktop/Cargo.toml --release --locked --offline -- whole49_naming --test-threads=1 --nocapture
#[cfg(test)]
mod whole49_naming {
    use super::*;
    use crate::Keymap;
    use bdrpg::project::Project;
    use egui::{accesskit::Role, Event, Modifiers, PointerButton};
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn edit_name_then_choose_another_map() {
        for scale in [1., 1.5] {
            for enter in [true, false] {
                for source in ["new", "rename"] {
                    let root = tempfile::tempdir().unwrap();
                    let mut p = Project::default();
                    for name in ["One", "Two", "Three"] {
                        p.add_map(name.into(), Default::default()).unwrap();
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
                    let id = if source == "new" {
                        h.get_by_role_and_label(Role::Button, "+").click();
                        4
                    } else {
                        h.get_by_role_and_label(Role::Button, "1  One")
                            .click_secondary();
                        h.run();
                        h.get_by_role_and_label(Role::Button, "Rename").click();
                        1
                    };
                    h.run();
                    h.get_by_role(Role::TextInput).type_text("Courtyard");
                    h.run();
                    if enter {
                        h.key_press(Key::Enter);
                        h.run();
                    }
                    h.run_steps(45);
                    assert_eq!(h.state().session.map_id(), MapId(id));
                    let pos = h
                        .get_by_role_and_label(Role::Button, "2  Two")
                        .rect()
                        .center();
                    h.hover_at(pos);
                    h.run_steps(6);
                    let mut seen = vec![];
                    for _ in 0..3 {
                        for pressed in [true, false] {
                            h.input_mut().events.push(Event::PointerButton {
                                pos,
                                button: PointerButton::Primary,
                                pressed,
                                modifiers: Modifiers::NONE,
                            });
                            h.run_steps(5);
                        }
                        let e = h.state();
                        seen.push((e.session.map_id().0, e.selected.0));
                        assert!(e.renaming.is_none());
                        assert_eq!(&e.session.project().maps()[&MapId(id)].name, "Courtyard");
                    }
                    println!("choose scale={scale} source={source} enter={enter} clicks_1_2_3_active_inspected={seen:?}");
                    if enter {
                        assert_eq!(&seen[..2], &[(id, 2), (2, 2)]);
                    }
                }
            }
        }
    }
}
