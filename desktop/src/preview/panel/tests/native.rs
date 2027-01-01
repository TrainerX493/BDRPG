use super::super::CameraHeight;
use super::{playing, run_hall, Control, Editor, Player, Walk};
use bevy::input::{
    keyboard::{Key, KeyCode, KeyboardFocusLost, KeyboardInput, NativeKey},
    mouse::{mouse_button_input_system, MouseButton, MouseButtonInput},
    touch::{TouchInput, TouchPhase},
    ButtonInput,
    ButtonState::{self, Pressed, Released},
};
use bevy::prelude::{
    App, Camera, Entity, IntoScheduleConfigs, PreUpdate, Real, Time, Vec2, Window,
};
use bevy::window::{PrimaryWindow, WindowEvent, WindowFocused};
use bevy_egui::egui;
use bevy_egui::input::{
    write_egui_input_system, write_modifiers_keys_state_system, EguiFileDragAndDropMessage,
    EguiInputEvent, ModifierKeysState, WindowToEguiContextMap,
};
use bevy_egui::{
    run_egui_context_pass_loop_system, EguiFullOutput, EguiGlobalSettings, EguiInput, EguiInputSet,
    EguiPrimaryContextPass, EguiUserTextures, PrimaryEguiContext,
};

mod looking;

struct Preview {
    app: App,
    window: Entity,
    camera: Entity,
    time: f64,
    // Seconds between updates.
    tick: f64,
    shapes: Vec<egui::epaint::ClippedShape>,
}

impl Preview {
    fn new(editor: Editor) -> Self {
        let mut app = App::new();
        app.add_message::<KeyboardInput>()
            .add_message::<KeyboardFocusLost>()
            .add_message::<WindowEvent>()
            .add_message::<MouseButtonInput>()
            .add_message::<EguiInputEvent>()
            .add_message::<EguiFileDragAndDropMessage>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<EguiGlobalSettings>()
            .init_resource::<EguiUserTextures>()
            .init_resource::<ModifierKeysState>()
            .init_resource::<WindowToEguiContextMap>()
            .init_resource::<Time<Real>>()
            .insert_resource(editor)
            .add_plugins(crate::input::plugin)
            .configure_sets(
                PreUpdate,
                (
                    EguiInputSet::InitReading,
                    EguiInputSet::FocusContext,
                    EguiInputSet::WriteEguiEvents,
                )
                    .chain(),
            )
            .add_systems(
                PreUpdate,
                (
                    mouse_button_input_system.before(EguiInputSet::InitReading),
                    write_modifiers_keys_state_system.in_set(EguiInputSet::InitReading),
                    write_egui_input_system.in_set(EguiInputSet::WriteEguiEvents),
                ),
            )
            .add_systems(EguiPrimaryContextPass, crate::ui);
        let world = app.world_mut();
        let window = world.spawn((PrimaryWindow, Window::default())).id();
        let camera = world.spawn((PrimaryEguiContext, Camera::default())).id();
        world
            .resource_mut::<WindowToEguiContextMap>()
            .context_to_window
            .insert(camera, window);

        let mut preview = Self {
            app,
            window,
            camera,
            time: 0.,
            tick: 0.2,
            shapes: vec![],
        };
        preview.step([]);
        preview
    }

    fn key(&self, key_code: KeyCode, logical_key: Key, state: ButtonState) -> WindowEvent {
        WindowEvent::KeyboardInput(KeyboardInput {
            key_code,
            logical_key,
            state,
            window: self.window,
            repeat: false,
            text: None,
        })
    }

    fn repeat(&self, key_code: KeyCode, logical_key: Key) -> WindowEvent {
        let WindowEvent::KeyboardInput(mut key) = self.key(key_code, logical_key, Pressed) else {
            unreachable!()
        };
        key.repeat = true;
        WindowEvent::KeyboardInput(key)
    }

    fn focus(&self, focused: bool) -> WindowEvent {
        WindowEvent::WindowFocused(WindowFocused {
            window: self.window,
            focused,
        })
    }

    fn up(&self, state: ButtonState) -> WindowEvent {
        self.key(KeyCode::ArrowUp, Key::ArrowUp, state)
    }

    fn shift(&self, state: ButtonState) -> WindowEvent {
        self.key(KeyCode::ShiftLeft, Key::Shift, state)
    }

