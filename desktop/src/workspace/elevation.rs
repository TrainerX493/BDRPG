//! The paint elevation spinner. DragValue owns dragging; the focused field owns
//! its draft so a numeric nudge can occur between two real text edits.
use crate::elevation::{display_elevation as number, editable_display_range, TICKS_PER_UNIT};
use bdrpg::spatial::Elevation;
use bevy_egui::egui::{
    self, accesskit,
    text::{CCursor, CCursorRange},
    text_edit::TextEditState,
    Event, Id, Key, Modifiers, TextBuffer, Ui,
};
use editor_model::{editable_elevation, EDITABLE_ELEVATIONS};

const HINT: &str = "Enter an elevation from −1.2 to 1.2 with up to two decimal places.";
const HELP: &str = "Drag or type an elevation. Up and Down adjust it by 0.1.";
const NUDGE_TICKS: i32 = 10;

#[derive(Clone)]
struct Draft {
    pass: u64,
    base: Elevation,
    text: String,
    edited: bool,
}

enum Adjustment {
    Nudge(i32),
    Value(f64),
}

fn adjustment(event: &Event, id: Id) -> Option<Adjustment> {
    use accesskit::{Action, ActionData, ActionRequest, TreeId};
    match event {
        Event::Key {
            key: key @ (Key::ArrowUp | Key::ArrowDown),
            pressed: true,
            modifiers,
            ..
        } if modifiers.matches_logically(Modifiers::NONE) => {
            Some(Adjustment::Nudge(if *key == Key::ArrowUp { 1 } else { -1 }))
        }
        Event::AccessKitActionRequest(ActionRequest {
            action,
            target_node,
            target_tree: TreeId::ROOT,
            data,
        }) if *target_node == id.accesskit_id() => match (action, data) {
            (Action::Increment, _) => Some(Adjustment::Nudge(1)),
            (Action::Decrement, _) => Some(Adjustment::Nudge(-1)),
            (Action::SetValue, Some(ActionData::NumericValue(value))) => {
                Some(Adjustment::Value(*value))
            }
            _ => None,
        },
        _ => None,
    }
}

fn parse(value: &str) -> Option<Elevation> {
    let value = value.trim();
    let (sign, digits) = if let Some(rest) = value.strip_prefix(['−', '-']) {
        (-1, rest)
    } else {
        (1, value.strip_prefix('+').unwrap_or(value))
    };
    let digit = |n: u8| i32::from(n - b'0');
    let (whole, fraction) = match digits.split_once('.') {
        None => (digits, 0),
        Some((whole, fraction)) => match fraction.as_bytes() {
            [a @ b'0'..=b'9'] => (whole, 10 * digit(*a)),
            [a @ b'0'..=b'9', b @ b'0'..=b'9'] => (whole, 10 * digit(*a) + digit(*b)),
            _ => return None,
        },
    };
    if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let ticks = whole
        .parse::<i32>()
        .ok()?
        .checked_mul(TICKS_PER_UNIT)?
        .checked_add(fraction)?;
    Elevation::from_tenths(sign * ticks).filter(|&level| editable_elevation(level))
}

fn formatted(ui: &Ui, level: Elevation) -> String {
    ui.style().number_formatter.format(number(level), 1..=2)
}

pub(super) fn band_label(level: Elevation) -> String {
    format!(
        "Band {}",
        number(Elevation::from_level(level.rounded_level()))
    )
}

// A wrapped toolbar moves the grid under a press that commits a height.
// Keep both labels wide enough for a signed value, even on a read-only band.
pub(super) fn widths(ui: &Ui) -> (f32, f32) {
    let width = |font: egui::FontId, text: String| {
        ui.fonts_mut(|fonts| {
            let digit = ('0'..='9')
                .map(|c| fonts.glyph_width(&font, c))
                .fold(0., f32::max);
            text.chars()
                .map(|c| {
                    if c.is_ascii_digit() {
                        digit
                    } else {
                        fonts.glyph_width(&font, c)
                    }
                })
                .sum::<f32>()
                .ceil()
        })
    };
    let field = width(
        ui.style().drag_value_text_style.resolve(ui.style()),
        ui.style()
            .number_formatter
            .format(number(Elevation::from_level(i16::MIN)), 2..=2),
    );
    let band = width(
        egui::FontSelection::Default.resolve(ui.style()),
        band_label(Elevation::from_level(i16::MIN)),
    );
    (field + 2. * ui.spacing().button_padding.x, band)
}

