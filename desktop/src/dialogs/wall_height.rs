use super::{Dialog, MapId};
use crate::numeric_draft::{
    self, arrow_buttons, write_adjusted_text, Adjusted, Adjustment, DraftEdit, FieldOwner,
};
use crate::{elevation::step_tenths, Editor};
use bdrpg::metrics::{Dimensions, MAX_DIMENSION_MM};
use bevy_egui::egui::{
    self, accesskit, text_edit::TextEditState, Context, Event, Id, Modal, Response, Ui,
};

#[cfg(test)]
use egui::{Key, Modifiers};

const HEIGHT_HINT: &str = "Use a height in the range above, with no more than two decimal places.";
const FIELD: &str = "Height (floor scale)";
const HELP: &str = "Drag or type a height. Up and Down move to the next tenth.";
/// The accessibility step in hundredths, as in the floor field.
const NUDGE: i32 = 10;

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
fn step(dims: Dimensions) -> u32 {
    (1..10)
        .find(|k| (k * dims.elevation_mm).is_multiple_of(10))
        .unwrap_or(10)
}

/// The wall height a typed value gives, exactly representable in millimeters.
fn entered(dims: Dimensions, text: &str) -> Option<u32> {
    let step = step(dims);
    parse(text)
        .filter(|hundredths| hundredths % step == 0)
        .and_then(|hundredths| millimeters(dims, hundredths))
        .filter(|&mm| allowed(dims, mm))
}

/// How the dialog names the precision in use, and the hint when a value is refused.
fn precision(dims: Dimensions) -> (String, String) {
    match step(dims) {
        1 => ("hundredths".into(), HEIGHT_HINT.into()),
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
fn limits(dims: Dimensions) -> Option<(u32, u32)> {
    let step = step(dims);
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

/// Move to the next whole tenth in the chosen direction, if it is in range.
/// A refused draft never nudges from an old value.
fn nudged(dims: Dimensions, text: &str, delta: i32) -> Option<u32> {
    entered(dims, text)?;
    let (low, high) = limits(dims)?;
    let next = u32::try_from(step_tenths(i64::from(parse(text)?), delta)).ok()?;
    (low..=high).contains(&next).then_some(next)
}

/// A dragged value on the floor scale, snapped to the representable step and kept in range.
fn dragged(dims: Dimensions, value: f64) -> Option<u32> {
    let step = f64::from(step(dims));
    let (low, high) = limits(dims)?;
    let snapped = ((value * 100.0) / step).round() * step;
    Some(snapped.clamp(f64::from(low), f64::from(high)) as u32)
}

/// Replace the draft, keeping a focused field's caret and selection where the floor field does.
fn set_text(ui: &Ui, id: Id, text: &mut String, hundredths: u32) {
    let adjusted = format(hundredths);
    match TextEditState::load(ui.ctx(), id)
        .and_then(|state| state.cursor.char_range().map(|cursor| (state, cursor)))
    {
        Some((mut state, mut cursor)) => {
            // Undo steps back through the nudge to the typed text, as in the floor field.
            let now = ui.input(|input| input.time);
            let mut undoer = state.undoer();
            // Keep the text as typed, so Undo returns to it rather than to an older height.
            undoer.add_undo(&(cursor, text.clone()));
            write_adjusted_text(text, &mut cursor, adjusted);
            undoer.feed_state(now, &(cursor, text.clone()));
            state.set_undoer(undoer);
            state.cursor.set_char_range(Some(cursor));
            state.store(ui.ctx(), id);
        }
        None => *text = adjusted,
    }
}

/// Accessibility nudges and values use the 0.1 step, not DragValue's finer drag speed.
fn take_accesskit_adjustments(ui: &Ui, id: Id, dims: Dimensions, text: &mut String) {
    use accesskit::{Action, ActionData, ActionRequest};
    let mut wanted = None;
    ui.input_mut(|input| {
        input.events.retain(|event| {
            let egui::Event::AccessKitActionRequest(ActionRequest {
                action,
                target_node,
                data,
                ..
            }) = event
            else {
                return true;
            };
            if *target_node != id.accesskit_id() {
                return true;
            }
            let current = wanted.map(format).unwrap_or_else(|| text.clone());
            match (action, data) {
                (Action::Increment, _) => wanted = nudged(dims, &current, 1).or(wanted),
                (Action::Decrement, _) => wanted = nudged(dims, &current, -1).or(wanted),
                (Action::SetValue, Some(ActionData::NumericValue(value))) => {
                    let typed = value.to_string();
                    if entered(dims, &typed).is_some() {
                        wanted = parse(&typed).or(wanted);
                    }
                }
                _ => return true,
            }
            false
        });
    });
    if let Some(hundredths) = wanted {
        set_text(ui, id, text, hundredths);
    }
}

fn adjust_draft(dims: Dimensions, action: Adjustment, text: &str) -> Adjusted {
    let next = match action {
        Adjustment::Nudge(delta) => nudged(dims, text, delta),
        Adjustment::Value(value) => {
            let typed = value.to_string();
            entered(dims, &typed).and_then(|_| parse(&typed))
        }
    };
    next.map_or(Adjusted::Unchanged, |next| Adjusted::Text(format(next)))
}

/// The dialog keeps its text (including refused values) until Apply. The
/// shared numeric editor owns its input order, click handover and caret.
fn height_field(
    ui: &mut Ui,
    dims: Dimensions,
    text: &mut String,
    owner: FieldOwner,
) -> (Response, bool) {
    let id = ui.next_auto_id();
    let interactive = ui.is_enabled()
        && ui.input(|input| input.focused && !input.events.contains(&Event::WindowFocused(false)))
        && ui.memory(|mem| mem.allows_interaction(ui.layer_id()));
    let opening = interactive
        .then(|| numeric_draft::take_click_text_claim(ui, id, owner))
        .flatten();
    if let Some(opening) = &opening {
        opening.prepare(ui, id);
    }
    // Read the old owner before egui registers the forward focus transfer.
    let owned = interactive && ui.memory(|mem| mem.has_focus(id));
    let editing = interactive
        && opening.as_ref().is_none_or(|batch| !batch.fresh())
        && (owned
            || ui.memory_mut(|mem| {
                mem.interested_in_focus(id, ui.layer_id());
                mem.has_focus(id)
            }));
    let mut tab_suffix = None;
    let mut edited = true;
    if editing {
        let started = ui.data_mut(|data| {
            let was = data.get_temp::<bool>(id.with("editing")).is_some();
            data.insert_temp(id.with("editing"), true);
            !was
        });
        if started {
            numeric_draft::start_text(ui, id, text);
        }
        tab_suffix = owned
            .then(|| numeric_draft::take_tab_suffix(ui, id, owner, false))
            .flatten();
        numeric_draft::discard_abandoned_ime_suffix(ui, id, owner, &mut tab_suffix);
        numeric_draft::ordered_prefix(
            ui,
            id,
            owner,
            DraftEdit {
                text: &mut *text,
                edited: &mut edited,
                undo_adjustment: true,
            },
            tab_suffix.is_some(),
            &mut |action, text, _| adjust_draft(dims, action, text),
        );
        // Any leftover nudges follow Enter or belong to an uncommitted IME
        // composition; neither is a numeric edit.
        ui.input_mut(|input| {
            input.events.retain(|event| {
                !matches!(
                    numeric_draft::adjustment(event, id),
                    Some(Adjustment::Nudge(_))
                )
            })
        });
    } else {
        ui.data_mut(|data| data.remove::<bool>(id.with("editing")));
        if interactive && opening.is_none() && !numeric_draft::composing(ui, id, owner) {
            take_accesskit_adjustments(ui, id, dims, text);
        }
    }

    let valid = entered(dims, text).and_then(|_| parse(text));
    let widget = match valid.filter(|_| !editing) {
        Some(hundredths) => {
            let mut value = f64::from(hundredths) / 100.0;
            let (low, high) = limits(dims).unwrap_or((hundredths, hundredths));
            let decimals = if step(dims) == 10 { 1 } else { 2 };
            let widget = ui.add_enabled(
                interactive,
                egui::DragValue::new(&mut value)
                    .speed(0.01)
                    .fixed_decimals(decimals)
                    .range(f64::from(low) / 100.0..=f64::from(high) / 100.0)
                    .custom_formatter(|value, _| format((value * 100.0).round() as u32))
                    .custom_parser(|text| parse(text).map(|h| f64::from(h) / 100.0)),
            );
            if interactive && value != f64::from(hundredths) / 100.0 {
                if let Some(next) = dragged(dims, value) {
                    *text = format(next);
                }
            } else if widget.clicked() {
                *text = format(hundredths);
            }
            widget
        }
        None => numeric_draft::text_widget(
            ui,
            id,
            owner,
            text,
            |text| {
                let shown = parse(text)
                    .or_else(|| hundredths(dims, dims.wall_height_mm))
                    .unwrap_or(0);
                f64::from(shown) / 100.0
            },
            false,
            interactive,
        ),
    }
    .on_hover_text(HELP);

    let mut opening_ends = false;
    if let Some(batch) = opening.filter(|batch| batch.verified(&widget)) {
        // When invalid text is drawn as a real TextEdit, its opening click
        // moves a caret. The first focused pass would select the full old
        // draft; do the same before consuming reserved same-frame typing.
        if batch.fresh() && valid.is_none() {
            numeric_draft::start_text(ui, id, text);
        }
        let opened = batch.apply(
            ui,
            &widget,
            DraftEdit {
                text: &mut *text,
                edited: &mut edited,
                undo_adjustment: true,
            },
            &mut |action, text, _| adjust_draft(dims, action, text),
        );
        opening_ends = opened.ends;
        if !opened.ends && !opened.cancelled {
            // The opening handover already initialized its caret and undo
            // (also when only a live IME tail is deferred). Do not select all
            // again on the next focused pass and replace newly typed text.
            ui.data_mut(|data| data.insert_temp(id.with("editing"), true));
        }
        if let Some(keys) = opened.forward {
            numeric_draft::forward_from_opening_click(ui, id, keys);
        }
    }
    let leaving_by_tab = tab_suffix.is_some();
    if let Some(events) = tab_suffix {
        ui.input_mut(|input| input.events.extend(events));
    }
    let pending_preedit = numeric_draft::composing(ui, id, owner);
    let abandoned_preedit = pending_preedit
        && (!widget.has_focus()
            || widget.lost_focus()
            || leaving_by_tab
            || opening_ends
            || !interactive)
        && numeric_draft::cancel_composition(ui, id, owner, text);
    let interrupted = numeric_draft::external_interruption(ui, id, owner) || abandoned_preedit;
    let blocked_gesture = numeric_draft::blocked_preedit_gesture(ui, &widget, owner, interrupted);
    numeric_draft::remember_field(ui, &widget, owner);
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_label(FIELD);
        if let Some((low, high)) = limits(dims) {
            node.set_min_numeric_value(f64::from(low) / 100.0);
            node.set_max_numeric_value(f64::from(high) / 100.0);
        }
        node.set_numeric_value_step(f64::from(NUDGE) / 100.0);
    });
    (
        widget,
        pending_preedit
            || numeric_draft::deferred_preedit(ui, id, owner)
            || interrupted
            || blocked_gesture,
    )
}

/// The field and its arrows, which move the typed height to the next tenth within range.
fn height_row(ui: &mut Ui, dims: Dimensions, text: &mut String, owner: FieldOwner) -> bool {
    ui.horizontal(|ui| {
        ui.label(FIELD);
        ui.spacing_mut().interact_size.x = 72.0;
        let (field, pending_preedit) = height_field(ui, dims, text, owner);
        let field = field.id;
        let current = parse(text);
        let can = |delta| nudged(dims, text, delta).filter(|&h| Some(h) != current);
        let (up, down) = (can(1), can(-1));
        let chosen = match arrow_buttons(
            ui,
            ["Increase height", "Decrease height"],
            [
                !pending_preedit && up.is_some(),
                !pending_preedit && down.is_some(),
            ],
        ) {
            Some(1) => up,
            Some(_) => down,
            None => None,
        };
        if let Some(next) = chosen {
            set_text(ui, field, text, next);
        }
        pending_preedit
    })
    .inner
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
    let owner = FieldOwner::Wall(draft.map, editor.prompt);
    numeric_draft::claim_click_text(ctx, owner);
    let map = editor.session.map();
    let name = map.name.clone();
    let dims = map.dungeon().dimensions();
    let response = modal.show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 64.0).clamp(240.0, 460.0));
        ui.heading("Wall height");
        ui.strong(format!("Map {} · {}", draft.map.0, name));
        ui.label("Changes wall heights on this map and can affect clearance.");
        let range = limits(dims).map(|(low, high)| {
            format!("from {} to {}", format(low), format(high))
        });
        let (scale, hint) = precision(dims);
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
        let pending_preedit = height_row(ui, dims, &mut draft.text, owner);
        let valid = (!pending_preedit).then(|| entered(dims, &draft.text)).flatten();
        match valid {
            Some(mm) => {
                ui.label(format!("= {}", meters(mm)));
            }
            None if pending_preedit => { ui.label("Finish typing the height."); }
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
    numeric_draft::restore_opening_click_focus_policy(ctx);
    let (mm, cancel) = response.inner;
    if let Some(mm) = mm {
        if let Err(error) = editor.session.set_wall_height(draft.map, mm) {
            editor.message = Some(error.to_string());
            editor.dialog = Some(Dialog::WallHeight(draft));
        }
    } else if !cancel && !guard.should_close(&response) {
        editor.dialog = Some(Dialog::WallHeight(draft));
    }
}

