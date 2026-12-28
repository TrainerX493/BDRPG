//! Keys for the Preview controls (#327).
use super::*;
use crate::preview::panel::camera_height::CameraHeight;
use crate::preview::panel::look_preferences::LookMode;
use crate::shortcuts::Keymap;
use bevy_egui::egui::{Event, Modifiers};
use editor_model::Tool;

/// Start #8 with #10 selected in Outliner.
fn selected(root: &Path) -> Editor {
    let mut e = corridor(root, Some(NodeId(8)));
    select(&mut e, Some(10));
    e
}

fn select(e: &mut Editor, tile: Option<u64>) {
    e.inventory = Some(Default::default());
    let map = e.session.map_id();
    if let Some(id) = tile {
        e.canvas.inspection.select(map, Target::Tile(NodeId(id)));
    }
}

/// Playing or paused, Tile Space, facing and revision; `None` while stopped.
type State = Option<(bool, u64, Side, u64)>;

fn state(h: &Harness<'_, Editor>) -> State {
    let walk = h.state().play.walk.as_ref()?;
    let Player { node, facing } = walk.player;
    Some((!walk.paused, node.0, facing, walk.revision))
}

fn tap(h: &mut Harness<'_, Editor>, key: Key) {
    chord(h, Modifiers::NONE, key);
}

fn chord(h: &mut Harness<'_, Editor>, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

/// A quick press and release of each key, all in one update.
fn batch(h: &mut Harness<'_, Editor>, keys: &[Key]) {
    for &key in keys {
        for pressed in [true, false] {
            h.input_mut().events.push(Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            });
        }
    }
    h.run();
}

/// The whole editor, with its dialogs.
fn with_dialogs(editor: Editor) -> Harness<'static, Editor> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280., 720.))
        .with_step_dt(1. / 30.)
        .with_max_steps(50)
        .build_ui_state(
            |ui, editor| {
                crate::shortcuts::route(ui.ctx(), editor);
                crate::workspace::show(ui, editor);
                crate::dialogs::show(ui.ctx(), editor, None, false);
            },
            editor,
        );
    h.run();
    h
}

fn open_shortcuts(h: &mut Harness<'_, Editor>) {
    let draft = h.state().keymap.edit();
    h.state_mut().ask(crate::dialogs::Dialog::Shortcuts(draft));
    h.run();
}

/// Keys for the controls that start without one.
const BLANKS: &str = "Preview stop=F8\nPreview teleport=F10\nPreview lower camera=L\n\
                      Preview next free-look=N\nPreview next speed=G\n";

fn with_keys(e: &mut Editor, file: &str) -> tempfile::TempDir {
    let config = tempfile::tempdir().unwrap();
    let path = config.path().join("shortcuts.conf");
    std::fs::write(&path, file).unwrap();
    e.keymap = Keymap::from_path(Ok(path), e.session.directory());
    config
}

