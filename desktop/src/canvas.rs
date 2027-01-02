use crate::elevation::{display_elevation, view_band};
use crate::inspect::{self, Target};
use crate::palette::{self, Outcome, Ring};
use bdrpg::dungeon::{BoundaryKind, Dungeon, EditError};
use bdrpg::layout::SurfaceId;
use bdrpg::project::{MapEditError, MapId};
use bdrpg::spatial::{Cell, Edge, Elevation, Side};
use bevy::color::Color as BevyColor;
use bevy_egui::egui::{self, pos2, vec2, Color32, Mesh, Pos2, Rect, Sense, Vec2};
use editor_model::{nearest_edge, BrushShape, BrushSize, FillError, Session, Tool};
use std::collections::BTreeMap;

mod boundary_hover;
mod custom_surfaces;
mod floor_hover;

pub const BACKGROUND_BEVY: BevyColor = BevyColor::srgb_u8(24, 26, 31);
pub(crate) const BACKGROUND: Color32 = Color32::from_rgb(24, 26, 31);
const GRID: Color32 = Color32::from_rgb(38, 41, 48);
const FLOOR: Color32 = Color32::from_rgb(74, 70, 62);
const ABOVE: Color32 = Color32::from_rgb(41, 61, 78);
const BELOW: Color32 = Color32::from_rgb(61, 44, 42);
const WALL: Color32 = Color32::from_rgb(132, 146, 172);
const DOOR: Color32 = Color32::from_rgb(150, 118, 80);
const OPENING: Color32 = Color32::from_rgb(92, 134, 126);
const STROKE_PAINT: Color32 = Color32::from_rgb(112, 124, 88);
const STROKE_ERASE: Color32 = Color32::from_rgb(112, 58, 58);
const STROKE_CLEAR: Color32 = Color32::from_rgb(176, 84, 84);
const HOVER: Color32 = Color32::from_rgb(150, 156, 168);
const HOVER_SIDE: Color32 = Color32::from_rgb(250, 222, 120);

const MAP_VIEW: &str = "map_canvas";
const MIN_ZOOM: f32 = 2.0;
const MAX_ZOOM: f32 = 160.0;

/// Screen points per cell, centred on a point in cell units (x east, z south).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub center: Vec2,
    pub zoom: f32,
    min_zoom: f32,
}

impl View {
    pub fn new(center: Vec2, zoom: f32) -> Self {
        Self {
            center,
            zoom: zoom.clamp(MIN_ZOOM, MAX_ZOOM),
            min_zoom: MIN_ZOOM,
        }
    }

    pub(crate) fn to_screen(self, frame: Rect, world: Pos2) -> Pos2 {
        frame.center() + (world.to_vec2() - self.center) * self.zoom
    }

    pub(crate) fn to_world(self, frame: Rect, screen: Pos2) -> Pos2 {
        ((screen - frame.center()) / self.zoom + self.center).to_pos2()
    }

    fn rect_to_screen(self, frame: Rect, world: Rect) -> Rect {
        Rect::from_min_max(
            self.to_screen(frame, world.min),
            self.to_screen(frame, world.max),
        )
    }

    /// Scale by `factor` while the world point under `anchor` stays put.
    pub fn zoom_about(&mut self, frame: Rect, anchor: Pos2, factor: f32) {
        let before = self.to_world(frame, anchor);
        self.zoom = (self.zoom * factor).clamp(self.min_zoom, MAX_ZOOM);
        let after = self.to_world(frame, anchor);
        self.center += before - after;
    }
}

pub(crate) enum ZoomStep {
    In,
    Out,
}

impl ZoomStep {
    fn factor(self) -> f32 {
        const STEP: f32 = 1.2;
        match self {
            Self::In => STEP,
            Self::Out => 1.0 / STEP,
        }
    }
}

pub(crate) struct MapViewControls {
    pub elevation: Option<Elevation>,
    pub zoom: Option<ZoomStep>,
    pub navigation_enabled: bool,
    pub move_enabled: bool,
    pub secondary_enabled: bool,
}

// Canvas-only tests supply a preview elevation without a workspace toolbar.
#[cfg(test)]
impl From<Option<Elevation>> for MapViewControls {
    fn from(elevation: Option<Elevation>) -> Self {
        Self {
            elevation,
            zoom: None,
            navigation_enabled: true,
            move_enabled: true,
            secondary_enabled: true,
        }
    }
}

/// Use only this pass's wheel events on the canvas. egui's smoothed scroll and
/// zoom deltas share wheel state, so they can carry a tail from another pane or
/// apply the last wheel modifier to the whole pass.
fn scroll_view(ui: &egui::Ui, frame: Rect, cursor: Pos2, view: &mut View) -> bool {
    use egui::{Event, MouseWheelUnit, TouchPhase};

    let options = ui.ctx().options(|o| o.input_options);
    let (pan, factor) = ui.input(|input| {
        let mut pan = Vec2::ZERO;
        let mut wheel_zoom = 0.0;
        let mut gesture_zoom = 1.0;
        for event in &input.events {
            match event {
                Event::MouseWheel {
                    unit,
                    delta,
                    modifiers,
                    phase: TouchPhase::Move,
                } if delta.is_finite() => {
                    let delta = match unit {
                        MouseWheelUnit::Point => *delta,
                        MouseWheelUnit::Line => *delta * options.line_scroll_speed,
                        MouseWheelUnit::Page => *delta * input.viewport_rect().height(),
                    };
                    let horizontal = modifiers.matches_any(options.horizontal_scroll_modifier);
                    let vertical = modifiers.matches_any(options.vertical_scroll_modifier);
                    let delta = match (horizontal, vertical) {
                        (true, false) => vec2(delta.x + delta.y, 0.0),
                        (false, true) => vec2(0.0, delta.x + delta.y),
                        _ => delta,
                    };
                    if modifiers.matches_any(options.zoom_modifier) {
                        wheel_zoom += delta.x + delta.y;
                    } else {
                        pan += delta;
                    }
                }
                Event::Zoom(factor) => gesture_zoom *= factor,
                _ => {}
            }
        }
        // As in egui's zoom_delta, direct multi-touch takes precedence when
        // the platform delivers it. Native magnification is an independent event.
        let factor = input.multi_touch().map_or_else(
            || gesture_zoom * (wheel_zoom * options.scroll_zoom_speed).exp(),
            |touch| touch.zoom_delta,
        );
        (pan, factor)
    });
    let panned = pan.is_finite() && pan != Vec2::ZERO;
    if panned {
        view.center -= pan / view.zoom;
    }
    let zoomed = factor.is_finite() && factor > 0.0 && factor != 1.0;
    if zoomed {
        view.zoom_about(frame, cursor, factor);
    }
    panned || zoomed
}

#[derive(Clone, Copy)]
enum Style {
    Solid,
    /// Jambs at both ends joined by a thin leaf.
    Door,
    Thin,
}

#[derive(Clone, Copy)]
struct Segment {
    a: Pos2,
    b: Pos2,
    color: Color32,
    style: Style,
}

#[derive(Clone, Copy)]
struct Layers {
    level: Elevation,
    outliner_open: bool,
}

/// Draw data for one revision and active elevation, in cell units.
#[derive(Default)]
struct Plan {
    key: Option<(MapId, u64, Elevation, i16, bool)>,
    columns: Vec<Cell>,
    floors: Vec<(Rect, Elevation)>,
    ghosts: Vec<(Rect, Color32)>,
    walls: Vec<(Edge, BoundaryKind)>,
    bounds: Option<Rect>,
}

impl Plan {
    fn rebuild(&mut self, session: &Session, level: Elevation, color_elevations: bool) {
        let frame_band = view_band(session.elevation);
        let key = (
            session.map_id(),
            session.revision(),
            level,
            frame_band,
            color_elevations,
        );
        if self.key == Some(key) {
            return;
        }
        self.key = Some(key);
        let band = view_band(level);
        let cells = &mut self.columns;
        cells.clear();
        cells.extend(
            session
                .map()
                .dungeon()
                .floors()
                .values()
                .filter(|cell| color_elevations || view_band(cell.level).abs_diff(band) <= 1)
                .copied(),
        );
        cells.sort_unstable_by_key(|c| (c.z, c.x, inspect::view_rank(level, c.level)));
        cells.dedup_by_key(|c| (c.x, c.z));
        self.floors.clear();
        self.ghosts.clear();
        for run in cells
            .chunk_by(|a, b| a.z == b.z && a.level == b.level && a.x.checked_add(1) == Some(b.x))
        {
            let first = run[0];
            let last = run[run.len() - 1];
            let rect = Rect::from_min_max(
                pos2(first.x as f32, first.z as f32),
                pos2(last.x as f32 + 1.0, first.z as f32 + 1.0),
            );
            if view_band(first.level) == band {
                self.floors.push((rect, first.level));
            } else {
                let color = if color_elevations {
                    BACKGROUND.lerp_to_gamma(elevation_color(first.level), 0.4)
                } else if first.level > level {
                    ABOVE
                } else {
                    BELOW
                };
                self.ghosts.push((rect, color));
            }
        }
        // A draft changes what the grid shows, not the initial camera target.
        self.bounds = if band == frame_band {
            self.floors
                .iter()
                .map(|&(rect, _)| rect)
                .reduce(Rect::union)
        } else {
            session
                .map()
                .dungeon()
                .floors()
                .values()
                .filter(|c| view_band(c.level) == frame_band)
                .map(|c| Rect::from_min_size(pos2(c.x as f32, c.z as f32), Vec2::splat(1.)))
                .reduce(Rect::union)
        };

        self.walls.clear();
        self.walls.extend(
            session
                .map()
                .dungeon()
                .boundaries()
                .iter()
                .filter(|(edge, _)| view_band(edge.level()) == band)
                .map(|(&edge, boundary)| (edge, boundary.kind)),
        );
        self.walls.sort_unstable_by_key(|(edge, _)| {
            (edge.endpoints(), inspect::view_rank(level, edge.level()))
        });
        self.walls.dedup_by_key(|(edge, _)| edge.endpoints());
    }

    fn hover_label(
        &self,
        session: &Session,
        point: (f32, f32),
        brush: Elevation,
    ) -> Option<String> {
        let map = session.map().dungeon();
        let brush_height = display_elevation(brush);
        if session.tool == Tool::Floor {
            return self.floor_hover_label(session, point, brush);
        }
        if matches!(session.tool, Tool::Wall | Tool::Door) {
            return self.boundary_hover_label(session, point, brush);
        }
        if session.tool.paints_boundaries() {
            let side = nearest_edge(point, brush).endpoints();
            let i = self
                .walls
                .binary_search_by_key(&side, |(edge, _)| edge.endpoints())
                .ok()?;
            let (edge, kind) = self.walls[i];
            if edge.level() == brush {
                return None;
            }
            let name = format!("{kind:?} #{}", map.boundaries()[&edge].id.0);
            return Some(format!(
                "{name} at {} · Brush {brush_height}",
                display_elevation(edge.level())
            ));
        }
        let fill = session.tool == Tool::Fill && editor_model::editable_elevation(brush);
        let column = (point.1.floor() as i32, point.0.floor() as i32);
        let cell = self
            .columns
            .binary_search_by_key(&column, |c| (c.z, c.x))
            .ok()
            .map(|i| self.columns[i])
            .filter(|cell| view_band(cell.level) == view_band(brush));
        if let Some(cell) = cell {
            let id = map.at(cell)?.0;
            if cell.level != brush {
                return Some(format!(
                    "Tile Space #{id} at {} · Empty at {brush_height}",
                    display_elevation(cell.level)
                ));
            }
            if fill {
                return Some(format!("Tile Space #{id} at {brush_height} · Fill erases"));
            }
        } else if fill {
            return Some(format!("Empty at {brush_height}"));
        }
        None
    }
}

fn segment(edge: Edge, color: Color32, style: Style) -> Segment {
    let [[ax, az], [bx, bz]] = edge.endpoints();
    Segment {
        a: pos2(ax as f32, az as f32),
        b: pos2(bx as f32, bz as f32),
        color,
        style,
    }
}

fn elevation_color(level: Elevation) -> Color32 {
    // The golden angle gives consecutive heights distinct hues without a short repeating palette.
    let hue = (0.1 + f32::from(view_band(level)) * 0.381_966).rem_euclid(1.);
    egui::ecolor::Hsva::new(hue, 0.72, 0.16, 1.).into()
}

fn boundary_look(kind: BoundaryKind) -> (Color32, Style) {
    match kind {
        BoundaryKind::Wall => (WALL, Style::Solid),
        BoundaryKind::Door => (DOOR, Style::Door),
        BoundaryKind::Opening => (OPENING, Style::Thin),
    }
}

enum Camera {
    Initial,
    FrameMap,
    FrameSelection(Rect),
    Manual(View),
}

