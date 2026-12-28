//! Shared editing machinery for numeric drafts. The caller owns its parsing,
//! range/precision policy and when a valid draft is applied to the model.
use bdrpg::project::MapId;
use bevy_egui::egui::{
    self, accesskit,
    text::{CCursor, CCursorRange},
    text_edit::TextEditState,
    Event, Id, Key, Modifiers, PointerButton, Response, TextBuffer, Ui,
};

pub(crate) enum Adjustment {
    Nudge(i32),
    Value(f64),
}

pub(crate) fn adjustment(event: &Event, id: Id) -> Option<Adjustment> {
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

fn uninterrupted_keyboard_batch(input: &egui::InputState) -> bool {
    input.focused
        && !input
            .events
            .iter()
            .any(|e| matches!(e, Event::Ime(_) | Event::WindowFocused(false)))
}

fn numeric_keyboard_batch(input: &egui::InputState) -> bool {
    input.focused
        && !input.events.contains(&Event::WindowFocused(false))
        && !input.key_pressed(Key::Escape)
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
    click_start(widget, false)
}

fn numeric_edit(event: &Event) -> bool {
    keyboard_edit(event) || matches!(event, Event::Ime(_))
}

fn click_start(widget: &Response, numeric: bool) -> Option<usize> {
    if !widget.enabled() || !widget.clicked_by(PointerButton::Primary) {
        return None;
    }
    widget.ctx.input(|input| {
        if !(if numeric {
            input.focused && !input.events.contains(&Event::WindowFocused(false))
        } else {
            uninterrupted_keyboard_batch(input)
        }) || input
            .events
            .iter()
            .any(|event| matches!(event, Event::AccessKitActionRequest(_)))
        {
            return None;
        }
        let release = single_primary_gesture(&input.events)?.release?;
        let (before, after) = input.events.split_at(release + 1);
        let edit: fn(&Event) -> bool = if numeric { numeric_edit } else { keyboard_edit };
        (!before.iter().any(edit) && after.iter().any(edit)).then_some(release + 1)
    })
}

/// A modal draft belongs to the prompt, not merely the current map. Its
/// remembered field cannot be overwritten by the floor field behind it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FieldOwner {
    Floor(MapId),
    Wall(MapId, u64),
}

impl FieldOwner {
    fn slot(self) -> Id {
        Id::new(match self {
            Self::Floor(_) => "floor_numeric_draft",
            Self::Wall(..) => "wall_numeric_draft",
        })
    }
}

#[derive(Clone)]
pub(crate) struct Opening {
    id: Id,
    owner: FieldOwner,
    pass: u64,
    keys: Vec<Event>,
}

#[derive(Clone)]
struct OpeningTab {
    from: Id,
    owner: FieldOwner,
    pass: u64,
    keys: Vec<Event>,
}

#[derive(Clone)]
struct OpeningKeys {
    field: Id,
    owner: FieldOwner,
    pass: u64,
    keys: Vec<Event>,
}

#[derive(Clone)]
struct CaretKeys(Opening);

// The already-focused field's verified same-field click must place its
// native caret before subsequent fresh IME/typing is interpreted.
pub(crate) fn take_caret_keys(ui: &Ui, widget: &Response, owner: FieldOwner) -> Option<Opening> {
    let key = widget.id.with("numeric_caret_keys");
    let pass = ui.ctx().cumulative_pass_nr();
    let pending = ui
        .data_mut(|data| {
            let pending = data.get_temp::<CaretKeys>(key);
            data.remove::<CaretKeys>(key);
            pending
        })?
        .0;
    (pending.owner == owner
        && pending.pass == pass
        && pending.id == widget.id
        && widget.clicked_by(PointerButton::Primary)
        && widget.has_focus())
    .then_some(pending)
}

pub(crate) fn deferred_preedit(ui: &Ui, id: Id, owner: FieldOwner) -> bool {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.data(|data| data.get_temp::<OpeningKeys>(owner.slot()))
        .is_some_and(|p| p.owner == owner && p.field == id && p.pass == pass)
}

#[derive(Clone)]
struct ClickSurrender(egui::SurrenderFocusOn);

pub(crate) fn remember_field(ui: &Ui, id: Id, owner: FieldOwner) {
    let shown = Opening {
        id,
        owner,
        pass: ui.ctx().cumulative_pass_nr(),
        keys: Vec::new(),
    };
    ui.data_mut(|data| data.insert_temp(owner.slot(), shown));
}

fn shown_field(ctx: &egui::Context, owner: FieldOwner) -> Option<Opening> {
    ctx.data(|data| data.get_temp::<Opening>(owner.slot()))
        .filter(|shown| {
            shown.owner == owner && shown.pass.checked_add(1) == Some(ctx.cumulative_pass_nr())
        })
}