#[test]
fn each_key_leaves_the_same_walk_as_its_button() {
    let roots = [tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap()];
    let mut mouse = harness(selected(roots[0].path()));
    let mut e = selected(roots[1].path());
    let _config = with_keys(&mut e, BLANKS);
    let mut keys = harness(e);
    let (none, shift) = (Modifiers::NONE, Modifiers::SHIFT);
    let north = |playing, node, revision| Some((playing, node, Side::North, revision));
    for (label, modifiers, key, expected) in [
        ("Play", none, Key::Space, north(true, 8, 0)),
        ("Pause", none, Key::Space, north(false, 8, 0)),
        ("Teleport", none, Key::F10, north(false, 10, 0)),
        ("Resume", none, Key::Space, north(true, 10, 0)),
        ("Stop", none, Key::F8, None),
        ("Play here", shift, Key::Space, north(true, 10, 0)),
        ("Reload", none, Key::R, north(true, 10, 1)),
        ("Pause", none, Key::Space, north(false, 10, 1)),
        // Reload plays, even from Pause.
        ("Reload", none, Key::Slash, north(true, 10, 2)),
        ("Stop", none, Key::F8, None),
    ] {
        if label == "Reload" {
            for h in [&mut mouse, &mut keys] {
                let s = &mut h.state_mut().session;
                let x = i64::try_from(s.revision()).unwrap();
                stroke(s, Tool::Floor, (3 + x, 0));
                h.run();
            }
        }
        assert!(!mouse.get_by_label(label).accesskit_node().is_disabled());
        mouse.get_by_label(label).click();
        mouse.run();
        chord(&mut keys, modifiers, key);
        assert_eq!(state(&mouse), expected, "{label} button");
        assert_eq!(state(&keys), expected, "{label} key");
        for h in [&mouse, &keys] {
            let e = h.state();
            assert_eq!(
                e.canvas.inspection.current(&e.session),
                Some(Target::Tile(NodeId(10)))
            );
            assert_eq!(e.session.map().dungeon().start(), Some(NodeId(8)));
        }
    }
}

#[test]
fn a_refused_reload_by_key_explains_itself_like_the_button() {
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    tap(&mut h, Key::Space);
    stroke(&mut h.state_mut().session, Tool::Erase, (3, 2));
    h.run();
    // The walk stays as it was, playing or paused.
    for playing in [true, false] {
        tap(&mut h, Key::Slash);
        assert_eq!(state(&h), Some((playing, 8, Side::North, 0)));
        let e = h.state();
        assert_eq!(e.play.refusal(&e.session), Some("Tile Space #8 Removed."));
        h.get_by_label("Kept r0");
        tap(&mut h, Key::Space);
    }
}

#[test]
fn a_disabled_or_missing_control_ignores_its_key() {
    let keys = format!("{BLANKS}Preview play here=J\n");
    // No Start and nothing selected: neither launch button is enabled.
    let root = tempfile::tempdir().unwrap();
    let mut e = corridor(root.path(), None);
    let _config = with_keys(&mut e, &keys);
    let mut h = harness(e);
    for key in [Key::Space, Key::J, Key::R, Key::Slash, Key::F8, Key::F10] {
        tap(&mut h, key);
        assert_eq!(state(&h), None, "{key:?}");
    }
    // Play here follows the Outliner's selection, and Map List hides it.
    select(h.state_mut(), Some(10));
    h.state_mut().inventory = None;
    tap(&mut h, Key::J);
    assert_eq!(state(&h), None);

    let root = tempfile::tempdir().unwrap();
    let mut e = corridor(root.path(), Some(NodeId(8)));
    let _config = with_keys(&mut e, &format!("{keys}Preview play=K\n"));
    let mut h = harness(e);
    tap(&mut h, Key::K);
    let playing = state(&h);
    assert!(playing.is_some());
    // Playing: no Play, Play here, Reload (the map is unchanged) or Teleport.
    select(h.state_mut(), Some(10));
    for key in [Key::K, Key::J, Key::R, Key::Slash, Key::F10] {
        tap(&mut h, key);
        assert_eq!(state(&h), playing, "{key:?}");
    }
    // Paused with no target: Teleport stays disabled.
    tap(&mut h, Key::Space);
    h.state_mut().inventory = None;
    let paused = state(&h);
    tap(&mut h, Key::F10);
    assert_eq!(state(&h), paused);
    // A hidden dock has no controls.
    h.state_mut().right_open = false;
    h.run();
    for key in [Key::Space, Key::F8, Key::L, Key::N, Key::G] {
        tap(&mut h, key);
    }
    assert_eq!(state(&h), paused);
    let play = &h.state().play;
    assert!(play.camera_height == CameraHeight::High && play.speed == 1.);
    assert_eq!(play.look_preferences.settings.mode, LookMode::Limited);
}