enum Palette {
    Closed,
    Requested,
    Open(crate::palette::Popup),
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum RightMode {
    Mark,
    Paste,
    // A long paste hold has stopped placing, but the release still belongs
    // to this press, not to the newly visible brush.
    Cancelled,
}

struct RightPress {
    mode: RightMode,
    origin: Pos2,
    position: Pos2,
    world: Pos2,
    zoom: f32,
    frame: Rect,
    map: MapId,
    revision: u64,
    level: Elevation,
    custom_picture: Option<custom_surfaces::PictureKey>,
    deadline: f64,
    moved: bool,
    ring: Option<Ring>,
}

impl RightPress {
    fn motion(&mut self, at: Pos2) -> bool {
        if !at.is_finite() {
            return false;
        }
        self.position = at;
        self.moved |= self.origin.distance(at) > palette::MOVE_LIMIT;
        true
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MapInteraction {
    None,
    Marker,
    RightSelection,
}

/// The primary map interaction is independent of the retained Pencil brush.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum MapMode {
    #[default]
    Pencil,
    Pointer,
    Move,
}

#[derive(PartialEq)]
struct PickKey {
    map: MapId,
    revision: u64,
    level: Elevation,
    at: Pos2,
    zoom: f32,
    custom: Vec<SurfaceId>,
}

#[derive(Default)]
pub struct Inspection {
    mode: MapMode,
    pub reveal: bool,
    targets: BTreeMap<MapId, Target>,
    previous: Option<PickKey>,
}

impl Inspection {
    pub fn current(&self, session: &Session) -> Option<Target> {
        let target = *self.targets.get(&session.map_id())?;
        target.resolve(session.map().dungeon())
    }

    pub fn refresh(&mut self, session: &Session) {
        if self.previous.as_ref().is_some_and(|key| {
            key.map != session.map_id()
                || key.revision != session.revision()
                || key.level != session.elevation
        }) {
            self.previous = None;
        }
        self.targets.retain(|id, target| {
            let Some(resolved) = session
                .project()
                .maps()
                .get(id)
                .and_then(|map| target.resolve(map.dungeon()))
            else {
                return false;
            };
            *target = resolved;
            true
        });
    }

    pub(crate) fn mode(&self) -> MapMode {
        self.mode
    }

    pub(crate) fn picking(&self) -> bool {
        self.mode == MapMode::Pointer
    }

    pub(crate) fn set_mode(&mut self, mode: MapMode) {
        self.mode = mode;
        self.previous = None;
    }

    #[cfg(test)]
    pub(crate) fn set_picking(&mut self, picking: bool) {
        self.set_mode(if picking {
            MapMode::Pointer
        } else {
            MapMode::Pencil
        });
    }

    pub fn select(&mut self, map: MapId, target: Target) {
        self.set_mode(MapMode::Pointer);
        self.targets.insert(map, target);
    }

    /// Select an exact object for inspection without arming the Inspect brush.
    pub(crate) fn reveal_target(&mut self, map: MapId, target: Target) {
        self.previous = None;
        self.targets.insert(map, target);
        self.reveal = true;
    }

    pub fn select_map(&mut self, map: MapId) {
        self.set_mode(MapMode::Pointer);
        self.targets.remove(&map);
    }

    fn pick(&mut self, session: &Session, at: Pos2, zoom: f32, custom: Vec<SurfaceId>) {
        let id = session.map_id();
        // Invalid input is an empty pick, not a repeatable overlap-cycle key.
        // Pos2 equality itself rejects NaN, so discard it before comparison.
        if !at.is_finite() || !zoom.is_finite() || zoom <= 0. {
            self.previous = None;
            self.targets.remove(&id);
            return;
        }
        let hits = inspect::hits(
            session.map().dungeon(),
            at,
            session.elevation,
            zoom,
            &custom,
        );
        // Changes to the visible custom candidates must not advance an old
        // overlap cycle. With no customs the ordinary cycle is unchanged.
        let key = PickKey {
            map: id,
            revision: session.revision(),
            level: session.elevation,
            at,
            zoom,
            custom,
        };
        let repeated = self.previous.as_ref() == Some(&key);
        self.previous = Some(key);
        let mut index = 0;
        if repeated {
            if let Some(i) = hits.iter().position(|t| Some(t) == self.targets.get(&id)) {
                index = i + 1;
            }
        }
        if let Some(&target) = hits.get(index).or_else(|| hits.first()) {
            self.targets.insert(id, target);
            self.reveal = true;
        } else {
            self.targets.remove(&id);
        }
    }
}

/// Owned non-authoring primary gesture. Retain its map rectangle from the
/// displayed press: a layout change cannot retarget the held gesture.
#[derive(Clone, Copy)]
struct PrimaryPress {
    frame: Rect,
    /// Last ordered pointer position, never the aggregate cursor delta.
    at: Pos2,
    pass: u64,
    custom_picture: Option<custom_surfaces::PictureKey>,
    /// Pointer can reserve picking while an independently established middle
    /// drag keeps the shared egui capture. Canceling Pointer is not revoking it.
    middle_first: bool,
}

struct InspectRelease {
    pos: Pos2,
    custom_picture: Option<custom_surfaces::PictureKey>,
}

/// egui shares a drag ID between pointer buttons. A canceled accepted map
/// primary must not leave its ID available for a competing middle button.
#[derive(Clone, Copy)]
struct CancelledPrimary {
    accepted_pass: u64,
    processed: Option<u64>,
    primary_pending: bool,
    middle_stale: bool,
    middle_first: bool,
}

pub struct Canvas {
    pub inspection: Inspection,
    pub diagnostics: crate::workspace::Diagnostics,
    palette: Palette,
    right_press: Option<RightPress>,
    blocked_secondary_pass: Option<u64>,
    claimed_right_pass: Option<u64>,
    pub show_grid: bool,
    pub color_elevations: bool,
    pub drawn: Option<(Rect, View)>,
    surface_picture: custom_surfaces::Picture,
    camera: Camera,
    plan: Plan,
    /// The pointer owns the session's stroke, so releasing the button commits it.
    drawing: bool,
    primary: Option<PrimaryPress>,
    cancelled_primary: Option<CancelledPrimary>,
    /// Mode of the previously drawn map (for protecting the old hit target
    /// when a shortcut changes mode before layout).
    drawn_mode: MapMode,
    /// A pre-layout primary hit was denied or belongs to an earlier owner.
    refused_move_pass: Option<u64>,
    pub blocked_map_press_pass: Option<u64>,
    map: Option<MapId>,
    pub selecting: crate::selection::Selecting,
    /// Where a capture or bench puts the pointer when no real pointer is over the map.
    pub scripted_pointer: Option<(f32, f32)>,
    /// Read-only reference maps, drawn under the active walls. Never part of an edit.
    pub comparisons: crate::compare::Comparisons,
}

impl Canvas {
    pub fn new(view: Option<View>) -> Self {
        Self {
            inspection: Inspection::default(),
            diagnostics: crate::workspace::Diagnostics::default(),
            palette: Palette::Closed,
            right_press: None,
            blocked_secondary_pass: None,
            claimed_right_pass: None,
            show_grid: true,
            color_elevations: false,
            drawn: None,
            surface_picture: Default::default(),
            camera: view.map_or(Camera::Initial, Camera::Manual),
            plan: Plan::default(),
            drawing: false,
            primary: None,
            cancelled_primary: None,
            drawn_mode: MapMode::Pencil,
            refused_move_pass: None,
            blocked_map_press_pass: None,
            map: None,
            selecting: crate::selection::Selecting::default(),
            scripted_pointer: None,
            comparisons: Default::default(),
        }
    }

    pub(crate) fn mode(&self) -> MapMode {
        self.inspection.mode()
    }

    pub(crate) fn non_pencil_primary_active(&self) -> bool {
        self.mode() != MapMode::Pencil && self.primary.is_some()
    }

    pub(crate) fn move_active(&self) -> bool {
        self.mode() == MapMode::Move && self.primary.is_some()
    }

    /// Mode/brush selection owns the whole input pass. Callers block the pass
    /// before dispatch; clearing the actual gesture also makes a later release inert.
    pub(crate) fn change_mode(&mut self, session: &mut Session, mode: MapMode) {
        self.close_palette();
        self.interrupt_primary();
        self.selecting.stop_pasting();
        session.cancel_stroke();
        self.inspection.set_mode(mode);
    }

    pub(crate) fn interrupt_primary(&mut self) {
        self.cancel_non_pencil_primary();
        self.drawing = false;
        self.selecting.interrupt();
    }

    fn cancel_non_pencil_primary(&mut self) {
        if let Some(press) = self.primary.take() {
            // Only an actual accepted non-Pencil primary creates this state.
            // A Pointer nested under middle-first does not own its egui drag.
            self.cancelled_primary = Some(CancelledPrimary {
                accepted_pass: press.pass,
                processed: None,
                primary_pending: true,
                middle_stale: true,
                middle_first: press.middle_first,
            });
        }
    }

    /// The same independently established middle owner survived this pass:
    /// no raw release (egui ends its shared owner on any release), new middle
    /// press, or focus interruption. A simultaneous new drag is not proof.
    fn established_map_middle(ctx: &egui::Context, id: egui::Id) -> bool {
        use egui::{Event, PointerButton::Middle};
        ctx.dragged_id() == Some(id)
            && ctx.drag_started_id() != Some(id)
            && ctx.input(|i| {
                i.focused
                    && i.pointer.middle_down()
                    && !i.raw.events.iter().any(|event| {
                        matches!(
                            event,
                            Event::WindowFocused(false)
                                | Event::PointerGone
                                | Event::PointerButton { pressed: false, .. }
                                | Event::PointerButton {
                                    button: Middle,
                                    pressed: true,
                                    ..
                                }
                        )
                    })
            })
    }

    /// Preserve a real earlier drag stop while revoking only Map View's
    /// current drag or its still-held prospective owner. Panels persist their
    /// sizes on drag_stopped as well as dragged.
    fn stop_owned_map_drag(ctx: &egui::Context, id: egui::Id) {
        let dragged = ctx.dragged_id();
        let stopped = ctx.drag_stopped_id();
        ctx.stop_dragging();
        if let Some(previous) = stopped.filter(|previous| dragged == Some(id) && *previous != id) {
            ctx.set_dragged_id(previous);
            ctx.stop_dragging();
        }
    }

    /// Before panel layout (or after a control cancels a primary later in
    /// layout), relinquish its egui drag and keep that canceled chord inert.
    /// A genuine new press after the old primary release is not that owner.
    /// Return whether a residual middle drag is suppressed in this pass.
    pub(crate) fn settle_cancelled_primary(&mut self, ctx: &egui::Context) -> bool {
        use egui::{
            Event,
            PointerButton::{Middle, Primary},
        };
        let Some(mut cancelled) = self.cancelled_primary else {
            return false;
        };
        let pass = ctx.cumulative_pass_nr();
        if cancelled.processed == Some(pass) {
            return cancelled.primary_pending || cancelled.middle_stale;
        }
        let first = cancelled.processed.is_none();
        if first && cancelled.middle_first {
            if Self::established_map_middle(ctx, egui::Id::new(MAP_VIEW)) {
                // Pointer's logical press is gone; the original independent
                // middle still owns the actual map capture. Leave it untouched.
                self.cancelled_primary = None;
                return false;
            }
            // The original independent capture ended. A subsequent
            // overlapping button is not proof of that earlier ownership.
            cancelled.middle_first = false;
        }
        if !first && !cancelled.primary_pending && !cancelled.middle_stale {
            self.cancelled_primary = None;
            return false;
        }
        let (buttons, primary_down, middle_down) = ctx.input(|i| {
            let buttons = i
                .raw
                .events
                .iter()
                .filter_map(|event| match *event {
                    Event::PointerButton {
                        button, pressed, ..
                    } => Some((button, pressed)),
                    _ => None,
                })
                .collect::<Vec<_>>();
            (buttons, i.pointer.primary_down(), i.pointer.middle_down())
        });
        // Usually the canceled primary was accepted in a previous pass. If
        // it failed immediately on malformed motion in its own pass, don't
        // mistake a preceding resolved gesture's release for this one's.
        let suffix = if first && cancelled.accepted_pass == pass {
            buttons
                .iter()
                .rposition(|b| *b == (Primary, true))
                .map_or(0, |i| i + 1)
        } else {
            0
        };
        let mut new_owner = false;
        for &(button, pressed) in &buttons[suffix..] {
            match (button, pressed) {
                (Primary, false) => cancelled.primary_pending = false,
                (Middle, false) => cancelled.middle_stale = false,
                (Middle, true) => {
                    cancelled.middle_stale = cancelled.primary_pending;
                    new_owner |= !cancelled.primary_pending;
                }
                (_, true) => new_owner |= !cancelled.primary_pending,
                _ => {}
            }
        }
        // Focus loss or an interrupted adapter can clear a button without a
        // raw release. No stale button may survive actual up state.
        cancelled.primary_pending &= primary_down;
        cancelled.middle_stale &= middle_down;
        if first && !new_owner {
            let id = egui::Id::new(MAP_VIEW);
            let dragged = ctx.dragged_id();
            let still_prospective = dragged.is_none()
                && ctx
                    .read_response(id)
                    .is_some_and(|response| response.is_pointer_button_down_on());
            if dragged == Some(id) || still_prospective {
                Self::stop_owned_map_drag(ctx, id);
            }
        }
        cancelled.processed = Some(pass);
        self.cancelled_primary = Some(cancelled);
        cancelled.primary_pending || cancelled.middle_stale
    }

