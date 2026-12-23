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
pub(crate) use panel::{Command, Playback, RECOVERY};
use pose::Pose;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::Path;

// Each View belongs to one compiled revision.
#[derive(Default)]
struct View {
    image: Option<(Pose, TextureHandle)>,
    sampling: ViewSampling,
    pitch: f64,
}

#[derive(Clone, Copy, Default, PartialEq)]
struct ViewSampling {
    raster: [usize; 2],
    samples: [usize; 2],
}

impl View {
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        map: &CompiledMap,
        pose: Pose,
        pitch: f64,
        size: egui::Vec2,
    ) -> Rect {
        let pixels = size * ui.pixels_per_point();
        let width = (2. * pixels.x).ceil().clamp(16., 768.) as usize;
        let raster = [width, width * 9 / 16];
        // A larger paint rectangle cannot recover details missing from the texture.
        // Keep the physical sampling budget in the cache key even at the raster cap.
        let samples = [pixels.x, pixels.y].map(|extent| (extent.round() as usize).max(1));
        let samples = std::array::from_fn(|axis| samples[axis].min(raster[axis]));
        let sampling = ViewSampling { raster, samples };
        let render = || scene::render_look(map, pose.eye, pose.yaw, pitch, raster, samples);
        let opts = egui::TextureOptions::LINEAR;
        let (previous, texture) = self.image.get_or_insert_with(|| {
            self.sampling = sampling;
            self.pitch = pitch;
            (pose, ui.ctx().load_texture("preview", render(), opts))
        });
        if *previous != pose || self.pitch != pitch || self.sampling != sampling {
            texture.set(render(), opts);
            *previous = pose;
            self.sampling = sampling;
            self.pitch = pitch;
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
        self.drawn = Some(self.view.show(ui, map, step.pose, 0., size));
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
            view.show(ui, &map, pose, 0., vec2(width, width * 9. / 16.));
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

#[cfg(test)]
fn draw_wall_preview_at(
    ctx: &egui::Context,
    view: &mut View,
    map: &CompiledMap,
    pose: Pose,
    width: f32,
    scale: f32,
) -> egui::FullOutput {
    let mut input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(1200., 800.))),
        ..Default::default()
    };
    input
        .viewports
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap()
        .native_pixels_per_point = Some(scale);
    ctx.run_ui(input, |ui| {
        let rect = view.show(ui, map, pose, 0., vec2(width, width * 9. / 16.));
        assert!((rect.width() * ui.pixels_per_point() - width * scale).abs() < 0.01);
    })
}

#[cfg(test)]
fn lateral_wall_preview(
    elevation_mm: u32,
    observer_level_tenths: i32,
    observer_z: i32,
) -> (CompiledMap, Pose) {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
    use bdrpg::metrics::Dimensions;
    use bdrpg::spatial::{Cell, Elevation, Side};

    let dims = Dimensions {
        cell_mm: 1600,
        elevation_mm,
        ..Dimensions::default()
    };
    let observer = NodeId(1);
    let backing = NodeId(2);
    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(dims),
            Edit::Paint(
                observer,
                Cell {
                    x: 1,
                    z: observer_z,
                    level: Elevation::from_tenths(observer_level_tenths).unwrap(),
                },
            ),
            Edit::Paint(backing, Cell::new(1, -1, -2)),
            Edit::SetBoundary(
                backing,
                Side::South,
                Boundary {
                    id: BoundaryId(1),
                    kind: BoundaryKind::Wall,
                },
            ),
        ])
        .unwrap()
        .compile();
    assert!(map.try_preview_at(observer).is_ok());
    let mut eye = map.standing_center(observer).unwrap();
    eye[1] += f64::from(dims.eye_mm) / 1000.;
    assert!((eye[1] - 0.75).abs() < 1e-12);
    (map, Pose { eye, yaw: 0. })
}

