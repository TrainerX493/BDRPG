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
struct ShownField {
    id: Id,
    owner: FieldOwner,
    pass: u64,
    rect: egui::Rect,
    layer: egui::LayerId,
    enabled: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Gesture {
    None,
    Press,
    Click,
    Release,
    Drag,
    External,
}

impl Gesture {
    fn same_field(self) -> bool {
        matches!(self, Self::Press | Self::Click | Self::Release | Self::Drag)
    }
    fn caret(self) -> bool {
        matches!(self, Self::Press | Self::Click | Self::Drag)
    }
}

#[derive(Clone)]
struct FieldPress {
    id: Id,
    owner: FieldOwner,
    pass: u64,
    editing: bool,
}

#[derive(Clone)]
struct PointerPlan {
    id: Id,
    owner: FieldOwner,
    pass: u64,
    gesture: Gesture,
    claimed: bool,
}

#[derive(Clone)]
pub(crate) struct Opening {
    id: Id,
    owner: FieldOwner,
    pass: u64,
    keys: Vec<Event>,
    fresh: bool,
    gesture: Gesture,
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

pub(crate) fn deferred_preedit(ui: &Ui, id: Id, owner: FieldOwner) -> bool {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.data(|data| data.get_temp::<OpeningKeys>(owner.slot()))
        .is_some_and(|p| p.owner == owner && p.field == id && p.pass == pass)
}

#[derive(Clone)]
struct ClickSurrender(egui::SurrenderFocusOn);

pub(crate) fn remember_field(ui: &Ui, widget: &Response, owner: FieldOwner) {
    let pass = ui.ctx().cumulative_pass_nr();
    let held = ui.input(|input| input.pointer.primary_down())
        && (widget.is_pointer_button_down_on() || widget.dragged_by(PointerButton::Primary));
    let editing = widget.has_focus();
    let shown = ShownField {
        id: widget.id,
        owner,
        pass,
        rect: widget.interact_rect,
        layer: widget.layer_id,
        enabled: widget.enabled(),
    };
    ui.data_mut(|data| {
        data.insert_temp(owner.slot(), shown);
        if held {
            data.insert_temp(
                owner.slot(),
                FieldPress {
                    id: widget.id,
                    owner,
                    pass,
                    editing,
                },
            );
        } else {
            data.remove::<FieldPress>(owner.slot());
        }
    });
}

fn shown_field(ctx: &egui::Context, owner: FieldOwner) -> Option<ShownField> {
    ctx.data(|data| data.get_temp::<ShownField>(owner.slot()))
        .filter(|shown| {
            shown.owner == owner && shown.pass.checked_add(1) == Some(ctx.cumulative_pass_nr())
        })
}

fn plan(ctx: &egui::Context, id: Id, owner: FieldOwner) -> Gesture {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|data| data.get_temp::<PointerPlan>(owner.slot()))
        .filter(|p| p.id == id && p.owner == owner && p.pass == pass)
        .map_or(Gesture::None, |p| p.gesture)
}

fn point_in_field(ctx: &egui::Context, shown: &ShownField, pos: egui::Pos2) -> bool {
    shown.enabled
        && ctx.memory(|mem| mem.allows_interaction(shown.layer))
        && ctx.layer_id_at(pos) == Some(shown.layer)
        && shown.rect.contains(
            ctx.layer_transform_from_global(shown.layer)
                .map_or(pos, |t| t * pos),
        )
}

// Classify the original raw gesture once, before prepending a deferred
// composition or extracting its owned suffix. A release of a tracked
// ordinary press does not move the caret a second time.
fn classify_pointer(ctx: &egui::Context, shown: &ShownField) -> (Gesture, Option<usize>) {
    let pass = ctx.cumulative_pass_nr();
    let held = ctx
        .data(|data| data.get_temp::<FieldPress>(shown.owner.slot()))
        .filter(|p| {
            p.owner == shown.owner && p.id == shown.id && p.pass.checked_add(1) == Some(pass)
        });
    let (primary, press_pos, double, dragging) = ctx.input(|input| {
        let primary = single_primary_gesture(&input.events);
        let pos = primary
            .as_ref()
            .and_then(|p| p.press)
            .and_then(|at| match input.events[at] {
                Event::PointerButton { pos, .. } => Some(pos),
                _ => None,
            });
        (
            primary,
            pos,
            input.pointer.button_double_clicked(PointerButton::Primary)
                || input.pointer.button_triple_clicked(PointerButton::Primary),
            input.pointer.primary_down(),
        )
    });
    let (clicked, dragged, stopped) = ctx.interaction_snapshot(|hit| {
        (
            hit.clicked == Some(shown.id),
            hit.dragged == Some(shown.id),
            hit.drag_stopped == Some(shown.id),
        )
    });
    let Some(primary) = primary else {
        return (Gesture::External, None);
    };
    if let Some(at) = primary.press {
        if !press_pos.is_some_and(|pos| point_in_field(ctx, shown, pos)) {
            return (Gesture::External, None);
        }
        if let Some(release) = primary.release {
            if clicked {
                return (
                    Gesture::Click,
                    Some(if double { release + 1 } else { at + 1 }),
                );
            }
            return (Gesture::Drag, None);
        }
        return (Gesture::Press, Some(at + 1));
    }
    if let Some(at) = primary.release {
        if held.as_ref().is_some_and(|p| p.editing) && !double && !stopped {
            return (Gesture::Release, None);
        }
        if clicked {
            return (Gesture::Click, Some(at + 1));
        }
        return (
            if held.is_some() || stopped {
                Gesture::Drag
            } else {
                Gesture::External
            },
            None,
        );
    }
    if dragged && dragging {
        return (Gesture::Drag, None);
    }
    (Gesture::None, None)
}

// Only the two certified prior owners are eligible for the mixed IME fallback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MixedOrigin {
    Unowned,
    Find,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct OriginState {
    owner: FieldOwner,
    revision: u64,
    prompt: u64,
    focus: Option<Id>,
    origin: MixedOrigin,
}

pub(crate) struct MixedOriginStamp {
    state: OriginState,
    pass: u64,
    settled: bool,
}

pub(crate) struct MixedOpeningProof {
    owner: FieldOwner,
    events: Vec<Event>,
    press: usize,
    release: usize,
}

// A closed prior owner must still be the same *actual* focus/document. An
// ordinary focused button has no editable owner; a numeric or other text
// widget is not admitted. This observes the UI, not an OS composition promise.
fn mixed_origin_state(
    ctx: &egui::Context,
    editor: &crate::Editor,
    find_pass: u64,
) -> Option<OriginState> {
    use crate::dialogs::Dialog;
    if !editor.was_focused
        || !ctx.input(|input| input.focused && !input.events.contains(&Event::WindowFocused(false)))
        || editor.renaming.is_some()
        || editor.session.stroke().is_some()
        || editor.canvas.palette_owns_input()
        || editor.canvas.right_active()
        || editor.canvas.selecting.marquee_active()
        || editor.canvas.selecting.paste_pressed()
        || editor.canvas.selecting.pasting()
        || editor.canvas.move_active()
        || egui::Popup::is_any_open(ctx)
        || editor.opening_keys.is_some()
        || editor.pressed_keys.is_some()
    {
        return None;
    }
    let map = editor.session.map_id();
    let owner = match &editor.dialog {
        None => FieldOwner::Floor(map),
        Some(Dialog::WallHeight(_)) => FieldOwner::Wall(map, editor.prompt),
        _ => return None,
    };
    let focus = ctx.memory(|memory| memory.focused());
    let origin = if focus == Some(crate::workspace::find_id()) {
        if owner != FieldOwner::Floor(map) || !editor.find_ime_closed(ctx, find_pass) {
            return None;
        }
        MixedOrigin::Find
    } else {
        if ctx.text_edit_focused() || focus.is_some_and(|id| editor.number_fields.contains(&id)) {
            return None;
        }
        MixedOrigin::Unowned
    };
    Some(OriginState {
        owner,
        revision: editor.session.revision(),
        prompt: editor.prompt,
        focus,
        origin,
    })
}

/// At the end of a real rendered UI pass, remember a conservative origin
/// certificate. A focus/document transition requires fresh settled passes.
pub(crate) fn remember_mixed_origin(ctx: &egui::Context, editor: &mut crate::Editor) {
    let pass = ctx.cumulative_pass_nr();
    let previous = editor.mixed_numeric_origin.take();
    editor.mixed_numeric_origin = mixed_origin_state(ctx, editor, pass).map(|state| {
        let settled = previous
            .as_ref()
            .is_some_and(|prior| prior.pass.checked_add(1) == Some(pass) && prior.state == state);
        MixedOriginStamp {
            state,
            pass,
            settled,
        }
    });
}

// This is intentionally not a general keyboard segmentation algorithm. The
// only new batch shape is closed standalone commits, one primary click, and
// distinct closed standalone commits after its release. Everything else keeps
// the existing conservative path.
fn mixed_commit_edges(events: &[Event]) -> Option<(usize, usize)> {
    let gesture = single_primary_gesture(events)?;
    let (press, release) = (gesture.press?, gesture.release?);
    if press >= release {
        return None;
    }
    let mut prefix = false;
    let mut suffix = false;
    for (at, event) in events.iter().enumerate() {
        match event {
            Event::PointerMoved(pos) if pos.x.is_finite() && pos.y.is_finite() => {}
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers,
            } if pos.x.is_finite()
                && pos.y.is_finite()
                && modifiers.is_none()
                && ((at == press && *pressed) || (at == release && !*pressed)) => {}
            // winit clears the composition with an empty Preedit right before every
            // Commit, so a real standalone commit is that pair. Any other Preedit
            // is a composition.
            Event::Ime(egui::ImeEvent::Preedit { text, .. })
                if text.is_empty()
                    && matches!(
                        events.get(at + 1),
                        Some(Event::Ime(egui::ImeEvent::Commit(_)))
                    ) => {}
            Event::Ime(egui::ImeEvent::Commit(text))
                if !text.is_empty() && !text.contains(['\r', '\n']) =>
            {
                if at < press {
                    prefix = true;
                } else if at > release {
                    suffix = true;
                } else {
                    return None;
                }
            }
            _ => return None,
        }
    }
    (prefix && suffix).then_some((press, release))
}

