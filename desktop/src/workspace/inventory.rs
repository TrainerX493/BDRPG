//! Only the open Outliner indexes a map. Closed maps keep at most one inspected ID.
use crate::elevation::display_elevation;
use crate::inspect::{representative, Target};
use crate::Editor;
use bdrpg::dungeon::{Dungeon, Finish, NodeId};
use bdrpg::navigation::{LinkId, SmoothUphillStatus, Traversal};
use bdrpg::project::MapId;
use bdrpg::spatial::{Elevation, Side};
use bevy_egui::egui::{
    self, Button, Label, Response, RichText, ScrollArea, TextEdit, Ui, UiBuilder,
};
use editor_model::{editable_elevation, ConnectionFinishTarget, Session};
use std::collections::BTreeMap;

const QUERY_LIMIT: usize = 24;

#[derive(Default)]
pub(crate) struct Inventory {
    source: Option<(MapId, u64)>,
    rows: Vec<Row>,
    /// "Find by ID" text. It filters the rows and never touches the selection.
    query: String,
    filter: Filter,
    after_find_press: Option<FindTyping>,
    replay_typing: Vec<egui::Event>,
    find_hold: FindHold,
    edited_while_held: bool,
    find_ime: Option<FindIme>,
}

/// IDs are unique within a kind, so one number can name a Tile Space, its Start
/// row, a boundary, a link and a custom surface at once. Group headings keep them apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Filter {
    #[default]
    All,
    Id(u64),
    /// Digits too long for any ID.
    Unmatched,
    NotANumber,
    TooLong,
}

impl Filter {
    fn parse(query: &str) -> Self {
        // Keep one extra character as a sentinel: a paste that exceeds the
        // field capacity must not find a different ID from its prefix.
        if query.chars().nth(QUERY_LIMIT).is_some() {
            return Self::TooLong;
        }
        let query = query.trim();
        let digits = query.strip_prefix('#').unwrap_or(query).trim_start();
        if digits.is_empty() {
            Self::All
        } else if !digits.bytes().all(|b| b.is_ascii_digit()) {
            Self::NotANumber
        } else {
            digits.parse().map_or(Self::Unmatched, Self::Id)
        }
    }
}

enum Row {
    Heading(String),
    Item(Target),
}

// Boundaries, portals and Start need a floor; independent surfaces need not.
fn has_outliner_items(map: &Dungeon) -> bool {
    !map.floors().is_empty() || !map.layout().custom_surfaces().is_empty()
}

fn rows(map: &Dungeon, filter: Filter) -> Vec<Row> {
    let only = match filter {
        Filter::All => None,
        Filter::Id(id) => Some(id),
        Filter::Unmatched | Filter::NotANumber | Filter::TooLong => return Vec::new(),
    };
    let keep = |id: u64| only.is_none_or(|only| only == id);
    let count = |shown: usize, total: usize| match only {
        Some(_) => format!("{shown} of {total}"),
        None => total.to_string(),
    };
    let mut levels = BTreeMap::<_, Vec<_>>::new();
    for (&id, cell) in map.floors().iter() {
        levels.entry(cell.level).or_default().push(id);
    }
    let mut rows = Vec::with_capacity(
        levels.len()
            + map.floors().len()
            + map.boundaries().len()
            + map.transitions().len()
            + map.layout().custom_surfaces().len()
            + 4,
    );
    for (level, tiles) in levels {
        let total = tiles.len();
        let shown: Vec<_> = tiles.into_iter().filter(|id| keep(id.0)).collect();
        if shown.is_empty() {
            continue;
        }
        let suffix = if total == 1 { "" } else { "s" };
        rows.push(Row::Heading(format!(
            "Elev. {} · {} Tile Space{suffix}",
            display_elevation(level),
            count(shown.len(), total)
        )));
        rows.extend(shown.into_iter().map(|id| Row::Item(Target::Tile(id))));
    }
    let boundaries: Vec<_> = map
        .boundaries()
        .iter()
        .filter(|(_, b)| keep(b.id.0))
        .map(|(&edge, b)| Row::Item(Target::Boundary(edge, b.id)))
        .collect();
    if !boundaries.is_empty() {
        let total = map.boundaries().len();
        let count = count(boundaries.len(), total);
        rows.push(Row::Heading(format!("Boundaries ({count})")));
        rows.extend(boundaries);
    }
    let links: Vec<_> = map
        .transitions()
        .keys()
        .filter(|id| keep(id.0))
        .map(|&id| Row::Item(Target::Link(id)))
        .collect();
    if !links.is_empty() {
        let count = count(links.len(), map.transitions().len());
        rows.push(Row::Heading(format!("Portals ({count})")));
        rows.extend(links);
    }
    if let Some(id) = map.start().filter(|id| keep(id.0)) {
        rows.push(Row::Item(Target::Start(id)));
    }
    let surfaces = map.layout().custom_surfaces();
    let shown: Vec<_> = surfaces.keys().filter(|id| keep(id.0)).copied().collect();
    if !shown.is_empty() {
        let count = count(shown.len(), surfaces.len());
        rows.push(Row::Heading(format!("Custom surfaces ({count})")));
        rows.extend(
            shown
                .into_iter()
                .map(|id| Row::Item(Target::CustomSurface(id))),
        );
    }
    rows
}

/// What the filter found, in the words the panel shows under the field. One wrapped
/// label leaves the short project panel as many rows as it can.
fn note(inventory: &Inventory, map: &Dungeon, current: Option<Target>) -> Option<String> {
    let found = inventory
        .rows
        .iter()
        .filter(|row| matches!(row, Row::Item(_)))
        .count();
    let mut note = match inventory.filter {
        Filter::All => return None,
        Filter::NotANumber => "IDs are numbers. Type one, such as 12.".into(),
        Filter::TooLong => format!("Enter an ID in {QUERY_LIMIT} characters or fewer."),
        Filter::Unmatched => {
            let digits = inventory.query.trim().trim_start_matches('#').trim();
            format!("No Outliner row has ID {digits}.")
        }
        Filter::Id(id) if found == 0 => format!("No Outliner row has ID {id}."),
        Filter::Id(id) if found == 1 => format!("1 row has ID {id}."),
        Filter::Id(id) => format!("{found} rows have ID {id}."),
    };
    if let Some(target) = current {
        let shown = (inventory.rows.iter()).any(|row| matches!(row, Row::Item(t) if *t == target));
        if !shown {
            note.push_str(&format!(
                " {} stays selected but is hidden.",
                target.name(map)
            ));
        }
    }
    Some(note)
}

impl Target {
    fn widget(self, ui: &Ui, map: MapId) -> UiBuilder {
        let key = match self {
            Self::Tile(id) => ("tile", id.0),
            Self::CustomSurface(id) => ("custom_surface", id.0),
            Self::Boundary(_, id) => ("boundary", id.0),
            Self::Link(id) => ("link", id.0),
            Self::Start(id) => ("start", id.0),
        };
        UiBuilder::new().id(ui.make_persistent_id((map.0, key)))
    }

    pub(super) fn name(self, map: &Dungeon) -> String {
        match self {
            Self::Tile(id) => format!("Tile Space #{}", id.0),
            Self::CustomSurface(id) => format!("Custom surface #{}", id.0),
            Self::Boundary(edge, id) => format!("{:?} #{}", map.boundaries()[&edge].kind, id.0),
            Self::Link(id) => format!("{:?} #{}", map.transitions()[&id].kind, id.0),
            Self::Start(id) => format!("Start · Tile Space #{}", id.0),
        }
    }

    fn title(self, map: &Dungeon) -> String {
        let name = self.name(map);
        match self {
            Self::Tile(id) => {
                let cell = map.floors()[&id];
                format!("{name}   ({}, {})", cell.x, cell.z)
            }
            Self::CustomSurface(id) => match map.layout().custom_surfaces().get(&id) {
                Some(surface) => format!("{name} · Elev. {}", display_elevation(surface.level)),
                None => name,
            },
            Self::Boundary(edge, _) => {
                format!("{name} · Elev. {}", display_elevation(edge.level()))
            }
            Self::Link(id) => {
                let link = map.transitions()[&id];
                format!("{name}   #{} to #{}", link.from.0, link.to.0)
            }
            Self::Start(_) => name,
        }
    }

    fn details(self, map: &Dungeon) -> String {
        let elevation = |level| {
            format!(
                "Elevation {} · {} m",
                display_elevation(level),
                map.dimensions().height(level)
            )
        };
        match self {
            Self::Tile(id) | Self::Start(id) => {
                let cell = map.floors()[&id];
                format!("Cell ({}, {})\n{}", cell.x, cell.z, elevation(cell.level))
            }
            Self::CustomSurface(id) => map.layout().custom_surfaces().get(&id).map_or_else(
                || "Surface no longer exists".into(),
                |surface| {
                    let [x, z] = surface.min;
                    let [u, v] = surface.max;
                    format!(
                        "Subgrid ({x}, {z}) to ({u}, {v}) · {} per cell\n{}",
                        map.layout().subdivisions(),
                        elevation(surface.level)
                    )
                },
            ),
            Self::Boundary(edge, _) => {
                let [[x, z], [end_x, end_z]] = edge.endpoints();
                let face = representative(map, edge).map_or_else(String::new, |(cell, side)| {
                    format!("Cell ({}, {}) · {side:?}\n", cell.x, cell.z)
                });
                format!(
                    "{face}Grid edge ({x}, {z}) to ({end_x}, {end_z})\n{}",
                    elevation(edge.level())
                )
            }
            Self::Link(id) => {
                let link = map.transitions()[&id];
                let endpoint = |id: NodeId| {
                    let cell = map.floors()[&id];
                    format!(
                        "Tile Space #{} · Cell ({}, {})\n{}",
                        id.0,
                        cell.x,
                        cell.z,
                        elevation(cell.level)
                    )
                };
                format!("From {}\nTo {}", endpoint(link.from), endpoint(link.to))
            }
        }
    }
}

#[cfg(test)]
#[test]
fn custom_surface_rows_and_find_keep_typed_same_number_ids_apart() {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Edit};
    use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
    use bdrpg::spatial::{Cell, Elevation};
    let floor = NodeId(7);
    let custom = Target::CustomSurface(SurfaceId(7));
    let upper = Target::CustomSurface(SurfaceId(9));
    let surface = Surface {
        min: [9, -3],
        max: [13, 5],
        level: Elevation::from_level(7),
    };
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(floor, Cell::new(0, 0, 0)),
            Edit::SetBoundary(
                floor,
                Side::North,
                Boundary {
                    id: BoundaryId(7),
                    kind: BoundaryKind::Wall,
                },
            ),
            Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(9),
                Surface {
                    level: Elevation::from_level(20),
                    ..surface
                },
            )),
            Edit::Layout(LayoutEdit::AddSurface(SurfaceId(7), surface)),
        ])
        .unwrap();
    let edge = map.floors()[&floor].edge(Side::North);
    let boundary = Target::Boundary(edge, BoundaryId(7));
    let listed = |map: &Dungeon, filter| {
        rows(map, filter)
            .into_iter()
            .filter_map(|row| match row {
                Row::Item(target) => Some(target),
                Row::Heading(_) => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        listed(&map, Filter::All),
        [Target::Tile(floor), boundary, custom, upper]
    );
    assert_eq!(
        listed(&map, Filter::Id(7)),
        [Target::Tile(floor), boundary, custom]
    );
    assert_eq!(listed(&map, Filter::Id(9)), [upper]);
    assert!(matches!(
        &rows(&map, Filter::Id(9))[..],
        [Row::Heading(title), Row::Item(target)] if title == "Custom surfaces (1 of 2)" && *target == upper
    ));
    let filter = Filter::Id(7);
    let inventory = Inventory {
        query: "7".into(),
        filter,
        rows: rows(&map, filter),
        ..Default::default()
    };
    assert_eq!(
        note(&inventory, &map, Some(custom)).as_deref(),
        Some("3 rows have ID 7.")
    );
    assert_eq!(
        note(&inventory, &map, Some(upper)).as_deref(),
        Some("3 rows have ID 7. Custom surface #9 stays selected but is hidden.")
    );
    let removed = map
        .edited(&[Edit::Layout(LayoutEdit::RemoveSurface(SurfaceId(7)))])
        .unwrap();
    assert_eq!(listed(&removed, filter), [Target::Tile(floor), boundary]);
    assert_eq!(custom.resolve(&removed), None);
    assert_eq!(upper.resolve(&removed), Some(upper));
}

#[cfg(test)]
#[test]
fn custom_surface_inspector_uses_authored_bounds_and_its_own_id() {
    use bdrpg::dungeon::Edit;
    use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
    let id = SurfaceId(7);
    let map = Dungeon::default()
        .edited(&[
            Edit::Layout(LayoutEdit::SetSubdivisions(8)),
            Edit::Paint(NodeId(7), bdrpg::spatial::Cell::new(-1, 0, 0)),
            Edit::Layout(LayoutEdit::AddSurface(
                id,
                Surface {
                    min: [-7, -3],
                    max: [-1, 5],
                    level: bdrpg::spatial::Elevation::from_level(7),
                },
            )),
        ])
        .unwrap();
    let target = Target::CustomSurface(id);
    assert_eq!(target.name(&map), "Custom surface #7");
    assert_eq!(Target::Tile(NodeId(7)).name(&map), "Tile Space #7");
    assert_eq!(target.title(&map), "Custom surface #7 · Elev. 0.7");
    let details = target.details(&map);
    assert!(details.contains("Subgrid (-7, -3) to (-1, 5) · 8 per cell"));
    assert!(details.contains("Elevation 0.7 · "));
    assert!(details.ends_with(" m"));
    let removed = map
        .edited(&[Edit::Layout(LayoutEdit::RemoveSurface(id))])
        .unwrap();
    assert_eq!(target.details(&removed), "Surface no longer exists");
    assert_eq!(Target::Tile(NodeId(7)).name(&removed), "Tile Space #7");
}

enum Action {
    Inspect,
    Frame,
    SetStart,
    StartFacing(Side),
    SmoothUphill(bool),
    ConnectionFinish(ConnectionFinishTarget, Finish),
}

fn tile_blocker(session: &Session, target: Target) -> Option<&'static str> {
    let Target::Tile(_) = target else {
        return Some("Choose a Tile Space");
    };
    let map = session.map().dungeon();
    if !session.editable() || target.level(map).is_none_or(|e| !editable_elevation(e)) {
        Some("The active and selected elevations must both be editable")
    } else {
        None
    }
}

fn start_blocker(session: &Session, target: Target) -> Option<&'static str> {
    tile_blocker(session, target).or_else(|| {
        (session.map().dungeon().start().map(Target::Tile) == Some(target))
            .then_some("This is already the start")
    })
}

pub(crate) fn primary_events_inside(events: &[egui::Event], rect: egui::Rect) -> bool {
    events.iter().all(|event| match event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            ..
        } => rect.contains(*pos),
        _ => true,
    })
}

/// Keep the existing pointer rule, but an unrelated, non-clicking pointer event must
/// not swallow a focused or addressed activation that egui accepted for this widget.
pub(crate) fn guarded_click(
    response: &Response,
    pointer_matches: impl FnOnce(&egui::InputState) -> bool,
) -> bool {
    if !response.clicked() {
        return false;
    }
    // With no completed pointer click, clicked() above can only be a
    // keyboard or AccessKit activation accepted for this exact response.
    let widget_focused = response.has_focus();
    response.ctx.input(|input| {
        input.focused
            && !input.key_pressed(egui::Key::Escape)
            && !input.events.contains(&egui::Event::WindowFocused(false))
            && (pointer_matches(input)
                // A completed click can select another target or dismiss a prompt.
                // Keep the old conservative arbitration in that case.
                || (!input.pointer.any_click()
                    && (widget_focused
                        || input.has_accesskit_action_request(
                            response.id,
                            egui::accesskit::Action::Click,
                        ))))
    })
}

// A click belongs to its actual press and release, not a later pointer position.
pub(crate) fn clicked(response: &Response) -> bool {
    guarded_click(response, |input| {
        primary_events_inside(&input.events, response.interact_rect)
    })
}

/// Like [`clicked`], but a frame may hold an earlier click elsewhere: only the
/// frame's last press, and every press or release after it, has to land on the
/// widget.
pub(crate) fn clicked_last(response: &Response) -> bool {
    guarded_click(response, |input| {
        let last = input.events.iter().rposition(|event| {
            matches!(
                event,
                egui::Event::PointerButton {
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    ..
                }
            )
        });
        primary_events_inside(&input.events[last.unwrap_or(0)..], response.interact_rect)
    })
}

pub(super) fn allowed(ctx: &egui::Context, editor: &Editor) -> bool {
    editor.renaming.is_none() && can_track_press(ctx, editor)
}

pub(super) fn can_track_press(ctx: &egui::Context, editor: &Editor) -> bool {
    editor.was_focused
        && editor.dialog.is_none()
        && !editor.canvas.palette_owns_input()
        && !editor.canvas.right_claimed(ctx.cumulative_pass_nr())
        && editor.canvas.blocked_map_press_pass != Some(ctx.cumulative_pass_nr())
}

pub(crate) fn find_id() -> egui::Id {
    egui::Id::new("outliner_find")
}

#[derive(Default)]
enum FindHold {
    #[default]
    None,
    Caret,
    /// A release can still select existing text. Keep owned keys behind it.
    Selection(Vec<egui::Event>),
}

struct FindTyping {
    pass: u64,
    owner: MapId,
    events: Vec<egui::Event>,
}

// Read-only admission evidence for a later numeric opening, not a second
// editor or a replacement for egui's private IME cursor state.
#[derive(Clone, Copy)]
struct FindIme {
    source: (MapId, u64),
    pass: u64,
    closed: bool,
}