// Reserve the verified opening click's keys before any other widget sees them.
// The spinner takes the keys only if its ID and pass match egui's click.
// Return true when the batch still belongs to editing, not after Escape.
pub(crate) fn claim_click_text(ctx: &egui::Context, owner: FieldOwner) -> bool {
    let Some(mut shown) = shown_field(ctx, owner) else {
        return false;
    };
    if !shown.keys.is_empty() {
        // The workspace router may already have reserved the modal click.
        return !shown.keys.iter().any(escape_press);
    }
    if ctx.memory(|mem| mem.has_focus(shown.id))
        || !ctx.interaction_snapshot(|hit| hit.clicked == Some(shown.id))
    {
        return false;
    }
    let Some(start) = ctx.read_response(shown.id).and_then(|widget| {
        ctx.memory(|mem| mem.allows_interaction(widget.layer_id))
            .then(|| click_start(&widget, true))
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
                .extract_if(start..end, |event| numeric_edit(event))
                .for_each(drop);
        } else {
            shown.keys = input
                .events
                .extract_if(start.., |event| numeric_edit(event))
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
    ctx.data_mut(|data| data.insert_temp(owner.slot(), shown));
    !cancelled
}

pub(crate) fn take_click_text_claim(ui: &Ui, id: Id, owner: FieldOwner) -> Option<Opening> {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.data_mut(|data| {
        let shown = data.get_temp::<Opening>(owner.slot())?;
        if shown.owner != owner
            || shown.id != id
            || shown.pass.checked_add(1) != Some(pass)
            || shown.keys.is_empty()
        {
            return None;
        }
        data.remove::<Opening>(owner.slot());
        Some(shown)
    })
    .inspect(|_| fresh_edit_session(ui, id))
}

fn safe_resume(ctx: &egui::Context) -> bool {
    ctx.input(|input| {
        numeric_keyboard_batch(input)
            && !input.events.iter().any(|event| {
                matches!(
                    event,
                    Event::PointerButton { .. }
                        | Event::PointerGone
                        | Event::Touch { .. }
                        | Event::AccessKitActionRequest(_)
                ) || tab_press(event)
            })
    })
}

// At begin_pass egui may install a queued predecessor from a wall
// prompt that no longer exists. Clear only an actual pending navigation
// from the immediately preceding pass, before drawing a different owner.
pub(crate) fn discard_replaced_wall_prompt(ctx: &egui::Context, owner: Option<FieldOwner>) {
    let slot = Id::new("wall_numeric_draft");
    let pass = ctx.cumulative_pass_nr();
    let stale_focus = ctx.data_mut(|data| {
        let tab = data.get_temp::<OpeningTab>(slot);
        let text = data.get_temp::<OpeningKeys>(slot);
        let stale =
            tab.is_some_and(|p| Some(p.owner) != owner && p.pass.checked_add(1) == Some(pass));
        if stale {
            data.remove::<OpeningTab>(slot);
        }
        if text.is_some_and(|p| Some(p.owner) != owner) {
            data.remove::<OpeningKeys>(slot);
        }
        stale
    });
    if stale_focus {
        ctx.memory_mut(|mem| {
            if let Some(id) = mem.focused() {
                mem.surrender_focus(id);
            }
        });
    }
}

// Shift-Tab installs the native predecessor on the following pass. An
// unfinished IME opening similarly waits for its own focused text editor.
pub(crate) fn resume(ctx: &egui::Context, owner: FieldOwner) {
    if matches!(owner, FieldOwner::Wall(..)) {
        discard_replaced_wall_prompt(ctx, Some(owner));
    }
    let pass = ctx.cumulative_pass_nr();
    let (tab, text) = ctx.data_mut(|data| {
        let tab = data.get_temp::<OpeningTab>(owner.slot());
        data.remove::<OpeningTab>(owner.slot());
        let text = data.get_temp::<OpeningKeys>(owner.slot());
        data.remove::<OpeningKeys>(owner.slot());
        (tab, text)
    });
    let text = text.filter(|p| p.owner == owner && p.pass.checked_add(1) == Some(pass));
    if tab
        .as_ref()
        .is_some_and(|p| p.owner != owner && p.pass.checked_add(1) == Some(pass))
    {
        // Egui installs the old prompt's queued predecessor at begin_pass.
        // Its widget IDs no longer exist. Do not leave Accessibility or the
        // new prompt with a focus target from the previous prompt.
        ctx.memory_mut(|mem| {
            if let Some(id) = mem.focused() {
                mem.surrender_focus(id);
            }
        });
    }
    if !safe_resume(ctx) {
        if let Some(p) = text {
            // A deferred opening preedit was never delivered. Its cancellation
            // must still block this pass's map press or Apply, just as an
            // already-visible native preedit would.
            discard_deferred_preedit(ctx, p.field, owner);
        }
        return;
    }
    let keys = if let Some(p) = tab.filter(|p| {
        p.owner == owner
            && p.pass.checked_add(1) == Some(pass)
            && ctx.memory(|mem| {
                mem.had_focus_last_frame(p.from) && mem.focused().is_some_and(|id| id != p.from)
            })
    }) {
        p.keys
    } else if let Some(p) = text {
        if !ctx.memory(|mem| mem.has_focus(p.field)) {
            discard_deferred_preedit(ctx, p.field, owner);
            return;
        }
        p.keys
    } else {
        return;
    };
    ctx.input_mut(|input| {
        let mut keys = keys;
        keys.append(&mut input.events);
        input.events = keys;
    });
}

pub(crate) fn forward_from_opening_click(ui: &Ui, id: Id, keys: Vec<Event>) {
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

pub(crate) fn restore_opening_click_focus_policy(ctx: &egui::Context) {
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
        if !numeric_keyboard_batch(input) {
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
                | Event::Cut
                | Event::Ime(_) => !submitted,
                _ => true,
            }
        });
        Some(suffix)
    })
}