// Reject outstanding numeric state before resume/advance_external_gesture
// can remove it. Only immediately relevant drawn fields/pending keys count;
// stale hidden-field entries are not a permanent input veto.
fn mixed_numeric_idle(ctx: &egui::Context) -> bool {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|data| {
        [
            Id::new("floor_numeric_draft"),
            Id::new("wall_numeric_draft"),
        ]
        .into_iter()
        .all(|slot| {
            let recent = |at: u64| at.checked_add(1).is_some_and(|next| next >= pass);
            if data
                .get_temp::<OpeningKeys>(slot)
                .is_some_and(|p| recent(p.pass))
                || data
                    .get_temp::<OpeningTab>(slot)
                    .is_some_and(|p| recent(p.pass))
                || data
                    .get_temp::<FieldPress>(slot)
                    .is_some_and(|p| recent(p.pass))
            {
                return false;
            }
            let Some(shown) = data.get_temp::<ShownField>(slot).filter(|s| recent(s.pass)) else {
                return true;
            };
            !data
                .get_temp::<Composition>(shown.id.with("numeric_preedit"))
                .is_some_and(|p| p.owner == shown.owner && recent(p.pass))
                && !data
                    .get_temp::<InterruptedComposition>(shown.id.with("numeric_ime_interrupted"))
                    .is_some_and(|p| {
                        p.owner == shown.owner
                            && (p.terminal == Terminal::Awaiting || recent(p.pass))
                    })
                && !data
                    .get_temp::<BlockedPreeditGesture>(shown.id.with("blocked_preedit_gesture"))
                    .is_some_and(|p| p.owner == shown.owner && (p.held || recent(p.pass)))
        })
    })
}