    fn step(&mut self, events: impl IntoIterator<Item = WindowEvent>) {
        let world = self.app.world_mut();
        for event in events {
            match &event {
                WindowEvent::KeyboardInput(key) => {
                    world.write_message(key.clone());
                }
                WindowEvent::TouchInput(touch) => {
                    world.write_message(*touch);
                }
                WindowEvent::MouseButtonInput(mouse) => {
                    world.write_message(*mouse);
                }
                WindowEvent::WindowFocused(focus) => {
                    world.get_mut::<Window>(self.window).unwrap().focused = focus.focused;
                }
                _ => {}
            }
            world.write_message(event);
        }
        self.app.update();
        let world = self.app.world_mut();
        let mut raw = world.get_mut::<EguiInput>(self.camera).unwrap();
        raw.time = Some(self.time);
        self.time += self.tick;
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280., 720.),
        ));
        run_egui_context_pass_loop_system(world).unwrap();
        let mut output = world
            .get_mut::<EguiFullOutput>(self.camera)
            .unwrap()
            .0
            .take()
            .unwrap();
        self.shapes = std::mem::take(&mut output.shapes);
        output.drop_without_applying_deltas();
    }

    fn position(&self, label: &str) -> egui::Pos2 {
        self.shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(text) if text.galley.text() == label => {
                    Some(text.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing {label}"))
    }

    fn click(&mut self, label: &str) {
        let pos = self.position(label);
        self.pointer([
            egui::Event::PointerMoved(pos),
            primary(pos, true),
            primary(pos, false),
        ]);
        self.step([]);
    }

    fn pointer(&mut self, events: impl IntoIterator<Item = egui::Event>) {
        self.app
            .world_mut()
            .get_mut::<EguiInput>(self.camera)
            .unwrap()
            .events
            .extend(events);
        self.step([]);
    }

    fn rendered(&self) -> crate::preview::Pose {
        self.walk().view.image.as_ref().unwrap().0
    }

    /// The picture without free-look: the walk's own pose, seen from the default High camera.
    fn unturned(&self) -> crate::preview::Pose {
        let walk = self.walk();
        let height = self.editor().play.camera_height;
        assert_eq!(height, CameraHeight::High);
        let shown = height.view(walk.pose, walk.compiled.dimensions());
        assert!(shown.eye[1] < walk.pose.eye[1]);
        shown
    }

    fn pitch(&self) -> f64 {
        self.walk().view.pitch.to_degrees()
    }

    fn image(&self) -> egui::Rect {
        let texture = self.walk().view.image.as_ref().unwrap().1.id();
        self.shapes
            .iter()
            .find(|s| s.shape.texture_id() == texture)
            .unwrap()
            .shape
            .visual_bounding_rect()
    }

    fn editor(&self) -> &Editor {
        self.app.world().resource()
    }

    fn walk(&self) -> &Walk {
        self.editor().play.walk.as_ref().unwrap()
    }

    fn node(&self) -> u64 {
        self.walk().player.node.0
    }
}

pub(super) fn primary(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn launched() -> (tempfile::TempDir, Preview) {
    let root = tempfile::tempdir().unwrap();
    let mut e = run_hall(root.path());
    e.play = playing(
        &e.session,
        Player::launch(e.session.compiled(), None).unwrap(),
    );
    (root, Preview::new(e))
}

fn edit_start(p: &mut Preview, id: u64) {
    let mut e = p.app.world_mut().resource_mut::<Editor>();
    assert!(e.session.set_start(super::NodeId(id)).unwrap());
}

fn touch_preview(root: &std::path::Path, paused: bool) -> Preview {
    let mut e = run_hall(root);
    e.inventory = Some(Default::default());
    e.canvas
        .inspection
        .select(e.session.map_id(), super::Target::Tile(super::NodeId(3)));
    if paused {
        e.play = playing(
            &e.session,
            Player::launch(e.session.compiled(), None).unwrap(),
        );
        e.play.pause();
    }
    Preview::new(e).with_touch()
}

impl Preview {
    fn with_touch(mut self) -> Self {
        self.app.add_message::<TouchInput>().add_systems(
            PreUpdate,
            bevy_egui::input::write_window_touch_messages_system.in_set(EguiInputSet::FocusContext),
        );
        self.app
            .world_mut()
            .resource_mut::<WindowToEguiContextMap>()
            .window_to_contexts
            .entry(self.window)
            .or_default()
            .insert(self.camera);
        self.step([]);
        self
    }

    fn touch(&self, id: u64, phase: TouchPhase, pos: egui::Pos2) -> WindowEvent {
        WindowEvent::TouchInput(TouchInput {
            phase,
            position: Vec2::new(pos.x, pos.y),
            window: self.window,
            force: None,
            id,
        })
    }

    fn tap(&mut self, text: &str, split: bool) {
        use TouchPhase::{Ended, Started};
        let at = self.position(text);
        if split {
            self.step([self.touch(7, Started, at)]);
            self.step([self.touch(7, Ended, at)]);
        } else {
            self.step([self.touch(7, Started, at), self.touch(7, Ended, at)]);
        }
    }

    fn playback_state(&self) -> Option<(u64, bool)> {
        self.editor()
            .play
            .walk
            .as_ref()
            .map(|w| (w.player.node.0, w.paused))
    }
}

impl Preview {
    fn with_mouse(mut self) -> Self {
        self.app.add_systems(
            PreUpdate,
            bevy_egui::input::write_pointer_moved_and_button_messages_system
                .in_set(EguiInputSet::FocusContext),
        );
        self
    }

    fn mouse(&mut self, at: egui::Pos2, state: ButtonState) {
        self.step([
            WindowEvent::CursorMoved(bevy::window::CursorMoved {
                window: self.window,
                position: Vec2::new(at.x, at.y),
                delta: None,
            }),
            WindowEvent::MouseButtonInput(MouseButtonInput {
                window: self.window,
                state,
                button: MouseButton::Left,
            }),
        ]);
    }

    fn mouse_held(&self) -> bool {
        self.app
            .world()
            .resource::<ButtonInput<MouseButton>>()
            .pressed(MouseButton::Left)
    }
}

#[test]
fn native_touch_can_use_the_preview_controls() {
    for split in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let mut p = touch_preview(root.path(), false);
        for (button, expected) in [
            ("Play", Some((1, false))),
            ("Pause", Some((1, true))),
            ("Resume", Some((1, false))),
            ("Stop", None),
            ("Play here", Some((3, false))),
            ("Stop", None),
            ("Play", Some((1, false))),
            ("Pause", Some((1, true))),
            ("Teleport", Some((3, true))),
            ("Stop", None),
        ] {
            p.tap(button, split);
            assert_eq!(p.playback_state(), expected, "{button}, split={split}");
            if button == "Teleport" {
                // Inspect the release frame, without stepping once more.
                assert_eq!(p.rendered(), p.unturned());
            }
            p.step([]);
            if expected.is_some() {
                assert_eq!(p.rendered(), p.unturned(), "{button}, split={split}");
            }
        }
        assert!(!p.editor().session.unsaved() && !p.editor().session.can_undo());
    }
}

#[test]
fn native_touch_cancels_a_paused_command_instead_of_retargeting() {
    use TouchPhase::{Canceled, Ended, Moved, Started};
    let root = tempfile::tempdir().unwrap();
    for interruption in [
        "cancel",
        "extra finger",
        "wrong finger",
        "other widget",
        "outside",
        "escape",
        "focus",
        "selection",
        "revision",
        "revision again",
    ] {
        let mut p = touch_preview(root.path(), true);
        if interruption == "revision again" {
            // Reload is already offered, so a second edit doesn't move the buttons.
            edit_start(&mut p, 2);
            p.step([]);
        }
        let at = p.position("Teleport");
        let stop = p.position("Stop");
        let start = p.touch(7, Started, at);
        let end = p.touch(7, Ended, at);
        if interruption != "extra finger" {
            p.step([start.clone()]);
            assert_eq!(p.playback_state(), Some((1, true)), "press: {interruption}");
        }
        match interruption {
            "cancel" => {
                p.step([p.touch(7, Canceled, at)]);
                p.step([end]);
            }
            "extra finger" => p.step([
                start,
                p.touch(8, Started, stop),
                p.touch(8, Ended, stop),
                end,
            ]),
            "wrong finger" => {
                p.step([p.touch(8, Ended, at)]);
                p.step([end]);
            }
            "other widget" => p.step([p.touch(7, Ended, stop)]),
            "outside" => {
                p.step([p.touch(7, Moved, stop), p.touch(7, Moved, at)]);
                p.step([end]);
            }
            "escape" => p.step([p.key(KeyCode::Escape, Key::Escape, Pressed), end]),
            "focus" => p.step([
                WindowEvent::WindowFocused(WindowFocused {
                    window: p.window,
                    focused: false,
                }),
                WindowEvent::WindowFocused(WindowFocused {
                    window: p.window,
                    focused: true,
                }),
                end,
            ]),
            "selection" => {
                let mut e = p.app.world_mut().resource_mut::<Editor>();
                let map = e.session.map_id();
                e.canvas
                    .inspection
                    .select(map, super::Target::Tile(super::NodeId(4)));
                p.step([end]);
            }
            "revision" | "revision again" => {
                edit_start(&mut p, if interruption == "revision" { 2 } else { 4 });
                p.step([end]);
                // The edit keeps the walk on its revision and drops the press it interrupted.
                assert_eq!(p.playback_state(), Some((1, true)), "{interruption}");
                let (walk, open) = {
                    let e = p.editor();
                    (e.play.walk.as_ref().unwrap().revision, e.session.revision())
                };
                assert_ne!(walk, open);
                p.step([]);
                p.tap("Teleport", true);
                assert_eq!(p.playback_state(), Some((3, true)), "teleport after edit");
                let e = p.editor();
                assert_eq!(e.play.walk.as_ref().unwrap().revision, open);
                continue;
            }
            _ => unreachable!(),
        }
        assert_eq!(p.playback_state(), Some((1, true)), "{interruption}");
        if interruption == "cancel" {
            p.step([]);
            p.tap("Teleport", true);
            assert_eq!(
                p.playback_state(),
                Some((3, true)),
                "fresh tap after cancel"
            );
        }
    }
}

#[test]
fn native_touch_does_not_complete_a_mouse_press() {
    let root = tempfile::tempdir().unwrap();
    let mut p = touch_preview(root.path(), true);
    let at = p.position("Teleport");
    p.pointer([egui::Event::PointerMoved(at), primary(at, true)]);
    p.step([p.touch(7, TouchPhase::Ended, at)]);
    assert_eq!(p.playback_state(), Some((1, true)));
    // A cancelled real touch can't click with an unrelated mouse release, either.
    p.step([p.touch(8, TouchPhase::Started, at)]);
    p.pointer([primary(at, false)]);
    assert_eq!(p.playback_state(), Some((1, true)));
    p.step([p.touch(8, TouchPhase::Ended, at)]);
    assert_eq!(p.playback_state(), Some((1, true)));
    p.click("Teleport");
    assert_eq!(p.playback_state(), Some((3, true)));
}

fn preview_context(p: &mut Preview) -> egui::Context {
    p.app
        .world_mut()
        .get_mut::<bevy_egui::EguiContext>(p.camera)
        .unwrap()
        .get_mut()
        .clone()
}

fn access_click(id: egui::Id) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: id.accesskit_id(),
        action: egui::accesskit::Action::Click,
        data: None,
    })
}

fn preview_button_id(p: &mut Preview, label: &str) -> egui::Id {
    let at = p.position(label);
    p.step([p.touch(6, TouchPhase::Started, at)]);
    let id = p.walk().paused_press.unwrap().button;
    p.step([p.touch(6, TouchPhase::Ended, p.image().center())]);
    assert_eq!(p.playback_state(), Some((1, true)));
    id
}

#[test]
fn native_mouse_up_unblocks_preview_after_touch_cancel() {
    use TouchPhase::{Canceled, Ended, Started};
    let root = tempfile::tempdir().unwrap();
    let mut p = touch_preview(root.path(), true).with_mouse();
    let target = preview_button_id(&mut p, "Teleport");
    let image = p.image().center();
    let teleport = p.position("Teleport");
    let ctx = preview_context(&mut p);
    let paused = Some((1, true));

    p.mouse(image, Pressed);
    p.step([p.touch(6, Started, image)]);
    p.step([p.touch(6, Ended, image)]);
    assert!(p.mouse_held());
    assert!(ctx.input(|i| !i.any_touches() && !i.pointer.primary_down()));
    p.pointer([access_click(target)]);
    assert_eq!(
        p.playback_state(),
        paused,
        "touch End did not release the mouse"
    );

    p.step([p.touch(7, Started, teleport)]);
    p.step([p.touch(7, Canceled, teleport)]);
    p.step([]);
    assert!(p.mouse_held());
    assert!(ctx.input(|i| !i.any_touches() && i.pointer.primary_down()));
    p.pointer([access_click(target)]);
    assert_eq!(
        p.playback_state(),
        paused,
        "touch Cancel did not release the mouse"
    );

    p.mouse(image, Released);
    assert!(!p.mouse_held());
    assert_eq!(
        p.playback_state(),
        paused,
        "the real mouse-up is not a command"
    );
    p.pointer([access_click(target)]);
    assert_eq!(p.playback_state(), Some((3, true)));
    assert!(!p.editor().session.unsaved() && !p.editor().session.can_undo());
}

#[test]
fn native_split_mouse_click_still_runs_the_bound_paused_command() {
    for (label, expected) in [
        ("Resume", Some((1, false))),
        ("Stop", None),
        ("Teleport", Some((3, true))),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut p = touch_preview(root.path(), true).with_mouse();
        let at = p.position(label);
        p.mouse(at, Pressed);
        assert!(p.mouse_held());
        assert_eq!(p.playback_state(), Some((1, true)), "{label} on press");
        assert!(p.walk().paused_press.is_some_and(|p| p.touch.is_none()));
        p.mouse(at, Released);
        assert!(!p.mouse_held());
        assert_eq!(p.playback_state(), expected, "{label} on release");
        assert!(!p.editor().session.unsaved());
    }
}

