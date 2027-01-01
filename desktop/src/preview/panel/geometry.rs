//! Read-only orthographic inspection of the active compiled revision, not a walk.
use super::{owned_click, PausedPress};
use crate::inspect::Target;
use crate::preview::scene::{
    frame_selected_camera, render_orthographic, render_orthographic_highlighted,
    OrthographicCamera, OrthographicView,
};
use bdrpg::dungeon::BoundaryKind;
use bdrpg::layout::SurfaceId;
use bdrpg::project::MapId;
use bevy_egui::egui::{self, Button, Event, Key, PointerButton, Pos2, Rect, Response, Ui};
use editor_model::Session;
use egui::emath::GuiRounding as _;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ImageKey {
    pub(super) map: MapId,
    pub(super) revision: u64,
    pub(super) direction: OrthographicView,
    pub(super) raster: [usize; 2],
    pub(super) camera: Option<OrthographicCamera>,
}

pub(super) struct Geometry {
    pub(super) direction: OrthographicView,
    // Only the current active map and projection are retained, including a failed render.
    pub(super) image: Option<(ImageKey, Option<egui::TextureHandle>)>,
    // Pigment changes invalidate the texture, not the geometric ownership
    // key used by an already accepted middle drag or wheel.
    highlighted: Option<SurfaceId>,
    camera: Option<OrthographicCamera>,
    effective: Option<OrthographicCamera>,
    navigation: Navigation,
    canvas_id: Option<egui::Id>,
}

#[derive(Default)]
struct Navigation {
    frame: Option<u64>,
    rect: Option<Rect>,
    cursor: Option<Pos2>,
    middle: Option<Pos2>,
    refused_middle: Option<u64>,
    claim_frame: Option<u64>,
}

// Wheel events carry no position. Bevy's stock writer emits them after the
// pointer writer, so mixed-pane motion within the same raw batch is ambiguous.
// Removing a wheel from InputState.events is too late: egui has already built
// its smoothed scroll (and its carried tail) before any workspace panel draws.
#[derive(Clone, Copy)]
struct WheelOwner {
    viewport: egui::ViewportId,
    frame: u64,
    key: ImageKey,
    id: egui::Id,
    layer: egui::LayerId,
    rect: Rect,
    clip: Rect,
    cursor: Option<Pos2>,
    middle: bool,
    allowed: bool,
}

struct WheelBatch {
    owner: WheelOwner,
    frame: u64,
    events: Vec<Event>,
}

#[derive(Default)]
struct GeometryWheel {
    owner: Option<WheelOwner>,
    captured: Option<WheelBatch>,
    input_frame: Option<(egui::ViewportId, u64)>,
}

fn position_event(event: &Event) -> Option<Option<Pos2>> {
    match *event {
        Event::PointerMoved(pos) | Event::PointerButton { pos, .. } => Some(Some(pos)),
        Event::PointerGone => Some(None),
        _ => None,
    }
}

fn cancels_navigation(event: &Event) -> bool {
    matches!(
        event,
        Event::WindowFocused(false)
            | Event::PointerGone
            | Event::Touch { .. }
            | Event::Key {
                key: Key::Escape | Key::Tab,
                pressed: true,
                ..
            }
            | Event::PointerButton {
                button: PointerButton::Primary
                    | PointerButton::Secondary
                    | PointerButton::Extra1
                    | PointerButton::Extra2,
                ..
            }
    )
}