/// The caller supplies the adjustment policy. Only an accepted adjustment
/// rewrites the text; a refused adjustment is distinct from no available step.
pub(crate) enum Adjusted {
    Text(String),
    Refused,
    Unchanged,
}

pub(crate) struct DraftEdit<'a> {
    pub(crate) text: &'a mut String,
    pub(crate) edited: &'a mut bool,
    pub(crate) undo_adjustment: bool,
}

pub(crate) type Adjust<'a> = dyn FnMut(Adjustment, &str, bool) -> Adjusted + 'a;

#[derive(Clone)]
struct Composition {
    owner: FieldOwner,
    pass: u64,
    original: String,
    cursor: Option<CCursorRange>,
    undoer: egui::util::undoer::Undoer<(CCursorRange, String)>,
}

fn composition(ui: &Ui, id: Id, owner: FieldOwner) -> Option<Composition> {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.data(|data| data.get_temp::<Composition>(id.with("numeric_preedit")))
        .filter(|pending| pending.owner == owner && pending.pass.saturating_add(1) >= pass)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Terminal {
    Awaiting,
    Closed,
}

#[derive(Clone)]
struct InterruptedComposition {
    owner: FieldOwner,
    pass: u64,
    terminal: Terminal,
}

// A real interrupted preedit owns at most its first terminal event. A new
// nonempty Preedit establishes a fresh session; a second distinct Commit
// after a clear belongs to ordinary editing again.
fn retain_after_interruption(terminal: &mut Terminal, event: &Event) -> bool {
    if *terminal == Terminal::Closed {
        return true;
    }
    match event {
        Event::Ime(egui::ImeEvent::Preedit { text, .. }) => {
            *terminal = Terminal::Closed;
            !text.is_empty()
        }
        Event::Ime(egui::ImeEvent::Commit(_)) => {
            *terminal = Terminal::Closed;
            false
        }
        Event::Ime(_) => false,
        _ => true,
    }
}

// Only an actual abandoned composition gets a terminal guard. In the
// absence of an explicit clear or fresh session, the first standalone
// Commit is indistinguishable from the old composition's terminal.
fn interrupt_composition(ctx: &egui::Context, id: Id, owner: FieldOwner, terminal: Terminal) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|data| {
        data.insert_temp(
            id.with("numeric_ime_interrupted"),
            InterruptedComposition {
                owner,
                pass,
                terminal,
            },
        );
    });
    ctx.memory_mut(|mem| mem.interrupt_ime());
}

fn discard_deferred_preedit(ctx: &egui::Context, field: Id, owner: FieldOwner) {
    // The owner has not received its deferred Preedit, and this pass
    // failed the replay guard. No IME belongs to that replay.
    ctx.input_mut(|input| input.events.retain(|event| !matches!(event, Event::Ime(_))));
    interrupt_composition(ctx, field, owner, Terminal::Closed);
}

pub(crate) fn interrupted_composition(ui: &Ui, id: Id, owner: FieldOwner) -> bool {
    ui.data(|data| data.get_temp::<InterruptedComposition>(id.with("numeric_ime_interrupted")))
        .is_some_and(|p| p.owner == owner && p.pass == ui.ctx().cumulative_pass_nr())
}

fn filter_interrupted_ime(ui: &Ui, id: Id, owner: FieldOwner) {
    let key = id.with("numeric_ime_interrupted");
    let Some(mut pending) = ui.data(|data| data.get_temp::<InterruptedComposition>(key)) else {
        return;
    };
    let pass = ui.ctx().cumulative_pass_nr();
    if pending.owner != owner || pending.terminal == Terminal::Closed && pending.pass != pass {
        ui.data_mut(|data| data.remove::<InterruptedComposition>(key));
        return;
    }
    ui.input_mut(|input| {
        input
            .events
            .retain(|event| retain_after_interruption(&mut pending.terminal, event));
    });
    ui.data_mut(|data| data.insert_temp(key, pending));
}