#[test]
fn preview_keys_wait_for_text_fields_dialogs_menus_strokes_and_the_palette() {
    let root = tempfile::tempdir().unwrap();
    let mut e = selected(root.path());
    // Letters are the riskiest keys to type.
    let _config = with_keys(&mut e, "Preview play=J\nPreview lower camera=L\n");
    let mut h = with_dialogs(e);
    let find = egui::accesskit::Role::TextInput;
    h.get_by_role(find).focus();
    h.run();
    h.event(Event::Text("j".into()));
    for key in [Key::J, Key::Space, Key::L] {
        tap(&mut h, key);
    }
    assert_eq!(state(&h), None);
    assert_eq!(h.state().play.camera_height, CameraHeight::High);
    tap(&mut h, Key::Escape);
    assert!(!h.ctx.egui_wants_keyboard_input());

    open_shortcuts(&mut h);
    tap(&mut h, Key::J);
    assert_eq!(state(&h), None);
    tap(&mut h, Key::Escape);
    assert!(h.state().dialog.is_none());

    h.get_by_label("View").click();
    h.run();
    tap(&mut h, Key::J);
    assert_eq!(state(&h), None);
    tap(&mut h, Key::Escape);

    tap(&mut h, Key::P);
    assert!(h.state().canvas.palette_open());
    tap(&mut h, Key::J);
    assert_eq!(state(&h), None);
    tap(&mut h, Key::Escape);
    assert!(!h.state().canvas.palette_open());

    let session = &mut h.state_mut().session;
    session.tool = Tool::Floor;
    session.begin_stroke((3.5, 0.5));
    tap(&mut h, Key::J);
    assert_eq!(state(&h), None);
    h.state_mut().session.cancel_stroke();
    h.run();

    tap(&mut h, Key::J);
    assert!(state(&h).is_some(), "nothing is in the way now");
}

#[test]
fn rebinding_reload_moves_its_key_and_its_hint() {
    let root = tempfile::tempdir().unwrap();
    let mut e = selected(root.path());
    let config = with_keys(&mut e, "");
    let mut h = with_dialogs(e);
    tap(&mut h, Key::Space);
    stroke(&mut h.state_mut().session, Tool::Floor, (3, 0));
    h.run();
    assert!(visible(&h, "Reload") && visible(&h, "(R or /)"));

    open_shortcuts(&mut h);
    h.get_by_label("Reload R").scroll_to_me();
    h.run();
    h.get_by_label("Reload R").click();
    h.run();
    // Taken by another control, so the dialog keeps asking.
    tap(&mut h, Key::P);
    h.get_by_label("Quick Tool Palette already uses P. Choose another shortcut.");
    tap(&mut h, Key::J);
    h.get_by_label("Reload J");
    h.get_by_label("Save shortcuts").click();
    h.run();
    assert!(h.state().dialog.is_none());
    let saved = std::fs::read_to_string(config.path().join("shortcuts.conf")).unwrap();
    assert!(saved.contains("Preview reload=J\n"), "{saved}");

    // The dialog paused nothing and reloaded nothing.
    assert_eq!(state(&h), Some((true, 8, Side::North, 0)));
    assert!(visible(&h, "(J or /)") && !visible(&h, "(R or /)"));
    let node = h.get_by_label("Reload");
    let shortcut = node.accesskit_node().data().keyboard_shortcut();
    assert_eq!(shortcut, Some("J or /"));
    tap(&mut h, Key::R);
    assert_eq!(state(&h), Some((true, 8, Side::North, 0)));
    tap(&mut h, Key::J);
    assert_eq!(state(&h), Some((true, 8, Side::North, 1)));

    // Clear the other one, and the button names only the key that is left.
    open_shortcuts(&mut h);
    h.get_by_label("Alternate reload /").scroll_to_me();
    h.run();
    h.get_by_label("Alternate reload /").click();
    h.run();
    tap(&mut h, Key::Backspace);
    h.get_by_label("Alternate reload Not set");
    h.get_by_label("Save shortcuts").click();
    h.run();
    let path = config.path().join("shortcuts.conf");
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains("Preview alternate reload=\n"), "{saved}");
    let reopened = Keymap::from_path(Ok(path), h.state().session.directory());
    assert_eq!(reopened.edit_error(), None);
    assert_eq!(
        reopened
            .control_hint(super::super::Command::Reload)
            .as_deref(),
        Some("J")
    );
    stroke(&mut h.state_mut().session, Tool::Floor, (4, 0));
    h.run();
    tap(&mut h, Key::Slash);
    assert_eq!(state(&h), Some((true, 8, Side::North, 1)));
}