impl egui::plugin::Plugin for GeometryWheel {
    fn debug_name(&self) -> &'static str {
        "geometry wheel owner"
    }

    fn input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        if input.viewport_id != egui::ViewportId::ROOT {
            return;
        }
        let frame = ctx.cumulative_frame_nr_for(input.viewport_id);
        if self.input_frame == Some((input.viewport_id, frame)) {
            // Discarded layout passes are the same frame; they do not replay navigation.
            return;
        }
        self.input_frame = Some((input.viewport_id, frame));
        self.captured = None;
        let Some(owner) = self.owner.filter(|owner| {
            owner.viewport == input.viewport_id && owner.frame.checked_add(1) == Some(frame)
        }) else {
            return;
        };
        if !input
            .events
            .iter()
            .any(|e| matches!(e, Event::MouseWheel { .. }))
            || !ctx.read_response(owner.id).is_some_and(|response| {
                response.enabled()
                    && response.layer_id == owner.layer
                    && response.interact_rect.intersect(owner.rect) == owner.clip
            })
        {
            return;
        }
        let on_image = |pos: Pos2| {
            pos.is_finite() && owner.clip.contains(pos) && ctx.layer_id_at(pos) == Some(owner.layer)
        };
        let mut inside = owner.cursor.is_some_and(on_image);
        let mut outside = owner.cursor.is_none_or(|pos| !on_image(pos));
        for pos in input.events.iter().filter_map(position_event) {
            inside |= pos.is_some_and(on_image);
            outside |= pos.is_none_or(|pos| !on_image(pos));
        }
        if !inside && !owner.middle {
            return; // Ordinary foreign wheel reaches egui without modification.
        }
        if inside
            && !outside
            && owner.allowed
            && input.focused
            && !input.events.iter().any(cancels_navigation)
        {
            self.captured = Some(WheelBatch {
                owner,
                frame,
                // Capture only ordered pointer and wheel events; no private
                // text, IME, shortcuts or unrelated input.
                events: input
                    .events
                    .iter()
                    .filter(|event| {
                        position_event(event).is_some() || matches!(event, Event::MouseWheel { .. })
                    })
                    .cloned()
                    .collect(),
            });
        }
        // A mixed or denied Geometry-related wheel is discarded, not sent to
        // the wrong pane. All real button releases, motion and keys remain.
        input
            .events
            .retain(|event| !matches!(event, Event::MouseWheel { .. }));
    }
}

impl GeometryWheel {
    fn begin_workspace(ctx: &egui::Context) {
        if let Some(handle) = ctx.plugin_opt::<Self>() {
            // The input hook has already read last frame's owner. The current
            // workspace must actually draw a new visible image to re-arm it.
            handle.lock().owner = None;
        }
    }

    fn finish_workspace(ctx: &egui::Context, current: Option<ImageKey>) {
        if let Some(handle) = ctx.plugin_opt::<Self>() {
            let mut plugin = handle.lock();
            if !plugin.owner.is_some_and(|owner| Some(owner.key) == current) {
                plugin.owner = None;
            }
            plugin.captured = None;
        }
    }

    fn publish(ctx: &egui::Context, owner: WheelOwner) {
        ctx.plugin_or_default::<Self>().lock().owner = Some(owner);
    }

    fn take(ctx: &egui::Context) -> Option<WheelBatch> {
        ctx.plugin_opt::<Self>().and_then(|handle| {
            let mut plugin = handle.lock();
            plugin.captured.take()
        })
    }
}

pub(super) struct GeometryInput {
    pub(super) selection: Option<Target>,
    pub(super) allowed: bool,
    pub(super) cancelled_primary: bool,
    pub(super) native_mouse_held: Option<bool>,
}

enum Action {
    Back,
    Cycle,
    Fit,
    FrameSelected,
    Isometric,
}

fn frame_target(session: &Session, selection: Option<Target>) -> Result<Target, &'static str> {
    let target = selection.ok_or("Select a Tile Space, Wall, Door or custom surface first.")?;
    let map = session.map().dungeon();
    match target {
        Target::CustomSurface(id) if map.layout().custom_surfaces().contains_key(&id) => Ok(target),
        Target::Tile(id) if map.floors().contains_key(&id) => {
            if session.compiled().graded_floor_flats(id).is_some() {
                Err("This Tile Space shares graded geometry; it cannot be framed by itself yet.")
            } else {
                Ok(target)
            }
        }
        Target::Boundary(edge, id) => match map.boundaries().get(&edge).filter(|b| b.id == id) {
            Some(b) if b.kind == BoundaryKind::Opening => {
                Err("An Opening has no geometry to frame.")
            }
            Some(_) => Ok(target),
            None => Err("This selected object is no longer on the current map."),
        },
        Target::Start(_) | Target::Link(_) => {
            Err("Start and portal markers are not Geometry objects.")
        }
        _ => Err("This selected object is no longer on the current map."),
    }
}

