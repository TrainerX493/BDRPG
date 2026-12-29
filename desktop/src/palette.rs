//! The owner-selected Layout B (#332): seven equal, clockwise brush sectors.
use crate::shortcuts::{Action, Keymap};
use crate::workspace::BRUSHES;
use bevy_egui::egui::{self, vec2, Align2, Color32, Event, PointerButton, Pos2, Rect, Stroke};
use editor_model::Tool;
use std::f32::consts::TAU;

// Preserve the existing workspace's minimum initial map allowance. The ring
// fits the actual Map View (and shrinks proportionally in a narrowed dock).
pub const SIZE: egui::Vec2 = vec2(191., 149.);
pub(crate) const OPEN_AFTER: f64 = 0.250;
pub(crate) const CANCEL_PASTE_AFTER: f64 = 1.200;
pub(crate) const MOVE_LIMIT: f32 = 7.;
const OUTER: f32 = 107.;
const INNER: f32 = 25.;
const PAD: f32 = 6.;
const TOOLS: [Tool; 7] = [
    Tool::Floor,
    Tool::Erase,
    Tool::Wall,
    Tool::Fill,
    Tool::Select,
    Tool::Door,
    Tool::Opening,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Open,
    Dismissed,
    Chosen(Tool),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Ring {
    pub anchor: Pos2,
    pub center: Pos2,
    scale: f32,
}

impl Ring {
    pub(crate) fn new(frame: Rect, anchor: Pos2) -> Option<Self> {
        if !frame.is_finite() || !anchor.is_finite() {
            return None;
        }
        let scale = (frame.width().min(frame.height()) / (2. * (OUTER + PAD))).min(1.);
        if scale <= 0. {
            return None;
        }
        let inset = (OUTER + PAD) * scale;
        let clamp = |x: f32, lo: f32, hi: f32| {
            if lo + inset >= hi - inset {
                (lo + hi) * 0.5
            } else {
                x.clamp(lo + inset, hi - inset)
            }
        };
        Some(Self {
            anchor,
            center: egui::pos2(
                clamp(anchor.x, frame.left(), frame.right()),
                clamp(anchor.y, frame.top(), frame.bottom()),
            ),
            scale,
        })
    }

    fn outer(self) -> f32 {
        OUTER * self.scale
    }
    fn inner(self) -> f32 {
        INNER * self.scale
    }
    pub(crate) fn bounds(self) -> Rect {
        Rect::from_center_size(self.center, egui::Vec2::splat(2. * self.outer()))
    }
    fn point(self, radius: f32, angle: f32) -> Pos2 {
        self.center + vec2(angle.sin(), -angle.cos()) * radius
    }
    fn angle(i: usize) -> f32 {
        TAU * i as f32 / TOOLS.len() as f32
    }
    fn label(self, i: usize) -> Pos2 {
        self.point((self.outer() + self.inner()) * 0.56, Self::angle(i))
    }

    /// Use the displayed, inward-shifted center, not the original press.
    /// Like the approved prototype, the little drawn gaps don't consume angles.
    pub(crate) fn hit(self, at: Pos2) -> Option<Tool> {
        if !at.is_finite() {
            return None;
        }
        let delta = at - self.center;
        let radius = delta.length();
        if radius < self.inner() || radius > self.outer() {
            return None;
        }
        let angle = delta.x.atan2(-delta.y).rem_euclid(TAU);
        let i = (angle / (TAU / TOOLS.len() as f32)).round() as usize % TOOLS.len();
        Some(TOOLS[i])
    }
}

// Kept for the keyboard-opened (P or rebound shortcut) persistent menu.
// The same ring geometry and sectors are used by the captured right hold.
pub struct Popup {
    anchor: Pos2,
    ring: Option<Ring>,
    pressed: Option<(Tool, Pos2, f64)>,
}

fn moved_too_far(origin: Pos2, event: &Event, limit: f32) -> bool {
    matches!(*event, Event::PointerMoved(pos) | Event::PointerButton {
        pos, button: PointerButton::Primary, pressed: false, ..
    } if !pos.is_finite() || origin.distance(pos) > limit)
}

// A palette requested alongside Undo or Redo can dismiss clicks, not a drag in the same batch.
pub fn clicks_only(ctx: &egui::Context) -> bool {
    let limit = ctx.options(|o| o.input_options.max_click_dist);
    ctx.input(|input| {
        let mut origin = None;
        for event in &input.events {
            if origin.is_some_and(|start| moved_too_far(start, event, limit)) {
                return false;
            }
            if let Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                ..
            } = *event
            {
                origin = pressed.then_some(pos);
            }
        }
        origin.is_none()
    })
}