#[test]
fn native_cancelled_touch_allows_only_a_fresh_explicit_preview_click() {
    use TouchPhase::{Canceled, Started};
    for (label, expected) in [
        ("Resume", Some((1, false))),
        ("Stop", None),
        ("Teleport", Some((3, true))),
    ] {
        for key in [
            Some((KeyCode::Enter, Key::Enter)),
            Some((KeyCode::Space, Key::Space)),
            None,
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut p = touch_preview(root.path(), true);
            let resume = (label == "Teleport").then(|| preview_button_id(&mut p, "Resume"));
            let at = p.position(label);
            let ctx = preview_context(&mut p);
            p.step([p.touch(7, Started, at)]);
            let id = p.walk().paused_press.unwrap().button;
            let cancel = p.touch(7, Canceled, at);
            if let Some((code, key)) = key.clone() {
                ctx.memory_mut(|m| m.request_focus(id));
                p.step([p.key(code, key.clone(), Pressed), cancel]);
                assert_eq!(p.playback_state(), Some((1, true)), "{label} on cancel");
                p.step([p.repeat(code, key.clone())]);
                assert_eq!(p.playback_state(), Some((1, true)), "{label} on old key");
                p.step([p.key(code, key, Released)]);
            } else {
                p.app
                    .world_mut()
                    .get_mut::<EguiInput>(p.camera)
                    .unwrap()
                    .events
                    .push(access_click(id));
                p.step([cancel]);
                assert_eq!(p.playback_state(), Some((1, true)), "{label} on cancel");
            }
            p.step([]);
            assert!(ctx.input(|i| !i.any_touches() && i.pointer.primary_down()));
            if let Some((code, key)) = key {
                ctx.memory_mut(|m| m.request_focus(id));
                p.step([p.key(code, key, Pressed)]);
            } else {
                p.pointer([access_click(id)]);
            }
            assert_eq!(p.playback_state(), expected, "{label} after cancel");
            if let Some(resume) = resume {
                p.pointer([access_click(resume)]);
                assert_eq!(
                    p.playback_state(),
                    Some((3, false)),
                    "Resume after Teleport"
                );
            }
            assert!(!p.editor().session.unsaved());
        }
    }
}

#[test]
fn native_pause_blocks_explicit_clicks_during_real_pointer_holds() {
    use bevy::input::mouse::{MouseButton, MouseButtonInput};
    use bevy::window::CursorMoved;
    use TouchPhase::{Canceled, Started};
    for mode in [
        "active touch",
        "active mouse",
        "mouse gone",
        "cancel without touch",
        "mouse before touch",
        "mouse during touch",
        "mouse after cancel",
        "other button after cancel",
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut p = touch_preview(root.path(), true);
        p.app.add_systems(
            PreUpdate,
            bevy_egui::input::write_pointer_moved_and_button_messages_system
                .in_set(EguiInputSet::FocusContext),
        );
        let id = preview_button_id(&mut p, "Teleport");
        let at = p.position("Teleport");
        let window = p.window;
        let mouse = |button| {
            [
                WindowEvent::CursorMoved(CursorMoved {
                    window,
                    position: Vec2::new(at.x, at.y),
                    delta: None,
                }),
                WindowEvent::MouseButtonInput(MouseButtonInput {
                    button,
                    state: Pressed,
                    window,
                }),
            ]
        };
        let start = p.touch(7, Started, at);
        let cancel = p.touch(7, Canceled, at);
        match mode {
            "active touch" => p.step([start]),
            "active mouse" => p.step(mouse(MouseButton::Left)),
            "mouse gone" => {
                p.step(mouse(MouseButton::Left));
                p.pointer([egui::Event::PointerGone]);
            }
            "cancel without touch" | "mouse before touch" => {
                p.step(mouse(MouseButton::Left));
                if mode == "mouse before touch" {
                    p.step([start]);
                }
                p.step([cancel]);
            }
            "mouse during touch" => {
                p.step([start]);
                p.step(mouse(MouseButton::Left));
                p.step([cancel]);
            }
            _ => {
                p.step([start, cancel]);
                p.step(mouse(if mode == "mouse after cancel" {
                    MouseButton::Left
                } else {
                    MouseButton::Right
                }));
            }
        }
        p.step([]);
        p.pointer([access_click(id)]);
        assert_eq!(p.playback_state(), Some((1, true)), "{mode}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn teleport_checks_graded_headroom_and_draws_the_standing_pose_on_release() {
    use super::{Cell, Dungeon, Edit, NodeId, Project, Session};
    use bdrpg::{
        dungeon::{Boundary, BoundaryId, BoundaryKind},
        metrics::Dimensions,
        spatial::{Elevation, Side},
    };

    // The ceiling is at 1968 mm. The middle of the slope supports the feet
    // at 162 mm, not the 144 mm of the flat tread.
    for (smooth, body_height_mm, eye) in [
        (true, 1806, Some(1.812)),
        (true, 1807, None),
        (false, 1807, Some(1.794)),
    ] {
        let root = tempfile::tempdir().unwrap();
        let copy = root.path().join("grade");
        let cell = |z, ticks| Cell {
            x: 0,
            z,
            level: Elevation::from_tenths(ticks).unwrap(),
        };
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    elevation_mm: 240,
                    body_height_mm,
                    ..Default::default()
                }),
                Edit::Paint(NodeId(1), cell(0, 0)),
                Edit::Paint(NodeId(2), cell(-1, 6)),
                Edit::Paint(NodeId(3), cell(-2, 12)),
                Edit::Paint(NodeId(4), cell(-1, 82)),
                // Keep the ceiling at 1968 mm without offering it as a
                // second rise from the next tile at the current default.
                Edit::SetBoundary(
                    NodeId(4),
                    Side::North,
                    Boundary {
                        id: BoundaryId(1),
                        kind: BoundaryKind::Wall,
                    },
                ),
                Edit::SetSmoothUphill(NodeId(1), smooth),
                Edit::SetSmoothUphill(NodeId(2), smooth),
                Edit::SetStart(Some(NodeId(1))),
            ])
            .unwrap();
        let dungeon = crate::preview::scene::enclosed_fixture(dungeon);
        let mut project = Project::default();
        project.add_map("Grade".into(), dungeon.clone()).unwrap();
        project.create_new(&copy).unwrap();
        let path = copy.join("project.json");
        let before = std::fs::read(&path).unwrap();
        let session = Session::open(&copy, None).unwrap();
        let keys = crate::shortcuts::Keymap::for_capture();
        let mut p = Preview::new(Editor::new(session, keys, None, None));
        p.click("Play");
        for _ in 0..2 {
            p.step([Pressed, Released].map(|s| p.key(KeyCode::ArrowRight, Key::ArrowRight, s)));
        }
        p.click("Pause");
        p.click("Outliner");
        p.click("Tile Space #2   (0, -1)");
        let old = p.rendered();
        let texture = p.walk().view.image.as_ref().unwrap().1.id();
        let at = p.position("Teleport");
        p.pointer([egui::Event::PointerMoved(at), primary(at, true)]);
        assert_eq!(p.rendered(), old);
        p.pointer([primary(at, false)]);
        let pose = p.rendered();
        assert_eq!(pose, p.unturned());
        assert_eq!(p.walk().view.image.as_ref().unwrap().1.id(), texture);
        assert!(p.walk().paused);
        if let Some(y) = eye {
            assert_eq!(p.node(), 2);
            assert_eq!((pose.eye[0], pose.eye[2]), (1., -1.));
            let stood = p.walk().pose;
            assert!((stood.eye[1] - y).abs() < 1e-12, "{stood:?}");
            assert_eq!(pose.yaw, std::f64::consts::PI);
            p.position("Tile Space #2 · South · r0");
        } else {
            assert_eq!(p.node(), 1);
            assert_eq!(pose, old);
            p.position("#2: No room to stand");
        }
        let s = &p.editor().session;
        assert_eq!(s.map().dungeon(), &dungeon);
        assert!(!s.unsaved() && !s.can_undo() && !s.can_redo());
        assert_eq!(std::fs::read(path).unwrap(), before);
    }
}

#[test]
fn native_run_continues_through_shift_changes_but_not_another_modifier() {
    for case in [
        "same frame",
        "two frames",
        "unidentified",
        "real gap",
        "extra modifier",
    ] {
        let (_root, mut p) = launched();
        let shift_right = p.key(KeyCode::ShiftRight, Key::Shift, Pressed);
        let shift_left = if case == "unidentified" {
            p.key(
                KeyCode::ShiftLeft,
                Key::Unidentified(NativeKey::Unidentified),
                Pressed,
            )
        } else {
            p.shift(Pressed)
        };
        p.step([shift_left, p.up(Pressed)]);
        assert_eq!(p.node(), 2, "{case}");
        match case {
            "same frame" => p.step([shift_right, p.shift(Released)]),
            "two frames" => {
                p.step([shift_right]);
                p.step([p.shift(Released)]);
            }
            "unidentified" => p.step([]),
            "real gap" => p.step([p.shift(Released), shift_right]),
            _ => p.step([
                p.key(KeyCode::AltLeft, Key::Alt, Pressed),
                p.key(KeyCode::AltLeft, Key::Alt, Released),
            ]),
        }
        p.step([]);
        // Letting go of Shift for a moment walks for that moment. Alt ends the hold.
        let expected = if case == "extra modifier" { 2 } else { 3 };
        assert_eq!(p.node(), expected, "{case}");
    }
}