// A press that began for one object must not frame another on release.
// Map, revision and direction already salt the surrounding control IDs.
fn frame_button_key(target: Option<Target>) -> Option<(&'static str, u64)> {
    match target? {
        Target::Tile(id) => Some(("tile", id.0)),
        Target::CustomSurface(id) => Some(("surface", id.0)),
        Target::Boundary(_, id) => Some(("boundary", id.0)),
        Target::Start(_) | Target::Link(_) => None,
    }
}

fn selected_button(
    ui: &mut Ui,
    selected: Result<Target, &'static str>,
    pictured: bool,
    allowed: bool,
) -> Response {
    // Reserve one ordinary button-sized slot in the parent wrapped row:
    // nesting an independently wrapping child inside that row can advance
    // the parent to another row a second time, stealing image height.
    let caption = egui::WidgetText::from("Frame").into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::FontSelection::Style(egui::TextStyle::Button),
    );
    let size = (caption.size() + ui.spacing().button_padding * 2.)
        .max(egui::vec2(0., ui.spacing().interact_size.y));
    let (_, slot) = ui.allocate_space(size);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("frame_selected", frame_button_key(selected.ok())))
            .max_rect(slot)
            .layout(egui::Layout::centered_and_justified(
                egui::Direction::TopDown,
            )),
    );
    let frame = child.add_enabled(
        allowed && pictured && selected.is_ok(),
        Button::new(caption),
    );
    frame.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, frame.enabled(), "Frame selected")
    });
    match selected {
        Ok(_) => frame
            .on_hover_text("Frame the selected authored object in this Geometry view.")
            .on_disabled_hover_text(if pictured {
                "Finish the current input before framing."
            } else {
                "The current Geometry picture is unavailable."
            }),
        Err(reason) => frame.on_disabled_hover_text(reason),
    }
}

impl Default for Geometry {
    fn default() -> Self {
        Self {
            direction: OrthographicView::Front,
            image: None,
            highlighted: None,
            camera: None,
            effective: None,
            navigation: Navigation::default(),
            canvas_id: None,
        }
    }
}

impl Geometry {
    pub(super) fn begin_workspace(ctx: &egui::Context) {
        GeometryWheel::begin_workspace(ctx);
    }

    pub(super) fn finish_workspace(&self, ctx: &egui::Context, visible: bool) {
        let key = self
            .image
            .as_ref()
            .and_then(|(key, texture)| (visible && texture.is_some()).then_some(*key));
        GeometryWheel::finish_workspace(ctx, key);
    }

    pub(super) fn finish_hidden_workspace(ctx: &egui::Context) {
        GeometryWheel::finish_workspace(ctx, None);
    }