#[cfg(test)]
mod routed;

#[test]
fn wall_heights_accept_exact_representable_hundredths() {
    let dims = Dimensions::default();
    for (text, mm) in [
        ("1.2", Some(3000)),
        (" 1.20 ", Some(3000)),
        ("+1.5", Some(3750)),
        ("0.9", Some(2250)),
        ("40", Some(100_000)),
        ("1.35", Some(3375)),
        ("0.89", Some(2225)),
        ("0.88", None),
        ("0.8", None),
        ("40.1", None),
        ("1.355", None),
        ("", None),
        (".", None),
        ("-1", None),
        ("1e1", None),
        ("1.2.1", None),
        ("99999999999999", None),
    ] {
        assert_eq!(entered(dims, text), mm, "{text}");
    }
    assert_eq!(limits(dims), Some((89, 4000)));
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
    let coarse = Dimensions {
        elevation_mm: 333,
        ..dims
    };
    assert_eq!(entered(coarse, "1.0"), Some(3330));
    assert_eq!(step(coarse), 10);
    assert_eq!(
        precision(coarse).0,
        "tenths (this map’s size allows no finer heights)"
    );
    let fives = Dimensions {
        elevation_mm: 5,
        ..dims
    };
    assert_eq!(step(fives), 2);
    assert_eq!(precision(fives).0, "steps of 0.02");
    assert_eq!(entered(fives, "44.02"), Some(2201));
    assert_eq!(entered(fives, "44.01"), None);
    assert_eq!(step(dims), 1);
    assert_eq!(entered(coarse, "1.01"), None);
    assert_eq!(entered(coarse, "1.1"), Some(3663));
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

    let mut h = Harness::builder().build_ui_state(
        |ui, editor| super::show(ui.ctx(), editor, None, false),
        editor,
    );
    h.run();
    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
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
                super::show(ui.ctx(), editor, None, false);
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
                    super::show(ui.ctx(), editor, None, false);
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

        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
        h.run();
        assert!(h
            .get_by_role_and_label(Role::SpinButton, FIELD)
            .is_focused());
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

#[cfg(test)]
enum AfterUndo {
    SwitchMaps,
    CancelDrafts,
}

#[test]
fn wall_height_apply_and_keyboard_history_follow_the_open_map() {
    wall_height_history(AfterUndo::SwitchMaps);
}

#[test]
fn canceling_wall_height_preserves_pending_redo() {
    wall_height_history(AfterUndo::CancelDrafts);
}

#[cfg(test)]
fn wall_height_history(after_undo: AfterUndo) {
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
    target_after.dimensions.wall_height_mm = 3750;

    let temp = tempfile::tempdir().unwrap();
    let manifest = temp.path().join("project.json");
    let seed = serde_json::to_vec(&serde_json::json!({
        "format": "bendy-dungeon-project",
        "project_version": 3,
        "last_map_id": control.0,
        "maps": [
            { "id": target.0, "name": "Height Target", "records": target_before },
            { "id": control.0, "name": "Height Control", "records": control_before }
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
                super::show(ui.ctx(), editor, None, false);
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
    let enter_height = |h: &mut Harness<'_, Editor>, height: &str| {
        assert!(!h.get_by_label(change).accesskit_node().is_disabled());
        h.get_by_role_and_label(Role::Button, change).click();
        h.run();
        draft(h, "1.2");
        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
        h.run();
        assert!(h
            .get_by_role_and_label(Role::SpinButton, FIELD)
            .is_focused());
        h.key_press(Key::End);
        for _ in 0..5 {
            h.key_press(Key::Backspace);
        }
        h.event(Event::Text(height.into()));
        h.run();
        draft(h, height);
        assert!(!h.get_by_label("Apply").accesskit_node().is_disabled());
    };
    h.run();
    observe(&h, "loaded", (target, target), fresh);
    enter_height(&mut h, "1.5");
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

    let expected: &[_] = match after_undo {
        AfterUndo::SwitchMaps => {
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
            &[(target, false), (control, true), (target, true)]
        }
        AfterUndo::CancelDrafts => {
            let mut cancel = |phase, dismiss: fn(&Harness<'_, Editor>)| {
                enter_height(&mut h, "1.7");
                observe(&h, "draft with Redo pending", (target, target), undone);
                dismiss(&h);
                h.run();
                assert!(h.state().dialog.is_none(), "{phase}");
                observe(&h, phase, (target, target), undone);
            };
            cancel("Cancel", |h| {
                h.get_by_role_and_label(Role::Button, "Cancel").click()
            });
            cancel("Escape", |h| h.key_press(Key::Escape));
            cancel("outside click", |h| {
                h.get_by_label("Wall height: 1.2 (3.000 m)").click()
            });
            &[(target, false), (target, true)]
        }
    };
    h.key_press_modifiers(redo, Key::Z);
    h.run();
    observe(&h, "Redo on target", (target, target), applied);
    assert_eq!(delivered.borrow().as_slice(), expected);

    h.get_by_role_and_label(Role::Button, change).click();
    h.run();
    draft(&h, "1.5");
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
    observe(&h, "reopened dialog", (target, target), applied);
    if let AfterUndo::CancelDrafts = after_undo {
        h.get_by_role_and_label(Role::Button, "Cancel").click();
        h.run();
        assert!(h.state().dialog.is_none());
        observe(&h, "Cancel with Undo pending", (target, target), applied);
    }
    assert_eq!(std::fs::read(manifest).unwrap(), seed);
}

#[test]
fn wall_accepts_hundredths_and_reopens_without_rounding() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};
    let (_temp, mut h) = full_numeric_harness();
    let map = h.state().session.map_id();
    assert_eq!(draft_text(&h), "1.2");
    assert!(h.query_by_label("Exact height").is_none());
    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
    h.run();
    h.event(egui::Event::Text("1.35".into()));
    h.run();
    assert_eq!(draft_text(&h), "1.35");
    assert!(!h.get_by_label("Apply").accesskit_node().is_disabled());
    assert!(h.query_by_label("= 3.375 m").is_some());
    assert_eq!(
        h.state()
            .session
            .map()
            .dungeon()
            .dimensions()
            .wall_height_mm,
        3000
    );
    assert_eq!(h.state().session.revision(), 0);
    h.get_by_role_and_label(Role::Button, "Apply").click();
    h.run();
    let dims = h.state().session.map().dungeon().dimensions();
    assert_eq!(dims.wall_height_mm, 3375);
    assert_eq!(label(dims), "Wall height: 1.35 (3.375 m)");
    assert_eq!(h.state().session.revision(), 1);
    super::ask_wall_height(h.state_mut(), map);
    h.run();
    assert_eq!(draft_text(&h), "1.35");
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
    assert!(h.query_by_label("Exact height").is_none());
    assert_eq!(h.state().session.revision(), 1);
}

#[test]
fn a_wall_between_hundredths_waits_for_a_new_height() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;

    let temp = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(temp.path());
    let map = editor.session.map_id();
    assert!(editor.session.set_wall_height(map, 3860).unwrap());
    super::ask_wall_height(&mut editor, map);
    let mut h = Harness::builder().build_ui_state(
        |ui, editor| super::show(ui.ctx(), editor, None, false),
        editor,
    );
    h.run();
    assert!(h.query_by_label("Type a new height to apply.").is_some());
    assert!(h.query_by_label(HEIGHT_HINT).is_none());
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
    assert!(h.query_by_label("Exact height").is_none());
    assert_eq!(
        h.state()
            .session
            .map()
            .dungeon()
            .dimensions()
            .wall_height_mm,
        3860
    );

    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
    h.run();
    h.event(egui::Event::Text("1.55".into()));
    h.run();
    assert!(h.query_by_label("= 3.875 m").is_some());
    h.get_by_role_and_label(Role::Button, "Apply").click();
    h.run();
    let dims = h.state().session.map().dungeon().dimensions();
    assert_eq!(dims.wall_height_mm, 3875);
}

#[test]
fn fine_brush_and_wall_heights_are_independent() {
    use bdrpg::spatial::Elevation;
    use egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};
    let (_temp, mut h) = full_numeric_harness();
    let brush = Elevation::from_tenths(5).unwrap();
    h.state_mut().session.elevation = brush;
    h.run();
    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
    h.run();
    h.event(egui::Event::Text("1.35".into()));
    h.run();
    assert!(!h.get_by_label("Apply").accesskit_node().is_disabled());
    assert_eq!(h.state().session.elevation, brush);
    h.get_by_label("Apply").click();
    h.run();
    assert_eq!(h.state().session.elevation, brush);
    assert_eq!(
        h.state()
            .session
            .map()
            .dungeon()
            .dimensions()
            .wall_height_mm,
        3375
    );
}

#[test]
fn a_new_project_still_accepts_a_fine_wall_height() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};
    let (temp, mut h) = full_numeric_harness();
    h.state_mut()
        .replace_session(editor_model::Session::create(&temp.path().join("other")).unwrap());
    let map = h.state().session.map_id();
    super::ask_wall_height(h.state_mut(), map);
    h.run();
    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
    h.run();
    h.event(egui::Event::Text("1.35".into()));
    h.run();
    assert!(!h.get_by_label("Apply").accesskit_node().is_disabled());
    assert_eq!(h.state().session.revision(), 0);
    h.get_by_label("Apply").click();
    h.run();
    assert_eq!(
        h.state()
            .session
            .map()
            .dungeon()
            .dimensions()
            .wall_height_mm,
        3375
    );
    assert_eq!(h.state().session.revision(), 1);
}

#[test]
fn nudges_and_drags_follow_the_floor_field() {
    let dims = Dimensions::default();
    assert_eq!(nudged(dims, "1.2", 1), Some(130));
    assert_eq!(nudged(dims, "1.35", -1), Some(130));
    assert_eq!(nudged(dims, "1.35", 1), Some(140));
    assert_eq!(nudged(dims, "0.9", -1), None);
    assert_eq!(nudged(dims, "0.89", -1), None);
    assert_eq!(nudged(dims, "0.89", 1), Some(90));
    assert_eq!(nudged(dims, "39.95", 1), Some(4000));
    assert_eq!(nudged(dims, "40", 1), None);
    assert_eq!(nudged(dims, "1.355", 1), None);
    assert_eq!(nudged(dims, "", 1), None);
    assert_eq!(nudged(dims, "0.8", 1), None);
    assert_eq!(dragged(dims, 1.26), Some(126));
    assert_eq!(dragged(dims, 0.2), Some(89));
    let coarse = Dimensions {
        elevation_mm: 333,
        ..dims
    };
    assert_eq!(dragged(coarse, 1.04), Some(100));
    let fine_ceiling = Dimensions {
        elevation_mm: 300,
        ..dims
    };
    assert_eq!(limits(fine_ceiling).unwrap().1, 3333);
    assert_eq!(entered(fine_ceiling, "33.33"), Some(99_990));
    assert_eq!(nudged(fine_ceiling, "33.3", 1), None);
    assert_eq!(nudged(fine_ceiling, "33.33", -1), Some(3330));
    assert_eq!(dragged(fine_ceiling, 40.0), Some(3333));
    let fives = Dimensions {
        elevation_mm: 5,
        ..dims
    };
    assert_eq!(nudged(fives, "44.02", 1), Some(4410));
    assert_eq!(dragged(fives, 44.03), Some(4404));
}

#[cfg(test)]
fn field_harness(text: &str) -> (tempfile::TempDir, egui_kittest::Harness<'static, Editor>) {
    let temp = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(temp.path());
    let map = editor.session.map_id();
    super::ask_wall_height(&mut editor, map);
    let Some(Dialog::WallHeight(draft)) = editor.dialog.as_mut() else {
        panic!("expected the wall height dialog");
    };
    draft.text = text.into();
    let mut h = egui_kittest::Harness::builder().build_ui_state(
        |ui, editor| super::show(ui.ctx(), editor, None, false),
        editor,
    );
    h.run();
    (temp, h)
}

#[cfg(test)]
fn draft_text(h: &egui_kittest::Harness<'_, Editor>) -> String {
    match h.state().dialog.as_ref() {
        Some(Dialog::WallHeight(draft)) => draft.text.clone(),
        _ => panic!("the wall height dialog must stay open"),
    }
}

