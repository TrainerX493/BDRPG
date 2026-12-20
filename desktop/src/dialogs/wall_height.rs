use super::{Dialog, MapId};
use crate::workspace::elevation::{
    arrow_buttons, edit_before_adjustment, stable_keyboard_batch, submit, tab_press,
    take_tab_suffix, write_adjusted_text,
};
use crate::Editor;
use bdrpg::metrics::{Dimensions, MAX_DIMENSION_MM};
use bevy_egui::egui::{
    self, accesskit,
    text::{CCursor, CCursorRange},
    text_edit::TextEditState,
    Context, Event, Id, Key, Modal, Modifiers, Response, TextEdit, Ui,
};

const TENTHS_HINT: &str =
    "Use a height in tenths in the range above, or turn on Exact height for hundredths.";
const EXACT_HINT: &str = "Use a height in the range above, with no more than two decimal places.";
const EXACT_LABEL: &str = "Exact height (same switch as Brushes)";
const FIELD: &str = "Height (floor scale)";
const HELP: &str = "Drag or type a height. Up and Down adjust it by 0.1.";
/// Up, Down and the arrows move by one elevation step, 0.1, as in the floor field.
const NUDGE: i64 = 10;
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

/// The typed height moved by `delta` steps of 0.1 and kept in range, as the floor field
/// nudges. None while the typed height is refused, so a nudge never falls back to an old one.
fn nudged(dims: Dimensions, text: &str, exact: bool, delta: i64) -> Option<u32> {
    entered(dims, text, exact)?;
    let (low, high) = limits(dims, exact)?;
    let next = (i64::from(parse(text)?) + NUDGE * delta).clamp(low.into(), high.into());
    u32::try_from(next).ok()
}