#[cfg(not(target_os = "macos"))]
#[test]
fn native_super_interrupts_run_without_a_focus_change() {
    for release_in_same_frame in [false, true] {
        let (_root, mut p) = launched();
        p.step([p.shift(Pressed), p.up(Pressed)]);
        p.step([]);
        assert_eq!(p.node(), 2);
        assert!(p.walk().motion.is_none());
        let down = p.key(KeyCode::SuperLeft, Key::Super, Pressed);
        let up = p.key(KeyCode::SuperLeft, Key::Super, Released);
        if release_in_same_frame {
            p.step([down, up]);
        } else {
            p.step([down]);
            p.step([up]);
        }
        p.step([p.repeat(KeyCode::ArrowUp, Key::ArrowUp)]);
        assert!(!p.walk().paused && p.walk().held.is_none());
        assert_eq!(p.node(), 2, "same frame release: {release_in_same_frame}");
        p.step([p.up(Released), p.up(Pressed)]);
        assert_eq!(p.node(), 3);
    }
}

#[test]
fn native_tap_and_alias_release_take_only_one_step() {
    let (_root, mut p) = launched();
    p.step([
        p.shift(Pressed),
        p.up(Pressed),
        p.up(Released),
        p.shift(Released),
    ]);
    p.step([]);
    p.step([]);
    assert_eq!(p.node(), 2);

    p.step([p.shift(Pressed), p.up(Pressed)]);
    assert_eq!(p.node(), 3);
    p.step([p.key(KeyCode::Numpad8, Key::ArrowUp, Pressed)]);
    p.step([p.key(KeyCode::Numpad8, Key::ArrowUp, Released)]);
    p.step([p.repeat(KeyCode::ArrowUp, Key::ArrowUp)]);
    assert_eq!(p.node(), 3);
    assert!(p.walk().held.is_none());
}

// Hold a key for some 60 Hz updates. Returns each new step (true) or nudge (false) and
// the update it began on.
fn paces(p: &mut Preview, code: KeyCode, key: &Key, updates: usize) -> Vec<(usize, bool)> {
    p.tick = 1. / 60.;
    let mut begun = Vec::new();
    for at in 0..updates {
        let (node, nudging) = (p.node(), p.walk().bump.is_some());
        p.step([p.repeat(code, key.clone())]);
        if p.node() != node {
            begun.push((at, true));
        } else if !nudging && p.walk().bump.is_some() {
            begun.push((at, false));
        }
    }
    begun
}

#[test]
fn a_native_hold_steps_to_the_wall_then_nudges_at_the_same_pace() {
    for (control, pace) in [(Control::Forward, 0.24), (Control::Run, 0.12)] {
        let (_root, mut p) = launched();
        if control == Control::Run {
            p.step([p.shift(Pressed)]);
        }
        p.step([p.up(Pressed)]);
        assert_eq!(p.node(), 2, "the press takes one step at once");
        let begun = paces(&mut p, KeyCode::ArrowUp, &Key::ArrowUp, 120);
        assert_eq!(p.node(), 4);
        let kinds: Vec<_> = begun.iter().map(|&(_, step)| step).collect();
        assert!(kinds.starts_with(&[true, true, false, false, false]));
        assert!(!kinds[2..].contains(&true));
        // One step, plus the update that draws the arrival and the one that starts the next.
        let updates = (pace * 60_f64).ceil() as usize + 1;
        for pair in begun.windows(2) {
            let gap = pair[1].0 - pair[0].0;
            assert!(
                gap.abs_diff(updates) <= 1,
                "{control:?}: {gap} of {updates}"
            );
        }
        assert_eq!(p.walk().held, Some(control));
        let reason = super::wall_reason(&p.editor().session, super::NodeId(4), super::Side::North);
        assert_eq!(p.walk().blocked_reason(), Some(reason.as_str()));

        p.step([p.up(Released)]);
        assert!(paces(&mut p, KeyCode::ArrowUp, &Key::ArrowUp, 60).is_empty());
        assert!(p.walk().bump.is_none() && p.walk().held.is_none());
        let s = &p.editor().session;
        assert!(!s.unsaved() && !s.can_undo() && !s.can_redo());
    }
}

#[test]
fn a_native_back_hold_changes_nudge_pace_with_shift() {
    for end in ["release", "shift"] {
        let (_root, mut p) = launched();
        let down = |p: &Preview, state| p.key(KeyCode::ArrowDown, Key::ArrowDown, state);
        let still = p.walk().player;
        p.step([down(&p, Pressed)]);
        assert!(p.walk().bump.is_some(), "the press nudges at once");
        let begun = paces(&mut p, KeyCode::ArrowDown, &Key::ArrowDown, 90);
        assert!(begun.len() >= 4 && begun.iter().all(|&(_, step)| !step));
        // One step's time, plus the update that ends it and the one that starts the next.
        for pair in begun.windows(2) {
            assert!((pair[1].0 - pair[0].0).abs_diff(16) <= 1, "{begun:?}");
        }
        assert_eq!(p.walk().held, Some(Control::Back));
        let reason = super::wall_reason(&p.editor().session, super::NodeId(1), super::Side::South);
        assert_eq!(p.walk().blocked_reason(), Some(reason.as_str()));

        p.step([if end == "release" {
            down(&p, Released)
        } else {
            p.shift(Pressed)
        }]);
        if end == "shift" {
            assert_eq!(p.walk().held, Some(Control::RunBack));
            let fast = paces(&mut p, KeyCode::ArrowDown, &Key::ArrowDown, 60);
            assert!(fast.len() >= 5 && fast.iter().all(|&(_, step)| !step));
            p.step([down(&p, Released)]);
        }
        assert!(p.walk().held.is_none(), "{end}");
        assert!(paces(&mut p, KeyCode::ArrowDown, &Key::ArrowDown, 60).is_empty());
        assert!(p.walk().bump.is_none(), "{end}");
        assert_eq!(p.walk().player, still);
        let s = &p.editor().session;
        assert!(!s.unsaved() && !s.can_undo() && !s.can_redo());
    }
}

#[test]
fn space_pauses_a_repeating_nudge_while_up_stays_down() {
    for run in [false, true] {
        let (_root, mut p) = launched();
        if run {
            p.step([p.shift(Pressed)]);
        }
        p.step([p.up(Pressed)]);
        let begun = paces(&mut p, KeyCode::ArrowUp, &Key::ArrowUp, 120);
        assert!(begun.iter().filter(|&&(_, step)| !step).count() > 1);

        p.step([p.key(KeyCode::Space, Key::Space, Pressed)]);
        assert!(p.walk().paused && p.walk().held.is_none(), "run: {run}");
        p.step([p.key(KeyCode::Space, Key::Space, Released)]);
        assert!(paces(&mut p, KeyCode::ArrowUp, &Key::ArrowUp, 60).is_empty());
    }
}

// Keep Up down until the test sees what it waits for.
fn hold_until(p: &mut Preview, mut seen: impl FnMut(&Preview) -> bool) {
    for _ in 0..40 {
        if seen(p) {
            return;
        }
        p.step([p.repeat(KeyCode::ArrowUp, Key::ArrowUp)]);
    }
    panic!("nothing more happened while Up stayed down");
}

#[test]
fn shift_changes_pace_only_after_the_step_or_nudge_finishes() {
    let (_root, mut p) = launched();
    p.tick = 0.05;
    let pace = |p: &Preview| p.walk().motion.as_ref().map(|m| m.duration);
    p.step([p.up(Pressed)]);
    for (shift, during, after) in [(Pressed, 0.24, 0.12), (Released, 0.12, 0.24)] {
        let node = p.node();
        assert_eq!(pace(&p), Some(during));
        p.step([p.shift(shift)]);
        assert_eq!((p.node(), pace(&p)), (node, Some(during)));
        hold_until(&mut p, |p| {
            let next = p.node() != node;
            assert!(next || pace(p).is_none_or(|at| at == during));
            next
        });
        assert_eq!((p.node(), pace(&p)), (node + 1, Some(after)));
    }
    assert_eq!(p.node(), 4);
    let interval = |p: &Preview| p.walk().bump.as_ref().map(|b| b.interval);
    hold_until(&mut p, |p| interval(p).is_some());
    assert_eq!(interval(&p), Some(0.24));
    p.step([p.shift(Pressed)]);
    assert_eq!(interval(&p), Some(0.24));
    hold_until(&mut p, |p| {
        let next = interval(p) == Some(0.12);
        assert!(next || interval(p).is_none_or(|at| at == 0.24));
        next
    });
    assert_eq!(p.node(), 4);
}

#[test]
fn shift_ends_a_hold_unless_it_leads_straight_to_forward_or_run() {
    // Each case starts on one binding and lets Shift take the chord off it.
    for (binding, starts_shifted) in [
        ("Preview forward=K\n", true),
        ("Preview run=K\n", false),
        // Shift+Up is neither control on the way to Run.
        ("Preview run=Alt+Shift+Up\n", false),
    ] {
        let root = tempfile::tempdir().unwrap();
        let config = tempfile::tempdir().unwrap();
        let mut e = run_hall(root.path());
        let path = config.path().join("shortcuts.conf");
        std::fs::write(&path, binding).unwrap();
        e.keymap = crate::shortcuts::Keymap::from_path(Ok(path), e.session.directory());
        let mut p = Preview::new(e);
        p.click("Play");
        if starts_shifted {
            p.step([p.shift(Pressed)]);
        }
        p.step([p.up(Pressed)]);
        assert_eq!(p.node(), 2, "{binding}");
        let (first, back) = if starts_shifted {
            (Released, Pressed)
        } else {
            (Pressed, Released)
        };
        p.step([p.shift(first)]);
        // Going back to the original chord doesn't pick the hold up again.
        p.step([p.shift(back)]);
        for _ in 0..6 {
            p.step([p.repeat(KeyCode::ArrowUp, Key::ArrowUp)]);
        }
        assert_eq!(p.node(), 2, "{binding}");
        assert!(p.walk().held.is_none(), "{binding}");
    }
}