fn fresh_edit_session(ui: &Ui, id: Id) {
    let pass = ui.ctx().cumulative_pass_nr();
    let key = id.with("numeric_ime_interrupted");
    ui.data_mut(|data| {
        if data
            .get_temp::<InterruptedComposition>(key)
            .is_some_and(|p| p.pass != pass)
        {
            data.remove::<InterruptedComposition>(key);
        }
    });
}

#[derive(Clone)]
struct BlockedPreeditGesture {
    owner: FieldOwner,
    pass: u64,
}

// An external press that interrupted preedit cannot later become a release-
// activated Inspector edit. Keep the guard for that concrete primary
// gesture only (no new press, same owner, contiguous passes until release).
pub(crate) fn blocked_preedit_gesture(
    ui: &Ui,
    widget: &egui::Response,
    owner: FieldOwner,
    interrupted: bool,
) -> bool {
    let key = widget.id.with("blocked_preedit_gesture");
    let pass = ui.ctx().cumulative_pass_nr();
    let prior = ui.data_mut(|data| {
        let prior = data.get_temp::<BlockedPreeditGesture>(key);
        data.remove::<BlockedPreeditGesture>(key);
        prior
    });
    let (new_press, outside, release, held, focused) = ui.input(|input| {
        let mut press = false;
        let mut outside = false;
        let mut release = false;
        for event in &input.events {
            if let Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                ..
            } = event
            {
                if *pressed {
                    press = true;
                    outside = !widget.interact_rect.contains(*pos);
                    release = false;
                } else {
                    release = true;
                }
            }
        }
        (
            press,
            outside,
            release,
            input.pointer.primary_down(),
            input.focused,
        )
    });
    let continuing = !new_press
        && prior.is_some_and(|p| p.owner == owner && p.pass.checked_add(1) == Some(pass))
        && (held || release);
    let blocked = focused && (interrupted && new_press && outside || continuing);
    if blocked && held && !release {
        ui.data_mut(|data| data.insert_temp(key, BlockedPreeditGesture { owner, pass }));
    }
    blocked
}

fn pointer_boundary(event: &Event) -> bool {
    matches!(
        event,
        Event::PointerButton { .. } | Event::Touch { .. } | Event::PointerGone
    )
}

fn clear_composition(ui: &Ui, id: Id) {
    ui.data_mut(|data| data.remove::<Composition>(id.with("numeric_preedit")));
}

pub(crate) fn composing(ui: &Ui, id: Id, owner: FieldOwner) -> bool {
    composition(ui, id, owner).is_some()
}

// Preserve egui's native preedit rendering while it is live. If focus or the
// draft is abandoned, the uncommitted composition cannot become a number.
pub(crate) fn cancel_composition(ui: &Ui, id: Id, owner: FieldOwner, text: &mut String) -> bool {
    let Some(pending) = composition(ui, id, owner) else {
        return false;
    };
    *text = pending.original;
    clear_composition(ui, id);
    let mut state = TextEditState::default();
    state.cursor.set_char_range(pending.cursor);
    state.set_undoer(pending.undoer);
    state.store(ui.ctx(), id);
    ui.memory_mut(|mem| mem.interrupt_ime());
    true
}

pub(crate) fn start_text(ui: &Ui, id: Id, text: &str) {
    fresh_edit_session(ui, id);
    let pending = ui.data(|data| data.get_temp::<Composition>(id.with("numeric_preedit")));
    clear_composition(ui, id);
    let mut state = if pending.is_some() {
        TextEditState::default()
    } else {
        TextEditState::load(ui.ctx(), id).unwrap_or_default()
    };
    state.cursor.set_char_range(Some(CCursorRange::two(
        CCursor::new(0),
        CCursor::new(text.chars().count()),
    )));
    state.store(ui.ctx(), id);
}

fn composition_after(mut active: bool, events: &[Event]) -> bool {
    for event in events {
        match event {
            Event::Ime(egui::ImeEvent::Preedit { text, .. })
                if !matches!(text.as_str(), "\n" | "\r") =>
            {
                active = !text.is_empty();
            }
            Event::Ime(egui::ImeEvent::Commit(text)) if !matches!(text.as_str(), "\n" | "\r") => {
                active = false;
            }
            _ => {}
        }
    }
    active
}

/// True for a prefix whose IME editing has closed by the last interpreted
/// event. A still-live composition is left to the real TextEdit, not copied
/// into the numeric model or imitated by an incomplete text edit.
fn closed_composition(active: bool, events: &[Event]) -> bool {
    !composition_after(active, events)
}

