//! The paint elevation spinner. DragValue owns dragging; the focused field owns
//! its draft so a numeric nudge can occur between two real text edits.
use crate::elevation::{
    display_elevation as number, editable_display_range, step_tenths, TICKS_PER_UNIT,
};
use crate::numeric_draft::{self, Adjusted, Adjustment, DraftEdit, FieldOwner};
use crate::numeric_draft::{adjustment, write_adjusted_text};
pub(crate) use crate::numeric_draft::{
    arrow_buttons, click_text_start, escape_press, keyboard_edit, single_primary_gesture, tab_press,
};
use bdrpg::project::MapId;
use bdrpg::spatial::Elevation;
use bevy_egui::egui::{self, text_edit::TextEditState, Event, Id, Key, Ui};
use editor_model::{editable_elevation, EDITABLE_ELEVATIONS};
#[cfg(test)]
use egui::{
    accesskit,
    text::{CCursor, CCursorRange},
    Modifiers, PointerButton,
};

const HEIGHT_HINT: &str = "Enter an elevation from −1.2 to 1.2 with up to two decimal places.";
const HELP: &str = "Drag or type an elevation. Up and Down move to the next tenth.";
const NUDGE_TICKS: i32 = 10;

fn format_height(ui: &Ui, height: Elevation) -> String {
    ui.style().number_formatter.format(number(height), 1..=2)
}

#[derive(Clone)]
struct Draft {
    map: MapId,
    pass: u64,
    base: Elevation,
    text: String,
    edited: bool,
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
    format!("Band {}", crate::elevation::view_band(level))
}

/// The widest number the Elevation field is sized for (owner, 2026-12-20):
/// −12.00. The field shows an ASCII hyphen for a negative height.
const FIELD_SIZED_FOR: &str = "-12.00";

// A wrapped toolbar moves the grid under a press that commits a height.
// The field fits −12.00, which covers every editable height,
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
    let shown = ui.style().number_formatter.format(number(height), 1..=2);
    let field = width(font.clone(), FIELD_SIZED_FOR.into()).max(width(font, shown));
    let band = width(
        egui::FontSelection::Default.resolve(ui.style()),
        band_label(Elevation::from_level(i16::MIN)),
    );
    (field + 2. * ui.spacing().button_padding.x, band)
}

