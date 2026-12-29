//! Read-only orthographic inspection of the active compiled revision, not a walk.
use super::{owned_click, PausedPress};
use crate::preview::scene::{render_orthographic, OrthographicView};
use bdrpg::project::MapId;
use bevy_egui::egui::{self, Button, Ui};
use editor_model::Session;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ImageKey {
    pub(super) map: MapId,
    pub(super) revision: u64,
    pub(super) direction: OrthographicView,
    pub(super) raster: [usize; 2],
}

pub(super) struct Geometry {
    pub(super) direction: OrthographicView,
    // Only the current active map and projection are retained, including a failed render.
    pub(super) image: Option<(ImageKey, Option<egui::TextureHandle>)>,
}

impl Default for Geometry {
    fn default() -> Self {
        Self {
            direction: OrthographicView::Front,
            image: None,
        }
    }
}

impl Geometry {
    pub(super) fn invalidate(&mut self) {
        self.image = None;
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
                        if allowed && ui.is_enabled() {
                            match owned_click(
                                held,
                                &[&back, &cycle],
                                cancelled_primary,
                                native_mouse_held,
                            ) {
                                Some(id) if id == back.id => Some(true),
                                Some(_) => Some(false),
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
        if let Some(exit) = action {
            if exit {
                return true;
            }
            self.direction = direction.next();
            self.invalidate();
            ui.ctx().request_repaint();
            // The new direction's button and picture appear together on the next pass.
            return false;
        }

        if !session
            .map()
            .dungeon()
            .layout()
            .custom_surfaces()
            .is_empty()
        {
            self.invalidate();
            ui.label("Geometry needs a map without custom surfaces.");
            return false;
        }
        if session.compiled().floors().is_empty() {
            self.invalidate();
            ui.label("No geometry to show.");
            return false;
        }

        let size = ui.available_size();
        if size.x < 16. || size.y < 16. {
            self.invalidate();
            ui.label("Enlarge the Geometry dock to see the map.");
            return false;
        }
        // Keep the image proportional to its display rectangle and bound its physical sampling
        // budget, also in a very tall or wide dock. This is independent of the walk's texture.
        let pixels = size * ui.pixels_per_point();
        let scale = (768. / pixels.x.max(pixels.y)).min(1.);
        let raster =
            [pixels.x, pixels.y].map(|extent| (extent * scale).round().clamp(1., 768.) as usize);
        let key = ImageKey {
            map: session.map_id(),
            revision: session.revision(),
            direction,
            raster,
        };
        if self.image.as_ref().map(|(previous, _)| *previous) != Some(key) {
            let texture = render_orthographic(session.compiled(), direction, raster).map(|image| {
                ui.ctx()
                    .load_texture("geometry", image, egui::TextureOptions::LINEAR)
            });
            self.image = Some((key, texture));
        }
        if let Some((_, Some(texture))) = &self.image {
            ui.add(egui::Image::new((texture.id(), size)).sense(egui::Sense::hover()));
        } else {
            ui.label("Geometry unavailable.");
        }
        false
    }
}