    // Egui hit-tests the final cursor before the panels draw. A raw middle
    // press inside the preceding actual Geometry picture owns this drag even
    // if the later motion lands on a resize handle. Correct only a proven
    // newly misassigned drag, before any divider can resize from its snapshot.
    pub(super) fn preclaim_middle(
        &mut self,
        ctx: &egui::Context,
        session: &Session,
        visible: bool,
        allowed: bool,
    ) {
        let frame = ctx.cumulative_frame_nr();
        let nav = &mut self.navigation;
        let Some(id) = self.canvas_id else {
            return;
        };
        let Some(rect) = nav.rect else {
            return;
        };
        let Some((key, Some(_))) = self.image.as_ref() else {
            return;
        };
        if !visible
            || nav.frame.and_then(|n| n.checked_add(1)) != Some(frame)
            || key.direction != self.direction
        {
            return;
        }
        // A shortcut can change the revision or map before the workspace is
        // laid out. Protect only the pictured, previously visible owner, but
        // never let its obsolete input navigate the refreshed camera.
        let allowed = allowed && key.map == session.map_id() && key.revision == session.revision();
        let Some(previous) = ctx.read_response(id).filter(|response| response.enabled()) else {
            return;
        };
        let (press, completed, held, clear, has_release) = ctx.input(|i| {
            let mut buttons = i.raw.events.iter().filter_map(|event| match *event {
                Event::PointerButton {
                    button: PointerButton::Middle,
                    pos,
                    pressed,
                    ..
                } => Some((pos, pressed)),
                _ => None,
            });
            let (fresh, completed) = match (buttons.next(), buttons.next(), buttons.next()) {
                (Some((pos, true)), None, None) => (Some(pos), false),
                (Some((pos, true)), Some((_, false)), None) => (Some(pos), true),
                _ => (None, false),
            };
            let clear = i.focused
                && !i.any_touches()
                && ![
                    PointerButton::Primary,
                    PointerButton::Secondary,
                    PointerButton::Extra1,
                    PointerButton::Extra2,
                ]
                .into_iter()
                .any(|button| i.pointer.button_down(button))
                && !i.raw.events.iter().any(cancels_navigation);
            (
                fresh,
                completed,
                i.pointer.button_down(PointerButton::Middle),
                clear,
                i.raw
                    .events
                    .iter()
                    .any(|event| matches!(event, Event::PointerButton { pressed: false, .. })),
            )
        });
        if nav.middle.is_some() {
            if !allowed || !clear {
                nav.refused_middle = Some(frame);
                if ctx.is_being_dragged(id) {
                    ctx.stop_dragging();
                }
            } else if held {
                if !has_release && ctx.is_being_dragged(id) {
                    nav.claim_frame = Some(frame);
                } else {
                    nav.refused_middle = Some(frame);
                }
            }
            return;
        }
        // A freshly opened/resized image cannot claim the old press.
        if !clear
            || !press.is_some_and(|pos| {
                pos.is_finite()
                    && rect.contains(pos)
                    && previous.interact_rect.contains(pos)
                    && ctx.layer_id_at(pos) == Some(previous.layer_id)
            })
        {
            return;
        }
        if !held {
            if completed && !allowed {
                // Egui has no drag for a complete tap/drag/release batch, but
                // later focus/menu changes must not replay a denied camera action.
                nav.refused_middle = Some(frame);
            }
            return;
        }
        if completed {
            return;
        }
        // A visible image also protects the dividers from a falsely assigned
        // drag while its camera is disabled (e.g. an active paste or text field).
        // The refusal still owns no camera input and leaves no held drag.
        if !allowed {
            nav.refused_middle = Some(frame);
        }
        match ctx.dragged_id() {
            Some(current)
                if current == id && ctx.drag_stopped_id().is_none_or(|stopped| stopped == id) =>
            {
                if allowed {
                    nav.claim_frame = Some(frame);
                } else {
                    ctx.stop_dragging();
                }
            }
            None if ctx.drag_stopped_id().is_none() => {
                ctx.set_dragged_id(id);
                if allowed {
                    nav.claim_frame = Some(frame);
                } else {
                    // Clear any false prospective divider drag, not only an
                    // already-active drag, before the next held-motion frame.
                    ctx.stop_dragging();
                }
            }
            Some(current)
                if ctx.drag_started_id() == Some(current) && ctx.drag_stopped_id().is_none() =>
            {
                // set_dragged_id initially marks the false final-hover target
                // as drag_stopped; a Panel also resizes on that marker. The
                // supported stop sequence replaces it with *our* hover-only
                // image ID, leaving the real divider registered for future input.
                ctx.set_dragged_id(id);
                ctx.stop_dragging();
                if allowed {
                    ctx.set_dragged_id(id);
                    nav.claim_frame = Some(frame);
                }
            }
            _ => nav.refused_middle = Some(frame), // A real previous owner/stop is not ours to replace.
        }
    }