fn observed_find_ime(mut closed: bool, events: &[egui::Event]) -> bool {
    use egui::{Event, ImeEvent};
    // Only an uninterrupted owned IME stream can certify an actual terminal.
    let terminal_certain = events.iter().all(|event| {
        matches!(
            event,
            Event::PointerMoved(_) | Event::Ime(ImeEvent::Preedit { .. } | ImeEvent::Commit(_))
        )
    });
    for event in events {
        match event {
            Event::Ime(ImeEvent::Preedit { text, .. }) if !matches!(text.as_str(), "\n" | "\r") => {
                closed = text.is_empty() && (closed || terminal_certain);
            }
            Event::Ime(ImeEvent::Commit(text)) if !matches!(text.as_str(), "\n" | "\r") => {
                closed = closed || terminal_certain;
            }
            Event::Ime(ImeEvent::Preedit { .. } | ImeEvent::Commit(_)) => {}
            Event::Ime(_) => closed = false,
            _ => {}
        }
    }
    closed
}

fn is_keyboard_event(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Key { .. }
            | egui::Event::Text(_)
            | egui::Event::Copy
            | egui::Event::Cut
            | egui::Event::Paste(_)
            | egui::Event::Ime(_)
    )
}

struct FindPress {
    typing_at: Option<usize>,
}

/// The pointer adapter writes its batch before the keyboard adapter. Only
/// claim the keyboard suffix of an unambiguous press on this actual widget.
fn find_press(ctx: &egui::Context, held: bool) -> Option<FindPress> {
    use egui::{Event, PointerButton::Primary};

    let id = find_id();
    // Reading the response of a focused widget can surrender its focus on an
    // outside click. Don't even read it unless egui hit-tests this field.
    if !ctx.input(|input| {
        input.pointer.primary_pressed() || (held && input.pointer.primary_released())
    }) || !ctx.interaction_snapshot(|hit| hit.hovered.contains(&id))
    {
        return None;
    }
    let field = ctx.read_response(id)?;
    if !field.enabled() || !(field.clicked_by(Primary) || field.is_pointer_button_down_on()) {
        return None;
    }
    let rect = field.interact_rect.intersect(ctx.viewport_rect());
    ctx.input(|input| {
        let mut saw_field_button = false;
        let mut down = held;
        let mut typing = None;
        for (index, event) in input.events.iter().enumerate() {
            match event {
                Event::PointerButton {
                    pos,
                    button: Primary,
                    pressed,
                    ..
                } if typing.is_none() && *pressed != down && rect.contains(*pos) => {
                    down = *pressed;
                    saw_field_button = true;
                }
                // An earlier click elsewhere in the batch doesn't stop Find's press.
                Event::PointerButton {
                    button: Primary, ..
                } if !held && !saw_field_button => {}
                Event::PointerButton { .. }
                | Event::PointerGone
                | Event::WindowFocused(false)
                | Event::AccessKitActionRequest(_) => return None,
                Event::Key { pressed: false, .. } if typing.is_none() => {}
                event if is_keyboard_event(event) => {
                    // A key before the pointer action still belongs to the old focus.
                    if !saw_field_button {
                        return None;
                    }
                    typing.get_or_insert(index);
                }
                _ => {}
            }
        }
        saw_field_button.then_some(FindPress { typing_at: typing })
    })
}

impl Editor {
    /// Find is drawn and may take a press this pass.
    pub(crate) fn find_shown(&self, ctx: &egui::Context) -> bool {
        self.left_open
            && self
                .inventory
                .as_ref()
                .and_then(|inventory| inventory.source)
                .is_some_and(|(map, _)| map == self.session.map_id())
            && has_outliner_items(self.session.map().dungeon())
            && allowed(ctx, self)
    }

    pub(crate) fn find_ime_closed(&self, ctx: &egui::Context, pass: u64) -> bool {
        let source = (self.session.map_id(), self.session.revision());
        self.find_shown(ctx)
            && self.inventory.as_ref().is_some_and(|inventory| {
                inventory.source == Some(source)
                    && matches!(inventory.find_hold, FindHold::None)
                    && inventory.after_find_press.is_none()
                    && inventory.replay_typing.is_empty()
                    && !inventory.edited_while_held
                    && inventory
                        .find_ime
                        .is_some_and(|ime| ime.source == source && ime.pass == pass && ime.closed)
            })
    }

    pub(crate) fn focus_pressed_find(&mut self, ctx: &egui::Context) {
        let pass = ctx.cumulative_pass_nr();
        let owner = self.session.map_id();
        let visible = self.find_shown(ctx)
            && ctx.input(|input| {
                input.focused
                    && !input.key_pressed(egui::Key::Escape)
                    && !input.key_pressed(egui::Key::Tab)
                    && !input.events.iter().any(|event| {
                        matches!(
                            event,
                            egui::Event::WindowFocused(false)
                                | egui::Event::AccessKitActionRequest(_)
                        )
                    })
            });
        let Some(inventory) = &mut self.inventory else {
            return;
        };
        let previous = std::mem::take(&mut inventory.find_hold);
        let held = !matches!(&previous, FindHold::None);
        let pending = match previous {
            FindHold::Selection(events) if inventory.source.is_some_and(|(id, _)| id == owner) => {
                Some(events)
            }
            _ => None,
        };
        let press = visible.then(|| find_press(ctx, held)).flatten();
        let (pressed, held_again, pointer_unchanged, could_click) = ctx.input(|input| {
            let same_pointer = !input.pointer.any_pressed()
                && !input.pointer.any_released()
                && !input.events.contains(&egui::Event::PointerGone);
            (
                input.pointer.primary_pressed(),
                visible
                    && input.pointer.primary_down()
                    && (press.is_some() || held && same_pointer),
                same_pointer,
                input.pointer.could_any_button_be_click(),
            )
        });
        // A later click may share this redraw. Only the original, focused
        // field sees the preceding keys, before it gives up focus.
        inventory.replay_typing = inventory
            .after_find_press
            .take()
            .filter(|input| input.owner == owner && input.pass + 1 == pass)
            .map_or_else(Vec::new, |input| input.events);

        let typing_at = press.as_ref().and_then(|press| press.typing_at);
        let take_keys = |start, keys: &mut Vec<_>| {
            ctx.input_mut(|input| {
                keys.extend(
                    input
                        .events
                        .extract_if(start.., |event| is_keyboard_event(event)),
                );
            });
        };
        if held_again
            && could_click
            && (pending.is_some() || pressed && !inventory.query.is_empty())
        {
            // A repaint alone never decides the selection. Egui decides at
            // release, or earlier if this becomes a drag or a long hold.
            let at = typing_at.or((pending.is_some() && pointer_unchanged).then_some(0));
            let mut keys = pending.unwrap_or_default();
            if let Some(at) = at {
                take_keys(at, &mut keys);
            }
            inventory.find_hold = FindHold::Selection(keys);
            return;
        }
        if held_again {
            inventory.find_hold = FindHold::Caret;
        }

        // Keep earlier keys before later keys, but let a valid release
        // place its caret first. A non-click or abandoned gesture gives its
        // queued keys only to the original field, if it still owns focus.
        let finish_hold = held && press.is_some() && (!pressed || pending.is_some() && !held_again);
        let mut captured = if finish_hold {
            std::mem::take(&mut inventory.replay_typing)
        } else {
            Vec::new()
        };
        if let Some(pending) = pending {
            if finish_hold {
                captured.extend(pending);
            } else {
                inventory.replay_typing.extend(pending);
            }
        }
        if let Some(start) = typing_at {
            take_keys(start, &mut captured);
        }
        if !captured.is_empty() {
            // TextEdit places the caret from the click after processing keys.
            // Let its ordinary pointer path finish, then give the same field
            // these keys before any new ones on the next pass.
            inventory.after_find_press = Some(FindTyping {
                pass,
                owner,
                events: captured,
            });
            ctx.request_repaint();
        }
    }
}

fn show_find_field(ui: &mut Ui, inventory: &mut Inventory, width: f32, source: (MapId, u64)) {
    let id = find_id();
    let pass = ui.ctx().cumulative_pass_nr();
    let owns_ime = ui.memory(|memory| memory.owns_ime_events(id));
    let prior_closed = !owns_ime
        || inventory.source.is_none()
        || inventory.find_ime.is_some_and(|ime| {
            ime.source == source && ime.pass.checked_add(1) == Some(pass) && ime.closed
        });
    if inventory.source.is_none() {
        // The widget ID survives map switches. Its undo history must not.
        TextEdit::store_state(ui.ctx(), id, Default::default());
    }
    let focused = ui.is_enabled() && ui.memory(|memory| memory.has_focus(id));
    let mut replay = std::mem::take(&mut inventory.replay_typing);
    let original = if !replay.is_empty() && focused {
        crate::shortcuts::normalize_text_keys(&mut replay);
        Some(ui.input_mut(|input| {
            replay.extend(input.events.iter().cloned());
            std::mem::replace(&mut input.events, replay)
        }))
    } else {
        None
    };
    // The hint is this field's only visible label. Keep normal text contrast.
    let weak = ui.visuals().weak_text_color;
    ui.visuals_mut().weak_text_color = Some(ui.visuals().text_color());
    // With a hint, egui paints the placeholder instead of the first insertion
    // for one frame, even though the rows already use the new ID.
    let inserts_text = |event: &egui::Event| match event {
        egui::Event::Text(s) | egui::Event::Paste(s) => !s.is_empty(),
        _ => false,
    };
    let inserting =
        focused && inventory.query.is_empty() && ui.input(|i| i.events.iter().any(inserts_text));
    let mut edit = TextEdit::singleline(&mut inventory.query)
        .id(id)
        .char_limit(QUERY_LIMIT + 1)
        .desired_width(width);
    if !inserting {
        edit = edit.hint_text("Find by ID");
    }
    // Observe exactly the effective events the native TextEdit is about to
    // receive, including its own replay. An unfocused TextEdit explicitly
    // resets its IME selection in egui; private cursor state is not guessed.
    let closed =
        !owns_ime || focused && ui.input(|input| observed_find_ime(prior_closed, &input.events));
    let mut field = edit.show(ui);
    inventory.find_ime = Some(FindIme {
        source,
        pass,
        closed,
    });
    let response = field
        .response
        .response
        .on_hover_text("Show the Outliner rows with this ID. The selection stays as it is.");
    let edited = inventory.edited_while_held && !ui.input(|i| i.pointer.primary_pressed());
    inventory.edited_while_held =
        matches!(inventory.find_hold, FindHold::Caret) && (edited || response.changed());
    // A word-selecting release must not select text typed since its press.
    // TextEdit reports the keyboard caret before processing the pointer.
    let restore = edited && (response.double_clicked() || response.triple_clicked());
    if restore {
        field.state.cursor.set_char_range(field.cursor_range);
        field.state.store(ui.ctx(), id);
    }
    ui.visuals_mut().weak_text_color = weak;
    if let Some(original) = original {
        ui.input_mut(|input| input.events = original);
    }
    if (restore || inventory.after_find_press.is_some())
        && ui.is_enabled()
        && ui.memory(|memory| memory.has_focus(id))
        && !ui.input(|input| input.pointer.primary_down())
    {
        // Finish the click before presenting the frame. The requested repaint
        // covers a layout pass limit of one.
        ui.ctx()
            .request_discard("Apply Find typing after placing its caret");
    }
}

fn start_button(ui: &mut Ui, session: &Session, target: Target) -> bool {
    if !matches!(target, Target::Tile(_)) {
        return false;
    }
    let reason = start_blocker(session, target);
    let button = ui.add_enabled(reason.is_none(), Button::new("Set start here"));
    if let Some(reason) = reason {
        button.on_disabled_hover_text(reason);
        false
    } else {
        clicked(&button)
    }
}

fn apply(ctx: &egui::Context, editor: &mut Editor, owner: MapId, target: Target, action: Action) {
    // Unlike row selection and the existing group control, editing a connection
    // does not change Pencil/Pointer/Move or cancel a held map operation.
    if let Action::ConnectionFinish(pair, finish) = action {
        if !connection_input_allowed(ctx, editor)
            || ctx.input(|input| input.pointer.primary_down())
            || editor.inventory.is_none()
            || editor.session.map_id() != owner
            || target != Target::Tile(pair.from())
            || editor.canvas.inspection.current(&editor.session) != Some(target)
        {
            return;
        }
        match editor.session.set_connection_finish(pair, finish) {
            Ok(true) => {
                editor.canvas.blocked_map_press_pass = Some(ctx.cumulative_pass_nr());
                editor.message = None;
                ctx.request_repaint();
            }
            Ok(false) => {}
            Err(err) => editor.message = Some(format!("Could not edit connection: {err}")),
        }
        return;
    }
    if !allowed(ctx, editor) || editor.inventory.is_none() || editor.session.map_id() != owner {
        return;
    }
    let Some(bounds) = target.bounds(editor.session.map().dungeon()) else {
        return;
    };
    if matches!(action, Action::SetStart | Action::SmoothUphill(_))
        && (editor.canvas.inspection.current(&editor.session) != Some(target)
            || tile_blocker(&editor.session, target).is_some())
    {
        return;
    }
    if matches!(action, Action::StartFacing(_)) {
        let Target::Start(id) = target else {
            return;
        };
        if tile_blocker(&editor.session, Target::Tile(id)).is_some()
            || editor.canvas.inspection.current(&editor.session) != Some(target)
        {
            return;
        }
    }
    editor.canvas.blocked_map_press_pass = Some(ctx.cumulative_pass_nr());
    editor
        .canvas
        .change_mode(&mut editor.session, crate::canvas::MapMode::Pointer);
    editor.canvas.inspection.select(owner, target);
    match action {
        Action::Inspect => {}
        Action::Frame => editor.canvas.frame_selection(bounds),
        Action::SetStart => {
            if let Target::Tile(id) = target {
                editor.message = editor
                    .session
                    .set_start(id)
                    .err()
                    .map(|err| format!("Could not set the start: {err}"));
            }
        }
        Action::StartFacing(facing) => {
            if let Target::Start(id) = target {
                editor.message = editor
                    .session
                    .set_start_facing(id, facing)
                    .err()
                    .map(|err| format!("Could not change Start facing: {err}"));
            }
        }
        Action::SmoothUphill(enabled) => {
            if let Target::Tile(id) = target {
                editor.message = editor
                    .session
                    .set_smooth_uphill(id, enabled)
                    .err()
                    .map(|err| format!("Could not edit Tile Space #{}: {err}", id.0));
            }
        }
        Action::ConnectionFinish(..) => unreachable!("handled before selection changes"),
    }
    ctx.request_repaint();
}

pub(super) fn show(ui: &mut Ui, editor: &mut Editor) {
    let session = &editor.session;
    let owner = session.map_id();
    let current = editor.canvas.inspection.current(session);
    let reveal = std::mem::take(&mut editor.canvas.inspection.reveal);
    let inventory = editor.inventory.as_mut().expect("Outliner is open");
    let name = session.map().name.replace(['\n', '\r'], " ");
    let caption = format!("Open map {} · {name}", owner.0);
    let map = session.map().dungeon();
    if !has_outliner_items(map) {
        ui.add(Label::new(caption).truncate().selectable(false));
        ui.take_available_height();
        ui.add(Label::new("No Tile Spaces.").selectable(false));
        return;
    }

    let height = ui.spacing().interact_size.y;
    let gap = ui.spacing().item_spacing.y;
    let step = height + gap;
    let caption_height = ui.text_style_height(&egui::TextStyle::Body) + gap;
    // Reserve room for Find and at least one full list row. On a short pane
    // the caption can scroll instead of pinning the list below the divider.
    let scroll_caption = ui.available_height() < caption_height + step + height;
    if !scroll_caption {
        ui.add(Label::new(caption.as_str()).truncate().selectable(false));
    }

    let source = (owner, session.revision());
    let mut list = ScrollArea::vertical()
        .id_salt("inventory")
        .auto_shrink(false)
        .min_scrolled_height(0.);
    ui.horizontal(|ui| {
        let clear = 21.;
        let width = ui.available_width() - clear - ui.spacing().item_spacing.x;
        show_find_field(ui, inventory, width.max(0.), source);
        let button = ui
            .add_enabled_ui(!inventory.query.is_empty(), |ui| {
                ui.add_sized(
                    [clear, ui.spacing().interact_size.y],
                    Button::new("×").frame(false),
                )
            })
            .inner
            .on_hover_text("Clear the ID search");
        if clicked(&button) {
            inventory.query.clear();
            button.surrender_focus();
        }
    });
    let filter = Filter::parse(&inventory.query);
    let changed = inventory.source != Some(source) || inventory.filter != filter;
    if changed {
        if inventory.source.is_none_or(|(id, _)| id != owner) || inventory.filter != filter {
            list = list.vertical_scroll_offset(0.);
        }
        inventory.rows = rows(map, filter);
        inventory.source = Some(source);
        inventory.filter = filter;
    }
    let mut scroll_note = None;
    if let Some(note) = note(inventory, map, current) {
        let galley = egui::WidgetText::from(note.as_str()).into_galley(
            ui,
            Some(egui::TextWrapMode::Wrap),
            ui.available_width(),
            egui::FontSelection::Default,
        );
        let note_height = galley.size().y + gap;
        if ui.available_height() >= note_height + height {
            ui.add(Label::new(note).wrap().selectable(false));
        } else {
            // A wrapped match/miss message must not take the entire row
            // viewport or push the Project pane into the Brushes panel.
            scroll_note = Some((note, note_height));
        }
    }
    let prefix = if scroll_caption { caption_height } else { 0. }
        + scroll_note.as_ref().map_or(0., |(_, height)| *height);
    let row_count = inventory.rows.len();
    if row_count == 0 && prefix == 0. {
        ui.take_available_height();
        return;
    }
    if (reveal || changed) && current.is_some() {
        if let Some(i) = inventory
            .rows
            .iter()
            .position(|row| matches!(row, Row::Item(t) if Some(*t) == current))
        {
            let offset = prefix + i as f32 * step + (height - ui.available_height()) * 0.5;
            let end = prefix + row_count as f32 * step - gap - ui.available_height();
            list = list.vertical_scroll_offset(offset.clamp(0., end.max(0.)));
        }
    }
    let mut command = None;
    let mut add_rows = |ui: &mut Ui, range: std::ops::Range<usize>| {
        for row in &inventory.rows[range] {
            let size = egui::vec2(ui.available_width(), height);
            match row {
                Row::Heading(title) => {
                    ui.add_sized(
                        size,
                        Label::new(RichText::new(title).strong())
                            .truncate()
                            .selectable(false),
                    );
                }
                Row::Item(target) => {
                    let target = *target;
                    ui.scope_builder(target.widget(ui, owner), |ui| {
                        let button = Button::selectable(current == Some(target), target.title(map))
                            .min_size(size)
                            .truncate();
                        let row = ui.add(button).on_hover_ui(|ui| {
                            ui.strong(target.name(map));
                            ui.label(target.details(map));
                        });
                        if clicked(&row) || row.secondary_clicked() {
                            command = Some((target, Action::Inspect));
                        }
                        row.context_menu(|ui| {
                            if clicked(&ui.button("Frame selection")) {
                                command = Some((target, Action::Frame));
                                ui.close();
                            }
                            if start_button(ui, session, target) {
                                command = Some((target, Action::SetStart));
                                ui.close();
                            }
                        });
                    });
                }
            }
        }
    };
    if prefix == 0. {
        list.show_rows(ui, height, row_count, add_rows);
    } else {
        list.show_viewport(ui, |ui, _| {
            if scroll_caption {
                ui.add(Label::new(caption).truncate().selectable(false));
            }
            if let Some((note, _)) = scroll_note {
                ui.add(Label::new(note).wrap().selectable(false));
            }
            if row_count == 0 {
                return;
            }
            // The prefix has variable height. Virtualize regular rows below
            // its actual layout, so compact panes stay cheap on dense maps.
            let rows_top = ui.next_widget_position().y;
            ui.expand_to_include_y(rows_top + row_count as f32 * step - gap);
            let clip = ui.clip_rect();
            let first = (((clip.top() - rows_top) / step).floor() as usize).min(row_count);
            let end = (((clip.bottom() - rows_top) / step).ceil() as usize + 1).min(row_count);
            let rect = egui::Rect::from_x_y_ranges(
                ui.max_rect().x_range(),
                rows_top + first as f32 * step..=rows_top + end as f32 * step,
            );
            ui.scope_builder(UiBuilder::new().max_rect(rect), |viewport| {
                viewport.skip_ahead_auto_ids(first);
                add_rows(viewport, first..end);
            });
        });
    }
    if let Some((target, action)) = command {
        apply(ui.ctx(), editor, owner, target, action);
    }
}

