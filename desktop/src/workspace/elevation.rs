//! The paint elevation spinner. DragValue owns dragging; the focused field owns
//! its draft so a numeric nudge can occur between two real text edits.
use crate::elevation::{display_elevation as number, editable_display_range, TICKS_PER_UNIT};
use bdrpg::project::MapId;
use bdrpg::spatial::Elevation;
use bevy_egui::egui::{
    self, accesskit,
    text::{CCursor, CCursorRange},
    text_edit::TextEditState,
    Event, Id, Key, Modifiers, PointerButton, Response, TextBuffer, Ui,
};
use editor_model::{editable_elevation, EDITABLE_ELEVATIONS};
use std::ops::{Range, RangeInclusive};

const EXACT_HINT: &str = "Enter an elevation from −1.2 to 1.2 with up to two decimal places.";
const TENTHS_HINT: &str =
    "Enter an elevation in tenths from −1.2 to 1.2, or turn on Exact height in Brushes.";
const EXACT_RETRY_HINT: &str = "Height not applied. Enter the height again.";
const HELP: &str = "Drag or type an elevation. Up and Down adjust it by 0.1.";
const NUDGE_TICKS: i32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Precision {
    Tenths,
    Exact,
}

impl Precision {
    // An existing fine brush height can come from a map's start, a tab or the script units.
    pub(super) fn for_brush(height: Elevation, exact: bool) -> Self {
        if exact || height.whole_level().is_none() {
            Self::Exact
        } else {
            Self::Tenths
        }
    }

    fn parse(self, text: &str) -> Option<Elevation> {
        parse(text).filter(|height| self == Self::Exact || height.whole_level().is_some())
    }

    fn decimals(self) -> RangeInclusive<usize> {
        match self {
            Self::Tenths => 1..=1,
            Self::Exact => 1..=2,
        }
    }

    fn format(self, ui: &Ui, height: Elevation) -> String {
        ui.style()
            .number_formatter
            .format(number(height), self.decimals())
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Tenths => TENTHS_HINT,
            Self::Exact => EXACT_HINT,
        }
    }
}

pub(super) fn refresh_hint_for_exact_height(message: &mut Option<String>) {
    if message.as_deref() == Some(TENTHS_HINT) {
        *message = Some(EXACT_RETRY_HINT.into());
    }
}

#[derive(Clone)]
struct Draft {
    pass: u64,
    base: Elevation,
    precision: Precision,
    text: String,
    edited: bool,
}

#[derive(Clone)]
struct DisplayedField {
    id: Id,
    map: MapId,
    pass: u64,
    keys: Vec<Event>,
}

#[derive(Clone)]
struct OpeningTab {
    from: Id,
    map: MapId,
    pass: u64,
    keys: Vec<Event>,
}

#[derive(Clone)]
struct ClickSurrender(egui::SurrenderFocusOn);

