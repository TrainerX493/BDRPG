//! A read-only, reproducible first frame of the real editor, not a second renderer.
mod output;

use super::{Args, Editor};
use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::{PrimaryWindow, WindowCloseRequested};
use bevy_egui::{egui, EguiContext, EguiInput, EguiPreUpdateSet, PrimaryEguiContext};
use editor_model::Session;
use output::Output;
use serde_json::{json, Value};
use std::io::Cursor;

const SETTLE: usize = 12;

#[derive(Resource)]
pub(super) struct Job {
    output: Output,
    size: (u32, u32),
    theme: egui::Theme,
    metadata: Value,
}

pub(super) fn check_size((width, height): (u32, u32), scale: f32) -> Result<(), String> {
    // Leave room for the panels and Map View. Also avoid an invalid fixed-size
    // request smaller than winit's minimum, which can close a Wayland connection.
    if (width as f32) < 800. * scale || (height as f32) < 450. * scale {
        return Err(
            "capture needs at least 800x450 after scaling; increase --size or reduce --scale"
                .into(),
        );
    }
    if width > 8192 || height > 8192 || width * height > 16_777_216 {
        return Err("capture exceeds 8192 per side or 16 megapixels".into());
    }
    Ok(())
}

pub(super) fn prepare(args: &Args, session: &Session) -> Result<Option<Job>, String> {
    let Some(path) = &args.capture else {
        return Ok(None);
    };
    let output = Output::new(path.clone())?;
    let theme = args.theme.unwrap_or(egui::Theme::Dark);
    // Fingerprint what was loaded, never a second read of a possibly replaced manifest.
    let names: Vec<_> = session
        .project()
        .maps()
        .iter()
        .map(|(id, map)| (id, &map.name))
        .collect();
    let (folder, _) = super::workspace::project_caption(session.directory());
    let input = serde_json::to_vec(&(
        &folder,
        session.map_id(),
        names,
        session.map().dungeon().records(),
    ))
    .map_err(|e| e.to_string())?;
    let dirty = env!("BDRPG_DIRTY").parse::<bool>().ok();
    let metadata = json!({
        "commit": env!("BDRPG_COMMIT"),
        "dirty": dirty,
        "project": args.project,
        "project_label": folder,
        "map": session.map_id(),
        "map_label": session.map().name,
        "elevation": session.elevation.0,
        "visible_input_blake3": blake3::hash(&input).to_string(),
        "size": args.size,
        "scale": args.scale,
        "theme": if theme == egui::Theme::Dark { "dark" } else { "light" },
        "preset": if args.view.is_some() { "explicit" } else { "opening" },
        "settle_frames": SETTLE,
        "shortcuts": "defaults",
        "preview_3d": null,
        "simulation_steps": null,
        "seed": null,
    });
    Ok(Some(Job {
        output,
        size: args.size,
        theme,
        metadata,
    }))
}

pub(super) fn install(app: &mut App, job: Job) {
    app.insert_resource(job)
        .add_systems(
            PreUpdate,
            freeze_input
                .after(EguiPreUpdateSet::ProcessInput)
                .before(EguiPreUpdateSet::BeginPass),
        )
        .add_systems(Last, settle);
}

fn freeze_input(
    job: Res<Job>,
    mut primary: Single<(&mut EguiInput, &mut EguiContext), With<PrimaryEguiContext>>,
) {
    let (input, context) = &mut *primary;
    input.events.clear();
    input.hovered_files.clear();
    input.dropped_files.clear();
    input.focused = true;
    input.time = Some(0.);
    context.get_mut().set_theme(job.theme);
}

fn settle(
    mut commands: Commands,
    mut frames: Local<usize>,
    mut close: MessageReader<WindowCloseRequested>,
    mut exit: MessageWriter<AppExit>,
) {
    // The P2 workspace uses embedded fonts and no external assets. Pipeline compilation
    // is synchronous for capture; let egui finish sizing the window and its panels.
    *frames += 1;
    if close.read().next().is_some() || *frames > 240 {
        eprintln!("Capture interrupted or timed out before readback");
        exit.write(AppExit::error());
    } else if *frames == SETTLE {
        commands.spawn(Screenshot::primary_window()).observe(save);
    }
}

