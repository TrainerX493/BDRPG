// Append to desktop/src/workspace.rs in a disposable copy, then run the release desktop
// unit tests with filter whole49_r1b --test-threads=1 --nocapture, no extra features.
#[cfg(test)]
mod whole49_r1b {
    use super::*;
    use crate::{inspect::Target, Keymap};
    use bdrpg::{dungeon::NodeId, project::Project};
    use egui::{accesskit::Role, Event, Modifiers, PointerButton, Pos2};
    use egui_kittest::{kittest::Queryable, Harness};
    type App = Harness<'static, Editor>;
    fn project(scale: f32, fixture: bool, root: &tempfile::TempDir) -> App {
        let mut p = Project::default();
        for name in ["Left", "Middle", "Right"] {
            p.add_map(
                name.into(),
                if fixture {
                    crate::diagnoses::fixture()
                } else {
                    Default::default()
                },
            )
            .unwrap();
        }
        p.save(root.path()).unwrap();
        let mut h = Harness::builder()
            .with_pixels_per_point(scale)
            .with_size(vec2(1366., 768.) / scale)
            .with_step_dt(1. / 60.)
            .with_max_steps(64)
            .build_ui_state(
                |ui, e| {
                    crate::shortcuts::route(ui.ctx(), e);
                    super::show(ui, e);
                },
                Editor::new(
                    Session::open(root.path(), None).unwrap(),
                    Keymap::for_capture(),
                    None,
                    None,
                ),
            );
        h.run();
        h
    }
    fn p(h: &App, s: &str) -> Pos2 {
        h.get_by_role_and_label(Role::Button, s).rect().center()
    }
    fn action(h: &mut App, s: &str) {
        h.get_by_role_and_label(Role::Button, s).click();
        h.run();
    }
    fn press(h: &mut App, p: Pos2, pressed: bool) {
        h.input_mut().events.push(Event::PointerButton {
            pos: p,
            pressed,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        });
    }
    fn click(h: &mut App, p: Pos2) -> f64 {
        h.input_mut().events.push(Event::PointerMoved(p));
        press(h, p, true);
        press(h, p, false);
        h.step();
        h.ctx.input(|i| i.time)
    }
    fn activate(h: &mut App, label: &str) {
        h.get_by_role_and_label(Role::Button, label).focus();
        h.run();
        h.key_press(Key::Enter);
        h.run();
    }
    fn state(h: &App) -> (u64, u64) {
        (h.state().session.map_id().0, h.state().selected.0)
    }
    fn selected(h: &App) -> Option<&str> {
        h.state()
            .canvas
            .diagnostics
            .selected()
            .map(|d| d.label.as_str())
    }
    #[test]
    fn unrelated_click_does_not_extend_a_double_click() {
        let mut wrong = 0;
        for scale in [1., 1.5] {
            for unrelated in [false, true] {
                for steps in [10, 24, 42] {
                    let root = tempfile::tempdir().unwrap();
                    let mut h = project(scale, false, &root);
                    let b = p(&h, "2  Middle");
                    let c = p(&h, "3  Right");
                    assert!(c.distance(b) > 15.);
                    let mut t0 = 0.;
                    if unrelated {
                        t0 = click(&mut h, c);
                        assert_eq!(state(&h), (1, 3));
                    }
                    h.run_steps(4);
                    let t1 = click(&mut h, b);
                    assert_eq!(state(&h), (1, 2));
                    h.run_steps(steps - 1);
                    let t2 = click(&mut h, b);
                    let max = h.ctx.options(|o| o.input_options.max_double_click_delay);
                    h.run();
                    let open = state(&h).0;
                    let expected = if t2 - t1 < max { 2 } else { 1 };
                    let center = h.state().canvas.drawn.unwrap().0.center();
                    click(&mut h, center);
                    h.run();
                    let edited = h
                        .state()
                        .session
                        .project()
                        .maps()
                        .iter()
                        .filter(|(_, map)| map.can_undo())
                        .map(|(id, _)| id.0)
                        .collect::<Vec<_>>();
                    assert_eq!(edited, vec![open]);
                    println!("pair scale={scale} unrelated={unrelated} preceding_ms={:.1} pair_ms={:.1} threshold_ms={:.1} expected={expected} active={open} next_edit={edited:?}",if unrelated {(t1-t0)*1000.}else{0.},(t2-t1)*1000.,max*1000.);
                    wrong += usize::from(open != expected);
                }
            }
        }
        assert_eq!(
            wrong, 0,
            "a prior unrelated click must not open a map after two slow clicks"
        );
    }
    #[test]
    fn split_press_across_adjacent_rows() {
        let mut wrong = 0;
        for scale in [1., 1.5] {
            for offset in [-4., 0.] {
                for batch in [false, true] {
                    let root = tempfile::tempdir().unwrap();
                    let mut h = project(scale, false, &root);
                    let a = h.get_by_label("2  Middle").rect();
                    let b = h.get_by_label("3  Right").rect();
                    let end = b.center_top() + vec2(0., 0.5);
                    let start = if offset == 0. {
                        end
                    } else {
                        a.center_bottom() - vec2(0., 0.5)
                    };
                    h.hover_at(start);
                    h.step();
                    press(&mut h, start, true);
                    h.step();
                    h.input_mut().events.push(Event::PointerMoved(end));
                    press(&mut h, end, false);
                    if !batch {
                        h.step();
                    }
                    click(&mut h, end);
                    h.run();
                    println!(
                        "split scale={scale} distance={} batch={batch} active={} inspected={}",
                        start.distance(end),
                        state(&h).0,
                        state(&h).1
                    );
                    if offset == 0. {
                        assert_eq!(state(&h).0, 3);
                    } else {
                        wrong += usize::from(state(&h).0 != 1);
                    }
                }
            }
        }
        assert_eq!(wrong, 0, "two complete same-row clicks required");
    }
    #[test]
    fn enter_focus_and_close_keyboard() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = project(scale, false, &root);
            action(&mut h, "2  Middle");
            assert_eq!(state(&h), (1, 2));
            let focused = h.get_by_label("2  Middle").is_focused();
            h.key_press(Key::Enter);
            h.run();
            println!(
                "mouse-then-enter scale={scale} focused={focused} open={}",
                state(&h).0
            );
            activate(&mut h, "2  Middle");
            assert_eq!(state(&h), (2, 2));
            activate(&mut h, "1 · Left");
            assert_eq!(state(&h).0, 1);
            let center = h.state().canvas.drawn.unwrap().0.center();
            click(&mut h, center);
            h.run();
            assert!(h.state().session.unsaved());
            activate(&mut h, "×");
            assert!(h.query_by_label("2 · Middle").is_none());
            let ctrl = Modifiers::COMMAND | Modifiers::CTRL;
            h.key_press_modifiers(ctrl, Key::S);
            h.run();
            assert!(!h.state().session.unsaved());
            h.key_press_modifiers(ctrl, Key::Z);
            h.run();
            assert_eq!(h.state().session.revision(), 0);
            h.key_press_modifiers(ctrl, Key::Y);
            h.run();
            assert_eq!(h.state().session.revision(), 1);
            println!("keyboard-close scale={scale} save_undo_redo=true");
        }
    }
    #[test]
    fn inspected_row_when_reopening() {
        for scale in [1., 1.5] {
            for route in ["tab", "enter", "pair"] {
                let root = tempfile::tempdir().unwrap();
                let mut h = project(scale, false, &root);
                action(&mut h, "3  Right");
                h.run_steps(40);
                let b = p(&h, "2  Middle");
                click(&mut h, b);
                h.run_steps(5);
                click(&mut h, b);
                h.run();
                assert_eq!(state(&h), (2, 2));
                h.run_steps(40);
                match route {
                    "tab" => action(&mut h, "1 · Left"),
                    "enter" => activate(&mut h, "1  Left"),
                    _ => {
                        let a = p(&h, "1  Left");
                        click(&mut h, a);
                        h.run_steps(5);
                        click(&mut h, a);
                        h.run();
                    }
                }
                println!(
                    "inspected scale={scale} return={route} active={} inspected={}",
                    state(&h).0,
                    state(&h).1
                );
                if route == "tab" {
                    assert_eq!(state(&h), (1, 3));
                }
                assert_eq!(state(&h).0, 1);
                assert!(!h.state().session.unsaved());
            }
        }
    }
    fn related(h: &mut App, row: &str, target: u64) {
        h.get_by_role_and_label(Role::Button, row).click_secondary();
        h.run();
        action(h, &format!("Inspect Tile Space #{target}"));
        assert_eq!(selected(h), Some(row));
        assert_eq!(
            h.state().canvas.inspection.current(&h.state().session),
            Some(Target::Tile(NodeId(target)))
        );
    }
    fn filter(h: &mut App, label: &str) {
        h.get_by_role(Role::ComboBox).click();
        h.run();
        h.get_by_label(label).click();
        h.run();
    }
    #[test]
    fn repeated_link_and_stale_choice() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = project(scale, true, &root);
            let (fwd, rev) = ("Blocked #21 to #22", "Blocked #22 to #21");
            activate(&mut h, "2  Middle");
            related(&mut h, fwd, 22);
            action(&mut h, "1 · Left");
            related(&mut h, rev, 21);
            for _ in 0..3 {
                action(&mut h, "2 · Middle");
                assert_eq!(selected(&h), Some(fwd));
                action(&mut h, "1 · Left");
                assert_eq!(selected(&h), Some(rev));
            }
            let s = &mut h.state_mut().session;
            s.tool = Tool::Clear;
            s.begin_stroke((0.99, 1.5));
            assert!(s.finish_stroke().unwrap());
            h.run();
            assert_eq!(selected(&h), None);
            action(&mut h, "2 · Middle");
            assert_eq!(selected(&h), Some(fwd));
            action(&mut h, "1 · Left");
            assert_eq!(selected(&h), None);
            assert!(h.state_mut().session.undo());
            h.run();
            assert_eq!(selected(&h), Some(fwd));
            action(&mut h, "2 · Middle");
            assert_eq!(selected(&h), Some(fwd));
            assert!(h.state_mut().session.set_start(NodeId(999)).is_err());
            h.run();
            assert_eq!(selected(&h), Some(fwd));
            println!("directed scale={scale} repeated_map_ids=true stale_cleared=true rejection_safe=true");
        }
    }
    #[test]
    fn filtering_an_object_with_two_problems() {
        let mut wrong = 0;
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut h = project(scale, true, &root);
            activate(&mut h, "2  Middle");
            let start = "Start blocked · #11";
            related(&mut h, start, 11);
            filter(&mut h, "No room to stand");
            let other = selected(&h).map(str::to_owned);
            filter(&mut h, "All kinds");
            let all = selected(&h).map(str::to_owned);
            action(&mut h, "1 · Left");
            action(&mut h, "2 · Middle");
            let after = selected(&h).map(str::to_owned);
            println!("filter scale={scale} initial={start} filtered={other:?} all={all:?} returned={after:?}");
            wrong += usize::from(all != after);
        }
        assert_eq!(
            wrong, 0,
            "switching tabs must not change selected visible problem"
        );
    }
}