    pub fn set_view(&mut self, view: View) {
        self.camera = Camera::Manual(view);
    }

    pub fn switch_map(&mut self, view: Option<View>) {
        self.close_palette();
        self.interrupt_primary();
        self.camera = view.map_or(Camera::Initial, Camera::Manual);
        self.drawn = None;
        self.surface_picture = Default::default();
        self.plan = Plan::default();
        self.inspection.previous = None;
        self.inspection.reveal = true;
    }

    // A height committed by a press can reveal a different auto-frame target.
    // Keep the clicked grid position, even if the height field now wraps.
    pub(crate) fn keep_initial_view(&mut self, viewport: Rect) {
        if let (Camera::Initial, Some((previous, mut view))) = (&self.camera, self.drawn) {
            view.center += (viewport.center() - previous.center()) / view.zoom;
            self.set_view(view);
        }
    }

    pub fn frame_map(&mut self) {
        self.camera = Camera::FrameMap;
    }

    pub fn frame_selection(&mut self, bounds: Rect) {
        self.camera = Camera::FrameSelection(bounds);
    }

    pub fn palette_open(&self) -> bool {
        !matches!(self.palette, Palette::Closed)
            || self
                .right_press
                .as_ref()
                .is_some_and(|press| press.ring.is_some())
    }

    pub(crate) fn right_active(&self) -> bool {
        self.right_press.is_some()
    }

    pub(crate) fn palette_owns_input(&self) -> bool {
        self.palette_open() || self.right_active()
    }

    pub fn request_palette(&mut self) {
        self.palette = Palette::Requested;
    }

    pub fn close_palette(&mut self) {
        self.palette = Palette::Closed;
        self.right_press = None;
    }

    pub(crate) fn cancel_right(&mut self) {
        self.right_press = None;
    }

    /// Other input owners can be recognized before the workspace is drawn.
    /// Cancel an already-owned gesture without replaying a press behind it.
    pub(crate) fn block_right_input(&mut self, pass: u64) {
        self.blocked_secondary_pass = Some(pass);
        if self.right_active() {
            self.blocked_map_press_pass = Some(pass);
            self.claim_right_pass(pass);
            self.cancel_right();
        }
    }

    pub(crate) fn claim_right_pass(&mut self, pass: u64) {
        self.claimed_right_pass = Some(pass);
    }

    pub(crate) fn right_claimed(&self, pass: u64) -> bool {
        self.claimed_right_pass == Some(pass) || self.right_active()
    }

    pub(crate) fn right_input_allowed(&self, pass: u64) -> bool {
        self.blocked_secondary_pass != Some(pass)
    }

