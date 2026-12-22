//! Dialog buttons act only on a press and release that both happen on them, in the same prompt.

use super::*;
use bdrpg::project::MapId;
use egui::accesskit::Role;
use egui::{Event, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

fn harness(root: &Path) -> (Harness<'static, Editor>, MapId) {
    let mut editor = crate::shortcuts::tests::editor(root);
    let crypt = editor.session.add_map("Crypt").unwrap();
    // An unsaved edit, so a close request asks first.
    editor.session.begin_stroke((0.5, 0.5));
    assert!(editor.session.finish_stroke().unwrap());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1366., 768.))
        // A held press stays a click only for 0.8 s.
        .with_step_dt(1. / 60.)
        .build_ui_state(
            |ui, editor| {
                crate::shortcuts::route(ui.ctx(), editor);
                crate::workspace::show(ui, editor);
                show(ui.ctx(), editor, None);
            },
            editor,
        );
    h.run();
    (h, crypt)
}

fn pointer(h: &mut Harness<'_, Editor>, pos: Pos2, pressed: bool) {
    h.input_mut().events.extend([
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        },
    ]);
    h.run();
}

fn button(h: &Harness<'_, Editor>, label: &str) -> egui::Rect {
    h.get_by_role_and_label(Role::Button, label).rect()
}

fn has_map(h: &Harness<'_, Editor>, id: MapId) -> bool {
    h.state().session.project().maps().contains_key(&id)
}

#[test]
fn delete_map_needs_the_press_and_the_release_on_delete() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, crypt) = harness(root.path());
    h.state_mut().ask(Dialog::Delete(crypt));
    h.run();
    let delete = button(&h, "Delete");
    let text = h
        .get_by_label_contains("you can't undo it")
        .rect()
        .left_center()
        + egui::vec2(4., 0.);

    // One slow frame: a click on the prompt's text, then the pointer moves over Delete.
    h.input_mut().events.extend([
        Event::PointerMoved(text),
        Event::PointerButton {
            pos: text,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
        Event::PointerButton {
            pos: text,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        },
        Event::PointerMoved(delete.center()),
    ]);
    h.run();
    assert!(has_map(&h, crypt), "a click on the text deleted the map");
    assert!(matches!(h.state().dialog, Some(Dialog::Delete(_))));

    // A press just outside Delete, released just inside it in a later frame.
    let cancel = button(&h, "Cancel");
    let y = delete.center().y;
    for (press, release) in [
        (delete.left() - 2., delete.left() + 2.),
        (delete.right() + 2., delete.right() - 2.),
        ((delete.right() + cancel.left()) / 2., delete.right() - 2.),
    ] {
        pointer(&mut h, egui::pos2(press, y), true);
        pointer(&mut h, egui::pos2(release, y), false);
        assert!(has_map(&h, crypt), "a press at x {press} deleted the map");
        // The same, with the pointer already over Delete when the press's frame is drawn,
        // so egui aims the press at Delete.
        let (press, release) = (egui::pos2(press, y), egui::pos2(release, y));
        h.input_mut().events.extend([
            Event::PointerMoved(press),
            Event::PointerButton {
                pos: press,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
            Event::PointerMoved(release),
        ]);
        h.run();
        pointer(&mut h, release, false);
        assert!(has_map(&h, crypt), "a press at {press:?} deleted the map");
        assert!(matches!(h.state().dialog, Some(Dialog::Delete(_))));
    }

    // A press and release on Delete still deletes.
    let delete = button(&h, "Delete");
    pointer(&mut h, delete.center(), true);
    pointer(&mut h, delete.center(), false);
    assert!(!has_map(&h, crypt));
    assert!(h.state().dialog.is_none());
}

#[test]
fn a_close_request_while_cancel_is_held_never_acts_on_the_next_prompt() {
    // Cancel is the third button of the unsaved prompt and the second of Delete map,
    // where the unsaved prompt has Discard.
    for first in ["unsaved", "delete"] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, crypt) = harness(root.path());
        let other = root.path().join("other");
        h.state_mut().ask(match first {
            "unsaved" => Dialog::Unsaved(After::Open(other)),
            _ => Dialog::Delete(crypt),
        });
        h.run();
        let cancel = button(&h, "Cancel").center();
        pointer(&mut h, cancel, true);
        // What guard_close does with a window close request.
        request(h.state_mut(), After::Quit);
        h.run();
        pointer(&mut h, cancel, false);
        assert!(
            !h.state().quit,
            "{first}: the held press discarded and quit"
        );
        assert!(h.state().session.unsaved(), "{first}");
        assert!(has_map(&h, crypt), "{first}");
        assert!(
            matches!(h.state().dialog, Some(Dialog::Unsaved(After::Quit))),
            "{first}: the held press closed the quit prompt"
        );

        // The quit prompt's own buttons still work.
        let cancel = button(&h, "Cancel").center();
        pointer(&mut h, cancel, true);
        pointer(&mut h, cancel, false);
        assert!(h.state().dialog.is_none(), "{first}");
        assert!(!h.state().quit, "{first}");
    }
}

