use super::{Dialog, MapId};
use crate::Editor;
use bdrpg::metrics::{Dimensions, MAX_DIMENSION_MM};
use bevy_egui::egui::{self, Context, Modal, TextEdit};

const TENTHS_HINT: &str =
    "Use a height in tenths in the range above, or turn on Exact height for hundredths.";
const EXACT_HINT: &str = "Use a height in the range above, with no more than two decimal places.";
const EXACT_LABEL: &str = "Exact height (same switch as Brushes)";
const LOCKED: &str =
    "This map’s wall height is between tenths. Apply a height in tenths to turn off Exact height.";

/// Wall heights use the floor elevation scale, counted here in hundredths:
/// 0.1 is one elevation step and 0.01 is a tenth of one.
pub struct Draft {
    map: MapId,
    text: String,
}

impl Draft {
    pub(super) fn new(map: MapId, dims: Dimensions) -> Self {
        let text = hundredths(dims, dims.wall_height_mm)
            .map(format)
            .unwrap_or_default();
        Self { map, text }
    }
}

/// The wall height in hundredths of the floor scale, or None between hundredths.
pub(crate) fn hundredths(dims: Dimensions, mm: u32) -> Option<u32> {
    let mm10 = u64::from(mm) * 10;
    let step = u64::from(dims.elevation_mm);
    (step != 0 && mm10 % step == 0)
        .then(|| u32::try_from(mm10 / step).ok())
        .flatten()
}

fn millimeters(dims: Dimensions, hundredths: u32) -> Option<u32> {
    let mm10 = u64::from(hundredths) * u64::from(dims.elevation_mm);
    (mm10 % 10 == 0)
        .then(|| u32::try_from(mm10 / 10).ok())
        .flatten()
}

/// Like the Elevation readout: one decimal for a whole tenth, two otherwise.
pub(crate) fn format(hundredths: u32) -> String {
    let (whole, fraction) = (hundredths / 100, hundredths % 100);
    if fraction % 10 == 0 {
        format!("{whole}.{}", fraction / 10)
    } else {
        format!("{whole}.{fraction:02}")
    }
}

fn parse(text: &str) -> Option<u32> {
    let text = text.trim();
    let text = text.strip_prefix('+').unwrap_or(text);
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    if whole.is_empty()
        || fraction.len() > 2
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let units = whole.parse::<u32>().ok()?.checked_mul(100)?;
    let fraction = fraction.parse::<u32>().unwrap_or(0) * 10_u32.pow(2 - fraction.len() as u32);
    units.checked_add(fraction)
}

fn allowed(dims: Dimensions, mm: u32) -> bool {
    mm > dims.door_height_mm && mm <= MAX_DIMENSION_MM
}

/// The finest step, in hundredths, that lands on a whole millimeter at this map's size:
/// 1 for the default 250 mm elevation step, 10 (tenths only) for one such as 333 mm.
fn step(dims: Dimensions, exact: bool) -> u32 {
    if !exact {
        return 10;
    }
    (1..10)
        .find(|k| (k * dims.elevation_mm).is_multiple_of(10))
        .unwrap_or(10)
}

/// The wall height a typed value gives, at the precision in use.
fn entered(dims: Dimensions, text: &str, exact: bool) -> Option<u32> {
    let step = step(dims, exact);
    parse(text)
        .filter(|hundredths| hundredths % step == 0)
        .and_then(|hundredths| millimeters(dims, hundredths))
        .filter(|&mm| allowed(dims, mm))
}

/// How the dialog names the precision in use, and the hint when a value is refused.
fn precision(dims: Dimensions, exact: bool) -> (String, String) {
    match step(dims, exact) {
        1 => ("hundredths".into(), EXACT_HINT.into()),
        10 if !exact => ("tenths".into(), TENTHS_HINT.into()),
        10 => (
            "tenths (this map’s size allows no finer heights)".into(),
            "Use a height in tenths in the range above.".into(),
        ),
        k => (
            format!("steps of {}", format(k)),
            format!(
                "Use a height in the range above, in steps of {}.",
                format(k)
            ),
        ),
    }
}