#[test]
fn stop_and_teleport_start_blank_and_take_a_key_from_the_dialog() {
    let root = tempfile::tempdir().unwrap();
    let mut e = selected(root.path());
    let _config = with_keys(&mut e, "");
    let mut h = with_dialogs(e);
    tap(&mut h, Key::Space);
    tap(&mut h, Key::Space);
    for label in ["Stop", "Teleport"] {
        let node = h.get_by_label(label);
        assert_eq!(node.accesskit_node().data().keyboard_shortcut(), None);
    }
    open_shortcuts(&mut h);
    for (label, key) in [("Stop", Key::K), ("Teleport", Key::T)] {
        let row = format!("{label} Not set");
        h.get_by_label(&row).scroll_to_me();
        h.run();
        h.get_by_label(&row).click();
        h.run();
        tap(&mut h, key);
    }
    // Only a Preview control can be left blank.
    h.get_by_label("Undo Ctrl+Z").scroll_to_me();
    h.run();
    h.get_by_label("Undo Ctrl+Z").click();
    h.run();
    tap(&mut h, Key::Backspace);
    h.get_by_label("Undo Press a key…");
    tap(&mut h, Key::Escape);
    h.get_by_label("Save shortcuts").click();
    h.run();
    assert!(h.state().dialog.is_none());
    tap(&mut h, Key::T);
    assert_eq!(state(&h), Some((false, 10, Side::North, 0)));
    tap(&mut h, Key::K);
    assert_eq!(state(&h), None);
}

fn copy_corridor(e: &mut Editor) {
    let selection = editor_model::Selection {
        area: editor_model::CellRect::spanning((3, 1), (3, 2)),
        levels: editor_model::Levels::Active,
        filter: Default::default(),
    };
    assert!(e.canvas.selecting.choose(&e.session, selection));
    crate::shortcuts::Action::Copy.run(e);
}

#[test]
fn r_turns_a_copy_being_placed_and_otherwise_reloads_an_edited_map() {
    use crate::shortcuts::Action;
    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    copy_corridor(h.state_mut());
    // Nothing to reload: R turns the copy, as it did before.
    tap(&mut h, Key::R);
    assert_eq!(turns(&h), 1);
    tap(&mut h, Key::Space);
    tap(&mut h, Key::R);
    assert_eq!(turns(&h), 2);
    stroke(&mut h.state_mut().session, Tool::Floor, (5, 0));
    h.run();
    // Placing the copy keeps R, and / still reloads.
    Action::Paste.run(h.state_mut());
    h.run();
    assert!(h.state().canvas.selecting.pasting());
    tap(&mut h, Key::R);
    assert_eq!((turns(&h), state(&h).unwrap().3), (3, 0));
    tap(&mut h, Key::Slash);
    assert_eq!((turns(&h), state(&h).unwrap().3), (3, 1));
    tap(&mut h, Key::Escape);
    assert!(!h.state().canvas.selecting.pasting());
    stroke(&mut h.state_mut().session, Tool::Floor, (6, 0));
    h.run();
    tap(&mut h, Key::R);
    assert_eq!((turns(&h), state(&h).unwrap().3), (3, 2));
}