/// Capture the original ordered event vector before any other router can
/// prepend, remove, or attribute editing input to a field.
pub(crate) fn mixed_opening_proof(
    ctx: &egui::Context,
    editor: &crate::Editor,
) -> Option<MixedOpeningProof> {
    let (press, release) = ctx.input(|input| mixed_commit_edges(&input.events))?;
    let prior = editor.mixed_numeric_origin.as_ref()?;
    let pass = ctx.cumulative_pass_nr();
    if !prior.settled
        || prior.pass.checked_add(1) != Some(pass)
        || mixed_origin_state(ctx, editor, prior.pass) != Some(prior.state)
        || prior
            .state
            .focus
            .is_some_and(|id| !ctx.memory(|memory| memory.had_focus_last_frame(id)))
        || !mixed_numeric_idle(ctx)
    {
        return None;
    }
    Some(MixedOpeningProof {
        owner: prior.state.owner,
        events: ctx.input(|input| input.events.clone()),
        press,
        release,
    })
}

fn verified_mixed_click(
    ctx: &egui::Context,
    shown: &ShownField,
    proof: &MixedOpeningProof,
) -> bool {
    if shown.owner != proof.owner
        || ctx.memory(|memory| memory.has_focus(shown.id) || memory.had_focus_last_frame(shown.id))
    {
        return false;
    }
    let points = ctx.input(|input| {
        if input.events != proof.events
            || input.pointer.primary_down()
            || input.pointer.button_double_clicked(PointerButton::Primary)
            || input.pointer.button_triple_clicked(PointerButton::Primary)
        {
            return None;
        }
        let point = |at| match input.events.get(at) {
            Some(Event::PointerButton { pos, .. }) => Some(*pos),
            _ => None,
        };
        Some((point(proof.press)?, point(proof.release)?))
    });
    points.is_some_and(|(press, release)| {
        point_in_field(ctx, shown, press) && point_in_field(ctx, shown, release)
    })
}

// Owner-specific early routing. A reserved suffix belongs to the verified
// native caret, not to the widget egui may already be about to focus on Tab.
// Both the workspace router and a standalone dialog harness may call this;
// the second call in the same pass must not reclassify modified events.
pub(crate) fn claim_click_text(ctx: &egui::Context, owner: FieldOwner) -> bool {
    claim_click_text_with_mixed(ctx, owner, None)
}