/// The lowest and highest heights the dialog accepts, in hundredths.
fn limits(dims: Dimensions, exact: bool) -> Option<(u32, u32)> {
    let step = step(dims, exact);
    let fits = |h: u32| millimeters(dims, h).is_some_and(|mm| allowed(dims, mm));
    let ceiling = u64::from(MAX_DIMENSION_MM) * 10 / u64::from(dims.elevation_mm.max(1));
    let ceiling = u32::try_from(ceiling).ok()?;
    let mut low = hundredths_at_least(dims, dims.door_height_mm + 1, step);
    let mut high = ceiling - ceiling % step;
    while low <= high && !fits(low) {
        low += step;
    }
    while low <= high && !fits(high) {
        high -= step;
    }
    (low <= high).then_some((low, high))
}

fn hundredths_at_least(dims: Dimensions, mm: u32, step: u32) -> u32 {
    let elevation = u64::from(dims.elevation_mm.max(1));
    let h = (u64::from(mm) * 10).div_ceil(elevation);
    let h = h.div_ceil(u64::from(step)) * u64::from(step);
    u32::try_from(h).unwrap_or(u32::MAX)
}

fn meters(mm: u32) -> String {
    format!("{}.{:03} m", mm / 1000, mm % 1000)
}

/// The Inspector's wall height: on the floor scale when it lands on a hundredth.
pub(crate) fn label(dims: Dimensions) -> String {
    let mm = dims.wall_height_mm;
    match hundredths(dims, mm) {
        Some(h) => format!("Wall height: {} ({})", format(h), meters(mm)),
        None => format!("Wall height: {}", meters(mm)),
    }
}

pub(super) fn show(
    ctx: &Context,
    modal: Modal,
    guard: super::Guard,
    editor: &mut Editor,
    mut draft: Draft,
) {
    if draft.map != editor.session.map_id() {
        return;
    }
    let map = editor.session.map();
    let name = map.name.clone();
    let dims = map.dungeon().dimensions();
    // As with the brush, a height between tenths keeps Exact height on.
    let fine = hundredths(dims, dims.wall_height_mm).is_none_or(|h| h % 10 != 0);
    let mut exact = editor.exact_paint_height || fine;
    let response = modal.show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 64.0).clamp(240.0, 460.0));
        ui.heading("Wall height");
        ui.strong(format!("Map {} · {}", draft.map.0, name));
        ui.label("Changes painted and generated walls on this map and can affect clearance.");
        let range = limits(dims, exact).map(|(low, high)| {
            format!("from {} to {}", format(low), format(high))
        });
        let (scale, hint) = precision(dims, exact);
        ui.label(format!(
            "Enter a height on the floor elevation scale, in {scale}{}. At this map’s size, 0.1 is {}.",
            range.map(|range| format!(", {range}")).unwrap_or_default(),
            meters(dims.elevation_mm),
        ));
        if hundredths(dims, dims.wall_height_mm).is_none() {
            ui.label(format!(
                "The current height, {}, is between hundredths. It stays until you apply a new one.",
                meters(dims.wall_height_mm)
            ));
        }
        let label = ui.label("Height (floor scale)");
        ui.add(TextEdit::singleline(&mut draft.text))
            .labelled_by(label.id);
        let choice = ui
            .add_enabled(!fine, egui::Checkbox::new(&mut exact, EXACT_LABEL))
            .on_disabled_hover_text(LOCKED);
        if choice.changed() {
            editor.exact_paint_height = exact;
        }
        let valid = entered(dims, &draft.text, exact);
        match valid {
            Some(mm) => {
                ui.label(format!("= {}", meters(mm)));
            }
            // A wall between hundredths opens with an empty field: nothing is wrong yet.
            None if draft.text.trim().is_empty() => {
                ui.label("Type a new height to apply.");
            }
            None => {
                ui.colored_label(ui.visuals().error_fg_color, hint);
            }
        }
        ui.horizontal(|ui| {
            let applied = guard.clicked(&ui.add_enabled(
                valid.is_some_and(|mm| mm != dims.wall_height_mm),
                egui::Button::new("Apply"),
            ));
            let cancel = guard.button(ui, "Cancel");
            (valid.filter(|_| applied), cancel)
        })
        .inner
    });
    let (mm, cancel) = response.inner;
    if let Some(mm) = mm {
        if let Err(error) = editor.session.set_wall_height(draft.map, mm) {
            editor.message = Some(error.to_string());
            editor.dialog = Some(Dialog::WallHeight(draft));
        }
    } else if !cancel && !response.should_close() {
        editor.dialog = Some(Dialog::WallHeight(draft));
    }
}

