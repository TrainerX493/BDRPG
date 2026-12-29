//! Read-only orthographic inspection of the active compiled revision, not a walk.
use super::{owned_click, PausedPress};
use crate::preview::scene::{render_orthographic, OrthographicCamera, OrthographicView};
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
    wheel_claimed: bool,
}

enum Action {
    Back,
    Cycle,
    Fit,
}

impl Default for Geometry {
    fn default() -> Self {
        Self {
            direction: OrthographicView::Front,
            image: None,
            camera: None,
            effective: None,
            navigation: Navigation::default(),
            canvas_id: None,
        }
    }
}

impl Geometry {
    pub(super) fn invalidate(&mut self) {
        self.image = None;
        self.effective = None;
    }

    pub(super) fn cancel_navigation(&mut self) {
        self.navigation = Navigation::default();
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

    fn render(&mut self, ui: &Ui, session: &Session, raster: [usize; 2]) {
        let key = ImageKey {
            map: session.map_id(),
            revision: session.revision(),
            direction: self.direction,
            raster,
            camera: self.camera,
        };
        if self.image.as_ref().map(|(previous, _)| *previous) != Some(key) {
            let rendered =
                render_orthographic(session.compiled(), self.direction, raster, self.camera);
            self.effective = rendered.as_ref().map(|(_, camera)| *camera);
            let texture = rendered.map(|(image, _)| {
                ui.ctx()
                    .load_texture("geometry", image, egui::TextureOptions::LINEAR)
            });
            self.image = Some((key, texture));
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
        let nav = &mut self.navigation;
        // Egui may discard a layout pass. Never apply one input batch more than once.
        if nav.frame == Some(frame) {
            if nav.wheel_claimed {
                ui.ctx()
                    .input_mut(|i| i.events.retain(|e| !matches!(e, Event::MouseWheel { .. })));
            }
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
        nav.wheel_claimed = false;

        // Use the known pointer at the beginning of the batch, then each real
        // position. Wheel messages themselves carry no position; the native
        // adapter's stock wheel writer also runs after the pointer writer.
        // A batch spanning this image and another pane must not zoom either
        // using the final pointer position. Ordinary Map View wheel is untouched.
        let position_event = |event: &Event| match *event {
            Event::PointerMoved(pos) | Event::PointerButton { pos, .. } => Some(Some(pos)),
            Event::PointerGone => Some(None),
            _ => None,
        };
        let (events, positions, latest, focused, middle_down, other_down, cancelled) =
            ui.input(|i| {
                let cancelled = i.raw.events.iter().any(|event| {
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
                });
                (
                    i.events.clone(),
                    i.raw
                        .events
                        .iter()
                        .filter_map(position_event)
                        .collect::<Vec<_>>(),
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
                    cancelled || i.any_touches(),
                )
            });
        let on_image = |pos: Pos2| {
            pos.is_finite()
                && rect.contains(pos)
                && response.interact_rect.contains(pos)
                && ui.ctx().layer_id_at(pos) == Some(response.layer_id)
        };
        let has_position = !positions.is_empty();
        let start = nav
            .cursor
            .or_else(|| (!has_position).then_some(latest).flatten());
        let mut inside = start.is_some_and(on_image);
        let mut outside = start.is_none_or(|pos| !on_image(pos));
        for pos in positions {
            inside |= pos.is_some_and(on_image);
            outside |= pos.is_none_or(|pos| !on_image(pos));
        }
        let has_wheel = events.iter().any(|e| matches!(e, Event::MouseWheel { .. }));
        if has_wheel && (inside || nav.middle.is_some()) {
            nav.wheel_claimed = true;
            ui.ctx()
                .input_mut(|i| i.events.retain(|e| !matches!(e, Event::MouseWheel { .. })));
        }
        let allowed = allowed && focused && !cancelled && !other_down && response.enabled();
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
                    nav.middle = (continuous && on_image(pos)).then_some(pos);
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
                } if inside && !outside && wheel.y.is_finite() => {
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
        if nav.middle.is_some() {
            // Egui hit-tests the batch's final pointer. Keep a verified middle
            // press with its actual image so Map View cannot take that drag.
            ui.ctx().set_dragged_id(response.id);
        } else if ui.ctx().is_being_dragged(response.id) {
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
        allowed: bool,
        cancelled_primary: bool,
        native_mouse_held: Option<bool>,
    ) -> bool {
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
        };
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
                        if allowed && ui.is_enabled() {
                            match owned_click(
                                held,
                                &[&back, &cycle, &fit],
                                cancelled_primary,
                                native_mouse_held,
                            ) {
                                Some(id) if id == back.id => Some(Action::Back),
                                Some(id) if id == cycle.id => Some(Action::Cycle),
                                Some(_) => Some(Action::Fit),
                                None => None,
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
        if let Some(action) = action {
            match action {
                Action::Back => {
                    self.release_drag(ui.ctx());
                    return true;
                }
                Action::Cycle => self.direction = direction.next(),
                Action::Fit => {}
            }
            self.release_drag(ui.ctx());
            self.fit();
            ui.ctx().request_repaint();
            // The new direction/Fit controls and picture appear together on the next pass.
            return false;
        }

        if !session
            .map()
            .dungeon()
            .layout()
            .custom_surfaces()
            .is_empty()
        {
            self.release_drag(ui.ctx());
            self.fit();
            ui.label("Geometry needs a map without custom surfaces.");
            return false;
        }
        if session.compiled().floors().is_empty() {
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
        self.render(ui, session, raster);
        if self.effective.is_none() {
            self.release_drag(ui.ctx());
            self.cancel_navigation();
            ui.label("Geometry unavailable.");
            return false;
        }
        let (_, rect) = ui.allocate_space(size);
        let rect = rect.round_to_pixels(ui.pixels_per_point());
        // Keep the old hover-only widget for primary/secondary input. A
        // verified middle press alone claims egui's drag ID in navigate().
        let response = ui.interact(rect, canvas_id, egui::Sense::hover());
        self.navigate(ui, &response, rect, raster, allowed && ui.is_enabled());
        self.render(ui, session, raster);
        if let Some((_, Some(texture))) = &self.image {
            egui::Image::new((texture.id(), size)).paint_at(ui, rect);
        } else {
            ui.put(rect, egui::Label::new("Geometry unavailable."));
        }
        false
    }
}