    /// Before layout/action dispatch, admit only presses on the map the user saw.
    /// A paste placement already owned by the primary button keeps that owner.
    pub(crate) fn secondary_map_press(&self, ctx: &egui::Context) -> Option<usize> {
        if self.palette_open()
            || self.selecting.paste_pressed()
            || self.drawn.is_none()
            || !ctx.input(|i| {
                i.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::PointerButton {
                            button: egui::PointerButton::Secondary,
                            pressed: true,
                            ..
                        }
                    )
                })
            })
        {
            return None;
        }
        let map = ctx.read_response(MAP_VIEW.into())?;
        if !map.enabled() {
            return None;
        }
        let on_map = |pos: Pos2| {
            pos.is_finite()
                && map.interact_rect.contains(pos)
                && ctx.layer_id_at(pos) == Some(map.layer_id)
        };
        // Snapshot the events before hit testing: Context::input holds the
        // context lock, and layer_id_at also accesses the context.
        let events = ctx.input(|i| i.events.clone());
        // A primary press/release on a different control keeps that owner.
        if events.iter().any(|event| {
            matches!(*event,
                egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, .. }
                    if !on_map(pos))
                || matches!(event, egui::Event::AccessKitActionRequest(_))
        }) {
            return None;
        }
        // In paste mode the first primary/secondary map press owns the
        // placement or rotation/cancel gesture, respectively.
        for (index, event) in events.into_iter().enumerate() {
            match event {
                egui::Event::PointerButton {
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    ..
                } if self.selecting.pasting() => return None,
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Secondary,
                    pressed: true,
                    ..
                } if on_map(pos) => return Some(index),
                _ => {}
            }
        }
        None
    }

    pub(crate) fn right_has_other_control_press(&self, ctx: &egui::Context) -> bool {
        self.right_press.as_ref().is_some_and(|press| {
            ctx.input(|input| {
                input.events.iter().any(|event| {
                    matches!(*event, egui::Event::PointerButton {
                        pos, button: egui::PointerButton::Primary, pressed: true, ..
                    } if !press.frame.contains(pos))
                })
            })
        })
    }

    // Shortcuts run before layout. Test each press against the map the user saw,
    // not just the last pointer position or the layout after the shortcut.
    pub fn has_map_press(&self, ctx: &egui::Context) -> bool {
        if self.mode() == MapMode::Pencil
            && matches!(self.camera, Camera::Manual(view) if view.zoom < MIN_ZOOM)
        {
            return false;
        }
        let presses = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        ..
                    } => Some(*pos),
                    _ => None,
                })
                .collect::<Vec<_>>()
        });
        if presses.is_empty() {
            return false;
        }
        let Some(map) = ctx.read_response(MAP_VIEW.into()) else {
            return true;
        };
        map.enabled()
            && presses.into_iter().any(|pos| {
                map.interact_rect.contains(pos) && ctx.layer_id_at(pos) == Some(map.layer_id)
            })
    }

    /// A deliberate activation of a previously focused mode control can
    /// accompany a stale complete map click/release. Do not mistake a foreign
    /// GUI click (or an ambiguous mixed batch) for that map input.
    pub(crate) fn primary_batch_on_map(&self, ctx: &egui::Context) -> bool {
        let Some(map) = ctx.read_response(MAP_VIEW.into()).filter(|r| r.enabled()) else {
            return false;
        };
        let presses = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match *e {
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        ..
                    } => Some(pos),
                    _ => None,
                })
                .collect::<Vec<_>>()
        });
        !presses.is_empty()
            && presses.into_iter().all(|pos| {
                pos.is_finite()
                    && map.interact_rect.contains(pos)
                    && ctx.layer_id_at(pos) == Some(map.layer_id)
            })
    }

    /// The raw button eligibility for a new Move gesture. Pre-layout capture
    /// and the later logical gesture must agree: a stale middle release can
    /// permit protective hit correction, but cannot grant a new map drag.
    fn fresh_move_buttons(input: &egui::InputState) -> bool {
        use egui::{
            Event,
            PointerButton::{Extra1, Extra2, Middle, Primary, Secondary},
        };
        ![Middle, Secondary, Extra1, Extra2]
            .into_iter()
            .any(|button| input.pointer.button_down(button))
            && !input.raw.events.iter().any(|event| {
                matches!(event,
                Event::PointerButton { button, .. } if *button != Primary)
            })
    }

    /// egui derives its drag target using the final cursor position before the
    /// panels draw. Only a proven fresh Move press on the previously displayed
    /// map (or its replacement after a known stale primary-middle chord) may
    /// correct a newly misassigned divider drag. A refused or obsolete press
    /// must not resize a divider either.
    pub(crate) fn preclaim_move(&mut self, ctx: &egui::Context, allowed: bool) {
        use egui::{
            Event,
            PointerButton::{Middle, Primary},
        };
        let residual = self
            .cancelled_primary
            .is_some_and(|remainder| remainder.middle_stale && !remainder.middle_first);
        let old_primary = self.primary.is_some_and(|press| !press.middle_first);
        if self.drawn_mode != MapMode::Move && !residual {
            return;
        }
        let Some((frame, _)) = self.drawn else {
            return;
        };
        let id = egui::Id::new(MAP_VIEW);
        let Some(response) = ctx.read_response(id).filter(|r| r.enabled()) else {
            return;
        };
        let (press, held, released, alternating, conflict, fresh_buttons, clear) = ctx.input(|i| {
            // A held Move can resolve and a second press can begin in the
            // same native batch. Releasing clears egui's potential drag ID,
            // so the last still-held press needs the early hit correction.
            // Do not treat a duplicate down as a new gesture.
            let mut last = None;
            let mut released = false;
            let mut alternating = true;
            let mut old_pending = old_primary
                || self
                    .cancelled_primary
                    .is_some_and(|remainder| remainder.primary_pending && !remainder.middle_first);
            let mut down = (self.primary.is_some()
                || self
                    .cancelled_primary
                    .is_some_and(|remainder| remainder.primary_pending))
            .then_some(true);
            // Infer the prior bit only from the observed middle sequence
            // and final button state; actual provenance comes from the prior
            // accepted primary or our retained stale chord, not egui's final hit.
            let prior_middle = i
                .raw
                .events
                .iter()
                .find_map(|event| match *event {
                    Event::PointerButton {
                        button: Middle,
                        pressed,
                        ..
                    } => Some(!pressed),
                    _ => None,
                })
                .unwrap_or(i.pointer.middle_down());
            let mut stale_middle = prior_middle && (residual || old_primary);
            let mut independent_middle_event = false;
            for event in &i.raw.events {
                if let Event::PointerButton {
                    button,
                    pos,
                    pressed,
                    ..
                } = *event
                {
                    match button {
                        Primary => {
                            alternating &= down != Some(pressed);
                            down = Some(pressed);
                            if pressed {
                                last = Some(pos);
                            } else {
                                released = true;
                                old_pending = false;
                            }
                        }
                        Middle => {
                            if pressed {
                                stale_middle = old_pending;
                                independent_middle_event |= !old_pending;
                            } else {
                                independent_middle_event |= !stale_middle;
                                stale_middle = false;
                            }
                        }
                        _ => {}
                    }
                }
            }
            stale_middle &= i.pointer.middle_down();
            // Never preempt an independent middle or another button. Middle
            // that survived the old accepted primary is a stale competing
            // button; protect a latest map press even if that press is denied.
            let conflict = [
                egui::PointerButton::Secondary,
                egui::PointerButton::Extra1,
                egui::PointerButton::Extra2,
            ]
            .into_iter()
            .any(|b| i.pointer.button_down(b))
                || i.raw.events.iter().any(|e| {
                    matches!(e,
                    Event::PointerButton { button, .. } if *button != Primary && *button != Middle)
                })
                || independent_middle_event
                || i.pointer.middle_down() && !stale_middle;
            let clear = i.focused
                && !i.any_touches()
                && !i.raw.events.iter().any(|e| {
                    matches!(
                        e,
                        Event::PointerGone
                            | Event::WindowFocused(false)
                            | Event::AccessKitActionRequest(_)
                    )
                });
            (
                last,
                i.pointer.primary_down() && down == Some(true),
                released,
                alternating,
                conflict,
                Self::fresh_move_buttons(i),
                clear,
            )
        });
        if conflict
            || !press.is_some_and(|pos| {
                pos.is_finite()
                    && frame.contains(pos)
                    && response.interact_rect.contains(pos)
                    && ctx.layer_id_at(pos) == Some(response.layer_id)
            })
        {
            return;
        }
        let pass = ctx.cumulative_pass_nr();
        let allowed = allowed && clear && alternating && self.mode() == MapMode::Move;
        if !allowed {
            self.refused_move_pass = Some(pass);
        }
        // Completed clicks still get the refusal above. Only a truthful
        // still-held press may replace a prospective egui drag target.
        if !held || !alternating {
            return;
        }
        let claim = allowed && fresh_buttons;
        let previous_stop = ctx.drag_stopped_id();
        match ctx.dragged_id() {
            Some(current) if current == id => {
                if !claim {
                    Self::stop_owned_map_drag(ctx, id);
                }
            }
            None => {
                if claim {
                    // set_dragged_id with no current drag preserves an earlier
                    // stop, while replacing the potential target.
                    ctx.set_dragged_id(id);
                } else {
                    ctx.stop_dragging();
                }
            }
            Some(current) if ctx.drag_started_id() == Some(current) => {
                // A newly misassigned target must be neither dragged nor
                // stopped (Panels resize on both). Restore the true previous
                // stop, or use Map View as the harmless stop if there was none,
                // then assign the latest proven primary press to Map View.
                ctx.set_dragged_id(previous_stop.unwrap_or(id));
                ctx.stop_dragging();
                if claim {
                    ctx.set_dragged_id(id);
                }
            }
            Some(_) if released => {
                // The release and new press can leave the same egui dragged
                // ID before and after its aggregate hit-test, so it reports
                // neither a stop nor a start. The ordered release proves the
                // old owner ended. Keep its real stop and replace only the
                // newest potential drag.
                ctx.stop_dragging();
                if claim {
                    ctx.set_dragged_id(id);
                }
            }
            _ => self.refused_move_pass = Some(pass), // An uninterrupted foreign drag is not ours.
        }
    }

    /// Pointer and Move accept only a primary gesture actually begun in their
    /// mode on the displayed map. In particular a release after a mode change
    /// cannot pick, and a drag starting on another control cannot move the map.
    /// The accepted gesture reserves navigation for its entire resolving pass.
    fn non_pencil_primary(
        &mut self,
        response: &egui::Response,
        frame: Rect,
        view: &mut View,
        surface_key: custom_surfaces::PictureKey,
        allowed: bool,
    ) -> (bool, Option<InspectRelease>) {
        use egui::{
            Event,
            PointerButton::{Middle, Primary},
        };
        let ctx = &response.ctx;
        let mode = self.mode();
        let (events, down, middle_down, fresh_buttons) = ctx.input(|i| {
            (
                i.events.clone(),
                i.pointer.primary_down(),
                i.pointer.middle_down(),
                Self::fresh_move_buttons(i),
            )
        });
        // A true middle-first Pointer keeps that provenance until the
        // old independent middle ends. The Pointer's own ordinary release
        // may clear egui's shared ID (inherited), but is still its normal
        // resolution, not a newly canceled primary-first chord.
        let middle_first = mode == MapMode::Pointer
            && self
                .cancelled_primary
                .is_none_or(|remainder| !remainder.middle_stale)
            && Self::established_map_middle(ctx, response.id);
        if let Some(press) = &mut self.primary {
            let own_release = events.iter().any(|e| {
                matches!(
                    e,
                    Event::PointerButton {
                        button: Primary,
                        pressed: false,
                        ..
                    }
                )
            });
            let middle_ended = !middle_down || events.iter().any(|e| matches!(e,
                Event::PointerButton { button: Middle, .. }
                | Event::WindowFocused(false) | Event::PointerGone
            ) || matches!(e, Event::PointerButton { button, pressed: false, .. } if *button != Primary));
            press.middle_first &= !middle_ended && (middle_first || own_release);
        }
        let mut owned = self.primary.is_some();
        if !allowed
            || self.primary.is_some_and(|press| press.frame != frame)
            || events
                .iter()
                .any(|e| matches!(e, Event::PointerGone | Event::WindowFocused(false)))
        {
            self.cancel_non_pencil_primary();
            return (owned, None);
        }
        let on_map = |pos: Pos2| {
            pos.is_finite()
                && response.interact_rect.contains(pos)
                && ctx.layer_id_at(pos) == Some(response.layer_id)
        };
        // No new primary Move drag may supersede a middle-button gesture.
        // An already-owned primary drag pans once, regardless of middle state.
        let fresh_allowed = self.drawn_mode == mode
            && self.drawn.is_some_and(|(seen, _)| seen == frame)
            && (mode != MapMode::Move || fresh_buttons);
        // egui supplies only one aggregate click target per pass. Avoid
        // retargeting it if multiple complete primary gestures coalesce.
        let ambiguous_pick = mode == MapMode::Pointer
            && events
                .iter()
                .filter(|event| {
                    matches!(
                        event,
                        Event::PointerButton {
                            button: Primary,
                            pressed: false,
                            ..
                        }
                    )
                })
                .count()
                > 1;
        let mut picked = None;
        let mut delta = Vec2::ZERO;
        let last_middle_press = events.iter().rposition(|event| {
            matches!(
                event,
                Event::PointerButton {
                    button: Middle,
                    pressed: true,
                    ..
                }
            )
        });
        for (index, event) in events.into_iter().enumerate() {
            match event {
                Event::PointerButton {
                    pos,
                    button: Primary,
                    pressed: true,
                    ..
                } => {
                    if self.primary.is_some() || !fresh_allowed || !on_map(pos) {
                        self.cancel_non_pencil_primary();
                        break;
                    }
                    owned = true;
                    self.primary = Some(PrimaryPress {
                        frame,
                        at: pos,
                        pass: ctx.cumulative_pass_nr(),
                        custom_picture: self.surface_picture.capture(surface_key),
                        middle_first,
                    });
                }
                Event::PointerMoved(pos) => {
                    if let Some(press) = self.primary.as_mut() {
                        if !pos.is_finite() {
                            self.cancel_non_pencil_primary();
                            return (owned, None);
                        }
                        delta += pos - press.at;
                        press.at = pos;
                    }
                }
                Event::PointerButton {
                    pos,
                    button: Primary,
                    pressed: false,
                    ..
                } => {
                    if self.primary.is_some() && !pos.is_finite() {
                        self.cancel_non_pencil_primary();
                        return (owned, None);
                    }
                    if let Some(press) = self.primary.take() {
                        delta += pos - press.at;
                        if !press.middle_first
                            && middle_down
                            && last_middle_press.is_none_or(|middle| middle < index)
                        {
                            // The old primary resolved normally. Only its
                            // still-held competing middle remains stale;
                            // no drag is revoked and its last delta commits.
                            self.cancelled_primary = Some(CancelledPrimary {
                                accepted_pass: press.pass,
                                processed: Some(ctx.cumulative_pass_nr()),
                                primary_pending: false,
                                middle_stale: true,
                                middle_first: false,
                            });
                        }
                        if mode == MapMode::Pointer
                            && !ambiguous_pick
                            && on_map(pos)
                            && response.clicked_by(Primary)
                        {
                            picked = Some(InspectRelease {
                                pos,
                                custom_picture: press.custom_picture,
                            });
                        }
                    } else if !on_map(pos) {
                        break; // Earlier foreign release owns this pass.
                    }
                }
                _ => {}
            }
        }
        if !down && self.primary.is_some() {
            // Lost release: the motion accompanying it is not an owned drag.
            self.cancel_non_pencil_primary();
            return (owned, None);
        }
        if mode == MapMode::Move && delta != Vec2::ZERO {
            let center = view.center - delta / view.zoom;
            if center.is_finite() {
                view.center = center;
                self.set_view(*view);
            }
        }
        (owned, picked)
    }

    /// Right gestures own the whole map pass, not the aggregate egui click
    /// flag (which may describe a different press/release later in the batch).
    /// Return None only if this pass was never owned by a right gesture.
    #[allow(clippy::too_many_arguments)]
    fn right_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        frame: Rect,
        session: &mut Session,
        message: &mut Option<String>,
        keys: &crate::shortcuts::Keymap,
        surface_key: custom_surfaces::PictureKey,
        allowed: bool,
        blocked: bool,
    ) -> Option<(MapInteraction, Option<Pos2>)> {
        use egui::{
            Event,
            PointerButton::{Primary, Secondary},
        };
        let ctx = ui.ctx();
        let mut owned = self.right_claimed(ctx.cumulative_pass_nr());
        if !owned
            && !ui.input(|i| {
                i.events.iter().any(|event| {
                    matches!(
                        event,
                        Event::PointerButton {
                            button: Secondary,
                            pressed: true,
                            ..
                        }
                    )
                })
            })
        {
            return None;
        }
        let (now, events, down, escape, focused) = ui.input(|input| {
            (
                input.time,
                input.events.clone(),
                input.pointer.secondary_down(),
                input.key_pressed(egui::Key::Escape),
                input.focused && !input.events.contains(&Event::WindowFocused(false)),
            )
        });
        if blocked || !allowed || !focused || escape {
            self.cancel_right();
            return owned.then_some((MapInteraction::None, None));
        }
        let on_map = |pos: Pos2| {
            pos.is_finite()
                && response.interact_rect.contains(pos)
                && ctx.layer_id_at(pos) == Some(response.layer_id)
        };
        if self.right_press.as_ref().is_some_and(|press| {
            press.frame != frame
                || press.map != session.map_id()
                || press.revision != session.revision()
                || press.level != session.elevation
                || (press.mode == RightMode::Paste) != self.selecting.pasting()
        }) {
            self.cancel_right();
            return Some((MapInteraction::None, None));
        }
        // Preserve a held primary paste's displayed placement. Likewise refuse a
        // new secondary gesture alongside a primary press on a different panel.
        let accept_press = !self.selecting.paste_pressed()
            && !events.iter().any(|event| {
                matches!(*event, Event::PointerButton { pos, button: Primary, .. }
                if !on_map(pos))
                    || matches!(event, Event::AccessKitActionRequest(_))
            });
        let mut earlier_primary_press = false;
        let mut result = MapInteraction::None;
        let mut paste_hover = None;
        for event in events {
            match event {
                Event::PointerButton {
                    pos,
                    button: Secondary,
                    pressed: true,
                    ..
                } => {
                    if self.right_press.is_some() {
                        self.cancel_right();
                        continue;
                    }
                    if !accept_press
                        || !on_map(pos)
                        || self.claimed_right_pass != Some(ctx.cumulative_pass_nr())
                        || (self.selecting.pasting() && earlier_primary_press)
                    {
                        continue;
                    }
                    let Some((seen, old_view)) = self.drawn else {
                        continue;
                    };
                    if seen != frame || !seen.contains(pos) {
                        continue;
                    }
                    owned = true;
                    let paste = self.selecting.pasting() && session.clipboard().is_some();
                    if !paste {
                        session.cancel_stroke();
                        self.interrupt_primary();
                    }
                    // There are no per-event timestamps in the ordered native batch.
                    // The observed press and a split-pass release use egui's monotonic
                    // time; a press+release first seen together is a short click.
                    self.right_press = Some(RightPress {
                        mode: if paste {
                            RightMode::Paste
                        } else {
                            RightMode::Mark
                        },
                        origin: pos,
                        position: pos,
                        world: old_view.to_world(seen, pos),
                        zoom: old_view.zoom,
                        frame,
                        map: session.map_id(),
                        revision: session.revision(),
                        level: session.elevation,
                        custom_picture: self.surface_picture.capture(surface_key),
                        deadline: now
                            + if paste {
                                palette::CANCEL_PASTE_AFTER
                            } else {
                                palette::OPEN_AFTER
                            },
                        moved: false,
                        ring: None,
                    });
                }
                Event::PointerButton {
                    button: Primary,
                    pressed: true,
                    ..
                } => {
                    earlier_primary_press = true;
                }
                Event::PointerMoved(pos) => {
                    if self
                        .right_press
                        .as_mut()
                        .is_some_and(|press| !press.motion(pos))
                    {
                        self.cancel_right();
                    }
                }
                Event::PointerGone => self.cancel_right(),
                Event::PointerButton {
                    pos,
                    button: Secondary,
                    pressed: false,
                    ..
                } => {
                    let Some(mut press) = self.right_press.take() else {
                        continue;
                    };
                    if !press.motion(pos) {
                        continue;
                    }
                    match press.mode {
                        RightMode::Cancelled => {}
                        RightMode::Paste => {
                            // Check time on release too: the scheduled repaint may
                            // not have run yet. Long release can never rotate.
                            if now >= press.deadline {
                                self.selecting.stop_pasting();
                                *message = Some("Stopped pasting".into());
                            } else {
                                session.rotate_clipboard();
                                paste_hover = on_map(pos).then_some(pos);
                            }
                        }
                        RightMode::Mark => {
                            if let Some(ring) = press.ring {
                                // At an edge clamping can put the original cursor in a
                                // sector: it still takes deliberate movement to choose.
                                if let Some(tool) = press.moved.then(|| ring.hit(pos)).flatten() {
                                    session.tool = tool;
                                    self.change_mode(session, MapMode::Pencil);
                                }
                            } else if now < press.deadline && !press.moved && on_map(pos) {
                                let custom = self.surface_picture.hits(
                                    surface_key,
                                    press.custom_picture,
                                    press.origin,
                                );
                                self.inspection
                                    .pick(session, press.world, press.zoom, custom);
                                result = MapInteraction::RightSelection;
                            }
                            // A delayed release at/after the deadline, before the
                            // menu actually appeared, is canceled, never a short click.
                        }
                    }
                }
                _ => {}
            }
        }
        // Lost release: stop, rather than promoting a dead press into a menu.
        if !down {
            self.cancel_right();
        }
        if let Some(press) = &mut self.right_press {
            match press.mode {
                RightMode::Paste if now >= press.deadline => {
                    self.selecting.stop_pasting();
                    *message = Some("Stopped pasting".into());
                    press.mode = RightMode::Cancelled;
                }
                RightMode::Mark if now >= press.deadline => {
                    if press.ring.is_none() {
                        press.ring = Ring::new(frame, press.origin);
                    }
                    if let Some(ring) = press.ring {
                        let hot = press.moved.then(|| ring.hit(press.position)).flatten();
                        palette::draw(ctx, frame, ring, session.tool, hot, keys, false);
                    }
                }
                RightMode::Mark | RightMode::Paste => {
                    if press.mode == RightMode::Paste {
                        paste_hover = on_map(press.position).then_some(press.position);
                    }
                    ctx.request_repaint_after_secs((press.deadline - now) as f32);
                }
                RightMode::Cancelled => {}
            }
        }
        if owned {
            // The first returned repaint also reveals the changed Inspector.
            if result == MapInteraction::RightSelection {
                ctx.request_repaint();
            }
            return Some((result, paste_hover));
        }
        None
    }

    /// A marker or right selection also reopens the relevant workspace panels.
    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
        session: &mut Session,
        message: &mut Option<String>,
        keys: &crate::shortcuts::Keymap,
        outliner_open: bool,
        controls: impl Into<MapViewControls>,
    ) -> MapInteraction {
        let controls = controls.into();
        if self.selecting.pasting()
            && (!matches!(self.palette, Palette::Closed) || self.mode() != MapMode::Pencil)
        {
            self.selecting.stop_pasting();
            *message = Some("Stopped pasting".into());
        }
        let level = controls.elevation.unwrap_or(session.elevation);
        let layers = Layers {
            level,
            outliner_open,
        };
        let size = ui.available_size();
        let (_, rect) = ui.allocate_space(size);
        let frame = ui.layout().align_size_within_rect(size, rect);
        let switched = self
            .map
            .replace(session.map_id())
            .is_some_and(|map| map != session.map_id());
        self.plan.rebuild(session, level, self.color_elevations);
        let map_bounds = || {
            custom_surfaces::frame_bounds(
                session.map().dungeon(),
                session.elevation,
                self.plan.bounds,
            )
        };
        let mut view = match self.camera {
            Camera::Initial => initial_view(frame, map_bounds()),
            Camera::FrameMap => fit(frame, map_bounds()),
            Camera::FrameSelection(bounds) => fit(frame, Some(bounds)),
            Camera::Manual(view) => view,
        };
        if matches!(self.camera, Camera::FrameMap | Camera::FrameSelection(_)) {
            self.set_view(view);
        }

        let surface_key = custom_surfaces::PictureKey::new(
            session,
            frame,
            view,
            ui.clip_rect(),
            level,
            self.color_elevations,
        );
        // Input in this pass still belongs to the map the user saw.
        if switched || !ui.is_enabled() {
            self.close_palette();
            self.interrupt_primary();
            self.settle_cancelled_primary(ui.ctx());
            // Register this frame's new visible map even though the previous
            // map's input was refused; the next fresh click can hit it.
            ui.interact(rect, MAP_VIEW.into(), Sense::click_and_drag());
            self.paint(ui, frame, view, session, None, layers);
            return MapInteraction::None;
        }
        // A shortcut may already have dismissed the palette before this drag's release.
        let blocked = self.blocked_map_press_pass == Some(ui.ctx().cumulative_pass_nr());
        let opening = matches!(self.palette, Palette::Requested);
        if opening || blocked {
            session.cancel_stroke();
            self.interrupt_primary();
        }
        self.settle_cancelled_primary(ui.ctx());
        let response = ui.interact(rect, MAP_VIEW.into(), Sense::click_and_drag());
        if opening {
            self.cancel_right();
            let anchor = response.hover_pos().unwrap_or(frame.center());
            self.palette = Palette::Open(crate::palette::Popup::new(anchor));
        }
        if let Palette::Open(popup) = &mut self.palette {
            match crate::palette::show(ui.ctx(), frame, popup, session.tool, keys) {
                Outcome::Chosen(tool) => {
                    session.tool = tool;
                    self.change_mode(session, MapMode::Pencil);
                }
                Outcome::Dismissed => self.close_palette(),
                Outcome::Open => {}
            }
            self.paint(ui, frame, view, session, None, layers);
            return MapInteraction::None;
        }
        if let Some((outcome, paste_hover)) = self.right_input(
            ui,
            &response,
            frame,
            session,
            message,
            keys,
            surface_key,
            controls.secondary_enabled,
            blocked,
        ) {
            self.settle_cancelled_primary(ui.ctx());
            // Preserve the live ghost at the owning press/motion/release.
            // This is only a read-only placement preview, not map input.
            let hover = paste_hover
                .filter(|_| self.selecting.pasting())
                .map(|pos| view.to_world(frame, pos))
                .map(|pos| (pos.x, pos.y));
            self.paint(ui, frame, view, session, hover, layers);
            return outcome;
        }

        let (events, down) = ui.input(|i| {
            let events: Vec<_> = i
                .events
                .iter()
                .filter(|event| {
                    matches!(
                        event,
                        egui::Event::PointerMoved(_)
                            | egui::Event::PointerButton {
                                button: egui::PointerButton::Primary,
                                ..
                            }
                    )
                })
                .cloned()
                .collect();
            (events, i.pointer.primary_down())
        });
        // A pass may contain navigation and a press. The press belongs to the view before it.
        let editable = view.zoom >= MIN_ZOOM;
        let on_map = |pos| {
            response.interact_rect.contains(pos)
                && ui.ctx().layer_id_at(pos) == Some(response.layer_id)
        };
        let pressed_on_map = events.iter().any(|event| {
            matches!(event, egui::Event::PointerButton { pos, pressed: true, .. } if on_map(*pos))
        });
        let mode = self.mode();
        let non_pencil = mode != MapMode::Pencil;
        let (primary_owned, inspect_release) = if non_pencil {
            let allowed = !blocked
                && controls.navigation_enabled
                && (mode != MapMode::Move
                    || controls.move_enabled
                        && self.refused_move_pass != Some(ui.ctx().cumulative_pass_nr()));
            self.non_pencil_primary(&response, frame, &mut view, surface_key, allowed)
        } else {
            (false, None)
        };
        self.drawing &= session.stroke().is_some();
        let drawing = !non_pencil
            && (self.drawing
                || (editable && pressed_on_map)
                || self.selecting.marquee_active()
                || self.selecting.paste_pressed());
        let can_navigate = !drawing && !primary_owned && !(non_pencil && pressed_on_map);
        // A new left press is refused by Move while a middle gesture owns
        // Map View. It must not steal that already-established middle delta.
        // Do not infer a new middle owner from a simultaneous press or alter
        // egui's existing shared-button release behavior.
        let middle = response.dragged_by(egui::PointerButton::Middle);
        let established_middle = mode == MapMode::Move
            && middle
            && ui.ctx().drag_started_id() != Some(response.id)
            && !ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Middle));
        let cancelled_chord = self.settle_cancelled_primary(ui.ctx());
        if middle
            && !cancelled_chord
            && (can_navigate || established_middle && !primary_owned && !blocked)
        {
            view.center -= response.drag_delta() / view.zoom;
            self.set_view(view);
        }
        if can_navigate && controls.navigation_enabled {
            if let Some(step) = controls.zoom {
                view.zoom_about(frame, frame.center(), step.factor());
                self.set_view(view);
            } else if let Some(hover) = response
                .hover_pos()
                .filter(|&at| response.contains_pointer() && on_map(at))
            {
                if scroll_view(ui, frame, hover, &mut view) {
                    self.set_view(view);
                }
            }
        }

        self.diagnostics
            .refresh(session, outliner_open.then_some(&self.inspection));
        if !blocked && !drawing {
            self.diagnostics
                .hover(&response, frame, view, self.inspection.picking());
        }
        if self.inspection.picking() {
            let mut picked_marker = false;
            if let Some(InspectRelease {
                pos,
                custom_picture: pressed_picture,
            }) = inspect_release
            {
                if let Some(index) = self.diagnostics.marker_at(frame, view, pos) {
                    self.diagnostics
                        .select(index, None, session, &mut self.inspection);
                    picked_marker = true;
                } else {
                    let current = custom_surfaces::PictureKey::new(
                        session,
                        frame,
                        view,
                        ui.clip_rect(),
                        level,
                        self.color_elevations,
                    );
                    let custom = self.surface_picture.hits(current, pressed_picture, pos);
                    self.inspection
                        .pick(session, view.to_world(frame, pos), view.zoom, custom);
                }
                ui.ctx().request_repaint();
            }
            self.paint(ui, frame, view, session, None, layers);
            return if picked_marker {
                MapInteraction::Marker
            } else {
                MapInteraction::None
            };
        }

        if mode == MapMode::Move {
            if response.hovered() || self.move_active() {
                ui.ctx().set_cursor_icon(if self.move_active() {
                    egui::CursorIcon::Grabbing
                } else {
                    egui::CursorIcon::Grab
                });
            }
            self.paint(ui, frame, view, session, None, layers);
            return MapInteraction::None;
        }

        // A drag across a sparse overview could otherwise expand to billions of cells.
        if view.zoom < MIN_ZOOM {
            self.paint(ui, frame, view, session, None, layers);
            ui.painter_at(frame).text(
                frame.center_top() + vec2(0.0, 8.0),
                egui::Align2::CENTER_TOP,
                "Zoom in to edit",
                egui::FontId::proportional(14.0),
                HOVER_SIDE,
            );
            return MapInteraction::None;
        }
        let pointer = |pos: Pos2| {
            let world = view.to_world(frame, pos);
            (world.x, world.y)
        };
        for event in events {
            match event {
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers,
                } if editable && on_map(pos) => {
                    // Pointer events can predate a shortcut or loss of focus in the same pass.
                    if blocked {
                        continue;
                    }
                    if self.selecting.pasting() {
                        self.selecting.press_paste();
                        self.set_view(view);
                    } else if session.tool == Tool::Select {
                        let (x, z) = pointer(pos);
                        let cell = (x.floor() as i32, z.floor() as i32);
                        self.selecting.begin_marquee(session.map_id(), cell);
                        *message = None;
                        self.set_view(view);
                    } else if modifiers.shift {
                        *message = Some("Directional corridors arrive in P4".into());
                    } else if session.tool == Tool::Fill {
                        *message = session.fill(pointer(pos)).err().map(|err| {
                            let reason = match err {
                                FillError::Elevation => "this elevation is read-only".into(),
                                FillError::Edit(err) => crate::diagnoses::edit_reason(err),
                                err => err.to_string(),
                            };
                            format!("Could not fill because {reason}")
                        });
                        self.set_view(view);
                    } else {
                        session.begin_stroke_with_axis(pointer(pos), modifiers.ctrl);
                        *message = None;
                        self.drawing = session.stroke().is_some();
                        self.set_view(view);
                    }
                }
                egui::Event::PointerMoved(pos) if self.selecting.marquee_active() => {
                    let (x, z) = pointer(pos.clamp(frame.min, frame.max));
                    self.selecting
                        .extend_marquee((x.floor() as i32, z.floor() as i32));
                }
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    ..
                } if self.selecting.marquee_active() => {
                    let (x, z) = pointer(pos.clamp(frame.min, frame.max));
                    self.selecting
                        .extend_marquee((x.floor() as i32, z.floor() as i32));
                    *message = self.selecting.finish_marquee(session);
                }
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    ..
                } if self.selecting.paste_pressed() => {
                    self.selecting.release_paste();
                    if on_map(pos) {
                        *message =
                            crate::selection::place(session, &mut self.selecting, pointer(pos));
                    }
                }
                egui::Event::PointerMoved(pos) if self.drawing => {
                    session.extend_stroke(pointer(pos.clamp(frame.min, frame.max)));
                }
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    ..
                } if self.drawing => {
                    session.extend_stroke(pointer(pos.clamp(frame.min, frame.max)));
                    self.drawing = false;
                    if let Err(err) = session.finish_stroke() {
                        *message = Some(format!(
                            "Stroke rejected: {}",
                            crate::diagnoses::edit_reason(err)
                        ));
                    }
                }
                // egui can drop a panel click when a map click follows in this pass.
                // Finish real strokes above, then require a fresh press after a panel release.
                egui::Event::PointerButton {
                    pos,
                    pressed: false,
                    ..
                } if !on_map(pos) => break,
                _ => {}
            }
        }
        if self.drawing && !down {
            self.drawing = false;
            session.cancel_stroke();
        }
        if !down {
            // A release this pass did not see, such as one lost with focus, places nothing.
            self.selecting.interrupt();
        }
        self.plan.rebuild(session, level, self.color_elevations);

        let hover = response
            .hover_pos()
            .filter(|_| !blocked)
            .map(pointer)
            .or(self.scripted_pointer);
        self.paint(ui, frame, view, session, hover, layers);
        MapInteraction::None
    }

    pub fn grid_visible(&self, view: View) -> bool {
        self.show_grid && view.zoom >= 8.
    }

    fn paint(
        &mut self,
        ui: &egui::Ui,
        frame: Rect,
        view: View,
        session: &Session,
        hover: Option<(f32, f32)>,
        layers: Layers,
    ) {
        let Layers {
            level: brush,
            outliner_open,
        } = layers;
        self.drawn = Some((frame, view));
        self.drawn_mode = self.mode();
        self.inspection.refresh(session);
        let visible = Rect::from_min_max(
            view.to_world(frame, frame.min),
            view.to_world(frame, frame.max),
        );
        let mut mesh = Mesh::default();
        mesh.add_colored_rect(frame, BACKGROUND);
        let active = if self.color_elevations {
            elevation_color(brush)
        } else if view.zoom < MIN_ZOOM {
            HOVER
        } else {
            FLOOR
        };
        let draw = |mesh: &mut Mesh, floor: Rect, color| {
            if floor.intersects(visible) {
                let mut rect = view.rect_to_screen(frame, floor);
                if view.zoom < MIN_ZOOM {
                    rect = Rect::from_center_size(rect.center(), rect.size().max(Vec2::splat(4.0)));
                }
                mesh.add_colored_rect(rect, color);
            }
        };
        for &(floor, color) in &self.plan.ghosts {
            draw(&mut mesh, floor, color);
        }
        // The reference's fill goes between the neighbor bands and the active floors, so it
        // never tints a floor of the open map.
        self.comparisons
            .paint_under(&mut mesh, session, brush, frame, view, visible);
        for &(floor, _) in &self.plan.floors {
            draw(&mut mesh, floor, active);
        }
        if self.grid_visible(view) {
            let line = 1.0;
            for x in visible.min.x.floor() as i32..=visible.max.x.ceil() as i32 {
                let sx = view.to_screen(frame, pos2(x as f32, 0.0)).x;
                mesh.add_colored_rect(
                    Rect::from_min_max(pos2(sx, frame.min.y), pos2(sx + line, frame.max.y)),
                    GRID,
                );
            }
            for z in visible.min.y.floor() as i32..=visible.max.y.ceil() as i32 {
                let sz = view.to_screen(frame, pos2(0.0, z as f32)).y;
                mesh.add_colored_rect(
                    Rect::from_min_max(pos2(frame.min.x, sz), pos2(frame.max.x, sz + line)),
                    GRID,
                );
            }
        }
        // Reference edges: above the grid and the active floors, below every active wall,
        // preview and marker.
        self.comparisons
            .paint_over(&mut mesh, session, frame, view, visible);
        let surface_key = custom_surfaces::PictureKey::new(
            session,
            frame,
            view,
            ui.clip_rect(),
            brush,
            self.color_elevations,
        );
        self.surface_picture =
            custom_surfaces::Picture::draw(&mut mesh, session.map().dungeon(), surface_key);
        if let Some(stroke) = session.stroke() {
            let color = match stroke.tool() {
                Tool::Floor if self.color_elevations => Color32::from_rgb(192, 252, 160),
                Tool::Floor => STROKE_PAINT,
                Tool::Erase if self.color_elevations => Color32::from_rgb(255, 181, 164),
                _ => STROKE_ERASE,
            };
            if let Some([(left, top), (right, bottom)]) = stroke.cell_rectangle() {
                let area = Rect::from_min_max(
                    pos2(left as f32, top as f32),
                    pos2(right as f32 + 1.0, bottom as f32 + 1.0),
                );
                if stroke.tool() == Tool::Erase {
                    for &(floor, level) in &self.plan.floors {
                        if level != brush {
                            continue;
                        }
                        let overlap = floor.intersect(area).intersect(visible);
                        if overlap.is_positive() {
                            mesh.add_colored_rect(view.rect_to_screen(frame, overlap), color);
                        }
                    }
                } else {
                    mesh.add_colored_rect(
                        view.rect_to_screen(frame, area),
                        color.gamma_multiply(if self.color_elevations { 0.85 } else { 0.7 }),
                    );
                }
            } else {
                for &(x, z) in stroke.cells() {
                    let cell = Rect::from_min_size(pos2(x as f32, z as f32), vec2(1.0, 1.0));
                    if cell.intersects(visible) {
                        mesh.add_colored_rect(view.rect_to_screen(frame, cell), color);
                    }
                }
            }
        }
        let thickness = (0.1 * view.zoom).max(2.0);
        let margin = thickness / view.zoom;
        let preview = session.stroke().into_iter().flat_map(|stroke| {
            let (color, style) = match stroke.tool() {
                Tool::Wall => boundary_look(BoundaryKind::Wall),
                Tool::Door => boundary_look(BoundaryKind::Door),
                Tool::Opening => boundary_look(BoundaryKind::Opening),
                Tool::Floor => (STROKE_PAINT, Style::Thin),
                _ => (STROKE_CLEAR, Style::Thin),
            };
            stroke
                .edges()
                .iter()
                .map(move |&edge| segment(edge, color, style))
        });
        let walls = self.plan.walls.iter().map(|&(edge, kind)| {
            let (color, style) = boundary_look(kind);
            segment(edge, color, style)
        });
        for wall in walls.chain(preview) {
            let extent = Rect::from_two_pos(wall.a, wall.b).expand(margin);
            if !extent.intersects(visible) {
                continue;
            }
            let a = view.to_screen(frame, wall.a);
            let b = view.to_screen(frame, wall.b);
            let thin = (thickness * 0.5).max(1.5);
            let bar = |from: f32, to: f32, width: f32| {
                let half = if a.x == b.x {
                    vec2(width / 2.0, 0.0)
                } else {
                    vec2(0.0, width / 2.0)
                };
                Rect::from_two_pos(a.lerp(b, from), a.lerp(b, to)).expand2(half)
            };
            match wall.style {
                Style::Solid => mesh.add_colored_rect(bar(0.0, 1.0, thickness), wall.color),
                Style::Thin => mesh.add_colored_rect(bar(0.0, 1.0, thin), wall.color),
                Style::Door => {
                    mesh.add_colored_rect(bar(0.0, 0.2, thickness), wall.color);
                    mesh.add_colored_rect(bar(0.8, 1.0, thickness), wall.color);
                    mesh.add_colored_rect(bar(0.2, 0.8, thin), wall.color);
                }
            }
        }
        let painter = ui.painter_at(frame);
        painter.add(egui::Shape::mesh(mesh));
        self.diagnostics
            .refresh(session, outliner_open.then_some(&self.inspection));
        self.diagnostics
            .paint(&painter, frame, view, visible, session, brush);
        self.comparisons.legend(&painter, frame, session, active);
        let outline_rect = |edge: Edge| {
            let [[ax, az], [bx, bz]] = edge.endpoints();
            Rect::from_two_pos(
                view.to_screen(frame, pos2(ax as f32, az as f32)),
                view.to_screen(frame, pos2(bx as f32, bz as f32)),
            )
            .expand(thickness / 2.0 + 2.0)
        };
        let outline_width = 1.5;
        let outline = |edge: Edge, color| {
            painter.rect_stroke(
                outline_rect(edge),
                0.0,
                egui::Stroke::new(outline_width, color),
                egui::StrokeKind::Outside,
            );
        };
        if outliner_open {
            if let Some(target) = self.inspection.current(session) {
                let map = session.map().dungeon();
                let color = if self.inspection.picking() {
                    HOVER_SIDE
                } else {
                    HOVER_SIDE.gamma_multiply(0.55)
                };
                draw_target(&painter, frame, view, map, target, color, outline);
                if let Some(level) = target.level(map).filter(|&level| level != brush) {
                    painter.text(
                        frame.left_top() + vec2(8., 8.),
                        egui::Align2::LEFT_TOP,
                        format!("Selected elevation {}", display_elevation(level)),
                        egui::FontId::proportional(14.),
                        HOVER_SIDE,
                    );
                }
            }
        }
        let reserved = self
            .selecting
            .paint(&painter, frame, view, session, hover, brush);
        if self.mode() != MapMode::Pencil || self.selecting.pasting() {
            return;
        }
        if let Some(stroke) = session.stroke().filter(|s| s.tool() == Tool::Door) {
            for &edge in stroke.edges() {
                outline(edge, HOVER_SIDE);
            }
            return;
        }
        // Compute the stock hover highlight once. The Floor readout keeps
        // that same footprint clear, including wider brushes and all actual
        // stamped Finish-only edges, rather than just the cell under the mouse.
        let cell_highlight = hover.filter(|_| !session.paints_sides()).map(|point| {
            let size = if session.tool == Tool::Fill || session.brush_shape == BrushShape::Rectangle
            {
                BrushSize::One
            } else {
                session.brush_size
            };
            let offset = size.offsets().start as f32;
            let cell = Rect::from_min_size(
                pos2(point.0.floor() + offset, point.1.floor() + offset),
                Vec2::splat(size.width() as f32),
            );
            (point, view.rect_to_screen(frame, cell))
        });
        let side_hover = hover.filter(|_| session.paints_sides() && session.stroke().is_none());
        let side_preview = side_hover.and_then(|point| session.preview_stroke_at(point, brush));
        let side_edges = side_preview
            .as_ref()
            .map_or(&[][..], |stroke| stroke.edges());

        if let Some(point) = hover {
            let hint = match session.stroke() {
                None => self.plan.hover_label(session, point, brush),
                Some(_) => session.stroke_refusal().map(refused),
            };
            if let Some(hint) = hint {
                let cursor = view.to_screen(frame, pos2(point.0, point.1));
                let floor = session.tool == Tool::Floor;
                let boundary = matches!(session.tool, Tool::Wall | Tool::Door);
                let follows_pointer = floor || boundary;
                let width = if boundary {
                    painter.clip_rect().width().min(320.)
                } else if floor {
                    painter.clip_rect().width()
                } else {
                    frame.width()
                };
                let text = painter.layout(
                    hint,
                    egui::FontId::proportional(13.),
                    HOVER_SIDE,
                    (width - 16.).max(1.),
                );
                let pos = if follows_pointer {
                    // Both faces of the hovered edge and all actual stamped
                    // edges are relevant in Finish-only. Reserve the real
                    // outside stroke as well as its incident cells.
                    let target = if let Some((_, cell)) = cell_highlight {
                        // Ordinary Floor uses the exact rectangle painted below.
                        cell
                    } else {
                        let target =
                            floor_hover::finish_hover_target(frame, view, point, brush, side_edges);
                        side_edges
                            .iter()
                            .copied()
                            .chain(side_edges.is_empty().then(|| nearest_edge(point, brush)))
                            .fold(target, |target, edge| {
                                target.union(outline_rect(edge).expand(outline_width))
                            })
                    };
                    let pos = floor_hover::label_position(
                        painter.clip_rect(),
                        target,
                        cursor,
                        text.size(),
                        &reserved,
                    );
                    if boundary {
                        // The Floor hint keeps its existing small-frame fallback.
                        // The new boundary hint is omitted if it would cover the
                        // actual edge footprint or a previous selection caption.
                        pos.filter(|&pos| {
                            boundary_hover::clear_boundary_label(
                                painter.clip_rect(),
                                target,
                                pos,
                                text.size(),
                                &reserved,
                            )
                        })
                    } else {
                        pos
                    }
                } else {
                    // Preserve existing non-Floor hints and their placement.
                    let mut pos = frame.left_bottom() + vec2(8., -text.size().y - 8.);
                    if Rect::from_min_size(pos, text.size())
                        .expand(8.)
                        .contains(cursor)
                    {
                        pos.y = cursor.y - text.size().y - 12.;
                    }
                    Some(pos)
                };
                if let Some(pos) = pos {
                    painter.rect_filled(
                        Rect::from_min_size(pos, text.size()).expand(4.),
                        2.,
                        BACKGROUND,
                    );
                    painter.galley(pos, text, HOVER_SIDE);
                }
            }
        }
        if let Some(point) = side_hover {
            if side_edges.is_empty() {
                outline(nearest_edge(point, brush), HOVER_SIDE.gamma_multiply(0.3));
            }
            for &edge in side_edges {
                outline(edge, HOVER_SIDE);
            }
        }
        if let Some((point, cell)) = cell_highlight {
            let color = if !editor_model::editable_elevation(brush)
                || (session.tool == Tool::Erase
                    && session.stroke().is_none()
                    && !session.would_change_at(point, brush))
                || (session.tool == Tool::Floor
                    && session.stroke().is_none()
                    && session.refusal_at(point, brush).is_some())
            {
                HOVER.gamma_multiply(0.3)
            } else {
                HOVER
            };
            painter.rect_stroke(
                cell,
                0.0,
                egui::Stroke::new(1.0, color),
                egui::StrokeKind::Inside,
            );
        }
    }
}