#[test]
fn wall_heights_use_the_floor_scale_in_tenths_unless_exact() {
    let dims = Dimensions::default();
    for (text, exact, mm) in [
        ("1.2", false, Some(3000)),
        (" 1.20 ", false, Some(3000)),
        ("+1.5", false, Some(3750)),
        ("0.9", false, Some(2250)),
        ("40", false, Some(100_000)),
        ("1.35", false, None),
        ("1.35", true, Some(3375)),
        ("0.89", true, Some(2225)),
        ("0.88", true, None),
        ("0.8", false, None),
        ("40.1", false, None),
        ("1.355", true, None),
        ("", true, None),
        (".", true, None),
        ("-1", true, None),
        ("1e1", true, None),
        ("1.2.1", true, None),
        ("99999999999999", true, None),
    ] {
        assert_eq!(entered(dims, text, exact), mm, "{text} exact={exact}");
    }
    assert_eq!(limits(dims, false), Some((90, 4000)));
    assert_eq!(limits(dims, true), Some((89, 4000)));
    assert_eq!(hundredths(dims, 3000), Some(120));
    assert_eq!(hundredths(dims, 3375), Some(135));
    assert_eq!(hundredths(dims, 3860), None);
    assert_eq!(format(120), "1.2");
    assert_eq!(format(135), "1.35");
    assert_eq!(format(4000), "40.0");
    assert_eq!(label(dims), "Wall height: 1.2 (3.000 m)");
    let odd = Dimensions {
        wall_height_mm: 3860,
        ..dims
    };
    assert_eq!(label(odd), "Wall height: 3.860 m");
    assert_eq!(Draft::new(MapId(1), odd).text, "");
    // A step that is not a whole number of tenths of a millimeter still stays exact.
    let coarse = Dimensions {
        elevation_mm: 333,
        ..dims
    };
    assert_eq!(entered(coarse, "1.0", false), Some(3330));
    assert_eq!(step(coarse, true), 10);
    assert_eq!(
        precision(coarse, true).0,
        "tenths (this map’s size allows no finer heights)"
    );
    assert_eq!(limits(coarse, true), limits(coarse, false));
    let fives = Dimensions {
        elevation_mm: 5,
        ..dims
    };
    assert_eq!(step(fives, true), 2);
    assert_eq!(precision(fives, true).0, "steps of 0.02");
    assert_eq!(entered(fives, "44.02", true), Some(2201));
    assert_eq!(entered(fives, "44.01", true), None);
    assert_eq!(step(dims, true), 1);
    assert_eq!(entered(coarse, "1.01", true), None);
    assert_eq!(entered(coarse, "1.1", true), Some(3663));
}

#[test]
fn only_explicit_apply_changes_the_named_map() {
    use egui::{accesskit::Role, Key};
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    let temp = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(temp.path());
    let map = editor.session.map_id();
    let other = editor.session.add_map("Other").unwrap();
    super::ask_wall_height(&mut editor, other);
    assert!(editor.dialog.is_none());
    super::ask_wall_height(&mut editor, map);
    let Some(Dialog::WallHeight(draft)) = &mut editor.dialog else {
        panic!("expected the active map's wall height dialog");
    };
    draft.text = "1.5".into();

    let mut h =
        Harness::builder().build_ui_state(|ui, editor| super::show(ui.ctx(), editor, None), editor);
    h.run();
    h.get_by_role(Role::TextInput).click();
    h.run();
    h.key_press(Key::Enter);
    h.run_steps(12);
    assert_eq!(
        h.state()
            .session
            .map()
            .dungeon()
            .dimensions()
            .wall_height_mm,
        3000
    );
    assert!(!h.state().session.can_undo());

    h.get_by_role_and_label(Role::Button, "Apply").click();
    h.run();
    assert_eq!(
        h.state()
            .session
            .map()
            .dungeon()
            .dimensions()
            .wall_height_mm,
        3750
    );
    assert_eq!(
        h.state().session.project().maps()[&other]
            .dungeon()
            .dimensions()
            .wall_height_mm,
        3000
    );
    assert!(h.state().session.can_undo());
    assert!(h.state().dialog.is_none());
}