#[test]
fn passing_through_back_on_a_shared_key_ends_a_hold() {
    for control in ["forward", "run"] {
        for shifted in [false, true] {
            let (own, back) = if shifted {
                ("Shift+J", "J")
            } else {
                ("J", "Shift+J")
            };
            let bindings = format!("Preview {control}={own}\nPreview back={back}\n");
            let root = tempfile::tempdir().unwrap();
            let config = tempfile::tempdir().unwrap();
            let mut e = run_hall(root.path());
            let path = config.path().join("shortcuts.conf");
            std::fs::write(&path, &bindings).unwrap();
            e.keymap = crate::shortcuts::Keymap::from_path(Ok(path), e.session.directory());
            let mut p = Preview::new(e);
            p.click("Play");
            let j = || Key::Character("j".into());
            let (away, home) = if shifted {
                p.step([p.shift(Pressed)]);
                (Released, Pressed)
            } else {
                (Pressed, Released)
            };
            p.step([p.key(KeyCode::KeyJ, j(), Pressed)]);
            assert_eq!(p.node(), 2, "{bindings}");
            assert!(p.walk().held.is_some(), "{bindings}");
            // Both changes land in one update, so only the history shows Back's chord.
            p.step([p.shift(away), p.shift(home)]);
            for _ in 0..6 {
                p.step([p.repeat(KeyCode::KeyJ, j())]);
            }
            assert!(p.walk().held.is_none(), "{bindings}");
            assert_eq!(p.node(), 2, "{bindings}");
            p.step([
                p.key(KeyCode::KeyJ, j(), Released),
                p.key(KeyCode::KeyJ, j(), Pressed),
            ]);
            assert_eq!(p.node(), 3, "{bindings}");
        }
    }
}

#[test]
fn releasing_forward_finishes_the_step_without_queueing_another() {
    let (_root, mut p) = launched();
    // A tap that ends before the next update, then one released mid-step.
    p.step([p.up(Pressed), p.up(Released)]);
    assert!(p.walk().held.is_none());
    for _ in 0..4 {
        p.step([]);
    }
    assert_eq!(p.node(), 2);

    p.step([p.up(Pressed)]);
    assert!(p.walk().motion.is_some());
    p.step([p.up(Released)]);
    for _ in 0..4 {
        p.step([]);
    }
    assert_eq!(p.node(), 3);
    assert!(p.walk().motion.is_none() && p.walk().bump.is_none());
}

#[test]
fn holding_back_retraces_each_step_but_holding_a_turn_acts_once() {
    let (_root, mut p) = launched();
    p.step([p.up(Pressed)]);
    hold_until(&mut p, |p| p.node() == 4);
    p.step([p.up(Released)]);
    p.step([]);
    assert!(p.walk().motion.is_none());
    let down = |p: &Preview, s| p.key(KeyCode::ArrowDown, Key::ArrowDown, s);
    p.step([down(&p, Pressed)]);
    let mut visited = vec![p.node()];
    for _ in 0..10 {
        p.step([p.repeat(KeyCode::ArrowDown, Key::ArrowDown)]);
        visited.push(p.node());
    }
    visited.dedup();
    assert_eq!(visited, [3, 2, 1]);
    p.step([down(&p, Released)]);
    p.step([p.key(KeyCode::ArrowRight, Key::ArrowRight, Pressed)]);
    for _ in 0..6 {
        p.step([p.repeat(KeyCode::ArrowRight, Key::ArrowRight)]);
    }
    assert_eq!(p.walk().player.facing, bdrpg::spatial::Side::East);
    assert_eq!(p.node(), 1);
}

#[test]
fn a_remapped_hold_needs_a_fresh_press_after_an_interruption() {
    // Only forward steps enter the hall. Other directions nudge a wall.
    for (control, name, steps) in [
        (Control::Forward, "Preview forward", 1),
        (Control::Run, "Preview run", 1),
        (Control::Back, "Preview back", 0),
        (Control::RunLeft, "Preview run left", 0),
    ] {
        for interruption in [
            "release", "pause", "stop", "menu", "dialog", "turn", "focus", "dock",
        ] {
            let root = tempfile::tempdir().unwrap();
            let config = tempfile::tempdir().unwrap();
            let mut e = run_hall(root.path());
            let path = config.path().join("shortcuts.conf");
            std::fs::write(&path, format!("{name}=J\n")).unwrap();
            e.keymap = crate::shortcuts::Keymap::from_path(Ok(path), e.session.directory());
            let mut p = Preview::new(e);
            p.click("Play");
            let j = || Key::Character("j".into());
            p.step([p.key(KeyCode::KeyJ, j(), Pressed)]);
            assert_eq!(p.node(), 1 + steps);
            assert_eq!(p.walk().held, Some(control));
            match interruption {
                "release" => p.step([p.key(KeyCode::KeyJ, j(), Released)]),
                "pause" => {
                    p.click("Pause");
                    assert!(p.walk().paused);
                    p.click("Resume");
                }
                "stop" => {
                    p.click("Stop");
                    p.click("Play");
                }
                "menu" => {
                    p.click("View");
                    p.step([p.key(KeyCode::Escape, Key::Escape, Pressed)]);
                }
                "turn" => {
                    p.step([p.key(KeyCode::ArrowRight, Key::ArrowRight, Pressed)]);
                    if steps == 0 {
                        assert_eq!(p.walk().player.facing, bdrpg::spatial::Side::East);
                        p.step([p.key(KeyCode::ArrowLeft, Key::ArrowLeft, Pressed)]);
                    } else {
                        assert_eq!(p.walk().player.facing, bdrpg::spatial::Side::North);
                    }
                }
                "dialog" => {
                    // A window-close request can open one with no key or click.
                    let mut e = p.app.world_mut().resource_mut::<Editor>();
                    let dialog = crate::dialogs::Dialog::Shortcuts(e.keymap.edit());
                    e.dialog = Some(dialog);
                    p.step([p.repeat(KeyCode::KeyJ, j())]);
                    p.step([]);
                    p.app.world_mut().resource_mut::<Editor>().dialog = None;
                }
                "dock" => {
                    for open in [false, true] {
                        p.app.world_mut().resource_mut::<Editor>().right_open = open;
                        p.step([p.repeat(KeyCode::KeyJ, j())]);
                    }
                    assert!(p.walk().paused);
                    p.click("Resume");
                }
                _ => {
                    p.step([p.focus(false), p.focus(true)]);
                    assert!(!p.walk().paused);
                }
            }
            p.step([p.repeat(KeyCode::KeyJ, j())]);
            p.step([]);
            assert!(p.walk().held.is_none(), "{name}: {interruption}");
            assert!(p.walk().bump.is_none(), "{name}: {interruption}");
            let expected = if interruption == "stop" { 1 } else { 1 + steps };
            assert_eq!(p.node(), expected, "{name}: {interruption}");
            p.step([
                p.key(KeyCode::KeyJ, j(), Released),
                p.key(KeyCode::KeyJ, j(), Pressed),
            ]);
            assert_eq!(p.node(), expected + steps, "{name}: {interruption}");
            assert_eq!(p.walk().held, Some(control), "{name}: {interruption}");
        }
    }
}

#[test]
fn focus_loss_keeps_playing_and_lets_go_of_the_held_key() {
    for away in ["one update", "several updates"] {
        let (_root, mut p) = launched();
        p.tick = 0.05;
        p.step([p.up(Pressed)]);
        p.step([p.repeat(KeyCode::ArrowUp, Key::ArrowUp)]);
        assert_eq!((p.node(), p.walk().held), (2, Some(Control::Forward)));
        assert!(p.walk().motion.is_some(), "mid-step");
        if away == "one update" {
            p.step([p.focus(false), p.focus(true)]);
        } else {
            p.step([p.focus(false)]);
            assert!(p.walk().motion.is_some(), "the step goes on unfocused");
            for _ in 0..6 {
                p.step([]);
            }
            assert!(p.walk().motion.is_none(), "and finishes there");
            p.step([p.focus(true)]);
        }
        // Up is still physically down, so the keyboard keeps repeating it.
        for _ in 0..12 {
            p.step([p.repeat(KeyCode::ArrowUp, Key::ArrowUp)]);
        }
        assert!(!p.walk().paused, "{away}");
        assert!(p.walk().motion.is_none() && p.walk().held.is_none());
        assert_eq!(p.node(), 2, "{away}");
        p.step([p.up(Released), p.up(Pressed)]);
        assert_eq!(p.node(), 3, "{away}: a fresh press walks at once");

        // Held against the wall, the nudge ends with the hold.
        hold_until(&mut p, |p| p.walk().bump.is_some());
        p.step([p.focus(false)]);
        assert!(p.walk().bump.is_none() && p.walk().held.is_none());
        p.step([p.focus(true)]);
        assert!(
            paces(&mut p, KeyCode::ArrowUp, &Key::ArrowUp, 30).is_empty(),
            "{away}"
        );
        assert_eq!(p.playback_state(), Some((4, false)));
    }
}