    pub(super) fn invalidate(&mut self) {
        self.image = None;
        self.highlighted = None;
        self.effective = None;
    }

    pub(super) fn cancel_navigation(&mut self) {
        // A protective preclaim may have refused a batch before sync() sees
        // the new map/revision. Keep that frame's refusal across refit/reset.
        let refused_middle = self.navigation.refused_middle;
        self.navigation = Navigation {
            refused_middle,
            ..Navigation::default()
        };
    }

    pub(super) fn release_drag(&self, ctx: &egui::Context) {
        if self.canvas_id.is_some_and(|id| ctx.is_being_dragged(id)) {
            ctx.stop_dragging();
        }
    }

    pub(super) fn fit(&mut self) {
        self.camera = None;
        self.invalidate();
        self.cancel_navigation();
    }

    fn render(
        &mut self,
        ui: &Ui,
        session: &Session,
        raster: [usize; 2],
        highlighted: Option<SurfaceId>,
    ) {
        let key = ImageKey {
            map: session.map_id(),
            revision: session.revision(),
            direction: self.direction,
            raster,
            camera: self.camera,
        };
        if self.image.as_ref().map(|(previous, _)| *previous) != Some(key)
            || self.highlighted != highlighted
        {
            let map = session.compiled();
            let layout = session.map().dungeon().layout();
            let rendered = match highlighted {
                Some(id) => render_orthographic_highlighted(
                    map,
                    layout,
                    self.direction,
                    raster,
                    self.camera,
                    Some(id),
                ),
                None => render_orthographic(map, layout, self.direction, raster, self.camera),
            };
            self.effective = rendered.as_ref().map(|(_, camera)| *camera);
            let texture = rendered.map(|(image, _)| {
                ui.ctx()
                    .load_texture("geometry", image, egui::TextureOptions::LINEAR)
            });
            self.image = Some((key, texture));
            self.highlighted = highlighted;
        }
    }