#[test]
fn up_and_down_adjust_the_typed_height_by_a_tenth() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    for (start, keys, expected) in [
        ("1.2", &[Key::ArrowUp][..], "1.3"),
        ("1.2", &[Key::ArrowDown, Key::ArrowDown][..], "1.0"),
        ("1.35", &[Key::ArrowUp][..], "1.4"),
        ("1.35", &[Key::ArrowDown][..], "1.3"),
        ("0.9", &[Key::ArrowDown][..], "0.9"),
        ("39.9", &[Key::ArrowUp; 3][..], "40.0"),
        ("1.355", &[Key::ArrowUp][..], "1.355"),
    ] {
        let (_temp, mut h) = field_harness(start);
        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
        h.run();
        assert!(h
            .get_by_role_and_label(Role::SpinButton, FIELD)
            .is_focused());
        for &key in keys {
            h.key_press(key);
            h.run();
        }
        assert_eq!(draft_text(&h), expected, "{start} {keys:?}");
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .dimensions()
                .wall_height_mm,
            3000,
            "only Apply changes the wall"
        );
    }
}

#[test]
fn the_arrows_step_the_height_and_stop_at_the_range() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};

    let (_temp, mut h) = field_harness("1.25");
    h.get_by_role_and_label(Role::Button, "Increase height")
        .click();
    h.run();
    assert_eq!(draft_text(&h), "1.3");
    h.get_by_role_and_label(Role::Button, "Decrease height")
        .click();
    h.run();
    h.get_by_role_and_label(Role::Button, "Decrease height")
        .click();
    h.run();
    assert_eq!(draft_text(&h), "1.1");
    h.get_by_role_and_label(Role::Button, "Apply").click();
    h.run();
    assert_eq!(
        h.state()
            .session
            .map()
            .dungeon()
            .dimensions()
            .wall_height_mm,
        2750
    );

    let (_temp, h) = field_harness("0.9");
    let down = h.get_by_role_and_label(Role::Button, "Decrease height");
    assert!(down.accesskit_node().is_disabled());
    let (_temp, h) = field_harness("1.355");
    for name in ["Increase height", "Decrease height"] {
        let arrow = h.get_by_role_and_label(Role::Button, name);
        assert!(
            arrow.accesskit_node().is_disabled(),
            "a refused height has no arrows"
        );
    }
}

#[test]
fn accessibility_steps_to_next_tenth_and_accepts_hundredths() {
    use egui::accesskit::{Action, ActionData, ActionRequest, Role};
    use egui_kittest::kittest::{NodeT, Queryable};

    let (_temp, mut h) = field_harness("1.2");
    let field = h.get_by_role_and_label(Role::SpinButton, FIELD);
    assert_eq!(field.accesskit_node().numeric_value_step(), Some(0.1));
    let (target_node, target_tree) = field.accesskit_node().locate();
    let request = |action, data| {
        egui::Event::AccessKitActionRequest(ActionRequest {
            action,
            target_node,
            target_tree,
            data,
        })
    };
    h.event(request(Action::Increment, None));
    h.run();
    assert_eq!(draft_text(&h), "1.3");
    h.event(request(
        Action::SetValue,
        Some(ActionData::NumericValue(1.35)),
    ));
    h.run();
    assert_eq!(draft_text(&h), "1.35");
    h.event(request(Action::Increment, None));
    h.run();
    assert_eq!(draft_text(&h), "1.4");
    h.event(request(
        Action::SetValue,
        Some(ActionData::NumericValue(1.355)),
    ));
    h.run();
    assert_eq!(draft_text(&h), "1.4", "refused thousandths");
    h.event(request(
        Action::SetValue,
        Some(ActionData::NumericValue(1.6)),
    ));
    h.run();
    assert_eq!(draft_text(&h), "1.6");
    h.event(request(Action::Decrement, None));
    h.run();
    assert_eq!(draft_text(&h), "1.5");
}

#[test]
fn dragging_the_height_stays_a_draft_until_apply() {
    use egui::accesskit::Role;
    use egui::{Event, Modifiers, PointerButton};
    use egui_kittest::kittest::{NodeT, Queryable};

    for scale in [1., 1.5] {
        let (_temp, mut h) = field_harness("1.2");
        h.set_size(egui::vec2(1366., 768.) / scale);
        h.set_pixels_per_point(scale);
        h.run();
        let start = h
            .get_by_role_and_label(Role::SpinButton, FIELD)
            .rect()
            .center();
        h.event(Event::PointerMoved(start));
        h.run();
        h.event(Event::PointerButton {
            pos: start,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        h.step();

        // Start a real drag; sample small increments to distinguish fine
        // precision from DragValue's smart aim choosing a whole tenth.
        let mut fine = None;
        for offset in (12..=45).step_by(3) {
            let pos = start + egui::vec2(offset as f32, 0.);
            h.event(Event::PointerMoved(pos));
            h.step();
            let ticks = parse(&draft_text(&h)).unwrap();
            assert_eq!(h.state().session.revision(), 0, "{scale}×");
            assert_eq!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .dimensions()
                    .wall_height_mm,
                3000
            );
            if ticks > 120 && !ticks.is_multiple_of(10) {
                fine = Some((pos, ticks));
                break;
            }
        }
        let (pos, ticks) = fine.expect("drag must reach a fine wall height");
        h.event(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        });
        h.run();
        assert_eq!(parse(&draft_text(&h)), Some(ticks), "{scale}×");
        assert_eq!(h.state().session.revision(), 0);
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .dimensions()
                .wall_height_mm,
            3000
        );
        assert!(!h.get_by_label("Apply").accesskit_node().is_disabled());

        h.get_by_label("Apply").click();
        h.run();
        assert!(h.state().dialog.is_none());
        // At the default 250 mm elevation scale, every hundredth is 25 mm.
        let session = &h.state().session;
        assert_eq!(
            session.map().dungeon().dimensions().wall_height_mm,
            ticks * 25,
            "{scale}×"
        );
        assert_eq!(session.revision(), 1);
    }
}

#[cfg(test)]
fn press(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn typing_tab_and_nudges_in_one_batch_apply_in_order() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    let text = |s: &str| Event::Text(s.into());
    for (events, expected) in [
        (vec![text("1.5"), press(Key::ArrowUp)], "1.6"),
        (vec![press(Key::ArrowUp), text("5")], "5"),
        (
            vec![
                press(Key::End),
                press(Key::Backspace),
                text("4"),
                press(Key::ArrowUp),
            ],
            "1.5",
        ),
        (vec![press(Key::End), text("5"), press(Key::Tab)], "1.25"),
        (vec![text("2"), press(Key::Tab)], "2"),
        (vec![text("2"), press(Key::ArrowUp), press(Key::Tab)], "2.1"),
        (vec![press(Key::ArrowUp), press(Key::Tab)], "1.3"),
        (
            vec![
                press(Key::ArrowUp),
                press(Key::ArrowDown),
                press(Key::ArrowUp),
            ],
            "1.3",
        ),
    ] {
        let (_temp, mut h) = field_harness("1.2");
        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
        h.run();
        let shown = format!("{events:?}");
        h.input_mut().events.extend(events);
        h.step();
        h.run();
        assert_eq!(draft_text(&h), expected, "{shown}");
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .dimensions()
                .wall_height_mm,
            3000
        );
    }
}

#[test]
fn tab_or_a_click_then_typing_in_one_batch_types_into_the_field() {
    use egui::accesskit::Role;
    use egui::PointerButton;
    use egui_kittest::kittest::Queryable;

    let (_temp, mut h) = field_harness("1.2");
    h.input_mut()
        .events
        .extend([press(Key::Tab), Event::Text("2".into())]);
    h.step();
    h.run();
    assert_eq!(draft_text(&h), "2");

    let (_temp, mut h) = field_harness("1.2");
    let pos = h
        .get_by_role_and_label(Role::SpinButton, FIELD)
        .rect()
        .center();
    h.event(Event::PointerMoved(pos));
    h.run();
    h.input_mut()
        .events
        .extend([true, false].map(|pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }));
    h.input_mut().events.push(Event::Text("2".into()));
    h.step();
    h.run();
    assert_eq!(draft_text(&h), "2", "a click and typing in one batch");
    assert!(h
        .get_by_role_and_label(Role::SpinButton, FIELD)
        .is_focused());
}

#[test]
fn undo_steps_back_through_a_nudge() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    let (_temp, mut h) = field_harness("1.2");
    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
    h.run();
    h.event(Event::Text("2".into()));
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    assert_eq!(draft_text(&h), "2.1");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run();
    assert_eq!(draft_text(&h), "2");
}

#[cfg(test)]
fn shift_tab() -> Event {
    Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::SHIFT,
    }
}

#[test]
fn keys_after_tab_or_enter_in_one_batch_leave_the_field_alone() {
    use egui::accesskit::Role;
    use egui::ImeEvent;
    use egui_kittest::kittest::Queryable;

    let text = |s: &str| Event::Text(s.into());
    for (events, expected, canceled) in [
        (vec![press(Key::Tab), text("2")], "1.2", false),
        (vec![press(Key::Tab), press(Key::ArrowUp)], "1.2", false),
        (vec![press(Key::Tab), press(Key::Space)], "1.2", true),
        (vec![press(Key::Tab), press(Key::Enter)], "1.2", true),
        (vec![shift_tab(), text("2")], "1.2", false),
        (vec![shift_tab(), press(Key::ArrowUp)], "1.2", false),
        (
            vec![text("5"), press(Key::Enter), press(Key::ArrowUp)],
            "5",
            false,
        ),
        (
            vec![text("5"), press(Key::Tab), press(Key::ArrowUp)],
            "5",
            false,
        ),
        (
            vec![press(Key::ArrowUp), text("5"), press(Key::Tab)],
            "5",
            false,
        ),
        (
            vec![
                text("5"),
                press(Key::ArrowUp),
                press(Key::Enter),
                press(Key::ArrowUp),
            ],
            "5.1",
            false,
        ),
        (
            vec![
                press(Key::ArrowUp),
                Event::Ime(ImeEvent::Commit("5".into())),
            ],
            "5",
            false,
        ),
    ] {
        let (_temp, mut h) = field_harness("1.2");
        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
        h.run();
        let shown = format!("{events:?}");
        h.input_mut().events.extend(events);
        h.step();
        h.run();
        assert_eq!(h.state().session.revision(), 0, "{shown}");
        if canceled {
            assert!(
                h.state().dialog.is_none(),
                "{shown}: unchanged draft skips disabled Apply and reaches Cancel"
            );
        } else {
            assert_eq!(draft_text(&h), expected, "{shown}");
        }
    }
}

#[test]
fn shift_tab_back_into_the_field_selects_the_number() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    let (_temp, mut h) = field_harness("1.2");
    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
    h.run();
    h.event(Event::Text("3".into()));
    h.run();
    h.key_press(Key::Tab);
    h.run();
    assert!(!h
        .get_by_role_and_label(Role::SpinButton, FIELD)
        .is_focused());
    h.event(shift_tab());
    h.run();
    assert!(h
        .get_by_role_and_label(Role::SpinButton, FIELD)
        .is_focused());
    h.event(Event::Text("7".into()));
    h.run();
    assert_eq!(draft_text(&h), "7");
}