pub(crate) fn claim_click_text_with_mixed(
    ctx: &egui::Context,
    owner: FieldOwner,
    mixed: Option<&MixedOpeningProof>,
) -> bool {
    let pass = ctx.cumulative_pass_nr();
    if let Some(p) = ctx
        .data(|data| data.get_temp::<PointerPlan>(owner.slot()))
        .filter(|p| p.owner == owner && p.pass == pass)
    {
        return p.claimed;
    }
    let Some(shown) = shown_field(ctx, owner) else {
        // A replaced map/prompt cannot have a deferred owner. Egui may
        // already have installed its immediately queued predecessor.
        let stale_navigation = ctx.data_mut(|data| {
            let tab = data.get_temp::<OpeningTab>(owner.slot());
            data.remove::<OpeningTab>(owner.slot());
            data.remove::<OpeningKeys>(owner.slot());
            tab.is_some_and(|p| p.pass.checked_add(1) == Some(pass))
        });
        if stale_navigation {
            ctx.memory_mut(|mem| {
                if let Some(id) = mem.focused() {
                    mem.surrender_focus(id);
                }
            });
        }
        return false;
    };
    // Reading a response can surrender focus. Capture the editing owner first.
    let focused = ctx.memory(|mem| mem.has_focus(shown.id));
    // Egui queues arrow navigation before the newly opened TextEdit installs its focus filter.
    if focused
        && ctx.input(|input| {
            let arrows = [
                Key::ArrowUp,
                Key::ArrowDown,
                Key::ArrowLeft,
                Key::ArrowRight,
            ];
            !input.key_pressed(Key::Tab) && arrows.into_iter().any(|key| input.key_pressed(key))
        })
    {
        ctx.memory_mut(|mem| mem.move_focus(egui::FocusDirection::None));
    }
    let (gesture, start) = classify_pointer(ctx, &shown);
    let mixed = mixed.filter(|proof| {
        !focused && gesture == Gesture::Click && verified_mixed_click(ctx, &shown, proof)
    });
    let mut routed = PointerPlan {
        id: shown.id,
        owner,
        pass,
        gesture,
        claimed: false,
    };
    // Consume deferred owner state before claiming new input. Ordinary
    // release is not a new caret edge and may carry the deferred Commit.
    let replay = resume(ctx, owner, gesture);
    advance_external_gesture(ctx, shown.id, owner);
    if let Some(start) = start.filter(|_| replay.as_ref().is_none_or(|p| p.before_caret)) {
        let eligible = if focused {
            gesture.caret()
                && ctx.input(|input| {
                    input.focused && !input.events.contains(&Event::WindowFocused(false))
                })
        } else {
            gesture == Gesture::Click
                && ctx.read_response(shown.id).is_some_and(|widget| {
                    click_start(&widget, true).is_some()
                        || replay.is_none()
                            && mixed.is_some_and(|proof| {
                                widget.enabled()
                                    && widget.clicked_by(PointerButton::Primary)
                                    && ctx.input(|input| input.events == proof.events)
                            })
                })
        };
        if eligible {
            // For a true opening click, preserve the old click-only rule;
            // its text starts after release. Focused ordinary presses have
            // already selected their caret at press, not release.
            let start = if focused {
                start
            } else {
                ctx.input(|input| {
                    single_primary_gesture(&input.events)
                        .and_then(|primary| primary.release)
                        .map(|at| at + 1)
                })
                .unwrap_or(start)
            };
            let cancelled = ctx.input_mut(|input| {
                if start > input.events.len() {
                    return None;
                }
                let tail = &input.events[start..];
                if !tail.iter().any(numeric_edit) {
                    return None;
                }
                // Do not reroute ordinary caret gestures that contain no
                // IME and no navigation. Existing native selection handles
                // those. An actual opening still captures all text keys.
                if focused && !tail.iter().any(|e| matches!(e, Event::Ime(_))) {
                    return None;
                }
                let escape = tail
                    .iter()
                    .position(draft_boundary)
                    .map(|at| start + at)
                    .filter(|&at| escape_press(&input.events[at]));
                let keys = if let Some(end) = escape {
                    let keys = vec![input.events[end].clone()];
                    input
                        .events
                        .extract_if(start..end, |event| numeric_edit(event))
                        .for_each(drop);
                    keys
                } else {
                    input
                        .events
                        .extract_if(start.., |event| numeric_edit(event))
                        .collect()
                };
                Some((escape.is_some(), keys))
            });
            if let Some((cancelled, mut keys)) = cancelled {
                if !cancelled {
                    crate::shortcuts::normalize_text_keys(&mut keys);
                    ctx.memory_mut(|mem| mem.move_focus(egui::FocusDirection::None));
                }
                ctx.data_mut(|data| {
                    data.insert_temp(
                        owner.slot(),
                        Opening {
                            id: shown.id,
                            owner,
                            pass,
                            keys,
                            fresh: !focused,
                            gesture,
                        },
                    )
                });
                routed.claimed = !cancelled;
            }
        }
    }
    // The original raw suffix was partitioned before prepending deferred
    // keys, so its press/release indices cannot be shifted by replay.
    if let Some(replay) = replay {
        ctx.input_mut(|input| {
            let mut keys = replay.keys;
            keys.append(&mut input.events);
            input.events = keys;
        });
    }
    let claimed = routed.claimed;
    ctx.data_mut(|data| data.insert_temp(owner.slot(), routed));
    claimed
}

pub(crate) fn take_click_text_claim(ui: &Ui, id: Id, owner: FieldOwner) -> Option<Opening> {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.data_mut(|data| {
        let batch = data.get_temp::<Opening>(owner.slot())?;
        if batch.owner != owner || batch.id != id || batch.pass != pass || batch.keys.is_empty() {
            return None;
        }
        data.remove::<Opening>(owner.slot());
        Some(batch)
    })
    .inspect(|batch| {
        if batch.fresh {
            fresh_edit_session(ui, id);
        }
    })
}