// A nudge replaces the displayed number, not the user's selection. Keep
// both directed ends at the same field edge or decimal-relative position.
fn write_adjusted_text(text: &mut String, cursor: &mut CCursorRange, adjusted: String) {
    if *text == adjusted {
        return;
    }
    let first_digit = |s: &str| s.chars().position(|c| c.is_ascii_digit()).unwrap_or(0);
    let decimal = |s: &str| {
        s.split_once('.')
            .map_or(s, |(whole, _)| whole)
            .chars()
            .count()
    };
    let old_body = text.trim_end();
    let old_decimal = decimal(old_body);
    let new_decimal = decimal(&adjusted);
    let old_start = first_digit(text);
    let new_start = first_digit(&adjusted);
    let old_len = text.chars().count();
    let old_body_len = old_body.chars().count();
    let new_len = adjusted.chars().count();

    for edge in [&mut cursor.primary, &mut cursor.secondary] {
        let at = edge.index.0;
        let mapped = if at == 0 || at < old_start {
            0
        } else if at >= old_len || at > old_body_len {
            new_len
        } else if at <= old_decimal {
            new_decimal.saturating_sub(old_decimal - at).max(new_start)
        } else {
            (new_decimal + (at - old_decimal)).min(new_len)
        };
        edge.index = CCursor::new(mapped).index;
    }
    cursor.h_pos = None;
    *text = adjusted;
}

fn step(level: Elevation, delta: i32) -> Option<Elevation> {
    let min = Elevation::from_level(*EDITABLE_ELEVATIONS.start()).tenths();
    let max = Elevation::from_level(*EDITABLE_ELEVATIONS.end()).tenths();
    let mut ticks = level.tenths() + NUDGE_TICKS * delta;
    if editable_elevation(level) {
        ticks = ticks.clamp(min, max);
    }
    Elevation::from_tenths(ticks).filter(|&level| editable_elevation(level))
}

// AccessKit nudges use the keyboard step, not DragValue's finer pointer speed.
fn adjust_unfocused(ui: &Ui, id: Id, height: &mut Elevation) -> bool {
    let mut resolved = false;
    ui.input_mut(|input| {
        input.events.retain(|event| {
            if !matches!(event, Event::AccessKitActionRequest(_)) {
                return true;
            }
            let Some(adjustment) = adjustment(event, id) else {
                return true;
            };
            let level = match adjustment {
                Adjustment::Nudge(delta) => step(*height, delta),
                Adjustment::Value(value) => parse(&value.to_string()),
            };
            if let Some(level) = level {
                *height = level;
                resolved = true;
            }
            false
        });
    });
    resolved
}

fn submit(event: &Event) -> bool {
    matches!(event, Event::Key { key: Key::Enter, pressed: true, modifiers, .. }
        if modifiers.matches_logically(Modifiers::NONE))
}

// Text operations before a nudge use the same egui cursor and character-index
// operations as TextEdit. Everything not handled here stays with the widget.
fn edit_before_adjustment(
    ui: &Ui,
    id: Id,
    font_run: &egui::Galley,
    text: &mut String,
    cursor: &mut CCursorRange,
    undoer: &mut egui::util::undoer::Undoer<(CCursorRange, String)>,
    event: &Event,
) -> bool {
    if cursor.on_event(ui.os(), event, font_run, id) {
        return true;
    }
    let insert = match event {
        Event::Text(text) if !matches!(text.as_str(), "\n" | "\r") => {
            std::borrow::Cow::Borrowed(text.as_str())
        }
        Event::Paste(text) => std::borrow::Cow::Owned(text.replace(['\r', '\n'], " ")),
        Event::Copy | Event::Cut => {
            if !cursor.is_empty() {
                ui.copy_text(cursor.slice_str(text).into());
                if matches!(event, Event::Cut) {
                    *cursor = CCursorRange::one(text.delete_selected(cursor));
                }
            }
            return true;
        }
        Event::Key {
            key,
            modifiers,
            pressed: true,
            ..
        } => {
            if matches!(key, Key::Z | Key::Y) && modifiers.matches_logically(Modifiers::COMMAND) {
                let state = (*cursor, text.clone());
                let next = if *key == Key::Y || modifiers.shift {
                    undoer.redo(&state)
                } else {
                    undoer.undo(&state)
                };
                if let Some((at, next)) = next {
                    *cursor = *at;
                    text.clone_from(next);
                }
            } else if let Some(at) = delete_text(ui, font_run, text, *cursor, *key, *modifiers) {
                *cursor = CCursorRange::one(at);
            } else {
                return false;
            }
            return true;
        }
        _ => return false,
    };
    if !insert.is_empty() {
        let mut at = text.delete_selected(cursor);
        text.insert_text_at(&mut at, &insert, usize::MAX);
        *cursor = CCursorRange::one(at);
    }
    true
}