// A new live preedit keeps its native visual rendering, but any preceding
// ordinary keys can be interpreted first. The cancellation snapshot then
// includes those already-completed edits, not just the previous frame.
fn live_preedit_start(active_before: bool, events: &[Event]) -> Option<usize> {
    // If the old native composition has not closed, there is no closed
    // prefix before it. A later Commit resets the start so a new Preedit
    // receives its own cancellation snapshot.
    let mut start = active_before.then_some(0);
    for (at, event) in events.iter().enumerate() {
        match event {
            Event::Ime(egui::ImeEvent::Preedit { text, .. })
                if !matches!(text.as_str(), "\n" | "\r") =>
            {
                if text.is_empty() {
                    start = None;
                } else if start.is_none() {
                    start = Some(at);
                }
            }
            Event::Ime(egui::ImeEvent::Commit(text)) if !matches!(text.as_str(), "\n" | "\r") => {
                start = None
            }
            _ => {}
        }
    }
    start
}

// A Commit after a Tab may complete a composition that belonged to the
// outgoing field. Only a closed prefix can forward IME to the successor.
pub(crate) fn discard_abandoned_ime_suffix(
    ui: &Ui,
    id: Id,
    owner: FieldOwner,
    suffix: &mut Option<Vec<Event>>,
) {
    if let Some(suffix) = suffix {
        let active = composing(ui, id, owner);
        let abandoned = ui.input(|input| {
            let end = input
                .events
                .iter()
                .position(submit)
                .unwrap_or(input.events.len());
            composition_after(active, &input.events[..end])
        });
        if abandoned {
            suffix.retain(|event| !matches!(event, Event::Ime(_)));
        }
    }
}

// Both numeric fields use the same real TextEdit, layout and cursor state.
// The floor aligns to its toolbar; the wall preserves its dialog alignment.
pub(crate) fn text_widget(
    ui: &mut Ui,
    id: Id,
    owner: FieldOwner,
    text: &mut String,
    numeric_value: impl FnOnce(&str) -> f64,
    align: bool,
    interactive: bool,
) -> Response {
    let prior = composition(ui, id, owner);
    let owned = interactive && ui.memory(|mem| mem.owns_ime_events(id));
    if owned {
        filter_interrupted_ime(ui, id, owner);
    }
    let active = owned
        && ui.input_mut(|input| {
            let mut active = prior.is_some();
            let mut submitted = false;
            input.events.retain(|event| {
                if submitted {
                    // TextEdit breaks on Enter. A later Commit cannot prove
                    // that an old focused field consumed its live preedit.
                    return !active || !matches!(event, Event::Ime(_));
                }
                submitted = submit(event);
                if !submitted {
                    active = composition_after(active, std::slice::from_ref(event));
                }
                !active || !matches!(adjustment(event, id), Some(Adjustment::Nudge(_)))
            });
            active
        });
    // Avoid cloning text and the undo history every ordinary edit frame.
    let snapshot = if active && prior.is_none() {
        let state = TextEditState::load(ui.ctx(), id).unwrap_or_default();
        Some(Composition {
            owner,
            pass: 0,
            original: text.clone(),
            cursor: state.cursor.char_range(),
            undoer: state.undoer(),
        })
    } else {
        None
    };
    let mut edit = egui::TextEdit::singleline(text)
        .margin(ui.spacing().button_padding)
        .min_size(ui.spacing().interact_size)
        .id(id)
        .desired_width(ui.spacing().interact_size.x - 2.0 * ui.spacing().button_padding.x)
        .font(ui.style().drag_value_text_style.clone())
        .interactive(interactive);
    if align {
        edit = edit
            .horizontal_align(ui.layout().horizontal_align())
            .vertical_align(ui.layout().vertical_align());
    }
    let widget = ui.add(edit);
    if owned {
        if let Some(mut pending) = prior.or(snapshot).filter(|_| active || !widget.has_focus()) {
            pending.pass = ui.ctx().cumulative_pass_nr();
            ui.data_mut(|data| data.insert_temp(id.with("numeric_preedit"), pending));
        } else {
            // Ordinarily the ordered editor handles a native composition's
            // closing Commit. If egui itself consumed the commit (e.g.
            // combined pointer input), discard its transient undo entries.
            if let Some(pending) = composition(ui, id, owner) {
                let mut state = TextEditState::load(ui.ctx(), id).unwrap_or_default();
                let mut undoer = pending.undoer;
                let before = pending.cursor.unwrap_or_else(|| {
                    CCursorRange::one(CCursor::new(pending.original.chars().count()))
                });
                undoer.add_undo(&(before, pending.original));
                if let Some(cursor) = state.cursor.char_range() {
                    undoer.feed_state(ui.input(|input| input.time), &(cursor, text.clone()));
                }
                state.set_undoer(undoer);
                state.store(ui.ctx(), id);
            }
            clear_composition(ui, id);
        }
    }
    let value = numeric_value(text);
    widget.widget_info(|| egui::WidgetInfo::drag_value(interactive, value));
    ui.ctx().accesskit_node_builder(id, |node| {
        node.add_action(accesskit::Action::SetValue);
        node.add_action(accesskit::Action::Increment);
        node.add_action(accesskit::Action::Decrement);
    });
    widget
}