#[test]
fn a_press_outside_held_while_the_prompt_changes_never_closes_the_next_prompt() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _) = harness(root.path());
    h.state_mut()
        .ask(Dialog::Unsaved(After::Open(root.path().join("other"))));
    h.run();
    // The backdrop, outside the prompt.
    let outside = egui::pos2(20., 740.);
    pointer(&mut h, outside, true);
    request(h.state_mut(), After::Quit);
    h.run();
    pointer(&mut h, outside, false);
    assert!(matches!(
        h.state().dialog,
        Some(Dialog::Unsaved(After::Quit))
    ));

    // A click outside the quit prompt still cancels it.
    pointer(&mut h, outside, true);
    pointer(&mut h, outside, false);
    assert!(h.state().dialog.is_none());
    assert!(!h.state().quit);
}

#[test]
fn keyboard_still_presses_a_guarded_dialog_button() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, crypt) = harness(root.path());
    h.state_mut().ask(Dialog::Unsaved(After::Quit));
    h.run();
    h.get_by_role_and_label(Role::Button, "Cancel").focus();
    h.run();
    h.key_press(egui::Key::Space);
    h.run();
    assert!(
        h.state().dialog.is_none(),
        "Space on Cancel left the prompt open"
    );
    assert!(!h.state().quit);

    h.state_mut().ask(Dialog::Delete(crypt));
    h.run();
    h.get_by_role_and_label(Role::Button, "Delete").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(!has_map(&h, crypt), "Enter on Delete did nothing");
}

#[test]
fn a_click_elsewhere_in_a_slow_frame_never_presses_a_shortcuts_button() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _) = harness(root.path());
    let draft = h.state().keymap.edit();
    h.state_mut().ask(Dialog::Shortcuts(draft));
    h.run();
    let heading = h.get_by_label("Shortcuts").rect().center();
    let undo = format!(
        "Undo {}",
        h.state().keymap.hint(crate::shortcuts::Action::Undo)
    );
    let undo = button(&h, &undo).center();
    let cancel = button(&h, "Cancel").center();
    for (label, target) in [("Cancel", cancel), ("Undo", undo)] {
        h.input_mut().events.extend([
            Event::PointerMoved(heading),
            Event::PointerButton {
                pos: heading,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
            Event::PointerButton {
                pos: heading,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            },
            Event::PointerMoved(target),
        ]);
        h.run();
        assert!(
            matches!(h.state().dialog, Some(Dialog::Shortcuts(_))),
            "{label}: the Shortcuts dialog closed"
        );
        assert!(
            h.query_by_label_contains("Press a key").is_none(),
            "{label}: recording started"
        );
    }
    pointer(&mut h, cancel, true);
    pointer(&mut h, cancel, false);
    assert!(h.state().dialog.is_none());
}

#[test]
fn save_shortcuts_is_offered_after_a_load_change_and_clears_its_notice() {
    use egui_kittest::kittest::NodeT;
    use std::fs;
    for old in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("config/bdrpg");
        fs::create_dir_all(&dir).unwrap();
        if old {
            fs::write(dir.join("shortcuts.conf"), "Floor=F\nWall=W\n").unwrap();
        }
        let (mut h, _) = harness(root.path());
        assert_eq!(h.state().message.is_some(), old);
        let draft = h.state().keymap.edit();
        h.state_mut().ask(Dialog::Shortcuts(draft));
        h.run();
        let disabled = h
            .get_by_role_and_label(Role::Button, "Save shortcuts")
            .accesskit_node()
            .is_disabled();
        assert_eq!(disabled, !old, "old file: {old}");
        if old {
            let save = button(&h, "Save shortcuts").center();
            pointer(&mut h, save, true);
            pointer(&mut h, save, false);
            assert!(h.state().dialog.is_none());
            assert!(h.state().message.is_none());
            let saved = fs::read_to_string(dir.join("shortcuts.conf")).unwrap();
            assert!(saved.contains("Floor=Ctrl+F\n") && saved.contains("Wall=Ctrl+W\n"));
            assert!(dir.join("shortcuts.format").is_file());
        }
    }
}