fn refused(error: EditError) -> String {
    format!(
        "Paint refused · {}",
        crate::diagnoses::edit_reason(MapEditError::Edit(error))
    )
}

fn draw_target(
    painter: &egui::Painter,
    frame: Rect,
    view: View,
    map: &Dungeon,
    target: Target,
    color: Color32,
    outline: impl FnOnce(Edge, Color32),
) {
    let mark = |id| {
        let cell = map.floors()[&id];
        let center = view.to_screen(frame, pos2(cell.x as f32 + 0.5, cell.z as f32 + 0.5));
        let rect = Rect::from_center_size(center, Vec2::splat(view.zoom.max(5.)));
        painter.rect_stroke(rect, 0., (2., color), egui::StrokeKind::Outside);
        center
    };
    match target {
        Target::Tile(id) => {
            mark(id);
        }
        Target::Start(id) => {
            let center = mark(id);
            let direction = match map.start_facing().unwrap_or(Side::North) {
                Side::North => vec2(0., -1.),
                Side::East => vec2(1., 0.),
                Side::South => vec2(0., 1.),
                Side::West => vec2(-1., 0.),
            };
            painter.circle_filled(center, 2., color);
            painter.arrow(
                center,
                direction * (view.zoom * 0.35).clamp(5., 14.),
                egui::Stroke::new(1.5, color),
            );
        }
        Target::Link(id) => {
            let link = map.transitions()[&id];
            let (from, to) = (mark(link.from), mark(link.to));
            painter.line_segment([from, to], (1.5, color));
            painter.circle_stroke(to, 4., (2., color));
        }
        Target::CustomSurface(_) => {
            if let Some(bounds) = target.bounds(map) {
                painter.rect_stroke(
                    view.rect_to_screen(frame, bounds),
                    0.,
                    (2., color),
                    egui::StrokeKind::Outside,
                );
            }
        }
        Target::Boundary(edge, _) => outline(edge, color),
    }
}