#[test]
fn explicit_wall_height_apply_survives_an_unrelated_pointer_press() {
    use egui::accesskit::{Action, ActionRequest, Role};
    use egui::{Event, Key, Modifiers, PointerButton};
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;
    use std::{cell::RefCell, rc::Rc};

    for keyboard in [true, false] {
        let temp = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(temp.path());
        let map = editor.session.map_id();
        let other = editor.session.add_map("Other").unwrap();
        super::ask_wall_height(&mut editor, map);
        let Some(Dialog::WallHeight(draft)) = editor.dialog.as_mut() else {
            panic!("expected the active map's wall-height dialog");
        };
        draft.text = "1.5".into();
        let received = Rc::new(RefCell::new(Vec::new()));
        let frames = Rc::clone(&received);
        let mut h = Harness::builder().build_ui_state(
            move |ui, editor| {
                ui.input(|input| {
                    frames
                        .borrow_mut()
                        .push((input.events.clone(), input.pointer.any_click()));
                });
                super::show(ui.ctx(), editor, None);
            },
            editor,
        );
        h.run();
        if keyboard {
            h.get_by_role_and_label(Role::Button, "Apply").focus();
            h.run();
            assert!(h.get_by_role_and_label(Role::Button, "Apply").is_focused());
        }

        let revision = h.state().session.revision();
        let heading = h.get_by_label("Wall height").rect().center();
        let apply = h.get_by_role_and_label(Role::Button, "Apply");
        assert!(!apply.rect().contains(heading));
        let mut batch = vec![
            Event::PointerMoved(heading),
            Event::PointerButton {
                pos: heading,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ];
        if keyboard {
            for pressed in [true, false] {
                batch.push(Event::Key {
                    key: Key::Space,
                    physical_key: Some(Key::Space),
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                });
            }
        } else {
            let (target_node, target_tree) = apply.accesskit_node().locate();
            batch.push(Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                target_node,
                target_tree,
                data: None,
            }));
        }

        // Queued Harness events are separate frames. Inspect what the real app
        // closure receives to pin this test to one raw frame without a pointer click.
        received.borrow_mut().clear();
        h.input_mut().events.extend_from_slice(&batch);
        h.step();
        assert!(
            received.borrow().iter().any(|(events, pointer_click)| {
                !*pointer_click
                    && events
                        .windows(batch.len())
                        .any(|window| window == batch.as_slice())
            }),
            "pointer and Apply activation must reach one non-clicking frame: keyboard={keyboard}"
        );

        let session = &h.state().session;
        assert!(h.state().dialog.is_none(), "keyboard: {keyboard}");
        assert_eq!(session.map_id(), map);
        assert_eq!(session.revision(), revision + 1);
        assert_eq!(session.map().dungeon().dimensions().wall_height_mm, 3750);
        assert_eq!(
            session.project().maps()[&other]
                .dungeon()
                .dimensions()
                .wall_height_mm,
            3000
        );
    }
}

#[test]
fn inspector_button_opens_named_wall_height_dialog_and_applies_one_revision() {
    use egui::{accesskit::Role, Event, Key};
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    for (size, scale) in [
        (egui::vec2(1280., 720.), 1.),
        (egui::vec2(1366., 768.), 1.5),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(temp.path());
        let map = editor.session.map_id();
        let name = format!("Map {} · {}", map.0, editor.session.map().name);
        let other = editor.session.add_map("Other").unwrap();
        let mut h = Harness::builder()
            .with_size(size / scale)
            .with_pixels_per_point(scale)
            .build_ui_state(
                |ui, editor| {
                    crate::shortcuts::route(ui.ctx(), editor);
                    crate::workspace::show(ui, editor);
                    super::show(ui.ctx(), editor, None);
                },
                editor,
            );
        h.run();
        let revision = h.state().session.revision();
        assert!(h.state().dialog.is_none());
        h.get_by_role_and_label(Role::Button, "Change wall height…")
            .click();
        h.run();
        assert!(
            matches!(h.state().dialog.as_ref(), Some(Dialog::WallHeight(draft)) if draft.map == map),
            "the Inspector button must open the named map's wall-height dialog at {scale}×"
        );
        assert!(h.query_by_label(name.as_str()).is_some());

        h.get_by_role(Role::TextInput).click();
        h.run();
        assert!(h.get_by_role(Role::TextInput).is_focused());
        h.key_press(Key::End);
        for _ in 0..5 {
            h.key_press(Key::Backspace);
        }
        h.event(Event::Text("1.5".into()));
        h.run();
        let Some(Dialog::WallHeight(draft)) = h.state().dialog.as_ref() else {
            panic!("typing must leave the wall-height dialog open");
        };
        assert_eq!(draft.text, "1.5");
        assert_eq!(h.state().session.revision(), revision);

        h.get_by_role_and_label(Role::Button, "Apply").click();
        h.run();
        assert!(h.state().dialog.is_none());
        assert_eq!(h.state().session.map_id(), map);
        assert_eq!(h.state().session.revision(), revision + 1);
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .dimensions()
                .wall_height_mm,
            3750
        );
        assert_eq!(
            h.state().session.project().maps()[&other]
                .dungeon()
                .dimensions()
                .wall_height_mm,
            3000
        );
    }
}