impl Popup {
    pub fn new(anchor: Pos2) -> Self {
        Self {
            anchor,
            ring: None,
            pressed: None,
        }
    }

    // Resolve each click against what the user saw. Egui's clicked flag may
    // describe a different click/position later in the same pass.
    fn dismiss(&mut self, input: &egui::InputState, limits: egui::InputOptions) -> Outcome {
        if input.key_pressed(egui::Key::Escape)
            || input.events.contains(&Event::WindowFocused(false))
        {
            return Outcome::Dismissed;
        }
        let Some(ring) = self.ring else {
            return Outcome::Open;
        };
        for event in &input.events {
            if self
                .pressed
                .is_some_and(|(_, start, _)| moved_too_far(start, event, limits.max_click_dist))
            {
                self.pressed = None;
            }
            let Event::PointerButton {
                pos,
                button,
                pressed,
                ..
            } = *event
            else {
                continue;
            };
            if button != PointerButton::Primary {
                if !pressed && !ring.bounds().contains(pos) {
                    return Outcome::Dismissed;
                }
                continue;
            }
            if !pos.is_finite() || !ring.bounds().contains(pos) {
                return Outcome::Dismissed;
            }
            let hit = ring.hit(pos);
            if pressed {
                let Some(brush) = hit else {
                    return Outcome::Dismissed;
                };
                self.pressed = Some((brush, pos, input.time));
            } else if let Some((brush, _, start)) = self.pressed.take() {
                if hit == Some(brush) && input.time - start <= limits.max_click_duration {
                    return Outcome::Chosen(brush);
                }
            }
        }
        Outcome::Open
    }
}

pub fn show(
    ctx: &egui::Context,
    frame: Rect,
    popup: &mut Popup,
    tool: Tool,
    keys: &Keymap,
) -> Outcome {
    let limits = ctx.options(|o| o.input_options);
    let outcome = ctx.input(|i| popup.dismiss(i, limits));
    if outcome != Outcome::Open {
        return outcome;
    }
    let Some(ring) = Ring::new(frame, popup.anchor) else {
        return Outcome::Dismissed;
    };
    popup.ring = Some(ring);
    let hot = ctx
        .input(|i| i.pointer.hover_pos())
        .and_then(|pos| ring.hit(pos));
    draw(ctx, frame, ring, tool, hot, keys, true)
}