#[test]
fn a_key_down_since_before_focus_returned_waits_for_a_fresh_press() {
    let (_root, mut p) = launched();
    p.step([p.up(Pressed)]);
    p.step([p.focus(false)]);
    p.step([p.focus(true)]);
    // X11 sends the next repeat as a first press, then more as repeats.
    let mut keys = p.app.world_mut().resource_mut::<crate::input::HeldKeys>();
    keys.already_down(KeyCode::ArrowUp);
    keys.already_down(KeyCode::ArrowRight);
    let right = |p: &Preview, s| p.key(KeyCode::ArrowRight, Key::ArrowRight, s);
    p.step([p.up(Pressed), right(&p, Pressed)]);
    for _ in 0..4 {
        p.step([p.repeat(KeyCode::ArrowUp, Key::ArrowUp)]);
    }
    assert_eq!(p.playback_state(), Some((2, false)));
    assert_eq!(p.walk().player.facing, bdrpg::spatial::Side::North);
    p.step([p.up(Released), right(&p, Released)]);
    p.step([p.up(Pressed)]);
    assert_eq!(p.node(), 3);
    p.step([p.up(Released)]);
    p.step([]);
    p.step([right(&p, Pressed)]);
    assert_eq!(p.walk().player.facing, bdrpg::spatial::Side::East);
}

#[test]
fn space_held_through_a_window_switch_pauses_once() {
    let (_root, mut p) = launched();
    let space = |p: &Preview, s| p.key(KeyCode::Space, Key::Space, s);
    p.step([space(&p, Pressed)]);
    assert_eq!(p.playback_state(), Some((1, true)));
    p.step([p.focus(false)]);
    p.step([p.focus(true)]);
    // As on X11, the next repeat arrives as a first press.
    let mut keys = p.app.world_mut().resource_mut::<crate::input::HeldKeys>();
    keys.already_down(KeyCode::Space);
    p.step([space(&p, Pressed)]);
    p.step([p.repeat(KeyCode::Space, Key::Space)]);
    p.step([space(&p, Released)]);
    assert_eq!(p.playback_state(), Some((1, true)));
    p.step([space(&p, Pressed)]);
    assert_eq!(p.playback_state(), Some((1, false)));
}

#[test]
fn leaving_again_forgets_keys_whose_release_went_to_another_window() {
    use bevy::winit::RawWinitWindowEvent;
    let (_root, mut p) = launched();
    p.app
        .add_message::<RawWinitWindowEvent>()
        .add_plugins(crate::focus_keys::plugin);
    let world = p.app.world_mut();
    world
        .resource_mut::<crate::input::HeldKeys>()
        .already_down(KeyCode::ArrowUp);
    world.write_message(RawWinitWindowEvent {
        window_id: winit::window::WindowId::dummy(),
        event: winit::event::WindowEvent::Focused(false),
    });
    p.step([p.focus(false)]);
    p.step([p.focus(true)]);
    p.step([p.up(Pressed)]);
    assert_eq!(p.node(), 2);
}

#[test]
fn focus_loss_ends_a_back_nudge_held_against_a_wall() {
    let (_root, mut p) = launched();
    let down = |p: &Preview, s| p.key(KeyCode::ArrowDown, Key::ArrowDown, s);
    p.step([down(&p, Pressed)]);
    assert_eq!(p.walk().held, Some(Control::Back));
    assert!(p.walk().bump.is_some());
    p.step([p.focus(false)]);
    assert!(p.walk().bump.is_none() && p.walk().held.is_none());
    p.step([p.focus(true)]);
    for _ in 0..6 {
        p.step([p.repeat(KeyCode::ArrowDown, Key::ArrowDown)]);
        assert!(p.walk().bump.is_none() && p.walk().held.is_none());
    }
    assert_eq!(p.playback_state(), Some((1, false)));
    p.step([down(&p, Released), down(&p, Pressed)]);
    assert!(p.walk().bump.is_some());
}

#[test]
fn focus_loss_ends_a_look_without_pausing_or_restarting_it() {
    use egui::{vec2, Event::PointerMoved};
    let (_root, mut p) = launched();
    let front = p.unturned();
    let at = p.image().center();
    let side = at + vec2(40., 0.);
    p.pointer([PointerMoved(at), primary(at, true)]);
    p.pointer([PointerMoved(side)]);
    assert!(p.rendered().yaw > front.yaw);
    p.step([p.focus(false)]);
    assert_eq!(p.rendered(), front);
    p.step([p.focus(true)]);
    p.pointer([PointerMoved(at + vec2(60., 0.))]);
    assert_eq!(p.rendered(), front, "the old press can't look again");
    assert!(!p.walk().paused);
}

fn paused_preview() -> (tempfile::TempDir, Preview) {
    let (root, mut p) = launched();
    p.app.world_mut().resource_mut::<Editor>().play.pause();
    p.step([]);
    p.step([]);
    (root, p)
}

#[test]
fn clicking_the_paused_view_resumes_a_step_where_it_froze() {
    for split in [true, false] {
        let (_root, mut p) = launched();
        p.tick = 0.05;
        p.step([p.up(Pressed)]);
        p.step([p.up(Released)]);
        p.app.world_mut().resource_mut::<Editor>().play.pause();
        p.step([]);
        let frozen = p.walk().pose;
        for _ in 0..8 {
            p.step([]);
        }
        assert_eq!(p.walk().pose, frozen);
        let at = p.image().center();
        let press = [egui::Event::PointerMoved(at), primary(at, true)];
        if split {
            p.pointer(press);
            assert!(p.walk().paused, "the press alone does nothing");
            p.pointer([primary(at, false)]);
        } else {
            p.pointer(press.into_iter().chain([primary(at, false)]));
        }
        assert!(!p.walk().paused, "split={split}");
        for _ in 0..8 {
            p.step([]);
        }
        assert!(p.walk().motion.is_none());
        assert_eq!(p.node(), 2, "the click resumes the step and adds none");
        assert_eq!(p.rendered(), p.unturned(), "and doesn't look around");
        // A click on the playing view still does nothing.
        p.pointer([primary(at, true)]);
        p.pointer([primary(at, false)]);
        assert_eq!(p.playback_state(), Some((2, false)));
    }
}

#[test]
fn only_a_plain_click_inside_the_paused_view_resumes() {
    use egui::{vec2, Event::PointerMoved, Modifiers, PointerButton};
    let button = |pos, button, pressed, modifiers| egui::Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers,
    };
    let plain = Modifiers::NONE;
    let ctrl = Modifiers {
        ctrl: true,
        command: true,
        ..plain
    };
    let left = PointerButton::Primary;
    for batched in [false, true] {
        let (_root, mut p) = paused_preview();
        let image = p.image();
        let at = image.center();
        let below = egui::pos2(at.x, image.bottom() + 8.);
        let map = egui::pos2(500., 400.);
        for (name, events) in [
            (
                "Ctrl+click",
                [button(at, left, true, ctrl), button(at, left, false, ctrl)],
            ),
            (
                "Ctrl let go before the button",
                [button(at, left, true, ctrl), button(at, left, false, plain)],
            ),
            (
                "Ctrl added before the release",
                [button(at, left, true, plain), button(at, left, false, ctrl)],
            ),
            (
                "right click",
                [true, false].map(|down| button(at, PointerButton::Secondary, down, plain)),
            ),
            (
                "middle click",
                [true, false].map(|down| button(at, PointerButton::Middle, down, plain)),
            ),
            (
                "below the view",
                [true, false].map(|down| button(below, left, down, plain)),
            ),
            (
                "on the map",
                [true, false].map(|down| button(map, left, down, plain)),
            ),
            (
                "pressed outside",
                [
                    button(below, left, true, plain),
                    button(at, left, false, plain),
                ],
            ),
            (
                "released outside",
                [
                    button(at, left, true, plain),
                    button(below, left, false, plain),
                ],
            ),
        ] {
            let steps = events.map(|event| {
                let egui::Event::PointerButton { pos, .. } = event else {
                    unreachable!()
                };
                [PointerMoved(pos), event]
            });
            if batched {
                p.pointer(steps.into_iter().flatten());
            } else {
                for step in steps {
                    p.pointer(step);
                }
            }
            p.step([]);
            assert_eq!(p.playback_state(), Some((1, true)), "{name}, {batched}");
        }
        // A drag inside the view is not a click.
        let far = at + vec2(50., 0.);
        p.pointer([PointerMoved(at), primary(at, true)]);
        p.pointer([PointerMoved(far)]);
        p.pointer([primary(far, false)]);
        assert_eq!(p.playback_state(), Some((1, true)), "drag");
        p.pointer([PointerMoved(at), primary(at, true)]);
        p.pointer([primary(at, false)]);
        assert_eq!(p.playback_state(), Some((1, false)), "plain click");
    }
}

#[test]
fn an_interrupted_press_on_the_paused_view_does_not_resume() {
    for interruption in ["focus", "escape", "edit", "menu"] {
        let (_root, mut p) = paused_preview();
        let at = p.image().center();
        if interruption == "menu" {
            // The click that closes a menu is spent on the menu.
            p.click("View");
            p.position("Frame map");
        }
        p.pointer([egui::Event::PointerMoved(at), primary(at, true)]);
        match interruption {
            "focus" => p.step([p.focus(false), p.focus(true)]),
            "escape" => p.step([p.key(KeyCode::Escape, Key::Escape, Pressed)]),
            "edit" => edit_start(&mut p, 2),
            _ => {}
        }
        p.pointer([primary(at, false)]);
        assert_eq!(p.playback_state(), Some((1, true)), "{interruption}");
        p.step([]);
        let at = p.image().center();
        p.pointer([egui::Event::PointerMoved(at), primary(at, true)]);
        p.pointer([primary(at, false)]);
        assert_eq!(p.playback_state(), Some((1, false)), "{interruption}");
    }
}

