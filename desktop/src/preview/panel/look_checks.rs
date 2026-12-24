//! Only passive menu UI and synthetic egui Look input. No Editor, Session or movement routing.
use super::look::{offsets, quarters};
use super::{egui, Look, LookMode, LookPreferences, LookSettings, Playback, Return};
use egui::{vec2, Event, Pos2, Rect, Sense, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

fn look_offsets(mode: LookMode, size: Vec2, delta: Vec2) -> (f64, f64) {
    let settings = LookSettings {
        mode,
        ..LookSettings::default()
    };
    offsets(settings, size, &[delta])
}

#[test]
fn default_limited_is_exact_and_full_covers_the_rear_continuously() {
    use std::f64::consts::FRAC_PI_3;
    let near = |actual: f64, expected: f64| assert!((actual - expected).abs() < 1e-9);
    assert_eq!(LookMode::default(), LookMode::Limited);
    for size in [vec2(120., 67.5), vec2(480., 270.)] {
        let short = vec2(size.x * 0.125, -size.y * 0.25);
        let (yaw, pitch) = look_offsets(LookMode::Limited, size, short);
        assert_eq!(yaw, 0.25 * FRAC_PI_3);
        near(pitch.to_degrees(), 32.5);
        for sign in [-1., 1.] {
            let (yaw, _) = look_offsets(LookMode::Limited, size, vec2(sign * size.x, 0.));
            assert_eq!(yaw, f64::from(sign) * FRAC_PI_3);
        }
        for mode in [LookMode::Limited, LookMode::Full] {
            for (sign, pitch) in [(-1., 65.), (1., -45.)] {
                near(
                    look_offsets(mode, size, vec2(0., sign * size.y))
                        .1
                        .to_degrees(),
                    pitch,
                );
            }
        }
        assert_eq!(look_offsets(LookMode::Off, size, short), (0., 0.));
        for (widths, expected) in [
            (0., 0.),
            (0.25, 90.),
            (-0.25, -90.),
            (0.5, -180.),
            (-0.5, -180.),
            (0.75, -90.),
            (1., 0.),
            (-1., 0.),
            (2.25, 90.),
        ] {
            near(
                look_offsets(LookMode::Full, size, vec2(widths * size.x, 0.))
                    .0
                    .to_degrees(),
                expected,
            );
        }
        let before = look_offsets(LookMode::Full, size, vec2(size.x * 0.4999, 0.)).0;
        let after = look_offsets(LookMode::Full, size, vec2(size.x * 0.5001, 0.)).0;
        assert!(before > 0. && after < 0.);
        let (a, b) = (before.sin_cos(), after.sin_cos());
        assert!((a.0 - b.0).abs() < 0.002 && (a.1 - b.1).abs() < 0.002);
        assert_eq!(
            look_offsets(LookMode::Full, size, vec2(f32::NAN, 3.)),
            (0., 0.)
        );
    }
    assert_eq!(
        look_offsets(LookMode::Full, Vec2::ZERO, vec2(1., 1.)),
        (0., 0.)
    );
}

#[test]
fn isolated_look_releases_outside_and_motion_needs_a_fresh_press_after_mode_change() {
    fn primary(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        }
    }

    struct Image {
        look: Look,
        mode: LookMode,
        rect: Rect,
        offsets: (f64, f64),
    }
    let image = Image {
        look: Look::default(),
        mode: LookMode::Full,
        rect: Rect::NOTHING,
        offsets: (0., 0.),
    };
    let mut h = Harness::builder()
        .with_size(vec2(350., 240.))
        .build_ui_state(
            |ui, image| {
                let (rect, _) = ui.allocate_exact_size(vec2(200., 112.5), Sense::hover());
                image.rect = rect;
                let settings = LookSettings {
                    mode: image.mode,
                    ..LookSettings::default()
                };
                let looking = image.mode != LookMode::Off;
                image.look.update(ui, settings, looking);
                image.offsets = image.look.angles(settings);
                if looking {
                    let keys = crate::shortcuts::Keymap::for_capture();
                    image.look.show(ui, rect, settings, &keys);
                }
            },
            image,
        );
    h.run();
    let start = h.state().rect.center();
    let rear = start + vec2(100., 0.);
    let outside = rear + vec2(10., 0.);
    assert!(!h.state().rect.contains(outside));
    h.input_mut()
        .events
        .extend([Event::PointerMoved(start), primary(start, true)]);
    h.run();
    h.event(Event::PointerMoved(rear));
    h.run();
    assert_eq!(h.state().offsets, (-std::f64::consts::PI, 0.));
    h.state_mut().mode = LookMode::Limited;
    h.event(Event::PointerMoved(outside));
    h.run();
    assert_eq!(h.state().offsets, (0., 0.));
    h.event(Event::PointerMoved(rear));
    h.run();
    assert_eq!(h.state().offsets, (0., 0.));
    h.event(primary(outside, false));
    h.run();

    h.input_mut()
        .events
        .extend([Event::PointerMoved(start), primary(start, true)]);
    h.run();
    h.event(Event::PointerMoved(outside));
    h.run();
    assert_eq!(h.state().offsets, (std::f64::consts::FRAC_PI_3, 0.));
    h.event(primary(outside, false));
    h.run();
    assert_eq!(h.state().offsets, (0., 0.));

    h.input_mut()
        .events
        .extend([Event::PointerMoved(start), primary(start, true)]);
    h.run();
    h.event(Event::PointerMoved(rear));
    h.run();
    assert_ne!(h.state().offsets, (0., 0.));
    h.event(Event::PointerGone);
    h.run();
    assert_eq!(h.state().offsets, (0., 0.));
    h.event(Event::PointerMoved(rear));
    h.run();
    assert_eq!(h.state().offsets, (0., 0.));
    h.event(primary(rear, false));
    h.run();
    h.state_mut().mode = LookMode::Off;
    h.input_mut().events.extend([
        Event::PointerMoved(start),
        primary(start, true),
        Event::PointerMoved(rear),
    ]);
    h.run();
    assert_eq!(h.state().offsets, (0., 0.));
    // No press on the picture counts while looking is off.
    h.state_mut().mode = LookMode::Full;
    h.run();
    h.event(Event::PointerMoved(outside));
    h.run();
    assert_eq!(h.state().offsets, (0., 0.));
}