#[test]
fn a_click_and_keys_in_one_batch_reach_the_field_in_the_full_workspace() {
    use egui::accesskit::Role;
    use egui::PointerButton;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    let text = |s: &str| Event::Text(s.into());
    for (keys, expected, focused) in [
        (vec![press(Key::ArrowUp)], "1.3", Some(true)),
        (vec![press(Key::ArrowDown)], "1.1", Some(true)),
        (vec![text("5"), press(Key::ArrowDown)], "4.9", Some(true)),
        (vec![text("5")], "5", Some(true)),
        (
            vec![press(Key::ArrowUp), press(Key::Tab)],
            "1.3",
            Some(false),
        ),
        (vec![text("5"), press(Key::Tab)], "5", Some(false)),
        (vec![press(Key::Tab)], "1.2", Some(false)),
        (
            vec![press(Key::ArrowUp), press(Key::Tab), press(Key::Space)],
            "1.3",
            Some(false),
        ),
        (
            vec![
                text("5"),
                press(Key::ArrowUp),
                Event::Ime(egui::ImeEvent::Preedit {
                    text: "7".into(),
                    active_range_chars: None,
                }),
                press(Key::Tab),
            ],
            "5.1",
            Some(false),
        ),
        (
            vec![
                Event::Ime(egui::ImeEvent::Commit("5".into())),
                press(Key::ArrowUp),
                press(Key::Tab),
            ],
            "5.1",
            Some(false),
        ),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(temp.path());
        let map = editor.session.map_id();
        super::ask_wall_height(&mut editor, map);
        // The whole workspace sits around the dialog, so an arrow key has somewhere to go.
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280., 720.))
            .build_ui_state(
                |ui, editor| {
                    crate::shortcuts::route(ui.ctx(), editor);
                    crate::workspace::show(ui, editor);
                    super::show(ui.ctx(), editor, None, false);
                },
                editor,
            );
        h.run();
        let pos = h
            .get_by_role_and_label(Role::SpinButton, FIELD)
            .rect()
            .center();
        h.event(Event::PointerMoved(pos));
        h.run();
        let activates_apply = keys.iter().any(|event| {
            matches!(
                event,
                Event::Key {
                    key: Key::Space,
                    pressed: true,
                    ..
                }
            )
        });
        let shown = format!("{keys:?}");
        h.input_mut()
            .events
            .extend([true, false].map(|pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }));
        h.input_mut().events.extend(keys);
        h.step();
        h.run();
        assert_eq!(draft_text(&h), expected, "click, {shown}");
        assert_eq!(h.state().session.revision(), 0);
        // The opening click owns the edit prefix; Tab must actually leave the field.
        if let Some(focused) = focused {
            assert_eq!(
                h.get_by_role_and_label(Role::SpinButton, FIELD)
                    .is_focused(),
                focused,
                "click, {shown}"
            );
            if !focused {
                assert!(
                    h.get_by_label(if expected == "1.2" { "Cancel" } else { "Apply" })
                        .is_focused(),
                    "click, {shown}: Tab reaches the enabled successor"
                );
            }
        }
        if activates_apply {
            // Guarded Apply cannot borrow the completed click on the field.
            // The forwarded Space did not author the wall; a fresh Space on
            // the focused button can now apply the settled draft.
            assert_eq!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .dimensions()
                    .wall_height_mm,
                3000
            );
            h.key_press(Key::Space);
            h.run();
            assert!(
                h.state().dialog.is_none(),
                "click, {shown}: deliberate Apply"
            );
            assert_eq!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .dimensions()
                    .wall_height_mm,
                3250
            );
            assert_eq!(h.state().session.revision(), 1);
        }
    }
}

#[cfg(test)]
fn full_numeric_harness() -> (tempfile::TempDir, egui_kittest::Harness<'static, Editor>) {
    let temp = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(temp.path());
    let map = editor.session.map_id();
    super::ask_wall_height(&mut editor, map);
    let mut h = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1280., 720.))
        .build_ui_state(
            |ui, editor| {
                crate::shortcuts::route(ui.ctx(), editor);
                crate::workspace::show(ui, editor);
                super::show(ui.ctx(), editor, None, false);
            },
            editor,
        );
    h.run();
    (temp, h)
}

#[test]
fn wall_numeric_draft_orders_ime_commits_nudges_and_tab_in_the_workspace() {
    use egui::{accesskit::Role, ImeEvent};
    use egui_kittest::kittest::Queryable;

    let ime = |text: &str| Event::Ime(ImeEvent::Commit(text.into()));
    let preedit = |text: &str| {
        Event::Ime(ImeEvent::Preedit {
            text: text.into(),
            active_range_chars: None,
        })
    };
    for (events, expected, leaving) in [
        (vec![ime("5"), press(Key::ArrowUp)], "5.1", false),
        (
            vec![Event::Text("5".into()), press(Key::ArrowUp), ime("6")],
            "5.16",
            false,
        ),
        (
            vec![press(Key::ArrowUp), press(Key::Tab), ime("5")],
            "1.3",
            true,
        ),
        (
            vec![preedit("5"), ime("5"), press(Key::ArrowUp)],
            "5.1",
            false,
        ),
        (vec![ime(""), press(Key::ArrowUp)], "1.3", false),
        (
            vec![
                Event::Text("5".into()),
                press(Key::ArrowUp),
                preedit("7"),
                press(Key::Tab),
            ],
            "5.1",
            true,
        ),
        (
            vec![
                Event::Text("5".into()),
                preedit("7"),
                press(Key::Enter),
                ime("6"),
            ],
            "5",
            true,
        ),
    ] {
        for split in [false, true] {
            let (_tmp, mut h) = full_numeric_harness();
            h.get_by_role_and_label(Role::SpinButton, FIELD).click();
            h.run();
            let case = format!("split={split}, {events:?}");
            for event in events.iter().cloned() {
                h.input_mut().events.push(event);
                if split {
                    h.step();
                }
            }
            if !split {
                h.step();
            }
            h.run();
            assert_eq!(draft_text(&h), expected, "{case}");
            assert_eq!(
                h.get_by_role_and_label(Role::SpinButton, FIELD)
                    .is_focused(),
                !leaving,
                "{case}"
            );
            let session = &h.state().session;
            assert_eq!(
                session.map().dungeon().dimensions().wall_height_mm,
                3000,
                "{case}"
            );
            assert_eq!(session.revision(), 0, "{case}");
            assert!(!session.unsaved(), "{case}");
            h.get_by_role_and_label(Role::Button, "Apply").click();
            h.run();
            assert_eq!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .dimensions()
                    .wall_height_mm,
                entered(Dimensions::default(), expected).unwrap(),
                "{case}"
            );
            assert_eq!(h.state().session.revision(), 1, "{case}");
        }
    }
}

#[test]
fn wall_live_preedit_stays_a_draft_and_cannot_escape_its_prompt() {
    use egui::{accesskit::Role, ImeEvent};
    use egui_kittest::kittest::{NodeT, Queryable};
    let (_tmp, mut h) = full_numeric_harness();
    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
    h.run();
    // A committed edit, selection, then native preedit in one pass. Leaving
    // that composition must preserve the committed draft, not its candidate.
    h.input_mut().events.extend([
        Event::Text("1.3".into()),
        Event::Key {
            key: Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND | Modifiers::CTRL,
        },
        Event::Ime(ImeEvent::Preedit {
            text: "5".into(),
            active_range_chars: None,
        }),
    ]);
    h.step();
    h.run();
    assert_eq!(draft_text(&h), "5");
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
    assert_eq!(
        h.state()
            .session
            .map()
            .dungeon()
            .dimensions()
            .wall_height_mm,
        3000
    );
    h.input_mut()
        .events
        .extend([press(Key::Tab), Event::Ime(ImeEvent::Commit("5".into()))]);
    h.step();
    h.run();
    assert_eq!(draft_text(&h), "1.3");
    assert_eq!(h.state().session.revision(), 0);
    h.key_press(Key::Escape);
    h.run();
    assert!(h.state().dialog.is_none());
    let map = h.state().session.map_id();
    super::ask_wall_height(h.state_mut(), map);
    h.run();
    assert_eq!(draft_text(&h), "1.2");
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
}

#[test]
fn opening_shift_tab_with_keys_reaches_the_split_workspace_predecessor() {
    use egui::{accesskit::Role, PointerButton};
    use egui_kittest::kittest::Queryable;

    let mut outcomes = Vec::new();
    for split in [true, false] {
        let (_tmp, mut h) = full_numeric_harness();
        let field = h.get_by_role_and_label(Role::SpinButton, FIELD);
        let pos = field.rect().center();
        h.event(Event::PointerMoved(pos));
        h.run();
        for pressed in [true, false] {
            h.input_mut().events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        if split {
            h.step();
            h.run();
        }
        h.input_mut()
            .events
            .extend([press(Key::ArrowUp), shift_tab()]);
        h.step();
        h.run();
        assert_eq!(draft_text(&h), "1.3", "split={split}");
        assert!(
            !h.get_by_role_and_label(Role::SpinButton, FIELD)
                .is_focused(),
            "split={split}"
        );
        outcomes.push(h.ctx.memory(|mem| mem.focused()));
    }
    assert!(
        outcomes[0].is_some(),
        "the split gesture has a native predecessor"
    );
    assert_eq!(
        outcomes[0], outcomes[1],
        "opening Shift-Tab uses the native predecessor"
    );
}

#[test]
fn opening_wall_click_preserves_the_caret_across_the_next_text_batch() {
    use egui::{accesskit::Role, PointerButton};
    use egui_kittest::kittest::Queryable;

    for initial in ["1.2", "1.35", "1.355", ""] {
        for split in [false, true] {
            let (_tmp, mut h) = full_numeric_harness();
            let Some(Dialog::WallHeight(draft)) = h.state_mut().dialog.as_mut() else {
                panic!("wall draft");
            };
            draft.text = initial.into();
            h.run();
            let pos = h
                .get_by_role_and_label(Role::SpinButton, FIELD)
                .rect()
                .center();
            h.event(Event::PointerMoved(pos));
            h.run();
            for pressed in [true, false] {
                h.input_mut().events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
            }
            if split {
                h.step();
                h.run();
            }
            h.input_mut().events.push(Event::Text("1.".into()));
            h.step();
            h.run();
            assert_eq!(draft_text(&h), "1.", "{initial:?} split={split}");
            h.event(Event::Text("5".into()));
            h.run();
            assert_eq!(draft_text(&h), "1.5", "{initial:?} split={split}");
            assert_eq!(h.state().session.revision(), 0);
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
        }
    }
}

#[test]
fn wall_new_preedit_after_native_commit_preserves_the_latest_draft_on_exit() {
    use egui::{accesskit::Role, ImeEvent};
    use egui_kittest::kittest::Queryable;
    for split in [false, true] {
        for boundary in [Key::Tab, Key::Enter] {
            let (_tmp, mut h) = full_numeric_harness();
            h.get_by_role_and_label(Role::SpinButton, FIELD).click();
            h.run();
            h.event(Event::Ime(ImeEvent::Preedit {
                text: "5".into(),
                active_range_chars: None,
            }));
            h.run();
            assert_eq!(draft_text(&h), "5");
            for event in [
                Event::Ime(ImeEvent::Commit("5".into())),
                Event::Ime(ImeEvent::Preedit {
                    text: "6".into(),
                    active_range_chars: None,
                }),
                press(boundary),
                Event::Ime(ImeEvent::Commit("7".into())),
            ] {
                h.input_mut().events.push(event);
                if split {
                    h.step();
                }
            }
            if !split {
                h.step();
            }
            h.run();
            assert_eq!(draft_text(&h), "5", "split={split}, {boundary:?}");
            assert_eq!(h.state().session.revision(), 0);
        }
    }
}

#[test]
fn wall_native_composition_undo_never_recovers_a_long_lived_preedit_candidate() {
    use egui::{accesskit::Role, ImeEvent};
    use egui_kittest::kittest::{NodeT, Queryable};
    let (_tmp, mut h) = full_numeric_harness();
    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
    h.run();
    h.event(Event::Ime(ImeEvent::Preedit {
        text: "5".into(),
        active_range_chars: None,
    }));
    h.run();
    h.run_steps(8);
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
    h.event(Event::Ime(ImeEvent::Commit("6".into())));
    h.run();
    assert_eq!(draft_text(&h), "6");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run();
    assert_eq!(draft_text(&h), "1.2");
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
    assert_eq!(h.state().session.revision(), 0);
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    h.run();
    assert_eq!(draft_text(&h), "6");
    assert_eq!(h.state().session.revision(), 0);
}

#[test]
fn opening_reverse_tab_forwards_space_to_the_native_cancel_control() {
    use egui::{accesskit::Role, PointerButton};
    use egui_kittest::kittest::Queryable;
    for split in [false, true] {
        let (_tmp, mut h) = full_numeric_harness();
        let pos = h
            .get_by_role_and_label(Role::SpinButton, FIELD)
            .rect()
            .center();
        h.event(Event::PointerMoved(pos));
        h.run();
        for pressed in [true, false] {
            h.input_mut().events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        if split {
            h.step();
            h.run();
        }
        h.input_mut()
            .events
            .extend([press(Key::ArrowUp), shift_tab()]);
        if split {
            h.step();
            h.run();
            assert_eq!(draft_text(&h), "1.3");
            assert!(
                h.get_by_label("Cancel").is_focused(),
                "native reverse predecessor"
            );
        }
        h.input_mut().events.push(press(Key::Space));
        h.step();
        h.run();
        assert!(
            h.state().dialog.is_none(),
            "split={split}: Space reaches Cancel"
        );
        assert_eq!(h.state().session.revision(), 0);
    }
}

#[test]
fn wall_opening_reverse_tab_suffix_is_not_replayed_into_a_replaced_prompt() {
    use egui::{accesskit::Role, PointerButton};
    use egui_kittest::kittest::Queryable;
    let (_tmp, mut h) = full_numeric_harness();
    h.ctx
        .options_mut(|options| options.max_passes = 1.try_into().unwrap());
    let pos = h
        .get_by_role_and_label(Role::SpinButton, FIELD)
        .rect()
        .center();
    h.event(Event::PointerMoved(pos));
    h.run();
    for pressed in [true, false] {
        h.input_mut().events.push(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    h.input_mut()
        .events
        .extend([Event::Text("1.5".into()), shift_tab(), press(Key::Space)]);
    h.step();
    assert_eq!(draft_text(&h), "1.5");
    let old_prompt = h.state().prompt;
    let map = h.state().session.map_id();
    super::ask_wall_height(h.state_mut(), map);
    assert_ne!(h.state().prompt, old_prompt);
    h.run_steps(4);
    assert_eq!(draft_text(&h), "1.2");
    assert_eq!(h.state().session.revision(), 0);
}

#[test]
fn wall_uncommitted_preedit_enter_then_commit_does_not_enable_apply() {
    use egui::{accesskit::Role, ImeEvent};
    use egui_kittest::kittest::{NodeT, Queryable};
    for split in [false, true] {
        let (_tmp, mut h) = full_numeric_harness();
        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
        h.run();
        for event in [
            Event::Ime(ImeEvent::Preedit {
                text: "5".into(),
                active_range_chars: None,
            }),
            press(Key::Enter),
            Event::Ime(ImeEvent::Commit("6".into())),
        ] {
            h.input_mut().events.push(event);
            if split {
                h.step();
            }
        }
        if !split {
            h.step();
        }
        h.run();
        assert_eq!(draft_text(&h), "1.2", "split={split}");
        assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
        assert_eq!(h.state().session.revision(), 0);
    }
}

#[test]
fn wall_same_field_pointer_interrupts_preedit_without_applying_candidate() {
    use egui::{accesskit::Role, ImeEvent, PointerButton};
    use egui_kittest::kittest::{NodeT, Queryable};
    for split in [false, true] {
        for terminal in [
            ImeEvent::Preedit {
                text: String::new(),
                active_range_chars: None,
            },
            ImeEvent::Commit("3".into()),
        ] {
            let (_tmp, mut h) = full_numeric_harness();
            h.get_by_role_and_label(Role::SpinButton, FIELD).click();
            h.run();
            h.event(Event::Text("1.3".into()));
            h.run();
            h.key_press_modifiers(Modifiers::COMMAND, Key::A);
            h.run();
            h.event(Event::Ime(ImeEvent::Preedit {
                text: "2".into(),
                active_range_chars: None,
            }));
            h.run();
            assert_eq!(draft_text(&h), "2");
            assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
            let rect = h.get_by_role_and_label(Role::SpinButton, FIELD).rect();
            let pos = egui::pos2(rect.right() - 2.0, rect.center().y);
            h.event(Event::PointerMoved(pos));
            h.run();
            for event in [
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::NONE,
                },
                Event::Ime(terminal.clone()),
            ] {
                h.input_mut().events.push(event);
                if split {
                    h.step();
                }
            }
            if !split {
                h.step();
            }
            h.run();
            assert_eq!(draft_text(&h), "1.3", "split={split}, {terminal:?}");
            assert_eq!(h.state().session.revision(), 0);
            h.get_by_label("Apply").click();
            h.run();
            assert_eq!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .dimensions()
                    .wall_height_mm,
                3250
            );
            assert_eq!(h.state().session.revision(), 1);
        }
    }
}

#[test]
fn wall_pointer_blur_preserves_closed_prefix_before_live_preedit() {
    use egui::{accesskit::Role, ImeEvent, PointerButton};
    use egui_kittest::kittest::Queryable;
    for split in [false, true] {
        for native in [false, true] {
            let (_tmp, mut h) = full_numeric_harness();
            h.get_by_role_and_label(Role::SpinButton, FIELD).click();
            h.run();
            h.event(Event::Text("1.3".into()));
            h.run();
            h.key_press_modifiers(Modifiers::COMMAND, Key::A);
            h.run();
            let preedit = |s: &str| {
                Event::Ime(ImeEvent::Preedit {
                    text: s.into(),
                    active_range_chars: None,
                })
            };
            let select_all = Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::COMMAND | Modifiers::CTRL,
            };
            if native {
                h.event(preedit("2"));
                h.run();
                assert_eq!(draft_text(&h), "2");
            }
            let pos = h.get_by_label("Increase height").rect().center();
            h.event(Event::PointerMoved(pos));
            h.run();
            let committed = if native {
                Event::Ime(ImeEvent::Commit("1.5".into()))
            } else {
                Event::Text("1.5".into())
            };
            for event in [
                committed,
                select_all,
                preedit("7"),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::NONE,
                },
            ] {
                h.input_mut().events.push(event);
                if split {
                    h.step();
                }
            }
            if !split {
                h.step();
            }
            h.run();
            assert_eq!(draft_text(&h), "1.5", "split={split}, native={native}");
            assert_eq!(h.state().session.revision(), 0);
            h.get_by_label("Apply").click();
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
            assert_eq!(h.state().session.revision(), 1);
        }
    }
}

