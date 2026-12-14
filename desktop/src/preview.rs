//! The first-person dock and Map View marker share a movement pose. Only the camera reacts to wall contact.
mod live;
mod panel;
mod pose;
mod route;
mod scene;

use bdrpg::navigation::CompiledMap;
use bevy_egui::egui::{self, pos2, vec2, Color32, Rect, Stroke, TextureHandle};
use editor_model::Session;
pub(crate) use live::Control;
pub(crate) use panel::Playback;
use pose::Pose;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::Path;

// Each View belongs to one compiled revision.
#[derive(Default)]
struct View {
    image: Option<(Pose, TextureHandle)>,
}

impl View {
    fn show(&mut self, ui: &mut egui::Ui, map: &CompiledMap, pose: Pose, size: egui::Vec2) -> Rect {
        let w = (2. * size.x * ui.pixels_per_point())
            .ceil()
            .clamp(16., 768.) as usize;
        let render = || scene::render(map, pose.eye, pose.yaw, [w, w * 9 / 16]);
        let opts = egui::TextureOptions::LINEAR;
        let (previous, texture) = self
            .image
            .get_or_insert_with(|| (pose, ui.ctx().load_texture("preview", render(), opts)));
        if *previous != pose || texture.size()[0] != w {
            texture.set(render(), opts);
            *previous = pose;
        }
        ui.image((texture.id(), size)).rect
    }
}

pub(super) struct Tour {
    steps: Vec<route::Step>,
    index: usize,
    script_hash: String,
    view: View,
    drawn: Option<Rect>,
}

impl Tour {
    pub(super) fn load(path: &Path, session: &Session) -> Result<Self, String> {
        if !session
            .map()
            .dungeon()
            .layout()
            .custom_surfaces()
            .is_empty()
        {
            return Err("tour captures need a cardinal map without custom surfaces".into());
        }
        let meta = path.symlink_metadata().map_err(|e| e.to_string())?;
        if !meta.is_file() || meta.len() > 4096 {
            return Err("expected a regular route file of at most 4096 bytes".into());
        }
        let mut script = String::new();
        std::fs::File::open(path)
            .and_then(|f| f.take(4097).read_to_string(&mut script))
            .map_err(|e| e.to_string())?;
        let steps = route::run(session.compiled(), &script)?;
        Ok(Self {
            steps,
            index: 0,
            script_hash: blake3::hash(script.as_bytes()).to_string(),
            view: View::default(),
            drawn: None,
        })
    }

    pub(super) fn index(&self) -> usize {
        self.index
    }

    pub(super) fn is_last(&self) -> bool {
        self.index + 1 == self.steps.len()
    }

    pub(super) fn advance(&mut self) -> bool {
        if self.is_last() {
            return false;
        }
        self.index += 1;
        self.drawn = None;
        true
    }

    pub(super) fn write_trace(&self, mut output: impl Write) -> std::io::Result<()> {
        for step in &self.steps {
            serde_json::to_writer(&mut output, &step.data)?;
            output.write_all(b"\n")?;
        }
        Ok(())
    }

    pub(super) fn stamp(&self, meta: &mut Value) -> Result<(), String> {
        let viewport = self.drawn.ok_or("missing first-person view")?;
        let data = &self.steps[self.index].data;
        meta["seed"] = data["seed"].clone();
        meta["simulation_steps"] = data["step"].clone();
        meta["preview_3d"] = json!({
            "sample": data, "script_blake3": self.script_hash,
            "frames": self.steps.len(), "fps": 12,
            "viewport_points": [viewport.left(), viewport.top(), viewport.width(), viewport.height()],
        });
        Ok(())
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, map: &CompiledMap) {
        let step = &self.steps[self.index];
        let width = ui
            .available_width()
            .min((ui.available_height() - 24.) * 16. / 9.);
        if width < 1. {
            self.drawn = None;
            return;
        }
        let size = vec2(width, width * 9. / 16.);
        self.drawn = Some(self.view.show(ui, map, step.pose, size));
        let state = match step.data["verdict"].as_str() {
            Some("start") => "Start",
            Some("turned") => "Turn",
            Some("missing") => "No connection",
            Some("ambiguous") => "Multiple links",
            Some("abstract_stair") => "No physical stairs",
            Some("blocked") => "Obstructed",
            Some("denied") => "Access denied",
            _ => match step.data["edge"]["kind"].as_str() {
                Some("stair") => "Stairs",
                Some("door") => "Door",
                Some("portal") => "Portal",
                _ => "Walk",
            },
        };
        let node = &step.data["actor"]["node"];
        ui.label(format!("Tile Space #{node}   ·   {state}"));
    }

    pub(super) fn marker(&self, ui: &egui::Ui, canvas: &super::Canvas, map: &CompiledMap) {
        self.steps[self.index].pose.marker(ui, canvas, map);
    }
}

