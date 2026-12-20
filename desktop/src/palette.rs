use crate::shortcuts::{Action, Keymap};
use crate::workspace::BRUSHES;
use bevy_egui::egui::{self, vec2, Align2, Color32, Event, PointerButton, Pos2, Rect, Stroke};
use editor_model::Tool;

pub const SIZE: egui::Vec2 = vec2(191., 149.);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Open,
    Dismissed,
    Chosen(Tool),
}

pub struct Popup {
    anchor: Pos2,
    bounds: Rect,
    slots: [Rect; BRUSHES.len()],
    pressed: Option<(Tool, Pos2, f64)>,
}

fn moved_too_far(origin: Pos2, event: &Event, limit: f32) -> bool {
    matches!(*event, Event::PointerMoved(pos) | Event::PointerButton {
        pos, button: PointerButton::Primary, pressed: false, ..
    } if origin.distance(pos) > limit)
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
            bounds: Rect::NOTHING,
            slots: [Rect::NOTHING; BRUSHES.len()],
            pressed: None,
        }
    }

    // egui hit-tests the last pointer position, even when it moved after release.
    // Resolve the click against the buttons the user saw, before drawing again.
    fn dismiss(&mut self, input: &egui::InputState, limits: egui::InputOptions) -> Outcome {
        if input.key_pressed(egui::Key::Escape) {
            return Outcome::Dismissed;
        }
        if self.bounds == Rect::NOTHING {
            return Outcome::Open;
        }
        // primary_clicked describes the entire pass, not this release.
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
            if (button == PointerButton::Primary || !pressed) && !self.bounds.contains(pos) {
                return Outcome::Dismissed;
            }
            if button != PointerButton::Primary {
                continue;
            }
            let hit = self
                .slots
                .iter()
                .position(|rect| rect.contains(pos))
                .map(|i| BRUSHES[i].0);
            if pressed {
                self.pressed = hit.map(|brush| (brush, pos, input.time));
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
    let mut outcome = ctx.input(|i| popup.dismiss(i, limits));
    if outcome != Outcome::Open {
        return outcome;
    }
    let area = egui::Area::new("quick_tools".into())
        .order(egui::Order::Foreground)
        .movable(false)
        .default_size(SIZE)
        .fixed_pos(popup.anchor - SIZE * 0.5)
        .constrain_to(frame)
        .show(ctx, |ui| {
            ui.set_min_size(SIZE);
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                let cell = vec2(57., 43.);
                ui.set_width(177.);
                ui.spacing_mut().item_spacing = vec2(3., 3.);
                for (row_index, row) in BRUSHES.chunks(3).enumerate() {
                    ui.horizontal(|ui| {
                        for (column, &(brush, _, name, _)) in row.iter().enumerate() {
                            let response =
                                ui.add_sized(cell, egui::Button::new("").selected(tool == brush));
                            popup.slots[row_index * 3 + column] = response.interact_rect;
                            let center = response.rect.center();
                            let color = ui
                                .style()
                                .interact_selectable(&response, tool == brush)
                                .text_color();
                            icon(ui.painter(), center - vec2(0., 7.), brush, color);
                            ui.painter().text(
                                center + vec2(0., 11.),
                                Align2::CENTER_CENTER,
                                name,
                                egui::FontId::proportional(12.),
                                color,
                            );
                            let response = response.on_hover_text(format!(
                                "{name}  {}",
                                keys.hint(Action::Brush(brush))
                            ));
                            if response.clicked() && !response.clicked_by(PointerButton::Primary) {
                                outcome = Outcome::Chosen(brush);
                            }
                        }
                    });
                }
            });
        });
    popup.bounds = area.response.rect.intersect(frame);
    outcome
}

fn icon(p: &egui::Painter, center: Pos2, tool: Tool, color: Color32) {
    let at = |x, y| center + vec2(x, y);
    let line = |a, b| p.line_segment([a, b], Stroke::new(1.8, color));
    let bar = |x, y, w, h| p.rect_filled(Rect::from_center_size(at(x, y), vec2(w, h)), 1., color);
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
            if tool == Tool::Clear {
                line(at(-6., 7.), at(6., -7.));
            }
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
                Stroke::new(1.6, color),
            ));
            line(at(-4., -2.), at(3., 5.));
        }
        Tool::Fill => {
            p.add(egui::Shape::convex_polygon(
                vec![at(-9., 0.), at(-2., -7.), at(5., 0.), at(-2., 7.)],
                Color32::TRANSPARENT,
                Stroke::new(1.6, color),
            ));
            line(at(-8., -7.), at(-2., -1.));
            p.circle_filled(at(8., 5.), 2.5, color);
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
fn palette_fits_at_each_corner_and_selects_the_same_brush() {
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
        assert!(frame.contains_rect(rect), "{rect:?}");
    }
    let anchor = frame.center();
    let pos = anchor + vec2(60., -46.);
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

#[test]
fn first_right_click_stays_open_at_both_ui_scales() {
    use egui::{pos2, Modifiers};
    let root = tempfile::tempdir().unwrap();
    let keys = Keymap::from_path(Ok(root.path().join("keys")), std::path::Path::new("."));
    for scale in [1., 1.5] {
        let frame = Rect::from_min_max(
            pos2(210., 72.),
            pos2(1366. / scale - 230., 768. / scale - 22.),
        );
        let inset = frame.shrink(2.);
        for pos in [
            inset.min,
            inset.right_top(),
            inset.left_bottom(),
            inset.max,
            inset.center(),
        ] {
            let ctx = egui::Context::default();
            let mut outcome = Outcome::Open;
            for pressed in [true, false] {
                let mut input = egui::RawInput::default();
                input
                    .viewports
                    .get_mut(&egui::ViewportId::ROOT)
                    .unwrap()
                    .native_pixels_per_point = Some(scale);
                input.events.push(Event::PointerMoved(pos));
                input.events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Secondary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
                ctx.run_ui(input, |ui| {
                    if ui.input(|i| i.pointer.secondary_released()) {
                        outcome = show(ui.ctx(), frame, &mut Popup::new(pos), Tool::Floor, &keys);
                    }
                })
                .drop_without_applying_deltas();
            }
            let rect = ctx.memory(|m| m.area_rect("quick_tools").unwrap());
            assert!(
                outcome == Outcome::Open
                    && rect.contains(pos)
                    && frame.expand(0.5).contains_rect(rect),
                "{scale}x {pos:?}: {rect:?}"
            );
        }
    }
}