fn safe_resume(ctx: &egui::Context, gesture: Gesture, allow_tab: bool) -> bool {
    ctx.input(|input| {
        numeric_keyboard_batch(input)
            && !input.events.iter().any(|event| {
                matches!(
                    event,
                    Event::PointerButton { .. } if gesture != Gesture::Release
                ) || matches!(
                    event,
                    Event::PointerGone | Event::Touch { .. } | Event::AccessKitActionRequest(_)
                ) || !allow_tab && tab_press(event)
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

struct Replay {
    keys: Vec<Event>,
    before_caret: bool,
}

// Decide deferred ownership from the original events before reserving a
// new caret suffix. The caller prepends the approved keys only after that
// partition (or never, on cancellation).
fn resume(ctx: &egui::Context, owner: FieldOwner, gesture: Gesture) -> Option<Replay> {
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
        ctx.memory_mut(|mem| {
            if let Some(id) = mem.focused() {
                mem.surrender_focus(id);
            }
        });
    }
    if !safe_resume(ctx, gesture, text.is_some()) || gesture.caret() {
        if let Some(p) = text {
            // A terminal before a subsequent pointer edge still completes
            // the deferred composition's own prefix, even if another
            // unfinished preedit begins afterwards. The ordered editor
            // will preserve that closed prefix and abandon only its live
            // tail before admitting the new caret.
            let completed_prefix_before_caret = gesture != Gesture::None
                && gesture != Gesture::Release
                && ctx.memory(|mem| mem.has_focus(p.field))
                && ctx.input(|input| {
                    let at = input.events.iter().position(|event| {
                        pointer_boundary(event)
                            || gesture == Gesture::Drag && matches!(event, Event::PointerMoved(_))
                    });
                    at.is_some_and(|at| {
                        let mut prior = p.keys.clone();
                        prior.extend_from_slice(&input.events[..at]);
                        !prior.iter().any(draft_boundary)
                            && live_preedit_start(false, &prior).is_none_or(|start| start > 0)
                    })
                });
            if completed_prefix_before_caret {
                return Some(Replay {
                    keys: p.keys,
                    before_caret: true,
                });
            }
            discard_deferred_preedit(ctx, p.field, owner, gesture);
        }
        return None;
    }
    let keys = if let Some(p) = tab.filter(|p| {
        p.owner == owner
            && p.pass.checked_add(1) == Some(pass)
            && ctx.memory(|mem| {
                mem.had_focus_last_frame(p.from) && mem.focused().is_some_and(|id| id != p.from)
            })
    }) {
        p.keys
    } else {
        let p = text?;
        if !ctx.memory(|mem| mem.has_focus(p.field)) {
            discard_deferred_preedit(ctx, p.field, owner, gesture);
            return None;
        }
        p.keys
    };
    Some(Replay {
        keys,
        before_caret: false,
    })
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
pub(crate) fn take_tab_suffix(
    ui: &Ui,
    id: Id,
    owner: FieldOwner,
    map_press: bool,
) -> Option<Vec<Event>> {
    let release_only = plan(ui.ctx(), id, owner) == Gesture::Release;
    let suffix = ui.input_mut(|input| {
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
        } else if !release_only
            && before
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
    })?;
    // Before TextEdit installs its arrow filter, a later arrow can replace egui's queued Tab.
    if let Some(Event::Key { modifiers, .. }) = suffix.iter().rfind(|e| tab_press(e)) {
        let direction = if modifiers.shift {
            egui::FocusDirection::Previous
        } else {
            egui::FocusDirection::Next
        };
        ui.memory_mut(|mem| mem.move_focus(direction));
    }
    Some(suffix)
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
    external: bool,
}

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

// A same-field caret interruption owns at most one ambiguous terminal.
// External gestures block authoring and old IME through their release,
// but do not poison a later independent editing session.
fn interrupt_composition(
    ctx: &egui::Context,
    id: Id,
    owner: FieldOwner,
    terminal: Terminal,
    same_field: bool,
) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|data| {
        data.insert_temp(
            id.with("numeric_ime_interrupted"),
            InterruptedComposition {
                owner,
                pass,
                terminal: if same_field {
                    terminal
                } else {
                    Terminal::Closed
                },
                external: !same_field,
            },
        );
    });
    ctx.memory_mut(|mem| mem.interrupt_ime());
}

fn discard_deferred_preedit(ctx: &egui::Context, field: Id, owner: FieldOwner, gesture: Gesture) {
    // The same classifier controls native and deferred live compositions.
    // Leave same-field suffix events untouched until the claim is partitioned
    // and the native caret is verified. An external gesture has no text owner.
    interrupt_composition(ctx, field, owner, Terminal::Awaiting, gesture.same_field());
    if !gesture.same_field() {
        ctx.input_mut(|input| input.events.retain(|event| !matches!(event, Event::Ime(_))));
    }
}

pub(crate) fn external_interruption(ui: &Ui, id: Id, owner: FieldOwner) -> bool {
    ui.data(|data| data.get_temp::<InterruptedComposition>(id.with("numeric_ime_interrupted")))
        .is_some_and(|p| p.owner == owner && p.pass == ui.ctx().cumulative_pass_nr() && p.external)
}

fn update_interruption(ui: &Ui, id: Id, owner: FieldOwner, filter: impl FnOnce(&mut Terminal)) {
    let key = id.with("numeric_ime_interrupted");
    let Some(mut pending) = ui.data(|data| data.get_temp::<InterruptedComposition>(key)) else {
        return;
    };
    let pass = ui.ctx().cumulative_pass_nr();
    if pending.owner != owner || pending.terminal == Terminal::Closed && pending.pass != pass {
        ui.data_mut(|data| data.remove::<InterruptedComposition>(key));
        return;
    }
    filter(&mut pending.terminal);
    ui.data_mut(|data| data.insert_temp(key, pending));
}

fn filter_interrupted_ime(ui: &Ui, id: Id, owner: FieldOwner) {
    update_interruption(ui, id, owner, |terminal| {
        ui.input_mut(|input| {
            input
                .events
                .retain(|event| retain_after_interruption(terminal, event))
        });
    });
}

fn filter_interrupted_events(ui: &Ui, id: Id, owner: FieldOwner, events: &mut Vec<Event>) {
    update_interruption(ui, id, owner, |terminal| {
        events.retain(|event| retain_after_interruption(terminal, event));
    });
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
    held: bool,
}

fn primary_edges(ctx: &egui::Context) -> (bool, bool, bool, bool, bool) {
    ctx.input(|input| {
        let mut press = false;
        let mut release = false;
        let mut release_before_press = false;
        for event in &input.events {
            if let Event::PointerButton {
                button: PointerButton::Primary,
                pressed,
                ..
            } = event
            {
                if *pressed {
                    press = true;
                } else {
                    release = true;
                    release_before_press |= !press;
                }
            }
        }
        (
            press,
            release,
            release_before_press,
            input.pointer.primary_down(),
            input.focused,
        )
    })
}

// Read the existing concrete press before TextEdit processes this pass.
// A release followed by another press in the same aggregate still belongs
// in part to the abandoned gesture; reject the aggregate, never the next one.
fn advance_external_gesture(ctx: &egui::Context, id: Id, owner: FieldOwner) {
    let key = id.with("blocked_preedit_gesture");
    let pass = ctx.cumulative_pass_nr();
    let prior = ctx.data_mut(|data| {
        let prior = data.get_temp::<BlockedPreeditGesture>(key);
        data.remove::<BlockedPreeditGesture>(key);
        prior
    });
    let (press, release, release_before_press, held, focused) = primary_edges(ctx);
    let continuing = prior
        .is_some_and(|p| p.owner == owner && p.held && p.pass.checked_add(1) == Some(pass))
        && focused
        && (release_before_press || !press && (held || release));
    if continuing {
        ctx.input_mut(|input| input.events.retain(|event| !matches!(event, Event::Ime(_))));
        ctx.data_mut(|data| {
            data.insert_temp(
                key,
                BlockedPreeditGesture {
                    owner,
                    pass,
                    held: held && !release && !press,
                },
            )
        });
    }
}

// A press canceled by the field and its matched release are both unsafe.
// This is separate from same-field terminal ambiguity: a restored draft
// followed by a fresh committed edit and Enter must still resolve normally.
pub(crate) fn blocked_preedit_gesture(
    ui: &Ui,
    widget: &Response,
    owner: FieldOwner,
    interrupted: bool,
) -> bool {
    let key = widget.id.with("blocked_preedit_gesture");
    let pass = ui.ctx().cumulative_pass_nr();
    let continuing = ui
        .data(|data| data.get_temp::<BlockedPreeditGesture>(key))
        .is_some_and(|p| p.owner == owner && p.pass == pass);
    let (press, release, _, held, focused) = primary_edges(ui.ctx());
    let external_press =
        interrupted && press && plan(ui.ctx(), widget.id, owner) == Gesture::External;
    if focused && external_press {
        ui.data_mut(|data| {
            data.insert_temp(
                key,
                BlockedPreeditGesture {
                    owner,
                    pass,
                    held: held && !release,
                },
            )
        });
    }
    continuing || focused && external_press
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

// Both editors use the selection to replace provisional text on the next IME event.
fn disturbs_preedit(event: &Event, id: Id) -> bool {
    keyboard_edit(event) && !draft_boundary(event)
        || adjustment(event, id).is_some()
        || matches!(event, Event::AccessKitActionRequest(request)
            if request.target_node == id.accesskit_id()
                && request.action == accesskit::Action::SetTextSelection)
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
                !active || !disturbs_preedit(event, id)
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
    let gesture = plan(ui.ctx(), id, owner);
    let (count, abandoned_end, pointer) = ui.input(|input| {
        if !numeric_keyboard_batch(input) || !leaving_by_tab && input.key_pressed(Key::Tab) {
            return None;
        }
        let submitting = input.events.iter().position(submit);
        let end = submitting.unwrap_or(input.events.len());
        let events = &input.events[..end];
        if gesture != Gesture::Release && gesture != Gesture::None {
            let boundary = events
                .iter()
                .position(|event| {
                    pointer_boundary(event)
                        || gesture == Gesture::Drag && matches!(event, Event::PointerMoved(_))
                })
                .or((gesture == Gesture::Drag && input.pointer.primary_down()).then_some(0));
            if let Some(pointer) = boundary {
                let before = &events[..pointer];
                let live = live_preedit_start(composing_before, before);
                let suffix_ime = events[pointer..].iter().any(|e| matches!(e, Event::Ime(_)));
                if composing_before
                    || live.is_some()
                    || suffix_ime
                    || before.iter().any(|e| matches!(e, Event::Ime(_)))
                {
                    return Some((
                        live.unwrap_or(pointer),
                        live.map(|_| pointer),
                        Some(PointerSuffix {
                            boundary: pointer,
                            interrupted: live.is_some(),
                            same_field: gesture.same_field(),
                        }),
                    ));
                }
            }
        }
        let live_start = live_preedit_start(composing_before, events);
        if leaving_by_tab || submitting.is_some() && live_start.is_some() {
            // Interpret every completed edit before the live tail, then
            // abandon only the unfinished composition before forwarding Tab.
            Some((live_start.unwrap_or(end), live_start.map(|_| end), None))
        } else if let Some(start) = live_start.filter(|_| {
            gesture == Gesture::Release
                || !events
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
                    gesture == Gesture::Release
                        || events[..*end]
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
    ui.input_mut(|input| {
        let mut at = 0;
        input.events.retain(|event| {
            let keep = if at < count {
                !consumed[at]
            } else if abandoned_end.is_some_and(|end| at < end) {
                !numeric_edit(event)
            } else if pointer.as_ref().is_some_and(|p| at >= p.boundary) {
                // Verified same-field suffixes were already claimed before
                // drawing; this remainder has no verified editing caret.
                retain_after_interruption(&mut terminal, event);
                !matches!(event, Event::Ime(_))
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
        interrupt_composition(ui.ctx(), id, owner, terminal, pointer.same_field);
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
        if active && disturbs_preedit(event, id) {
            continue;
        }
        let before = text.clone();
        if let Some(request) = adjustment(event, id) {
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
    pub(crate) fn fresh(&self) -> bool {
        self.fresh
    }

    pub(crate) fn verified(&self, widget: &Response) -> bool {
        widget.has_focus()
            && match self.gesture {
                Gesture::Press => widget.is_pointer_button_down_on(),
                Gesture::Click => widget.clicked_by(PointerButton::Primary),
                _ => false,
            }
    }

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
                if self.fresh {
                    mem.surrender_focus(id);
                }
            });
        }
    }

    pub(crate) fn apply(
        mut self,
        ui: &Ui,
        widget: &Response,
        draft: DraftEdit<'_>,
        adjust: &mut Adjust<'_>,
    ) -> Opened {
        let id = widget.id;
        let pass = ui.ctx().cumulative_pass_nr();
        filter_interrupted_events(ui, id, self.owner, &mut self.keys);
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

#[test]
fn i382_pending_numeric_markers_are_not_idle() {
    let ctx = egui::Context::default();
    let pass = ctx.cumulative_pass_nr();
    let id = Id::new("i382-test-field");
    let root = tempfile::tempdir().unwrap();
    let editor = crate::shortcuts::tests::editor(root.path());
    let owner = FieldOwner::Floor(editor.session.map_id());
    ctx.data_mut(|data| {
        data.insert_temp(
            owner.slot(),
            ShownField {
                id,
                owner,
                pass,
                rect: egui::Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(20., 20.)),
                layer: egui::LayerId::background(),
                enabled: true,
            },
        )
    });
    assert!(mixed_numeric_idle(&ctx));
    let preedit = id.with("numeric_preedit");
    ctx.data_mut(|data| {
        data.insert_temp(
            preedit,
            Composition {
                owner,
                pass,
                original: "0.0".into(),
                cursor: None,
                undoer: Default::default(),
            },
        )
    });
    assert!(!mixed_numeric_idle(&ctx), "pending native preedit");
    ctx.data_mut(|data| data.remove::<Composition>(preedit));
    assert!(mixed_numeric_idle(&ctx));
    let interrupted = id.with("numeric_ime_interrupted");
    ctx.data_mut(|data| {
        data.insert_temp(
            interrupted,
            InterruptedComposition {
                owner,
                pass,
                terminal: Terminal::Awaiting,
                external: true,
            },
        )
    });
    assert!(!mixed_numeric_idle(&ctx), "awaiting interrupted terminal");
    ctx.data_mut(|data| data.remove::<InterruptedComposition>(interrupted));
    assert!(mixed_numeric_idle(&ctx));
    let held = id.with("blocked_preedit_gesture");
    ctx.data_mut(|data| {
        data.insert_temp(
            held,
            BlockedPreeditGesture {
                owner,
                pass,
                held: true,
            },
        )
    });
    assert!(!mixed_numeric_idle(&ctx), "blocked held gesture");
    ctx.data_mut(|data| data.remove::<BlockedPreeditGesture>(held));
    assert!(mixed_numeric_idle(&ctx));
    ctx.data_mut(|data| {
        data.insert_temp(
            owner.slot(),
            OpeningKeys {
                owner,
                field: id,
                pass,
                keys: vec![Event::Ime(egui::ImeEvent::Commit("7".into()))],
            },
        )
    });
    assert!(!mixed_numeric_idle(&ctx), "pending deferred opening key");
    ctx.data_mut(|data| data.remove::<OpeningKeys>(owner.slot()));
    assert!(mixed_numeric_idle(&ctx));
    ctx.data_mut(|data| {
        data.insert_temp(
            owner.slot(),
            FieldPress {
                owner,
                id,
                pass,
                editing: true,
            },
        )
    });
    assert!(!mixed_numeric_idle(&ctx), "pending opening press");
    ctx.data_mut(|data| data.remove::<FieldPress>(owner.slot()));
    assert!(mixed_numeric_idle(&ctx));
}

#[test]
fn i382_stale_origin_or_focus_certificate_refuses_and_fresh_open_recovers() {
    use crate::input::{EditorInputHarness, I382Case};
    use crate::Editor;

    // Use a real shown modal and actual raw adapter. Inject only the stale
    // certificate, not a different product implementation or guessed input.
    // The old pointer guards alone could subsume a natural prompt transition;
    // retaining a stale certificate on a fully shown replacement isolates
    // the new owner-binding admission condition.
    for stale in [
        "prompt",
        "revision",
        "focus",
        "unsettled",
        "composition",
        "interrupted",
        "held",
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut editor = crate::shortcuts::tests::editor(root.path());
        let map = editor.session.map_id();
        crate::dialogs::ask_wall_height(&mut editor, map);
        let mut h = EditorInputHarness::new(editor);
        h.i382_settle(1.);
        let old_prompt = h.world().resource::<Editor>().prompt;
        crate::dialogs::ask_wall_height(&mut h.world_mut().resource_mut::<Editor>(), map);
        h.i382_settle(2.);
        let pos = h.position("Height (floor scale)");
        let before = h
            .world()
            .resource::<Editor>()
            .session
            .map()
            .dungeon()
            .clone();
        let rev = h.world().resource::<Editor>().session.revision();
        {
            let mut e = h.world_mut().resource_mut::<Editor>();
            let stamp = e.mixed_numeric_origin.as_mut().expect("settled real modal");
            assert!(stamp.settled, "{stale}: real prior certificate");
            match stale {
                "prompt" => {
                    stamp.state.prompt = old_prompt;
                    stamp.state.owner = FieldOwner::Wall(map, old_prompt);
                }
                "revision" => stamp.state.revision = rev + 1,
                "focus" => stamp.state.focus = Some(Id::new("i382-unknown-prior-focus")),
                "unsettled" => stamp.settled = false,
                "composition" | "interrupted" | "held" => {}
                _ => unreachable!(),
            }
        }
        if matches!(stale, "composition" | "interrupted" | "held") {
            let ctx = h.i382_context();
            let owner = FieldOwner::Wall(map, h.world().resource::<Editor>().prompt);
            let shown = ctx
                .data(|data| data.get_temp::<ShownField>(owner.slot()))
                .expect("actual shown current wall field");
            let id = shown.id;
            let pass = shown.pass;
            ctx.data_mut(|data| match stale {
                "composition" => data.insert_temp(
                    id.with("numeric_preedit"),
                    Composition {
                        owner,
                        pass,
                        original: "1.2".into(),
                        cursor: None,
                        undoer: Default::default(),
                    },
                ),
                "interrupted" => data.insert_temp(
                    id.with("numeric_ime_interrupted"),
                    InterruptedComposition {
                        owner,
                        pass,
                        terminal: Terminal::Awaiting,
                        external: true,
                    },
                ),
                "held" => data.insert_temp(
                    id.with("blocked_preedit_gesture"),
                    BlockedPreeditGesture {
                        owner,
                        pass,
                        held: true,
                    },
                ),
                _ => unreachable!(),
            });
            assert!(!mixed_numeric_idle(&ctx), "{stale}: actual pending marker");
        }
        h.i382_batch(3., true, &I382Case::Both.batches(pos, "1.5")[0]);
        h.i382_settle(3.01);
        assert_eq!(
            h.i382_disabled("Apply"),
            Some(true),
            "{stale}: unauthorized suffix"
        );
        let e = h.world().resource::<Editor>();
        assert_eq!(e.session.map().dungeon(), &before);
        assert_eq!(e.session.revision(), rev);

        let cancel = h.position("Cancel");
        h.i382_click(4., cancel);
        assert!(h.world().resource::<Editor>().dialog.is_none());
        crate::dialogs::ask_wall_height(&mut h.world_mut().resource_mut::<Editor>(), map);
        h.i382_settle(5.);
        let fresh = h.position("Height (floor scale)");
        h.i382_batch(6., true, &I382Case::Both.batches(fresh, "1.5")[0]);
        h.i382_settle(6.01);
        assert_eq!(
            h.i382_disabled("Apply"),
            Some(false),
            "{stale}: fresh verified mixed opening"
        );
        let e = h.world().resource::<Editor>();
        assert_eq!(e.session.map().dungeon(), &before);
        assert_eq!(e.session.revision(), rev);
        let apply = h.position("Apply");
        h.i382_click(7., apply);
        let e = h.world().resource::<Editor>();
        assert_eq!(e.session.map().dungeon().dimensions().wall_height_mm, 3750);
        assert_eq!(e.session.revision(), rev + 1);
    }
}

#[test]
fn i382_replacing_document_invalidates_actual_prior_certificate() {
    use crate::input::EditorInputHarness;
    use crate::Editor;

    let root = tempfile::tempdir().unwrap();
    let mut h = EditorInputHarness::new(crate::shortcuts::tests::editor(root.path()));
    h.i382_settle(1.);
    assert!(h
        .world()
        .resource::<Editor>()
        .mixed_numeric_origin
        .is_some());
    let new_root = tempfile::tempdir().unwrap();
    let session = crate::shortcuts::tests::editor(new_root.path()).session;
    {
        let mut e = h.world_mut().resource_mut::<Editor>();
        assert_eq!(e.session.map_id(), session.map_id(), "reused typed map ID");
        assert_eq!(e.session.revision(), session.revision(), "reused revision");
        e.replace_session(session);
        assert!(
            e.mixed_numeric_origin.is_none(),
            "document identity beats reused map ID"
        );
    }
    // New owner may be certified only by actual newly rendered passes.
    h.i382_settle(2.);
    let e = h.world().resource::<Editor>();
    assert!(e
        .mixed_numeric_origin
        .as_ref()
        .is_some_and(|stamp| stamp.settled));
}