    fn navigate(
        &mut self,
        ui: &Ui,
        response: &Response,
        rect: Rect,
        raster: [usize; 2],
        allowed: bool,
    ) {
        let frame = ui.ctx().cumulative_frame_nr();
        let captured = GeometryWheel::take(ui.ctx()).filter(|batch| {
            batch.frame == frame
                && batch.owner.viewport == ui.ctx().viewport_id()
                && batch.owner.id == response.id
                && batch.owner.layer == response.layer_id
                && batch.owner.rect == rect
                && batch.owner.clip == response.interact_rect.intersect(rect)
                && self
                    .image
                    .as_ref()
                    .is_some_and(|(key, texture)| *key == batch.owner.key && texture.is_some())
        });
        let nav = &mut self.navigation;
        // Egui may discard a layout pass. Never apply one input batch more than once.
        if nav.frame == Some(frame) {
            if !allowed {
                nav.middle = None;
                if ui.ctx().is_being_dragged(response.id) {
                    ui.ctx().stop_dragging();
                }
            }
            return;
        }
        let continuous =
            nav.frame.and_then(|n| n.checked_add(1)) == Some(frame) && nav.rect == Some(rect);
        if !continuous {
            nav.middle = None;
            nav.cursor = None;
        }
        nav.frame = Some(frame);
        nav.rect = Some(rect);
        let (events, latest, focused, middle_down, other_down, cancelled) = ui.input(|i| {
            (
                i.events.clone(),
                i.pointer.latest_pos(),
                i.focused,
                i.pointer.button_down(PointerButton::Middle),
                [
                    PointerButton::Primary,
                    PointerButton::Secondary,
                    PointerButton::Extra1,
                    PointerButton::Extra2,
                ]
                .into_iter()
                .any(|button| i.pointer.button_down(button)),
                i.raw.events.iter().any(cancels_navigation) || i.any_touches(),
            )
        });
        let on_image = |pos: Pos2| {
            pos.is_finite()
                && rect.contains(pos)
                && response.interact_rect.contains(pos)
                && ui.ctx().layer_id_at(pos) == Some(response.layer_id)
        };
        // Only the pre-smoothing capture can supply an actionable wheel.
        // Pointer-only batches retain the ordinary routed input.
        let wheel_owned = captured.is_some();
        let events = captured.map_or(events, |batch| batch.events);
        let has_position = events.iter().any(|event| position_event(event).is_some());
        let start = nav
            .cursor
            .or_else(|| (!has_position).then_some(latest).flatten());
        let allowed = allowed
            && focused
            && !cancelled
            && !other_down
            && response.enabled()
            && nav.refused_middle != Some(frame)
            && (!middle_down || nav.middle.is_none() || nav.claim_frame == Some(frame));
        if !allowed {
            nav.middle = None;
            nav.cursor = latest.filter(|p| p.is_finite());
            // Clear only this image's egui drag, never another control's.
            if ui.ctx().is_being_dragged(response.id) {
                ui.ctx().stop_dragging();
            }
            return;
        }
        let Some(mut camera) = self.effective else {
            nav.middle = None;
            nav.cursor = latest.filter(|p| p.is_finite());
            return;
        };
        let mut cursor = start;
        let mut changed = false;
        let to_raster = |pos: Pos2| {
            [
                f64::from(pos.x - rect.min.x) / f64::from(rect.width()) * raster[0] as f64,
                f64::from(pos.y - rect.min.y) / f64::from(rect.height()) * raster[1] as f64,
            ]
        };
        let delta = |a: Pos2, b: Pos2| {
            [
                f64::from(b.x - a.x) / f64::from(rect.width()) * raster[0] as f64,
                f64::from(b.y - a.y) / f64::from(rect.height()) * raster[1] as f64,
            ]
        };
        let options = ui.ctx().options(|o| o.input_options);
        let page = ui.input(|i| i.viewport_rect().height());
        for event in &events {
            match *event {
                Event::PointerButton {
                    button: PointerButton::Middle,
                    pos,
                    pressed: true,
                    ..
                } => {
                    // The user saw the previous rect before this press, not a freshly
                    // opened/relayouted panel. A press elsewhere can never arm a drag.
                    nav.middle = (continuous
                        && on_image(pos)
                        && (!middle_down || nav.claim_frame == Some(frame)))
                    .then_some(pos);
                    cursor = Some(pos);
                }
                Event::PointerMoved(pos) => {
                    if let Some(previous) = nav.middle {
                        if pos.is_finite() {
                            changed |= camera.pan(raster, delta(previous, pos));
                            nav.middle = Some(pos);
                        } else {
                            nav.middle = None;
                        }
                    }
                    cursor = Some(pos);
                }
                Event::PointerButton {
                    button: PointerButton::Middle,
                    pos,
                    pressed: false,
                    ..
                } => {
                    if let Some(previous) = nav.middle.take() {
                        if pos.is_finite() {
                            changed |= camera.pan(raster, delta(previous, pos));
                        }
                    }
                    cursor = Some(pos);
                }
                Event::MouseWheel {
                    unit,
                    delta: wheel,
                    phase: egui::TouchPhase::Move,
                    ..
                } if wheel_owned && wheel.y.is_finite() => {
                    let points = match unit {
                        egui::MouseWheelUnit::Point => f64::from(wheel.y),
                        egui::MouseWheelUnit::Line => {
                            f64::from(wheel.y) * f64::from(options.line_scroll_speed)
                        }
                        egui::MouseWheelUnit::Page => f64::from(wheel.y) * f64::from(page),
                    };
                    if let Some(at) = cursor.filter(|&at| on_image(at)) {
                        let factor = (points * f64::from(options.scroll_zoom_speed))
                            .clamp(-30., 30.)
                            .exp();
                        changed |= camera.zoom_about(raster, to_raster(at), factor);
                    }
                }
                _ => {}
            }
        }
        nav.cursor = latest.filter(|p| p.is_finite());
        if !middle_down {
            nav.middle = None;
        }
        if nav.middle.is_none() && ui.ctx().is_being_dragged(response.id) {
            // A late release or a canceled/non-owning middle press cannot
            // leave this image as egui's active drag.
            ui.ctx().stop_dragging();
        }
        if changed {
            self.camera = Some(camera);
            self.invalidate();
        }
    }

