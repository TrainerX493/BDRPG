//! Rectangle selection, the clipboard commands and the paste preview on the Map View (S6, #46).
use crate::canvas::View;
use crate::dialogs::Dialog;
use crate::elevation::display_elevation;
use crate::Editor;
use bdrpg::dungeon::BoundaryKind;
use bdrpg::project::MapId;
use bdrpg::spatial::{Edge, Elevation};
use bevy_egui::egui::{self, pos2, vec2, Align, Align2, Color32, FontId, Mesh, Rect, Stroke};
use editor_model::{
    CellRect, Contents, Filter, Levels, PasteError, Placement, Problem, Removal, RemoveError,
    Selection, Session, SideState,
};
use std::collections::BTreeMap;

const MARQUEE: Color32 = Color32::from_rgb(86, 208, 236);
const SELECTED_FLOOR: Color32 = Color32::from_rgb(120, 178, 226);
const SELECTED_SIDE: Color32 = Color32::from_rgb(246, 152, 60);
const PASTE: Color32 = Color32::from_rgb(110, 214, 120);
const BLOCKED: Color32 = Color32::from_rgb(236, 88, 88);
const LABEL_BACK: Color32 = Color32::from_rgb(24, 26, 31);
/// A placement hint is live UI, not a persistent last-action notice.
pub(crate) const PASTE_INSTRUCTIONS: &str =
    "Click to place. Right-click or R turns it, H mirrors it, hold right-click 1.2 s, Ctrl+V or Esc stops pasting";
/// Per-cell dashed outlines would cost too much past this many floors.
const DASHED_CELLS: usize = 400;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Marquee {
    map: MapId,
    start: (i32, i32),
    end: (i32, i32),
}

/// What a selection covers on one revision, ready to draw.
pub struct Summary {
    pub selection: Selection,
    pub contents: Contents,
    floors: Vec<Rect>,
}

type SummaryKey = (MapId, u64, Elevation, Selection);
type PlaceKey = (
    MapId,
    u64,
    Elevation,
    (i64, i64),
    editor_model::Orientation,
    u64,
);

#[derive(Default)]
pub struct Selecting {
    /// The selection on each map. It stays while other maps are open.
    chosen: BTreeMap<MapId, Selection>,
    pub filter: Filter,
    /// None selects the active elevation at the end of a drag. Otherwise every exact height
    /// from the first to the second.
    pub range: Option<(Elevation, Elevation)>,
    marquee: Option<Marquee>,
    pasting: bool,
    /// A press on the map in paste mode, waiting for its release.
    press: bool,
    /// Counts copies, so a cached placement never outlives the clipboard it was made from.
    copies: u64,
    summary: Option<(SummaryKey, Summary)>,
    placement: Option<(PlaceKey, Placement)>,
}

impl Selecting {
    pub fn selection(&self, map: MapId) -> Option<Selection> {
        self.chosen.get(&map).copied()
    }

    pub fn clear(&mut self, map: MapId) -> bool {
        self.chosen.remove(&map).is_some()
    }

    pub fn pasting(&self) -> bool {
        self.pasting
    }

    pub fn start_pasting(&mut self) {
        self.pasting = true;
        self.press = false;
    }

    pub fn stop_pasting(&mut self) {
        self.pasting = false;
        self.press = false;
    }

    pub fn copied(&mut self) {
        self.copies += 1;
    }

    pub fn marquee_active(&self) -> bool {
        self.marquee.is_some()
    }

    pub fn paste_pressed(&self) -> bool {
        self.press
    }

    /// Focus loss, a dialog, a map switch or a blocked pass: drop any gesture in progress
    /// without changing anything. Paste mode itself stays on.
    pub fn interrupt(&mut self) {
        self.marquee = None;
        self.press = false;
    }