#[test]
fn each_limit_bounds_its_own_direction_and_drags_add_up_to_it() {
    let size = vec2(480., 270.);
    let half = vec2(0., size.y / 2.);
    for mode in [LookMode::Limited, LookMode::Full] {
        for (up, down) in [(20, 80), (90, 0), (0, 90), (0, 0)] {
            let settings = LookSettings {
                mode,
                up,
                down,
                returns: Return::Key,
            };
            let pitch = |drags: &[Vec2]| offsets(settings, size, drags).1.to_degrees();
            let near = |a: f64, b: u8, sign: f64| assert!((a - sign * f64::from(b)).abs() < 1e-9);
            near(pitch(&[-half]), up, 1.);
            near(pitch(&[half]), down, -1.);
            near(pitch(&[-half * 3.]), up, 1.);
            // The second drag starts where the first stopped, at the limit and not past it.
            // A direction without room keeps nothing to undo.
            let back = if up == 0 { down } else { 0 };
            near(pitch(&[-half * 3., half]), back, -1.);
            near(pitch(&[-half * 3., half * 2.]), down, -1.);
            near(pitch(&[-half * 0.5, -half * 0.5]), up, 1.);
        }
    }
    let settings = LookSettings {
        returns: Return::Key,
        ..LookSettings::default()
    };
    let yaw = |mode, drags: &[Vec2]| {
        offsets(LookSettings { mode, ..settings }, size, drags)
            .0
            .to_degrees()
            .round()
    };
    let quarter = vec2(size.x / 4., 0.);
    assert_eq!(yaw(LookMode::Limited, &[quarter, quarter, quarter]), 60.);
    assert_eq!(yaw(LookMode::Full, &[quarter, quarter, quarter]), -90.);
    assert_eq!(yaw(LookMode::Full, &[quarter; 5]), 90.);
}

#[test]
fn the_nearest_side_changes_halfway_between_two() {
    for (degrees, expected) in [
        (0., 0),
        (44.9, 0),
        (-44.9, 0),
        (45.1, 1),
        (-60., -1),
        (134.9, 1),
        (135.1, 2),
        (-179., -2),
        (-180., -2),
    ] {
        assert_eq!(quarters(f64::to_radians(degrees)), expected, "{degrees}");
    }
}

#[test]
fn isolated_free_look_menu_selects_one_mode_and_reset_keeps_the_preference() {
    use egui::accesskit::{Role, Toggled};
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("project");
    std::fs::create_dir(&project).unwrap();
    let config = root.path().join("config/bdrpg/preview-look.conf");
    let mut playback = Playback {
        look_preferences: LookPreferences::from_path(config.clone(), &project).unwrap(),
        speed: 0.5,
        ..Playback::default()
    };
    playback.reset_for_project();
    assert_eq!(playback.speed, 1.);
    let current_project = project.clone();
    let mut h = Harness::builder().build_ui_state(
        move |ui, p: &mut Playback| {
            let keys = crate::shortcuts::Keymap::for_capture();
            ui.menu_button("View", |ui| p.look_menu(ui, &keys, &mut Vec::new()));
            assert!(p.save_look(&current_project).is_none());
        },
        playback,
    );
    h.run();
    for (current, next) in [
        (LookMode::Limited, LookMode::Full),
        (LookMode::Full, LookMode::Off),
        (LookMode::Off, LookMode::Limited),
    ] {
        h.get_by_label("View").click();
        h.run();
        h.get_by_label_contains(&format!("Preview free-look · {}", current.label()))
            .hover();
        h.run();
        for mode in LookMode::ALL {
            let choice = h.get_by_role_and_label(Role::RadioButton, mode.label());
            assert_eq!(
                choice.accesskit_node().toggled(),
                Some(Toggled::from(mode == current))
            );
        }
        h.get_by_label(next.label()).click();
        h.run();
        assert_eq!(h.state().look_preferences.settings.mode, next);
        assert_eq!(h.state().speed, 1.);
        h.state_mut().reset_for_project();
        assert_eq!(h.state().look_preferences.settings.mode, next);
        assert_eq!(
            LookPreferences::from_path(config.clone(), &project)
                .unwrap()
                .settings
                .mode,
            next
        );
    }
    assert_eq!(std::fs::read_dir(project).unwrap().count(), 0);
}