fn delete_text(
    ui: &Ui,
    run: &egui::Galley,
    text: &mut String,
    cursor: CCursorRange,
    key: Key,
    mods: Modifiers,
) -> Option<CCursor> {
    let at = match key {
        Key::H if mods.ctrl => text.delete_previous_char(cursor.primary),
        Key::K if mods.ctrl => text.delete_paragraph_after_cursor(run, &cursor),
        Key::U if mods.ctrl => text.delete_paragraph_before_cursor(run, &cursor),
        Key::W if mods.ctrl => match cursor.single() {
            Some(at) => text.delete_previous_word(at),
            None => text.delete_selected(&cursor),
        },
        Key::Backspace | Key::Delete => {
            let back = key == Key::Backspace;
            if !back && mods.shift && ui.os() == egui::os::OperatingSystem::Windows {
                return None;
            }
            match (back, mods.mac_cmd, cursor.single(), mods.alt || mods.ctrl) {
                (true, true, _, _) => text.delete_paragraph_before_cursor(run, &cursor),
                (false, true, _, _) => text.delete_paragraph_after_cursor(run, &cursor),
                (_, false, None, _) => text.delete_selected(&cursor),
                (true, false, Some(at), true) => text.delete_previous_word(at),
                (true, false, Some(at), false) => text.delete_previous_char(at),
                (false, false, Some(at), true) => text.delete_next_word(at),
                (false, false, Some(at), false) => text.delete_next_char(at),
            }
        }
        _ => return None,
    };
    Some(at)
}

fn stable_keyboard_batch(input: &egui::InputState) -> bool {
    input.focused
        && !input.key_pressed(Key::Escape)
        && !input
            .events
            .iter()
            .any(|e| matches!(e, Event::Ime(_) | Event::WindowFocused(false)))
}

// Egui has already seen Tab for focus navigation. Keep it and the following
// events out of this field only, so neither the old nor the deferred focus can
// read that suffix as edits. Leave ambiguous focus/pointer batches to egui.
fn take_tab_suffix(ui: &Ui, map_press: bool) -> Option<Vec<Event>> {
    let tab = |e: &Event| {
        matches!(e, Event::Key { key: Key::Tab, pressed: true, modifiers, .. }
            if modifiers.is_none() || modifiers.shift_only())
    };
    ui.input_mut(|input| {
        if !stable_keyboard_batch(input) {
            return None;
        }
        let at = input.events.iter().position(tab)?;
        let (before, suffix) = input.events.split_at(at);
        if before
            .iter()
            .any(|e| matches!(e, Event::PointerButton { .. }))
            || input.events.iter().any(|e| {
                matches!(e, Event::AccessKitActionRequest(request)
                    if request.action == accesskit::Action::Focus)
            })
        {
            return None;
        }
        let buttons = suffix
            .iter()
            .filter(|e| matches!(e, Event::PointerButton { pressed: true, .. }))
            .count();
        if buttons != 0 && !(map_press && buttons == 1) {
            return None;
        }
        let suffix = input.events.split_off(at);
        // Egui clicks the next focused control on any remaining Space or Enter.
        // Space has a separate text event; Enter ends editing until navigation.
        let mut submitted = false;
        input.events.retain(|event| {
            submitted |= submit(event);
            match event {
                Event::Key {
                    key: Key::Space | Key::Enter,
                    pressed: true,
                    ..
                } => false,
                Event::Key { pressed: true, .. }
                | Event::Text(_)
                | Event::Paste(_)
                | Event::Copy
                | Event::Cut => !submitted,
                _ => true,
            }
        });
        Some(suffix)
    })
}