/// Draw exactly the same visible annulus for the persistent and captured menu.
/// In the captured mode ONLY the owning right release can activate a sector.
pub(crate) fn draw(
    ctx: &egui::Context,
    frame: Rect,
    ring: Ring,
    selected: Tool,
    hot: Option<Tool>,
    keys: &Keymap,
    clickable: bool,
) -> Outcome {
    let bounds = ring.bounds();
    let mut outcome = Outcome::Open;
    egui::Area::new("quick_tools".into())
        .order(egui::Order::Foreground)
        .movable(false)
        .fade_in(false)
        .default_size(bounds.size())
        .fixed_pos(bounds.min)
        .constrain_to(frame)
        // Ring::new already clamps precisely. Do not let last pass's Area
        // size shift the displayed center during a resize.
        .constrain(false)
        .show(ctx, |ui| {
            ui.set_min_size(bounds.size());
            // Draw on the actual foreground layer even on Area's first
            // (invisible widget-sizing) pass. A held release must see the
            // same ring that was admitted on the preceding timer update.
            let painter = ctx.layer_painter(ui.layer_id()).with_clip_rect(frame);
            let visuals = ui.visuals();
            let dark = visuals.dark_mode;
            let ring_fill = if dark {
                Color32::from_rgb(38, 50, 56)
            } else {
                Color32::from_rgb(230, 236, 238)
            };
            let hot_fill = if dark {
                Color32::from_rgb(182, 122, 56)
            } else {
                Color32::from_rgb(217, 165, 79)
            };
            let center_fill = if dark {
                Color32::from_rgb(23, 30, 34)
            } else {
                Color32::from_rgb(245, 248, 248)
            };
            let accent = if dark {
                Color32::from_rgb(241, 186, 99)
            } else {
                Color32::from_rgb(133, 81, 19)
            };
            let line = if dark {
                Color32::from_rgb(60, 69, 76)
            } else {
                Color32::from_rgb(165, 177, 183)
            };
            let scale = ring.scale;
            let stroke = Stroke::new(scale, line);
            // The tether marks the original press when clamping moved the menu.
            if ring.anchor.distance(ring.center) > 2. * scale {
                painter.extend(egui::Shape::dashed_line(
                    &[ring.anchor, ring.center],
                    Stroke::new(1.5 * scale, accent),
                    4. * scale,
                    3. * scale,
                ));
                painter.circle_filled(ring.anchor, 4. * scale, accent);
            }
            let half = TAU / (2. * TOOLS.len() as f32);
            let gap = 1.0_f32.to_radians();
            for (i, brush) in TOOLS.into_iter().enumerate() {
                let &(_, _, name, _) = BRUSHES
                    .iter()
                    .find(|entry| entry.0 == brush)
                    .expect("marking menu brush");
                let (a, b) = (Ring::angle(i) - half + gap, Ring::angle(i) + half - gap);
                let fill = if hot == Some(brush) {
                    hot_fill
                } else {
                    ring_fill
                };
                let mut mesh = egui::Mesh::default();
                let mut outline = Vec::new();
                // A ring wedge is not convex. Build it from pairs of radial samples.
                const STEPS: u32 = 12;
                for k in 0..=STEPS {
                    let angle = a + (b - a) * k as f32 / STEPS as f32;
                    let outer = ring.point(ring.outer(), angle);
                    let inner = ring.point(ring.inner(), angle);
                    mesh.colored_vertex(outer, fill);
                    mesh.colored_vertex(inner, fill);
                    outline.push(outer);
                    if k != 0 {
                        let v = 2 * k;
                        mesh.add_triangle(v - 2, v - 1, v);
                        mesh.add_triangle(v, v - 1, v + 1);
                    }
                }
                for k in (0..=STEPS).rev() {
                    outline.push(ring.point(ring.inner(), a + (b - a) * k as f32 / STEPS as f32));
                }
                outline.push(outline[0]);
                painter.add(egui::Shape::mesh(mesh));
                painter.add(egui::Shape::line(
                    outline,
                    if selected == brush {
                        Stroke::new(1.5 * scale, accent)
                    } else {
                        stroke
                    },
                ));
                let center = ring.label(i);
                let response = ui.interact(
                    Rect::from_center_size(center, vec2(38., 36.) * scale),
                    ui.id().with(("radial_brush", i)),
                    if clickable {
                        egui::Sense::click()
                    } else {
                        egui::Sense::hover()
                    },
                );
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, clickable, name)
                });
                // Keyboard/accessibility focus is a separate visible cue from
                // the current brush and the pointer-hot sector. Captured
                // right-hold wedges are not keyboard targets.
                if clickable && response.has_focus() {
                    painter.rect_stroke(
                        response.rect.expand(scale),
                        3. * scale,
                        Stroke::new(2. * scale, visuals.selection.stroke.color),
                        egui::StrokeKind::Inside,
                    );
                }
                let color = if hot == Some(brush) {
                    if dark {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(23, 40, 46)
                    }
                } else {
                    visuals.text_color()
                };
                icon(&painter, center - vec2(0., 9.) * scale, brush, color, scale);
                painter.text(
                    center + vec2(0., 11.) * scale,
                    Align2::CENTER_CENTER,
                    name,
                    egui::FontId::proportional(11. * scale),
                    color,
                );
                if clickable && response.clicked() && !response.clicked_by(PointerButton::Primary) {
                    outcome = Outcome::Chosen(brush);
                }
                response.on_hover_text(format!("{name}  {}", keys.hint(Action::Brush(brush))));
            }
            painter.circle(
                ring.center,
                ring.inner(),
                center_fill,
                Stroke::new(2. * scale, line),
            );
            painter.text(
                ring.center,
                Align2::CENTER_CENTER,
                "Cancel",
                egui::FontId::proportional(11. * scale),
                visuals.text_color(),
            );
        });
    outcome
}