/// A dragged value on the floor scale, snapped to the precision in use and kept in range.
fn dragged(dims: Dimensions, exact: bool, value: f64) -> Option<u32> {
    let step = f64::from(step(dims, exact));
    let (low, high) = limits(dims, exact)?;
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
fn take_accesskit_adjustments(ui: &Ui, id: Id, dims: Dimensions, exact: bool, text: &mut String) {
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
                (Action::Increment, _) => wanted = nudged(dims, &current, exact, 1).or(wanted),
                (Action::Decrement, _) => wanted = nudged(dims, &current, exact, -1).or(wanted),
                (Action::SetValue, Some(ActionData::NumericValue(value))) => {
                    let typed = value.to_string();
                    if entered(dims, &typed, exact).is_some() {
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

/// Apply a focused field's typing and nudges one by one, through the last nudge before
/// Enter, as the floor field's ordered edits do. The text field takes the rest as usual.
fn apply_in_order(ui: &Ui, id: Id, dims: Dimensions, exact: bool, text: &mut String) {
    let Some(count) = ui.input(|input| {
        if !stable_keyboard_batch(input) {
            return None;
        }
        let end = input
            .events
            .iter()
            .position(submit)
            .unwrap_or(input.events.len());
        input.events[..end]
            .iter()
            .rposition(|event| nudge(event).is_some())
            .map(|last| last + 1)
    }) else {
        return;
    };
    apply_events(ui, id, dims, exact, text, 0..count);
}

/// Apply these events to the field's text one by one and take them out of the input.
fn apply_events(
    ui: &Ui,
    id: Id,
    dims: Dimensions,
    exact: bool,
    text: &mut String,
    range: std::ops::Range<usize>,
) {
    let events = ui.input(|input| input.events[range.clone()].to_vec());
    let font = ui.style().drag_value_text_style.resolve(ui.style());
    let layout = |text: &str| {
        ui.fonts_mut(|f| f.layout_no_wrap(text.into(), font.clone(), ui.visuals().text_color()))
    };
    let mut state = TextEditState::load(ui.ctx(), id).unwrap_or_default();
    let mut galley = layout(text);
    let mut cursor = state
        .cursor
        .range(&galley)
        .unwrap_or_else(|| CCursorRange::select_all(&galley));
    let now = ui.input(|input| input.time);
    let mut undoer = state.undoer();
    undoer.feed_state(now, &(cursor, text.clone()));
    let mut consumed = vec![true; events.len()];
    for (taken, event) in consumed.iter_mut().zip(&events) {
        let before = text.clone();
        match nudge(event) {
            Some(delta) => {
                if let Some(next) = nudged(dims, text, exact, delta) {
                    // Keep the text as typed, so Undo returns to it.
                    undoer.add_undo(&(cursor, text.clone()));
                    write_adjusted_text(text, &mut cursor, format(next));
                }
            }
            None => {
                *taken =
                    edit_before_adjustment(ui, id, &galley, text, &mut cursor, &mut undoer, event);
            }
        }
        if *text != before {
            galley = layout(text);
            state.cursor.set_char_range(Some(cursor));
            cursor = state.cursor.range(&galley).unwrap_or(cursor);
        }
    }
    undoer.feed_state(now, &(cursor, text.clone()));
    state.set_undoer(undoer);
    state.cursor.set_char_range(Some(cursor));
    state.store(ui.ctx(), id);
    ui.input_mut(|input| {
        let mut at = 0;
        input.events.retain(|_| {
            let keep = !range.contains(&at) || !consumed[at - range.start];
            at += 1;
            keep
        });
    });
}

/// The keys between a click on this field and a Tab later in the same batch.
fn click_then_tab(ui: &Ui, id: Id) -> Option<std::ops::Range<usize>> {
    let rect = ui.ctx().read_response(id)?.rect;
    ui.input(|input| {
        if !stable_keyboard_batch(input) {
            return None;
        }
        let after = input.events.iter().rposition(
            |event| matches!(event, Event::PointerButton { pos, .. } if rect.contains(*pos)),
        )? + 1;
        let tab = after + input.events[after..].iter().position(tab_press)?;
        (after < tab).then_some(after..tab)
    })
}

/// Up (+1) or Down (−1) with no command modifier, as the floor field reads them.
fn nudge(event: &Event) -> Option<i64> {
    match event {
        Event::Key {
            key: key @ (Key::ArrowUp | Key::ArrowDown),
            pressed: true,
            modifiers,
            ..
        } if modifiers.matches_logically(Modifiers::NONE) => {
            Some(if *key == Key::ArrowUp { 1 } else { -1 })
        }
        _ => None,
    }
}

/// Input the text field itself acts on.
fn text_edit(event: &Event) -> bool {
    match event {
        Event::Text(_) | Event::Paste(_) | Event::Cut | Event::Ime(_) => true,
        Event::Key { pressed: true, .. } => nudge(event).is_none(),
        _ => false,
    }
}

/// The height field, like the floor elevation field: drag it or click to type, and while
/// typing Up and Down adjust the height by 0.1. A refused height stays as typed text.
fn height_field(ui: &mut Ui, dims: Dimensions, exact: bool, text: &mut String) -> Response {
    let id = ui.next_auto_id();
    let deferred_id = id.with("deferred");
    // Owned before egui hands focus on for a Tab in this batch, so typing before the Tab lands.
    let owned = ui.memory(|mem| mem.has_focus(id));
    if let Some(mut events) = ui.data_mut(|data| data.remove_temp::<Vec<Event>>(deferred_id)) {
        if owned {
            ui.input_mut(|input| {
                events.append(&mut input.events);
                input.events = events;
            });
        }
    }
    take_accesskit_adjustments(ui, id, dims, exact, text);
    // The text field registers its own interest when it already has focus.
    let editing = ui.is_enabled()
        && (owned
            || ui.memory_mut(|mem| {
                mem.interested_in_focus(id, ui.layer_id());
                mem.has_focus(id)
            }));
    let mut tab_suffix = None;
    if editing {
        let started = ui.data_mut(|data| {
            let was = data.get_temp::<bool>(id.with("editing")).is_some();
            data.insert_temp(id.with("editing"), true);
            !was
        });
        if started {
            // Tab, Shift+Tab or a click on the dragged value starts typing with the number selected.
            let mut state = TextEditState::load(ui.ctx(), id).unwrap_or_default();
            state.cursor.set_char_range(Some(CCursorRange::two(
                CCursor::new(0),
                CCursor::new(text.chars().count()),
            )));
            state.store(ui.ctx(), id);
        }
        if owned {
            // As in the floor field: what follows a Tab belongs to the next control, and
            // typing and nudges before it apply in the order they came.
            tab_suffix = take_tab_suffix(ui, false);
            apply_in_order(ui, id, dims, exact, text);
        } else if let Some(keys) = click_then_tab(ui, id) {
            // A click on the field, keys and a Tab in one batch: egui's Tab focused the
            // field, so the keys between the click and the Tab apply here, in order.
            apply_events(ui, id, dims, exact, text, keys);
        }
        // Up and Down never move the caret here; any left over came after Enter or IME.
        ui.input_mut(|input| input.events.retain(|event| nudge(event).is_none()));
    } else {
        ui.data_mut(|data| data.remove::<bool>(id.with("editing")));
    }
    let valid = entered(dims, text, exact).and_then(|_| parse(text));
    let widget = match valid.filter(|_| !editing) {
        Some(hundredths) => {
            let mut value = f64::from(hundredths) / 100.0;
            let (low, high) = limits(dims, exact).unwrap_or((hundredths, hundredths));
            let decimals = if step(dims, exact) == 10 { 1 } else { 2 };
            let widget = ui.add(
                egui::DragValue::new(&mut value)
                    .speed(0.01)
                    .fixed_decimals(decimals)
                    .range(f64::from(low) / 100.0..=f64::from(high) / 100.0)
                    .custom_formatter(|value, _| format((value * 100.0).round() as u32))
                    .custom_parser(|text| parse(text).map(|h| f64::from(h) / 100.0)),
            );
            if value != f64::from(hundredths) / 100.0 {
                if let Some(next) = dragged(dims, exact, value) {
                    *text = format(next);
                }
            } else if widget.clicked() {
                // Type over the number as shown, such as 1.2 for a typed 1.20.
                *text = format(hundredths);
                // Keys typed after the click in the same batch go to the field: before a Tab
                // now, as the floor field's opening click does; otherwise once it opens.
                let (after, tab, len, stable) = ui.input(|input| {
                    let after = input
                        .events
                        .iter()
                        .rposition(|event| matches!(event, Event::PointerButton { .. }))
                        .map_or(0, |at| at + 1);
                    let tab = input.events[after..]
                        .iter()
                        .position(tab_press)
                        .map(|at| after + at);
                    (after, tab, input.events.len(), stable_keyboard_batch(input))
                });
                let wanted = ui.input(|input| {
                    input.events[after..tab.unwrap_or(len)]
                        .iter()
                        .any(|event| text_edit(event) || nudge(event).is_some())
                });
                let later = match tab {
                    Some(tab) if wanted && stable => {
                        apply_events(ui, id, dims, exact, text, after..tab);
                        None
                    }
                    None if wanted => ui.input_mut(|input| Some(input.events.split_off(after))),
                    _ => None,
                };
                if later.is_some() {
                    // An arrow key in this batch must not move focus off the field just clicked.
                    ui.memory_mut(|mem| mem.move_focus(egui::FocusDirection::None));
                }
                if let Some(later) = later {
                    ui.data_mut(|data| data.insert_temp(deferred_id, later));
                }
            }
            widget
        }
        None => {
            let widget = ui.add(
                TextEdit::singleline(text)
                    .id(id)
                    .margin(ui.spacing().button_padding)
                    .min_size(ui.spacing().interact_size)
                    .desired_width(
                        ui.spacing().interact_size.x - 2.0 * ui.spacing().button_padding.x,
                    )
                    .font(ui.style().drag_value_text_style.clone()),
            );
            let shown = parse(text)
                .or_else(|| hundredths(dims, dims.wall_height_mm))
                .unwrap_or(0);
            widget.widget_info(|| {
                egui::WidgetInfo::drag_value(ui.is_enabled(), f64::from(shown) / 100.0)
            });
            ui.ctx().accesskit_node_builder(id, |node| {
                node.add_action(accesskit::Action::SetValue);
                node.add_action(accesskit::Action::Increment);
                node.add_action(accesskit::Action::Decrement);
            });
            widget
        }
    }
    .on_hover_text(HELP);
    if let Some(events) = tab_suffix {
        ui.input_mut(|input| input.events.extend(events));
    }
    if ui.data(|data| data.get_temp::<Vec<Event>>(deferred_id).is_some()) {
        ui.ctx().request_repaint();
    }
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_label(FIELD);
        if let Some((low, high)) = limits(dims, exact) {
            node.set_min_numeric_value(f64::from(low) / 100.0);
            node.set_max_numeric_value(f64::from(high) / 100.0);
        }
        node.set_numeric_value_step(NUDGE as f64 / 100.0);
    });
    widget
}

/// The field and its arrows, which step the typed height by 0.1 within range.
fn height_row(ui: &mut Ui, dims: Dimensions, exact: bool, text: &mut String) {
    ui.horizontal(|ui| {
        ui.label(FIELD);
        ui.spacing_mut().interact_size.x = 72.0;
        let field = height_field(ui, dims, exact, text).id;
        let current = parse(text);
        let can = |delta| nudged(dims, text, exact, delta).filter(|&h| Some(h) != current);
        let (up, down) = (can(1), can(-1));
        let chosen = match arrow_buttons(
            ui,
            ["Increase height", "Decrease height"],
            [up.is_some(), down.is_some()],
        ) {
            Some(1) => up,
            Some(_) => down,
            None => None,
        };
        if let Some(next) = chosen {
            set_text(ui, field, text, next);
        }
    });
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
        height_row(ui, dims, exact, &mut draft.text);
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

    h.get_by_role_and_label(Role::SpinButton, FIELD).click();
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

#[test]
fn nudges_and_drags_follow_the_floor_field() {
    let dims = Dimensions::default();
    // 0.1 steps, kept in range, never from a refused height.
    assert_eq!(nudged(dims, "1.2", false, 1), Some(130));
    assert_eq!(nudged(dims, "1.35", true, -1), Some(125));
    assert_eq!(nudged(dims, "0.9", false, -1), Some(90));
    assert_eq!(nudged(dims, "0.89", true, -1), Some(89));
    assert_eq!(nudged(dims, "39.95", true, 1), Some(4000));
    assert_eq!(nudged(dims, "1.35", false, 1), None);
    assert_eq!(nudged(dims, "", true, 1), None);
    assert_eq!(nudged(dims, "0.8", false, 1), None);
    // A drag snaps to the precision in use.
    assert_eq!(dragged(dims, false, 1.26), Some(130));
    assert_eq!(dragged(dims, true, 1.26), Some(126));
    assert_eq!(dragged(dims, false, 0.2), Some(90));
    let coarse = Dimensions {
        elevation_mm: 333,
        ..dims
    };
    assert_eq!(dragged(coarse, true, 1.04), Some(100));
    let fives = Dimensions {
        elevation_mm: 5,
        ..dims
    };
    assert_eq!(nudged(fives, "44.02", true, 1), Some(4412));
    assert_eq!(dragged(fives, true, 44.03), Some(4404));
}

#[cfg(test)]
fn field_harness(
    text: &str,
    exact: bool,
) -> (tempfile::TempDir, egui_kittest::Harness<'static, Editor>) {
    let temp = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(temp.path());
    editor.exact_paint_height = exact;
    let map = editor.session.map_id();
    super::ask_wall_height(&mut editor, map);
    let Some(Dialog::WallHeight(draft)) = editor.dialog.as_mut() else {
        panic!("expected the wall height dialog");
    };
    draft.text = text.into();
    let mut h = egui_kittest::Harness::builder()
        .build_ui_state(|ui, editor| super::show(ui.ctx(), editor, None), editor);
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

    for (start, exact, keys, expected) in [
        ("1.2", false, &[Key::ArrowUp][..], "1.3"),
        ("1.2", false, &[Key::ArrowDown, Key::ArrowDown][..], "1.0"),
        ("1.35", true, &[Key::ArrowUp][..], "1.45"),
        ("0.9", false, &[Key::ArrowDown][..], "0.9"),
        ("39.9", false, &[Key::ArrowUp; 3][..], "40.0"),
        ("1.35", false, &[Key::ArrowUp][..], "1.35"),
    ] {
        let (_temp, mut h) = field_harness(start, exact);
        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
        h.run();
        assert!(h
            .get_by_role_and_label(Role::SpinButton, FIELD)
            .is_focused());
        for &key in keys {
            h.key_press(key);
            h.run();
        }
        assert_eq!(draft_text(&h), expected, "{start} exact={exact} {keys:?}");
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

    let (_temp, mut h) = field_harness("1.2", false);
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

    let (_temp, h) = field_harness("0.9", false);
    let down = h.get_by_role_and_label(Role::Button, "Decrease height");
    assert!(down.accesskit_node().is_disabled());
    let (_temp, h) = field_harness("1.35", false);
    for name in ["Increase height", "Decrease height"] {
        let arrow = h.get_by_role_and_label(Role::Button, name);
        assert!(
            arrow.accesskit_node().is_disabled(),
            "a refused height has no arrows"
        );
    }
}

#[test]
fn accessibility_steps_use_a_tenth_and_refuse_finer_values() {
    use egui::accesskit::{Action, ActionData, ActionRequest, Role};
    use egui_kittest::kittest::{NodeT, Queryable};

    let (_temp, mut h) = field_harness("1.2", false);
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
    assert_eq!(draft_text(&h), "1.3", "tenths refuse 1.35");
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
fn dragging_the_height_snaps_to_tenths_until_apply() {
    use egui::accesskit::Role;
    use egui::{Event, Modifiers, PointerButton};
    use egui_kittest::kittest::{NodeT, Queryable};

    for (exact, whole_tenth) in [(false, true), (true, false)] {
        let (_temp, mut h) = field_harness("1.2", exact);
        let start = h
            .get_by_role_and_label(Role::SpinButton, FIELD)
            .rect()
            .center();
        h.event(Event::PointerMoved(start));
        h.event(Event::PointerButton {
            pos: start,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        h.run();
        let mut pos = start;
        for _ in 0..13 {
            pos.x += 3.0;
            h.event(Event::PointerMoved(pos));
            h.run();
        }
        h.event(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        });
        h.run();
        let dragged = parse(&draft_text(&h)).unwrap();
        assert!(dragged > 120, "exact={exact}: {dragged}");
        if whole_tenth {
            assert_eq!(dragged % 10, 0, "a drag in tenths lands on a tenth");
        }
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .dimensions()
                .wall_height_mm,
            3000,
            "a drag is only a draft"
        );
        assert!(!h.get_by_label("Apply").accesskit_node().is_disabled());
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
        let (_temp, mut h) = field_harness("1.2", false);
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

    let (_temp, mut h) = field_harness("1.2", false);
    h.input_mut()
        .events
        .extend([press(Key::Tab), Event::Text("2".into())]);
    h.step();
    h.run();
    assert_eq!(draft_text(&h), "2");

    let (_temp, mut h) = field_harness("1.2", false);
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

    let (_temp, mut h) = field_harness("1.2", false);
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
    for (events, expected, exact) in [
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
        let (_temp, mut h) = field_harness("1.2", false);
        h.get_by_role_and_label(Role::SpinButton, FIELD).click();
        h.run();
        let shown = format!("{events:?}");
        h.input_mut().events.extend(events);
        h.step();
        h.run();
        assert_eq!(draft_text(&h), expected, "{shown}");
        assert_eq!(h.state().exact_paint_height, exact, "{shown}");
    }
}

#[test]
fn shift_tab_back_into_the_field_selects_the_number() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    let (_temp, mut h) = field_harness("1.2", false);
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
        (vec![press(Key::ArrowUp), press(Key::Tab)], "1.3", None),
        (vec![text("5"), press(Key::Tab)], "5", None),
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
                    super::show(ui.ctx(), editor, None);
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
        // With a Tab in the batch egui decides where focus lands; the text is what matters.
        if let Some(focused) = focused {
            assert_eq!(
                h.get_by_role_and_label(Role::SpinButton, FIELD)
                    .is_focused(),
                focused,
                "click, {shown}"
            );
        }
    }
}
