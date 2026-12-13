use crate::shortcuts::{Action, Keymap};
use crate::workspace::BRUSHES;
use bevy_egui::egui::{self, vec2, Align2, Color32, Pos2, Rect, Stroke};
use editor_model::Tool;

pub const SIZE: egui::Vec2 = vec2(191., 149.);

pub fn show(
    ctx: &egui::Context,
    frame: Rect,
    anchor: Pos2,
    tool: &mut Tool,
    keys: &Keymap,
) -> bool {
    let mut picked = false;
    let area = egui::Area::new("quick_tools".into())
        .order(egui::Order::Foreground)
        .movable(false)
        .default_size(SIZE)
        .fixed_pos(anchor - SIZE * 0.5)
        .constrain_to(frame)
        .show(ctx, |ui| {
            ui.set_min_size(SIZE);
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                let cell = vec2(57., 43.);
                ui.set_width(177.);
                ui.spacing_mut().item_spacing = vec2(3., 3.);
                for row in BRUSHES.chunks(3) {
                    ui.horizontal(|ui| {
                        for &(brush, _, name, _) in row {
                            let response =
                                ui.add_sized(cell, egui::Button::new("").selected(*tool == brush));
                            let center = response.rect.center();
                            let color = ui
                                .style()
                                .interact_selectable(&response, *tool == brush)
                                .text_color();
                            icon(ui.painter(), center - vec2(0., 7.), brush, color);
                            ui.painter().text(
                                center + vec2(0., 11.),
                                Align2::CENTER_CENTER,
                                name,
                                egui::FontId::proportional(12.),
                                color,
                            );
                            if response
                                .on_hover_text(format!(
                                    "{name}  {}",
                                    keys.hint(Action::Brush(brush))
                                ))
                                .clicked()
                            {
                                *tool = brush;
                                picked = true;
                            }
                        }
                    });
                }
            });
        });
    picked
        || ctx.input(|i| {
            i.key_pressed(egui::Key::Escape)
                || (i.pointer.primary_pressed() || i.pointer.any_released())
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !area.response.rect.contains(p))
        })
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
    }
}

#[test]
fn palette_fits_at_each_corner_and_selects_the_same_brush() {
    use egui::{pos2, Event, Modifiers, PointerButton};
    let ctx = egui::Context::default();
    let frame = Rect::from_min_size(pos2(210., 48.), vec2(413., 396.));
    let root = tempfile::tempdir().unwrap();
    let keys = Keymap::from_path(Ok(root.path().join("keys")), std::path::Path::new("."));
    let mut tool = Tool::Floor;
    let mut draw = |anchor, events| {
        let mut closed = false;
        ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| {
                closed = show(ui.ctx(), frame, anchor, &mut tool, &keys);
            },
        )
        .drop_without_applying_deltas();
        closed
    };
    for anchor in [frame.min, frame.right_top(), frame.left_bottom(), frame.max] {
        assert!(!draw(anchor, vec![]));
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
    assert!(!draw(anchor, vec![button(true)]));
    assert!(draw(anchor, vec![button(false)]));
    assert_eq!(tool, Tool::Wall);
}

#[test]
fn first_right_click_stays_open_at_both_ui_scales() {
    use egui::{pos2, Event, Modifiers, PointerButton};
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
            let mut closed = false;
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
                        closed = show(ui.ctx(), frame, pos, &mut Tool::Floor, &keys);
                    }
                })
                .drop_without_applying_deltas();
            }
            let rect = ctx.memory(|m| m.area_rect("quick_tools").unwrap());
            assert!(
                !closed && frame.expand(0.5).contains_rect(rect),
                "{scale}x {pos:?}: {rect:?}"
            );
        }
    }
}