#[cfg(test)]
pub(crate) fn brush_point(bounds: Rect, brush: Tool) -> Pos2 {
    let i = TOOLS
        .iter()
        .position(|&tool| tool == brush)
        .expect("known brush");
    Ring {
        anchor: bounds.center(),
        center: bounds.center(),
        scale: bounds.width().min(bounds.height()) / (2. * OUTER),
    }
    .label(i)
}

fn icon(p: &egui::Painter, center: Pos2, tool: Tool, color: Color32, scale: f32) {
    let at = |x, y| center + vec2(x, y) * scale;
    let line = |a, b| p.line_segment([a, b], Stroke::new(1.8 * scale, color));
    let bar = |x, y, w, h| {
        p.rect_filled(
            Rect::from_center_size(at(x, y), vec2(w, h) * scale),
            scale,
            color,
        )
    };
    match tool {
        Tool::Floor => {
            for x in [-4., 4.] {
                for y in [-4., 4.] {
                    bar(x, y, 6., 6.);
                }
            }
        }
        Tool::Wall => {
            bar(0., -4., 9., 5.);
            for x in [-6., 6.] {
                bar(x, 3., 10., 5.);
                bar(1.5 * x, -4., 5., 5.);
            }
        }
        Tool::Door => {
            line(at(-6., 7.), at(-6., -7.));
            line(at(-6., -7.), at(6., -7.));
            line(at(6., -7.), at(6., 7.));
            bar(2., 1., 2.5, 2.5);
        }
        Tool::Opening | Tool::Clear => {
            for x in [-8., 8.] {
                bar(x, 0., 6., 4.);
            }
            line(at(-6., 7.), at(6., -7.));
        }
        Tool::Erase => {
            p.add(egui::Shape::convex_polygon(
                vec![
                    at(-8., 2.),
                    at(1., -7.),
                    at(8., 0.),
                    at(1., 7.),
                    at(-3., 7.),
                ],
                Color32::TRANSPARENT,
                Stroke::new(1.6 * scale, color),
            ));
            line(at(-4., -2.), at(3., 5.));
        }
        Tool::Fill => {
            p.add(egui::Shape::convex_polygon(
                vec![at(-9., 0.), at(-2., -7.), at(5., 0.), at(-2., 7.)],
                Color32::TRANSPARENT,
                Stroke::new(1.6 * scale, color),
            ));
            line(at(-8., -7.), at(-2., -1.));
            p.circle_filled(at(8., 5.), 2.5 * scale, color);
        }
        Tool::Select => {
            // A dashed square: four corners and four short edge marks.
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                line(at(8. * x, 7. * y), at(4. * x, 7. * y));
                line(at(8. * x, 7. * y), at(8. * x, 3. * y));
            }
            for (a, b) in [
                (at(-1., -7.), at(1., -7.)),
                (at(-1., 7.), at(1., 7.)),
                (at(-8., -1.), at(-8., 1.)),
                (at(8., -1.), at(8., 1.)),
            ] {
                line(a, b);
            }
        }
    }
}