fn tile_actions(ui: &mut Ui, session: &Session, id: NodeId) -> Option<Action> {
    use SmoothUphillStatus::*;
    let compiled = session.compiled();
    let status = compiled.smooth_uphill_status(id)?;
    let map = session.map().dungeon();
    let mut steps = false;
    let mut ramps = false;
    let mut connections = Vec::new();
    let here = map.floors()[&id];
    for side in Side::ALL {
        let Some(column) = here.neighbor(side) else {
            continue;
        };
        let unique = map.finish_neighbor(id, side);
        for (there, to) in
            map.floors_within_ticks(column, bdrpg::navigation::DEFAULT_ORDINARY_STEP_TICKS)
        {
            let active = compiled.ramps().contains_key(&(id, to))
                || compiled.ramps().contains_key(&(to, id));
            let (label, ramp) = match (active, map.finish(id, to)) {
                (true, _) => ("Ramp", true),
                (false, Some(bdrpg::dungeon::Finish::Ramp)) => ("Ramp inactive", true),
                _ if unique.is_none() => continue,
                (false, None) if here.level == there.level => continue,
                _ => ("Step", false),
            };
            if unique.is_some() && here.level < there.level {
                ramps |= ramp;
                steps |= !ramp;
            }
            let mut text = format!("{label} {side:?} to #{}", to.0);
            if unique.is_none() {
                text.push_str(if active {
                    " · Legacy ramp on stacked floors"
                } else {
                    " · Stacked floors"
                });
            }
            match compiled.traversal(LinkId::Neighbor(id, to)) {
                Some(Traversal::Blocked(cause)) => text.push_str(&format!(
                    " · Blocked by {}",
                    crate::diagnoses::obstacle(map, *cause)
                )),
                None => text.push_str(" · Blocked by wall"),
                _ => {}
            }
            connections.push(text);
        }
    }
    let target = Target::Tile(id);
    let mut action = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        if start_button(ui, session, target) {
            action = Some(Action::SetStart);
        }
        let mut checked = ramps && !steps;
        let reason = tile_blocker(session, target)
            .or_else(|| (!steps && !ramps).then_some("No unambiguous uphill connection."));
        let checkbox =
            egui::Checkbox::new(&mut checked, "Smooth uphill").indeterminate(steps && ramps);
        let field = ui.add_enabled(reason.is_none(), checkbox).on_hover_text(
            "Set all unambiguous uphill connections to Ramps or Steps. Clearance still applies.",
        );
        if let Some(reason) = reason {
            field.on_disabled_hover_text(reason);
        } else if clicked(&field) {
            action = Some(Action::SmoothUphill(checked));
        }
    });
    if !connections.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for connection in connections {
                ui.label(connection);
            }
        });
    }
    match status {
        Off | Inferred => return action,
        NoRise => ui.label("No ramp: no uphill link."),
        MultipleRises => ui.label("No ramp: several rises."),
        Ambiguous => ui.label("No ramp: stacked routes."),
        Junction => ui.label("No ramp: intersecting slopes."),
        TooSteep => ui.label("No ramp: too steep."),
    };
    action
}

#[derive(Clone, Default)]
struct ConnectionWidgets {
    source: Option<(u64, NodeId, Elevation, bool)>,
    pass: u64,
    serial: u64,
}

// Salt the real button IDs with the observed context. A disappearing row, a
// change of selected floor/active elevation, or a lost owner invalidates its
// held press and keyboard/AccessKit focus, even when a later view looks alike.
fn connection_widget_scope(ui: &Ui, source: (u64, NodeId, Elevation, bool)) -> Option<u64> {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx().data_mut(|data| {
        let state = data.get_temp_mut_or_default::<ConnectionWidgets>(egui::Id::new(
            "inspector_connection_widgets",
        ));
        if state.source != Some(source) || pass > state.pass.saturating_add(1) {
            state.serial = state.serial.checked_add(1)?;
        }
        state.source = Some(source);
        state.pass = pass;
        Some(state.serial)
    })
}

// Read the previous layout's actual numeric/Find focus and pending field
// hand-over before workspace clears number_fields and draws the Inspector.
// Keep the whole pass conservative if a field has owned it.
pub(super) fn bind_connection_input(ctx: &egui::Context, editor: &Editor) {
    let blocked = editor.pressed_keys.is_some()
        || editor.opening_keys.is_some()
        || ctx.text_edit_focused()
        || editor
            .number_fields
            .iter()
            .copied()
            .chain([find_id()])
            .any(|id| ctx.memory(|m| m.has_focus(id) || m.had_focus_last_frame(id)));
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|data| {
        data.insert_temp(
            egui::Id::new("inspector_connection_field_owner"),
            (pass, blocked),
        );
    });
}

// A finish edit may not take the same pass as a held/fresh/releasing
// middle pan. For this one authoring action, conservatively refuse a middle
// button anywhere, including a batched press/release or an addressed click
// while a map drag is held. No existing pan ownership is changed.
fn connection_input_allowed(ctx: &egui::Context, editor: &Editor) -> bool {
    let pass = ctx.cumulative_pass_nr();
    let field_clear = ctx.data(|data| {
        data.get_temp::<(u64, bool)>(egui::Id::new("inspector_connection_field_owner"))
            == Some((pass, false))
    });
    field_clear
        && editor.pressed_keys.is_none()
        && editor.opening_keys.is_none()
        && super::blocker_input_allowed(ctx, editor)
        && ctx.input(|input| {
            !input.pointer.middle_down()
                && !input.raw.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::PointerButton {
                            button: egui::PointerButton::Middle,
                            ..
                        }
                    )
                })
        })
}

fn connection_actions(ui: &mut Ui, editor: &Editor, id: NodeId) -> Option<Action> {
    let session = &editor.session;
    let pairs: Vec<_> = Side::ALL
        .into_iter()
        .filter_map(|side| {
            session
                .connection_finish_target(id, side)
                .map(|pair| (side, pair))
        })
        .collect();
    let (_, first) = *pairs.first()?;
    let allowed = ui.is_enabled() && connection_input_allowed(ui.ctx(), editor);
    let serial = connection_widget_scope(ui, (first.view(), id, session.elevation, allowed))?;
    let mut action = None;
    ui.label("Connection finish");
    for (side, pair) in pairs {
        ui.push_id((first.view(), id.0, serial, side.heading().index()), |ui| {
            let suffix = if pair.stored().is_none() {
                " · Default"
            } else {
                ""
            };
            ui.label(format!("{side:?} to #{}{suffix}", pair.to().0));
            ui.horizontal_wrapped(|ui| {
                for (label, finish) in [("Step", Finish::Step), ("Ramp", Finish::Ramp)] {
                    let selected = pair.stored() == Some(finish);
                    let accessible = format!("Set {label} {side:?} to #{}", pair.to().0);
                    let response =
                        ui.add_enabled(allowed && !selected, Button::new(label).selected(selected));
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Button,
                            response.enabled(),
                            selected,
                            &accessible,
                        )
                    });
                    #[cfg(test)]
                    ui.ctx().data_mut(|data| {
                        data.insert_temp(
                            egui::Id::new(("connection_test_widget", &accessible)),
                            response.id,
                        );
                    });
                    let response = response.on_hover_text(format!(
                        "Set {label} on this connection only. Walls and clearance still apply."
                    ));
                    // In contrast to read-only controls, an addressed click
                    // cannot author during someone else's held/releasing
                    // primary gesture. A real press/release here still works.
                    let actual_click = response.clicked_by(egui::PointerButton::Primary);
                    let primary_clear = ui.input(|input| {
                        !input.pointer.primary_down()
                            && primary_events_inside(&input.raw.events, response.interact_rect)
                            && (actual_click
                                || !input.raw.events.iter().any(|event| {
                                    matches!(
                                        event,
                                        egui::Event::PointerButton {
                                            button: egui::PointerButton::Primary,
                                            ..
                                        }
                                    )
                                }))
                    });
                    if allowed && !selected && primary_clear && clicked(&response) {
                        action = Some(Action::ConnectionFinish(pair, finish));
                    }
                }
            });
        });
    }
    action
}

fn start_facing_actions(ui: &mut Ui, session: &Session, id: NodeId) -> Option<Action> {
    let facing = session.map().dungeon().start_facing();
    let reason = tile_blocker(session, Target::Tile(id));
    let mut action = None;
    ui.add_enabled_ui(reason.is_none(), |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                node.set_role(egui::accesskit::Role::Group);
                node.set_label("Start facing");
            });
            for side in Side::ALL {
                let button = ui.selectable_label(facing == Some(side), format!("{side:?}"));
                if reason.is_none() && facing != Some(side) && clicked(&button) {
                    action = Some(Action::StartFacing(side));
                }
            }
        });
    });
    if let Some(reason) = reason {
        ui.label(reason);
    }
    action
}

pub(super) struct TileEdit {
    owner: MapId,
    target: Target,
    action: Action,
}

impl TileEdit {
    pub(super) fn apply(self, ctx: &egui::Context, editor: &mut Editor) {
        apply(ctx, editor, self.owner, self.target, self.action);
    }
}

pub(super) fn inspector(ui: &mut Ui, editor: &Editor, target: Target) -> Option<TileEdit> {
    let session = &editor.session;
    let owner = session.map_id();
    let map = session.map().dungeon();
    let mut action = None;
    ui.scope_builder(target.widget(ui, owner), |ui| {
        ScrollArea::vertical()
            .min_scrolled_height(0.)
            .show(ui, |ui| {
                ui.strong(target.name(map));
                ui.label(target.details(map));
                // Keep the selected object's details in view, then name the cause
                // before coordinates for other objects can push it off screen.
                let problem = editor.canvas.diagnostics.selected();
                if let Some(row) = problem {
                    ui.strong(&row.detail);
                }
                match target {
                    Target::Tile(id) => {
                        action = tile_actions(ui, session, id);
                        let connection = connection_actions(ui, editor, id);
                        if action.is_none() {
                            action = connection;
                        }
                    }
                    Target::Start(id) => action = start_facing_actions(ui, session, id),
                    _ => {}
                }
                if let Some(row) = problem {
                    ui.separator();
                    ui.strong(&row.label);
                    if !row.context.is_empty() {
                        ui.label(&row.context);
                    }
                }
            });
    });
    action.map(|action| TileEdit {
        owner,
        target,
        action,
    })
}

#[test]
fn start_facing_group_is_accessible_without_painting_a_heading() {
    use bdrpg::dungeon::Edit;
    use bdrpg::spatial::{Cell, Elevation};
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;

    fn paints_heading(shape: &egui::Shape) -> bool {
        match shape {
            egui::Shape::Text(text) => {
                matches!(text.galley.job.text.as_str(), "Facing" | "Start facing")
            }
            egui::Shape::Vec(shapes) => shapes.iter().any(paints_heading),
            _ => false,
        }
    }

    let start = NodeId(1);
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(start, Cell::new(0, 0, 0)),
            Edit::SetStart(Some(start)),
        ])
        .unwrap();
    let mut project = bdrpg::project::Project::default();
    project.add_map("Start".into(), map).unwrap();
    let directory = tempfile::tempdir().unwrap();
    project.save(directory.path()).unwrap();
    let mut session = Session::open(directory.path(), None).unwrap();

    for read_only in [false, true] {
        session.elevation = Elevation::from_level(if read_only { 13 } else { 0 });
        let harness = Harness::builder().build_ui(|ui| {
            assert!(start_facing_actions(ui, &session, start).is_none());
        });
        let group = harness.get_by_label("Start facing");
        assert_eq!(group.accesskit_node().role(), egui::accesskit::Role::Group);
        for side in Side::ALL {
            let label = format!("{side:?}");
            let button = group.get_by_label(&label);
            assert_eq!(
                button.accesskit_node().toggled(),
                Some(if side == Side::North {
                    egui::accesskit::Toggled::True
                } else {
                    egui::accesskit::Toggled::False
                })
            );
            assert_eq!(button.accesskit_node().is_disabled(), read_only);
        }
        assert!(!harness
            .output()
            .shapes
            .iter()
            .any(|shape| paints_heading(&shape.shape)));
    }
}

#[test]
fn start_facing_controls_follow_the_editable_elevations() {
    use bdrpg::dungeon::Edit;
    use bdrpg::spatial::{Cell, Elevation};
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;

    const START: NodeId = NodeId(1);
    const RULE: &str = "The active and selected elevations must both be editable";
    for (start_level, active, reason) in [(0, 0, None), (0, -13, Some(RULE)), (13, 0, Some(RULE))] {
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(START, Cell::new(0, 0, start_level)),
                Edit::SetStart(Some(START)),
            ])
            .unwrap();
        let mut project = bdrpg::project::Project::default();
        project.add_map("Start facing".into(), map).unwrap();
        let directory = tempfile::tempdir().unwrap();
        project.save(directory.path()).unwrap();
        let mut session = Session::open(directory.path(), None).unwrap();
        session.elevation = Elevation::from_level(active);
        // Render only the Start-facing widget, without sending input or routing an action.
        let harness = Harness::builder().build_ui(|ui| {
            assert!(start_facing_actions(ui, &session, START).is_none());
        });
        for side in Side::ALL {
            assert_eq!(
                harness
                    .get_by_label(&format!("{side:?}"))
                    .accesskit_node()
                    .is_disabled(),
                reason.is_some()
            );
        }
        if let Some(reason) = reason {
            harness.get_by_label(reason);
        }
    }
}

#[cfg(test)]
impl Inventory {
    pub(super) fn i382_query(&self) -> &str {
        &self.query
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Editor, Keymap};
    use bdrpg::dungeon::{
        Boundary, BoundaryId, BoundaryKind, Edit, Transition, TransitionId, TransitionKind,
    };
    use bdrpg::metrics::Dimensions;
    use bdrpg::project::Project;
    use bdrpg::spatial::{Cell, Elevation, Side};
    use editor_model::Tool;
    use egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;