#[test]
fn wall_interrupted_preedit_releases_the_terminal_guard_in_order() {
    use egui::{accesskit::Role, ImeEvent, PointerButton};
    use egui_kittest::kittest::Queryable;
    for terminal in [
        ImeEvent::Preedit {
            text: String::new(),
            active_range_chars: None,
        },
        ImeEvent::Commit(String::new()),
        ImeEvent::Commit("3".into()),
    ] {
        for schedule in 0..3 {
            let (_tmp, mut h) = full_numeric_harness();
            h.get_by_role_and_label(Role::SpinButton, FIELD).click();
            h.run();
            h.event(Event::Text("1.3".into()));
            h.run();
            h.key_press_modifiers(Modifiers::COMMAND, Key::A);
            h.run();
            h.event(Event::Ime(ImeEvent::Preedit {
                text: "2".into(),
                active_range_chars: None,
            }));
            h.run();
            assert_eq!(draft_text(&h), "2");
            let rect = h.get_by_role_and_label(Role::SpinButton, FIELD).rect();
            let pos = egui::pos2(rect.right() - 2.0, rect.center().y);
            h.event(Event::PointerMoved(pos));
            h.run();
            for pressed in [true, false] {
                h.input_mut().events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
                if schedule == 2 {
                    h.step();
                }
            }
            h.input_mut().events.push(Event::Ime(terminal.clone()));
            // 0: terminal and subsequent distinct Commit share the click
            // batch; 1: terminal shares click then next Commit is delayed;
            // 2: press, release, terminal and next Commit are all split.
            if schedule != 0 {
                h.step();
                h.run();
                assert_eq!(draft_text(&h), "1.3", "{terminal:?}, schedule={schedule}");
            }
            h.input_mut().events.extend([
                Event::Key {
                    key: Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::COMMAND | Modifiers::CTRL,
                },
                Event::Ime(ImeEvent::Commit("1.5".into())),
            ]);
            h.step();
            h.run();
            assert_eq!(draft_text(&h), "1.5", "{terminal:?}, schedule={schedule}");
            assert_eq!(h.state().session.revision(), 0);
            h.get_by_label("Apply").click();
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
            assert_eq!(h.state().session.revision(), 1);
        }
    }
}

#[test]
fn wall_fresh_ime_after_an_ordinary_caret_click_is_not_an_interruption() {
    use egui::{accesskit::Role, ImeEvent, PointerButton};
    use egui_kittest::kittest::Queryable;
    for split in [false, true] {
        for preedit in [false, true] {
            let (_tmp, mut h) = full_numeric_harness();
            h.get_by_role_and_label(Role::SpinButton, FIELD).click();
            h.run();
            h.event(Event::Text("1.3".into()));
            h.run();
            let rect = h.get_by_role_and_label(Role::SpinButton, FIELD).rect();
            let pos = egui::pos2(rect.right() - 2.0, rect.center().y);
            h.event(Event::PointerMoved(pos));
            h.run();
            for pressed in [true, false] {
                h.input_mut().events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
                if split {
                    h.step();
                }
            }
            // Empty integration noise does not invent a live composition.
            let mut events = vec![Event::Ime(ImeEvent::Preedit {
                text: String::new(),
                active_range_chars: None,
            })];
            if preedit {
                events.push(Event::Ime(ImeEvent::Preedit {
                    text: "7".into(),
                    active_range_chars: None,
                }));
            }
            events.push(Event::Ime(ImeEvent::Commit("5".into())));
            for event in events {
                h.input_mut().events.push(event);
                if split {
                    h.step();
                }
            }
            if !split {
                h.step();
            }
            h.run();
            assert_eq!(draft_text(&h), "1.35", "split={split}, preedit={preedit}");
            assert_eq!(h.state().session.revision(), 0);
            h.get_by_label("Apply").click();
            h.run();
            assert_eq!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .dimensions()
                    .wall_height_mm,
                3375
            );
            assert_eq!(h.state().session.revision(), 1);
        }
    }
}