    /// Escape cancels a drag first, then paste mode. Returns whether it cancelled anything.
    pub fn escape(&mut self) -> bool {
        if self.marquee.take().is_some() {
            return true;
        }
        let pasting = self.pasting;
        self.stop_pasting();
        pasting
    }

    pub fn begin_marquee(&mut self, map: MapId, cell: (i32, i32)) {
        self.press = false;
        self.marquee = Some(Marquee {
            map,
            start: cell,
            end: cell,
        });
    }

    pub fn extend_marquee(&mut self, cell: (i32, i32)) {
        if let Some(marquee) = &mut self.marquee {
            marquee.end = cell;
        }
    }

    /// Replace the map's selection with the dragged rectangle. An empty one clears it.
    pub fn finish_marquee(&mut self, session: &Session) -> Option<String> {
        let marquee = self.marquee.take()?;
        if marquee.map != session.map_id() {
            return None;
        }
        let (lo, hi) = self.range.unwrap_or((session.elevation, session.elevation));
        let selection = Selection {
            area: CellRect::spanning(marquee.start, marquee.end),
            levels: Levels::Range(lo.min(hi), lo.max(hi)),
            filter: self.filter,
        };
        if session.selected(&selection).is_empty() {
            let had = self.chosen.remove(&marquee.map).is_some();
            return Some(if had {
                "Nothing to select there, so the selection is cleared".into()
            } else {
                "Nothing to select there".into()
            });
        }
        self.chosen.insert(marquee.map, selection);
        None
    }

    /// Choose the selection directly, as a capture does. An empty one changes nothing.
    pub fn choose(&mut self, session: &Session, selection: Selection) -> bool {
        if session.selected(&selection).is_empty() {
            return false;
        }
        self.chosen.insert(session.map_id(), selection);
        true
    }

    pub fn press_paste(&mut self) {
        self.press = self.pasting;
    }

    pub fn release_paste(&mut self) -> bool {
        std::mem::take(&mut self.press)
    }

    /// The selection on the active map, with what it covers on the displayed revision.
    pub fn summary(&mut self, session: &Session) -> Option<&Summary> {
        let selection = self.selection(session.map_id())?;
        let key = (
            session.map_id(),
            session.revision(),
            session.elevation,
            selection,
        );
        if self.summary.as_ref().is_none_or(|(k, _)| *k != key) {
            let contents = session.selected(&selection);
            let map = session.map().dungeon();
            let floors = contents
                .floors
                .iter()
                .map(|id| {
                    let cell = map.floors()[id];
                    Rect::from_min_size(pos2(cell.x as f32, cell.z as f32), vec2(1., 1.))
                })
                .collect();
            self.summary = Some((
                key,
                Summary {
                    selection,
                    contents,
                    floors,
                },
            ));
        }
        self.summary.as_ref().map(|(_, summary)| summary)
    }

    /// Where the clipboard would land under `point`, in cell units.
    fn placement(
        &mut self,
        session: &Session,
        point: (f32, f32),
        level: Elevation,
    ) -> Option<&Placement> {
        let copy = session.clipboard()?;
        let origin = copy.origin_for(point);
        let key = (
            session.map_id(),
            session.revision(),
            level,
            origin,
            session.orientation(),
            self.copies,
        );
        if self.placement.as_ref().is_none_or(|(k, _)| *k != key) {
            self.placement = Some((key, copy.place(session.map().dungeon(), origin, level)));
        }
        self.placement.as_ref().map(|(_, placement)| placement)
    }