/// Cells across the Map View when a map opens. The default right column takes
/// `PREVIEW_CELLS` more of them, so the 3D Preview starts bigger.
pub(crate) const OPEN_CELLS: f32 = 27.0;
pub(crate) const PREVIEW_CELLS: f32 = 5.0;

fn initial_view(frame: Rect, bounds: Option<Rect>) -> View {
    let center = bounds.map_or(Vec2::ZERO, |area| area.center().to_vec2());
    View::new(center, frame.width() / OPEN_CELLS)
}

fn fit(frame: Rect, bounds: Option<Rect>) -> View {
    let Some(bounds) = bounds else {
        return initial_view(frame, None);
    };
    let space = (frame.size() - Vec2::splat(8.0)).max(Vec2::splat(1.0));
    let scale = space / (bounds.size() + Vec2::splat(2.0));
    View {
        center: bounds.center().to_vec2(),
        zoom: scale.min_elem().min(MAX_ZOOM),
        min_zoom: scale.min_elem().min(MIN_ZOOM),
    }
}

#[cfg(test)]
mod inspect_wheel;

#[test]
fn zoom_in_the_same_frame_cannot_enable_or_retarget_a_press() {
    use bdrpg::spatial::{Cell, Side};
    use egui::{Event, Modifiers, MouseWheelUnit, PointerButton, TouchPhase};

    let root = tempfile::tempdir().unwrap();
    let mut session = Session::create(&root.path().join("map")).unwrap();
    let keys =
        crate::shortcuts::Keymap::from_path(Ok(root.path().join("keys.conf")), session.directory());
    for x in [0.5, 414.5] {
        session.begin_stroke((x, 0.5));
        assert!(session.finish_stroke().unwrap());
    }
    session.save().unwrap();
    let mut session = Session::open(&root.path().join("map"), None).unwrap();
    let revision = session.revision();
    let mut canvas = Canvas::new(None);
    canvas.frame_map();
    let ctx = egui::Context::default();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(840., 600.));
    let mut frame = |session: &mut Session, events| {
        let input = egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            canvas.show(ui, session, &mut None, &keys, false, None);
        })
        .drop_without_applying_deltas();
        let Camera::Manual(view) = canvas.camera else {
            panic!("expected a framed map");
        };
        view
    };
    let button = |pos, pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
    };
    let center = screen.center();
    let before = frame(&mut session, vec![Event::PointerMoved(center)]);
    assert!(before.zoom < MIN_ZOOM);
    let wheel = Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0., 1.),
        phase: TouchPhase::Move,
        modifiers: Modifiers::COMMAND,
    };
    let after = frame(
        &mut session,
        vec![button(center, true), button(center, false), wheel],
    );
    assert!(after.zoom >= MIN_ZOOM);
    assert_eq!(session.revision(), revision);
    assert!(!session.unsaved() && !session.can_undo() && !session.can_redo());
    assert!(session.stroke().is_none());

    let view = frame(
        &mut session,
        vec![button(center, true), button(center, false)],
    );
    let floor = Cell::new(207, 0, 0);
    assert!(session.map().dungeon().at(floor).is_some());
    let before = session.map().dungeon().boundaries().clone();
    assert_eq!(before.len(), 12, "three separate four-sided floors");

    session.tool = Tool::Door;
    let west = view.to_screen(screen, pos2(207., 0.5));
    let end = view.to_screen(screen, pos2(209., 0.5));
    frame(
        &mut session,
        vec![
            button(west, true),
            Event::PointerMoved(end),
            button(end, false),
            Event::Zoom(2.),
        ],
    );
    let sides = session.map().dungeon().boundaries();
    let west = floor.edge(Side::West);
    assert_eq!(sides.len(), before.len());
    assert_eq!(sides[&west].kind, BoundaryKind::Door);
    assert_eq!(sides[&west].id, before[&west].id);
    for (&edge, boundary) in before.iter().filter(|(edge, _)| **edge != west) {
        assert_eq!(&sides[&edge], boundary, "only the pressed side changed");
    }
}