#[test]
fn wall_interrupted_preedit_does_not_poison_a_new_edit_session() {
    use egui::{accesskit::Role, ImeEvent, PointerButton};
    use egui_kittest::kittest::Queryable;
    for new_prompt in [false, true] {
        let (_tmp, mut h) = full_numeric_harness();
        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
        h.run();
        h.event(Event::Ime(ImeEvent::Preedit {
            text: "2".into(),
            active_range_chars: None,
        }));
        h.run();
        let rect = h.get_by_role_and_label(Role::SpinButton, FIELD).rect();
        let pos = egui::pos2(rect.right() - 2.0, rect.center().y);
        h.event(Event::PointerMoved(pos));
        h.run();
        for pressed in [true, false] {
            h.input_mut().events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        h.step();
        h.run();
        assert_eq!(draft_text(&h), "1.2");
        // No terminal was observed before leaving this prompt. The new
        // verified editing owner is not entitled to the old session's guard.
        if new_prompt {
            h.key_press(Key::Escape);
            h.run();
            assert!(h.state().dialog.is_none());
            let map = h.state().session.map_id();
            super::ask_wall_height(h.state_mut(), map);
            h.run();
        } else {
            h.key_press(Key::Tab);
            h.run();
            assert!(!h
                .get_by_role_and_label(Role::SpinButton, FIELD)
                .is_focused());
        }
        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
        h.run();
        h.event(Event::Ime(ImeEvent::Commit("1.5".into())));
        h.run();
        assert_eq!(draft_text(&h), "1.5");
        assert_eq!(h.state().session.revision(), 0);
    }
}

#[test]
fn replacing_pending_wall_reverse_tab_with_other_or_no_modal_purges_old_focus() {
    use egui::{accesskit::Role, PointerButton};
    use egui_kittest::kittest::Queryable;
    for replacement in [false, true] {
        let (_tmp, mut h) = full_numeric_harness();
        h.ctx
            .options_mut(|options| options.max_passes = 1.try_into().unwrap());
        let pos = h
            .get_by_role_and_label(Role::SpinButton, FIELD)
            .rect()
            .center();
        h.event(Event::PointerMoved(pos));
        h.run();
        for pressed in [true, false] {
            h.input_mut().events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        h.input_mut()
            .events
            .extend([Event::Text("1.5".into()), shift_tab(), press(Key::Space)]);
        h.step();
        assert_eq!(draft_text(&h), "1.5");
        if replacement {
            h.state_mut().ask(Dialog::Warning {
                saved: false,
                note: "Replacement warning".into(),
                then: None,
            });
        } else {
            h.state_mut().dialog = None;
        }
        h.run_steps(4);
        if replacement {
            assert!(matches!(h.state().dialog, Some(Dialog::Warning { .. })));
            assert!(h.get_by_label("Replacement warning").rect().is_positive());
        } else {
            assert!(h.state().dialog.is_none());
        }
        assert_eq!(h.state().session.revision(), 0);
    }
}

#[test]
fn wall_held_selection_drag_interrupts_an_active_preedit_before_terminal() {
    use egui::{accesskit::Role, ImeEvent, PointerButton};
    use egui_kittest::kittest::{NodeT, Queryable};
    let (_tmp, mut h) = full_numeric_harness();
    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
    h.run();
    h.event(Event::Text("1.3".into()));
    h.run();
    let rect = h.get_by_role_and_label(Role::SpinButton, FIELD).rect();
    let start = egui::pos2(rect.right() - 2.0, rect.center().y);
    let end = egui::pos2(rect.left() + 2.0, rect.center().y);
    h.event(Event::PointerMoved(start));
    h.run();
    h.input_mut().events.push(Event::PointerButton {
        pos: start,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    h.step();
    assert!(h.ctx.input(|i| i.pointer.primary_down()));
    h.input_mut().events.push(Event::Ime(ImeEvent::Preedit {
        text: "2".into(),
        active_range_chars: None,
    }));
    h.step();
    assert_eq!(draft_text(&h), "1.32");
    assert!(h.get_by_label("Apply").accesskit_node().is_disabled());
    // This pass has only motion, not a new press or release. Native egui
    // changes its selection while the already-held field is being dragged.
    h.input_mut().events.push(Event::PointerMoved(end));
    h.step();
    assert!(h.ctx.input(|i| i.pointer.primary_down()));
    assert!(h.ctx.interaction_snapshot(|hit| hit.dragged.is_some()));
    assert_eq!(draft_text(&h), "1.3");
    h.input_mut().events.push(Event::PointerButton {
        pos: end,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    h.step();
    h.event(Event::Ime(ImeEvent::Commit("4".into())));
    h.run();
    assert_eq!(draft_text(&h), "1.3");
    assert_eq!(h.state().session.revision(), 0);
    h.get_by_label("Apply").click();
    h.run();
    assert_eq!(
        h.state()
            .session
            .map()
            .dungeon()
            .dimensions()
            .wall_height_mm,
        3250
    );
    assert_eq!(h.state().session.revision(), 1);
}

#[cfg(test)]
fn wall_pointer(h: &mut egui_kittest::Harness<'_, Editor>, pos: egui::Pos2, pressed: bool) {
    h.input_mut().events.extend([
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        },
    ]);
}

#[cfg(test)]
fn wall_preedit(s: &str) -> Event {
    Event::Ime(egui::ImeEvent::Preedit {
        text: s.into(),
        active_range_chars: None,
    })
}

#[cfg(test)]
fn wall_commit(s: &str) -> Event {
    Event::Ime(egui::ImeEvent::Commit(s.into()))
}

#[cfg(test)]
fn wall_select_all() -> Event {
    Event::Key {
        key: Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND | Modifiers::CTRL,
    }
}

#[test]
fn wall_fresh_owned_press_accepts_direct_and_deferred_ime_before_release() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    for schedule in 0..4 {
        for preedit in [false, true] {
            if schedule == 3 && preedit {
                continue;
            }
            let (_tmp, mut h) = full_numeric_harness();
            h.get_by_role_and_label(Role::SpinButton, FIELD).click();
            h.run();
            h.event(Event::Text("1.3".into()));
            h.run();
            let rect = h.get_by_role_and_label(Role::SpinButton, FIELD).rect();
            let pos = egui::pos2(rect.right() - 2., rect.center().y);
            h.event(Event::PointerMoved(pos));
            h.run();
            wall_pointer(&mut h, pos, true);
            if schedule == 3 {
                h.step(); // previous verified ordinary caret press
                wall_pointer(&mut h, pos, false);
                h.input_mut().events.push(wall_commit("5"));
            } else {
                if schedule == 2 {
                    h.step();
                }
                h.input_mut().events.push(if preedit {
                    wall_preedit("7")
                } else {
                    wall_commit("5")
                });
                if schedule != 0 {
                    h.step();
                }
                wall_pointer(&mut h, pos, false);
                if schedule == 2 {
                    h.step();
                }
                if preedit {
                    h.input_mut().events.push(wall_commit("5"));
                }
            }
            h.step();
            h.run();
            assert_eq!(
                draft_text(&h),
                "1.35",
                "schedule={schedule}, preedit={preedit}"
            );
            assert_eq!(h.state().session.revision(), 0);
            h.get_by_label("Apply").click();
            h.run();
            assert_eq!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .dimensions()
                    .wall_height_mm,
                3375
            );
            assert_eq!(h.state().session.revision(), 1);
        }
    }
}

#[test]
fn wall_focused_caret_ime_submit_and_navigation_have_native_successors() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    for split in [false, true] {
        for boundary in [press(Key::Enter), press(Key::Tab), shift_tab()] {
            let reverse = matches!(&boundary, Event::Key { key: Key::Tab, modifiers, .. } if modifiers.shift_only());
            let tab = matches!(&boundary, Event::Key { key: Key::Tab, .. });
            let (_tmp, mut h) = full_numeric_harness();
            h.get_by_role_and_label(Role::SpinButton, FIELD).click();
            h.run();
            let rect = h.get_by_role_and_label(Role::SpinButton, FIELD).rect();
            let pos = egui::pos2(rect.right() - 2., rect.center().y);
            h.event(Event::PointerMoved(pos));
            h.run();
            wall_pointer(&mut h, pos, true);
            wall_pointer(&mut h, pos, false);
            if split {
                h.step();
                h.run();
            }
            h.input_mut()
                .events
                .extend([wall_select_all(), wall_commit("1.5")]);
            if split {
                h.step();
            }
            h.input_mut().events.push(boundary.clone());
            if split {
                h.step();
                h.run();
                assert_eq!(draft_text(&h), "1.5");
                assert!(!h
                    .get_by_role_and_label(Role::SpinButton, FIELD)
                    .is_focused());
                if reverse {
                    assert!(h.get_by_label("Cancel").is_focused());
                } else if tab {
                    assert!(h.get_by_label("Apply").is_focused());
                }
            }
            if tab {
                h.input_mut().events.push(press(Key::Space));
            }
            h.step();
            h.run();
            if reverse {
                assert!(
                    h.state().dialog.is_none(),
                    "split={split}: reverse successor Cancel"
                );
                assert_eq!(h.state().session.revision(), 0);
                continue;
            }
            if !tab || !split {
                assert_eq!(draft_text(&h), "1.5", "split={split}, {boundary:?}");
                assert!(!h
                    .get_by_role_and_label(Role::SpinButton, FIELD)
                    .is_focused());
                assert_eq!(h.state().session.revision(), 0);
                if tab {
                    // A completed click elsewhere gates same-pass Apply.
                    assert!(h.get_by_label("Apply").is_focused());
                    h.key_press(Key::Space);
                } else {
                    h.get_by_label("Apply").click();
                }
                h.run();
            }
            assert!(
                h.state().dialog.is_none(),
                "split={split}: deliberate Apply"
            );
            assert_eq!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .dimensions()
                    .wall_height_mm,
                3750
            );
            assert_eq!(h.state().session.revision(), 1);
        }
    }
}

#[test]
fn wall_native_and_deferred_same_field_interruption_uses_single_terminal_rule() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    for deferred in [false, true] {
        for split in [false, true] {
            for new_preedit in [false, true] {
                let (_tmp, mut h) = full_numeric_harness();
                let rect = h.get_by_role_and_label(Role::SpinButton, FIELD).rect();
                let pos = egui::pos2(rect.right() - 2., rect.center().y);
                if deferred {
                    h.ctx
                        .options_mut(|options| options.max_passes = 1.try_into().unwrap());
                    h.event(Event::PointerMoved(pos));
                    h.run();
                    wall_pointer(&mut h, pos, true);
                    wall_pointer(&mut h, pos, false);
                    h.input_mut().events.push(wall_preedit("2"));
                    h.step(); // live tail not yet rendered
                } else {
                    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
                    h.run();
                    h.event(wall_preedit("2"));
                    h.run();
                    assert_eq!(draft_text(&h), "2");
                }
                // The immediately following caret gesture interrupts the
                // existing owner even when its Preedit was only deferred.
                wall_pointer(&mut h, pos, true);
                if split {
                    h.step();
                }
                wall_pointer(&mut h, pos, false);
                if split {
                    h.step();
                }
                if new_preedit {
                    h.input_mut().events.extend([
                        wall_select_all(),
                        wall_preedit("7"),
                        wall_commit("1.5"),
                    ]);
                } else {
                    h.input_mut().events.push(wall_commit("3")); // one ambiguous terminal
                    h.step();
                    h.run();
                    assert_eq!(draft_text(&h), "1.2", "deferred={deferred}, split={split}");
                    h.input_mut()
                        .events
                        .extend([wall_select_all(), wall_commit("1.5")]);
                }
                h.step();
                h.run();
                assert_eq!(
                    draft_text(&h),
                    "1.5",
                    "deferred={deferred}, split={split}, new={new_preedit}"
                );
                assert_eq!(h.state().session.revision(), 0);
                h.get_by_label("Apply").click();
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
                assert_eq!(h.state().session.revision(), 1);
            }
        }
    }
}

#[test]
fn wall_external_press_quarantines_late_ime_until_release() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    for state in 0..3 {
        let deferred = state == 2;
        for split in [false, true] {
            for target in ["Apply", "Increase height"] {
                let (_tmp, mut h) = full_numeric_harness();
                if deferred {
                    h.ctx
                        .options_mut(|options| options.max_passes = 1.try_into().unwrap());
                    let pos = h
                        .get_by_role_and_label(Role::SpinButton, FIELD)
                        .rect()
                        .center();
                    h.event(Event::PointerMoved(pos));
                    h.run();
                    wall_pointer(&mut h, pos, true);
                    wall_pointer(&mut h, pos, false);
                    h.input_mut().events.extend([
                        Event::Text("1.3".into()),
                        wall_select_all(),
                        wall_preedit("2"),
                    ]);
                    h.step();
                } else {
                    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
                    h.run();
                    h.event(Event::Text("1.3".into()));
                    h.run();
                    // Apply was enabled in the last rendered pass. Deliver
                    // preedit and the external press together to exercise
                    // the previous hit target as well as the held terminal.
                    h.input_mut()
                        .events
                        .extend([wall_select_all(), wall_preedit("2")]);
                    if state == 1 {
                        h.step();
                        h.run();
                        assert_eq!(draft_text(&h), "2");
                    }
                }
                let pos = h.get_by_label(target).rect().center();
                wall_pointer(&mut h, pos, true);
                if split {
                    h.step();
                }
                h.input_mut().events.push(wall_commit("5"));
                if split {
                    h.step();
                    assert_eq!(draft_text(&h), "1.3");
                }
                wall_pointer(&mut h, pos, false);
                h.run();
                let case = format!("{target}, state={state}, split={split}");
                assert_eq!(draft_text(&h), "1.3", "{case}");
                assert_eq!(h.state().session.revision(), 0, "{case}");
                assert_eq!(
                    h.state()
                        .session
                        .map()
                        .dungeon()
                        .dimensions()
                        .wall_height_mm,
                    3000,
                    "{case}"
                );
                h.get_by_label("Apply").click();
                h.run();
                assert_eq!(
                    h.state()
                        .session
                        .map()
                        .dungeon()
                        .dimensions()
                        .wall_height_mm,
                    3250,
                    "{case}"
                );
                assert_eq!(h.state().session.revision(), 1, "{case}");
            }
        }
    }
}

#[test]
fn wall_native_and_deferred_commit_before_new_preedit_and_pointer_preserves_latest_draft() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    for deferred in [false, true] {
        for split in [false, true] {
            for target in [FIELD, "Apply", "Increase height"] {
                let (_tmp, mut h) = full_numeric_harness();
                let rect = h.get_by_role_and_label(Role::SpinButton, FIELD).rect();
                let pos = egui::pos2(rect.right() - 2., rect.center().y);
                if deferred {
                    h.ctx
                        .options_mut(|options| options.max_passes = 1.try_into().unwrap());
                    h.event(Event::PointerMoved(pos));
                    h.run();
                    wall_pointer(&mut h, pos, true);
                    wall_pointer(&mut h, pos, false);
                    h.input_mut().events.extend([
                        Event::Text("1.3".into()),
                        wall_select_all(),
                        wall_preedit("2"),
                    ]);
                    h.step(); // first preedit is still deferred
                } else {
                    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
                    h.run();
                    h.event(Event::Text("1.3".into()));
                    h.run();
                    h.input_mut()
                        .events
                        .extend([wall_select_all(), wall_preedit("2")]);
                    h.step();
                    h.run();
                    assert_eq!(draft_text(&h), "2");
                }
                h.input_mut().events.push(wall_commit("1.5"));
                if split {
                    h.step();
                    assert_eq!(draft_text(&h), "1.5");
                }
                h.input_mut()
                    .events
                    .extend([wall_select_all(), wall_preedit("7")]);
                if split {
                    h.step();
                    assert_eq!(draft_text(&h), "7");
                }
                let caret = target == FIELD;
                let at = if caret {
                    pos
                } else {
                    h.get_by_label(target).rect().center()
                };
                wall_pointer(&mut h, at, true);
                if split {
                    h.step();
                }
                if !caret {
                    // A terminal during the abandoned external hold must
                    // not change the intact unapplied draft.
                    h.input_mut().events.push(wall_commit("9"));
                    if split {
                        h.step();
                    }
                }
                wall_pointer(&mut h, at, false);
                if caret {
                    if split {
                        h.step();
                    }
                    h.input_mut().events.push(wall_commit("9"));
                }
                h.step();
                h.run();
                let case = format!("deferred={deferred}, split={split}, {target}");
                assert_eq!(draft_text(&h), "1.5", "{case}");
                assert_eq!(h.state().session.revision(), 0, "{case}");
                assert_eq!(
                    h.state()
                        .session
                        .map()
                        .dungeon()
                        .dimensions()
                        .wall_height_mm,
                    3000,
                    "{case}"
                );
                h.get_by_label("Apply").click();
                h.run();
                assert_eq!(
                    h.state()
                        .session
                        .map()
                        .dungeon()
                        .dimensions()
                        .wall_height_mm,
                    3750,
                    "{case}"
                );
                assert_eq!(h.state().session.revision(), 1, "{case}");
            }
        }
    }
}