    /// Draw the selection, a drag in progress and the paste preview over the map.
    /// Return the backgrounds of the placed captions for the next painter-only label.
    pub fn paint(
        &mut self,
        painter: &egui::Painter,
        frame: Rect,
        view: View,
        session: &Session,
        hover: Option<(f32, f32)>,
        level: Elevation,
    ) -> Vec<Rect> {
        let rect = |world: Rect| {
            Rect::from_min_max(
                view.to_screen(frame, world.min),
                view.to_screen(frame, world.max),
            )
        };
        let visible = Rect::from_min_max(
            view.to_world(frame, frame.min),
            view.to_world(frame, frame.max),
        );
        let thickness = (0.1 * view.zoom).max(2.0);
        let side = |mesh: &mut Mesh, edge: Edge, color: Color32, width: f32, span: [f32; 2]| {
            let [[ax, az], [bx, bz]] = edge.endpoints();
            let (a, b) = (pos2(ax as f32, az as f32), pos2(bx as f32, bz as f32));
            if !Rect::from_two_pos(a, b).expand(1.).intersects(visible) {
                return;
            }
            let (a, b) = (view.to_screen(frame, a), view.to_screen(frame, b));
            let half = if a.x == b.x {
                vec2(width / 2., 0.)
            } else {
                vec2(0., width / 2.)
            };
            mesh.add_colored_rect(
                Rect::from_two_pos(a.lerp(b, span[0]), a.lerp(b, span[1])).expand2(half),
                color,
            );
        };
        let mut mesh = Mesh::default();
        // Drawn after the dashed outlines, which would otherwise hide the pasted sides.
        let mut sides = Mesh::default();
        let mut labels = Vec::new();
        let mut dashes = Vec::new();

        if let Some(summary) = self.summary(session) {
            for &floor in &summary.floors {
                if floor.intersects(visible) {
                    mesh.add_colored_rect(rect(floor), SELECTED_FLOOR.gamma_multiply(0.55));
                }
            }
            for &edge in &summary.contents.boundaries {
                side(&mut mesh, edge, SELECTED_SIDE, thickness * 1.2, [0., 1.]);
            }
            let area = area_rect(summary.selection.area);
            dashes.push((rect(area), MARQUEE));
            labels.push((
                rect(area),
                Align::Min,
                describe(summary.selection.area, &summary.contents),
                MARQUEE,
            ));
        }
        if let Some(marquee) = self
            .marquee
            .filter(|marquee| marquee.map == session.map_id())
        {
            let area = CellRect::spanning(marquee.start, marquee.end);
            let screen = rect(area_rect(area));
            mesh.add_colored_rect(screen, MARQUEE.gamma_multiply(0.12));
            dashes.push((screen, MARQUEE));
            labels.push((
                screen,
                Align::Min,
                format!("{} × {}", area.width(), area.depth()),
                MARQUEE,
            ));
        }
        let orientation = session.orientation();
        if let Some(point) = hover.filter(|_| self.pasting) {
            if let Some(placement) = self.placement(session, point, level) {
                let dashed = placement.floors.len() <= DASHED_CELLS;
                let mut bounds = Rect::NOTHING;
                for &(cell, ok) in &placement.floors {
                    let world =
                        Rect::from_min_size(pos2(cell.x as f32, cell.z as f32), vec2(1., 1.));
                    bounds = bounds.union(world);
                    if !world.intersects(visible) {
                        continue;
                    }
                    let color = if ok { PASTE } else { BLOCKED };
                    mesh.add_colored_rect(rect(world), color.gamma_multiply(0.3));
                    if dashed {
                        dashes.push((rect(world).shrink(1.), color));
                    }
                }
                for &(edge, kind, state) in &placement.boundaries {
                    // The copied sides keep the selection's orange so they read as walls and
                    // doors over the dashed floors. A side already in place is kept, not added.
                    let color = match state {
                        SideState::New => SELECTED_SIDE,
                        SideState::Kept => SELECTED_SIDE.gamma_multiply(0.45),
                        SideState::Blocked => BLOCKED,
                    };
                    let width = thickness * 1.4;
                    let thin = (width * 0.5).max(1.5);
                    // A kept ghost follows the actual retained side's shape;
                    // a copied Wall must not draw a solid bar over a Door or
                    // Opening which will stay in place. The new/clash ghosts
                    // keep their ordinary selection silhouette.
                    match (state, kind) {
                        (SideState::Kept, BoundaryKind::Door) => {
                            side(&mut sides, edge, color, width, [0., 0.2]);
                            side(&mut sides, edge, color, width, [0.8, 1.]);
                            side(&mut sides, edge, color, thin, [0.2, 0.8]);
                        }
                        (SideState::Kept, BoundaryKind::Opening) => {
                            side(&mut sides, edge, color, thin, [0., 1.]);
                        }
                        _ => side(&mut sides, edge, color, width, [0., 1.]),
                    }
                    let [[ax, az], [bx, bz]] = edge.endpoints();
                    bounds = bounds.union(Rect::from_two_pos(
                        pos2(ax as f32, az as f32),
                        pos2(bx as f32, bz as f32),
                    ));
                }
                if let Some(copy) = session.clipboard() {
                    let (x, z) = copy.anchor(placement.origin);
                    let center = view.to_screen(frame, pos2(x as f32, z as f32));
                    labels.push((
                        rect(bounds),
                        Align::Center,
                        readout(orientation, placement),
                        if placement.valid() { PASTE } else { BLOCKED },
                    ));
                    painter.add(egui::Shape::mesh(std::mem::take(&mut mesh)));
                    let arm = 7.;
                    for (from, to) in [
                        (center - vec2(arm, 0.), center + vec2(arm, 0.)),
                        (center - vec2(0., arm), center + vec2(0., arm)),
                    ] {
                        painter.line_segment([from, to], Stroke::new(2., LABEL_BACK));
                        painter.line_segment([from, to], Stroke::new(1., PASTE));
                    }
                }
            }
        }
        painter.add(egui::Shape::mesh(mesh));
        for (screen, color) in dashes {
            let corners = [
                screen.left_top(),
                screen.right_top(),
                screen.right_bottom(),
                screen.left_bottom(),
                screen.left_top(),
            ];
            painter.extend(egui::Shape::dashed_line(
                &corners,
                Stroke::new(1.5, color),
                5.,
                4.,
            ));
        }
        painter.add(egui::Shape::mesh(sides));
        // Keep each label inside the Map View, clear of what it labels and of other labels.
        let inner = frame.shrink(4.);
        let mut taken: Vec<Rect> = Vec::new();
        for (around, align, text, color) in labels {
            let galley = painter.layout(
                text,
                FontId::proportional(13.),
                color,
                inner.width().max(1.),
            );
            let x = match align {
                Align::Min => around.left(),
                _ => around.center().x,
            };
            let size = galley.size();
            let below =
                Align2([align, Align::Min]).anchor_size(pos2(x, around.bottom() + 6.), size);
            let above = Align2([align, Align::Max]).anchor_size(pos2(x, around.top() - 6.), size);
            let placed = place_label(inner, below, above, &taken);
            taken.push(placed.expand(3.));
            painter.rect_filled(placed.expand(3.), 2., LABEL_BACK.gamma_multiply(0.85));
            painter.galley(placed.min, galley, color);
        }
        taken
    }
}