impl Pose {
    fn marker(self, ui: &egui::Ui, canvas: &crate::Canvas, map: &CompiledMap) {
        let Some((frame, view)) = canvas.drawn else {
            return;
        };
        let unit = map.dimensions().cell_meters();
        let world = pos2((self.eye[0] / unit) as f32, (self.eye[2] / unit) as f32);
        let p = view.to_screen(frame, world);
        if !frame.expand(18.).contains(p) {
            return;
        }
        let ray = vec2(self.yaw.sin() as f32, -self.yaw.cos() as f32);
        let paint = ui.painter_at(frame);
        let gold = Color32::from_rgb(255, 212, 116);
        paint.circle(p, 6., gold, Stroke::new(2., Color32::BLACK));
        paint.line_segment([p + ray * 6., p + ray * 14.], Stroke::new(3., gold));
    }
}

#[test]
fn the_dock_updates_one_texture_only_when_the_pose_or_pixel_width_changes() {
    let map = bdrpg::dungeon::Dungeon::default().compile();
    let ctx = egui::Context::default();
    let mut view = View::default();
    let mut first = None;
    for (width, x, yaw, upload) in [
        (64., 1., 0., true),
        (63.75, 1., 0., false),
        (80., 1., 0., true),
        (80., 1., 1., true),
        (80., 2., 1., true),
        (80., 2., 1., false),
    ] {
        let pose = Pose {
            eye: [x, 1.65, 1.],
            yaw,
        };
        let output = ctx.run_ui(Default::default(), |ui| {
            view.show(ui, &map, pose, vec2(width, width * 9. / 16.));
        });
        let (_, texture) = view.image.as_ref().unwrap();
        let changed = output.textures_delta.set.contains_key(&texture.id());
        output.drop_without_applying_deltas();
        assert_eq!(*first.get_or_insert(texture.id()), texture.id());
        assert_eq!(changed, upload);
    }
}

#[test]
fn readback_waits_for_the_pose_that_will_be_published() {
    let temp = tempfile::tempdir().unwrap();
    let script = temp.path().join("route.json");
    std::fs::write(&script, r#"{"seed":7,"steps":["right"]}"#).unwrap();
    let mut session = Session::create(&temp.path().join("project")).unwrap();
    assert!(Tour::load(&script, &session).is_err());
    session.begin_stroke((0.5, 0.5));
    session.finish_stroke().unwrap();
    let start = *session.compiled().floors().keys().next().unwrap();
    session.set_start(start).unwrap();
    let revision = session.revision();
    let mut tour = Tour::load(&script, &session).unwrap();
    let mut trace = Vec::new();
    tour.write_trace(&mut trace).unwrap();
    let lines = std::str::from_utf8(&trace)
        .unwrap()
        .lines()
        .collect::<Vec<_>>();
    assert_eq!(lines.len(), 10);
    let ctx = egui::Context::default();
    for (i, line) in lines.iter().enumerate() {
        let mut meta = json!({});
        assert!(tour.stamp(&mut meta).is_err());
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(320., 240.))),
            ..Default::default()
        };
        ctx.run_ui(input, |ui| tour.show(ui, session.compiled()))
            .drop_without_applying_deltas();
        tour.stamp(&mut meta).unwrap();
        let take = &meta["preview_3d"];
        assert_eq!(take["sample"]["frame"], i);
        assert_eq!(take["sample"].to_string(), *line);
        assert_eq!(take["fps"], 12);
        assert_eq!(meta["seed"], 7);
        assert_eq!(tour.advance(), i + 1 < lines.len());
    }
    assert_eq!(session.revision(), revision);
    assert_eq!(session.compiled().try_preview().unwrap().current(), start);
}

#[test]
fn the_dock_stays_stable_between_frame_readbacks() {
    let temp = tempfile::tempdir().unwrap();
    let script = temp.path().join("route.json");
    std::fs::write(&script, r#"{"seed":9,"steps":["left"]}"#).unwrap();
    let mut editor = crate::shortcuts::tests::editor(temp.path());
    let s = &mut editor.session;
    s.begin_stroke((0.5, 0.5));
    s.finish_stroke().unwrap();
    let start = *s.compiled().floors().keys().next().unwrap();
    s.set_start(start).unwrap();
    for (size, scale) in [
        (vec2(1366., 768.), 1.),
        (vec2(1366., 768.), 1.5),
        (vec2(1280., 720.), 1.),
        (vec2(1280., 720.), 1.5),
    ] {
        let ctx = egui::Context::default();
        editor.tour = Some(Tour::load(&script, &editor.session).unwrap());
        let mut first = None;
        for tick in 1..=36 {
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0., 0.), size / scale)),
                ..Default::default()
            };
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(scale);
            let output = ctx.run_ui(input, |ui| crate::workspace::show(ui, &mut editor));
            let inspector_fits = output.shapes.iter().any(|shape| {
                matches!(&shape.shape, egui::Shape::Text(text)
                    if text.galley.text() == "Boundaries"
                        && !text.galley.elided
                        && shape.clip_rect.contains_rect(text.visual_bounding_rect()))
            });
            output.drop_without_applying_deltas();
            if tick % 12 == 0 {
                assert!(
                    inspector_fits,
                    "Inspector clipped at {size:?}, scale {scale}"
                );
                let tour = editor.tour.as_mut().unwrap();
                let rect = tour.drawn.unwrap();
                assert!(rect.width() > 330.);
                assert_eq!(*first.get_or_insert(rect), rect);
                assert!(tour.advance());
            }
        }
    }
}