#[test]
fn preview_keys_work_while_shift_is_down_to_run() {
    let shift = Modifiers::SHIFT;
    let root = tempfile::tempdir().unwrap();
    let mut e = selected(root.path());
    crate::shortcuts::Action::Brush(Tool::Floor).run(&mut e);
    let mut h = harness(e);
    // Stopped, Shift+Space is Play here, and without a selection it doesn't turn into Play.
    chord(&mut h, shift, Key::Space);
    assert_eq!(state(&h), Some((true, 10, Side::North, 0)));
    // Playing, it pauses. Paused, there is no run to hold Shift for.
    chord(&mut h, shift, Key::Space);
    assert_eq!(state(&h).map(|s| s.0), Some(false));
    chord(&mut h, shift, Key::Space);
    assert_eq!(state(&h).map(|s| s.0), Some(false));
    tap(&mut h, Key::Space);
    // A US keyboard sends ? for Shift and /, and others send / with Shift.
    for (revision, key) in [(1, Key::R), (2, Key::Questionmark), (3, Key::Slash)] {
        let x = 3 + i64::try_from(revision).unwrap();
        stroke(&mut h.state_mut().session, Tool::Floor, (x, 0));
        h.run();
        chord(&mut h, shift, key);
        assert_eq!(
            state(&h),
            Some((true, 10, Side::North, revision)),
            "{key:?}"
        );
    }
    // Nothing to reload: Shift+R never turns a copy, and says nothing.
    h.state_mut().message = None;
    chord(&mut h, shift, Key::R);
    assert_eq!(h.state().message, None);

    let root = tempfile::tempdir().unwrap();
    let mut h = harness(corridor(root.path(), Some(NodeId(8))));
    chord(&mut h, shift, Key::Space);
    assert_eq!(state(&h), None);

    // A key of the user's own with Shift keeps its meaning.
    let root = tempfile::tempdir().unwrap();
    let mut e = corridor(root.path(), Some(NodeId(8)));
    let _config = with_keys(&mut e, "Preview lower camera=Shift+R\n");
    let mut h = harness(e);
    tap(&mut h, Key::Space);
    stroke(&mut h.state_mut().session, Tool::Floor, (5, 0));
    h.run();
    chord(&mut h, shift, Key::R);
    assert_eq!(state(&h).unwrap().3, 0);
    assert_eq!(h.state().play.camera_height, CameraHeight::Low);

    // So does one whose control is off screen now: Shift+K never stops the walk.
    let root = tempfile::tempdir().unwrap();
    let mut e = corridor(root.path(), Some(NodeId(8)));
    let keys = "Preview stop=K\nPreview teleport=Shift+K\nPreview resume=1\nPreview pause=1\n";
    let _config = with_keys(&mut e, keys);
    let mut h = harness(e);
    tap(&mut h, Key::Space);
    chord(&mut h, shift, Key::K);
    assert_eq!(state(&h).map(|s| s.0), Some(true));
    // Shift and 1 arrive as !.
    chord(&mut h, shift, Key::Exclamationmark);
    assert_eq!(state(&h).map(|s| s.0), Some(false));
    // Paused, there is no run to hold Shift for, so it doesn't resume.
    chord(&mut h, shift, Key::Exclamationmark);
    assert_eq!(state(&h).map(|s| s.0), Some(false));

    // Play here on the Shift combination doesn't stop the walk either when pressed again.
    let root = tempfile::tempdir().unwrap();
    let mut e = selected(root.path());
    let _config = with_keys(&mut e, "Preview stop=K\nPreview play here=Shift+K\n");
    let mut h = harness(e);
    chord(&mut h, shift, Key::K);
    chord(&mut h, shift, Key::K);
    assert_eq!(state(&h), Some((true, 10, Side::North, 0)));
}