fn step(level: Elevation, delta: i32) -> Option<Elevation> {
    let min = Elevation::from_level(*EDITABLE_ELEVATIONS.start()).tenths();
    let max = Elevation::from_level(*EDITABLE_ELEVATIONS.end()).tenths();
    let mut ticks = i32::try_from(step_tenths(i64::from(level.tenths()), delta)).ok()?;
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

// An accessible button click can leave the field focused. Record the
// accepted button value even if it equals the previous committed height.
fn refresh_stepper_draft(ui: &Ui, id: Id, level: Elevation) {
    let draft_id = id.with("elevation_draft");
    let Some(mut draft) = ui.data(|data| data.get_temp::<Draft>(draft_id)) else {
        return;
    };
    let adjusted = format_height(ui, level);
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
fn adjust_unfocused(ui: &Ui, id: Id, height: &mut Elevation, interactive: bool) -> bool {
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
                    Adjustment::Value(value) => parse(&value.to_string()),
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

pub(crate) fn claim_elevation_click_text(
    ctx: &egui::Context,
    map: MapId,
    mixed: Option<&numeric_draft::MixedOpeningProof>,
) -> bool {
    numeric_draft::claim_click_text_with_mixed(ctx, FieldOwner::Floor(map), mixed)
}

pub(super) use crate::numeric_draft::restore_opening_click_focus_policy;

fn adjust_draft(
    ui: &Ui,
    height: &mut Elevation,
    request: Adjustment,
    text: &str,
    edited: bool,
) -> Adjusted {
    let value = match request {
        Adjustment::Nudge(delta) => {
            let shown = if edited { parse(text) } else { Some(*height) };
            let Some(shown) = shown else {
                return Adjusted::Refused;
            };
            step(shown, delta)
        }
        Adjustment::Value(value) => parse(&value.to_string()),
    };
    if let Some(level) = value {
        *height = level;
        Adjusted::Text(format_height(ui, level))
    } else {
        Adjusted::Unchanged
    }
}

pub(super) fn field(
    ui: &mut Ui,
    height: &mut Elevation,
    message: &mut Option<String>,
    map: MapId,
    map_press: bool,
) -> Option<Elevation> {
    let id = ui.next_auto_id();
    let owner = FieldOwner::Floor(map);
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
        .then(|| numeric_draft::take_click_text_claim(ui, id, owner))
        .flatten();
    if let Some(opening) = &opening {
        opening.prepare(ui, id);
    }
    let previous = ui
        .data_mut(|data| {
            let prior = data.get_temp::<Draft>(draft_id);
            data.remove::<Draft>(draft_id);
            prior
        })
        .filter(|draft| {
            opening.as_ref().is_none_or(|batch| !batch.fresh())
                && draft.map == map
                && draft.base == *height
                && draft.pass.saturating_add(1) >= pass
        });
    let fresh = previous.is_none();
    let mut draft = previous.unwrap_or_else(|| Draft {
        map,
        pass,
        base: *height,
        text: format_height(ui, *height),
        edited: false,
    });

    let before = *height;
    let owns_draft = interactive && !fresh && ui.memory(|mem| mem.has_focus(id));
    let mut tab_suffix = owns_draft
        .then(|| numeric_draft::take_tab_suffix(ui, id, owner, map_press))
        .flatten();
    numeric_draft::discard_abandoned_ime_suffix(ui, id, owner, &mut tab_suffix);
    let leaving_by_tab = tab_suffix.is_some();
    // A competing input must not let the canvas use the last, stale draft.
    let ambiguous_map_tab = map_press
        && owns_draft
        && !leaving_by_tab
        && ui.input(|input| input.events.iter().any(tab_press));
    let mut resolved = if leaving_by_tab {
        numeric_draft::ordered_prefix(
            ui,
            id,
            owner,
            DraftEdit {
                text: &mut draft.text,
                edited: &mut draft.edited,
                undo_adjustment: false,
            },
            true,
            &mut |request, text, edited| adjust_draft(ui, height, request, text, edited),
        )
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
        numeric_draft::start_text(ui, id, &draft.text);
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
            resolved = numeric_draft::ordered_prefix(
                ui,
                id,
                owner,
                DraftEdit {
                    text: &mut draft.text,
                    edited: &mut draft.edited,
                    undo_adjustment: false,
                },
                false,
                &mut |request, text, edited| adjust_draft(ui, height, request, text, edited),
            );
        }
        let widget = numeric_draft::text_widget(
            ui,
            id,
            owner,
            &mut draft.text,
            |_| number(*height),
            true,
            interactive,
        );
        draft.edited |= widget.changed();
        ui.ctx()
            .accesskit_node_builder(id, |node| node.clear_label());
        widget
    } else {
        if adjust_unfocused(
            ui,
            id,
            height,
            interactive && !numeric_draft::composing(ui, id, owner),
        ) {
            resolved = Some(true);
        }
        let mut value = number(*height);
        let formatter = ui.style().number_formatter.clone();
        let widget = ui.add_enabled(
            interactive,
            egui::DragValue::new(&mut value)
                .speed(0.01)
                .fixed_decimals(2)
                .custom_formatter(move |value, _| formatter.format(value, 1..=2))
                .range(editable_display_range())
                .clamp_existing_to_range(false),
        );
        if interactive && value != number(*height) {
            if let Some(level) = parse(&value.to_string()) {
                *height = level;
                resolved = Some(true);
            }
        }
        widget
    }
    .on_hover_text(HELP);
    if let Some(batch) = opening.filter(|batch| batch.verified(&widget)) {
        let opened = batch.apply(
            ui,
            &widget,
            DraftEdit {
                text: &mut draft.text,
                edited: &mut draft.edited,
                undo_adjustment: false,
            },
            &mut |request, text, edited| adjust_draft(ui, height, request, text, edited),
        );
        opening_ends = opened.ends;
        opening_cancelled = opened.cancelled;
        resolved = opened.resolved.or(resolved);
        forward_keys = opened.forward;
    }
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
    let finish = widget.lost_focus() || leaving_by_tab || opening_ends;
    let pending_preedit = numeric_draft::composing(ui, id, owner);
    let abandoned_preedit = (finish || map_press || !interactive || !widget.has_focus())
        && pending_preedit
        && numeric_draft::cancel_composition(ui, id, owner, &mut draft.text);
    let interrupted_preedit = numeric_draft::external_interruption(ui, id, owner);
    let blocked_gesture = numeric_draft::blocked_preedit_gesture(
        ui,
        &widget,
        owner,
        interrupted_preedit || abandoned_preedit,
    );
    let cancelled = opening_cancelled
        || finish && escape
        || abandoned_preedit
        || blocked_gesture
        || interrupted_preedit && (finish || map_press || !interactive || !widget.has_focus());
    if interactive && !cancelled && !ambiguous_map_tab && finish && draft.edited {
        if let Some(level) = parse(&draft.text) {
            *height = level;
            draft.edited = false;
            resolved = Some(true);
        } else {
            resolved = Some(false);
        }
    }
    let rejected = ambiguous_map_tab || resolved == Some(false);
    if cancelled || rejected {
        *message = Some(HEIGHT_HINT.into());
        ui.ctx().request_repaint();
    } else if resolved == Some(true) || *height != before {
        if matches!(message.as_deref(), Some(HEIGHT_HINT)) {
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
        if pending_preedit || numeric_draft::deferred_preedit(ui, id, owner) {
            preview = None;
        } else if draft.edited {
            preview = parse(&draft.text);
        }
        draft.base = *height;
        draft.pass = pass;
        ui.data_mut(|data| data.insert_temp(draft_id, draft));
    }
    numeric_draft::remember_field(ui, &widget, owner);
    if let Some(keys) = forward_keys {
        numeric_draft::forward_from_opening_click(ui, id, keys);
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
    fn brush_accepts_hundredths_and_steps_to_whole_tenths() {
        for (text, ticks) in [
            ("-1.2", Some(-120)),
            ("−0.1", Some(-10)),
            ("0.0", Some(0)),
            ("0.40", Some(40)),
            ("+1.2", Some(120)),
            ("-1.3", None),
            ("1.3", None),
            ("-0.05", Some(-5)),
            ("0.05", Some(5)),
            ("0.45", Some(45)),
        ] {
            assert_eq!(parse(text).map(Elevation::tenths), ticks, "{text}");
        }
        for (ticks, up, down) in [
            (25, 30, 20),
            (30, 40, 20),
            (-25, -20, -30),
            (-30, -20, -40),
            (-5, 0, -10),
            (5, 10, 0),
            (0, 10, -10),
            (119, 120, 110),
            (-119, -110, -120),
            (120, 120, 110),
            (-120, -110, -120),
        ] {
            let height = Elevation::from_tenths(ticks).unwrap();
            assert_eq!(step(height, 1).unwrap().tenths(), up, "{ticks}");
            assert_eq!(step(height, -1).unwrap().tenths(), down, "{ticks}");
        }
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
                field(ui, level, msg, MapId(1), false);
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
                    field(ui, level, message, MapId(1), false);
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
                (Action::Increment, None, 0),
                (Action::Decrement, None, -10),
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
                            field(ui, amount, message, MapId(1), false);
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
                            claim_elevation_click_text(ui.ctx(), map);
                            ui.add(egui::TextEdit::singleline(before).id(left));
                            field(ui, level, msg, MapId(1), false);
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
                // Independent enumeration of the nearest in-range whole tenth.
                let whole = (-120..=120).filter(|candidate| candidate % 10 == 0);
                let expected = if delta > 0 {
                    whole
                        .filter(|&candidate| candidate > ticks)
                        .min()
                        .unwrap_or(120)
                } else {
                    whole
                        .filter(|&candidate| candidate < ticks)
                        .max()
                        .unwrap_or(-120)
                };
                assert_eq!(level.tenths(), expected);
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

#[test]
fn i382_mixed_owner_floor_opening_suffix_and_prior_find_ownership() {
    use crate::input::{EditorInputHarness, I382Case};
    use crate::{canvas::View, Editor};
    use bdrpg::spatial::Cell;

    let mut discrepancies = Vec::new();
    for (prior_find, initial_query) in [(false, ""), (true, ""), (true, "7")] {
        for case in I382Case::ALL.into_iter().chain(I382Case::FIND_NEGATIVES) {
            let rejected = I382Case::FIND_NEGATIVES.contains(&case);
            if rejected && (!prior_find || !initial_query.is_empty())
                || !initial_query.is_empty() && case != I382Case::Both
            {
                continue;
            }
            let mut outcomes = Vec::new();
            for raw in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let mut editor = crate::shortcuts::tests::editor(root.path());
                // A real authored Outliner row makes its Find field available.
                editor.session.begin_stroke((0.5, 0.5));
                editor.session.finish_stroke().unwrap();
                editor.session.save().unwrap();
                editor.canvas.set_view(View::new(egui::vec2(0.5, 0.5), 40.));
                let mut h = EditorInputHarness::new(editor);
                h.i382_settle(1.);
                let outliner = h.position("Outliner");
                h.i382_click(2., outliner);
                let floor_label = format!(
                    "Floor {}",
                    h.world()
                        .resource::<Editor>()
                        .keymap
                        .hint(crate::shortcuts::Action::Brush(editor_model::Tool::Floor))
                );
                let floor = h.position(&floor_label);
                h.i382_click(3., floor);
                h.i382_settle(3.1);
                let e = h.world().resource::<Editor>();
                assert_eq!(e.session.tool, editor_model::Tool::Floor);
                assert_eq!(e.canvas.mode(), crate::canvas::MapMode::Pencil);
                assert!(e.inventory.is_some());
                let before = e.session.map().dungeon().clone();
                let original = e.session.elevation;
                let revision = e.session.revision();
                let undo = e.session.can_undo();
                let redo = e.session.can_redo();
                let selected = e.inspected();
                let field = e.number_fields[0];
                let find = crate::workspace::find_id();
                let ctx = h.i382_context();
                assert!(!ctx.text_edit_focused());
                assert!(!ctx.memory(|m| m.has_focus(field) || m.has_focus(find)));
                let initial_pos = ctx.read_response(field).unwrap().interact_rect.center();
                let prior = ctx.read_response(find).unwrap().interact_rect.center();
                if prior_find {
                    h.i382_click(4., prior);
                    let ctx = h.i382_context();
                    assert!(ctx.text_edit_focused());
                    assert!(ctx.memory(|m| m.has_focus(find) && !m.has_focus(field)));
                    if !initial_query.is_empty() {
                        h.i382_batch(4.1, raw, &[crate::input::I382Input::Commit(initial_query)]);
                        h.i382_settle(4.11);
                    }
                }
                let ctx = h.i382_context();
                let pos = ctx.read_response(field).unwrap().interact_rect.center();
                assert_eq!(
                    pos, initial_pos,
                    "actual numeric hit rectangle remains stable"
                );
                assert_eq!(ctx.memory(|m| m.has_focus(find)), prior_find);
                let e = h.world().resource::<Editor>();
                assert_eq!(e.inventory.as_ref().unwrap().i382_query(), initial_query);
                assert_eq!(e.session.elevation, original);
                let mut time = 5.;
                for (index, batch) in case.batches(pos, "0.63").into_iter().enumerate() {
                    h.i382_batch(time, raw, &batch);
                    h.i382_settle(time + 0.01);
                    time += 1.;
                    let e = h.world().resource::<Editor>();
                    assert_eq!(e.session.map().dungeon(), &before);
                    assert_eq!(e.session.revision(), revision);
                    assert_eq!((e.session.can_undo(), e.session.can_redo()), (undo, redo));
                    assert!(e.session.clipboard().is_none());
                    assert_eq!(e.session.tool, editor_model::Tool::Floor);
                    assert_eq!(e.inspected(), selected);
                    assert!(!e.canvas.right_active() && !e.canvas.palette_open());
                    if prior_find
                        && index == 0
                        && matches!(case, I382Case::Split | I382Case::SplitPrefix)
                    {
                        let observed = e.inventory.as_ref().unwrap().i382_query();
                        println!("I382 floor {case:?} prior_find={prior_find} raw={raw}: prefix_only_find={observed:?}");
                        if observed != "9" {
                            discrepancies.push(format!("floor {case:?} raw={raw}: independent split prior-owner control query={observed:?}"));
                        }
                    }
                    if case == I382Case::PriorPreedit && index == 0 {
                        let ctx = h.i382_context();
                        assert!(ctx.memory(|m| m.has_focus(find) && !m.has_focus(field)));
                        assert!(ctx.text_edit_focused(), "prior preedit's actual Find owner");
                    }
                }
                let ctx = h.i382_context();
                let focused = ctx.memory(|m| m.has_focus(field));
                let old_focused = ctx.memory(|m| m.has_focus(find));
                let draft = ctx
                    .data(|d| d.get_temp::<Draft>(field.with("elevation_draft")))
                    .map(|d| (d.text, d.edited));
                let e = h.world().resource::<Editor>();
                let query = e.inventory.as_ref().unwrap().i382_query().to_owned();
                let pre = e.session.elevation;
                println!(
                    "I382 floor {case:?} prior_find={prior_find} raw={raw}: focus_new={focused} focus_old={old_focused} draft={draft:?} find={query:?} base_ticks={} rev_delta={}",
                    pre.tenths(), e.session.revision() - revision
                );

                // The new exception must not admit pending or same-batch composition,
                // an empty terminal, or a productive edit inside the opening gesture.
                // Do not prescribe the prior Find composition's exact text here.
                assert_eq!(pre, original, "{case:?} raw={raw}: no implicit submission");
                if rejected {
                    assert!(
                        match draft.as_ref() {
                            Some((text, edited)) => text == "0.0" && !edited,
                            None => !focused,
                        },
                        "{case:?} raw={raw}: changed or unowned numeric draft {draft:?}"
                    );
                    // Composition-specific prior query text is not inferred.
                    // Retain its actual raw/direct oracle below, including focus.
                    if case == I382Case::Between {
                        assert_eq!(query, "980.63", "closed edits stay with prior Find");
                    }
                    outcomes.push((focused, old_focused, draft, query, pre, pre, false, 0));
                    h.i382_key(
                        time + 1.,
                        bevy::input::keyboard::KeyCode::Escape,
                        bevy::input::keyboard::Key::Escape,
                    );
                    let ctx = h.i382_context();
                    let fresh = ctx.read_response(field).unwrap().interact_rect.center();
                    h.i382_batch(
                        time + 2.,
                        raw,
                        &I382Case::SuffixOnly.batches(fresh, "0.63")[0],
                    );
                    h.i382_settle(time + 2.01);
                    let ctx = h.i382_context();
                    assert!(ctx.memory(|m| m.has_focus(field)), "{case:?}: fresh focus");
                    let fresh = ctx
                        .data(|d| d.get_temp::<Draft>(field.with("elevation_draft")))
                        .expect("fresh draft after conservative rejection");
                    assert_eq!((fresh.text.as_str(), fresh.edited), ("0.63", true));
                    let e = h.world().resource::<Editor>();
                    assert_eq!(e.session.map().dungeon(), &before);
                    assert_eq!(e.session.revision(), revision);
                    assert_eq!(e.session.elevation, original);
                    assert_eq!((e.session.can_undo(), e.session.can_redo()), (undo, redo));
                    continue;
                }
                let accepts_suffix = matches!(
                    case,
                    I382Case::Both | I382Case::SuffixOnly | I382Case::Split | I382Case::SplitPrefix
                );
                assert!(focused && !old_focused, "{case:?} raw={raw}: numeric owner");
                assert_eq!(
                    draft,
                    Some((
                        if accepts_suffix { "0.63" } else { "0.0" }.into(),
                        accepts_suffix
                    )),
                    "{case:?} raw={raw}: exact numeric draft"
                );
                let expected_query = if prior_find {
                    match case {
                        I382Case::SuffixOnly => initial_query.to_owned(),
                        I382Case::Ambiguous => "90.63".into(),
                        _ => format!("{initial_query}9"),
                    }
                } else {
                    String::new()
                };
                assert_eq!(
                    query, expected_query,
                    "{case:?} raw={raw}: exact prior Find edit"
                );

                // Deliberate fresh recovery from the ambiguous gesture,
                // not a claim that its rejected input belongs to either.
                if case == I382Case::Ambiguous {
                    h.i382_key(
                        time + 1.,
                        bevy::input::keyboard::KeyCode::Escape,
                        bevy::input::keyboard::Key::Escape,
                    );
                    let ctx = h.i382_context();
                    let fresh = ctx.read_response(field).unwrap().interact_rect.center();
                    h.i382_batch(
                        time + 2.,
                        raw,
                        &I382Case::SuffixOnly.batches(fresh, "0.63")[0],
                    );
                    h.i382_settle(time + 2.01);
                    time += 2.;
                }
                h.i382_key(
                    time + 1.,
                    bevy::input::keyboard::KeyCode::Enter,
                    bevy::input::keyboard::Key::Enter,
                );
                let e = h.world().resource::<Editor>();
                let level = e.session.elevation;
                assert_eq!(e.session.map().dungeon(), &before);
                assert_eq!(e.session.revision(), revision);
                assert_eq!((e.session.can_undo(), e.session.can_redo()), (undo, redo));
                let (frame, view) = e.canvas.drawn.unwrap();
                let paint = view.to_screen(frame, egui::pos2(2.5, 0.5));
                h.i382_click(time + 2., paint);
                let e = h.world().resource::<Editor>();
                let delta = e.session.revision() - revision;
                let painted = e
                    .session
                    .map()
                    .dungeon()
                    .at(Cell { x: 2, z: 0, level })
                    .is_some();
                println!(
                    "I382 floor {case:?} prior_find={prior_find} raw={raw}: submitted_ticks={} painted={painted} rev_delta={delta}",
                    level.tenths()
                );
                assert!(
                    delta <= 1,
                    "no extra authoring transaction after deliberate submission"
                );
                if delta == 0 {
                    assert_eq!(e.session.map().dungeon(), &before);
                    assert!(!painted);
                } else {
                    assert!(painted, "exact submitted height is used by first paint");
                    let after = e.session.map().dungeon();
                    assert_eq!(after.floors().len(), before.floors().len() + 1);
                    for (id, cell) in before.floors().iter() {
                        assert_eq!(after.floors().get(id), Some(cell));
                    }
                    for (edge, boundary) in before.boundaries().iter() {
                        assert_eq!(after.boundaries().get(edge), Some(boundary));
                    }
                    // Compare the entire resulting Dungeon with an independent
                    // fresh fixture's single ordinary stroke at the submitted
                    // level; don't infer model equivalence from one ID alone.
                    let oracle_root = tempfile::tempdir().unwrap();
                    let mut oracle = crate::shortcuts::tests::editor(oracle_root.path());
                    oracle.session.begin_stroke((0.5, 0.5));
                    oracle.session.finish_stroke().unwrap();
                    assert_eq!(oracle.session.map().dungeon(), &before);
                    oracle.session.elevation = level;
                    oracle.session.begin_stroke((2.5, 0.5));
                    oracle.session.finish_stroke().unwrap();
                    assert_eq!(after, oracle.session.map().dungeon());
                }
                assert!(e.session.clipboard().is_none());
                let expected_level = if accepts_suffix || case == I382Case::Ambiguous {
                    Elevation::from_tenths(63).unwrap()
                } else {
                    original
                };
                assert_eq!(
                    (level, painted, delta),
                    (expected_level, true, 1),
                    "{case:?} raw={raw}: one deliberate first paint at submitted level"
                );
                if case == I382Case::Ambiguous
                    && (level, delta) != (Elevation::from_tenths(63).unwrap(), 1)
                {
                    discrepancies.push(format!("floor Ambiguous prior_find={prior_find} raw={raw}: fresh recovery did not paint .63"));
                }
                if matches!(
                    case,
                    I382Case::Both | I382Case::SuffixOnly | I382Case::Split | I382Case::SplitPrefix
                ) {
                    if (focused, level, delta) != (true, Elevation::from_tenths(63).unwrap(), 1)
                        || prior_find && case != I382Case::SuffixOnly && query != expected_query
                    {
                        discrepancies.push(format!("floor {case:?} prior_find={prior_find} raw={raw}: positive split/suffix control disagrees"));
                    }
                }
                outcomes.push((
                    focused,
                    old_focused,
                    draft,
                    query,
                    pre,
                    level,
                    painted,
                    delta,
                ));
            }
            if outcomes[0] != outcomes[1] {
                discrepancies.push(format!("floor prior_find={prior_find} {case:?}: exact ordered/raw disagreement: {outcomes:?}"));
            }
        }
    }
    assert!(
        discrepancies.is_empty(),
        "I382 floor observations: {discrepancies:#?}"
    );
}