#[cfg(test)]
fn wall_guide_samples_at(
    elevation_mm: u32,
    observer_level_tenths: i32,
    observer_z: i32,
    scale: f32,
) -> [u8; 3] {
    let (map, pose) = lateral_wall_preview(elevation_mm, observer_level_tenths, observer_z);
    let mut view = View::default();
    let output = draw_wall_preview_at(
        &egui::Context::default(),
        &mut view,
        &map,
        pose,
        393.,
        scale,
    );
    let (_, texture) = view.image.as_ref().unwrap();
    let egui::ImageData::Color(image) = &output.textures_delta.set[&texture.id()][0].image;
    assert_eq!(image.size, [768, 432]);
    let focal = 384. / 40_f64.to_radians().tan();
    let depth = pose.eye[2] - 0.1;
    let pitch = if elevation_mm == 25 { 0.025 } else { 0.03 };
    let marks = [5., 5.5, 10.].map(|n| {
        let y = n * pitch;
        let row = (215.5 + focal * (pose.eye[1] - y) / depth).round() as usize;
        image[(384, row)].r()
    });
    assert!(
        marks.iter().all(|&channel| channel > 50),
        "visible wall: {marks:?}"
    );
    output.drop_without_applying_deltas();
    marks
}

#[test]
fn the_dock_fades_unresolved_minors_at_the_painted_size() {
    let enlarged = 768. / 393.;
    let [minor, gap, whole] = wall_guide_samples_at(25, -360, 2, 1.);
    assert_eq!(minor, gap, "1.50 physical pixels per tenth");
    assert!(
        whole + 10 < gap,
        "the 15 px whole-level guide stays visible"
    );
    let [minor, gap, _] = wall_guide_samples_at(25, -360, 2, enlarged);
    assert!(minor + 3 < gap, "2.93 physical pixels per tenth");
    let [minor, gap, whole] = wall_guide_samples_at(25, -360, 4, 3.);
    assert_eq!(
        minor, gap,
        "enlargement cannot resolve sub-two-texel guides"
    );
    assert!(whole + 10 < gap);
}

#[test]
fn the_dock_also_fades_unresolved_whole_guides_at_the_painted_size() {
    let enlarged = 768. / 393.;
    let [whole, gap, next_whole] = wall_guide_samples_at(3, -3000, 2, 1.);
    assert_eq!(whole, gap, "1.80 physical pixels per whole level");
    assert_eq!(next_whole, gap);
    let [whole, gap, _] = wall_guide_samples_at(3, -3000, 2, enlarged);
    assert!(whole + 10 < gap, "3.52 physical pixels per whole level");
    let [whole, gap, _] = wall_guide_samples_at(3, -3000, 2, 3.);
    assert!(
        whole + 10 < gap,
        "enlarging past the cap does not lose resolved guides"
    );
}

#[test]
fn the_capped_dock_refreshes_for_physical_pixels_not_just_texture_size_or_pose() {
    let (map, pose) = lateral_wall_preview(250, -36, 2);
    let ctx = egui::Context::default();
    let mut view = View::default();
    let mut id = None;
    for (width, scale, refresh) in [
        (393., 1., true),
        (393., 1., false),
        (431., 1., true),
        (431., 1., false),
        (431., 768. / 431., true),
        (393., 768. / 393., false),
        (393., 3., false),
        (393., 1., true),
    ] {
        let output = draw_wall_preview_at(&ctx, &mut view, &map, pose, width, scale);
        let (_, texture) = view.image.as_ref().unwrap();
        assert_eq!(texture.size(), [768, 432]);
        assert_eq!(*id.get_or_insert(texture.id()), texture.id());
        let changed = output.textures_delta.set.contains_key(&texture.id());
        output.drop_without_applying_deltas();
        assert_eq!(changed, refresh, "points={width}, scale={scale}");
    }
}

#[test]
fn pure_pitch_refreshes_the_same_dock_texture_and_release_restores_the_frame() {
    let (map, pose) = lateral_wall_preview(250, -36, 2);
    let ctx = egui::Context::default();
    let mut view = View::default();
    let mut frames = Vec::new();
    let mut first = None;
    for pitch in [0., 0.5, -0.5, 0.] {
        let output = ctx.run_ui(Default::default(), |ui| {
            view.show(ui, &map, pose, pitch, vec2(160., 90.));
        });
        let id = view.image.as_ref().unwrap().1.id();
        assert_eq!(*first.get_or_insert(id), id);
        let egui::ImageData::Color(image) = &output.textures_delta.set[&id][0].image;
        frames.push(image.clone());
        output.drop_without_applying_deltas();
    }
    assert!(frames[0] != frames[1] && frames[1] != frames[2] && frames[0] != frames[2]);
    assert_eq!(frames[0], frames[3]);
}