struct PointerSuffix {
    boundary: usize,
    replay_from: Option<usize>,
    interrupted: bool,
    same_field: bool,
}

// Interpret only through the last adjustment, or through the outgoing
// field's prefix before Tab. A closed IME prefix participates in exactly
// the same order as text, paste and caret movement.
pub(crate) fn ordered_prefix(
    ui: &Ui,
    id: Id,
    owner: FieldOwner,
    draft: DraftEdit<'_>,
    leaving_by_tab: bool,
    adjust: &mut Adjust<'_>,
) -> Option<bool> {
    filter_interrupted_ime(ui, id, owner);
    let composing_before = composing(ui, id, owner);
    let known_field = shown_field(ui.ctx(), owner).is_some_and(|shown| shown.id == id);
    let same_click = known_field && ui.ctx().interaction_snapshot(|hit| hit.clicked == Some(id));
    let caret_drag = known_field && ui.ctx().interaction_snapshot(|hit| hit.dragged == Some(id));
    let field_hovered = known_field
        && ui
            .ctx()
            .interaction_snapshot(|hit| hit.hovered.contains(&id));
    let (count, abandoned_end, pointer) = ui.input(|input| {
        if !numeric_keyboard_batch(input) || !leaving_by_tab && input.key_pressed(Key::Tab) {
            return None;
        }
        let submitting = input.events.iter().position(submit);
        let end = submitting.unwrap_or(input.events.len());
        let events = &input.events[..end];
        if let Some(pointer) = events
            .iter()
            .position(|event| {
                pointer_boundary(event)
                    || caret_drag
                        && input.pointer.primary_down()
                        && matches!(event, Event::PointerMoved(_))
            })
            .or((caret_drag && input.pointer.primary_down()).then_some(0))
        {
            // TextEdit applies its pointer caret after keyboard events. A
            // live candidate must never survive that caret resetting the
            // native cursor purpose. Resolve the unambiguous closed prefix,
            // then hand a fresh suffix to its verified same-field click.
            let before = &events[..pointer];
            let live = live_preedit_start(composing_before, before);
            let suffix_ime = events[pointer..].iter().any(|e| matches!(e, Event::Ime(_)));
            if composing_before
                || live.is_some()
                || suffix_ime
                || before.iter().any(|e| matches!(e, Event::Ime(_)))
            {
                let replay_from = same_click
                    .then(|| single_primary_gesture(events)?.release.map(|at| at + 1))
                    .flatten()
                    .filter(|&at| !input.events[at..].iter().any(draft_boundary));
                return Some((
                    live.unwrap_or(pointer),
                    live.map(|_| pointer),
                    Some(PointerSuffix {
                        boundary: pointer,
                        replay_from,
                        interrupted: live.is_some(),
                        // A press can precede the eventual click/release.
                        // Only a genuine same-field caret gesture can keep
                        // the owner's single ambiguous-terminal guard.
                        same_field: same_click
                            || caret_drag
                            || field_hovered
                                && matches!(
                                    events.get(pointer),
                                    Some(Event::PointerButton {
                                        button: PointerButton::Primary,
                                        pressed: true,
                                        ..
                                    })
                                ),
                    }),
                ));
            }
        }
        let live_start = live_preedit_start(composing_before, events);
        if leaving_by_tab || submitting.is_some() && live_start.is_some() {
            // Interpret every completed edit before the live tail, then
            // abandon only the unfinished composition before forwarding Tab.
            Some((live_start.unwrap_or(end), live_start.map(|_| end), None))
        } else if let Some(start) = live_start.filter(|_| {
            !events
                .iter()
                .any(|event| matches!(event, Event::PointerButton { .. }))
        }) {
            // A previously live native Preedit can Commit here, before
            // another one starts. Interpret that closed prefix so TextEdit
            // takes a new snapshot of the now-committed draft.
            (start != 0).then_some((start, None, None))
        } else {
            let adjustment_end = events
                .iter()
                .rposition(|event| adjustment(event, id).is_some())
                .map(|last| last + 1);
            let native_end = composing_before
                .then(|| {
                    events
                        .iter()
                        .position(|event| !composition_after(true, std::slice::from_ref(event)))
                        .map(|last| last + 1)
                })
                .flatten()
                .filter(|end| {
                    // A native Commit that precedes a pointer gesture can
                    // resolve for that press. A later one may belong to a
                    // different control; don't interpret it here.
                    events[..*end]
                        .iter()
                        .all(|event| !matches!(event, Event::PointerButton { .. }))
                });
            adjustment_end.max(native_end).map(|end| (end, None, None))
        }
    })?;
    let DraftEdit {
        text,
        edited,
        undo_adjustment,
    } = draft;
    let (resolved, consumed) = if count == 0 {
        (None, Vec::new())
    } else {
        let edits = ui.input(|input| input.events[..count].to_vec());
        apply_edits(
            ui,
            id,
            owner,
            DraftEdit {
                text: &mut *text,
                edited: &mut *edited,
                undo_adjustment,
            },
            &edits,
            adjust,
        )?
    };
    if abandoned_end.is_some() {
        // For a composition already open before this pass, its saved text
        // is the last completed draft. New live input has not reached it.
        *edited |= cancel_composition(ui, id, owner, text);
    }
    let mut terminal = if pointer.as_ref().is_some_and(|p| p.interrupted) {
        Terminal::Awaiting
    } else {
        Terminal::Closed
    };
    let mut caret_keys = Vec::new();
    ui.input_mut(|input| {
        let mut at = 0;
        input.events.retain(|event| {
            let keep = if at < count {
                !consumed[at]
            } else if abandoned_end.is_some_and(|end| at < end) {
                !numeric_edit(event)
            } else if let Some(pointer) = pointer.as_ref().filter(|p| at >= p.boundary) {
                // Terminal closure is consumed in order, even if a fresh
                // Commit/preedit follows in the same batch. Only the real
                // same-field click can hand that fresh suffix to its caret.
                if !retain_after_interruption(&mut terminal, event) {
                    false
                } else if pointer.replay_from.is_some_and(|start| at >= start)
                    && numeric_edit(event)
                {
                    caret_keys.push(event.clone());
                    false
                } else {
                    !matches!(event, Event::Ime(_))
                }
            } else {
                // The live tail ended at Enter or Tab. A later IME Commit
                // still belonging to it must not reach another owner.
                abandoned_end.is_none() || !matches!(event, Event::Ime(_))
            };
            at += 1;
            keep
        });
    });
    if let Some(pointer) = pointer.filter(|p| p.interrupted) {
        interrupt_composition(
            ui.ctx(),
            id,
            owner,
            if pointer.same_field {
                terminal
            } else {
                Terminal::Closed
            },
        );
    }
    if !caret_keys.is_empty() {
        let pass = ui.ctx().cumulative_pass_nr();
        ui.data_mut(|data| {
            data.insert_temp(
                id.with("numeric_caret_keys"),
                CaretKeys(Opening {
                    id,
                    owner,
                    pass,
                    keys: caret_keys,
                }),
            )
        });
    }
    resolved
}