// The one TextEdit takes ordinary editing, IME and pointer input. Interpret only
// through the last adjustment, or through the outgoing field's pre-Tab prefix
// before egui registers the focus transfer.
fn ordered_prefix(
    ui: &Ui,
    id: Id,
    draft: &mut Draft,
    height: &mut Elevation,
    leaving_by_tab: bool,
) -> Option<bool> {
    let prefix = ui.input(|input| {
        if !stable_keyboard_batch(input) || !leaving_by_tab && input.key_pressed(Key::Tab) {
            return None;
        }
        let first_submit = input
            .events
            .iter()
            .position(submit)
            .unwrap_or(input.events.len());
        let events = &input.events[..first_submit];
        let count = if leaving_by_tab {
            events.len()
        } else {
            events
                .iter()
                .rposition(|event| adjustment(event, id).is_some())?
                + 1
        };
        (count != 0).then(|| events[..count].to_vec())
    })?;

    let font = ui.style().drag_value_text_style.resolve(ui.style());
    let layout = |text: &str| {
        ui.fonts_mut(|f| f.layout_no_wrap(text.into(), font.clone(), ui.visuals().text_color()))
    };
    let mut state = TextEditState::load(ui.ctx(), id).unwrap_or_default();
    let mut galley = layout(&draft.text);
    let mut cursor = state
        .cursor
        .range(&galley)
        .unwrap_or_else(|| CCursorRange::select_all(&galley));
    let mut consumed = vec![false; prefix.len()];
    let mut resolved = None;
    let now = ui.input(|i| i.time);
    let mut undoer = state.undoer();
    undoer.feed_state(now, &(cursor, draft.text.clone()));

    for (idx, event) in prefix.iter().enumerate() {
        consumed[idx] = true;
        let before = draft.text.clone();
        if let Some(adjust) = adjustment(event, id) {
            let value = match adjust {
                Adjustment::Nudge(delta) => {
                    let shown = if draft.edited {
                        parse(&draft.text)
                    } else {
                        Some(*height)
                    };
                    if shown.is_none() {
                        resolved = Some(false);
                    }
                    shown.and_then(|level| step(level, delta))
                }
                Adjustment::Value(value) => parse(&value.to_string()),
            };
            if let Some(level) = value {
                *height = level;
                write_adjusted_text(&mut draft.text, &mut cursor, formatted(ui, level));
                draft.edited = false;
                resolved = Some(true);
            }
        } else {
            consumed[idx] = edit_before_adjustment(
                ui,
                id,
                &galley,
                &mut draft.text,
                &mut cursor,
                &mut undoer,
                event,
            );
            draft.edited |= draft.text != before;
        }
        if draft.text != before {
            galley = layout(&draft.text);
            state.cursor.set_char_range(Some(cursor));
            cursor = state.cursor.range(&galley).unwrap_or(cursor);
        }
    }

    undoer.feed_state(now, &(cursor, draft.text.clone()));
    state.set_undoer(undoer);
    state.cursor.set_char_range(Some(cursor));
    state.store(ui.ctx(), id);
    ui.input_mut(|i| {
        let mut controls = consumed.into_iter();
        i.events.retain(|_| !controls.next().unwrap_or(false));
    });
    resolved
}