#[test]
fn a_tap_on_the_paused_view_resumes() {
    use TouchPhase::{Canceled, Ended, Started};
    let root = tempfile::tempdir().unwrap();
    let mut p = touch_preview(root.path(), true);
    let at = p.image().center();
    p.step([p.touch(7, Started, at)]);
    p.step([p.touch(7, Canceled, at)]);
    assert_eq!(p.playback_state(), Some((1, true)));
    p.step([]);
    p.step([p.touch(8, Started, at)]);
    p.step([p.touch(8, Ended, at)]);
    assert_eq!(p.playback_state(), Some((1, false)));
}

#[test]
fn the_paused_view_says_it_can_be_clicked() {
    let (_root, mut p) = paused_preview();
    let image = p.image();
    p.pointer([egui::Event::PointerMoved(image.center())]);
    for _ in 0..5 {
        p.step([]);
    }
    let hint = p.position("Click to resume.");
    assert!(hint.x < image.left(), "beside the picture: {hint:?}");
}

#[test]
fn dragging_the_live_image_looks_either_way_without_turning_or_stepping() {
    use egui::{vec2, Event::PointerMoved};
    let (root, mut p) = launched();
    let manifest = root.path().join("project.json");
    let before = std::fs::read(&manifest).unwrap();
    p.step([p.key(KeyCode::ArrowRight, Key::ArrowRight, Pressed)]);
    p.step([]);
    let image = p.image();
    let press = image.center() - vec2(image.width() * 0.15, 0.);
    let pose = p.walk().pose;
    let front = p.unturned();
    let player = p.walk().player;

    p.pointer([PointerMoved(press)]);
    for _ in 0..5 {
        p.step([]);
    }
    assert!(p.shapes.iter().any(|s| {
        matches!(&s.shape, egui::Shape::Text(text)
            if text.galley.text().contains("Drag to look around")
                && !text.galley.elided
                && text.visual_bounding_rect().right() < image.left()
                && s.clip_rect.contains_rect(text.visual_bounding_rect()))
    }));
    assert_eq!(p.rendered(), front);
    p.pointer([primary(press, true)]);
    p.pointer([primary(press, false)]);
    p.pointer([PointerMoved(press + vec2(40., 0.))]);
    assert_eq!(p.rendered(), front);
    p.pointer([PointerMoved(press), primary(press, true)]);
    p.pointer([PointerMoved(press + vec2(0., 25.))]);
    assert!(p.pitch() < 0.);
    assert_eq!(p.rendered(), front);
    for (widths, degrees) in [(0.25, 120.), (0.6, 150.), (-0.7, 30.)] {
        p.pointer([PointerMoved(press + vec2(widths * image.width(), 0.))]);
        assert!((p.rendered().yaw.to_degrees() - degrees).abs() < 0.01);
        assert_eq!(p.pitch(), 0.);
        assert_eq!(p.rendered().eye, front.eye);
        assert_eq!(p.walk().pose, pose);
        assert_eq!(p.walk().player, player);
        assert_eq!(p.image(), image);
    }
    let outside = image.left_center() - vec2(25., 0.);
    p.pointer([primary(outside, false)]);
    assert_eq!(p.rendered(), front);
    p.step([p.key(KeyCode::ArrowLeft, Key::ArrowLeft, Pressed)]);
    p.step([]);
    p.step([p.up(Pressed)]);
    assert_eq!(p.node(), 2);
    let s = &p.editor().session;
    assert!(!s.unsaved() && !s.can_undo() && !s.can_redo());
    assert_eq!(std::fs::read(manifest).unwrap(), before);
}

#[test]
fn looking_needs_a_fresh_press_inside_preview_after_each_interruption() {
    use bevy::window::CursorLeft;
    use egui::{vec2, Event::PointerMoved};
    let (_root, mut p) = launched();
    let image = p.image();
    let at = image.center();
    let side = at + vec2(55., -25.);
    let outside = image.center_bottom() + vec2(0., 7.);
    p.pointer([primary(outside, true), PointerMoved(side)]);
    assert_eq!(p.rendered(), p.unturned());
    p.pointer([primary(side, false)]);
    let extra = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Extra1,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    p.pointer([primary(outside, true), extra(true), PointerMoved(side)]);
    assert_eq!(p.rendered(), p.unturned());
    p.pointer([extra(false), primary(side, false)]);

    p.step([p.shift(Pressed), p.up(Pressed)]);
    assert!(p.walk().held == Some(Control::Run));
    for interruption in ["leave", "pointer gone", "escape", "pause", "focus"] {
        p.pointer([primary(at, true), PointerMoved(side)]);
        assert!(p.rendered().yaw > 0., "{interruption}");
        assert!(p.pitch() > 0., "{interruption}");
        assert!(p.walk().held.is_none());
        match interruption {
            "leave" => p.step([WindowEvent::CursorLeft(CursorLeft { window: p.window })]),
            "pointer gone" => p.pointer([egui::Event::PointerGone, PointerMoved(at)]),
            "escape" => p.step([p.key(KeyCode::Escape, Key::Escape, Pressed)]),
            "pause" => {
                p.app.world_mut().resource_mut::<Editor>().play.pause();
                p.step([]);
            }
            _ => p.step([false, true].map(|focused| {
                WindowEvent::WindowFocused(WindowFocused {
                    window: p.window,
                    focused,
                })
            })),
        }
        assert_eq!(p.rendered(), p.unturned(), "{interruption}");
        assert_eq!(p.pitch(), 0., "{interruption}");
        p.pointer([PointerMoved(side)]);
        assert_eq!(p.rendered(), p.unturned(), "{interruption}");
        assert_eq!(p.pitch(), 0., "{interruption}");
        p.pointer([primary(side, false)]);
        assert_eq!(p.walk().paused, interruption == "pause", "{interruption}");
        if p.walk().paused {
            p.click("Resume");
        }
    }
    p.step([p.repeat(KeyCode::ArrowUp, Key::ArrowUp)]);
    assert_eq!(p.rendered(), p.unturned());
    assert_eq!(p.node(), 2);
}

#[test]
fn captured_preview_look_ends_at_the_window_edge_not_the_image_edge() {
    use bevy::input::mouse::{MouseButton, MouseButtonInput};
    use bevy::prelude::Vec2;
    use bevy::window::{CursorMoved, WindowResolution};
    use bevy_egui::input::write_pointer_moved_and_button_messages_system;
    use egui::pos2;

    let (_root, mut p) = launched();
    let window = p.window;
    p.app.add_systems(
        PreUpdate,
        write_pointer_moved_and_button_messages_system.in_set(EguiInputSet::FocusContext),
    );
    let world = p.app.world_mut();
    world
        .resource_mut::<WindowToEguiContextMap>()
        .window_to_contexts
        .entry(window)
        .or_default()
        .insert(p.camera);
    world.get_mut::<Window>(window).unwrap().resolution =
        WindowResolution::new(1920, 1080).with_scale_factor_override(1.5);
    let cursor = |pos: egui::Pos2| {
        WindowEvent::CursorMoved(CursorMoved {
            window,
            position: Vec2::new(pos.x, pos.y),
            delta: None,
        })
    };
    let left_button = |state| {
        WindowEvent::MouseButtonInput(MouseButtonInput {
            window,
            button: MouseButton::Left,
            state,
        })
    };
    let image = p.image();
    let status = p
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(text) if text.galley.text() == "Tile Space #1 · North · r0" => {
                Some(text.visual_bounding_rect().center())
            }
            _ => None,
        })
        .expect("visible Preview status");
    let at = pos2(image.right() - 12., image.center().y);
    let side = pos2(status.x, at.y);
    let front = p.rendered();

    p.step([cursor(at), left_button(Pressed), cursor(side)]);
    let looking = p.rendered();
    assert!(looking.yaw < front.yaw);
    assert!(!image.contains(status));
    p.step([cursor(status)]);
    assert_eq!(p.rendered(), looking);
    p.step([cursor(pos2(0., 0.))]);
    assert!(p.rendered().yaw < front.yaw);
    p.step([left_button(Released)]);
    assert_eq!(p.rendered(), front);

    for (outside, returns_in_batch) in [
        (pos2(1290., side.y), false),
        (pos2(1280., side.y), true),
        (pos2(-1., side.y), false),
        (pos2(side.x, 720.), true),
        (pos2(side.x, -1.), false),
        (pos2(side.x, f32::NAN), true),
        (pos2(f32::INFINITY, side.y), true),
    ] {
        p.step([cursor(at), left_button(Pressed), cursor(side)]);
        assert_eq!(p.rendered(), looking, "{outside:?}: fresh drag");
        if returns_in_batch {
            p.step([cursor(outside), cursor(side)]);
        } else {
            p.step([cursor(outside)]);
        }
        assert_eq!(p.rendered(), front, "{outside:?}: leave");
        p.step([cursor(side)]);
        assert_eq!(p.rendered(), front, "{outside:?}: re-entry");
        p.step([left_button(Released)]);
    }
}