fn save(
    event: On<ScreenshotCaptured>,
    job: Res<Job>,
    editor: Res<Editor>,
    gpu: Res<RenderAdapterInfo>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) {
    let result = save_image(&event.image, &job, &editor, &gpu, window.scale_factor());
    exit.write(match result {
        Ok(()) => AppExit::Success,
        Err(error) => {
            eprintln!("Capture: {error}");
            AppExit::error()
        }
    });
}

fn save_image(
    image: &Image,
    job: &Job,
    editor: &Editor,
    gpu: &RenderAdapterInfo,
    scale: f32,
) -> Result<(), String> {
    if (image.width(), image.height()) != job.size {
        return Err(format!(
            "expected {}x{}, got {}x{}. Use a floating window or matching display.",
            job.size.0,
            job.size.1,
            image.width(),
            image.height()
        ));
    }
    let canvas = &editor.canvas;
    let (rect, view) = canvas.drawn.ok_or("the map has not drawn")?;
    if !rect.is_positive() {
        return Err("no space for the Map View; increase --size or reduce --scale".into());
    }
    let rgb = image
        .clone()
        .try_into_dynamic()
        .map_err(|e| e.to_string())?
        .into_rgb8();
    let mut buf = Cursor::new(Vec::new());
    rgb.write_to(&mut buf, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let png = buf.into_inner();
    let mut meta = job.metadata.clone();
    meta["scale"] = json!(scale);
    meta["camera"] = json!({
        "center": [view.center.x, view.center.y], "zoom": view.zoom,
        "viewport_points": [rect.left(), rect.top(), rect.width(), rect.height()],
    });
    meta["overlays"] = json!({
        "grid": canvas.show_grid, "grid_visible": canvas.grid_visible(view),
        "generated_walls": canvas.show_generated,
        "color_elevations": canvas.color_elevations,
        "navigation": canvas.diagnostics.show_links,
        "diagnostic_markers": canvas.diagnostics.show_markers,
        "collision": null, "clearance": null,
    });
    meta["renderer"] = json!({
        "backend": format!("{:?}", gpu.backend),
        "gpu": gpu.name, "driver": gpu.driver, "driver_info": gpu.driver_info,
    });
    meta["png_blake3"] = json!(blake3::hash(&png).to_string());
    let metadata = serde_json::to_vec_pretty(&meta).map_err(|e| e.to_string())?;
    job.output.save(&png, &metadata)
}

#[test]
fn capture_has_explicit_defaults_and_never_runs_the_benchmark() {
    use super::parse_args;
    let parse = |s: &str| parse_args(s.split_whitespace().map(str::to_owned));
    let args = parse("fixture --capture out.png").unwrap();
    assert_eq!(args.size, (1280, 720));
    assert_eq!(args.scale, Some(1.));
    assert!(args.grid && args.generated_walls && !args.color_elevations);
    let colors = parse("fixture --color-elevations on --capture out.png").unwrap();
    assert!(colors.color_elevations && colors.grid && colors.generated_walls);
    let plain = parse("fixture --generated-walls off --color-elevations off").unwrap();
    assert!(!plain.color_elevations && plain.grid && !plain.generated_walls);
    assert!(parse("fixture --color-elevations all").is_err());
    assert!(parse("fixture --color-elevations").is_err());
    assert!(parse("fixture").unwrap().scale.is_none());
    assert!(parse("fixture --bench pan --capture out.png").is_err());
    assert!(parse("fixture --capture out.png --size 0x768").is_err());
    assert!(parse("fixture --capture out.png --size 1x1").is_err());
    assert!(parse("fixture --capture out.png --scale 4").is_err());
    assert!(parse("fixture --capture out.png --size 8193x480").is_err());
    assert!(parse("fixture --capture out.png --size 8192x4096").is_err());
    assert!(parse("fixture --capture out.png --size 800x450").is_ok());
    assert!(parse("fixture --capture out.png --scale 1.5").is_ok());
    assert!(parse("fixture --capture out.png --scale 4 --size 3840x2160").is_ok());
    assert!(parse("fixture --scale 4").is_ok());
    assert!(parse("fixture --capture out.png --view NaN,0,12").is_err());
    let args =
        parse("fixture --theme light --scale 1.5 --capture a.png --grid off --map 3").unwrap();
    assert_eq!(args.theme, Some(egui::Theme::Light));
    assert_eq!(args.scale, Some(1.5));
    assert!(!args.grid && args.generated_walls);
    assert_eq!(args.map.unwrap().0, 3);
}