// Only closed compositions are interpreted here. A commit replaces its
// preedit selection (or the ordinary selection with no preedit). Empty
// commit/preedit without an active composition is ignored, as in egui.
fn edit_ime(
    text: &mut String,
    cursor: &mut CCursorRange,
    active: &mut bool,
    event: &egui::ImeEvent,
) {
    use egui::ImeEvent;
    match event {
        ImeEvent::Preedit { text: value, .. } | ImeEvent::Commit(value) => {
            if matches!(value.as_str(), "\n" | "\r") || value.is_empty() && !*active {
                return;
            }
            let mut at = text.delete_selected(cursor);
            let start = at;
            text.insert_text_at(&mut at, value, usize::MAX);
            *active = matches!(event, ImeEvent::Preedit { .. }) && !value.is_empty();
            *cursor = if *active {
                CCursorRange::two(start, at)
            } else {
                CCursorRange::one(at)
            };
        }
        ImeEvent::DeleteSurrounding {
            before_chars,
            after_chars,
        } => {
            *cursor = text.delete_surrounding_chars(*cursor, *before_chars, *after_chars);
        }
        #[allow(deprecated)]
        ImeEvent::Enabled | ImeEvent::Disabled => {}
    }
}

fn apply_edits(
    ui: &Ui,
    id: Id,
    owner: FieldOwner,
    draft: DraftEdit<'_>,
    edits: &[Event],
    adjust: &mut Adjust<'_>,
) -> Option<(Option<bool>, Vec<bool>)> {
    let DraftEdit {
        text,
        edited,
        undo_adjustment,
    } = draft;
    let native = composition(ui, id, owner);
    let mut active = native.is_some();
    if !closed_composition(active, edits) {
        return None;
    }
    let was_native = active;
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
    let mut consumed = vec![true; edits.len()];
    let mut resolved = None;
    let now = ui.input(|i| i.time);
    let mut undoer = if let Some(pending) = native {
        let mut undoer = pending.undoer;
        let cursor = pending
            .cursor
            .unwrap_or_else(|| CCursorRange::one(CCursor::new(pending.original.chars().count())));
        undoer.add_undo(&(cursor, pending.original));
        undoer
    } else {
        let mut undoer = state.undoer();
        undoer.feed_state(now, &(cursor, text.clone()));
        undoer
    };

    for (taken, event) in consumed.iter_mut().zip(edits) {
        let before = text.clone();
        if let Some(request) = adjustment(event, id) {
            // A live preedit is not a numeric value. A key handled by the
            // input method cannot nudge a height before its Commit event.
            if active {
                continue;
            }
            match adjust(request, text, *edited) {
                Adjusted::Text(adjusted) => {
                    if undo_adjustment {
                        undoer.add_undo(&(cursor, text.clone()));
                    }
                    write_adjusted_text(text, &mut cursor, adjusted);
                    *edited = false;
                    resolved = Some(true);
                }
                Adjusted::Refused => resolved = Some(false),
                Adjusted::Unchanged => {}
            }
        } else if let Event::Ime(ime) = event {
            edit_ime(text, &mut cursor, &mut active, ime);
            *edited |= *text != before;
        } else {
            *taken = edit_before_adjustment(ui, id, &galley, text, &mut cursor, &mut undoer, event);
            *edited |= *text != before;
        }
        if *text != before {
            galley = layout(text);
            state.cursor.set_char_range(Some(cursor));
            cursor = state.cursor.range(&galley).unwrap_or(cursor);
        }
    }

    if was_native {
        // The closed prefix consumed the native composition's final Commit.
        // TextEdit's private cursor purpose must not remain in IME mode.
        clear_composition(ui, id);
        state = TextEditState::default();
    }
    undoer.feed_state(now, &(cursor, text.clone()));
    state.set_undoer(undoer);
    state.cursor.set_char_range(Some(cursor));
    state.store(ui.ctx(), id);
    Some((resolved, consumed))
}