/// Where a label goes: inside `inner`, under what it labels (`below`), or over it (`above`)
/// when there is no room underneath, and clear of the labels already `taken`.
fn place_label(inner: Rect, below: Rect, above: Rect, taken: &[Rect]) -> Rect {
    let clamp = |lo: f32, hi: f32, from: f32, to: f32| (lo - from).max(0.) + (hi - to).min(0.);
    let fit = |wanted: Rect| {
        wanted.translate(vec2(
            clamp(inner.left(), inner.right(), wanted.left(), wanted.right()),
            clamp(inner.top(), inner.bottom(), wanted.top(), wanted.bottom()),
        ))
    };
    let stack = |mut placed: Rect, up: bool| {
        while let Some(other) = taken.iter().find(|r| r.intersects(placed.expand(3.))) {
            let by = if up {
                other.top() - 4. - placed.bottom()
            } else {
                other.bottom() + 4. - placed.top()
            };
            placed = placed.translate(vec2(0., by));
        }
        placed
    };
    let up = below.bottom() > inner.bottom() && above.top() >= inner.top();
    let start = fit(if up { above } else { below });
    let placed = stack(start, up);
    let outside = if up {
        placed.top() < inner.top()
    } else {
        placed.bottom() > inner.bottom()
    };
    if outside {
        stack(start, !up)
    } else {
        placed
    }
}