#[test]
fn wall_height_apply_and_keyboard_history_follow_the_open_map() {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
    use bdrpg::project::MapId;
    use bdrpg::spatial::{Cell, Side};
    use editor_model::Session;
    use egui::{accesskit::Role, Event, Key, Modifiers};
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;
    use std::{cell::RefCell, rc::Rc};

    let target = MapId(7);
    let control = MapId(16);
    let records = |node, wall, x| {
        Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(node), Cell::new(x, 0, 0)),
                Edit::SetBoundary(
                    NodeId(node),
                    Side::North,
                    Boundary {
                        id: BoundaryId(wall),
                        kind: BoundaryKind::Wall,
                    },
                ),
                Edit::SetStart(Some(NodeId(node))),
            ])
            .unwrap()
            .records()
    };
    let target_before = records(7, 23, 0);
    let control_before = records(16, 31, 4);
    let mut target_after = target_before.clone();
    // Expected authored delta, independent of the production setter and history.
    target_after
        .spatial
        .as_mut()
        .unwrap()
        .dimensions
        .wall_height_mm = 3750;

    let temp = tempfile::tempdir().unwrap();
    let manifest = temp.path().join("project.json");
    let seed = serde_json::to_vec(&serde_json::json!({
        "format": "bendy-dungeon-project",
        "project_version": 1,
        "last_map_id": control.0,
        "maps": [
            { "id": target.0, "name": "Height Target", "cardinal_version": 2, "records": target_before },
            { "id": control.0, "name": "Height Control", "cardinal_version": 2, "records": control_before }
        ]
    }))
    .unwrap();
    std::fs::write(&manifest, &seed).unwrap();
    let editor = Editor::new(
        Session::open(temp.path(), Some(target)).unwrap(),
        crate::shortcuts::Keymap::for_capture(),
        None,
        None,
    );
    let delivered = Rc::new(RefCell::new(Vec::new()));
    let observed = Rc::clone(&delivered);
    let history_press = |event: &Event| match event {
        Event::Key {
            key: Key::Z,
            pressed: true,
            repeat: false,
            modifiers,
            ..
        } if modifiers.command => Some(modifiers.shift),
        _ => None,
    };
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280., 720.))
        .with_step_dt(1. / 60.)
        .build_ui_state(
            move |ui, editor| {
                let history = ui.input(|input| input.events.iter().find_map(history_press));
                let active = editor.session.map_id();
                if history.is_some() {
                    assert!(ui.input(|input| input.focused));
                    assert!(!ui.ctx().egui_wants_keyboard_input());
                    assert!(editor.dialog.is_none());
                }
                crate::shortcuts::route(ui.ctx(), editor);
                if let Some(redo) = history {
                    assert!(
                        ui.input(|input| input.events.iter().find_map(history_press).is_none()),
                        "the app must consume the standard history shortcut on {active:?}"
                    );
                    observed.borrow_mut().push((active, redo));
                }
                crate::workspace::show(ui, editor);
                super::show(ui.ctx(), editor, None);
            },
            editor,
        );
    let observe = |h: &Harness<'_, Editor>, phase, owner, (revision, applied, history)| {
        let editor = h.state();
        let session = &editor.session;
        assert_eq!((session.map_id(), editor.selected), owner, "{phase}");
        assert_eq!(session.revision(), revision, "{phase}");
        let maps = session.project().maps();
        assert!(maps.keys().copied().eq([target, control]), "{phase}");
        let a = &maps[&target];
        let b = &maps[&control];
        assert_eq!(a.name, "Height Target", "{phase}");
        assert_eq!(b.name, "Height Control", "{phase}");
        assert_eq!(
            &a.dungeon().records(),
            if applied {
                &target_after
            } else {
                &target_before
            },
            "{phase}: target authored records"
        );
        assert_eq!(b.dungeon().records(), control_before, "{phase}: control");
        assert_eq!(session.unsaved(), applied, "{phase}");
        assert_eq!(a.dungeon().start_facing(), Some(Side::North), "{phase}");
        assert_eq!(b.dungeon().start_facing(), Some(Side::North), "{phase}");
        assert_eq!((a.can_undo(), a.can_redo()), history, "{phase}");
        assert_eq!((b.can_undo(), b.can_redo()), (false, false), "{phase}");
    };
    let draft = |h: &Harness<'_, Editor>, expected: &str| {
        assert!(matches!(
            &h.state().dialog,
            Some(Dialog::WallHeight(draft))
                if draft.map == target && draft.text == expected
        ));
    };
    let fresh = (0, false, (false, false));
    let applied = (1, true, (true, false));
    let undone = (0, false, (false, true));
    let change = "Change wall height…";
    h.run();
    observe(&h, "loaded", (target, target), fresh);
    assert!(!h.get_by_label(change).accesskit_node().is_disabled());
    h.get_by_role_and_label(Role::Button, change).click();
    h.run();
    draft(&h, "1.2");
    h.get_by_role(Role::TextInput).click();
    h.run();
    assert!(h.get_by_role(Role::TextInput).is_focused());
    h.key_press(Key::End);
    for _ in 0..5 {
        h.key_press(Key::Backspace);
    }
    h.event(Event::Text("1.5".into()));
    h.run();
    draft(&h, "1.5");
    assert!(!h.get_by_label("Apply").accesskit_node().is_disabled());
    observe(&h, "draft only", (target, target), fresh);

    h.get_by_role_and_label(Role::Button, "Apply").click();
    h.run();
    assert!(h.state().dialog.is_none());
    observe(&h, "Apply", (target, target), applied);
    // Click a passive Inspector label before sending global, rather than text, Undo.
    h.get_by_label("Wall height: 1.5 (3.750 m)").click();
    h.run();
    let command = Modifiers::COMMAND | Modifiers::CTRL;
    let redo = command | Modifiers::SHIFT;
    h.key_press_modifiers(command, Key::Z);
    h.run();
    observe(&h, "Undo", (target, target), undone);

    let row = h.get_by_role_and_label(Role::Button, "16  Height Control");
    row.click();
    row.click();
    h.run();
    observe(&h, "opened control", (control, control), undone);
    h.get_by_role_and_label(Role::Button, "7  Height Target")
        .click();
    h.run();
    observe(&h, "inspected only", (control, target), undone);
    assert!(h.get_by_label(change).accesskit_node().is_disabled());
    h.get_by_label("Wall height: 1.2 (3.000 m)").click();
    h.run();
    h.key_press_modifiers(redo, Key::Z);
    h.run();
    assert_eq!(
        delivered.borrow().as_slice(),
        &[(target, false), (control, true)]
    );
    observe(&h, "Redo on control", (control, target), undone);

    h.get_by_role_and_label(Role::Button, "7 · Height Target")
        .click();
    h.run();
    observe(&h, "returned to target", (target, target), undone);
    h.key_press_modifiers(redo, Key::Z);
    h.run();
    observe(&h, "Redo on target", (target, target), applied);
    assert_eq!(
        delivered.borrow().as_slice(),
        &[(target, false), (control, true), (target, true)]
    );

    h.get_by_role_and_label(Role::Button, change).click();
    h.run();
    draft(&h, "1.5");
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
    observe(&h, "reopened dialog", (target, target), applied);
    assert_eq!(std::fs::read(manifest).unwrap(), seed);
}