/// A copy of the corridor's two floors, with the walk on and the map edited since.
fn copied_and_edited(root: &Path) -> Harness<'static, Editor> {
    let mut h = harness(corridor(root, Some(NodeId(8))));
    copy_corridor(h.state_mut());
    tap(&mut h, Key::Space);
    stroke(&mut h.state_mut().session, Tool::Floor, (5, 0));
    h.run();
    h
}

fn turns(h: &Harness<'_, Editor>) -> u32 {
    u32::from(h.state().session.orientation().degrees()) / 90
}

#[test]
fn a_control_key_batched_with_another_shortcut_acts_in_order() {
    let keys = |h: &mut Harness<'_, Editor>, presses: &[(Modifiers, Key)]| {
        for &(modifiers, key) in presses {
            for pressed in [true, false] {
                h.input_mut().events.push(Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                });
            }
        }
        h.run();
    };
    let (none, ctrl) = (Modifiers::NONE, Modifiers::COMMAND | Modifiers::CTRL);
    let root = tempfile::tempdir().unwrap();
    let mut h = copied_and_edited(root.path());
    // Paste starts first, so R turns the copy.
    keys(&mut h, &[(ctrl, Key::V), (none, Key::R)]);
    assert!(h.state().canvas.selecting.pasting());
    assert_eq!((turns(&h), state(&h).unwrap().3), (1, 0));
    // A brush ends it first, so R reloads.
    keys(&mut h, &[(ctrl, Key::F), (none, Key::R)]);
    assert_eq!((turns(&h), state(&h).unwrap().3), (1, 1));
    // The palette opens first, so Space waits.
    keys(&mut h, &[(none, Key::P), (none, Key::Space)]);
    assert!(h.state().canvas.palette_open());
    assert_eq!(state(&h).map(|s| s.0), Some(true));
    tap(&mut h, Key::Escape);
    keys(&mut h, &[(ctrl, Key::E), (none, Key::Space)]);
    assert_eq!(h.state().session.tool, Tool::Erase);
    assert_eq!(state(&h).map(|s| s.0), Some(false));
}

#[test]
fn r_does_nothing_while_reload_is_on_offer_but_has_to_wait() {
    let root = tempfile::tempdir().unwrap();
    let mut h = copied_and_edited(root.path());
    let unchanged = |h: &Harness<'_, Editor>, when: &str| {
        assert_eq!((turns(h), state(h).unwrap().3), (0, 0), "{when}");
    };
    let at = h.ctx.content_rect().center();
    let middle = |pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Middle,
        pressed,
        modifiers: Modifiers::NONE,
    };
    h.input_mut()
        .events
        .extend([Event::PointerMoved(at), middle(true)]);
    h.run();
    tap(&mut h, Key::R);
    unchanged(&h, "panning");
    h.input_mut().events.push(middle(false));
    h.run();
    h.get_by_label("View").click();
    h.run();
    tap(&mut h, Key::R);
    unchanged(&h, "a menu is open");
    tap(&mut h, Key::Escape);
    // With the column hidden there is no Reload to wait for.
    h.state_mut().right_open = false;
    h.run();
    tap(&mut h, Key::R);
    assert_eq!((turns(&h), state(&h).unwrap().3), (1, 0));
}

#[test]
fn space_after_a_click_elsewhere_still_plays() {
    let root = tempfile::tempdir().unwrap();
    let mut h = with_dialogs(corridor(root.path(), Some(NodeId(8))));
    for label in [
        "Outliner",
        "Tile Space #10   (3, 1)",
        "Wall Ctrl+W",
        "Rectangle",
        "Pause",
        "Resume",
    ] {
        if label == "Pause" {
            assert!(state(&h).unwrap().0);
        }
        h.get_by_label(label).click();
        h.run();
        let before = state(&h).map(|s| s.0);
        tap(&mut h, Key::Space);
        let after = state(&h).map(|s| s.0);
        assert_eq!(after, Some(before != Some(true)), "after {label}");
        if label != "Pause" && after == Some(false) {
            tap(&mut h, Key::Space);
        }
        if label == "Pause" {
            tap(&mut h, Key::Space);
        }
    }
}