fn area_rect(area: CellRect) -> Rect {
    Rect::from_min_max(
        pos2(area.min.0 as f32, area.min.1 as f32),
        pos2(area.max.0 as f32 + 1., area.max.1 as f32 + 1.),
    )
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// "3 × 2 · 4 floors · 2 sides"
pub fn describe(area: CellRect, contents: &Contents) -> String {
    format!(
        "{} × {} · {} · {}",
        area.width(),
        area.depth(),
        plural(contents.floors.len(), "floor", "floors"),
        plural(contents.boundaries.len(), "side", "sides")
    )
}

fn paste_problem(problem: Problem) -> String {
    match problem {
        Problem::Occupied(cell) => format!(
            "a floor is already at {}, {} elevation {}",
            cell.x,
            cell.z,
            display_elevation(cell.level)
        ),
        Problem::NotEditable(cell) => format!(
            "elevation {} is outside the editable elevations",
            display_elevation(cell.level)
        ),
        _ => problem.to_string(),
    }
}

fn readout(orientation: editor_model::Orientation, placement: &Placement) -> String {
    let mut text = format!("{}°", orientation.degrees());
    if orientation.mirrored {
        text += " mirrored";
    }
    text += &format!(" · elevation {}", display_elevation(placement.level));
    if let Some(problem) = placement.problems.first() {
        text += &format!(" · can't paste: {}", paste_problem(*problem));
    }
    text
}

fn copied_message(session: &Session, verb: &str, left_out: &str) -> String {
    let copy = session.clipboard().expect("just copied");
    let mut text = format!(
        "{verb} {} and {}",
        plural(copy.floors().len(), "floor", "floors"),
        plural(copy.boundaries().len(), "side", "sides")
    );
    if copy.portal_count() > 0 {
        text += &format!(
            ", plus {}",
            plural(copy.portal_count(), "portal", "portals")
        );
    }
    if let Some(left) = copy.left_out().describe() {
        text += &format!(". {left_out} {left}");
    }
    text
}

fn selection_or_message(editor: &mut Editor, verb: &str) -> Option<Selection> {
    let selection = editor.canvas.selecting.selection(editor.session.map_id());
    if selection.is_none() {
        editor.message = Some(format!("Select something to {verb} first"));
    }
    selection
}

pub fn copy(editor: &mut Editor) {
    let Some(selection) = selection_or_message(editor, "copy") else {
        return;
    };
    if editor.session.copy(&selection) {
        editor.canvas.selecting.copied();
        editor.message = Some(copied_message(&editor.session, "Copied", "Left out"));
    } else {
        editor.message = Some("The selection has nothing to copy now".into());
    }
}

/// Cut or delete. Removing anything beyond the selection asks first.
pub fn remove(editor: &mut Editor, cut: bool) {
    let verb = if cut { "cut" } else { "delete" };
    let Some(selection) = selection_or_message(editor, verb) else {
        return;
    };
    editor.session.cancel_stroke();
    let Some(removal) = editor.session.removal(&selection) else {
        editor.message = Some(format!("The selection has nothing to {verb} now"));
        return;
    };
    if !removal.editable() {
        editor.message = Some(format!(
            "Can't {verb}: the selection reaches past the editable elevations"
        ));
        return;
    }
    if removal.losses(cut).any() {
        editor.ask(Dialog::RemoveSelection {
            selection,
            removal,
            cut,
        });
        return;
    }
    finish_removal(editor, selection, &removal, cut);
}

pub fn finish_removal(editor: &mut Editor, selection: Selection, removal: &Removal, cut: bool) {
    let result = if cut {
        editor.session.cut(&selection, removal)
    } else {
        editor.session.remove(removal)
    };
    editor.message = Some(match result {
        Ok(_) => {
            editor.canvas.selecting.clear(editor.session.map_id());
            if cut {
                editor.canvas.selecting.copied();
                copied_message(&editor.session, "Cut", "The copy left out")
            } else {
                let mut text = format!(
                    "Deleted {} and {}",
                    plural(removal.floors, "floor", "floors"),
                    plural(removal.boundaries, "side", "sides")
                );
                let losses = removal.losses(false);
                let connections = editor_model::Dependents {
                    steps: losses.steps,
                    ramps: losses.ramps,
                    ..Default::default()
                };
                if let Some(lost) = connections.describe() {
                    text += &format!(". Also removed {lost}");
                }
                text
            }
        }
        Err(RemoveError::Stale) => "The map changed, so nothing was removed. Try again".into(),
        Err(RemoveError::NotEditable) => {
            "The selection reaches past the editable elevations, so nothing was removed".into()
        }
        Err(RemoveError::Edit(err)) => format!("Nothing was removed: {err}"),
    });
    editor.canvas.inspection.refresh(&editor.session);
}

pub fn paste(editor: &mut Editor) {
    if editor.session.clipboard().is_none() {
        editor.message = Some("Copy or cut a selection first".into());
        return;
    }
    // Paste again while placing stops, as Esc does.
    if editor.canvas.selecting.pasting() {
        editor.canvas.selecting.stop_pasting();
        editor.message = Some("Stopped pasting".into());
        return;
    }
    editor
        .canvas
        .change_mode(&mut editor.session, crate::canvas::MapMode::Pencil);
    editor.canvas.selecting.start_pasting();
    // The status bar derives the placement hint from the active mode. Clear
    // the previous notice so a fresh Paste shows it immediately.
    editor.message = None;
}

/// Commit a paste where the preview shows it.
pub fn place(
    session: &mut Session,
    selecting: &mut Selecting,
    point: (f32, f32),
) -> Option<String> {
    let origin = session.clipboard()?.origin_for(point);
    selecting.placement = None;
    match session.paste(origin) {
        Ok(true) => None,
        Ok(false) => Some("Nothing to add there: existing sides are kept".into()),
        Err(PasteError::Empty) => Some("Copy or cut a selection first".into()),
        Err(PasteError::Blocked(problem)) => {
            Some(format!("Can't paste there: {}", paste_problem(problem)))
        }
        Err(PasteError::Edit(err)) => Some(format!("Paste rejected: {err}")),
    }
}

pub fn rotate(editor: &mut Editor) {
    if !editor.session.rotate_clipboard() {
        editor.message = Some("Copy or cut a selection first".into());
    } else {
        turned(editor, "Turned");
    }
}

pub fn mirror(editor: &mut Editor) {
    if !editor.session.mirror_clipboard() {
        editor.message = Some("Copy or cut a selection first".into());
    } else {
        turned(editor, "Mirrored");
    }
}

/// While pasting, the readout beside the copy shows the change. Otherwise nothing on screen
/// would, so say it in the status line.
fn turned(editor: &mut Editor, verb: &str) {
    if editor.canvas.selecting.pasting() {
        return;
    }
    let orientation = editor.session.orientation();
    let mut now = format!("{}°", orientation.degrees());
    if orientation.mirrored {
        now += " mirrored";
    }
    editor.message = Some(format!("{verb} the copy. The next paste lands at {now}"));
}

pub fn clear(editor: &mut Editor) {
    editor.canvas.selecting.clear(editor.session.map_id());
}

pub fn frame(editor: &mut Editor) {
    if let Some(selection) = editor.canvas.selecting.selection(editor.session.map_id()) {
        editor.canvas.frame_selection(area_rect(selection.area));
    }
}

/// The heading and body of the question before a Cut or Delete that reaches past what the
/// person picked. A kept floor's own side is part of the selection, so it isn't "also" removed.
pub fn removal_question(removal: &Removal, cut: bool) -> (String, String) {
    let (verb, doing) = if cut {
        ("Cut", "Cutting")
    } else {
        ("Delete", "Deleting")
    };
    let losses = removal.losses(cut);
    let kept = losses.kept_floor_sides;
    let kept = (kept > 0).then(|| {
        plural(
            kept,
            "wall, door or opening of a floor you keep",
            "walls, doors or openings of floors you keep",
        )
    });
    let extra = editor_model::Dependents {
        kept_floor_sides: 0,
        ..losses
    }
    .describe();
    let heading = if extra.is_some() {
        format!("{verb} more than the selection?")
    } else {
        format!("{verb} part of a floor you keep?")
    };
    let body = match (kept, extra) {
        (Some(kept), Some(extra)) => {
            format!("{doing} the selection removes {kept}, and also removes {extra}.")
        }
        (Some(kept), None) => format!("{doing} the selection removes {kept}."),
        (None, Some(extra)) => format!("{doing} the selection also removes {extra}."),
        (None, None) => format!("{doing} the selection removes nothing else."),
    };
    (heading, format!("{body} Undo brings it all back."))
}

#[cfg(test)]
mod tests {
    use super::place_label;
    use bevy_egui::egui::{pos2, vec2, Rect};

    #[test]
    fn a_label_below_the_map_view_moves_up_into_it_and_clear_of_others() {
        let inner = Rect::from_min_max(pos2(0., 0.), pos2(400., 300.));
        let size = vec2(120., 16.);
        // Asked for just under the bottom edge and past the right edge, with no room above.
        let wanted = Rect::from_min_size(pos2(330., 296.), size);
        let nowhere = Rect::from_min_size(pos2(330., -40.), size);
        let alone = place_label(inner, wanted, nowhere, &[]);
        assert!(inner.contains_rect(alone), "{alone:?}");
        // Another label already sits at the bottom: this one goes above it, not under the edge.
        let other = alone.expand(3.);
        let stacked = place_label(inner, wanted, nowhere, &[other]);
        assert!(inner.contains_rect(stacked), "{stacked:?}");
        assert!(!stacked.intersects(other), "{stacked:?}");
        assert!(stacked.bottom() < other.top());
        // With room below, labels still stack downwards.
        let high = Rect::from_min_size(pos2(10., 10.), size);
        let below = place_label(inner, high, nowhere, &[high.expand(3.)]);
        assert!(below.top() > high.bottom());
    }

    #[test]
    fn a_label_with_no_room_under_the_copy_goes_over_it() {
        let inner = Rect::from_min_max(pos2(0., 0.), pos2(400., 300.));
        let size = vec2(120., 16.);
        // A copy whose bottom row reaches the bottom of the Map View.
        let copy = Rect::from_min_max(pos2(100., 220.), pos2(220., 298.));
        let below = Rect::from_min_size(pos2(100., copy.bottom() + 6.), size);
        let above = Rect::from_min_size(pos2(100., copy.top() - 6. - size.y), size);
        let placed = place_label(inner, below, above, &[]);
        assert!(inner.contains_rect(placed), "{placed:?}");
        assert!(!placed.intersects(copy), "{placed:?}");
        // A second label over the same copy stacks upwards, still clear of the copy.
        let second = place_label(inner, below, above, &[placed.expand(3.)]);
        assert!(
            !second.intersects(copy) && !second.intersects(placed),
            "{second:?}"
        );
        assert!(second.bottom() < placed.top());
    }
}