#[test]
fn exact_height_in_the_dialog_matches_the_brush() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;

    let temp = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(temp.path());
    let map = editor.session.map_id();
    super::ask_wall_height(&mut editor, map);
    let Some(Dialog::WallHeight(draft)) = editor.dialog.as_mut() else {
        panic!("expected the wall height dialog");
    };
    assert_eq!(draft.text, "1.2");
    draft.text = "1.35".into();
    let mut h =
        Harness::builder().build_ui_state(|ui, editor| super::show(ui.ctx(), editor, None), editor);
    h.run();
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
    assert!(h.query_by_label(TENTHS_HINT).is_some());
    let option = h.get_by_label(EXACT_LABEL);
    assert!(!option.accesskit_node().is_disabled());
    option.click();
    h.run();
    assert!(
        h.state().exact_paint_height,
        "the dialog shares the brush's switch"
    );
    assert!(!h.get_by_label("Apply").accesskit_node().is_disabled());
    assert!(h.query_by_label("= 3.375 m").is_some());
    h.get_by_role_and_label(Role::Button, "Apply").click();
    h.run();
    let dims = h.state().session.map().dungeon().dimensions();
    assert_eq!(dims.wall_height_mm, 3375);
    assert_eq!(label(dims), "Wall height: 1.35 (3.375 m)");

    // A wall already between tenths keeps Exact height on, as a fine brush height does.
    h.state_mut().exact_paint_height = false;
    super::ask_wall_height(h.state_mut(), map);
    h.run();
    let Some(Dialog::WallHeight(draft)) = h.state().dialog.as_ref() else {
        panic!("expected the wall height dialog to reopen");
    };
    assert_eq!(draft.text, "1.35");
    let option = h.get_by_label(EXACT_LABEL);
    assert!(option.accesskit_node().is_disabled());
    assert_eq!(
        option.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
}