#[test]
fn vertical_look_limits_each_direction_and_releases_outside_without_stepping() {
    use egui::{vec2, Event::PointerMoved};
    let (_root, mut p) = launched();
    let image = p.image();
    let at = image.center();
    let camera = p.unturned();
    let pose = p.walk().pose;
    let player = p.walk().player;
    let revision = p.editor().session.revision();
    p.pointer([primary(at, true)]);
    assert_eq!(p.pitch(), 0.);
    for (height, degrees) in [(-0.25, 32.5), (-0.6, 65.), (0.25, -22.5), (0.75, -45.)] {
        let pos = at + vec2(0., image.height() * height);
        p.pointer([PointerMoved(pos)]);
        assert!((p.pitch() - degrees).abs() < 0.01);
        assert_eq!(p.rendered(), camera);
        assert_eq!(p.walk().pose, pose);
        assert_eq!(p.walk().player, player);
        assert!(p.walk().motion.is_none());
    }
    let outside = at + vec2(image.width() * 0.25, image.height() * 0.75);
    p.pointer([PointerMoved(outside)]);
    assert_ne!(p.rendered().yaw, camera.yaw);
    assert_eq!(p.pitch(), -45.);
    assert!(!image.contains(outside));
    p.pointer([primary(outside, false)]);
    assert_eq!(p.pitch(), 0.);
    assert_eq!(p.rendered(), camera);
    assert_eq!(p.editor().session.revision(), revision);
    assert!(!p.editor().session.unsaved());
    p.step([p.up(Pressed)]);
    assert_eq!(p.node(), 2);
}

#[test]
fn vertical_look_follows_the_same_eye_path_on_smooth_rises() {
    use bdrpg::dungeon::NodeId;
    use bdrpg::spatial::{Elevation, Side};
    use egui::{vec2, Event::PointerMoved};

    let root = tempfile::tempdir().unwrap();
    let start = NodeId(1);
    let mut e = crate::shortcuts::tests::editor(root.path());
    for (z, ticks) in [(0.5, 0), (-0.5, 6), (-1.5, 12)] {
        e.session.elevation = Elevation::from_tenths(ticks).unwrap();
        e.session.begin_stroke((0.5, z));
        assert!(e.session.finish_stroke().unwrap());
    }
    e.session.set_smooth_uphill(start, true).unwrap();
    e.session.set_smooth_uphill(NodeId(2), true).unwrap();
    e.session.set_start(start).unwrap();
    e.play = playing(
        &e.session,
        Player::launch(e.session.compiled(), None).unwrap(),
    );
    let mut p = Preview::new(e);
    let before = p.rendered().eye;
    let at = p.image().center();
    p.step([p.up(Pressed)]);
    let down = at + vec2(0., 35.);
    p.pointer([primary(at, true), PointerMoved(down)]);
    assert!(p.pitch() < 0.);
    assert_eq!(p.rendered(), p.unturned());
    assert_eq!(p.node(), 2);
    assert_eq!(p.walk().player.facing, Side::North);
    let midway = p.rendered().eye;
    assert!(midway[1] > before[1] && midway[2] < before[2]);
    assert!(p.walk().motion.is_some());
    p.pointer([primary(down, false)]);
    p.step([]);
    let end = p.rendered().eye;
    assert!(end[1] > midway[1] && end[2] < midway[2]);
    assert_eq!(p.pitch(), 0.);
    assert_eq!(p.rendered(), p.unturned());
    assert_eq!(p.node(), 2);
    assert!(p.walk().motion.is_none());
}

#[test]
fn setting_the_camera_height_leaves_the_walk_alone() {
    let (_root, mut p) = launched();
    let (node, pose) = (p.node(), p.walk().pose);
    p.click("Preview");
    p.step([]);
    // The digits arrive with the click that opens the field, as on a slow frame.
    let field = p.position("0.50");
    p.pointer([
        egui::Event::PointerMoved(field),
        primary(field, true),
        primary(field, false),
        egui::Event::Text("0.4".into()),
    ]);
    p.step([]);
    assert_eq!(p.editor().play.camera_height, CameraHeight::Custom(1.));
    // Up adjusts the number instead of stepping.
    let events = [p.up(Pressed), p.up(Released)];
    p.step(events);
    p.step([]);
    assert_eq!(p.editor().play.camera_height, CameraHeight::Custom(1.025));
    assert_eq!((p.node(), p.walk().pose), (node, pose));
    assert!((p.rendered().eye[1] - pose.eye[1] - (1.025 - 1.65)).abs() < 1e-9);

    // A click outside closes the menu, and Up walks again with the height kept.
    let outside = p.position("Pause") + egui::vec2(0., 60.);
    p.pointer([
        egui::Event::PointerMoved(outside),
        primary(outside, true),
        primary(outside, false),
    ]);
    p.step([]);
    assert!(!egui::Popup::is_any_open(&preview_context(&mut p)));
    let events = [p.up(Pressed), p.up(Released)];
    p.step(events);
    p.step([]);
    assert_ne!(p.node(), node);
    assert_eq!(p.editor().play.camera_height, CameraHeight::Custom(1.025));
}

#[test]
fn setting_the_camera_height_while_paused_does_not_resume() {
    let (_root, mut p) = paused_preview();
    let (node, pose) = (p.node(), p.walk().pose);
    // The closing click in one update, and with the release in a later one.
    for (split, typed, meters) in [(false, "0.6", 1.5), (true, "0.4", 1.)] {
        p.click("Preview");
        p.step([]);
        let field = p.position("High · 0.50 (1.25 m)") + egui::vec2(0., 21.);
        p.pointer([
            egui::Event::PointerMoved(field),
            primary(field, true),
            primary(field, false),
            egui::Event::Text(typed.into()),
        ]);
        p.step([]);
        p.step([p.key(KeyCode::Enter, Key::Enter, Pressed)]);
        p.step([p.key(KeyCode::Enter, Key::Enter, Released)]);
        let height = CameraHeight::Custom(meters);
        assert_eq!(p.editor().play.camera_height, height);
        assert_eq!(p.playback_state(), Some((1, true)), "typing {typed}");

        let at = p.image().center();
        let click = [
            egui::Event::PointerMoved(at),
            primary(at, true),
            primary(at, false),
        ];
        if split {
            p.pointer(click[..2].to_vec());
            p.pointer(click[2..].to_vec());
        } else {
            p.pointer(click.clone());
        }
        p.step([]);
        assert!(!egui::Popup::is_any_open(&preview_context(&mut p)));
        assert_eq!(p.playback_state(), Some((1, true)), "split {split}");
        assert_eq!((p.node(), p.walk().pose), (node, pose));
        assert_eq!(p.editor().play.camera_height, height);
    }
    let at = p.image().center();
    p.pointer([egui::Event::PointerMoved(at), primary(at, true)]);
    p.pointer([primary(at, false)]);
    assert_eq!(p.playback_state(), Some((1, false)), "the next click");
}

#[test]
fn the_click_that_closes_the_camera_menu_leaves_the_map_alone() {
    let (_root, mut p) = launched();
    p.app.world_mut().resource_mut::<Editor>().session.tool = editor_model::Tool::Floor;
    let (frame, _) = p.editor().canvas.drawn.unwrap();
    let empty = frame.left_bottom() + egui::vec2(60., -60.);
    let click = [
        egui::Event::PointerMoved(empty),
        primary(empty, true),
        primary(empty, false),
    ];
    // In one update, and with the release in a later one.
    for split in [false, true] {
        let revision = p.editor().session.revision();
        p.click("Preview");
        p.step([]);
        assert!(egui::Popup::is_any_open(&preview_context(&mut p)));
        if split {
            p.pointer(click[..2].to_vec());
            p.step([]);
            p.pointer(click[2..].to_vec());
        } else {
            p.pointer(click.clone());
        }
        p.step([]);
        p.step([]);
        assert!(!egui::Popup::is_any_open(&preview_context(&mut p)));
        assert_eq!(p.editor().session.revision(), revision);
        assert!(p.editor().session.stroke().is_none());
    }
    let revision = p.editor().session.revision();
    p.pointer(click);
    p.step([]);
    assert_ne!(
        p.editor().session.revision(),
        revision,
        "the next click paints"
    );
}

#[test]
fn deferred_close_does_not_undo_a_saved_edit_on_the_exit_frame() {
    use bevy::window::{RequestRedraw, WindowCloseRequested};
    let root = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(root.path());
    editor.session.begin_stroke((0.5, 0.5));
    assert!(editor.session.finish_stroke().unwrap());
    editor.session.save().unwrap();
    assert!(editor.session.can_undo());
    editor.ask(crate::Dialog::Shortcuts(editor.keymap.edit()));
    let mut p = Preview::new(editor);
    p.app
        .add_message::<WindowCloseRequested>()
        .add_message::<RequestRedraw>()
        .add_systems(bevy::prelude::Update, crate::guard_close);
    p.app
        .world_mut()
        .write_message(WindowCloseRequested { window: p.window });
    p.step([p.key(KeyCode::Escape, Key::Escape, Pressed)]);
    assert!(p.editor().dialog.is_none() && !p.editor().quit);
    p.step([
        p.key(KeyCode::ControlLeft, Key::Control, Pressed),
        p.key(KeyCode::KeyZ, Key::Character("z".into()), Pressed),
    ]);
    assert!(p.editor().quit);
    assert!(!p.editor().session.unsaved());
    assert!(p.editor().session.can_undo());
}