// The adapter tests use the ordered Bevy WindowEvent stream and real
// EguiInput consumer; this extends the field-level tests to that boundary.
#[test]
fn raw_window_ime_and_nudge_order_reaches_wall_apply() {
    use crate::input::{delivered_window_events, raw_commit, raw_key};
    use bevy::input::keyboard::{Key as NativeKey, KeyCode};
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    for reverse in [false, true] {
        let (_tmp, mut h) = full_numeric_harness();
        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
        h.run();
        let events = delivered_window_events(|window| {
            let commit = raw_commit(window, "1.5");
            let up = raw_key(window, KeyCode::ArrowUp, NativeKey::ArrowUp);
            if reverse {
                vec![up, commit]
            } else {
                vec![commit, up]
            }
        });
        h.input_mut().events.extend(events);
        h.step();
        h.run();
        let (text, mm) = if reverse {
            ("1.5", 3750)
        } else {
            ("1.6", 4000)
        };
        assert_eq!(draft_text(&h), text, "reverse={reverse}");
        assert_eq!(h.state().session.revision(), 0, "reverse={reverse}");
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .dimensions()
                .wall_height_mm,
            3000
        );
        h.get_by_label("Apply").click();
        h.run();
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .dimensions()
                .wall_height_mm,
            mm,
            "reverse={reverse}"
        );
        assert_eq!(h.state().session.revision(), 1);
    }
}

#[test]
fn moving_the_caret_during_preedit_cannot_leave_a_candidate_in_wall_height() {
    use crate::input::{
        raw_commit, raw_key, raw_move, raw_preedit, raw_primary, EditorInputHarness,
    };
    use bevy::input::keyboard::{Key as NativeKey, KeyCode};

    for (split, deferred) in [(false, false), (true, false), (true, true)] {
        for nudge in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut editor = crate::shortcuts::tests::editor(root.path());
            let map = editor.session.map_id();
            super::ask_wall_height(&mut editor, map);
            let mut h = EditorInputHarness::new(editor);
            h.step(vec![]);
            h.step(vec![]);
            let w = h.window();
            let pos = h.position(FIELD);
            let mut click = vec![
                raw_move(w, pos),
                raw_primary(w, true),
                raw_primary(w, false),
            ];
            let mut events = Vec::new();
            if deferred {
                click.push(raw_preedit(w, "2"));
            } else {
                events.push(raw_preedit(w, "2"));
            }
            h.step(click);
            events.push(raw_key(w, KeyCode::ArrowRight, NativeKey::ArrowRight));
            if split {
                h.step(std::mem::take(&mut events));
            }
            events.extend([raw_preedit(w, ""), raw_commit(w, "1.5")]);
            if nudge {
                events.push(raw_key(w, KeyCode::ArrowUp, NativeKey::ArrowUp));
            }
            h.step(events);
            h.step(vec![]);
            let (expected, mm) = if nudge { ("1.6", 4000) } else { ("1.5", 3750) };
            let editor = h.world().resource::<Editor>();
            let Some(Dialog::WallHeight(draft)) = &editor.dialog else {
                panic!("wall prompt must stay open");
            };
            assert_eq!(
                draft.text, expected,
                "split={split}, deferred={deferred}, nudge={nudge}"
            );
            assert_eq!(editor.session.revision(), 0);
            let apply = h.position("Apply");
            h.step(vec![
                raw_move(w, apply),
                raw_primary(w, true),
                raw_primary(w, false),
            ]);
            let session = &h.world().resource::<Editor>().session;
            assert_eq!(session.map().dungeon().dimensions().wall_height_mm, mm);
            assert_eq!(session.revision(), 1);
        }
    }
}

#[test]
fn arrow_after_tab_keeps_the_wall_focus_target() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    for settled in [true, false] {
        for reverse in [true, false] {
            for combined in [false, true] {
                let (_tmp, mut h) = full_numeric_harness();
                let pos = h
                    .get_by_role_and_label(Role::SpinButton, FIELD)
                    .rect()
                    .center();
                h.event(Event::PointerMoved(pos));
                h.run();
                wall_pointer(&mut h, pos, true);
                wall_pointer(&mut h, pos, false);
                h.step();
                if settled {
                    h.run();
                }
                h.input_mut().events.extend([
                    Event::Ime(egui::ImeEvent::Commit("1.5".into())),
                    if reverse {
                        shift_tab()
                    } else {
                        press(Key::Tab)
                    },
                    press(Key::ArrowUp),
                ]);
                if combined {
                    h.input_mut().events.push(press(Key::Space));
                }
                h.step();
                h.run();
                let case = format!("settled={settled}, reverse={reverse}, combined={combined}");
                if !combined || reverse {
                    assert_eq!(draft_text(&h), "1.5", "{case}");
                    assert_eq!(h.state().session.revision(), 0, "{case}");
                    assert_eq!(
                        h.state()
                            .session
                            .map()
                            .dungeon()
                            .dimensions()
                            .wall_height_mm,
                        3000,
                        "{case}"
                    );
                    let target = if reverse { "Cancel" } else { "Apply" };
                    assert!(h.get_by_label(target).is_focused(), "{case}: {target}");
                    if reverse {
                        // Shift+Tab reaches the previous widget on the next
                        // pass; same-pass Space did not cancel or author.
                        h.get_by_label("Apply").click();
                    } else {
                        h.key_press(if settled { Key::Space } else { Key::Enter });
                    }
                    h.run();
                }
                assert!(h.state().dialog.is_none(), "{case}: deliberate Apply");
                let session = &h.state().session;
                assert_eq!(
                    session.map().dungeon().dimensions().wall_height_mm,
                    3750,
                    "{case}"
                );
                assert_eq!(session.revision(), 1, "{case}");
            }
        }
    }
}

#[test]
fn forward_tab_skips_disabled_apply_for_invalid_or_unchanged_wall_drafts() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};

    for draft in ["1.355", "0.8", "1.2"] {
        for settled in [false, true] {
            let (_temp, mut h) = full_numeric_harness();
            let pos = h
                .get_by_role_and_label(Role::SpinButton, FIELD)
                .rect()
                .center();
            h.event(Event::PointerMoved(pos));
            h.run();
            wall_pointer(&mut h, pos, true);
            wall_pointer(&mut h, pos, false);
            h.step();
            if settled {
                h.run();
            }
            h.input_mut()
                .events
                .extend([wall_commit(draft), press(Key::Tab)]);
            h.step();
            h.run();
            let case = format!("{draft}, settled={settled}");
            assert_eq!(draft_text(&h), draft, "{case}");
            assert!(
                h.get_by_label("Apply").accesskit_node().is_disabled(),
                "{case}"
            );
            assert!(h.get_by_label("Cancel").is_focused(), "{case}");
            assert_eq!(h.state().session.revision(), 0, "{case}");
        }
    }
}

#[test]
fn raw_window_ime_tab_space_reaches_wall_successor_without_stale_refocus() {
    use crate::input::{delivered_window_events, raw_commit, raw_key};
    use bevy::input::keyboard::{Key as NativeKey, KeyCode};
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    for activate in [false, true] {
        let (_tmp, mut h) = full_numeric_harness();
        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
        h.run();
        let events = delivered_window_events(|window| {
            let mut events = vec![
                raw_commit(window, "1.5"),
                raw_key(window, KeyCode::Tab, NativeKey::Tab),
                raw_commit(window, "9"),
            ];
            if activate {
                events.push(raw_key(window, KeyCode::Space, NativeKey::Space));
            }
            events
        });
        h.input_mut().events.extend(events);
        h.step();
        h.run();
        if !activate {
            assert_eq!(draft_text(&h), "1.5");
            assert!(h.get_by_label("Apply").is_focused());
            assert_eq!(h.state().session.revision(), 0);
            h.get_by_role_and_label(Role::SpinButton, FIELD).click();
            h.run();
            assert_eq!(
                draft_text(&h),
                "1.5",
                "the suffix is not replayed on refocus"
            );
            h.get_by_label("Apply").click();
            h.run();
        }
        assert!(h.state().dialog.is_none());
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .dimensions()
                .wall_height_mm,
            3750
        );
        assert_eq!(h.state().session.revision(), 1);
    }
}

// Exercise both raw orders against the already-ordered egui oracle. An
// empty Preedit is a real terminal event, not an invented click boundary.

#[test]
fn raw_window_wall_terminal_and_caret_match_ordered_oracle() {
    use crate::input::{delivered_window_events, raw_commit, raw_move, raw_preedit, raw_primary};
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    for deferred in [false, true] {
        for click_first in [false, true] {
            for empty in [false, true] {
                let mut outcomes = Vec::new();
                for raw in [false, true] {
                    let (_tmp, mut h) = full_numeric_harness();
                    let rect = h.get_by_role_and_label(Role::SpinButton, FIELD).rect();
                    let pos = egui::pos2(rect.right() - 2., rect.center().y);
                    if deferred {
                        h.ctx
                            .options_mut(|options| options.max_passes = 1.try_into().unwrap());
                        h.event(Event::PointerMoved(pos));
                        h.run();
                        wall_pointer(&mut h, pos, true);
                        wall_pointer(&mut h, pos, false);
                        h.input_mut().events.push(wall_preedit("2"));
                        h.step();
                    } else {
                        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
                        h.run();
                        h.event(wall_preedit("2"));
                        h.run();
                        assert_eq!(draft_text(&h), "2");
                    }
                    let events = if raw {
                        delivered_window_events(|window| {
                            let mut events = vec![raw_move(window, pos)];
                            let click = [raw_primary(window, true), raw_primary(window, false)];
                            let mut terminal = Vec::new();
                            if empty {
                                terminal.push(raw_preedit(window, ""));
                            }
                            terminal.push(raw_commit(window, "1.5"));
                            if click_first {
                                events.extend(click);
                                events.extend(terminal);
                            } else {
                                events.extend(terminal);
                                events.extend(click);
                            }
                            events
                        })
                    } else {
                        let mut events = vec![Event::PointerMoved(pos)];
                        let click = [true, false].map(|pressed| Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        });
                        let mut terminal = Vec::new();
                        if empty {
                            terminal.push(wall_preedit(""));
                        }
                        terminal.push(wall_commit("1.5"));
                        if click_first {
                            events.extend(click);
                            events.extend(terminal);
                        } else {
                            events.extend(terminal);
                            events.extend(click);
                        }
                        events
                    };
                    h.input_mut().events.extend(events);
                    h.step();
                    h.run();
                    let text = draft_text(&h);
                    let focused = h
                        .get_by_role_and_label(Role::SpinButton, FIELD)
                        .is_focused();
                    assert_eq!(h.state().session.revision(), 0);
                    h.get_by_label("Apply").click();
                    h.run();
                    outcomes.push((
                        text,
                        focused,
                        h.state()
                            .session
                            .map()
                            .dungeon()
                            .dimensions()
                            .wall_height_mm,
                        h.state().session.revision(),
                    ));
                }
                let case = format!("deferred={deferred}, click_first={click_first}, empty={empty}");
                assert_eq!(outcomes[1], outcomes[0], "{case}: raw vs ordered egui");
                if !click_first {
                    assert_eq!(outcomes[0], ("1.5".into(), true, 3750, 1), "{case}");
                } else if !empty {
                    assert_eq!(
                        outcomes[0],
                        ("1.2".into(), true, 3000, 0),
                        "{case}: owner A"
                    );
                }
            }
        }
    }
}

#[test]
fn raw_window_wall_completed_prefix_new_preedit_and_external_hold() {
    use crate::input::{delivered_window_frames, raw_commit, raw_move, raw_preedit, raw_primary};
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    for deferred in [false, true] {
        for external in [false, true] {
            let (_tmp, mut h) = full_numeric_harness();
            let field = h.get_by_role_and_label(Role::SpinButton, FIELD).rect();
            let pos = egui::pos2(field.right() - 2., field.center().y);
            if deferred {
                h.ctx
                    .options_mut(|options| options.max_passes = 1.try_into().unwrap());
                h.event(Event::PointerMoved(pos));
                h.run();
                wall_pointer(&mut h, pos, true);
                wall_pointer(&mut h, pos, false);
                h.input_mut().events.extend([
                    Event::Text("1.3".into()),
                    wall_select_all(),
                    wall_preedit("2"),
                ]);
                h.step();
            } else {
                h.get_by_role_and_label(Role::SpinButton, FIELD).click();
                h.run();
                h.event(Event::Text("1.3".into()));
                h.run();
                h.input_mut()
                    .events
                    .extend([wall_select_all(), wall_preedit("2")]);
                h.step();
                h.run();
            }
            let at = if external {
                h.get_by_label("Apply").rect().center()
            } else {
                pos
            };
            let frames = delivered_window_frames(|window| {
                let prefix = vec![
                    raw_move(window, at),
                    raw_commit(window, "1.5"),
                    raw_preedit(window, "7"),
                    raw_primary(window, true),
                ];
                if external {
                    vec![
                        prefix,
                        vec![raw_commit(window, "9")],
                        vec![raw_primary(window, false)],
                    ]
                } else {
                    vec![
                        prefix,
                        vec![raw_primary(window, false)],
                        vec![raw_commit(window, "9")],
                    ]
                }
            });
            for events in frames {
                h.input_mut().events.extend(events);
                h.step();
            }
            h.run();
            let case = format!("deferred={deferred}, external={external}");
            assert_eq!(draft_text(&h), "1.5", "{case}");
            assert_eq!(h.state().session.revision(), 0, "{case}");
            assert_eq!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .dimensions()
                    .wall_height_mm,
                3000,
                "{case}"
            );
            h.get_by_label("Apply").click();
            h.run();
            assert_eq!(
                h.state()
                    .session
                    .map()
                    .dungeon()
                    .dimensions()
                    .wall_height_mm,
                3750,
                "{case}"
            );
            assert_eq!(h.state().session.revision(), 1, "{case}");
        }
    }
}