pub(crate) struct Opened {
    pub(crate) ends: bool,
    pub(crate) cancelled: bool,
    pub(crate) resolved: Option<bool>,
    pub(crate) forward: Option<Vec<Event>>,
}

impl Opening {
    fn tab(&self) -> Option<(usize, bool)> {
        let (at, tab) = self
            .keys
            .iter()
            .take_while(|e| !escape_press(e))
            .enumerate()
            .find(|(_, e)| tab_press(e))?;
        let reverse = matches!(tab, Event::Key { modifiers, .. } if modifiers.shift_only());
        Some((at, reverse))
    }

    /// For a reverse Tab, egui still knows the preceding native widget here.
    pub(crate) fn prepare(&self, ui: &Ui, id: Id) {
        if self.tab().is_some_and(|(_, reverse)| reverse) {
            ui.memory_mut(|mem| {
                mem.request_focus(id);
                mem.move_focus(egui::FocusDirection::Previous);
                mem.interested_in_focus(id, ui.layer_id());
                mem.surrender_focus(id);
            });
        }
    }

    pub(crate) fn apply(
        self,
        ui: &Ui,
        widget: &Response,
        draft: DraftEdit<'_>,
        adjust: &mut Adjust<'_>,
    ) -> Opened {
        let id = widget.id;
        let pass = ui.ctx().cumulative_pass_nr();
        let end = self.keys.iter().position(draft_boundary);
        let ends = end.is_some();
        let cancelled = end.is_some_and(|at| escape_press(&self.keys[at]));
        let prefix = &self.keys[..end.unwrap_or(self.keys.len())];
        let live_start = live_preedit_start(false, prefix);
        let closed = &prefix[..live_start.unwrap_or(prefix.len())];
        let resolved = if cancelled {
            None
        } else {
            let resolved = apply_edits(ui, id, self.owner, draft, closed, adjust)
                .and_then(|(resolved, _)| resolved);
            // Keep edits before a live preedit regardless of whether this
            // click also leaves the field. Forward only the live tail to
            // the new TextEdit if the same owner continues on the next pass.
            if let Some(start) = live_start.filter(|_| !ends) {
                ui.data_mut(|data| {
                    data.insert_temp(
                        self.owner.slot(),
                        OpeningKeys {
                            field: id,
                            owner: self.owner,
                            pass,
                            keys: prefix[start..].to_vec(),
                        },
                    )
                });
            }
            resolved
        };
        let abandoned = live_start.is_some();
        let mut forward = None;
        if let Some((at, reverse)) = self.tab() {
            let keys = self
                .keys
                .into_iter()
                .skip(at + 1)
                .filter(|event| !abandoned || !matches!(event, Event::Ime(_)))
                .collect::<Vec<_>>();
            if reverse {
                let has_keys = !keys.is_empty();
                ui.data_mut(|data| {
                    data.insert_temp(
                        self.owner.slot(),
                        OpeningTab {
                            from: id,
                            owner: self.owner,
                            pass,
                            keys,
                        },
                    )
                });
                if has_keys {
                    ui.ctx()
                        .request_discard("Deliver numeric typing after native Shift-Tab");
                }
            } else {
                forward = Some(keys);
            }
        } else if ends {
            widget.surrender_focus();
        }
        ui.ctx().request_repaint();
        Opened {
            ends,
            cancelled,
            resolved,
            forward,
        }
    }
}