pub(super) fn remember_field(ui: &Ui, id: Id, map: MapId) {
    // Only the visible map's spinner. Egui itself remembers the hit rect.
    let shown = DisplayedField {
        id,
        map,
        pass: ui.ctx().cumulative_pass_nr(),
        keys: Vec::new(),
    };
    ui.data_mut(|data| data.insert_temp(Id::NULL, shown));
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

pub(super) fn parse(value: &str) -> Option<Elevation> {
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

pub(super) fn band_label(level: Elevation) -> String {
    format!(
        "Band {}",
        number(Elevation::from_level(level.rounded_level()))
    )
}

/// The widest number the Elevation field is sized for (owner, 2026-12-20):
/// −12.0 in tenths and −12.00 with Exact height, so switching modes keeps
/// one width. The field shows an ASCII hyphen for a negative height.
const FIELD_SIZED_FOR: &str = "-12.00";

// A wrapped toolbar moves the grid under a press that commits a height.
// The field fits −12.00, which covers every editable height in either mode,
// so its width is fixed while you paint. It grows only to show a read-only
// height wider than that (beyond about ±1000, or ±100.00 between tenths, far
// past any real map); leaving such a height can rewrap the toolbar once, an
// accepted edge case (#263 R1 L3). The band label stays wide enough for any
// signed band.
pub(super) fn widths(ui: &Ui, height: Elevation) -> (f32, f32) {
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
    let font = ui.style().drag_value_text_style.resolve(ui.style());
    // Exact height shows up to two decimals; tenths show one.
    let shown = ui.style().number_formatter.format(number(height), 1..=2);
    let field = width(font.clone(), FIELD_SIZED_FOR.into()).max(width(font, shown));
    let band = width(
        egui::FontSelection::Default.resolve(ui.style()),
        band_label(Elevation::from_level(i16::MIN)),
    );
    (field + 2. * ui.spacing().button_padding.x, band)
}

// A nudge replaces the displayed number, not the user's selection. Keep
// both directed ends at the same field edge or decimal-relative position.
pub(crate) fn write_adjusted_text(text: &mut String, cursor: &mut CCursorRange, adjusted: String) {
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

/// Pointer and accessibility shortcuts to the existing keyboard step.
pub(super) fn stepper(
    ui: &mut Ui,
    field_id: Id,
    height: &mut Elevation,
    preview: Option<Elevation>,
    enabled: bool,
) -> Option<Elevation> {
    let next = |delta| {
        preview
            .and_then(|level| step(level, delta))
            .filter(|&level| Some(level) != preview)
    };
    let (up, down) = (next(1), next(-1));
    let selected = match arrow_buttons(
        ui,
        ["Increase elevation", "Decrease elevation"],
        [enabled && up.is_some(), enabled && down.is_some()],
    ) {
        Some(1) => up,
        Some(_) => down,
        None => None,
    };
    if let Some(next) = selected {
        *height = next;
        refresh_stepper_draft(ui, field_id, next);
        ui.ctx().request_repaint();
    }
    selected.or(preview)
}

/// An up and a down arrow button stacked in one row-height square, like a
/// numeric spinner. Returns 1 or −1 for the arrow clicked this pass.
pub(crate) fn arrow_buttons(ui: &mut Ui, names: [&str; 2], enabled: [bool; 2]) -> Option<i32> {
    // Both click targets share one ordinary toolbar row, like a numeric spinner.
    // Stacking two standard-height button widgets changes the canvas viewport.
    let row = ui.spacing().interact_size.y;
    let (id, slot) = ui.allocate_space(egui::Vec2::splat(row));
    let mut selected = None;
    for ((delta, upper), (name, enabled)) in [(1, true), (-1, false)]
        .into_iter()
        .zip(names.into_iter().zip(enabled))
    {
        let mut rect = slot;
        if upper {
            rect.max.y = slot.center().y - 0.5;
        } else {
            rect.min.y = slot.center().y + 0.5;
        }
        let arrow = ui.add_enabled(enabled, |ui: &mut Ui| {
            let arrow = ui.interact(rect, id.with(delta), egui::Sense::CLICK);
            if ui.is_rect_visible(rect) {
                let style = ui.style().interact(&arrow);
                ui.painter().rect(
                    rect,
                    style.corner_radius,
                    style.weak_bg_fill,
                    style.bg_stroke,
                    egui::StrokeKind::Inside,
                );
                let center = rect.center();
                let tip = (rect.height() * 0.30).min(2.5) * if upper { -1.0 } else { 1.0 };
                ui.painter().add(egui::Shape::convex_polygon(
                    vec![
                        center + egui::vec2(0.0, tip),
                        center + egui::vec2(4.0, -tip),
                        center + egui::vec2(-4.0, -tip),
                    ],
                    style.fg_stroke.color,
                    egui::Stroke::NONE,
                ));
            }
            arrow
        });
        arrow.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, arrow.enabled(), name)
        });
        if arrow.on_hover_text(name).clicked() {
            selected = Some(delta);
        }
    }
    selected
}

// An accessible button click can leave the field focused. Record the
// accepted button value even if it equals the previous committed height.
fn refresh_stepper_draft(ui: &Ui, id: Id, level: Elevation) {
    let draft_id = id.with("elevation_draft");
    let Some(mut draft) = ui.data(|data| data.get_temp::<Draft>(draft_id)) else {
        return;
    };
    let adjusted = draft.precision.format(ui, level);
    if let Some((mut state, mut cursor)) = TextEditState::load(ui.ctx(), id)
        .and_then(|state| state.cursor.char_range().map(|cursor| (state, cursor)))
    {
        write_adjusted_text(&mut draft.text, &mut cursor, adjusted.clone());
        state.cursor.set_char_range(Some(cursor));
        state.store(ui.ctx(), id);
    }
    draft.text = adjusted;
    draft.base = level;
    draft.edited = false;
    ui.data_mut(|data| data.insert_temp(draft_id, draft));
}