#[test]
fn raw_window_wall_opening_click_only_owns_later_keys() {
    use crate::input::{delivered_window_events, raw_commit, raw_key, raw_move, raw_primary};
    use bevy::input::keyboard::{Key as NativeKey, KeyCode};
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    for click_first in [false, true] {
        let mut outcomes = Vec::new();
        for raw in [false, true] {
            let (_tmp, mut h) = full_numeric_harness();
            let pos = h
                .get_by_role_and_label(Role::SpinButton, FIELD)
                .rect()
                .center();
            h.event(Event::PointerMoved(pos));
            h.run();
            let events = if raw {
                delivered_window_events(|window| {
                    let click = [raw_primary(window, true), raw_primary(window, false)];
                    let keys = [
                        raw_commit(window, "1.5"),
                        raw_key(window, KeyCode::ArrowUp, NativeKey::ArrowUp),
                    ];
                    let mut events = vec![raw_move(window, pos)];
                    if click_first {
                        events.extend(click);
                        events.extend(keys);
                    } else {
                        events.extend(keys);
                        events.extend(click);
                    }
                    events
                })
            } else {
                let mut events = vec![Event::PointerMoved(pos)];
                let click = [true, false].map(|pressed| Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
                let keys = [wall_commit("1.5"), press(Key::ArrowUp)];
                if click_first {
                    events.extend(click);
                    events.extend(keys);
                } else {
                    events.extend(keys);
                    events.extend(click);
                }
                events
            };
            h.input_mut().events.extend(events);
            h.step();
            h.run();
            outcomes.push((
                draft_text(&h),
                h.get_by_role_and_label(Role::SpinButton, FIELD)
                    .is_focused(),
                h.state().session.revision(),
            ));
        }
        assert_eq!(outcomes[1], outcomes[0], "click_first={click_first}");
        if click_first {
            assert_eq!(outcomes[0], ("1.6".into(), true, 0));
        }
    }
}

#[test]
fn mismatched_stock_modal_release_preserves_draft_and_prompt() {
    use crate::input::{raw_commit, raw_move, raw_primary, EditorInputHarness};

    for target in ["Increase height", "Apply", "backdrop"] {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        let map = editor.session.map_id();
        super::ask_wall_height(&mut editor, map);
        let mut h = EditorInputHarness::new(editor);
        h.step(vec![]);
        h.step(vec![]);
        let window = h.window();
        let field = h.position(FIELD);
        h.step(vec![
            raw_move(window, field),
            raw_primary(window, true),
            raw_primary(window, false),
            raw_commit(window, "1.5"),
        ]);
        h.step(vec![]);
        let editor = h.world().resource::<Editor>();
        let prompt = editor.prompt;
        let Some(Dialog::WallHeight(draft)) = &editor.dialog else {
            panic!("wall prompt must be open: {target}");
        };
        assert_eq!(draft.text, "1.5", "{target}");
        assert_eq!(editor.session.revision(), 0);
        let at = if target == "backdrop" {
            egui::pos2(10., 10.)
        } else {
            h.position(target)
        };

        // The original press is delivered and drawn on the actual modal.
        // Corrupt the following real release, with a productive IME event
        // in that update, so the adapter rejects it at the verified bridge.
        h.step(vec![raw_move(window, at), raw_primary(window, true)]);
        assert_eq!(h.world().resource::<Editor>().prompt, prompt);
        h.corrupt_release();
        h.produce(vec![raw_commit(window, "9"), raw_primary(window, false)]);
        assert!(h.interrupted(), "{target}");
        h.finish();
        let editor = h.world().resource::<Editor>();
        let Some(Dialog::WallHeight(draft)) = &editor.dialog else {
            panic!("rejected release dismissed the modal: {target}");
        };
        assert_eq!(editor.prompt, prompt, "{target}");
        assert_eq!(draft.text, "1.5", "{target}: no arrow or stale IME edit");
        assert_eq!(
            editor.session.map().dungeon().dimensions().wall_height_mm,
            3000
        );
        assert_eq!(editor.session.revision(), 0, "{target}");

        // A normal redraw restores the enabled area. The very same control
        // must work on a fresh deliberate gesture, not remain disabled.
        h.step(vec![]);
        assert!(!h.interrupted());
        let at = if target == "backdrop" {
            egui::pos2(10., 10.)
        } else {
            h.position(target)
        };
        h.step(vec![
            raw_move(window, at),
            raw_primary(window, true),
            raw_primary(window, false),
        ]);
        h.step(vec![]);
        let editor = h.world().resource::<Editor>();
        if target == "backdrop" {
            assert!(editor.dialog.is_none(), "fresh backdrop dismisses");
            assert_eq!(
                editor.session.map().dungeon().dimensions().wall_height_mm,
                3000
            );
            assert_eq!(editor.session.revision(), 0);
            continue;
        }
        if target == "Apply" {
            assert!(editor.dialog.is_none(), "fresh Apply closes");
            assert_eq!(
                editor.session.map().dungeon().dimensions().wall_height_mm,
                3750
            );
            assert_eq!(editor.session.revision(), 1);
            continue;
        }
        let Some(Dialog::WallHeight(draft)) = &editor.dialog else {
            panic!("fresh arrow must keep the wall prompt open");
        };
        assert_eq!(draft.text, "1.6", "{target}: fresh control effect");
        assert_eq!(editor.session.revision(), 0);
        let apply = h.position("Apply");
        h.step(vec![
            raw_move(window, apply),
            raw_primary(window, true),
            raw_primary(window, false),
        ]);
        h.step(vec![]);
        let editor = h.world().resource::<Editor>();
        assert!(editor.dialog.is_none());
        assert_eq!(
            editor.session.map().dungeon().dimensions().wall_height_mm,
            4000,
            "{target}"
        );
        assert_eq!(
            editor.session.revision(),
            1,
            "{target}: one deliberate Apply"
        );
    }
}

#[test]
fn i382_mixed_owner_wall_opening_suffix_is_applied_only_deliberately() {
    use crate::input::{EditorInputHarness, I382Case};

    // The modal has one visible editable field. No artificial second focused
    // owner is inserted under the modal; its prefix is genuinely unowned.
    let mut discrepancies = Vec::new();
    for case in I382Case::ALL {
        let mut outcomes = Vec::new();
        for raw in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut editor = crate::shortcuts::tests::editor(root.path());
            let map = editor.session.map_id();
            super::ask_wall_height(&mut editor, map);
            let mut h = EditorInputHarness::new(editor);
            h.i382_settle(1.);
            let pos = h.position(FIELD);
            let field = h.i382_node_id(FIELD);
            let ctx = h.i382_context();
            let focused_field = |ctx: &Context| {
                ctx.memory(|m| m.focused().is_some_and(|id| id.accesskit_id() == field))
            };
            assert!(!focused_field(&ctx), "{case:?}: already editing wall");
            assert!(
                !h.i382_context().text_edit_focused(),
                "{case:?}: prior text owner"
            );
            let e = h.world().resource::<Editor>();
            let before = e.session.map().dungeon().clone();
            let prompt = e.prompt;
            let rev = e.session.revision();
            assert_eq!(before.dimensions().wall_height_mm, 3000);
            let mut time = 2.;
            for batch in case.batches(pos, "1.5") {
                h.i382_batch(time, raw, &batch);
                h.i382_settle(time + 0.01);
                time += 1.;
                let e = h.world().resource::<Editor>();
                assert_eq!(e.session.map().dungeon(), &before);
                assert_eq!(e.session.revision(), rev);
                assert_eq!(e.prompt, prompt, "modal replaced before deliberate action");
                assert!(matches!(e.dialog, Some(Dialog::WallHeight(_))));
            }
            let focused = focused_field(&h.i382_context());
            let e = h.world().resource::<Editor>();
            let Some(Dialog::WallHeight(draft)) = &e.dialog else {
                panic!("wall prompt disappeared");
            };
            let text = draft.text.clone();
            let entered_change = entered(before.dimensions(), &text)
                .filter(|&mm| mm != before.dimensions().wall_height_mm);
            let disabled = h.i382_disabled("Apply");
            let would_apply = entered_change.filter(|_| disabled == Some(false));
            println!(
                "I382 wall {case:?} raw={raw}: focus={focused} draft={text:?} pre_mm={} rev_delta={} apply_candidate={entered_change:?} actual_apply_disabled={disabled:?}",
                before.dimensions().wall_height_mm,
                e.session.revision() - rev
            );
            assert_eq!(e.session.map().dungeon(), &before);
            assert_eq!(e.session.revision(), rev);

            // Apply only if the actually observed current draft differs and
            // is valid. In an ambiguous gesture, use Cancel instead and
            // demonstrate a genuinely fresh opening after the observation.
            if case == I382Case::Ambiguous {
                let cancel = h.position("Cancel");
                h.i382_click(time + 1., cancel);
                let e = h.world().resource::<Editor>();
                assert!(e.dialog.is_none());
                assert_eq!(e.session.map().dungeon(), &before);
                assert_eq!(e.session.revision(), rev);
                super::ask_wall_height(&mut h.world_mut().resource_mut::<Editor>(), map);
                h.i382_settle(time + 2.);
                let fresh = h.position(FIELD);
                h.i382_batch(
                    time + 3.,
                    raw,
                    &I382Case::SuffixOnly.batches(fresh, "1.5")[0],
                );
                h.i382_settle(time + 3.01);
                let e = h.world().resource::<Editor>();
                let Some(Dialog::WallHeight(draft)) = &e.dialog else {
                    panic!("fresh wall prompt disappeared");
                };
                println!(
                    "I382 wall Ambiguous recovery raw={raw}: fresh draft={:?}",
                    draft.text
                );
                if draft.text == "1.5" && h.i382_disabled("Apply") == Some(false) {
                    let apply = h.position("Apply");
                    h.i382_click(time + 4., apply);
                } else {
                    discrepancies.push(format!("wall recovery raw={raw}: fresh Apply not ready"));
                }
            } else if would_apply.is_some() {
                let apply = h.position("Apply");
                h.i382_click(time + 1., apply);
            }
            let e = h.world().resource::<Editor>();
            let actual = e.session.map().dungeon().dimensions().wall_height_mm;
            let delta = e.session.revision() - rev;
            let accepts_suffix = matches!(
                case,
                I382Case::Both | I382Case::SuffixOnly | I382Case::Split | I382Case::SplitPrefix
            );
            assert_eq!(
                (focused, text.as_str(), disabled),
                (
                    true,
                    if accepts_suffix { "1.5" } else { "1.2" },
                    Some(!accepts_suffix)
                ),
                "{case:?} raw={raw}: exact pre-Apply draft"
            );
            let expected = if accepts_suffix || case == I382Case::Ambiguous {
                Some(3750)
            } else {
                None
            };
            if (actual, delta) != (expected.unwrap_or(3000), u64::from(expected.is_some())) {
                discrepancies.push(format!("wall {case:?} raw={raw}: deliberate Apply/recovery disagrees with exact observed control"));
            }
            println!(
                "I382 wall {case:?} raw={raw}: after_deliberate_mm={actual} rev_delta={delta}"
            );
            if matches!(
                case,
                I382Case::Both | I382Case::SuffixOnly | I382Case::Split | I382Case::SplitPrefix
            ) {
                if (focused, text.as_str(), actual, delta) != (true, "1.5", 3750, 1) {
                    discrepancies.push(format!(
                        "wall {case:?} raw={raw}: positive split/suffix control did not reach 1.5"
                    ));
                }
            }
            outcomes.push((focused, text, disabled, actual, delta));
        }
        if outcomes[0] != outcomes[1] {
            discrepancies.push(format!(
                "wall {case:?}: exact ordered/raw disagreement: {outcomes:?}"
            ));
        }
    }
    assert!(
        discrepancies.is_empty(),
        "I382 wall observations: {discrepancies:#?}"
    );
}