    fn stacked() -> Dungeon {
        Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    elevation_mm: 500,
                    ..Dimensions::default()
                }),
                Edit::SetExteriorWalls(true),
                Edit::Paint(NodeId(91), Cell::new(5, -4, -2)),
                Edit::Paint(NodeId(8), Cell::new(5, -4, 4)),
                Edit::Paint(NodeId(2), Cell::new(6, -4, -2)),
                Edit::SetBoundary(
                    NodeId(2),
                    Side::West,
                    Boundary {
                        id: BoundaryId(7),
                        kind: BoundaryKind::Door,
                    },
                ),
                Edit::Open(NodeId(91), Side::North),
                Edit::AddTransition(Transition {
                    id: TransitionId(5),
                    from: NodeId(8),
                    to: NodeId(2),
                    kind: TransitionKind::Portal,
                }),
                Edit::AddTransition(Transition {
                    id: TransitionId(3),
                    from: NodeId(2),
                    to: NodeId(8),
                    kind: TransitionKind::Portal,
                }),
                Edit::SetStart(Some(NodeId(91))),
            ])
            .unwrap()
    }

    #[test]
    fn a_negative_inspected_height_keeps_its_exact_custom_dimensions() {
        let cell = Cell {
            x: 5,
            z: -4,
            level: Elevation::from_tenths(-6).unwrap(),
        };
        let map = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    elevation_mm: 251,
                    ..Dimensions::default()
                }),
                Edit::Paint(NodeId(1), cell),
            ])
            .unwrap();
        for (filter, expected) in [
            (Filter::All, "Elev. -0.06 · 1 Tile Space"),
            (Filter::Id(1), "Elev. -0.06 · 1 of 1 Tile Space"),
        ] {
            assert!(matches!(
                &rows(&map, filter)[..],
                [Row::Heading(title), Row::Item(Target::Tile(NodeId(1)))] if title == expected
            ));
        }
        assert_eq!(
            Target::Tile(NodeId(1)).details(&map),
            "Cell (5, -4)\nElevation -0.06 · -0.1506 m"
        );
    }

    #[test]
    fn groups_by_elevation_and_shows_each_authored_side_and_directed_link_once() {
        let map = stacked();
        let items = rows(&map, Filter::All);
        let titles: Vec<_> = items
            .iter()
            .map(|row| match row {
                Row::Heading(title) => title.clone(),
                Row::Item(target) => target.title(&map),
            })
            .collect();
        assert_eq!(
            titles,
            [
                "Elev. -0.2 · 2 Tile Spaces",
                "Tile Space #2   (6, -4)",
                "Tile Space #91   (5, -4)",
                "Elev. 0.4 · 1 Tile Space",
                "Tile Space #8   (5, -4)",
                "Boundaries (2)",
                "Opening #8 · Elev. -0.2",
                "Door #7 · Elev. -0.2",
                "Portals (2)",
                "Portal #3   #2 to #8",
                "Portal #5   #8 to #2",
                "Start · Tile Space #91",
            ]
        );
        let details = |i: usize| {
            let Row::Item(target) = items[i] else {
                panic!("expected an object")
            };
            target.details(&map)
        };
        assert_eq!(details(11), "Cell (5, -4)\nElevation -0.2 · -1 m");
        assert_eq!(
            details(7),
            "Cell (6, -4) · West\nGrid edge (6, -4) to (6, -3)\nElevation -0.2 · -1 m"
        );
        assert_eq!(details(9), "From Tile Space #2 · Cell (6, -4)\nElevation -0.2 · -1 m\nTo Tile Space #8 · Cell (5, -4)\nElevation 0.4 · 2 m");
    }

    #[test]
    fn find_by_id_matches_whole_ids_and_keeps_shared_numbers_apart() {
        for (query, filter) in [
            ("", Filter::All),
            (" # ", Filter::All),
            ("8", Filter::Id(8)),
            (" #8 ", Filter::Id(8)),
            ("# 08", Filter::Id(8)),
            ("8f", Filter::NotANumber),
            ("-8", Filter::NotANumber),
            ("+8", Filter::NotANumber),
            ("8 9", Filter::NotANumber),
            ("99999999999999999999", Filter::Unmatched),
        ] {
            assert_eq!(Filter::parse(query), filter, "{query:?}");
        }
        let map = stacked();
        let titles = |filter| {
            rows(&map, filter)
                .iter()
                .map(|row| match row {
                    Row::Heading(title) => title.clone(),
                    Row::Item(target) => target.title(&map),
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            titles(Filter::Id(8)),
            [
                "Elev. 0.4 · 1 of 1 Tile Space",
                "Tile Space #8   (5, -4)",
                "Boundaries (1 of 2)",
                "Opening #8 · Elev. -0.2",
            ]
        );
        assert_eq!(
            titles(Filter::Id(91)),
            [
                "Elev. -0.2 · 1 of 2 Tile Spaces",
                "Tile Space #91   (5, -4)",
                "Start · Tile Space #91",
            ]
        );
        // A link matches its own ID, not the Tile Spaces it joins or a cell coordinate.
        assert_eq!(
            titles(Filter::Id(5)),
            ["Portals (1 of 2)", "Portal #5   #8 to #2"]
        );
        assert_eq!(
            titles(Filter::Id(2)),
            ["Elev. -0.2 · 1 of 2 Tile Spaces", "Tile Space #2   (6, -4)"]
        );
        for filter in [Filter::Id(4), Filter::NotANumber, Filter::Unmatched] {
            assert!(titles(filter).is_empty(), "{filter:?}");
        }
    }

    /// Sends each character the way a keyboard does: a key press, its text, then the release.
    fn type_keys(h: &mut Harness<'_, Editor>, text: &str) {
        for c in text.chars() {
            let key = egui::Key::from_name(&c.to_ascii_uppercase().to_string());
            let event = |pressed| {
                key.map(|key| egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                })
            };
            h.event(event(true).unwrap_or(egui::Event::Text(String::new())));
            h.event(egui::Event::Text(c.to_string()));
            if let Some(release) = event(false) {
                h.event(release);
            }
            h.run();
        }
    }

    fn find(h: &Harness<'_, Editor>) -> String {
        h.get_by_role(Role::TextInput).value().unwrap_or_default()
    }

    fn shown(h: &Harness<'_, Editor>, label: &str) -> bool {
        h.query_by_label(label).is_some()
    }

    /// An Outliner row. The Preview can show the same words as a plain label.
    fn listed(h: &Harness<'_, Editor>, title: &str) -> bool {
        h.query_by_role_and_label(Role::Button, title).is_some()
    }

    // Harness::event runs a pass per event. The native adapter queues all
    // pointer messages, then each character's text, key press and release.
    fn batch(h: &mut Harness<'_, Editor>, events: impl IntoIterator<Item = egui::Event>) {
        h.input_mut().events.extend(events);
        h.run();
    }

    fn click_events(pos: egui::Pos2, button: egui::PointerButton) -> [egui::Event; 3] {
        let event = |pressed| egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        [egui::Event::PointerMoved(pos), event(true), event(false)]
    }

    fn key_events(key: egui::Key, text: &str) -> [egui::Event; 3] {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        [egui::Event::Text(text.into()), event(true), event(false)]
    }

    fn find_fixture() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(1, 0, 0)),
                Edit::Paint(NodeId(8), Cell::new(2, 0, 0)),
                Edit::Paint(NodeId(12), Cell::new(3, 0, 0)),
                Edit::Paint(NodeId(21), Cell::new(4, 0, 0)),
                Edit::SetStart(Some(NodeId(1))),
            ])
            .unwrap();
        let mut project = Project::default();
        project.add_map("Archive".into(), map.clone()).unwrap();
        project.add_map("Garden".into(), map).unwrap();
        project.save(root.path()).unwrap();
        root
    }

    #[test]
    fn find_press_owns_typing_in_the_same_pass() {
        use egui::{Event, Key, PointerButton::Primary};
        let root = find_fixture();
        let path = root.path().join("project.json");
        let saved = std::fs::read(&path).unwrap();
        let config = tempfile::tempdir().unwrap();
        let bindings = config.path().join("shortcuts.conf");
        std::fs::write(&bindings, "Wall=1\n").unwrap();
        for scale in [1., 1.5] {
            for (key, text, rebind, release) in [
                (Key::Num1, "1", false, true),
                (Key::W, "w", false, true),
                (Key::Num1, "1", true, true),
                (Key::W, "w", false, false),
                (Key::Num1, "1", false, false),
                (Key::Num1, "1", true, false),
            ] {
                let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
                h.state_mut().keymap.plain_brush_letters();
                if rebind {
                    h.state_mut().keymap = Keymap::from_path(Ok(bindings.clone()), root.path());
                    assert_eq!(
                        h.state()
                            .keymap
                            .hint(crate::shortcuts::Action::Brush(Tool::Wall)),
                        "1"
                    );
                }
                h.get_by_label("Tile Space #2   (1, 0)").click();
                h.run();
                let field = h.get_by_role(Role::TextInput).rect().center();
                batch(&mut h, [Event::PointerMoved(field)]);
                assert!(!h.ctx.egui_wants_keyboard_input());
                let [moved, down, up] = click_events(field, Primary);
                let mut events = vec![moved, down];
                if release {
                    events.push(up.clone());
                }
                let events = events.into_iter().chain(key_events(key, text));
                let expected = if key == Key::Num1 {
                    h.input_mut().events.extend(events);
                    h.step();
                    let later = (!release).then_some(up).into_iter();
                    batch(&mut h, later.chain(key_events(Key::Num2, "2")));
                    "12"
                } else {
                    batch(&mut h, events);
                    text
                };
                assert_eq!(
                    find(&h),
                    expected,
                    "{scale}×, {key:?}, rebound: {rebind}, released: {release}"
                );
                assert!(h.ctx.text_edit_focused());
                assert_eq!(current(&h), Some(Target::Tile(NodeId(2))));
                let state = h.state();
                assert_eq!(state.session.tool, Tool::Floor);
                assert!(state.canvas.inspection.picking() && !state.canvas.palette_open());
                assert_eq!(state.session.revision(), 0);
                assert!(!state.session.unsaved());
                assert_eq!(state.session.map().dungeon().start(), Some(NodeId(1)));
                let expected = if key == Key::Num1 {
                    assert!(listed(&h, "Tile Space #12   (3, 0)"));
                    assert!(!listed(&h, "Tile Space #21   (4, 0)"));
                    Filter::Id(12)
                } else {
                    Filter::NotANumber
                };
                assert_eq!(state.inventory.as_ref().unwrap().filter, expected);
            }
        }
        assert_eq!(std::fs::read(path).unwrap(), saved);
    }

    #[test]
    fn find_keeps_both_digits_when_a_double_click_spans_input_batches() {
        use egui::{Key, PointerButton::Primary};
        let root = find_fixture();
        let config = tempfile::tempdir().unwrap();
        let bindings = config.path().join("shortcuts.conf");
        std::fs::write(&bindings, "Wall=1\n").unwrap();
        for scale in [1., 1.5] {
            for shape in ["complete", "held", "repaint", "release with 2"] {
                let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
                if shape == "release with 2" {
                    h.state_mut().keymap = Keymap::from_path(Ok(bindings.clone()), root.path());
                }
                h.get_by_label("Tile Space #2   (1, 0)").click();
                h.run();
                let field = h.get_by_role(Role::TextInput).rect().center();
                let [moved, down, up] = click_events(field, Primary);
                let time = h.ctx.input(|i| i.time) + 1.;
                h.input_mut().time = Some(time);
                h.input_mut().events.extend([moved, down.clone()]);
                h.step();

                h.input_mut().time = Some(time + 0.115);
                h.input_mut().events.extend([up.clone(), down]);
                if shape == "complete" {
                    h.input_mut().events.push(up.clone());
                }
                h.input_mut().events.extend(key_events(Key::Num1, "1"));
                h.step();
                if matches!(shape, "repaint" | "release with 2") {
                    h.input_mut().time = Some(time + 0.140);
                    h.step();
                    assert_eq!(find(&h), "1");
                }
                h.input_mut().time = Some(time + 0.190);
                if shape != "complete" {
                    h.input_mut().events.push(up);
                }
                if shape != "release with 2" {
                    h.step();
                    assert_eq!(find(&h), "1", "{scale}× {shape}");
                }
                batch(&mut h, key_events(Key::Num2, "2"));
                assert_eq!(find(&h), "12", "{scale}× {shape}");
                assert!(listed(&h, "Tile Space #12   (3, 0)"));
                assert!(!listed(&h, "Tile Space #21   (4, 0)"));
                assert_eq!(current(&h), Some(Target::Tile(NodeId(2))));
                assert_eq!(h.state().session.tool, Tool::Floor);
                assert!(h.state().canvas.inspection.picking());
                assert_eq!(h.state().session.revision(), 0);
            }
        }
    }

    #[test]
    fn find_finishes_typing_before_the_next_click() {
        use egui::{Key, PointerButton::Primary};
        let root = find_fixture();
        for scale in [1., 1.5] {
            for fallback in [false, true] {
                let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
                h.get_by_label("Tile Space #2   (1, 0)").click();
                h.run();
                if fallback {
                    h.ctx.options_mut(|o| o.max_passes = 1.try_into().unwrap());
                }
                let field = h.get_by_role(Role::TextInput).rect().center();
                h.input_mut().events.extend(
                    click_events(field, Primary)
                        .into_iter()
                        .chain(key_events(Key::Num1, "1")),
                );
                h.step();
                let next = if fallback {
                    assert!(h.ctx.has_requested_repaint());
                    h.get_by_label("Open map 1 · Archive").rect().center()
                } else {
                    assert_eq!(find(&h), "1");
                    let rect = h.get_by_role(Role::TextInput).rect();
                    assert!(h.output().shapes.iter().any(|shape| {
                        matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == "1"
                            && rect.contains_rect(text.visual_bounding_rect()))
                    }), "the field still paints its hint instead of the first digit");
                    h.get_by_role_and_label(Role::Button, "Tile Space #1   (0, 0)")
                        .rect()
                        .center()
                };
                batch(&mut h, click_events(next, Primary));
                assert_eq!(find(&h), "1");
                assert_eq!(
                    current(&h),
                    Some(Target::Tile(NodeId(if fallback { 2 } else { 1 })))
                );
                assert!(!h.ctx.text_edit_focused());
                assert_eq!(h.state().session.revision(), 0);
            }
        }
    }

    #[test]
    fn find_undo_restores_a_cleared_query_but_not_one_from_another_outliner() {
        use egui::{Key, Modifiers, PointerButton::Primary};
        let root = find_fixture();
        for scale in [1., 1.5] {
            for change in ["map", "reopen", "clear"] {
                let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
                h.state_mut().open_from_list(MapId(2));
                h.state_mut().open_from_list(MapId(1));
                h.run();
                let field = h.get_by_role(Role::TextInput).rect().center();
                batch(&mut h, click_events(field, Primary));
                type_keys(&mut h, "12");
                h.input_mut().time = Some(h.ctx.input(|i| i.time) + 2.);
                h.step();
                assert_eq!(find(&h), "12");
                match change {
                    "map" => h.get_by_label("2 · Garden").click(),
                    "reopen" => {
                        h.get_by_label("Map List").click();
                        h.run();
                        h.get_by_label("Outliner").click();
                    }
                    _ => h
                        .get_all_by_role_and_label(Role::Button, "×")
                        .find(|r| r.rect().y_range().contains(field.y))
                        .unwrap()
                        .click(),
                }
                h.run();
                assert_eq!(find(&h), "");
                batch(&mut h, click_events(field, Primary));
                assert!(h.ctx.text_edit_focused());
                batch(
                    &mut h,
                    [true, false].map(|pressed| egui::Event::Key {
                        key: Key::Z,
                        physical_key: Some(Key::Z),
                        pressed,
                        repeat: false,
                        modifiers: Modifiers::CTRL | Modifiers::COMMAND,
                    }),
                );
                assert_eq!(
                    find(&h),
                    if change == "clear" { "12" } else { "" },
                    "{scale}× {change}"
                );
                assert_eq!(h.state().session.revision(), 0);
            }
        }
    }

    #[test]
    fn find_refocus_places_the_caret_before_replaying_ordered_text() {
        use egui::{Event, Key, Modifiers, PointerButton::Primary};
        let root = find_fixture();
        for scale in [1., 1.5] {
            let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
            h.state_mut().keymap.plain_brush_letters();
            let field = h.get_by_role(Role::TextInput).rect();
            let caption = h.get_by_label("Open map 1 · Archive").rect().center();
            click_at(&mut h, field.center());
            type_keys(&mut h, "12");
            click_at(&mut h, caption);
            assert!(!h.ctx.egui_wants_keyboard_input());
            let before_text = egui::pos2(field.left() + 2., field.center().y);
            let mut altgr = key_events(Key::A, "ą");
            for event in &mut altgr {
                if let Event::Key { modifiers, .. } = event {
                    *modifiers = Modifiers::CTRL | Modifiers::ALT | Modifiers::COMMAND;
                }
            }
            h.input_mut()
                .events
                .extend(click_events(before_text, Primary).into_iter().chain(altgr));
            h.step();
            // No idle frame separates the two bursts of typing.
            batch(&mut h, key_events(Key::W, "w"));
            assert_eq!(find(&h), "ąw12", "{scale}×");
            assert_eq!(h.state().session.tool, Tool::Floor);
            assert!(h.state().canvas.inspection.picking());
        }
    }

    #[test]
    fn find_owns_quick_clicks_and_exposed_clicks_that_close_a_context_menu() {
        use egui::{Key, PointerButton::Primary, Popup};
        let root = find_fixture();
        for scale in [1., 1.5] {
            for menu in [false, true] {
                let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
                h.state_mut().keymap.plain_brush_letters();
                if menu {
                    h.get_by_label("Tile Space #2   (1, 0)").click_secondary();
                    h.run();
                    assert!(Popup::is_any_open(&h.ctx));
                }
                let field = h.get_by_role(Role::TextInput).rect().center();
                let mut events = click_events(field, Primary).to_vec();
                if !menu {
                    events.extend(click_events(field, Primary));
                }
                batch(&mut h, events.into_iter().chain(key_events(Key::W, "w")));
                assert_eq!(find(&h), "w", "{scale}×, menu: {menu}");
                assert_eq!(h.state().session.tool, Tool::Floor);
                assert!(h.state().canvas.inspection.picking());
                assert_eq!(h.state().session.revision(), 0);
            }
        }
    }

    #[test]
    fn find_never_replays_into_another_control_or_map() {
        use egui::{Key, PointerButton::Primary};
        let root = find_fixture();
        for scale in [1., 1.5] {
            for tab in [false, true] {
                let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
                h.state_mut().keymap.plain_brush_letters();
                h.state_mut().open_from_list(MapId(2));
                h.state_mut().open_from_list(MapId(1));
                h.run();
                let field = h.get_by_role(Role::TextInput).rect().center();
                let other = h
                    .get_by_label(if tab { "2 · Garden" } else { "Map List" })
                    .rect()
                    .center();
                h.input_mut().events.extend(
                    click_events(field, Primary)
                        .into_iter()
                        .chain(key_events(Key::W, "w")),
                );
                h.step();
                // Change control in the very next raw input.
                batch(&mut h, click_events(other, Primary));
                if tab {
                    assert_eq!(h.state().session.map_id(), MapId(2));
                    assert_eq!(find(&h), "");
                } else {
                    assert!(h.state().inventory.is_none());
                    h.get_by_label("Outliner").click();
                    h.run();
                    assert_eq!(find(&h), "");
                }
                assert_eq!(h.state().session.tool, Tool::Floor);
                assert_eq!(h.state().session.revision(), 0);
            }
        }
    }

    #[test]
    fn find_refuses_a_paste_that_would_search_a_different_id_after_truncation() {
        let root = find_fixture();
        for scale in [1., 1.5] {
            let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
            h.get_by_role(Role::TextInput).click();
            h.run();
            batch(
                &mut h,
                [egui::Event::Paste("0000000000000000000000089".into())],
            );
            assert!(shown(&h, "Enter an ID in 24 characters or fewer."));
            assert!(!listed(&h, "Tile Space #8   (2, 0)"));
            assert_eq!(h.state().session.revision(), 0);
        }
    }

    #[test]
    fn find_does_not_steal_shortcuts_from_other_targets_or_before_its_press() {
        use egui::{
            Event, Key,
            PointerButton::{Primary, Secondary},
        };
        let root = find_fixture();
        for scale in [1., 1.5] {
            for case in [
                "hover",
                "clear",
                "secondary",
                "late hover",
                "earlier key",
                "collapsed",
            ] {
                let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
                h.state_mut().keymap.plain_brush_letters();
                let field = h.get_by_role(Role::TextInput).rect().center();
                let caption = h.get_by_label("Open map 1 · Archive").rect().center();
                let mut events = match case {
                    "clear" => {
                        click_at(&mut h, field);
                        type_keys(&mut h, "1");
                        click_at(&mut h, caption);
                        assert_eq!(find(&h), "1");
                        let clear = h.get_by_role_and_label(Role::Button, "×").rect().center();
                        click_events(clear, Primary).to_vec()
                    }
                    "secondary" => click_events(field, Secondary).to_vec(),
                    "late hover" => click_events(caption, Primary)
                        .into_iter()
                        .chain([Event::PointerMoved(field)])
                        .collect(),
                    "collapsed" => {
                        // Last pass still contains the field's old hit rectangle.
                        h.state_mut().left_open = false;
                        click_events(field, Primary).to_vec()
                    }
                    _ => vec![Event::PointerMoved(field)],
                };
                assert!(!h.ctx.egui_wants_keyboard_input(), "{case} at {scale}×");
                events.extend(key_events(Key::W, "w"));
                if case == "earlier key" {
                    events.extend(click_events(field, Primary));
                }
                batch(&mut h, events);
                let state = h.state();
                assert_eq!(state.session.tool, Tool::Wall, "{case} at {scale}×");
                assert!(!state.canvas.inspection.picking(), "{case} at {scale}×");
                assert_eq!(
                    state.inventory.as_ref().unwrap().query,
                    "",
                    "{case} at {scale}×"
                );
                assert_eq!(state.session.revision(), 0);
            }
        }
    }

    #[test]
    fn typing_an_id_filters_the_rows_and_never_moves_the_selection_or_runs_a_shortcut() {
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        project.add_map("Abbey".into(), stacked()).unwrap();
        project.save(root.path()).unwrap();
        let tile = Target::Tile(NodeId(2));
        let opening = "Opening #8 · Elev. -0.2";
        let hidden = "Tile Space #2 stays selected but is hidden.";
        for scale in [1., 1.5] {
            let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
            h.get_by_label("Tile Space #2   (6, -4)").click();
            h.run();
            assert_eq!(current(&h), Some(tile));
            let tool = h.state().session.tool;
            let panel = inspector_rect(&h);
            h.get_by_role(Role::TextInput).click();
            h.run();
            let unchanged = |h: &Harness<'_, Editor>| {
                assert_eq!(current(h), Some(tile), "{}×", h.ctx.pixels_per_point());
                assert_details_visible(h, tile, panel);
                let state = h.state();
                assert!(state.canvas.inspection.picking() && !state.canvas.palette_open());
                assert_eq!(state.session.tool, tool);
                assert_eq!(state.session.elevation, Elevation::from_level(-2));
                assert_eq!(state.session.revision(), 0);
            };

            type_keys(&mut h, "#8");
            assert_eq!(find(&h), "#8");
            let found = "2 rows have ID 8. Tile Space #2 stays selected but is hidden.";
            for label in ["Tile Space #8   (5, -4)", opening, found] {
                assert!(shown(&h, label) || listed(&h, label), "{label} at {scale}×");
            }
            assert!(!listed(&h, "Tile Space #2   (6, -4)"));
            assert!(!shown(&h, "Portal #3   #2 to #8"));
            unchanged(&h);

            // F, W and P are shortcuts on the canvas. In the field they are text.
            type_keys(&mut h, "fwp");
            assert_eq!(find(&h), "#8fwp");
            assert!(shown(
                &h,
                &format!("IDs are numbers. Type one, such as 12. {hidden}")
            ));
            assert!(!listed(&h, opening));
            unchanged(&h);

            for _ in 0..3 {
                h.key_press(egui::Key::Backspace);
                h.run();
            }
            type_keys(&mut h, "4");
            assert!(shown(&h, &format!("No Outliner row has ID 84. {hidden}")));
            unchanged(&h);

            h.get_by_role_and_label(Role::Button, "×").click();
            h.run();
            assert_eq!(find(&h), "");
            let row = h.get_by_role_and_label(Role::Button, "Tile Space #2   (6, -4)");
            assert_eq!(
                row.accesskit_node().toggled(),
                Some(egui::accesskit::Toggled::True)
            );
            assert!(shown(&h, "Elev. -0.2 · 2 Tile Spaces") && listed(&h, opening));
            assert!(h.query_by_label_contains("ID").is_none());
            unchanged(&h);

            // A filtered row still selects like any other, and edits keep the filter.
            h.get_by_role(Role::TextInput).click();
            h.run();
            type_keys(&mut h, "8");
            // The short panel can need a scroll to reach the last match.
            h.get_by_label(opening).scroll_to_me();
            h.run();
            h.get_by_label(opening).click();
            h.run();
            let edge = Cell::new(5, -4, -2).edge(Side::North);
            assert_eq!(current(&h), Some(Target::Boundary(edge, BoundaryId(8))));
            assert!(h.state_mut().session.set_start(NodeId(8)).unwrap());
            h.run();
            assert!(listed(&h, "Start · Tile Space #8") && shown(&h, "3 rows have ID 8."));
            assert!(!listed(&h, "Start · Tile Space #91"));
            assert_eq!(find(&h), "8");

            h.get_by_label("Map List").click();
            h.run();
            h.get_by_label("Outliner").click();
            h.run();
            // The Outliner opens unfiltered again, on the selected row.
            assert_eq!(find(&h), "");
            assert!(shown(&h, "Boundaries (2)") && listed(&h, opening));
            assert!(h.query_by_label_contains("ID").is_none());
        }
    }

    #[test]
    fn clearing_the_search_brings_a_selection_far_down_the_list_back_into_view() {
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        let edits: Vec<_> = (0..512)
            .map(|i| Edit::Paint(NodeId(i as u64 + 1), Cell::new(i % 32, i / 32, 0)))
            .collect();
        let owner = project
            .add_map("Hall".into(), Dungeon::default().edited(&edits).unwrap())
            .unwrap();
        project.save(root.path()).unwrap();
        let row = "Tile Space #400   (15, 12)";
        for scale in [1., 1.5] {
            let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
            let inspection = &mut h.state_mut().canvas.inspection;
            inspection.select(owner, Target::Tile(NodeId(400)));
            inspection.reveal = true;
            h.run();
            assert!(listed(&h, row), "{scale}×");
            h.get_by_role(Role::TextInput).click();
            h.run();
            type_keys(&mut h, "7");
            assert!(listed(&h, "Tile Space #7   (6, 0)") && !listed(&h, row));
            h.get_by_role_and_label(Role::Button, "×").click();
            h.run();
            assert_eq!(find(&h), "");
            assert!(!listed(&h, "Tile Space #7   (6, 0)"), "{scale}×");
            let selected = h.get_by_role_and_label(Role::Button, row);
            assert_eq!(
                selected.accesskit_node().toggled(),
                Some(egui::accesskit::Toggled::True)
            );
            assert!(selected.rect().bottom() < h.get_by_label("Brushes").rect().top());
            assert_eq!(current(&h), Some(Target::Tile(NodeId(400))));
        }
    }

    fn panel(session: Session) -> Harness<'static, Editor> {
        let editor = Editor::new(session, Keymap::for_capture(), None, None);
        let mut panel = Harness::builder()
            .with_size(egui::vec2(230., 200.))
            .build_ui_state(
                |ui, editor| super::super::project_panel(ui, editor, &mut false),
                editor,
            );
        panel.run();
        panel
    }

    #[test]
    fn browsing_the_open_map_preserves_the_map_list_brush_and_project() {
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        let first = project.add_map("Abbey".into(), stacked()).unwrap();
        let second = project.add_map("Cellars".into(), stacked()).unwrap();
        project.save(root.path()).unwrap();
        let mut panel = panel(Session::open(root.path(), None).unwrap());
        panel.get_by_label("2  Cellars").click();
        panel.run();
        panel.state_mut().session.tool = Tool::Door;
        panel.state_mut().session.elevation = Elevation::from_level(-3);
        panel.get_by_label("Outliner").click();
        panel.run();
        assert!(panel.query_by_value("Open map 1 · Abbey").is_some());
        assert!(panel.query_by_label("Tile Space #91   (5, -4)").is_some());
        assert!(panel
            .get_by_role_and_label(Role::Button, "+")
            .accesskit_node()
            .is_disabled());
        panel.get_by_label("Tile Space #2   (6, -4)").click();
        panel.run();
        assert_eq!(current(&panel), Some(Target::Tile(NodeId(2))));
        panel.get_by_label("Map List").click();
        panel.run();
        let editor = panel.state();
        assert_eq!(editor.selected, second);
        assert_eq!(editor.session.map_id(), first);
        assert_eq!(editor.session.tool, Tool::Door);
        assert_eq!(editor.session.elevation, Elevation::from_level(-3));
        assert_eq!(editor.session.map().dungeon(), &stacked());
        assert_eq!(editor.session.revision(), 0);
        assert!(
            !editor.session.unsaved() && !editor.session.can_undo() && !editor.session.can_redo()
        );
        assert!(panel.state_mut().session.open_map(second));
        panel.get_by_label("Outliner").click();
        panel.run();
        assert_eq!(current(&panel), None);
        panel.get_by_label("Tile Space #91   (5, -4)").click();
        panel.run();
        assert_eq!(current(&panel), Some(Target::Tile(NodeId(91))));
        panel.get_by_label("Map List").click();
        panel.run();
        assert!(panel.state_mut().session.open_map(first));
        panel.get_by_label("Outliner").click();
        panel.run();
        assert_eq!(current(&panel), Some(Target::Tile(NodeId(2))));
        panel.get_by_label("Map List").click();
        panel.run();
        panel.get_by_label("+").click();
        panel.run();
        assert!(panel.state().renaming.is_some());
        assert!(panel
            .get_by_label("Outliner")
            .accesskit_node()
            .is_disabled());
    }

    #[test]
    fn refreshes_on_edits_undo_redo_and_same_numbered_maps_in_a_new_project() {
        let root = tempfile::tempdir().unwrap();
        let mut panel = panel(Session::create(root.path()).unwrap());
        panel.get_by_label("Outliner").click();
        panel.run();
        assert!(panel.query_by_value("No Tile Spaces.").is_some());
        let session = &mut panel.state_mut().session;
        session.begin_stroke((3.5, 2.5));
        assert!(session.finish_stroke().unwrap());
        panel.run();
        let tile = "Tile Space #1   (3, 2)";
        panel.get_by_label(tile).click();
        panel.run();
        assert_eq!(current(&panel), Some(Target::Tile(NodeId(1))));
        crate::shortcuts::Action::Undo.run(panel.state_mut());
        panel.run();
        assert!(panel.query_by_label(tile).is_none());
        assert!(panel.state_mut().session.redo());
        panel.run();
        assert!(panel.query_by_label(tile).is_some());
        assert_eq!(current(&panel), None);
        panel.get_by_label(tile).click();
        panel.run();
        assert!(current(&panel).is_some());
        panel.run();
        let replacement = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        project.add_map("New".into(), stacked()).unwrap();
        project.save(replacement.path()).unwrap();
        panel
            .state_mut()
            .replace_session(Session::open(replacement.path(), None).unwrap());
        panel.run();
        assert!(panel.state().inventory.is_none());
        assert_eq!(current(&panel), None);
        panel.get_by_label("Outliner").click();
        panel.run();
        assert!(panel.query_by_label("Tile Space #2   (6, -4)").is_some());
    }

    fn workspace(session: Session, scale: f32) -> Harness<'static, Editor> {
        let editor = Editor::new(session, Keymap::for_capture(), None, None);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1366., 768.) / scale)
            .with_pixels_per_point(scale)
            .build_ui_state(
                |ui, editor| {
                    crate::shortcuts::route(ui.ctx(), editor);
                    super::super::show(ui, editor);
                },
                editor,
            );
        h.run();
        h.get_by_label("Outliner").click();
        h.run();
        assert!(h.state().canvas.inspection.picking());
        h
    }

    fn custom_outliner_map(with_floor: bool, other: bool) -> Dungeon {
        use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
        let surface = Surface {
            min: if other { [-13, 1] } else { [22, -9] },
            max: if other { [-5, 9] } else { [30, -1] },
            level: Elevation::from_level(7),
        };
        let mut edits = vec![
            Edit::Layout(LayoutEdit::AddSurface(SurfaceId(7), surface)),
            Edit::Layout(LayoutEdit::AddSurface(
                SurfaceId(9),
                Surface {
                    level: Elevation::from_level(20),
                    ..surface
                },
            )),
        ];
        if with_floor {
            edits.extend([
                Edit::Paint(NodeId(7), Cell::new(0, 0, 0)),
                Edit::SetBoundary(
                    NodeId(7),
                    Side::North,
                    Boundary {
                        id: BoundaryId(7),
                        kind: BoundaryKind::Wall,
                    },
                ),
            ]);
        }
        Dungeon::default().edited(&edits).unwrap()
    }

    /// Exercise the actual virtualized list, not just the filtered row vector.
    fn reveal_surface_row(h: &mut Harness<'_, Editor>, title: &str) {
        for _ in 0..6 {
            if listed(h, title) {
                h.get_by_role_and_label(Role::Button, title).scroll_to_me();
                h.run();
                return;
            }
            let panel = egui::containers::panel::PanelState::load(&h.ctx, egui::Id::new("project"))
                .unwrap()
                .outer_rect;
            h.input_mut().events.extend([
                egui::Event::PointerMoved(panel.center_bottom() - egui::vec2(0., 8.)),
                egui::Event::MouseWheel {
                    phase: egui::TouchPhase::Move,
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0., -120.),
                    modifiers: egui::Modifiers::NONE,
                },
            ]);
            h.run_steps(10);
        }
        panic!("surface row {title} was not reachable");
    }

    #[test]
    fn custom_surface_outliner_find_select_and_frame_preserve_copy_and_history() {
        use bdrpg::layout::SurfaceId;
        use editor_model::{CellRect, Levels, Selection};
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        project
            .add_map("Surfaces".into(), custom_outliner_map(true, false))
            .unwrap();
        project.save(root.path()).unwrap();
        let saved = std::fs::read(root.path().join("project.json")).unwrap();
        let floor = Target::Tile(NodeId(7));
        let lower = Target::CustomSurface(SurfaceId(7));
        let upper = Target::CustomSurface(SurfaceId(9));
        for scale in [1., 1.5] {
            let mut session = Session::open(root.path(), None).unwrap();
            session.elevation = Elevation::from_level(0);
            assert!(session.copy(&Selection {
                area: CellRect::spanning((0, 0), (0, 0)),
                levels: Levels::Active,
                filter: editor_model::Filter::default(),
            }));
            assert!(session.rotate_clipboard());
            let copy = session.clipboard().unwrap().clone();
            let orientation = session.orientation();
            for at in [(2.5, 0.5), (3.5, 0.5)] {
                session.begin_stroke(at);
                assert!(session.finish_stroke().unwrap());
            }
            let after_redo = session.map().dungeon().clone();
            assert!(session.undo());
            let before = session.map().dungeon().clone();
            let revision = session.revision();
            let depth = session.map().retained_undo_depth();
            session.tool = Tool::Door;
            session.elevation = Elevation::from_level(-3);
            let mut h = workspace(session, scale);
            let check = |h: &Harness<'_, Editor>| {
                let state = h.state();
                assert_eq!(state.session.map().dungeon(), &before);
                assert_eq!(state.session.revision(), revision);
                assert_eq!(state.session.map().retained_undo_depth(), depth);
                assert!(
                    state.session.unsaved() && state.session.can_undo() && state.session.can_redo()
                );
                assert_eq!(state.session.clipboard(), Some(&copy));
                assert_eq!(state.session.orientation(), orientation);
                assert_eq!(state.session.tool, Tool::Door);
                assert_eq!(state.session.elevation, Elevation::from_level(-3));
                assert!(state.canvas.inspection.picking() && !state.canvas.palette_open());
                assert!(state.session.stroke().is_none());
            };

            // Filter to the shared numeric ID; the row values, widget roles and
            // typed selection are distinct even when the same number is present.
            h.get_by_role(Role::TextInput).click();
            h.run();
            type_keys(&mut h, "7");
            assert_eq!(find(&h), "7");
            assert!(shown(&h, "3 rows have ID 7."));
            h.get_by_role_and_label(Role::Button, "Tile Space #7   (0, 0)")
                .click();
            h.run();
            assert_eq!(current(&h), Some(floor));
            let row = "Custom surface #7 · Elev. 0.7";
            reveal_surface_row(&mut h, row);
            h.get_by_role_and_label(Role::Button, row).click();
            h.run();
            assert_eq!(current(&h), Some(lower));
            assert_eq!(
                h.get_by_role_and_label(Role::Button, row)
                    .accesskit_node()
                    .toggled(),
                Some(egui::accesskit::Toggled::True)
            );
            assert_details_visible(&h, lower, inspector_rect(&h));
            assert!(!shown(&h, "Set start here"));
            check(&h);

            h.get_by_role_and_label(Role::Button, row).click_secondary();
            h.run();
            assert!(!shown(&h, "Set start here"));
            h.get_by_label("Frame selection").click();
            h.run();
            let (frame, view) = h.state().canvas.drawn.unwrap();
            let bounds = egui::Rect::from_min_max(egui::pos2(5.5, -2.25), egui::pos2(7.5, -0.25));
            assert_eq!(view.center, bounds.center().to_vec2());
            for corner in [bounds.min, bounds.max] {
                assert!(frame.contains(view.to_screen(frame, corner)));
            }
            assert_eq!(current(&h), Some(lower));
            check(&h);

            h.get_by_role_and_label(Role::Button, "×").click();
            h.run();
            h.get_by_role(Role::TextInput).click();
            h.run();
            type_keys(&mut h, "9");
            assert!(shown(
                &h,
                "1 row has ID 9. Custom surface #7 stays selected but is hidden."
            ));
            assert_eq!(current(&h), Some(lower));
            assert!(!listed(&h, row));
            let upper_row = "Custom surface #9 · Elev. 2";
            reveal_surface_row(&mut h, upper_row);
            h.get_by_role_and_label(Role::Button, upper_row).focus();
            h.run();
            h.key_press(egui::Key::Enter);
            h.run();
            assert_eq!(current(&h), Some(upper));
            assert_details_visible(&h, upper, inspector_rect(&h));
            check(&h);

            // Replaying an unrelated model transaction must keep this exact
            // surface, its active filter and the pre-existing clipboard.
            assert!(h.state_mut().session.redo());
            h.run();
            assert_eq!(h.state().session.map().dungeon(), &after_redo);
            assert_eq!(current(&h), Some(upper));
            assert_eq!(find(&h), "9");
            assert!(h.state_mut().session.undo());
            h.run();
            assert_eq!(current(&h), Some(upper));
            assert_eq!(find(&h), "9");
            check(&h);
            assert_eq!(
                std::fs::read(root.path().join("project.json")).unwrap(),
                saved
            );
        }
    }

    #[test]
    fn custom_surface_only_maps_find_and_frame_without_retargeting_a_stale_id() {
        use bdrpg::layout::SurfaceId;
        use egui::{Key, PointerButton::Primary};
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        let first = project
            .add_map("First".into(), custom_outliner_map(false, false))
            .unwrap();
        let second = project
            .add_map("Second".into(), custom_outliner_map(false, true))
            .unwrap();
        let no_surface = Dungeon::default()
            .edited(&[Edit::Paint(NodeId(7), Cell::new(0, 0, 0))])
            .unwrap();
        let third = project
            .add_map("No surface".into(), no_surface.clone())
            .unwrap();
        project.save(root.path()).unwrap();
        let lower = Target::CustomSurface(SurfaceId(7));
        let upper = Target::CustomSurface(SurfaceId(9));
        let lower_row = "Custom surface #7 · Elev. 0.7";
        let upper_row = "Custom surface #9 · Elev. 2";
        for scale in [1., 1.5] {
            let mut h = workspace(Session::open(root.path(), Some(first)).unwrap(), scale);
            assert!(!shown(&h, "No Tile Spaces."));
            assert!(shown(&h, "Custom surfaces (2)"));
            assert!(h.state().find_shown(&h.ctx));
            let field = h.get_by_role(Role::TextInput).rect().center();
            // First pointer press and typing arrive in the same native-like
            // batch: a surface-only map must have the same Find ownership.
            batch(
                &mut h,
                click_events(field, Primary)
                    .into_iter()
                    .chain(key_events(Key::Num7, "7")),
            );
            h.run();
            assert_eq!(find(&h), "7");
            assert!(shown(&h, "1 row has ID 7."));
            assert!(!listed(&h, upper_row));
            h.get_by_role_and_label(Role::Button, lower_row)
                .click_secondary();
            h.run();
            h.get_by_label("Frame selection").click();
            h.run();
            assert_eq!(current(&h), Some(lower));
            assert_eq!(
                h.state().canvas.drawn.unwrap().1.center,
                egui::vec2(6.5, -1.25)
            );

            h.state_mut().open_from_list(second);
            h.run();
            assert_eq!(current(&h), None);
            assert_eq!(find(&h), "");
            assert!(shown(&h, "Custom surfaces (2)"));
            h.get_by_role_and_label(Role::Button, upper_row)
                .click_secondary();
            h.run();
            h.get_by_label("Frame selection").click();
            h.run();
            assert_eq!(current(&h), Some(upper));
            assert_eq!(
                h.state().canvas.drawn.unwrap().1.center,
                egui::vec2(-2.25, 1.25)
            );
            let ctx = h.ctx.clone();
            let off_center = crate::canvas::View::new(egui::vec2(17., -12.), 31.);
            h.state_mut().canvas.set_view(off_center);
            h.run_steps(2);
            assert!(allowed(&ctx, h.state()));
            let camera = h.state().canvas.drawn.unwrap().1;
            assert_eq!(camera.center, off_center.center);
            assert_eq!(camera.zoom, off_center.zoom);
            apply(&ctx, h.state_mut(), first, lower, Action::Frame);
            h.run();
            assert_eq!(current(&h), Some(upper));
            let unchanged = h.state().canvas.drawn.unwrap().1;
            assert_eq!(unchanged.center, camera.center);
            assert_eq!(unchanged.zoom, camera.zoom);

            // A missing Surface ID cannot turn into a same-numbered floor.
            h.state_mut().open_from_list(third);
            h.run();
            h.get_by_role_and_label(Role::Button, "Tile Space #7   (0, 0)")
                .click();
            h.run();
            h.state_mut().canvas.set_view(off_center);
            h.run_steps(2);
            assert!(allowed(&ctx, h.state()));
            let camera = h.state().canvas.drawn.unwrap().1;
            assert_eq!(camera.center, off_center.center);
            assert_eq!(camera.zoom, off_center.zoom);
            apply(&ctx, h.state_mut(), third, lower, Action::Frame);
            h.run();
            assert_eq!(current(&h), Some(Target::Tile(NodeId(7))));
            let unchanged = h.state().canvas.drawn.unwrap().1;
            assert_eq!(unchanged.center, camera.center);
            assert_eq!(unchanged.zoom, camera.zoom);
            assert_eq!(h.state().session.map().dungeon(), &no_surface);

            h.state_mut().open_from_list(first);
            h.run();
            assert_eq!(current(&h), Some(lower));
            assert_eq!(find(&h), "");
            assert_eq!(
                h.state().session.map().dungeon(),
                &custom_outliner_map(false, false)
            );
            assert_eq!(h.state().session.revision(), 0);
            assert!(
                !h.state().session.unsaved()
                    && !h.state().session.can_undo()
                    && !h.state().session.can_redo()
            );
        }
    }

    fn click_at(h: &mut Harness<'_, Editor>, pos: egui::Pos2) {
        h.hover_at(pos);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run();
    }

    fn current(h: &Harness<'_, Editor>) -> Option<Target> {
        h.state().canvas.inspection.current(&h.state().session)
    }

    fn inspector_rect(h: &Harness<'_, Editor>) -> egui::Rect {
        egui::containers::panel::PanelState::load(&h.ctx, "inspector".into())
            .unwrap()
            .outer_rect
    }

    fn assert_details_visible(h: &Harness<'_, Editor>, target: Target, panel: egui::Rect) {
        assert_eq!(inspector_rect(h).bottom(), panel.bottom());
        let details = target.details(h.state().session.map().dungeon());
        let (text, clip) = h
            .output()
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(t) if t.galley.text() == details => Some((t, shape.clip_rect)),
                _ => None,
            })
            .expect("Inspector details");
        let bounds = text.visual_bounding_rect();
        // Glyphs can snap left by a fraction of a pixel at 1.5×. Keep the vertical clip exact.
        let snap = egui::vec2(1. / h.ctx.pixels_per_point(), 0.);
        assert!(
            !text.galley.elided && clip.expand2(snap).contains_rect(bounds),
            "{target:?} panel {panel:?}, text {bounds:?}, clip {clip:?}, elided {}, {}×",
            text.galley.elided,
            h.ctx.pixels_per_point()
        );
        if matches!(target, Target::Tile(_)) {
            let button = h.get_by_label("Set start here").rect();
            assert!(
                panel.top() <= button.top() && button.bottom() <= panel.bottom(),
                "{target:?} in {panel:?}, button {button:?} at {}",
                h.ctx.pixels_per_point()
            );
        }
    }

    #[test]
    fn map_picks_walk_the_stack_reveal_the_row_and_never_change_the_paint_level() {
        use Target::{Link, Start, Tile};
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        project.add_map("Abbey".into(), stacked()).unwrap();
        project.save(root.path()).unwrap();
        for (scale, resize) in [(1., false), (1.5, false), (1., true), (1.5, true)] {
            let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
            if resize {
                h.set_size(egui::vec2(1280., 720.) / scale);
                h.run();
                let divider = inspector_rect(&h).center_bottom();
                let end = divider + egui::vec2(0., 65.);
                h.hover_at(divider);
                h.drag_at(divider);
                h.hover_at(end);
                h.drop_at(end);
                h.run();
            }
            let panel = inspector_rect(&h);
            let expected = if resize { 215. } else { 150. };
            assert!((panel.height() - expected).abs() <= 1., "{panel:?}");
            let (frame, view) = h.state().canvas.drawn.unwrap();
            let at = frame.center() + (egui::vec2(5.5, -3.5) - view.center) * view.zoom;
            for target in [
                Tile(NodeId(91)),
                Start(NodeId(91)),
                Tile(NodeId(8)),
                Link(TransitionId(3)),
                Link(TransitionId(5)),
                Tile(NodeId(91)),
            ] {
                click_at(&mut h, at);
                assert_eq!(current(&h), Some(target));
                let map = h.state().session.map().dungeon();
                let title = target.title(map);
                let row = h.get_by_role_and_label(Role::Button, &title);
                assert_eq!(
                    row.accesskit_node().toggled(),
                    Some(egui::accesskit::Toggled::True)
                );
                assert_details_visible(&h, target, panel);
            }
            click_at(&mut h, frame.center());
            let edge = Cell::new(6, -4, -2).edge(Side::West);
            let door = Target::Boundary(edge, BoundaryId(7));
            assert_eq!(current(&h), Some(door));
            assert_details_visible(&h, door, panel);
            assert!(h.query_by_label("Set start here").is_none());
            assert_eq!(h.state().session.elevation, Elevation::from_level(-2));
            assert_eq!(h.state().session.revision(), 0);
            assert!(!h.state().session.unsaved());
            h.get_by_label("Map List").click();
            h.run();
            assert_eq!(inspector_rect(&h).bottom(), panel.bottom());
            let label = h.get_by_label("Tile Spaces").rect();
            assert!(
                panel.top() <= label.top() && label.bottom() <= panel.bottom(),
                "{panel:?}, label {label:?}"
            );
            h.get_by_label("Outliner").click();
            h.run();
            assert_details_visible(&h, door, panel);
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
            h.run();
            assert!(!h.state().canvas.inspection.picking());
            let (frame, view) = h.state().canvas.drawn.unwrap();
            click_at(
                &mut h,
                frame.center() + (egui::vec2(7.5, -3.5) - view.center) * view.zoom,
            );
            assert!(h
                .state()
                .session
                .map()
                .dungeon()
                .at(Cell::new(7, -4, -2))
                .is_some());
        }
    }

    #[test]
    fn map_tabs_restore_local_targets_restart_picking_and_drop_the_hidden_index() {
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        for (name, x) in [("Abbey", 5), ("Garden", -4)] {
            let map = Dungeon::default()
                .edited(&[
                    Edit::Paint(NodeId(1), Cell::new(x, 0, 0)),
                    Edit::Paint(NodeId(2), Cell::new(x, 0, 2)),
                ])
                .unwrap();
            project.add_map(name.into(), map).unwrap();
        }
        project.save(root.path()).unwrap();
        let mut h = workspace(Session::open(root.path(), None).unwrap(), 1.5);
        let first = Target::Tile(NodeId(1));
        let second = Target::Tile(NodeId(2));
        h.get_by_label("Tile Space #1   (5, 0)").click();
        h.run();
        assert_eq!(current(&h), Some(first));
        h.get_by_label("Map List").click();
        h.run();
        h.get_by_label("2  Garden").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        h.get_by_label("Outliner").click();
        h.run();
        assert_eq!(current(&h), None);
        let center = h.state().canvas.drawn.unwrap().0.center();
        click_at(&mut h, center);
        assert_eq!(current(&h), Some(first));
        assert_details_visible(&h, first, inspector_rect(&h));
        // A search belongs to the map it was typed on.
        h.get_by_role(Role::TextInput).click();
        h.run();
        type_keys(&mut h, "2");
        assert!(shown(&h, "Elev. 0.2 · 1 of 1 Tile Space"));
        h.get_by_label("1 · Abbey").click();
        h.run();
        assert_eq!(find(&h), "");
        assert!(shown(&h, "Elev. 0 · 1 Tile Space") && shown(&h, "Elev. 0.2 · 1 Tile Space"));
        assert_eq!(current(&h), Some(first));
        assert_details_visible(&h, first, inspector_rect(&h));
        h.get_by_label("2 · Garden").click();
        h.run();
        assert_eq!(find(&h), "");
        assert!(shown(&h, "Elev. 0 · 1 Tile Space"));
        assert_eq!(current(&h), Some(first));
        click_at(&mut h, center);
        assert_eq!(current(&h), Some(first));
        click_at(&mut h, center);
        assert_eq!(current(&h), Some(second));

        h.state_mut().left_open = false;
        h.run();
        assert!(!h.state().inventory.as_ref().unwrap().rows.is_empty());
        h.get_by_label("1 · Abbey").click();
        h.run();
        let index = h.state().inventory.as_ref().unwrap();
        assert!(index.source.is_none() && index.rows.capacity() == 0);
        assert_eq!(current(&h), Some(first));
        h.state_mut().left_open = true;
        h.run();
        h.get_by_label("2 · Garden").click();
        h.run();
        assert_eq!(current(&h), Some(second));
        assert_details_visible(&h, second, inspector_rect(&h));
        assert_eq!(h.state().session.elevation, Elevation::from_level(0));
        assert!(!h.state().session.unsaved());
    }

    #[test]
    fn moving_the_start_clears_its_selection_even_after_undo() {
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        let owner = project.add_map("Abbey".into(), stacked()).unwrap();
        project.save(root.path()).unwrap();
        let mut h = workspace(Session::open(root.path(), None).unwrap(), 1.);
        let old = Target::Start(NodeId(91));
        h.state_mut().canvas.inspection.select(owner, old);
        h.run();
        assert_eq!(current(&h), Some(old));
        assert!(h.state_mut().session.set_start(NodeId(2)).unwrap());
        h.run();
        assert_eq!(current(&h), None);
        assert!(h.state_mut().session.undo());
        h.run();
        assert_eq!(h.state().session.map().dungeon().start(), Some(NodeId(91)));
        assert_eq!(current(&h), None);
    }

    #[test]
    fn both_ends_show_a_saved_ramp_while_a_stack_prevents_editing_it() {
        let root = tempfile::tempdir().unwrap();
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(1, 0, 1)),
                Edit::PaintFinish(NodeId(1), bdrpg::dungeon::Finish::Ramp),
                Edit::Paint(NodeId(3), Cell::new(1, 0, -7)),
            ])
            .unwrap();
        let mut project = Project::default();
        project.add_map("Stack".into(), map).unwrap();
        project.save(root.path()).unwrap();
        let mut session = Session::open(root.path(), None).unwrap();
        for (id, label) in [
            (NodeId(1), "Ramp inactive East to #2 · Stacked floors"),
            (NodeId(2), "Ramp inactive West to #1 · Stacked floors"),
        ] {
            let h = Harness::builder().build_ui(|ui| {
                assert!(tile_actions(ui, &session, id).is_none());
            });
            h.get_by_label(label);
            assert!(h
                .get_by_label("Smooth uphill")
                .accesskit_node()
                .is_disabled());
        }
        session.tool = Tool::Erase;
        session.elevation = Elevation::from_level(-7);
        session.begin_stroke((1.5, 0.5));
        assert!(session.finish_stroke().unwrap());
        assert_eq!(session.compiled().ramps().len(), 1);
        let h = Harness::builder().build_ui(|ui| {
            assert!(tile_actions(ui, &session, NodeId(1)).is_none());
        });
        h.get_by_label("Ramp East to #2");
    }

    fn connection_fixture() -> Dungeon {
        Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(10), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(20), Cell::new(-1, 0, 3)),
                Edit::Paint(NodeId(30), Cell::new(1, 0, 3)),
                Edit::SetFinish(NodeId(10), NodeId(20), Finish::Step),
            ])
            .unwrap()
    }

    fn visible_connection_button(h: &mut Harness<'_, Editor>, label: &str) -> egui::Pos2 {
        h.get_by_label(label).scroll_to_me();
        h.run_steps(3);
        let button = h.get_by_label(label);
        assert!(inspector_rect(h).contains_rect(button.rect()), "{label}");
        button.rect().center()
    }

    fn connection_button_id(h: &Harness<'_, Editor>, label: &str) -> egui::Id {
        let id = h
            .ctx
            .data(|data| {
                data.get_temp::<egui::Id>(egui::Id::new(("connection_test_widget", label)))
            })
            .expect("real connection response recorded");
        assert_eq!(
            h.get_by_label(label).accesskit_node().locate().0,
            id.accesskit_id()
        );
        id
    }

    fn assert_connection_press(h: &Harness<'_, Editor>, id: egui::Id) {
        assert!(h.ctx.input(|input| input.pointer.primary_down()));
        assert!(
            h.ctx.read_response(id).unwrap().is_pointer_button_down_on(),
            "the actual finish button must have captured the press"
        );
    }

    #[test]
    fn inspector_edits_only_one_connection_without_switching_brush_or_mode() {
        use crate::canvas::MapMode;
        for scale in [1., 1.5] {
            let dir = tempfile::tempdir().unwrap();
            let mut project = Project::default();
            project.add_map("Row".into(), connection_fixture()).unwrap();
            project.save(dir.path()).unwrap();
            let mut h = workspace(Session::open(dir.path(), None).unwrap(), scale);
            h.get_by_label("Tile Space #10   (0, 0)").click();
            h.run();
            h.state_mut().canvas.inspection.set_mode(MapMode::Pencil);
            h.state_mut().session.tool = Tool::Wall;
            h.state_mut().session.elevation = Elevation::from_tenths(-6).unwrap();
            h.run();
            let label = "Set Ramp East to #30";
            let button = visible_connection_button(&mut h, label);
            // Harness::event queues each event into a different frame. Use
            // RawInput to exercise an actual coalesced primary click here.
            h.input_mut()
                .events
                .extend(click_events(button, egui::PointerButton::Primary));
            h.step();
            h.run();
            let editor = h.state();
            let session = &editor.session;
            assert_eq!(session.revision(), 1);
            let map = session.map().dungeon();
            assert_eq!(map.finish(NodeId(10), NodeId(30)), Some(Finish::Ramp));
            assert_eq!(map.finish(NodeId(10), NodeId(20)), Some(Finish::Step));
            assert_eq!(current(&h), Some(Target::Tile(NodeId(10))));
            assert_eq!(editor.canvas.inspection.mode(), MapMode::Pencil);
            assert_eq!(session.tool, Tool::Wall);
            assert_eq!(session.elevation.tenths(), -6);
            assert!(h.get_by_label(label).accesskit_node().is_disabled());
            crate::shortcuts::Action::Undo.run(h.state_mut());
            h.run();
            assert_eq!(h.state().session.map().dungeon(), &connection_fixture());
            assert_eq!(current(&h), Some(Target::Tile(NodeId(10))));
            assert!(!h.state().session.can_undo());
            assert!(h.state().session.can_redo());
        }
    }

    #[test]
    fn inspector_connection_keyboard_choice_from_the_upper_face_keeps_the_other_finish() {
        let dir = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        project.add_map("Row".into(), connection_fixture()).unwrap();
        project.save(dir.path()).unwrap();
        let mut h = workspace(Session::open(dir.path(), None).unwrap(), 1.);
        h.get_by_label("Tile Space #30   (1, 0)").click();
        h.run();
        for (label, key, finish) in [
            ("Set Ramp West to #10", egui::Key::Space, Finish::Ramp),
            ("Set Step West to #10", egui::Key::Enter, Finish::Step),
        ] {
            visible_connection_button(&mut h, label);
            h.get_by_label(label).focus();
            h.run();
            h.key_press(key);
            h.run_steps(2);
            let session = &h.state().session;
            assert_eq!(
                session.map().dungeon().finish(NodeId(10), NodeId(30)),
                Some(finish)
            );
            assert_eq!(
                session.map().dungeon().finish(NodeId(10), NodeId(20)),
                Some(Finish::Step)
            );
            assert_eq!(current(&h), Some(Target::Tile(NodeId(30))));
        }
        assert_eq!(h.state().session.revision(), 2);
        assert!(h.state_mut().session.undo());
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .finish(NodeId(10), NodeId(30)),
            Some(Finish::Ramp)
        );
    }

    #[test]
    fn connection_accesskit_activation_cannot_take_a_held_middle_pan() {
        let dir = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        project.add_map("Row".into(), connection_fixture()).unwrap();
        project.save(dir.path()).unwrap();
        let mut h = workspace(Session::open(dir.path(), None).unwrap(), 1.);
        h.get_by_label("Tile Space #10   (0, 0)").click();
        h.run();
        let label = "Set Ramp East to #30";
        visible_connection_button(&mut h, label);
        let (frame, before) = h.state().canvas.drawn.unwrap();
        let start = frame.center();
        let [moved, down, _] = click_events(start, egui::PointerButton::Middle);
        h.event(moved);
        h.event(down);
        h.run();
        h.event(egui::Event::PointerMoved(start + egui::vec2(40., 0.)));
        h.run();
        let panned = h.state().canvas.drawn.unwrap().1.center;
        assert_ne!(
            panned, before.center,
            "middle gesture was not a real map pan"
        );
        let button = h.get_by_label(label);
        let disabled = button.accesskit_node().is_disabled();
        button.click_accesskit();
        h.run();
        assert_eq!(h.state().session.map().dungeon(), &connection_fixture());
        assert!(disabled);
        assert!(!h.state().session.can_undo());
        let end = start + egui::vec2(60., 15.);
        h.event(egui::Event::PointerMoved(end));
        h.run();
        assert_ne!(h.state().canvas.drawn.unwrap().1.center, panned);
        h.event(egui::Event::PointerButton {
            pos: end,
            pressed: false,
            button: egui::PointerButton::Middle,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
        let pos = visible_connection_button(&mut h, label);
        click_at(&mut h, pos);
        assert_eq!(h.state().session.revision(), 1);
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .finish(NodeId(10), NodeId(30)),
            Some(Finish::Ramp)
        );
    }

    #[test]
    fn held_elevation_field_refuses_addressed_connection_edit_and_fresh_click_recovers() {
        let dir = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        project.add_map("Row".into(), connection_fixture()).unwrap();
        project.save(dir.path()).unwrap();
        let mut h = workspace(Session::open(dir.path(), None).unwrap(), 1.);
        h.get_by_label("Tile Space #10   (0, 0)").click();
        h.run();
        let label = "Set Ramp East to #30";
        visible_connection_button(&mut h, label);
        let field = h.state().number_fields[0];
        let pos = h.ctx.read_response(field).unwrap().interact_rect.center();
        let [moved, down, up] = click_events(pos, egui::PointerButton::Primary);
        h.event(moved);
        h.event(down);
        h.run();
        assert!(h.ctx.input(|input| input.pointer.primary_down()));
        assert!(
            h.ctx
                .read_response(field)
                .unwrap()
                .is_pointer_button_down_on()
                || h.state()
                    .pressed_keys
                    .as_ref()
                    .is_some_and(|(id, _)| *id == field),
            "the real Elevation field must own the hold"
        );
        assert!(
            !h.ctx.text_edit_focused(),
            "exercise the pre-text-focus field gesture"
        );
        h.get_by_label(label).click_accesskit();
        h.run();
        assert_eq!(h.state().session.map().dungeon(), &connection_fixture());
        assert!(!h.state().session.can_undo());
        h.event(up);
        h.run_steps(2);
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        let button = visible_connection_button(&mut h, label);
        click_at(&mut h, button);
        assert_eq!(h.state().session.revision(), 1);
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .finish(NodeId(10), NodeId(30)),
            Some(Finish::Ramp)
        );
    }

    #[test]
    fn unrelated_numeric_drag_release_cannot_supply_an_addressed_finish_click() {
        use crate::canvas::MapMode;
        let dir = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        project.add_map("Row".into(), connection_fixture()).unwrap();
        project.save(dir.path()).unwrap();
        let mut h = workspace(Session::open(dir.path(), None).unwrap(), 1.);
        h.get_by_label("Tile Space #10   (0, 0)").click();
        h.run();
        h.state_mut().canvas.inspection.set_mode(MapMode::Pencil);
        h.state_mut().session.tool = Tool::Select;
        h.run();
        h.get_by_label("Range").click();
        h.run();
        let label = "Set Ramp East to #30";
        let finish_pos = visible_connection_button(&mut h, label);
        let focused = connection_button_id(&h, label);
        h.get_by_label(label).focus();
        h.run();
        assert!(h.ctx.memory(|m| m.has_focus(focused)));
        let initial_elevation = h.state().session.elevation;
        let field = h.state().number_fields[1]; // a Range endpoint, not the active Elevation
        let field_pos = h.ctx.read_response(field).unwrap().interact_rect.center();
        let [moved, down, _] = click_events(field_pos, egui::PointerButton::Primary);
        h.event(moved);
        h.event(down);
        h.run();
        h.event(egui::Event::PointerMoved(finish_pos));
        h.run();
        assert_eq!(
            h.ctx.dragged_id(),
            Some(field),
            "the unrelated field owns the real drag"
        );
        assert!(h.ctx.memory(|m| m.has_focus(focused)));
        assert_eq!(h.state().session.elevation, initial_elevation);
        assert!(!h.ctx.text_edit_focused());
        assert_eq!(connection_button_id(&h, label), focused);
        assert!(!h.get_by_label(label).accesskit_node().is_disabled());
        let button = h.get_by_label(label);
        let release_pos = button.rect().center();
        let (target_node, target_tree) = button.accesskit_node().locate();
        // The release and addressed activation must be in ONE RawInput. The
        // Kittest queue would otherwise schedule them in separate frames and
        // the second, now unowned activation would correctly succeed.
        h.input_mut().events.extend([
            egui::Event::PointerButton {
                pos: release_pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
                target_node,
                target_tree,
                action: egui::accesskit::Action::Click,
                data: None,
            }),
        ]);
        h.step();
        h.run_steps(1);
        assert_eq!(h.state().session.map().dungeon(), &connection_fixture());
        assert!(!h.state().session.can_undo());
        // With the competing drag gone, addressed activation on its own is valid.
        visible_connection_button(&mut h, label);
        h.get_by_label(label).click_accesskit();
        h.run_steps(2);
        assert_eq!(h.state().session.revision(), 1);
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .finish(NodeId(10), NodeId(30)),
            Some(Finish::Ramp)
        );
    }

    #[test]
    fn held_connection_press_cannot_author_after_undo_restores_the_same_revision() {
        let dir = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        project.add_map("Row".into(), connection_fixture()).unwrap();
        project.save(dir.path()).unwrap();
        let mut h = workspace(Session::open(dir.path(), None).unwrap(), 1.);
        h.get_by_label("Tile Space #10   (0, 0)").click();
        h.run();
        let label = "Set Ramp East to #30";
        let pos = visible_connection_button(&mut h, label);
        let original = connection_button_id(&h, label);
        let [moved, down, up] = click_events(pos, egui::PointerButton::Primary);
        h.event(moved);
        h.event(down);
        h.run();
        assert_connection_press(&h, original);
        assert_eq!(h.state().session.revision(), 0);
        {
            let session = &mut h.state_mut().session;
            assert!(session.set_wall_height(session.map_id(), 3300).unwrap());
            assert!(session.undo());
            assert_eq!(session.revision(), 0);
            assert!(session.can_redo());
        }
        h.run();
        assert_ne!(connection_button_id(&h, label), original);
        h.event(up);
        h.run_steps(2);
        assert_eq!(h.state().session.map().dungeon(), &connection_fixture());
        assert!(!h.state().session.can_undo());
        assert!(h.state().session.can_redo());
        let pos = visible_connection_button(&mut h, label);
        let fresh = connection_button_id(&h, label);
        let [moved, down, up] = click_events(pos, egui::PointerButton::Primary);
        h.event(moved);
        h.event(down);
        h.run();
        assert_connection_press(&h, fresh);
        assert_eq!(h.state().session.revision(), 0);
        h.event(up);
        h.run();
        assert_eq!(h.state().session.revision(), 2);
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .finish(NodeId(10), NodeId(30)),
            Some(Finish::Ramp)
        );
        assert!(!h.state().session.can_redo());
    }

    #[test]
    fn held_connection_release_cannot_target_an_equal_revision_after_map_or_project_change() {
        for replace_project in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let mut project = Project::default();
            let first = project.add_map("Row".into(), connection_fixture()).unwrap();
            let other = project
                .add_map("Other".into(), connection_fixture())
                .unwrap();
            project.save(dir.path()).unwrap();
            let mut h = workspace(Session::open(dir.path(), None).unwrap(), 1.);
            h.get_by_label("Tile Space #10   (0, 0)").click();
            h.run();
            let label = "Set Ramp East to #30";
            let pos = visible_connection_button(&mut h, label);
            let original = connection_button_id(&h, label);
            let [moved, down, up] = click_events(pos, egui::PointerButton::Primary);
            h.event(moved);
            h.event(down);
            h.run();
            assert_connection_press(&h, original);
            if replace_project {
                let opened = Session::open(dir.path(), Some(first)).unwrap();
                let editor = h.state_mut();
                editor.replace_session(opened);
                editor.inventory.get_or_insert_default();
                editor
                    .canvas
                    .inspection
                    .select(first, Target::Tile(NodeId(10)));
            } else {
                let session = &mut h.state_mut().session;
                assert!(session.open_map(other));
                assert!(session.open_map(first));
            }
            h.run();
            assert_ne!(connection_button_id(&h, label), original);
            h.event(up);
            h.run_steps(2);
            assert_eq!(h.state().session.map().dungeon(), &connection_fixture());
            assert!(!h.state().session.can_undo());
            assert_eq!(h.state().session.revision(), 0);
            // A genuinely fresh click in the current view remains usable.
            let pos = visible_connection_button(&mut h, label);
            click_at(&mut h, pos);
            assert_eq!(h.state().session.revision(), 1);
        }
    }

    #[test]
    fn inspector_connection_action_refuses_wrong_inspected_floor_and_held_paint() {
        let dir = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        project.add_map("Row".into(), connection_fixture()).unwrap();
        project.save(dir.path()).unwrap();
        let mut h = workspace(Session::open(dir.path(), None).unwrap(), 1.);
        h.get_by_label("Tile Space #10   (0, 0)").click();
        h.run();
        let ctx = h.ctx.clone();
        let owner = h.state().session.map_id();
        let pair = h
            .state()
            .session
            .connection_finish_target(NodeId(10), Side::East)
            .unwrap();
        // Even an action with a currently selected Tile target must name the
        // same inspected endpoint as the actual model request.
        h.state_mut()
            .canvas
            .inspection
            .select(owner, Target::Tile(NodeId(20)));
        bind_connection_input(&ctx, h.state());
        apply(
            &ctx,
            h.state_mut(),
            owner,
            Target::Tile(NodeId(20)),
            Action::ConnectionFinish(pair, Finish::Ramp),
        );
        assert_eq!(h.state().session.map().dungeon(), &connection_fixture());
        h.state_mut()
            .canvas
            .inspection
            .select(owner, Target::Tile(NodeId(10)));
        h.state_mut().session.begin_stroke((5.5, 5.5));
        bind_connection_input(&ctx, h.state());
        apply(
            &ctx,
            h.state_mut(),
            owner,
            Target::Tile(NodeId(10)),
            Action::ConnectionFinish(pair, Finish::Ramp),
        );
        assert!(h.state().session.stroke().is_some());
        assert_eq!(h.state().session.map().dungeon(), &connection_fixture());
        assert!(!h.state().session.can_undo());
    }

    #[test]
    fn smooth_uphill_includes_the_unpainted_step_in_a_mixed_row() {
        use bdrpg::dungeon::Finish;
        use egui::accesskit::Toggled;

        for (painted, ramp, step) in [
            (NodeId(3), "Ramp East to #3", "Step West to #2"),
            (NodeId(2), "Ramp West to #2", "Step East to #3"),
        ] {
            let root = tempfile::tempdir().unwrap();
            let row = Dungeon::default()
                .edited(&[
                    Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                    Edit::Paint(NodeId(2), Cell::new(-1, 0, 3)),
                    Edit::Paint(NodeId(3), Cell::new(1, 0, 3)),
                    Edit::PaintFinish(painted, Finish::Ramp),
                ])
                .unwrap();
            let mut project = Project::default();
            project.add_map("Row".into(), row).unwrap();
            project.save(root.path()).unwrap();
            let mut h = workspace(Session::open(root.path(), None).unwrap(), 1.);
            h.get_by_label("Tile Space #1   (0, 0)").click();
            h.run();
            let checkbox = h.get_by_label("Smooth uphill");
            assert_eq!(checkbox.accesskit_node().toggled(), Some(Toggled::Mixed));
            h.get_by_label(ramp);
            h.get_by_label(step);
            checkbox.click();
            h.run();
            assert_eq!(h.state().session.compiled().ramps().len(), 2);
            crate::shortcuts::Action::Undo.run(h.state_mut());
            h.run();
            assert_eq!(
                h.get_by_label("Smooth uphill").accesskit_node().toggled(),
                Some(Toggled::Mixed)
            );
            h.get_by_label(ramp);
            h.get_by_label(step);
        }
    }

    #[test]
    fn smooth_uphill_belongs_to_the_inspected_tile_and_undo_keeps_the_selection() {
        for scale in [1., 1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut session = Session::create(root.path()).unwrap();
            for (z, ticks) in [(0, 0), (-1, 6), (-2, 12)] {
                session.elevation = Elevation::from_tenths(ticks).unwrap();
                session.begin_stroke((0.5, z as f32 + 0.5));
                assert!(session.finish_stroke().unwrap());
            }
            session.set_start(NodeId(1)).unwrap();
            let before = session.revision();
            let mut h = workspace(session, scale);
            h.get_by_label("Tile Space #2   (0, -1)").click();
            h.run();
            h.get_by_value("Cell (0, -1)\nElevation 0.06 · 0.15 m");
            let checkbox = h.get_by_label("Smooth uphill");
            assert!(
                inspector_rect(&h).contains_rect(checkbox.rect()),
                "scale {scale}: panel {:?}, button {:?}, checkbox {:?}",
                inspector_rect(&h),
                h.get_by_label("Set start here").rect(),
                checkbox.rect()
            );
            checkbox.click();
            h.run();
            let text_bounds = inspector_rect(&h).expand2(egui::vec2(1. / scale, 0.));
            assert!(text_bounds.contains_rect(h.get_by_label("Ramp North to #3").rect()));
            let session = &h.state().session;
            assert_eq!(session.revision(), before + 1);
            let map = session.map().dungeon();
            assert!(!map.smooth_uphill(NodeId(2)));
            assert_eq!(
                map.finish(NodeId(2), NodeId(3)),
                Some(bdrpg::dungeon::Finish::Ramp)
            );
            assert_eq!(session.elevation.tenths(), 12);
            assert_eq!(session.map().dungeon().start(), Some(NodeId(1)));
            crate::shortcuts::Action::Undo.run(h.state_mut());
            h.run();
            assert_eq!(current(&h), Some(Target::Tile(NodeId(2))));
            assert_eq!(h.state().session.revision(), before);
            assert!(h.state().session.compiled().ramps().is_empty());

            h.get_by_label("Tile Space #3   (0, -2)").click();
            h.run();
            assert!(h
                .get_by_label("Smooth uphill")
                .accesskit_node()
                .is_disabled());
            h.get_by_label("Tile Space #2   (0, -1)").click();
            h.run();
            h.state_mut().session.elevation = Elevation::from_tenths(121).unwrap();
            h.run();
            assert!(h
                .get_by_label("Smooth uphill")
                .accesskit_node()
                .is_disabled());
        }
    }

    #[test]
    fn the_outliner_frames_a_tile_and_only_an_explicit_edit_moves_the_start() {
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        let owner = project.add_map("Abbey".into(), stacked()).unwrap();
        let other = project.add_map("Cellars".into(), stacked()).unwrap();
        project.save(root.path()).unwrap();
        let mut h = workspace(Session::open(root.path(), None).unwrap(), 1.5);
        let id = egui::Id::new("right");
        let mut panel = egui::containers::panel::PanelState::load(&h.ctx, id).unwrap();
        panel.outer_rect.min.x = panel.outer_rect.right() - 170.;
        h.ctx.data_mut(|data| data.insert_persisted(id, panel));
        h.run();
        let panel = inspector_rect(&h);
        assert!(panel.width() <= 171., "{panel:?}");

        let row = "Tile Space #2   (6, -4)";
        h.get_by_label(row).click();
        h.run();
        let tile = Target::Tile(NodeId(2));
        assert_eq!(current(&h), Some(tile));
        assert_details_visible(&h, tile, inspector_rect(&h));
        let frame = ["Frame", "Frame selection"]
            .into_iter()
            .find(|label| shown(&h, label));
        assert_eq!(frame, None, "the Inspector still offers framing");
        h.get_by_label(row).click_secondary();
        h.run();
        h.get_by_label("Frame selection").click();
        h.run();
        assert_eq!(
            h.state().canvas.drawn.unwrap().1.center,
            egui::vec2(6.5, -3.5)
        );
        let ctx = h.ctx.clone();
        apply(&ctx, h.state_mut(), other, tile, Action::SetStart);
        apply(
            &ctx,
            h.state_mut(),
            owner,
            Target::Tile(NodeId(8)),
            Action::SetStart,
        );
        h.state_mut().session.elevation = Elevation::from_level(13);
        h.run();
        assert!(h
            .get_by_label("Set start here")
            .accesskit_node()
            .is_disabled());
        assert_eq!(h.state().session.revision(), 0);
        h.state_mut().session.elevation = Elevation::from_level(-2);
        h.run();
        h.get_by_label("Set start here").click();
        h.run();
        assert_eq!(h.state().session.map().dungeon().start(), Some(NodeId(2)));
        assert_eq!(
            h.state().session.project().maps()[&other].dungeon(),
            &stacked()
        );
        assert!(h
            .get_by_label("Set start here")
            .accesskit_node()
            .is_disabled());
        crate::shortcuts::Action::Undo.run(h.state_mut());
        h.run();
        assert_eq!(h.state().session.map().dungeon(), &stacked());
        assert!(!h.state().session.can_undo() && h.state().session.can_redo());

        h.get_by_label("Tile Space #91   (5, -4)").click_secondary();
        h.run();
        h.get_by_label("Frame selection").click();
        h.run();
        assert_eq!(
            h.state().canvas.drawn.unwrap().1.center,
            egui::vec2(5.5, -3.5)
        );
        assert_eq!(current(&h), Some(Target::Tile(NodeId(91))));
        assert!(h.state().session.can_redo());
    }

    #[test]
    fn dense_map_reveals_the_last_row_and_choosing_the_same_palette_tool_resumes_painting() {
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        let edits: Vec<_> = (0..512)
            .map(|i| Edit::Paint(NodeId(i as u64 + 1), Cell::new(i % 32, i / 32, 0)))
            .collect();
        project
            .add_map("Hall".into(), Dungeon::default().edited(&edits).unwrap())
            .unwrap();
        project.save(root.path()).unwrap();
        let mut h = workspace(Session::open(root.path(), None).unwrap(), 1.5);
        let row = "Tile Space #512   (31, 15)";
        assert!(h.query_by_label(row).is_none());
        h.state_mut()
            .canvas
            .set_view(crate::canvas::View::new(egui::vec2(31.5, 15.5), 32.));
        h.run();
        let center = h.state().canvas.drawn.unwrap().0.center();
        click_at(&mut h, center);
        let selected = h.get_by_label(row);
        assert_eq!(
            selected.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        assert!(selected.rect().bottom() < h.get_by_label("Brushes").rect().top());
        assert!(h.query_by_label("Tile Space #1   (0, 0)").is_none());
        h.key_press(egui::Key::P);
        h.run();
        h.key_press(egui::Key::Escape);
        h.run();
        assert!(h.state().canvas.inspection.picking() && !h.state().canvas.palette_open());
        h.key_press(egui::Key::P);
        h.run();
        let palette = h.ctx.memory(|m| m.area_rect("quick_tools").unwrap());
        click_at(&mut h, crate::palette::brush_point(palette, Tool::Floor));
        assert!(!h.state().canvas.inspection.picking() && !h.state().canvas.palette_open());
        assert_eq!(h.state().session.tool, Tool::Floor);
        assert!(!h.state().session.unsaved());
    }

    #[test]
    fn a_tile_menu_targets_its_own_row_and_refuses_a_read_only_or_missing_tile() {
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::default();
        let map = stacked()
            .edited(&[Edit::Paint(NodeId(100), Cell::new(6, -4, 13))])
            .unwrap();
        project.add_map("Abbey".into(), map).unwrap();
        project.save(root.path()).unwrap();
        let mut h = panel(Session::open(root.path(), None).unwrap());
        let session = &h.state().session;
        assert!(session.editable());
        for id in [100, 777] {
            assert!(start_blocker(session, Target::Tile(NodeId(id))).is_some());
        }
        h.get_by_label("Outliner").click();
        h.run();
        h.get_by_label("Tile Space #2   (6, -4)").click_secondary();
        h.run();
        assert_eq!(current(&h), Some(Target::Tile(NodeId(2))));
        assert!(!h.state().session.unsaved());
        h.get_by_label("Set start here").click();
        h.run();
        assert_eq!(h.state().session.map().dungeon().start(), Some(NodeId(2)));
        assert_eq!(h.state().session.revision(), 1);
    }

    type FindHarness = Harness<'static, Editor>;

    fn find_frame(h: &mut FindHarness, time: f64, events: impl IntoIterator<Item = egui::Event>) {
        h.input_mut().time = Some(time);
        h.input_mut().events.extend(events);
        h.step();
    }

    fn find_selected(h: &mut FindHarness, old: &str) -> egui::Rect {
        h.get_by_label("Tile Space #2   (1, 0)").click();
        h.run();
        let rect = h.get_by_role(Role::TextInput).rect();
        batch(h, click_events(rect.center(), egui::PointerButton::Primary));
        batch(h, [egui::Event::Paste(old.into())]);
        assert_eq!(find(h), old);
        rect
    }

    fn find_caret(h: &FindHarness, text: &str, at: usize) -> egui::Pos2 {
        let rect = h.get_by_role(Role::TextInput).rect();
        let text = h
            .output()
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(t)
                    if t.galley.text() == text && rect.intersects(t.visual_bounding_rect()) =>
                {
                    Some(t)
                }
                _ => None,
            })
            .expect("visible Find text");
        let cursor = text.galley.pos_from_cursor(egui::text::CCursor::new(at));
        egui::pos2(text.pos.x + cursor.min.x, rect.center().y)
    }

    #[test]
    fn find_existing_word_is_replaced_once_across_redraws() {
        use egui::{Key, PointerButton::Primary};
        let root = find_fixture();
        let file = root.path().join("project.json");
        let prior = std::fs::read(&file).unwrap();
        let config = tempfile::tempdir().unwrap();
        let keys = config.path().join("shortcuts.conf");
        std::fs::write(&keys, "Wall=1\n").unwrap();
        let mut wrong = Vec::new();
        for scale in [1., 1.5] {
            for (old, caret, placement, idles, budget) in [
                ("2", None, "press", 0, 2),
                ("2", None, "press", 1, 2),
                ("2", None, "press", 3, 2),
                ("2", None, "released", 0, 2),
                ("2", None, "released", 1, 2),
                ("2", None, "press", 1, 1),
                ("2", None, "released", 1, 1),
                ("21", Some(0), "press", 1, 2),
                ("21", Some(1), "between", 1, 2),
                ("21", Some(2), "press", 1, 2),
                ("98765", Some(2), "between", 3, 2),
                ("98765", Some(5), "press", 1, 2),
                ("98765", Some(2), "both", 1, 2),
            ] {
                let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
                h.state_mut().keymap = Keymap::from_path(Ok(keys.clone()), root.path());
                let rect = find_selected(&mut h, old);
                let p = caret.map_or(rect.left_center() + egui::vec2(5., 0.), |i| {
                    find_caret(&h, old, i)
                });
                h.ctx
                    .options_mut(|options| options.max_passes = budget.try_into().unwrap());
                let t = h.ctx.input(|i| i.time) + 1.;
                let [moved, down, up] = click_events(p, Primary);
                find_frame(&mut h, t, [moved, down.clone()]);
                find_frame(
                    &mut h,
                    t + 0.115,
                    [up.clone(), down].into_iter().chain(
                        key_events(Key::Num1, "1")
                            .into_iter()
                            .filter(|_| matches!(placement, "press" | "both")),
                    ),
                );
                if placement == "between" {
                    find_frame(&mut h, t + 0.128, key_events(Key::Num1, "1"));
                }
                for i in 0..idles {
                    find_frame(&mut h, t + 0.140 + f64::from(i) * 0.014, []);
                }
                find_frame(
                    &mut h,
                    t + 0.190,
                    [up].into_iter()
                        .chain(
                            key_events(Key::Num1, "1")
                                .into_iter()
                                .filter(|_| placement == "released"),
                        )
                        .chain(
                            key_events(Key::Num2, "2")
                                .into_iter()
                                .filter(|_| placement == "both"),
                        ),
                );
                let first = find(&h);
                let after_release = if placement == "both" { "12" } else { "1" };
                if placement != "both" {
                    find_frame(&mut h, t + 0.310, key_events(Key::Num2, "2"));
                }
                h.run();
                let last = find(&h);
                println!(
                    "word {scale}× old={old} caret={caret:?} placement={placement} idles={idles} budget={budget}: {first:?}->{last:?}"
                );
                if budget == 2 && first != after_release
                    || last != "12"
                    || !listed(&h, "Tile Space #12   (3, 0)")
                {
                    wrong.push((scale, old, caret, placement, idles, budget, first, last));
                }
                assert!(h.ctx.text_edit_focused());
                assert_eq!(current(&h), Some(Target::Tile(NodeId(2))));
                assert_eq!(h.state().session.tool, Tool::Floor);
                assert!(h.state().canvas.inspection.picking() && !h.state().canvas.palette_open());
                assert_eq!(h.state().session.revision(), 0);
                assert!(!h.state().session.unsaved());
            }
        }
        assert_eq!(std::fs::read(file).unwrap(), prior);
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn find_single_click_drag_and_cancel_keep_native_editing() {
        use egui::{Event, Key, PointerButton::Primary};
        let root = find_fixture();
        for scale in [1., 1.5] {
            for (index, expected) in [(0, "128"), (1, "218"), (2, "281")] {
                for shape in ["complete", "held", "long", "gone"] {
                    let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
                    find_selected(&mut h, "28");
                    let pos = find_caret(&h, "28", index);
                    let [moved, down, up] = click_events(pos, Primary);
                    let t = h.ctx.input(|i| i.time) + 1.;
                    let buttons = [moved, down];
                    find_frame(
                        &mut h,
                        t,
                        buttons
                            .into_iter()
                            .chain((shape == "complete").then_some(up.clone()))
                            .chain(key_events(Key::Num1, "1")),
                    );
                    match shape {
                        "complete" => {}
                        "held" => find_frame(&mut h, t + 0.15, [up]),
                        "gone" => find_frame(&mut h, t + 0.15, [Event::PointerGone]),
                        _ => {
                            // Egui, not Find, decides that a static hold isn't a click.
                            find_frame(&mut h, t + 1., []);
                            h.run();
                            assert_eq!(find(&h), expected, "{scale}× long {index}");
                            find_frame(&mut h, t + 1.08, [up]);
                        }
                    }
                    h.run();
                    assert_eq!(find(&h), expected, "{scale}× {shape} {index}");
                    // End a real held button after leaving; the next key stays ordinary.
                    if shape == "gone" {
                        let caption = h.get_by_label("Open map 1 · Archive").rect().center();
                        batch(
                            &mut h,
                            [Event::PointerButton {
                                pos: caption,
                                button: Primary,
                                pressed: false,
                                modifiers: egui::Modifiers::NONE,
                            }],
                        );
                    }
                    assert_eq!(h.state().session.revision(), 0);
                }
            }
            let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
            find_selected(&mut h, "98765");
            let first = find_caret(&h, "98765", 0);
            let last = find_caret(&h, "98765", 5);
            let [moved, down, _] = click_events(first, Primary);
            let [end, _, up] = click_events(last, Primary);
            let t = h.ctx.input(|i| i.time) + 1.;
            find_frame(&mut h, t, [moved, down]);
            find_frame(&mut h, t + 0.12, [end]);
            find_frame(&mut h, t + 0.17, [up]);
            batch(
                &mut h,
                key_events(Key::Num1, "1")
                    .into_iter()
                    .chain(key_events(Key::Num2, "2")),
            );
            assert_eq!(find(&h), "12", "drag {scale}×");
            assert_eq!(h.state().session.tool, Tool::Floor);
            assert_eq!(current(&h), Some(Target::Tile(NodeId(2))));
        }
    }
    #[test]
    fn find_compact_reaches_heading_and_result_without_expanding_project() {
        use egui::{Event, PointerButton::Primary};
        let root = find_fixture();
        let file = root.path().join("project.json");
        let before = std::fs::read(&file).unwrap();
        let rect = |h: &FindHarness, name: &str| {
            egui::containers::panel::PanelState::load(&h.ctx, egui::Id::new(name))
                .unwrap()
                .outer_rect
        };
        let shape = |h: &FindHarness, label: &str| {
            let panel = rect(h, "project");
            h.output().shapes.iter().any(|shape| match &shape.shape {
                egui::Shape::Text(t) if t.galley.text() == label => {
                    panel.contains_rect(t.visual_bounding_rect())
                        && shape
                            .clip_rect
                            .expand(0.8)
                            .contains_rect(t.visual_bounding_rect())
                }
                _ => false,
            })
        };
        let wheel = |h: &mut FindHarness, amount: f32| {
            let pos = rect(h, "project").center_bottom() - egui::vec2(0., 8.);
            h.input_mut().events.extend([
                Event::PointerMoved(pos),
                Event::MouseWheel {
                    phase: egui::TouchPhase::Move,
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0., amount),
                    modifiers: egui::Modifiers::NONE,
                },
            ]);
            h.run_steps(10);
        };
        let mut failures = Vec::new();
        for scale in [1., 1.5] {
            for (dy, narrow) in [(-120., false), (-85., false), (-120., true)] {
                let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
                h.get_by_label("Tile Space #2   (1, 0)").click();
                h.run();
                if narrow {
                    let mut left = rect(&h, "left");
                    left.max.x = left.min.x + 155.;
                    h.ctx.data_mut(|data| {
                        data.insert_persisted(
                            egui::Id::new("left"),
                            egui::containers::panel::PanelState { outer_rect: left },
                        );
                    });
                    h.run();
                    assert!(rect(&h, "left").width() <= 156.);
                }
                let p = rect(&h, "project").center_bottom();
                let q = p + egui::vec2(0., dy);
                h.hover_at(p);
                h.drag_at(p);
                h.hover_at(q);
                h.drop_at(q);
                h.run();
                let compact = rect(&h, "project");
                assert!(compact.height() <= (200. + dy).max(90.) + 2.);
                let brush = h.get_by_label("Brushes").rect();
                // The unfiltered list and the query input must both be reachable.
                let any_before = (0..21).any(|_| {
                    let found = [
                        "Tile Space #1   (0, 0)",
                        "Tile Space #2   (1, 0)",
                        "Tile Space #8   (2, 0)",
                        "Tile Space #12   (3, 0)",
                        "Tile Space #21   (4, 0)",
                    ]
                    .iter()
                    .any(|row| shape(&h, row));
                    if !found {
                        wheel(&mut h, -12.);
                    }
                    found
                });
                wheel(&mut h, 300.);
                let c = h.get_by_role(Role::TextInput).rect().center();
                assert!(rect(&h, "project").contains(c));
                batch(
                    &mut h,
                    click_events(c, Primary)
                        .into_iter()
                        .chain([Event::Paste("#0012".into())]),
                );
                assert_eq!(find(&h), "#0012");
                assert_eq!(current(&h), Some(Target::Tile(NodeId(2))));
                // A coarse wheel step must settle on the result, not
                // blank space past the final row. One row back gets the heading.
                wheel(&mut h, -200.);
                let can_see_result = shape(&h, "Tile Space #12   (3, 0)");
                let row_step = h.ctx.global_style().spacing.interact_size.y
                    + h.ctx.global_style().spacing.item_spacing.y;
                wheel(&mut h, row_step);
                let can_see_heading = shape(&h, "Elev. 0 · 1 of 5 Tile Spaces");
                wheel(&mut h, -200.);
                let query_panel = rect(&h, "project");
                println!(
                    "compact {scale}× narrow={narrow} {dy}: unfiltered={any_before}, heading={can_see_heading}, row={can_see_result}, height={}/{}",
                    compact.height(), query_panel.height()
                );
                if !any_before || !can_see_heading || !can_see_result || query_panel != compact {
                    failures.push((
                        scale,
                        dy,
                        narrow,
                        any_before,
                        can_see_heading,
                        can_see_result,
                    ));
                    continue;
                }
                let row = h
                    .get_by_role_and_label(Role::Button, "Tile Space #12   (3, 0)")
                    .rect();
                assert!(query_panel.contains_rect(row) && row.bottom() <= brush.top());
                assert_eq!(h.get_by_label("Brushes").rect(), brush);
                batch(&mut h, click_events(row.center(), Primary));
                assert_eq!(current(&h), Some(Target::Tile(NodeId(12))));
                assert_eq!(h.state().session.tool, Tool::Floor);
                assert_eq!(h.state().session.revision(), 0);
            }
        }
        assert_eq!(std::fs::read(file).unwrap(), before);
        assert!(failures.is_empty(), "{failures:?}");
    }
}