#[test]
fn opening_scale_depends_only_on_the_viewport_and_zoom_keeps_the_cursor_anchored() {
    let room = Rect::from_min_size(pos2(70.0, -13.0), vec2(4.0, 2.0));
    let dungeon = Rect::from_min_size(Pos2::ZERO, Vec2::splat(128.0));
    for width in [416.0, 840.0, 1480.0] {
        let frame = Rect::from_min_size(pos2(210.0, 46.0), vec2(width, 600.0));
        for bounds in [None, Some(room), Some(dungeon)] {
            let mut view = initial_view(frame, bounds);
            let span = view.to_world(frame, frame.right_center())
                - view.to_world(frame, frame.left_center());
            assert_eq!(span, vec2(OPEN_CELLS, 0.0));
            let anchor = frame.min + vec2(135.0, 87.0);
            let cell = view.to_world(frame, anchor);
            view.zoom_about(frame, anchor, 1.5);
            assert!(view.to_screen(frame, cell).distance(anchor) < 0.001);
        }
        assert_eq!(initial_view(frame, Some(room)).center, vec2(72.0, -12.0));
        assert!(fit(frame, Some(dungeon)).zoom < initial_view(frame, Some(dungeon)).zoom);
    }
}

#[test]
fn framing_sparse_maps_includes_both_extremes_and_zooms_in_gradually() {
    let frame = Rect::from_min_size(pos2(210.0, 46.0), vec2(840.0, 652.0));
    for span in [vec2(601.0, 1.0), vec2(1.0, 10001.0)] {
        let bounds = Rect::from_min_size(pos2(-50.0, -25.0), span);
        let mut view = fit(frame, Some(bounds));
        assert!(frame.contains_rect(view.rect_to_screen(frame, bounds)));
        let zoom = view.zoom;
        let anchor = frame.center() + vec2(120.0, 95.0);
        let world = view.to_world(frame, anchor);
        view.zoom_about(frame, anchor, 1.1);
        assert!((view.zoom / zoom - 1.1).abs() < 0.001);
        view.zoom_about(frame, anchor, 1.0 / 1.1);
        assert!((view.zoom / zoom - 1.0).abs() < 0.001);
        assert!(view.to_screen(frame, world).distance(anchor) < 0.001);
    }
}

#[cfg(test)]
fn authored_row(
    path: &std::path::Path,
    cells: impl IntoIterator<Item = (i32, Elevation)>,
) -> Session {
    use bdrpg::dungeon::{Edit, NodeId};
    // These are floor-only view fixtures; erasing must not author new sides.
    let mut edits = vec![Edit::SetExteriorWalls(false)];
    edits.extend(
        cells
            .into_iter()
            .enumerate()
            .map(|(i, (x, level))| Edit::Paint(NodeId(i as u64 + 1), Cell { x, z: 0, level })),
    );
    let dungeon = Dungeon::default().edited(&edits).unwrap();
    crate::authored_fixture::open(path, &dungeon)
}

#[cfg(test)]
fn stacked_row(path: &std::path::Path) -> Session {
    let columns: [&[i16]; 6] = [&[-1], &[1], &[1, -1], &[1, 0], &[-2, 0], &[3, -2]];
    let mut session = authored_row(
        path,
        columns.into_iter().enumerate().flat_map(|(x, levels)| {
            levels
                .iter()
                .map(move |&band| (x as i32, Elevation::from_level(10 * band)))
        }),
    );
    session.elevation = Elevation::from_level(0);
    session
}

#[cfg(test)]
fn floor_row(canvas: &mut Canvas, session: &mut Session) -> [Color32; 6] {
    canvas.show_grid = false;
    sample_row(canvas, session, 0.5)
}

#[cfg(test)]
fn sample_row(canvas: &mut Canvas, session: &mut Session, z: f32) -> [Color32; 6] {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(640., 320.))),
        ..Default::default()
    };
    let keys = crate::shortcuts::Keymap::for_capture();
    let output = egui::Context::default().run_ui(input, |ui| {
        canvas.show(ui, session, &mut None, &keys, false, None);
    });
    let (frame, view) = canvas.drawn.unwrap();
    let mut row = [BACKGROUND; 6];
    for shape in &output.shapes {
        if let egui::Shape::Mesh(mesh) = &shape.shape {
            for quad in mesh.vertices.as_chunks::<4>().0 {
                let rect = Rect::from_two_pos(quad[0].pos, quad[3].pos);
                for (x, color) in row.iter_mut().enumerate() {
                    if rect.contains(view.to_screen(frame, pos2(x as f32 + 0.5, z))) {
                        *color = quad[0].color;
                    }
                }
            }
        }
    }
    output.drop_without_applying_deltas();
    row
}

#[test]
fn adjacent_elevations_are_faint_and_do_not_extend_framing_or_erase() {
    let root = tempfile::tempdir().unwrap();
    let mut session = stacked_row(root.path());
    let mut canvas = Canvas::new(None);
    let row @ [below, above, tie, first, second, far] = floor_row(&mut canvas, &mut session);
    assert_eq!((tie, first, second, far), (below, FLOOR, FLOOR, BACKGROUND));
    assert!(below.r() > below.b() && above.b() > above.r());
    for color in [below, above] {
        assert!(color.intensity() > BACKGROUND.intensity());
        assert!(color.intensity() < FLOOR.intensity());
    }
    assert_eq!(canvas.drawn.unwrap().1.center, vec2(4., 0.5));

    let before = session.map().dungeon().records();
    session.tool = Tool::Erase;
    session.brush_shape = BrushShape::Rectangle;
    session.begin_stroke((0.5, 0.5));
    session.extend_stroke((5.5, 0.5));
    assert_eq!(
        floor_row(&mut canvas, &mut session),
        [below, above, below, STROKE_ERASE, STROKE_ERASE, BACKGROUND]
    );
    assert!(session.finish_stroke().unwrap());
    assert_eq!(
        floor_row(&mut canvas, &mut session),
        [below, above, below, above, BACKGROUND, BACKGROUND]
    );
    let mut remaining = before.clone();
    remaining
        .floors
        .retain(|(_, cell)| cell.level != Elevation::from_level(0));
    assert_eq!(session.map().dungeon().records(), remaining);
    assert!(session.undo());
    assert_eq!(session.map().dungeon().records(), before);
    assert_eq!(floor_row(&mut canvas, &mut session), row);
}

#[test]
fn paint_hover_labels_exact_draft_replacement_but_keeps_other_tool_hints() {
    let root = tempfile::tempdir().unwrap();
    let height = |ticks| Elevation::from_tenths(ticks).unwrap();
    let mut session = authored_row(
        root.path(),
        [(0, height(14)), (1, height(4)), (1, height(14))],
    );
    session.elevation = height(14);
    let before = session.map().dungeon().records();
    let revision = session.revision();
    let mut plan = Plan::default();
    let draft = height(5);
    plan.rebuild(&session, draft, false);
    assert_eq!(
        plan.hover_label(&session, (0.5, 0.5), draft).as_deref(),
        Some("Move Tile Space #1 from 0.14 to 0.05 · North: No connection")
    );
    assert_eq!(
        plan.hover_label(&session, (1.5, 0.5), draft).as_deref(),
        Some("Tile Spaces at 0.04 and 0.14 could move · Paint refused here · Brush 0.05 · Visible Tile Space #2 at 0.04")
    );
    assert_eq!(plan.hover_label(&session, (2.5, 0.5), draft), None);
    for tool in [Tool::Fill, Tool::Erase] {
        session.tool = tool;
        assert_eq!(
            plan.hover_label(&session, (0.5, 0.5), draft).as_deref(),
            Some("Tile Space #1 at 0.14 · Empty at 0.05")
        );
    }
    session.tool = Tool::Floor;
    let committed = session.elevation;
    plan.rebuild(&session, committed, false);
    assert_eq!(
        plan.hover_label(&session, (0.5, 0.5), committed).as_deref(),
        Some("Tile Space #1 at 0.14 · North: No connection")
    );
    assert_eq!(session.elevation, height(14));
    assert_eq!(session.revision(), revision);
    assert_eq!(session.map().dungeon().records(), before);
}