#[test]
fn seven_equal_sectors_fit_each_corner_and_keep_the_original_anchor() {
    let frame = Rect::from_min_size(egui::pos2(210., 48.), vec2(413., 396.));
    for frame in [
        frame,
        Rect::from_center_size(frame.center(), vec2(140., 180.)),
    ] {
        for anchor in [
            frame.min,
            frame.right_top(),
            frame.left_bottom(),
            frame.max,
            frame.center(),
        ] {
            let ring = Ring::new(frame, anchor).unwrap();
            assert!(
                frame.expand(0.01).contains_rect(ring.bounds()),
                "{frame:?}: {:?}",
                ring.bounds()
            );
            assert_eq!(ring.anchor, anchor);
            assert_eq!(ring.hit(ring.center), None);
            assert_eq!(ring.hit(ring.center + vec2(0., ring.outer() + 1.)), None);
            // Independent approved layout oracle: zero degrees is north,
            // clockwise, with literal seven-sector order. Do not derive
            // expected order or positions from the production TOOLS/angle.
            let approved = [
                Tool::Floor,
                Tool::Erase,
                Tool::Wall,
                Tool::Fill,
                Tool::Select,
                Tool::Door,
                Tool::Opening,
            ];
            let r = (ring.inner() + ring.outer()) / 2.;
            let point = |degrees: f32| {
                let a = degrees.to_radians();
                ring.center + vec2(a.sin(), -a.cos()) * r
            };
            let step = 360. / 7.;
            for (i, tool) in approved.into_iter().enumerate() {
                let angle = i as f32 * step;
                for offset in [-step / 2. + 0.1, 0., step / 2. - 0.1] {
                    assert_eq!(ring.hit(point(angle + offset)), Some(tool));
                }
                assert_eq!(
                    ring.hit(point(angle + step / 2. + 0.1)),
                    Some(approved[(i + 1) % 7])
                );
                assert_eq!(
                    ring.hit(point(angle - step / 2. - 0.1)),
                    Some(approved[(i + 6) % 7])
                );
                assert_eq!(ring.hit(ring.label(i)), Some(tool));
            }
        }
    }
}

#[test]
fn persistent_menu_fits_each_corner_and_selects_the_same_sector() {
    use egui::{pos2, Modifiers};
    let ctx = egui::Context::default();
    let frame = Rect::from_min_size(pos2(210., 48.), vec2(413., 396.));
    let root = tempfile::tempdir().unwrap();
    let keys = Keymap::from_path(Ok(root.path().join("keys")), std::path::Path::new("."));
    let mut popup = Popup::new(frame.center());
    let mut draw = |anchor, events| {
        let mut outcome = Outcome::Open;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 680.))),
                events,
                ..Default::default()
            },
            |ui| {
                popup.anchor = anchor;
                outcome = show(ui.ctx(), frame, &mut popup, Tool::Floor, &keys);
            },
        )
        .drop_without_applying_deltas();
        outcome
    };
    for anchor in [frame.min, frame.right_top(), frame.left_bottom(), frame.max] {
        assert_eq!(draw(anchor, vec![]), Outcome::Open);
        let rect = ctx.memory(|m| m.area_rect("quick_tools").unwrap());
        assert!(frame.expand(0.5).contains_rect(rect), "{rect:?}");
    }
    let anchor = frame.center();
    let ring = Ring::new(frame, anchor).unwrap();
    let pos = ring.label(2);
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    draw(anchor, vec![Event::PointerMoved(pos)]);
    assert_eq!(draw(anchor, vec![button(true)]), Outcome::Open);
    assert_eq!(
        draw(anchor, vec![button(false)]),
        Outcome::Chosen(Tool::Wall)
    );
}