pub(super) fn field(
    ui: &mut Ui,
    height: &mut Elevation,
    message: &mut Option<String>,
    map_press: bool,
) -> Option<Elevation> {
    let id = ui.next_auto_id();
    let draft_id = id.with("elevation_draft");
    let pass = ui.ctx().cumulative_pass_nr();
    let (escape, interrupted) = ui.input(|i| {
        (
            i.key_pressed(Key::Escape),
            !i.focused || i.events.contains(&Event::WindowFocused(false)),
        )
    });
    let previous = ui
        .data_mut(|data| {
            let prior = data.get_temp::<Draft>(draft_id);
            data.remove::<Draft>(draft_id);
            prior
        })
        .filter(|draft| draft.base == *height && draft.pass.saturating_add(1) >= pass);
    let fresh = previous.is_none();
    let mut draft = previous.unwrap_or_else(|| Draft {
        pass,
        base: *height,
        text: formatted(ui, *height),
        edited: false,
    });

    let before = *height;
    let tab_suffix = (!fresh
        && ui.is_enabled()
        && ui.memory(|mem| mem.has_focus(id) && mem.allows_interaction(ui.layer_id())))
    .then(|| take_tab_suffix(ui, map_press))
    .flatten();
    let leaving_by_tab = tab_suffix.is_some();
    let mut resolved = if leaving_by_tab {
        ordered_prefix(ui, id, &mut draft, height, true)
    } else {
        None
    };

    let editing = ui.is_enabled()
        && ui.memory_mut(|mem| {
            mem.interested_in_focus(id, ui.layer_id());
            mem.has_focus(id) && mem.is_above_modal_layer(ui.layer_id())
        });
    if editing && fresh {
        let mut state = TextEditState::load(ui.ctx(), id).unwrap_or_default();
        state.cursor.set_char_range(Some(CCursorRange::two(
            CCursor::new(0),
            CCursor::new(draft.text.chars().count()),
        )));
        state.store(ui.ctx(), id);
    }
    // Paint and Fill start on press, so resolve the same field before dispatch.
    let previous_focus = map_press.then(|| {
        ui.ctx().options_mut(|options| {
            std::mem::replace(
                &mut options.input_options.surrender_focus_on,
                egui::SurrenderFocusOn::Presses,
            )
        })
    });
    let widget = if editing {
        if !leaving_by_tab {
            resolved = ordered_prefix(ui, id, &mut draft, height, false);
        }
        let widget = ui.add(
            egui::TextEdit::singleline(&mut draft.text)
                .horizontal_align(ui.layout().horizontal_align())
                .vertical_align(ui.layout().vertical_align())
                .margin(ui.spacing().button_padding)
                .min_size(ui.spacing().interact_size)
                .id(id)
                .desired_width(ui.spacing().interact_size.x - 2.0 * ui.spacing().button_padding.x)
                .font(ui.style().drag_value_text_style.clone()),
        );
        draft.edited |= widget.changed();
        widget.widget_info(|| egui::WidgetInfo::drag_value(ui.is_enabled(), number(*height)));
        ui.ctx().accesskit_node_builder(id, |node| {
            node.add_action(accesskit::Action::SetValue);
            node.add_action(accesskit::Action::Increment);
            node.add_action(accesskit::Action::Decrement);
            node.clear_label();
        });
        widget
    } else {
        if !interrupted
            && ui.is_enabled()
            && ui.memory(|mem| mem.is_above_modal_layer(ui.layer_id()))
            && adjust_unfocused(ui, id, height)
        {
            resolved = Some(true);
        }
        let mut value = number(*height);
        let formatter = ui.style().number_formatter.clone();
        let widget = ui.add(
            egui::DragValue::new(&mut value)
                .speed(0.01)
                .fixed_decimals(2)
                .custom_formatter(move |value, _| formatter.format(value, 1..=2))
                .range(editable_display_range())
                .clamp_existing_to_range(false),
        );
        if !interrupted && value != number(*height) {
            if let Some(level) = parse(&value.to_string()) {
                *height = level;
                resolved = Some(true);
            }
        }
        widget
    }
    .on_hover_text(HELP);
    ui.ctx().accesskit_node_builder(id, |node| {
        let range = editable_display_range();
        node.set_min_numeric_value(*range.start());
        node.set_max_numeric_value(*range.end());
        node.set_numeric_value_step(f64::from(NUDGE_TICKS) / f64::from(TICKS_PER_UNIT));
    });
    if let Some(previous) = previous_focus {
        ui.ctx()
            .options_mut(|options| options.input_options.surrender_focus_on = previous);
    }

    if let Some(events) = tab_suffix {
        ui.input_mut(|input| input.events.extend(events));
    }
    let lost = widget.lost_focus() || leaving_by_tab;
    let cancelled = lost && escape;
    if !cancelled && !interrupted && lost && draft.edited {
        if let Some(level) = parse(&draft.text) {
            *height = level;
            resolved = Some(true);
        } else {
            resolved = Some(false);
        }
    }
    let rejected = resolved == Some(false);
    if cancelled || rejected {
        *message = Some(HINT.into());
        ui.ctx().request_repaint();
    } else if resolved == Some(true) || *height != before {
        if message.as_deref() == Some(HINT) {
            *message = None;
        }
        ui.ctx().request_repaint();
    }
    // Report this pass's parsed text for display only. A map press still
    // resolves the draft above before any command can use the session.
    let mut preview = Some(*height);
    if !cancelled && !leaving_by_tab && ui.memory(|mem| mem.has_focus(id)) {
        if editing && draft.edited {
            preview = parse(&draft.text);
        }
        draft.base = *height;
        draft.pass = pass;
        ui.data_mut(|data| data.insert_temp(draft_id, draft));
    }
    if cancelled || rejected || interrupted || map_press && widget.has_focus() && !leaving_by_tab {
        return None;
    }
    preview
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paint_elevation_display_round_trips_every_editable_tick_but_not_script_units() {
        for ticks in -120..=120 {
            let height = Elevation::from_tenths(ticks).unwrap();
            let shown = number(height).to_string();
            assert_eq!(parse(&shown), Some(height), "{ticks} ticks: {shown}");
        }
        for (raw, text, ticks) in [
            ("12", "1.2", 120),
            ("4", "0.4", 40),
            ("1", "0.1", 10),
            ("0.1", "0.01", 1),
            ("-0.6", "-0.06", -6),
            ("-32768", "-3276.8", -327680),
            ("32766.9", "3276.69", 327669),
            ("32767", "3276.7", 327670),
        ] {
            let height: Elevation = raw.parse().unwrap();
            assert_eq!(height.tenths(), ticks);
            assert_eq!(height.to_string(), raw);
            assert_eq!(number(height).to_string(), text);
            assert_eq!(parse(text), editable_elevation(height).then_some(height));
        }
        for invalid in [
            "0.",
            ".2",
            "0.001",
            "-1.21",
            "1.21",
            "1e0",
            "+-0.1",
            "2147483647.09",
        ] {
            assert_eq!(parse(invalid), None, "{invalid}");
        }
    }

    #[test]
    fn paint_elevation_accessibility_actions_use_the_same_display_units() {
        use accesskit::{Action, ActionData, ActionRequest, Role, TreeId};
        use egui_kittest::{
            kittest::{NodeT, Queryable},
            Harness,
        };

        for focused in [false, true] {
            let mut h = Harness::builder().build_ui_state(
                |ui, (id, level, message)| {
                    *id = ui.next_auto_id();
                    field(ui, level, message, false);
                },
                (Id::NULL, Elevation::from_level(4), None),
            );
            h.run();
            if focused {
                h.get_by_role(Role::SpinButton).click();
                h.run();
            }
            let spinner = h.get_by_role(Role::SpinButton);
            let node = spinner.accesskit_node();
            assert_eq!(spinner.is_focused(), focused);
            assert_eq!(node.min_numeric_value(), Some(-1.2));
            assert_eq!(node.max_numeric_value(), Some(1.2));
            assert_eq!(node.numeric_value_step(), Some(0.1));
            let target_node = h.state().0.accesskit_id();
            for (action, value, ticks) in [
                (Action::SetValue, Some(-0.01), -1),
                (Action::Increment, None, 9),
                (Action::Decrement, None, -1),
                (Action::SetValue, Some(1.19), 119),
                (Action::Increment, None, 120),
                (Action::SetValue, Some(0.001), 120),
            ] {
                h.input_mut()
                    .events
                    .push(Event::AccessKitActionRequest(ActionRequest {
                        action,
                        target_node,
                        target_tree: TreeId::ROOT,
                        data: value.map(ActionData::NumericValue),
                    }));
                h.run();
                assert_eq!(h.state().1.tenths(), ticks, "{focused}: {action:?}");
            }
        }
    }

    #[test]
    fn paint_elevation_tab_keeps_native_focus_and_passes_the_suffix_on() {
        use egui::accesskit::Role;
        use egui_kittest::{kittest::Queryable, Harness};

        for scale in [1., 1.5] {
            for reverse in [false, true] {
                let mut h = Harness::builder()
                    .with_pixels_per_point(scale)
                    .build_ui_state(
                        |ui, (left, amount, message, right, after)| {
                            ui.text_edit_singleline(left);
                            field(ui, amount, message, false);
                            *after = ui.input(|input| input.events.clone());
                            // Like a DragValue, become focus-aware before laying out text.
                            let next = ui.next_auto_id();
                            ui.memory_mut(|mem| mem.interested_in_focus(next, ui.layer_id()));
                            ui.add(egui::TextEdit::singleline(right).id(next));
                        },
                        (
                            "left".to_owned(),
                            Elevation::from_tenths(31).unwrap(),
                            None,
                            "right".to_owned(),
                            Vec::new(),
                        ),
                    );
                h.get_by_role(Role::SpinButton).click();
                h.run();
                assert!(h.get_by_role(Role::SpinButton).is_focused());

                let key = |key, modifiers| Event::Key {
                    key,
                    modifiers,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                };
                let suffix = Event::Text("!".into());
                h.input_mut().events.extend([
                    key(Key::ArrowUp, Modifiers::NONE),
                    key(Key::A, Modifiers::COMMAND),
                    Event::Text("0.6".into()),
                    key(
                        Key::Tab,
                        if reverse {
                            Modifiers::SHIFT
                        } else {
                            Modifiers::NONE
                        },
                    ),
                    suffix.clone(),
                ]);
                h.step();
                assert_eq!(h.state().1.tenths(), 60);
                assert!(h.state().4.contains(&suffix));
                assert!(!h.state().4.contains(&Event::Text("0.6".into())));
                assert_eq!(h.state().3, if reverse { "right" } else { "right!" });
                h.run();
                assert!(!h.get_by_role(Role::SpinButton).is_focused());
                let destination = if reverse { "left" } else { "right!" };
                assert!(h
                    .get_by(|node| {
                        node.role() == Role::TextInput
                            && node.value().as_deref() == Some(destination)
                    })
                    .is_focused());
                if reverse {
                    // egui moves to the previous widget at the next update.
                    h.input_mut().events.push(suffix);
                    h.step();
                    assert_eq!(h.state().0, "left!");
                }
            }
        }
    }

    #[test]
    fn paint_elevation_nudge_preserves_selection_edges_for_every_tick() {
        let style = egui::Style::default();
        let formatted = |value| style.number_formatter.format(number(value), 1..=2);
        for ticks in -120..=120 {
            let before = Elevation::from_tenths(ticks).unwrap();
            let original = formatted(before);
            let len = original.chars().count();
            let dot = original.chars().position(|c| c == '.').unwrap();
            for delta in [-1, 1] {
                let level = step(before, delta).unwrap();
                assert_eq!(level.tenths(), (ticks + 10 * delta).clamp(-120, 120));
                let adjusted = formatted(level);
                let new_len = adjusted.chars().count();
                let new_dot = adjusted.chars().position(|c| c == '.').unwrap();
                for (from, to) in [
                    ([len, 0], [new_len, 0]),
                    ([0, len], [0, new_len]),
                    ([len, len], [new_len, new_len]),
                    ([0, 0], [0, 0]),
                    ([dot, dot + 1], [new_dot, new_dot + 1]),
                ] {
                    let mut text = original.clone();
                    let mut cursor =
                        CCursorRange::two(CCursor::new(from[1]), CCursor::new(from[0]));
                    write_adjusted_text(&mut text, &mut cursor, adjusted.clone());
                    assert_eq!(parse(&text), Some(level));
                    assert_eq!(
                        [cursor.primary.index.0, cursor.secondary.index.0],
                        to,
                        "{ticks} → {}, selection {from:?}",
                        level.tenths()
                    );
                }
            }
        }
    }
}