#[test]
fn a_wall_between_hundredths_waits_for_a_new_height() {
    use egui::accesskit::{Role, Toggled};
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;

    let temp = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(temp.path());
    let map = editor.session.map_id();
    assert!(editor.session.set_wall_height(map, 3860).unwrap());
    super::ask_wall_height(&mut editor, map);
    let mut h =
        Harness::builder().build_ui_state(|ui, editor| super::show(ui.ctx(), editor, None), editor);
    h.run();
    assert!(h.query_by_label("Type a new height to apply.").is_some());
    assert!(h.query_by_label(EXACT_HINT).is_none());
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
    let option = h.get_by_label(EXACT_LABEL);
    assert!(option.accesskit_node().is_disabled());
    assert_eq!(option.accesskit_node().toggled(), Some(Toggled::True));

    h.get_by_role(Role::TextInput).click();
    h.run();
    h.event(egui::Event::Text("1.55".into()));
    h.run();
    assert!(h.query_by_label("= 3.875 m").is_some());
    h.get_by_role_and_label(Role::Button, "Apply").click();
    h.run();
    let dims = h.state().session.map().dungeon().dimensions();
    assert_eq!(dims.wall_height_mm, 3875);
    assert!(
        !h.state().exact_paint_height,
        "a locked wall never changes the shared switch"
    );
}

#[test]
fn the_dialog_locks_on_the_wall_not_on_a_fine_brush() {
    use bdrpg::spatial::Elevation;
    use egui::accesskit::Toggled;
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;

    let temp = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(temp.path());
    editor.session.elevation = Elevation::from_tenths(5).unwrap();
    let map = editor.session.map_id();
    super::ask_wall_height(&mut editor, map);
    let mut h =
        Harness::builder().build_ui_state(|ui, editor| super::show(ui.ctx(), editor, None), editor);
    h.run();
    // The 0.05 brush keeps Brushes on Exact height; the 1.2 wall leaves the dialog free.
    let option = h.get_by_label(EXACT_LABEL);
    assert!(!option.accesskit_node().is_disabled());
    assert_eq!(option.accesskit_node().toggled(), Some(Toggled::False));
    assert_eq!(
        entered(
            h.state().session.map().dungeon().dimensions(),
            "1.35",
            false
        ),
        None
    );
}

#[test]
fn exact_height_resets_when_another_project_opens() {
    let temp = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(temp.path());
    editor.exact_paint_height = true;
    editor.replace_session(editor_model::Session::create(&temp.path().join("other")).unwrap());
    assert!(!editor.exact_paint_height);
}