    // Returns true on a deliberate exit to the ordinary stopped Preview.
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        session: &Session,
        held: &mut Option<PausedPress>,
        input: GeometryInput,
    ) -> bool {
        let GeometryInput {
            selection,
            allowed,
            cancelled_primary,
            native_mouse_held,
        } = input;
        let direction = self.direction;
        let canvas_id = ui.make_persistent_id("geometry_navigation_canvas");
        if self.canvas_id != Some(canvas_id) {
            self.release_drag(ui.ctx());
            self.canvas_id = Some(canvas_id);
        }
        let compass = match direction {
            OrthographicView::Front => "Looking north; east is right and height is up.",
            OrthographicView::Side => "Looking east; south is right and height is up.",
            OrthographicView::Top => "Looking down; north is up and east is right.",
            OrthographicView::Isometric => "Looking northwest and down from above southeast.",
        };
        let selected = frame_target(session, selection);
        let highlighted = match selected {
            Ok(Target::CustomSurface(id)) => Some(id),
            _ => None,
        };
        let pictured = self.image.as_ref().is_some_and(|(key, texture)| {
            texture.is_some()
                && key.map == session.map_id()
                && key.revision == session.revision()
                && key.direction == direction
        });
        let action = ui
            .push_id(
                (
                    "geometry_controls",
                    session.map_id().0,
                    session.revision(),
                    direction.label(),
                ),
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let back = ui
                            .add_enabled(allowed, Button::new("Preview"))
                            .on_hover_text("Return to the stopped playable Preview.");
                        let cycle = ui
                            .add_enabled(allowed, Button::new(direction.label()))
                            .on_hover_text(format!(
                                "{compass} Next: {}.",
                                direction.next().label()
                            ));
                        let fit = ui
                            .add_enabled(allowed, Button::new("Fit"))
                            .on_hover_text("Fit the current map in this view.");
                        let frame_selected = selected_button(ui, selected, pictured, allowed);
                        let iso = ui.add_enabled(
                            allowed,
                            Button::new("Iso").selected(direction == OrthographicView::Isometric),
                        );
                        iso.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::WidgetType::Button,
                                iso.enabled(),
                                direction == OrthographicView::Isometric,
                                "Isometric view",
                            )
                        });
                        let iso = iso.on_hover_text(concat!(
                            "Isometric view from above southeast, looking northwest and down. ",
                            "Use the direction button to return to Front."
                        ));
                        if allowed && ui.is_enabled() {
                            match owned_click(
                                held,
                                &[&back, &cycle, &fit, &frame_selected, &iso],
                                cancelled_primary,
                                native_mouse_held,
                            ) {
                                Some(id) if id == back.id => Some(Action::Back),
                                Some(id) if id == cycle.id => Some(Action::Cycle),
                                Some(id) if id == fit.id => Some(Action::Fit),
                                Some(id) if id == frame_selected.id => Some(Action::FrameSelected),
                                Some(id)
                                    if id == iso.id && direction != OrthographicView::Isometric =>
                                {
                                    Some(Action::Isometric)
                                }
                                // Choosing the active Isometric view is a no-op, not Fit.
                                _ => None,
                            }
                        } else {
                            *held = None;
                            None
                        }
                    })
                    .inner
                },
            )
            .inner;
        let frame_requested = match action {
            Some(Action::FrameSelected) => true,
            Some(action) => {
                match action {
                    Action::Back => {
                        self.release_drag(ui.ctx());
                        return true;
                    }
                    Action::Cycle => self.direction = direction.next(),
                    Action::Fit => {}
                    Action::Isometric => self.direction = OrthographicView::Isometric,
                    Action::FrameSelected => unreachable!(),
                }
                self.release_drag(ui.ctx());
                self.fit();
                ui.ctx().request_repaint();
                // The new direction/Fit controls and picture appear together on the next pass.
                return false;
            }
            None => false,
        };

        if session.compiled().floors().is_empty()
            && session
                .map()
                .dungeon()
                .layout()
                .custom_surfaces()
                .is_empty()
        {
            self.release_drag(ui.ctx());
            self.fit();
            ui.label("No geometry to show.");
            return false;
        }

        let size = ui.available_size();
        if !size.is_finite() || size.x < 16. || size.y < 16. {
            self.release_drag(ui.ctx());
            self.invalidate();
            self.cancel_navigation();
            ui.label("Enlarge the Geometry dock to see the map.");
            return false;
        }
        // Keep the image proportional to its display rectangle and bound its physical sampling
        // budget, also in a very tall or wide dock. This is independent of the walk's texture.
        let pixels = size * ui.pixels_per_point();
        let scale = (768. / pixels.x.max(pixels.y)).min(1.);
        let raster =
            [pixels.x, pixels.y].map(|extent| (extent * scale).round().clamp(1., 768.) as usize);
        if frame_requested {
            // Fit using the actual image size after the header (including
            // wrapped controls), not a previous layout's cached raster.
            if let Some(camera) = selected.ok().and_then(|target| {
                frame_selected_camera(
                    session.compiled(),
                    session.map().dungeon().layout(),
                    target,
                    direction,
                    raster,
                )
            }) {
                self.release_drag(ui.ctx());
                self.camera = Some(camera);
                self.invalidate();
                self.cancel_navigation();
            }
        }
        self.render(ui, session, raster, highlighted);
        if self.effective.is_none() {
            self.release_drag(ui.ctx());
            self.cancel_navigation();
            ui.label("Geometry unavailable.");
            return false;
        }
        let (_, rect) = ui.allocate_space(size);
        let rect = rect.round_to_pixels(ui.pixels_per_point());
        // Keep the old hover-only widget for primary/secondary input. A
        // verified middle press alone claims egui's drag ID before layout.
        let response = ui.interact(rect, canvas_id, egui::Sense::hover());
        // Do not replay any old-image gesture into a just-framed camera.
        self.navigate(
            ui,
            &response,
            rect,
            raster,
            allowed && ui.is_enabled() && !frame_requested,
        );
        self.render(ui, session, raster, highlighted);
        if let Some((_, Some(texture))) = &self.image {
            if !pictured && selected.is_ok() {
                // The header was drawn before the fresh picture. Repaint
                // once so the newly available Frame action is enabled
                // without waiting for another pointer/key event.
                ui.ctx().request_repaint();
            }
            egui::Image::new((texture.id(), size)).paint_at(ui, rect);
            if let Some((key, _)) = self.image.as_ref() {
                let owner = WheelOwner {
                    viewport: ui.ctx().viewport_id(),
                    frame: ui.ctx().cumulative_frame_nr(),
                    key: *key,
                    id: response.id,
                    layer: response.layer_id,
                    rect,
                    clip: response.interact_rect.intersect(rect),
                    cursor: self.navigation.cursor,
                    middle: self.navigation.middle.is_some(),
                    allowed: allowed && response.enabled() && ui.is_enabled(),
                };
                GeometryWheel::publish(ui.ctx(), owner);
            }
        } else {
            ui.put(rect, egui::Label::new("Geometry unavailable."));
        }
        false
    }
}