#[test]
fn one_key_can_play_pause_and_resume_but_nothing_else_is_shared() {
    let root = tempfile::tempdir().unwrap();
    let mut e = selected(root.path());
    let _config = with_keys(&mut e, "Preview play here=J\nPreview stop=F8\n");
    let mut h = harness(e);
    for playing in [true, false, true] {
        tap(&mut h, Key::Space);
        assert_eq!(state(&h).map(|s| s.0), Some(playing));
    }
    // Two presses in one update act in order.
    batch(&mut h, &[Key::Space, Key::Space]);
    assert_eq!(state(&h).map(|s| s.0), Some(true));
    batch(&mut h, &[Key::F8, Key::J, Key::Space]);
    assert_eq!(state(&h), Some((false, 10, Side::North, 0)));

    // Each action may be moved off the shared key, or onto it, without a clash.
    for (file, allowed) in [
        ("Preview play=J\nPreview pause=J\nPreview resume=J\n", true),
        ("Preview pause=J\n", true),
        ("Preview reload=R\nTurn copy right=R\n", true),
        ("Preview play=J\nPreview play here=J\n", false),
        ("Preview stop=Space\nPreview play=Space\n", false),
        ("Turn copy right=R\nPreview teleport=R\n", false),
        ("Mirror copy=H\nPreview reload=H\n", false),
        ("Preview forward=J\nPreview resume=J\n", false),
        ("Preview play=Up\nPreview forward=J\n", false),
        ("Undo=\n", false),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut e = corridor(root.path(), None);
        let _config = with_keys(&mut e, file);
        assert_eq!(e.keymap.edit_error().is_none(), allowed, "{file}");
    }
}

#[test]
fn preview_keys_wait_while_a_height_is_typed() {
    for paused in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut e = corridor(root.path(), Some(NodeId(8)));
        let _config = with_keys(&mut e, "Preview lower camera=4\nPreview stop=0\n");
        let mut h = harness(e);
        tap(&mut h, Key::Space);
        if paused {
            tap(&mut h, Key::Space);
        }
        // Reload is on screen, so R and / have something to do too.
        stroke(&mut h.state_mut().session, Tool::Floor, (5, 0));
        h.run();
        let walk = state(&h);
        assert_eq!(walk.unwrap().0, !paused);

        h.get_by_label("Preview").click();
        h.run();
        h.get_by_label("1.25 m"); // Beside the number, which starts at High.
        let number = h
            .get_all_by_role(egui::accesskit::Role::SpinButton)
            .find(|n| n.value().as_deref() == Some("0.50"))
            .unwrap();
        number.click();
        h.run();
        for (key, text) in [
            (Key::Num0, "0"),
            (Key::Period, "."),
            (Key::Num4, "4"),
            (Key::Space, " "),
            (Key::R, "r"),
            (Key::Slash, "/"),
        ] {
            h.event(Event::Text(text.into()));
            tap(&mut h, key);
            assert_eq!(state(&h), walk, "{text}");
        }
        for _ in 0..3 {
            tap(&mut h, Key::Backspace);
        }
        tap(&mut h, Key::Enter);
        let typed = CameraHeight::Custom(1.);
        assert_eq!(h.state().play.camera_height, typed);
        // The menu is still open, so the keys still wait.
        for key in [Key::Space, Key::R, Key::Slash, Key::Num0, Key::Num4] {
            tap(&mut h, key);
        }
        assert_eq!((state(&h), h.state().play.camera_height), (walk, typed));
        tap(&mut h, Key::Escape);
        tap(&mut h, Key::Space);
        assert_eq!(
            state(&h).unwrap().0,
            paused,
            "the closed menu gives them back"
        );
    }
}