#[test]
fn paint_hover_says_when_the_whole_click_is_refused() {
    use bdrpg::dungeon::{Boundary, BoundaryId, Edit, NodeId};
    let root = tempfile::tempdir().unwrap();
    // Two sides meet in the click. A Wall gives way there, but one Door can't replace another.
    let sides = |kind| {
        [(1, Side::North), (2, Side::South)].map(|(id, side)| {
            let id = (NodeId(id), BoundaryId(id));
            Edit::SetBoundary(id.0, side, Boundary { id: id.1, kind })
        })
    };
    let floors = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(1), Cell::new(0, 0, 2)),
            Edit::Paint(NodeId(2), Cell::new(0, -1, 3)),
            Edit::Paint(NodeId(3), Cell::new(3, 0, 2)),
            Edit::Paint(NodeId(4), Cell::new(3, 0, 4)),
        ])
        .unwrap();
    let walls = floors.edited(&sides(BoundaryKind::Wall)).unwrap();
    let doors = floors.edited(&sides(BoundaryKind::Door)).unwrap();
    let mut session = crate::authored_fixture::open(root.path(), &doors);
    let brush = Elevation::from_level(3);
    session.elevation = brush;
    let mut plan = Plan::default();
    plan.rebuild(&session, brush, false);
    assert_eq!(
        plan.hover_label(&session, (0.5, 0.5), brush).as_deref(),
        Some("Paint refused · the side (0, 0) to (1, 0), elev. 0.3 already has a boundary · Tile Space #1 at 0.2 · Brush 0.3 · North: Step to #2 at 0.3")
    );
    assert_eq!(plan.hover_label(&session, (2.5, 0.5), brush), None);
    session.brush_size = BrushSize::Two;
    assert_eq!(
        plan.hover_label(&session, (2.5, 0.5), brush).as_deref(),
        Some("Paint refused · several nearby Tile Spaces could move; erase one in (3, 0)")
    );

    let root = tempfile::tempdir().unwrap();
    let mut session = crate::authored_fixture::open(root.path(), &walls);
    session.elevation = brush;
    let mut plan = Plan::default();
    plan.rebuild(&session, brush, false);
    assert_eq!(
        plan.hover_label(&session, (0.5, 0.5), brush).as_deref(),
        Some("Move Tile Space #1 from 0.2 to 0.3 · North: Step to #2 at 0.3")
    );
}

#[test]
fn view_band_zero_spans_both_signs_and_neighbours_use_their_own_colors() {
    let root = tempfile::tempdir().unwrap();
    let cells = [
        (0, -50),
        (1, 51),
        (2, 51),
        (2, -50),
        (3, -49),
        (4, 150),
        (5, -149),
    ];
    let mut session = authored_row(
        root.path(),
        cells.map(|(x, ticks)| (x, Elevation::from_tenths(ticks).unwrap())),
    );
    let mut canvas = Canvas::new(None);
    session.elevation = Elevation::from_level(0);
    assert_eq!(
        floor_row(&mut canvas, &mut session),
        [BELOW, ABOVE, BELOW, FLOOR, ABOVE, BELOW]
    );
    canvas.color_elevations = true;
    let [negative, positive, tie, zero, one, minus_one] = floor_row(&mut canvas, &mut session);
    assert_eq!([negative, positive, tie], [minus_one, one, minus_one]);
    assert_ne!(negative, positive);
    assert_ne!(negative, zero);
    session.elevation = Elevation::from_tenths(1).unwrap();
    assert_eq!(floor_row(&mut canvas, &mut session)[2], positive);
}

#[test]
fn view_band_frames_whole_groups_but_erase_only_previews_the_exact_height() {
    for sign in [-1, 1] {
        let root = tempfile::tempdir().unwrap();
        // Mirror integer ticks about the half-tick to preserve the upper-
        // inclusive convention on both sides: 0.51 -> -0.50, 1.50 -> -1.49.
        let height = |n: i32| Elevation::from_tenths(if sign == 1 { n } else { 1 - n }).unwrap();
        let cells = [
            (0, 50),
            (1, 51),
            (2, 150),
            (2, 50),
            (3, 151),
            (4, 250),
            (5, 251),
        ];
        let mut session = authored_row(root.path(), cells.map(|(x, n)| (x, height(n))));
        let mut canvas = Canvas::new(None);
        let (low, high) = if sign == 1 {
            (BELOW, ABOVE)
        } else {
            (ABOVE, BELOW)
        };
        session.elevation = height(51);
        let row = floor_row(&mut canvas, &mut session);
        assert_eq!(row, [low, FLOOR, FLOOR, high, high, BACKGROUND]);
        assert_eq!(canvas.drawn.unwrap().1.center, vec2(2., 0.5));

        session.tool = Tool::Erase;
        session.brush_shape = BrushShape::Rectangle;
        session.begin_stroke((0.5, 0.5));
        session.extend_stroke((5.5, 0.5));
        assert_eq!(
            floor_row(&mut canvas, &mut session),
            [low, STROKE_ERASE, FLOOR, high, high, BACKGROUND]
        );
        assert!(session.finish_stroke().unwrap());
        assert_eq!(session.map().dungeon().floors().len(), 6);
        assert!(session.undo());
        canvas.color_elevations = true;
        canvas.frame_map();
        let colored = floor_row(&mut canvas, &mut session);
        assert_eq!(colored[1], elevation_color(height(51)));
        assert_eq!(colored[2], colored[1]);
        assert_ne!(colored[5], BACKGROUND);
        assert_eq!(canvas.drawn.unwrap().1.center, vec2(2., 0.5));

        session.elevation = height(151);
        canvas.frame_map();
        canvas.color_elevations = false;
        assert_eq!(
            floor_row(&mut canvas, &mut session),
            [BACKGROUND, low, low, FLOOR, FLOOR, high]
        );
        assert_eq!(canvas.drawn.unwrap().1.center, vec2(4., 0.5));
    }
}

#[test]
fn view_band_walls_project_one_stored_side_independent_of_the_auto_wall_setting() {
    let root = tempfile::tempdir().unwrap();
    use bdrpg::dungeon::{Boundary, BoundaryId, Edit, NodeId};
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    for (i, (ticks, kind)) in [
        (50, BoundaryKind::Door),
        (51, BoundaryKind::Opening),
        (150, BoundaryKind::Wall),
        (101, BoundaryKind::Wall),
    ]
    .into_iter()
    .enumerate()
    {
        let id = NodeId(i as u64 + 1);
        let cell = Cell {
            x: 0,
            z: 0,
            level: Elevation::from_tenths(ticks).unwrap(),
        };
        edits.push(Edit::Paint(id, cell));
        edits.push(Edit::SetBoundary(
            id,
            Side::North,
            Boundary {
                id: BoundaryId(id.0),
                kind,
            },
        ));
    }
    let dungeon = Dungeon::default().edited(&edits).unwrap();
    let mut session = crate::authored_fixture::open(root.path(), &dungeon);
    let mut canvas = Canvas::new(None);
    canvas.show_grid = false;
    let revision = session.revision();
    for (ticks, projected, expected) in [
        (60, Some(51), OPENING),
        (101, Some(101), WALL),
        (150, Some(150), WALL),
        (50, Some(50), DOOR),
        (151, None, BELOW),
    ] {
        session.elevation = Elevation::from_tenths(ticks).unwrap();
        assert_eq!(
            sample_row(&mut canvas, &mut session, 0.01)[0],
            expected,
            "{ticks}"
        );
        assert_eq!(
            canvas
                .plan
                .walls
                .iter()
                .map(|(edge, _)| edge.level().tenths())
                .collect::<Vec<_>>(),
            projected.into_iter().collect::<Vec<_>>(),
        );
    }
    assert_eq!(session.revision(), revision);
    let sides = session.map().dungeon().boundaries().clone();
    session.elevation = Elevation::from_tenths(101).unwrap();
    assert!(session.set_exterior_walls(false).unwrap());
    assert_eq!(session.revision(), revision + 1);
    assert_eq!(session.map().dungeon().boundaries(), &sides);
    assert_eq!(sample_row(&mut canvas, &mut session, 0.01)[0], WALL);
    assert!(session.undo());
    assert_eq!(session.map().dungeon().boundaries(), &sides);
    assert_eq!(sample_row(&mut canvas, &mut session, 0.01)[0], WALL);
}

#[cfg(target_os = "linux")]
#[test]
fn view_band_extreme_neighbors_do_not_wrap_or_round_into_editability() {
    use bdrpg::dungeon::{Edit, NodeId};
    use bdrpg::project::Project;
    use bdrpg::spatial::Cell;
    let root = tempfile::tempdir().unwrap();
    let min = Elevation::MIN_TENTHS;
    let max = Elevation::MAX_TENTHS;
    let edits: Vec<_> = [min, min + 30, min + 31, max - 20, max - 19, max]
        .into_iter()
        .enumerate()
        .map(|(x, ticks)| {
            Edit::Paint(
                NodeId(x as u64 + 1),
                Cell {
                    x: x as i32,
                    z: 0,
                    level: Elevation::from_tenths(ticks).unwrap(),
                },
            )
        })
        .collect();
    let mut project = Project::default();
    project
        .add_map(
            "Extremes".into(),
            Dungeon::default().edited(&edits).unwrap(),
        )
        .unwrap();
    let path = root.path().join("copy");
    project.create_new(&path).unwrap();
    let mut session = Session::open(&path, None).unwrap();
    let mut canvas = Canvas::new(None);
    session.elevation = Elevation::from_level(i16::MIN);
    assert_eq!(
        floor_row(&mut canvas, &mut session),
        [FLOOR, FLOOR, ABOVE, BACKGROUND, BACKGROUND, BACKGROUND]
    );
    assert!(!session.editable());
    session.elevation = Elevation::from_level(i16::MAX);
    assert_eq!(
        floor_row(&mut canvas, &mut session),
        [BACKGROUND, BACKGROUND, BACKGROUND, BELOW, FLOOR, FLOOR]
    );
    assert!(!session.editable());
}

#[test]
fn elevation_colors_use_absolute_heights_without_changing_framing() {
    let root = tempfile::tempdir().unwrap();
    let mut session = stacked_row(root.path());
    let mut canvas = Canvas::new(None);
    let ordinary = floor_row(&mut canvas, &mut session);
    assert_eq!(ordinary[5], BACKGROUND);
    canvas.color_elevations = true;
    let [below, above, tie, active, second, near] = floor_row(&mut canvas, &mut session);
    assert_eq!((tie, second), (below, active));
    assert_ne!(active, FLOOR);
    let colors = [below, above, near];
    for (i, color) in colors.iter().enumerate() {
        assert!(!colors[..i].contains(color));
        assert!(color.intensity() > BACKGROUND.intensity());
        assert!(color.intensity() < active.intensity());
    }
    session.elevation = Elevation::from_level(i16::MAX);
    let top = floor_row(&mut canvas, &mut session);
    assert_eq!(top[..4], [below, above, above, above]);
    assert_ne!(top[5], near);
    session.elevation = Elevation::from_level(i16::MIN);
    assert_eq!(
        floor_row(&mut canvas, &mut session),
        [below, above, below, top[4], near, near]
    );
    assert_eq!(canvas.drawn.unwrap().1.center, Vec2::ZERO);

    session.elevation = Elevation::from_level(0);
    canvas.color_elevations = false;
    assert_eq!(floor_row(&mut canvas, &mut session), ordinary);
    canvas.frame_map();
    floor_row(&mut canvas, &mut session);
    let framed = canvas.drawn.unwrap().1;
    canvas.color_elevations = true;
    canvas.frame_map();
    floor_row(&mut canvas, &mut session);
    let colored = canvas.drawn.unwrap().1;
    assert_eq!((colored.center, colored.zoom), (framed.center, framed.zoom));
}

#[test]
fn elevation_colors_keep_paint_and_erase_previews_legible() {
    let root = tempfile::tempdir().unwrap();
    let mut session = Session::create(root.path()).unwrap();
    let mut canvas = Canvas::new(None);
    canvas.color_elevations = true;
    // bevy_egui linearizes the premultiplied RGB bytes before blending.
    let luminance = |color: Color32| {
        let c = egui::Rgba::from(Color32::from_rgb(color.r(), color.g(), color.b()));
        0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
    };
    for level in editor_model::EDITABLE_ELEVATIONS {
        session.elevation = Elevation::from_level(level);
        session.tool = Tool::Floor;
        session.brush_shape = BrushShape::Freehand;
        let under = floor_row(&mut canvas, &mut session)[0];
        session.begin_stroke((0.5, 0.5));
        let paint = floor_row(&mut canvas, &mut session)[0];
        assert!(session.finish_stroke().unwrap());
        let floor = floor_row(&mut canvas, &mut session)[0];

        session.brush_shape = BrushShape::Rectangle;
        session.begin_stroke((0.5, 0.5));
        session.extend_stroke((1.5, 0.5));
        let [over_floor, over_empty, ..] = floor_row(&mut canvas, &mut session);
        assert!(over_empty.a() < 255);
        session.cancel_stroke();

        session.tool = Tool::Erase;
        session.begin_stroke((0.5, 0.5));
        let erase = floor_row(&mut canvas, &mut session)[0];
        session.cancel_stroke();

        for (kind, stroke, base) in [
            ("paint", paint, under),
            ("rectangle on floor", over_floor, floor),
            ("rectangle on empty", over_empty, BACKGROUND),
            ("erase", erase, floor),
        ] {
            let opacity = f32::from(stroke.a()) / 255.;
            let result = luminance(stroke) + (1. - opacity) * luminance(base);
            let contrast = (result + 0.05) / (luminance(floor) + 0.05);
            assert!(contrast >= 3., "{kind} at {level}: {contrast}");
        }
    }
}