// AccessKit nudges use the keyboard step, not DragValue's finer pointer speed.
fn adjust_unfocused(
    ui: &Ui,
    id: Id,
    height: &mut Elevation,
    interactive: bool,
    precision: Precision,
) -> bool {
    let mut resolved = false;
    ui.input_mut(|input| {
        input.events.retain(|event| {
            if !matches!(event, Event::AccessKitActionRequest(_)) {
                return true;
            }
            let Some(adjustment) = adjustment(event, id) else {
                return true;
            };
            // DragValue reads these requests even when its UI is disabled.
            if interactive {
                let level = match adjustment {
                    Adjustment::Nudge(delta) => step(*height, delta),
                    Adjustment::Value(value) => precision.parse(&value.to_string()),
                };
                if let Some(level) = level {
                    *height = level;
                    resolved = true;
                }
            }
            false
        });
    });
    resolved
}

pub(crate) fn submit(event: &Event) -> bool {
    matches!(event, Event::Key { key: Key::Enter, pressed: true, modifiers, .. }
        if modifiers.matches_logically(Modifiers::NONE))
}

// Text operations before a nudge use the same egui cursor and character-index
// operations as TextEdit. Everything not handled here stays with the widget.
pub(crate) fn edit_before_adjustment(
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

fn uninterrupted_keyboard_batch(input: &egui::InputState) -> bool {
    input.focused
        && !input
            .events
            .iter()
            .any(|e| matches!(e, Event::Ime(_) | Event::WindowFocused(false)))
}

pub(crate) fn stable_keyboard_batch(input: &egui::InputState) -> bool {
    uninterrupted_keyboard_batch(input) && !input.key_pressed(Key::Escape)
}

pub(crate) fn escape_press(event: &Event) -> bool {
    matches!(event, Event::Key { key: Key::Escape, pressed: true, modifiers, .. }
        if modifiers.is_none())
}

pub(crate) fn tab_press(event: &Event) -> bool {
    matches!(event, Event::Key { key: Key::Tab, pressed: true, modifiers, .. }
        if modifiers.is_none() || modifiers.shift_only())
}

fn draft_boundary(event: &Event) -> bool {
    submit(event) || tab_press(event) || escape_press(event)
}

#[derive(Default)]
pub(crate) struct PrimaryGesture {
    pub(crate) press: Option<usize>,
    pub(crate) release: Option<usize>,
}

pub(crate) fn single_primary_gesture(events: &[Event]) -> Option<PrimaryGesture> {
    let mut gesture = PrimaryGesture::default();
    for (idx, event) in events.iter().enumerate() {
        match event {
            Event::PointerButton {
                button: PointerButton::Primary,
                pressed: true,
                ..
            } if gesture.press.is_none() && gesture.release.is_none() => gesture.press = Some(idx),
            Event::PointerButton {
                button: PointerButton::Primary,
                pressed: false,
                ..
            } if gesture.release.is_none() => gesture.release = Some(idx),
            Event::PointerButton { .. } | Event::PointerGone | Event::Touch { .. } => return None,
            _ => {}
        }
    }
    Some(gesture)
}

pub(crate) fn keyboard_edit(event: &Event) -> bool {
    matches!(
        event,
        Event::Key { pressed: true, .. }
            | Event::Text(_)
            | Event::Paste(_)
            | Event::Copy
            | Event::Cut
    )
}

pub(crate) fn click_text_start(widget: &Response) -> Option<usize> {
    if !widget.enabled() || !widget.clicked_by(PointerButton::Primary) {
        return None;
    }
    widget.ctx.input(|input| {
        if !uninterrupted_keyboard_batch(input)
            || input
                .events
                .iter()
                .any(|event| matches!(event, Event::AccessKitActionRequest(_)))
        {
            return None;
        }
        let release = single_primary_gesture(&input.events)?.release?;
        let (before, after) = input.events.split_at(release + 1);
        (!before.iter().any(keyboard_edit) && after.iter().any(keyboard_edit))
            .then_some(release + 1)
    })
}

fn shown_field(ctx: &egui::Context, map: MapId) -> Option<DisplayedField> {
    ctx.data(|data| data.get_temp::<DisplayedField>(Id::NULL))
        .filter(|shown| {
            shown.map == map && shown.pass.checked_add(1) == Some(ctx.cumulative_pass_nr())
        })
}

// Reserve the verified opening click's keys before any other widget sees them.
// The spinner takes the keys only if its ID and pass match egui's click.
// Return true when the batch still belongs to editing, not after Escape.
pub(crate) fn claim_elevation_click_text(ctx: &egui::Context, map: MapId) -> bool {
    let Some(mut shown) = shown_field(ctx, map) else {
        return false;
    };
    if ctx.memory(|mem| mem.has_focus(shown.id))
        || !ctx.interaction_snapshot(|hit| hit.clicked == Some(shown.id))
    {
        return false;
    }
    let Some(start) = ctx.read_response(shown.id).and_then(|widget| {
        ctx.memory(|mem| mem.allows_interaction(widget.layer_id))
            .then(|| click_text_start(&widget))
            .flatten()
    }) else {
        return false;
    };
    let cancelled = ctx.input_mut(|input| {
        let end = input.events[start..]
            .iter()
            .position(draft_boundary)
            .map(|at| start + at)
            .filter(|&at| escape_press(&input.events[at]));
        if let Some(end) = end {
            // Tell the spinner that its click was cancelled. Leave Escape and
            // subsequent keys in place so ordinary shortcuts can see them.
            shown.keys.push(input.events[end].clone());
            input
                .events
                .extract_if(start..end, |event| keyboard_edit(event))
                .for_each(drop);
        } else {
            shown.keys = input
                .events
                .extract_if(start.., |event| keyboard_edit(event))
                .collect();
        }
        end.is_some()
    });
    if !cancelled {
        crate::shortcuts::normalize_text_keys(&mut shown.keys);
        // Egui already read navigation keys in begin_pass. Don't let that
        // request depart the old owner before the spinner has its click.
        ctx.memory_mut(|mem| mem.move_focus(egui::FocusDirection::None));
    }
    ctx.data_mut(|data| data.insert_temp(Id::NULL, shown));
    !cancelled
}

fn take_click_text_claim(ui: &Ui, id: Id, pass: u64) -> Option<DisplayedField> {
    ui.data_mut(|data| {
        let shown = data.get_temp::<DisplayedField>(Id::NULL)?;
        if shown.id != id || shown.pass.checked_add(1) != Some(pass) || shown.keys.is_empty() {
            return None;
        }
        data.remove::<DisplayedField>(Id::NULL);
        Some(shown)
    })
}

// Shift-Tab installs the native predecessor on the following pass; only
// then may that widget receive keys originally sent after the boundary.
pub(crate) fn resume_elevation_tab(ctx: &egui::Context, map: MapId) {
    let pass = ctx.cumulative_pass_nr();
    let pending = ctx.data_mut(|data| {
        let pending = data.get_temp::<OpeningTab>(Id::NULL);
        data.remove::<OpeningTab>(Id::NULL);
        pending
    });
    let Some(mut pending) = pending.filter(|p| {
        p.map == map
            && p.pass.checked_add(1) == Some(pass)
            && ctx.memory(|mem| {
                mem.had_focus_last_frame(p.from) && mem.focused().is_some_and(|id| id != p.from)
            })
    }) else {
        return;
    };
    if !ctx.input(|input| {
        stable_keyboard_batch(input)
            && !input.events.iter().any(|event| {
                matches!(
                    event,
                    Event::PointerButton { .. }
                        | Event::PointerGone
                        | Event::Touch { .. }
                        | Event::AccessKitActionRequest(_)
                ) || tab_press(event)
            })
    }) {
        return;
    }
    ctx.input_mut(|input| {
        pending.keys.append(&mut input.events);
        input.events = pending.keys;
    });
}

fn forward_from_opening_click(ui: &Ui, id: Id, keys: Vec<Event>) {
    ui.memory_mut(|mem| {
        mem.surrender_focus(id);
        mem.move_focus(egui::FocusDirection::Next);
    });
    // There was exactly one qualified click. It has already focused the
    // spinner; don't let that old click dismiss its new native successor.
    let policy = ui.ctx().options_mut(|opts| {
        std::mem::replace(
            &mut opts.input_options.surrender_focus_on,
            egui::SurrenderFocusOn::Never,
        )
    });
    ui.data_mut(|data| data.insert_temp(Id::NULL, ClickSurrender(policy)));
    ui.input_mut(|input| input.events.extend(keys));
}

pub(super) fn restore_opening_click_focus_policy(ctx: &egui::Context) {
    let policy = ctx.data_mut(|data| {
        let prior = data.get_temp::<ClickSurrender>(Id::NULL);
        data.remove::<ClickSurrender>(Id::NULL);
        prior
    });
    if let Some(policy) = policy {
        ctx.options_mut(|opts| opts.input_options.surrender_focus_on = policy.0);
    }
}

// Egui has already seen Tab for focus navigation. Keep it and the following
// events out of this field only, so neither the old nor the deferred focus can
// read that suffix as edits. Native input delivers a single canvas gesture
// before or after the keyboard prefix; a canvas press doesn't own that text.
pub(crate) fn take_tab_suffix(ui: &Ui, map_press: bool) -> Option<Vec<Event>> {
    ui.input_mut(|input| {
        if !stable_keyboard_batch(input) {
            return None;
        }
        let at = input.events.iter().position(tab_press)?;
        let (before, suffix) = input.events.split_at(at);
        if input.events.iter().any(|e| {
            matches!(e, Event::AccessKitActionRequest(request)
                if request.action == accesskit::Action::Focus)
        }) {
            return None;
        }
        if map_press {
            single_primary_gesture(&input.events)?.press?;
        } else if before
            .iter()
            .any(|e| matches!(e, Event::PointerButton { .. }))
            || suffix
                .iter()
                .any(|e| matches!(e, Event::PointerButton { pressed: true, .. }))
        {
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
    let count = ui.input(|input| {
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
        (count != 0).then_some(count)
    })?;
    apply_ordered_edits(ui, id, draft, height, 0..count)
}

fn apply_ordered_edits(
    ui: &Ui,
    id: Id,
    draft: &mut Draft,
    height: &mut Elevation,
    range: Range<usize>,
) -> Option<bool> {
    let edits = ui.input(|input| input.events[range.clone()].to_vec());
    let (resolved, consumed) = apply_edits(ui, id, draft, height, &edits);
    ui.input_mut(|i| {
        let mut at = 0;
        i.events.retain(|_| {
            let consumed = range.contains(&at) && consumed[at - range.start];
            at += 1;
            !consumed
        });
    });
    resolved
}

fn apply_edits(
    ui: &Ui,
    id: Id,
    draft: &mut Draft,
    height: &mut Elevation,
    edits: &[Event],
) -> (Option<bool>, Vec<bool>) {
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
    let mut consumed = vec![false; edits.len()];
    let mut resolved = None;
    let now = ui.input(|i| i.time);
    let mut undoer = state.undoer();
    undoer.feed_state(now, &(cursor, draft.text.clone()));

    for (idx, event) in edits.iter().enumerate() {
        consumed[idx] = true;
        let before = draft.text.clone();
        if let Some(adjust) = adjustment(event, id) {
            let value = match adjust {
                Adjustment::Nudge(delta) => {
                    let shown = if draft.edited {
                        draft.precision.parse(&draft.text)
                    } else {
                        Some(*height)
                    };
                    if shown.is_none() {
                        resolved = Some(false);
                    }
                    shown.and_then(|level| step(level, delta))
                }
                Adjustment::Value(value) => draft.precision.parse(&value.to_string()),
            };
            if let Some(level) = value {
                *height = level;
                write_adjusted_text(
                    &mut draft.text,
                    &mut cursor,
                    draft.precision.format(ui, level),
                );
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
    (resolved, consumed)
}

pub(super) fn field(
    ui: &mut Ui,
    height: &mut Elevation,
    message: &mut Option<String>,
    map_press: bool,
    precision: Precision,
    finish_draft: bool,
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
    let interactive =
        ui.is_enabled() && !interrupted && ui.memory(|mem| mem.allows_interaction(ui.layer_id()));
    let opening = (interactive && !map_press)
        .then(|| take_click_text_claim(ui, id, pass))
        .flatten();
    let opening_tab = opening.as_ref().and_then(|opening| {
        let (at, tab) = opening
            .keys
            .iter()
            .take_while(|e| !escape_press(e))
            .enumerate()
            .find(|(_, e)| tab_press(e))?;
        let reverse = matches!(tab, Event::Key { modifiers, .. } if modifiers.shift_only());
        Some((at, reverse))
    });
    if opening_tab.is_some_and(|(_, reverse)| reverse) {
        // Before the spinner registers, egui still knows the actual preceding
        // widget. Schedule Previous, then let DragValue handle the click.
        ui.memory_mut(|mem| {
            mem.request_focus(id);
            mem.move_focus(egui::FocusDirection::Previous);
            mem.interested_in_focus(id, ui.layer_id());
            mem.surrender_focus(id);
        });
    }
    let previous = ui
        .data_mut(|data| {
            let prior = data.get_temp::<Draft>(draft_id);
            data.remove::<Draft>(draft_id);
            prior
        })
        .filter(|draft| {
            opening.is_none()
                && draft.base == *height
                && draft.precision == precision
                && draft.pass.saturating_add(1) >= pass
        });
    let fresh = previous.is_none();
    let mut draft = previous.unwrap_or_else(|| Draft {
        pass,
        base: *height,
        precision,
        text: precision.format(ui, *height),
        edited: false,
    });

    let before = *height;
    let owns_draft = interactive && !fresh && ui.memory(|mem| mem.has_focus(id));
    let tab_suffix = owns_draft.then(|| take_tab_suffix(ui, map_press)).flatten();
    let leaving_by_tab = tab_suffix.is_some();
    // A competing input must not let the canvas use the last, stale draft.
    let ambiguous_map_tab = map_press
        && owns_draft
        && !leaving_by_tab
        && ui.input(|input| input.events.iter().any(tab_press));
    let mut resolved = if leaving_by_tab {
        ordered_prefix(ui, id, &mut draft, height, true)
    } else {
        None
    };

    let mut opening_ends = false;
    let mut opening_cancelled = false;
    let mut forward_keys = None;
    let editing = interactive
        && ui.memory_mut(|mem| {
            mem.interested_in_focus(id, ui.layer_id());
            mem.has_focus(id)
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
        if adjust_unfocused(ui, id, height, interactive, precision) {
            resolved = Some(true);
        }
        let mut value = number(*height);
        let formatter = ui.style().number_formatter.clone();
        let decimals = *precision.decimals().end();
        let widget = ui.add_enabled(
            interactive,
            egui::DragValue::new(&mut value)
                .speed(0.01)
                .fixed_decimals(decimals)
                .custom_formatter(move |value, _| formatter.format(value, precision.decimals()))
                .range(editable_display_range())
                .clamp_existing_to_range(false),
        );
        if interactive && value != number(*height) {
            if let Some(level) = precision.parse(&value.to_string()) {
                *height = level;
                resolved = Some(true);
            }
        }
        if let Some(batch) =
            opening.filter(|_| widget.clicked_by(PointerButton::Primary) && widget.has_focus())
        {
            let end = batch.keys.iter().position(draft_boundary);
            opening_ends = end.is_some();
            opening_cancelled = end.is_some_and(|at| escape_press(&batch.keys[at]));
            // DragValue has now selected the number for a genuine new click.
            // Feed the reserved keys to the same draft editor and undo state.
            if !opening_cancelled {
                resolved = apply_edits(
                    ui,
                    id,
                    &mut draft,
                    height,
                    &batch.keys[..end.unwrap_or(batch.keys.len())],
                )
                .0
                .or(resolved);
            }
            if let Some((at, reverse)) = opening_tab {
                let keys = batch.keys.into_iter().skip(at + 1).collect::<Vec<_>>();
                if reverse {
                    if !keys.is_empty() {
                        ui.data_mut(|data| {
                            data.insert_temp(
                                Id::NULL,
                                OpeningTab {
                                    from: id,
                                    map: batch.map,
                                    pass,
                                    keys,
                                },
                            )
                        });
                        ui.ctx()
                            .request_discard("Deliver elevation typing after native Shift-Tab");
                    }
                } else {
                    forward_keys = Some(keys);
                }
            } else if opening_ends {
                widget.surrender_focus();
            }
            ui.ctx().request_repaint();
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
    let finish = widget.lost_focus() || leaving_by_tab || opening_ends || finish_draft;
    let cancelled = opening_cancelled || finish && escape;
    if interactive && !cancelled && !ambiguous_map_tab && finish && draft.edited {
        if let Some(level) = precision.parse(&draft.text) {
            *height = level;
            draft.edited = false;
            resolved = Some(true);
        } else {
            resolved = Some(false);
        }
    }
    let rejected = ambiguous_map_tab || resolved == Some(false);
    if cancelled || rejected {
        *message = Some(precision.hint().into());
        ui.ctx().request_repaint();
    } else if resolved == Some(true) || *height != before {
        if matches!(
            message.as_deref(),
            Some(EXACT_HINT | TENTHS_HINT | EXACT_RETRY_HINT)
        ) {
            *message = None;
        }
        ui.ctx().request_repaint();
    }
    // Report this pass's parsed text for display only. A map press still
    // resolves the draft above before any command can use the session.
    let mut preview = Some(*height);
    if interactive
        && !cancelled
        && !opening_ends
        && !leaving_by_tab
        && !ambiguous_map_tab
        && ui.memory(|mem| mem.has_focus(id))
    {
        if draft.edited {
            preview = precision.parse(&draft.text);
        }
        draft.base = *height;
        draft.pass = pass;
        ui.data_mut(|data| data.insert_temp(draft_id, draft));
    }
    if let Some(keys) = forward_keys {
        forward_from_opening_click(ui, id, keys);
    }
    if cancelled || rejected || !interactive || map_press && widget.has_focus() && !leaving_by_tab {
        return None;
    }
    preview
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brush_precision_uses_tenths_without_rounding_fine_heights() {
        let zero = Elevation::from_level(0);
        let fine = Elevation::from_tenths(5).unwrap();
        assert_eq!(Precision::for_brush(zero, false), Precision::Tenths);
        assert_eq!(Precision::for_brush(zero, true), Precision::Exact);
        assert_eq!(Precision::for_brush(fine, false), Precision::Exact);
        assert_eq!(Precision::Tenths.decimals(), 1..=1);
        assert_eq!(Precision::Exact.decimals(), 1..=2);
        for (text, ticks) in [
            ("-1.2", Some(-120)),
            ("−0.1", Some(-10)),
            ("0.0", Some(0)),
            ("0.40", Some(40)),
            ("+1.2", Some(120)),
            ("-1.3", None),
            ("1.3", None),
            ("-0.05", None),
            ("0.05", None),
            ("0.45", None),
        ] {
            assert_eq!(
                Precision::Tenths.parse(text).map(Elevation::tenths),
                ticks,
                "{text}"
            );
        }
        assert_eq!(Precision::Exact.parse("0.05"), Some(fine));
        assert_eq!(step(fine, 1).unwrap().tenths(), 15);
        assert_eq!(step(fine, -1).unwrap().tenths(), -5);
        assert_eq!(parse("0.05"), Some(fine)); // The selection range uses the exact parser.
    }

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
    fn denied_elevation_accessibility_actions_never_change_or_advertise_a_height() {
        use accesskit::{Action, ActionData, ActionRequest, Role, TreeId};
        use egui_kittest::{
            kittest::{NodeT, Queryable},
            Harness,
        };
        let mut h = Harness::builder().build_ui_state(
            |ui, (id, level, msg, enabled)| {
                if !*enabled {
                    ui.disable();
                }
                *id = ui.next_auto_id();
                field(ui, level, msg, false, Precision::Exact, false);
            },
            (Id::NULL, Elevation::from_level(4), None, true),
        );
        h.run();
        let node = h.state().0.accesskit_id();
        h.state_mut().3 = false;
        h.run();
        for (action, data) in [
            (Action::Decrement, None),
            (Action::SetValue, Some(ActionData::NumericValue(-0.05))),
        ] {
            h.input_mut()
                .events
                .push(Event::AccessKitActionRequest(ActionRequest {
                    action,
                    target_node: node,
                    target_tree: TreeId::ROOT,
                    data,
                }));
            h.step();
            let spin = h.get_by_role(Role::SpinButton);
            assert!(spin.accesskit_node().is_disabled());
            assert_eq!(spin.accesskit_node().value().as_deref(), Some("0.4"));
            assert_eq!(h.state().1, Elevation::from_level(4), "{action:?}");
        }
        h.state_mut().3 = true;
        h.run();
        assert_eq!(h.state().1, Elevation::from_level(4));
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
                    field(ui, level, message, false, Precision::Exact, false);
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
                            field(ui, amount, message, false, Precision::Exact, false);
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
    fn opening_tab_suffix_reaches_its_native_neighbor_and_never_a_later_click() {
        use accesskit::Role;
        use egui_kittest::{kittest::Queryable, Harness};

        let key = |key, modifiers, pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        };
        let click = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        for scale in [1., 1.5] {
            for (budget, reverse, divert) in [2, 1].into_iter().flat_map(|budget| {
                [false, true].into_iter().flat_map(move |reverse| {
                    [false, true]
                        .into_iter()
                        .map(move |divert| (budget, reverse, divert))
                })
            }) {
                let left = Id::new("left_text");
                let right = Id::new("right_text");
                let map = MapId(1);
                let mut h = Harness::builder()
                    .with_pixels_per_point(scale)
                    .build_ui_state(
                        |ui, (before, level, msg, after)| {
                            if !claim_elevation_click_text(ui.ctx(), map) {
                                resume_elevation_tab(ui.ctx(), map);
                            }
                            ui.add(egui::TextEdit::singleline(before).id(left));
                            let id = ui.next_auto_id();
                            field(ui, level, msg, false, Precision::Exact, false);
                            remember_field(ui, id, map);
                            ui.memory_mut(|mem| mem.interested_in_focus(right, ui.layer_id()));
                            ui.add(egui::TextEdit::singleline(after).id(right));
                            restore_opening_click_focus_policy(ui.ctx());
                        },
                        (
                            "left".to_owned(),
                            Elevation::from_level(4),
                            None,
                            "right".to_owned(),
                        ),
                    );
                h.ctx.options_mut(|opts| {
                    opts.max_passes = budget.try_into().unwrap();
                    opts.input_options.surrender_focus_on = egui::SurrenderFocusOn::Presses;
                });
                h.run();
                let at = h.get_by_role(Role::SpinButton).rect().center();
                h.hover_at(at);
                h.run();
                let mods = if reverse {
                    Modifiers::SHIFT
                } else {
                    Modifiers::NONE
                };
                h.input_mut().events.extend([
                    click(at, true),
                    click(at, false),
                    Event::Text("1".into()),
                    key(Key::Num1, Modifiers::NONE, true),
                    key(Key::Tab, mods, true),
                    Event::Text("!".into()),
                ]);
                h.step();
                let case = format!("{scale}× budget={budget} reverse={reverse} divert={divert}");
                assert_eq!(h.state().1.tenths(), 100, "{case}");
                let delivered = !reverse || budget == 2;
                let exact_policy = |h: &Harness<'_, _>| {
                    assert_eq!(
                        h.ctx.options(|opts| opts.input_options.surrender_focus_on),
                        egui::SurrenderFocusOn::Presses,
                        "{case}"
                    );
                };
                exact_policy(&h);
                assert_eq!(
                    &h.state().0,
                    if delivered && reverse {
                        "left!"
                    } else {
                        "left"
                    },
                    "{case}"
                );
                assert_eq!(
                    &h.state().3,
                    if delivered && !reverse {
                        "right!"
                    } else {
                        "right"
                    },
                    "{case}"
                );
                let successor = if reverse { left } else { right };
                let other = if reverse { right } else { left };
                let target = h.ctx.read_response(other).unwrap().rect.center();
                h.input_mut().events.extend([
                    key(Key::Num1, Modifiers::NONE, false),
                    key(Key::Tab, mods, false),
                    Event::PointerMoved(target),
                ]);
                if divert {
                    h.input_mut()
                        .events
                        .extend([click(target, true), click(target, false)]);
                }
                h.run_steps(4);
                exact_policy(&h);
                assert_eq!(
                    h.ctx.memory(|mem| mem.focused()),
                    Some(if divert { other } else { successor }),
                    "{case}"
                );
                let has_suffix = delivered || !divert;
                assert_eq!(
                    &h.state().0,
                    if has_suffix && reverse {
                        "left!"
                    } else {
                        "left"
                    },
                    "{case}"
                );
                assert_eq!(
                    &h.state().3,
                    if has_suffix && !reverse {
                        "right!"
                    } else {
                        "right"
                    },
                    "{case}"
                );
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