#[test]
fn view_keys_step_through_the_camera_and_menu_choices() {
    let root = tempfile::tempdir().unwrap();
    let mut e = corridor(root.path(), Some(NodeId(8)));
    let _config = with_keys(&mut e, BLANKS);
    let mut h = harness(e);
    tap(&mut h, Key::Space);
    let walk = state(&h);
    for height in [CameraHeight::Low, CameraHeight::High] {
        tap(&mut h, Key::L);
        assert_eq!(h.state().play.camera_height, height);
    }
    // From a typed height it goes to Low, unless that is Low's own number.
    for (typed, height) in [(1., CameraHeight::Low), (0.75, CameraHeight::High)] {
        h.state_mut().play.camera_height = CameraHeight::Custom(typed);
        tap(&mut h, Key::L);
        assert_eq!(h.state().play.camera_height, height, "{typed}");
    }
    for speed in [1.5, 0.5, 1.] {
        tap(&mut h, Key::G);
        assert_eq!(h.state().play.speed, speed);
    }
    for mode in [LookMode::Full, LookMode::Off, LookMode::Limited] {
        tap(&mut h, Key::N);
        assert_eq!(h.state().play.look_preferences.settings.mode, mode);
        // This editor has no settings folder, so the choice can't be kept.
        let message = h.state().message.as_deref().unwrap();
        assert!(message.contains("for this session only"), "{message}");
    }
    assert_eq!(state(&h), walk);

    h.get_by_label("Preview").click();
    h.run();
    assert!(visible(&h, "L switches Low and High"));
    tap(&mut h, Key::Escape);
    for (menu, hint) in [
        ("Preview movement speed ·", "G picks the next one"),
        ("Preview free-look ·", "N picks the next one"),
    ] {
        h.get_by_label("View").click();
        h.run();
        h.get_by_label_contains(menu).hover();
        h.run();
        assert!(visible(&h, hint), "{menu}");
        tap(&mut h, Key::Escape);
        tap(&mut h, Key::Escape);
    }
}

#[test]
fn a_row_too_narrow_for_its_keys_shows_them_on_hover() {
    use egui::containers::panel::PanelState;
    for scale in [1., 1.5] {
        let root = tempfile::tempdir().unwrap();
        let mut e = selected(root.path());
        let _config = with_keys(&mut e, BLANKS);
        let mut h = harness_at(e, scale);
        for (label, hint) in [("Play", "Space"), ("Play here", "Shift+Space")] {
            assert!(
                visible(&h, label) && visible(&h, &format!("({hint})")),
                "{label} at {scale}"
            );
        }
        tap(&mut h, Key::Space);
        for (label, hint) in [("Pause", "Space"), ("Stop", "F8")] {
            assert!(
                visible(&h, label) && visible(&h, &format!("({hint})")),
                "{label} at {scale}"
            );
        }
        tap(&mut h, Key::Space);
        for (label, hint) in [("Resume", "Space"), ("Stop", "F8"), ("Teleport", "F10")] {
            assert!(
                visible(&h, label) && visible(&h, &format!("({hint})")),
                "{label} at {scale}"
            );
        }
        let right = egui::Id::new("right");
        let mut column = PanelState::load(&h.ctx, right).unwrap();
        column.outer_rect.min.x = column.outer_rect.max.x - 170.;
        h.ctx.data_mut(|d| d.insert_persisted(right, column));
        h.run();
        for (label, hint) in [("Resume", "Space"), ("Stop", "F8"), ("Teleport", "F10")] {
            assert!(
                visible(&h, label) && !visible(&h, &format!("({hint})")),
                "{label} at {scale}"
            );
        }
        h.get_by_label("Resume").hover();
        h.run_steps(20);
        assert!(visible(&h, "Space"), "at {scale}");
        // The key works either way.
        tap(&mut h, Key::Space);
        assert_eq!(state(&h).map(|s| s.0), Some(true));
    }
}
